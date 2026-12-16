//! End-to-end Daedalus graph and zero-warm-allocation tests for:
//! - `eidos:ml.yolo_detect` (YOLO heads and SSD-form `TFLite_Detection_PostProcess` models)
//! - `eidos:ml.classify`
//! - `eidos:export.detections_2d_json`

mod common;

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use common::alloc::{CountingAllocator, allocations_during, exclusive};
use common::{TestGraph, compile, registry};
use daedalus::layers::graph::Lit;
use daedalus_cpu::Ctx;
use eidos_core::{
    ColorRange, ColorSpace, FourCc, FrameLease, MediaFormat, Resolution, frame_from_visible_bytes,
};
use eidos_daedalus::ids;
use eidos_daedalus::ml::{
    ClassifyConfig, ClassifyState, YoloDetectConfig, YoloDetectState, classify, yolo_detect,
};
use eidos_ml::backend::DType;
use eidos_ml::detection_postprocess::{
    DETECTION_POSTPROCESS_CUSTOM_OP, DetectionPostProcessParams,
};
use eidos_ml::tflite::builder::{detection_postprocess_options, serialize_tflite};
use eidos_ml::tflite::{
    BuiltinOp, FusedActivation, OpCode, OpOptions, PaddingKind, TfliteModel, TfliteOp,
    TfliteSubgraph, TfliteTensor,
};

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

fn temp_file(name: &str) -> PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!("eidos_ml_test_{}_{}", std::process::id(), name));
    p
}

fn solid_rgb_frame(w: u32, h: u32, rgb: [u8; 3], ts_ns: u64) -> Arc<FrameLease> {
    let format = MediaFormat::new(
        FourCc::RG24,
        Resolution::new(w, h).unwrap(),
        ColorSpace::Unknown,
        ColorRange::Full,
    );
    let mut bytes = vec![0u8; (w * h * 3) as usize];
    for px in bytes.as_chunks_mut::<3>().0 {
        *px = rgb;
    }
    Arc::new(frame_from_visible_bytes(format, ts_ns, &bytes).unwrap())
}

fn build_rgb_int8_classifier_bytes() -> Vec<u8> {
    let fc_weights: Vec<u8> = vec![64u8, 0, 0, 0, 64, 0, 0, 0, 64];
    let fc_bias: Vec<u8> = [0i32, 0, 0]
        .into_iter()
        .flat_map(i32::to_le_bytes)
        .collect();
    let model = TfliteModel {
        version: 3,
        description: "daedalus-test-classifier".to_owned(),
        opcodes: vec![
            OpCode {
                builtin: BuiltinOp::AveragePool2d,
                custom_code: String::new(),
                version: 1,
            },
            OpCode {
                builtin: BuiltinOp::FullyConnected,
                custom_code: String::new(),
                version: 1,
            },
            OpCode {
                builtin: BuiltinOp::Softmax,
                custom_code: String::new(),
                version: 1,
            },
        ],
        buffers: vec![Vec::new(), fc_weights, fc_bias],
        subgraphs: vec![TfliteSubgraph {
            name: "main".to_owned(),
            inputs: vec![0],
            outputs: vec![5],
            tensors: vec![
                TfliteTensor {
                    name: "input".to_owned(),
                    shape: vec![1, 2, 2, 3],
                    dtype: DType::I8,
                    buffer: 0,
                    scales: vec![1.0 / 255.0],
                    zero_points: vec![-128],
                },
                TfliteTensor {
                    name: "pooled".to_owned(),
                    shape: vec![1, 1, 1, 3],
                    dtype: DType::I8,
                    buffer: 0,
                    scales: vec![1.0 / 255.0],
                    zero_points: vec![-128],
                },
                TfliteTensor {
                    name: "fc_w".to_owned(),
                    shape: vec![3, 3],
                    dtype: DType::I8,
                    buffer: 1,
                    scales: vec![1.0 / 64.0],
                    zero_points: vec![0],
                },
                TfliteTensor {
                    name: "fc_b".to_owned(),
                    shape: vec![3],
                    dtype: DType::I32,
                    buffer: 2,
                    scales: vec![1.0 / (255.0 * 64.0)],
                    zero_points: vec![0],
                },
                TfliteTensor {
                    name: "logits".to_owned(),
                    shape: vec![1, 3],
                    dtype: DType::I8,
                    buffer: 0,
                    scales: vec![0.05],
                    zero_points: vec![0],
                },
                TfliteTensor {
                    name: "probs".to_owned(),
                    shape: vec![1, 3],
                    dtype: DType::I8,
                    buffer: 0,
                    scales: vec![1.0 / 256.0],
                    zero_points: vec![-128],
                },
            ],
            operators: vec![
                TfliteOp {
                    opcode_index: 0,
                    inputs: vec![0],
                    outputs: vec![1],
                    options: OpOptions::Pool2d {
                        padding: PaddingKind::Valid,
                        stride_w: 2,
                        stride_h: 2,
                        filter_w: 2,
                        filter_h: 2,
                        activation: FusedActivation::None,
                    },
                    custom_options: Vec::new(),
                },
                TfliteOp {
                    opcode_index: 1,
                    inputs: vec![1, 2, 3],
                    outputs: vec![4],
                    options: OpOptions::ActivationOnly(FusedActivation::None),
                    custom_options: Vec::new(),
                },
                TfliteOp {
                    opcode_index: 2,
                    inputs: vec![4],
                    outputs: vec![5],
                    options: OpOptions::Softmax { beta: 1.0 },
                    custom_options: Vec::new(),
                },
            ],
        }],
    };
    serialize_tflite(&model)
}

fn build_synthetic_yolo_f32_bytes() -> Vec<u8> {
    // [1, 2, 2, 3] F32 -> FullyConnected(12 -> 7*8) -> Reshape [1, 7, 8] (YOLOv8 3 classes, 8 anchors).
    // Bias encodes anchor 0 as a high-confidence detection (class 1, conf 0.90) centered in frame.
    let out_c = 7 * 8;
    let weights_f32 = vec![0.0f32; out_c * 12];
    let mut bias_f32 = vec![0.0f32; out_c];
    // Anchor 0 in [7, 8] layout: cx=0.5, cy=0.5, w=0.4, h=0.4, cls1=0.90.
    bias_f32[0] = 0.5;
    bias_f32[8] = 0.5;
    bias_f32[16] = 0.4;
    bias_f32[24] = 0.4;
    bias_f32[(4 + 1) * 8] = 0.90;

    let w_bytes: Vec<u8> = weights_f32.into_iter().flat_map(f32::to_le_bytes).collect();
    let b_bytes: Vec<u8> = bias_f32.into_iter().flat_map(f32::to_le_bytes).collect();

    let model = TfliteModel {
        version: 3,
        description: "daedalus-test-yolov8".to_owned(),
        opcodes: vec![
            OpCode {
                builtin: BuiltinOp::FullyConnected,
                custom_code: String::new(),
                version: 1,
            },
            OpCode {
                builtin: BuiltinOp::Reshape,
                custom_code: String::new(),
                version: 1,
            },
        ],
        buffers: vec![Vec::new(), w_bytes, b_bytes],
        subgraphs: vec![TfliteSubgraph {
            name: "main".to_owned(),
            inputs: vec![0],
            outputs: vec![4],
            tensors: vec![
                TfliteTensor {
                    name: "images".to_owned(),
                    shape: vec![1, 2, 2, 3],
                    dtype: DType::F32,
                    buffer: 0,
                    scales: Vec::new(),
                    zero_points: Vec::new(),
                },
                TfliteTensor {
                    name: "fc_w".to_owned(),
                    shape: vec![out_c, 12],
                    dtype: DType::F32,
                    buffer: 1,
                    scales: Vec::new(),
                    zero_points: Vec::new(),
                },
                TfliteTensor {
                    name: "fc_b".to_owned(),
                    shape: vec![out_c],
                    dtype: DType::F32,
                    buffer: 2,
                    scales: Vec::new(),
                    zero_points: Vec::new(),
                },
                TfliteTensor {
                    name: "flat_out".to_owned(),
                    shape: vec![1, out_c],
                    dtype: DType::F32,
                    buffer: 0,
                    scales: Vec::new(),
                    zero_points: Vec::new(),
                },
                TfliteTensor {
                    name: "output0".to_owned(),
                    shape: vec![1, 7, 8],
                    dtype: DType::F32,
                    buffer: 0,
                    scales: Vec::new(),
                    zero_points: Vec::new(),
                },
            ],
            operators: vec![
                TfliteOp {
                    opcode_index: 0,
                    inputs: vec![0, 1, 2],
                    outputs: vec![3],
                    options: OpOptions::ActivationOnly(FusedActivation::None),
                    custom_options: Vec::new(),
                },
                TfliteOp {
                    opcode_index: 1,
                    inputs: vec![3],
                    outputs: vec![4],
                    options: OpOptions::None,
                    custom_options: Vec::new(),
                },
            ],
        }],
    };
    serialize_tflite(&model)
}

#[test]
fn classify_and_yolo_detect_graphs_emit_json_and_overlay() {
    let _exclusive = exclusive();
    let reg = registry();

    let cls_path = temp_file("cls.tflite");
    let yolo_path = temp_file("yolo.tflite");
    let lbl_path = temp_file("labels.txt");
    fs::write(&cls_path, build_rgb_int8_classifier_bytes()).unwrap();
    fs::write(&yolo_path, build_synthetic_yolo_f32_bytes()).unwrap();
    fs::write(&lbl_path, "red_piece\ngreen_piece\nblue_piece\n").unwrap();

    let mut b = TestGraph::new();
    b.host_frame_input("frame", false);

    b.add_node(ids::ML_CLASSIFY, "cls");
    b.from_host("frame", "cls", "frame");
    b.set_const(
        "cls",
        "model_path",
        Lit::Str(cls_path.to_string_lossy().into()),
    );
    b.set_const(
        "cls",
        "labels_path",
        Lit::Str(lbl_path.to_string_lossy().into()),
    );
    b.set_const("cls", "top_k", Lit::Int(3));
    b.set_const("cls", "accelerator", Lit::Str("auto".to_owned()));

    b.add_node(ids::ML_YOLO_DETECT, "yolo");
    b.from_host("frame", "yolo", "frame");
    b.set_const(
        "yolo",
        "model_path",
        Lit::Str(yolo_path.to_string_lossy().into()),
    );
    b.set_const(
        "yolo",
        "labels_path",
        Lit::Str(lbl_path.to_string_lossy().into()),
    );
    b.set_const("yolo", "confidence", Lit::Float(0.25));
    b.set_const("yolo", "iou_threshold", Lit::Float(0.45));
    b.set_const("yolo", "accelerator", Lit::Str("cpu".to_owned()));
    b.set_const("yolo", "draw_overlay", Lit::Bool(true));

    b.add_node(ids::DETECTIONS_2D_JSON, "export");
    b.connect("yolo", "detections", "export", "detections");
    b.connect("cls", "classes", "export", "classes");

    b.to_host("export", "json", "json");
    b.to_host("yolo", "overlay", "overlay");

    let mut host = compile(&reg, b.build());
    let frame = solid_rgb_frame(64, 64, [15, 235, 20], 100_000_000);
    common::feed_frame(host.host(), "frame", &frame);
    let report = host.step().expect("step");
    assert_eq!(report.faults, 0, "ML graph faulted: {report:?}");

    let overlay = host
        .host()
        .take_value("overlay")
        .expect("take overlay")
        .expect("overlay frame");
    assert!(overlay.bytes().is_some() || overlay.foreign_handle().is_some());

    let json_str = host
        .host()
        .take::<String>("json")
        .expect("take json")
        .expect("json");
    let parsed: serde_json::Value = serde_json::from_str(&json_str).expect("valid json");
    assert_eq!(parsed["width"], 64);
    assert_eq!(parsed["height"], 64);
    assert_eq!(parsed["accelerator"], "cpu");
    let timing = parsed["timing_us"].as_object().expect("timing_us object");
    for key in [
        "preprocess_us",
        "h2d_us",
        "invoke_us",
        "d2h_us",
        "postprocess_us",
        "total_us",
    ] {
        assert!(
            timing.get(key).and_then(|v| v.as_u64()).is_some(),
            "missing timing_us.{key}: {timing:?}"
        );
    }
    let dets = parsed["detections"].as_array().expect("detections");
    assert_eq!(dets.len(), 1);
    assert_eq!(dets[0]["class_id"], 1);
    assert_eq!(dets[0]["label"], "green_piece");
    let classes = parsed["classes"].as_array().expect("classes");
    assert_eq!(classes.len(), 3);
    assert_eq!(classes[0]["label"], "green_piece");
    assert!(classes[0]["confidence"].as_f64().unwrap() > 0.5);

    let _ = fs::remove_file(&cls_path);
    let _ = fs::remove_file(&yolo_path);
    let _ = fs::remove_file(&lbl_path);
}

#[test]
fn ml_nodes_allocate_nothing_once_warm() {
    let _exclusive = exclusive();
    let cls_path = temp_file("cls_warm.tflite");
    let yolo_path = temp_file("yolo_warm.tflite");
    let lbl_path = temp_file("labels_warm.txt");
    fs::write(&cls_path, build_rgb_int8_classifier_bytes()).unwrap();
    fs::write(&yolo_path, build_synthetic_yolo_f32_bytes()).unwrap();
    fs::write(&lbl_path, "red\ngreen\nblue\n").unwrap();

    let lease = solid_rgb_frame(64, 64, [20, 230, 15], 200_000_000);
    let frame = common::styx_frame(&lease);
    let ctx = Ctx::new();

    // Warm up classify.
    let mut cls_state = ClassifyState::default();
    let cls_cfg = ClassifyConfig {
        model_path: cls_path.to_string_lossy().into(),
        labels_path: lbl_path.to_string_lossy().into(),
        top_k: 3,
        ..ClassifyConfig::default()
    };
    for _ in 0..3 {
        let out = classify(&ctx, &frame, cls_cfg.clone(), &mut cls_state).expect("warm cls");
        drop(out);
    }
    // Pre-clone configs outside timed allocation check so String config cloning isn't counted.
    let cls_cfgs: Vec<ClassifyConfig> = (0..5).map(|_| cls_cfg.clone()).collect();
    let (cls_allocs, cls_res) = allocations_during(|| {
        for cfg in cls_cfgs {
            let out = classify(&ctx, &frame, cfg, &mut cls_state)?;
            drop(out);
        }
        Ok::<(), daedalus_cpu_author::Fault>(())
    });
    assert!(cls_res.is_ok());
    assert_eq!(
        cls_allocs, 0,
        "eidos:ml.classify must allocate 0 bytes once warm, got {cls_allocs}"
    );

    // Warm up yolo_detect (with overlay enabled!).
    let mut yolo_state = YoloDetectState::default();
    let yolo_cfg = YoloDetectConfig {
        model_path: yolo_path.to_string_lossy().into(),
        labels_path: lbl_path.to_string_lossy().into(),
        draw_overlay: true,
        ..YoloDetectConfig::default()
    };
    for _ in 0..3 {
        let out = yolo_detect(&ctx, &frame, yolo_cfg.clone(), &mut yolo_state).expect("warm yolo");
        drop(out);
    }
    let yolo_cfgs: Vec<YoloDetectConfig> = (0..5).map(|_| yolo_cfg.clone()).collect();
    let (yolo_allocs, yolo_res) = allocations_during(|| {
        for cfg in yolo_cfgs {
            let out = yolo_detect(&ctx, &frame, cfg, &mut yolo_state)?;
            drop(out);
        }
        Ok::<(), daedalus_cpu_author::Fault>(())
    });
    assert!(yolo_res.is_ok());
    assert_eq!(
        yolo_allocs, 0,
        "eidos:ml.yolo_detect must allocate 0 bytes once warm, got {yolo_allocs}"
    );

    let _ = fs::remove_file(&cls_path);
    let _ = fs::remove_file(&yolo_path);
    let _ = fs::remove_file(&lbl_path);
}

#[test]
#[ignore = "requires downloaded real .tflite models in EIDOS_ML_MODELS_DIR"]
#[allow(clippy::print_stdout)]
fn real_world_tflite_mobilenet_and_yolov8n_inference() {
    let _exclusive = exclusive();
    let dir = PathBuf::from(
        std::env::var("EIDOS_ML_MODELS_DIR")
            .expect("set EIDOS_ML_MODELS_DIR to directory with mobilenet + yolov8n .tflite files"),
    );
    let ctx = Ctx::new();

    // 1. MobileNet v1 0.25 128 quant on grace_hopper.jpg -> expects "military uniform" in top-3.
    let hopper_bytes = fs::read(dir.join("grace_hopper.jpg")).expect("read grace_hopper.jpg");
    let hopper_lease = Arc::new(eidos_io::decode_jpeg(&hopper_bytes).expect("decode grace_hopper"));
    let hopper_frame = common::styx_frame(&hopper_lease);

    for model_name in [
        "mobilenet_v1_0.25_128_quant.tflite",
        "mobilenet_v1_1.0_224_quant.tflite",
    ] {
        let model_path = dir.join(model_name);
        if !model_path.exists() {
            continue;
        }
        let mut state = ClassifyState::default();
        let cfg = ClassifyConfig {
            model_path: model_path.to_string_lossy().into(),
            labels_path: dir
                .join("labels_mobilenet_quant_v1_224.txt")
                .to_string_lossy()
                .into(),
            top_k: 5,
            ..ClassifyConfig::default()
        };
        let out = classify(&ctx, &hopper_frame, cfg.clone(), &mut state).expect("classify cold");
        let out2 = classify(&ctx, &hopper_frame, cfg, &mut state).expect("classify warm");
        assert!(out2.timing_us.total_us > 0);
        println!(
            "[{model_name}] top1={} ({:.3}) timing_us={:?}",
            out2.items[0].label, out2.items[0].confidence, out2.timing_us
        );
        assert_eq!(out.items[0].class_id, out2.items[0].class_id);
        assert!(
            out2.items[0].confidence > 0.05,
            "[{model_name}] expected calibrated top-1 probability > 0.05, got {:?}",
            out2.items
        );
        assert!(
            out2.items
                .iter()
                .any(|c| c.label.contains("military uniform")),
            "[{model_name}] expected 'military uniform' in top-5, got {:?}",
            out2.items
        );
    }

    // 2. YOLOv8n INT8 (512x512) on bus.jpg -> expects "bus" and "person" detections.
    let yolo_path = dir.join("yolov8n.tflite");
    if yolo_path.exists() {
        let bus_bytes = fs::read(dir.join("bus.jpg")).expect("read bus.jpg");
        let bus_lease = Arc::new(eidos_io::decode_jpeg(&bus_bytes).expect("decode bus.jpg"));
        let bus_frame = common::styx_frame(&bus_lease);
        let mut state = YoloDetectState::default();
        let cfg = YoloDetectConfig {
            model_path: yolo_path.to_string_lossy().into(),
            labels_path: dir.join("coco-labels.txt").to_string_lossy().into(),
            confidence: 0.25,
            iou_threshold: 0.45,
            draw_overlay: true,
            ..YoloDetectConfig::default()
        };
        let (dets, overlay) =
            yolo_detect(&ctx, &bus_frame, cfg.clone(), &mut state).expect("yolo cold");
        let (dets2, _) = yolo_detect(&ctx, &bus_frame, cfg, &mut state).expect("yolo warm");
        assert!(dets2.timing_us.total_us > 0);
        println!(
            "[yolov8n.tflite] dets={} timing_us={:?}",
            dets2.items.len(),
            dets2.timing_us
        );
        assert!(overlay.is_some());
        assert_eq!(dets.items.len(), dets2.items.len());
        assert!(
            dets2.items.iter().any(|d| d.label == "bus"),
            "expected 'bus' detection on bus.jpg, got {:?}",
            dets2.items
        );
        assert!(
            dets2.items.iter().any(|d| d.label == "person"),
            "expected 'person' detection on bus.jpg, got {:?}",
            dets2.items
        );
    }
}

/// A 32x32 RGB classifier compiled for the Edge TPU: its one op is `edgetpu-custom-op`.
fn build_edgetpu_classifier_bytes() -> Vec<u8> {
    let tensor = |name: &str, shape: Vec<usize>| TfliteTensor {
        name: name.to_owned(),
        shape,
        dtype: DType::U8,
        buffer: 0,
        scales: vec![1.0 / 128.0],
        zero_points: vec![128],
    };
    serialize_tflite(&TfliteModel {
        version: 3,
        description: "edgetpu classifier".to_owned(),
        opcodes: vec![OpCode {
            builtin: BuiltinOp::Custom,
            custom_code: eidos_ml::EDGETPU_CUSTOM_OP.to_owned(),
            version: 1,
        }],
        buffers: vec![Vec::new()],
        subgraphs: vec![TfliteSubgraph {
            name: "main".to_owned(),
            inputs: vec![0],
            outputs: vec![1],
            tensors: vec![tensor("in", vec![1, 32, 32, 3]), tensor("out", vec![1, 3])],
            operators: vec![TfliteOp {
                opcode_index: 0,
                inputs: vec![0],
                outputs: vec![1],
                options: OpOptions::None,
                custom_options: vec![1, 2, 3],
            }],
        }],
    })
}

fn edgetpu_classify(
    accelerator: eidos_daedalus::ml::MlAccelerator,
    lemnos_socket: &str,
    tag: &str,
) -> (ClassifyConfig, PathBuf) {
    let path = temp_file(&format!("edgetpu_{tag}.tflite"));
    fs::write(&path, build_edgetpu_classifier_bytes()).unwrap();
    let cfg = ClassifyConfig {
        model_path: path.to_string_lossy().into(),
        accelerator,
        lemnos_socket: lemnos_socket.to_owned(),
        ..ClassifyConfig::default()
    };
    (cfg, path)
}

#[test]
fn an_edgetpu_model_on_the_cpu_accelerator_is_refused_at_load() {
    let _exclusive = exclusive();
    let (cfg, path) = edgetpu_classify(eidos_daedalus::ml::MlAccelerator::Cpu, "", "cpu");
    let lease = solid_rgb_frame(32, 32, [1, 2, 3], 1);
    let frame = common::styx_frame(&lease);
    let fault = classify(&Ctx::new(), &frame, cfg, &mut ClassifyState::default())
        .expect_err("an Edge TPU model can't run on the CPU");
    assert!(fault.reason.contains("Edge TPU"), "{}", fault.reason);
    let _ = fs::remove_file(&path);
}

#[cfg(not(feature = "lemnos-npu"))]
#[test]
fn an_edgetpu_model_without_lemnos_npu_says_what_it_needs() {
    let _exclusive = exclusive();
    let (cfg, path) = edgetpu_classify(eidos_daedalus::ml::MlAccelerator::Auto, "", "nofeature");
    let lease = solid_rgb_frame(32, 32, [1, 2, 3], 1);
    let frame = common::styx_frame(&lease);
    let fault = classify(&Ctx::new(), &frame, cfg, &mut ClassifyState::default())
        .expect_err("no NPU delegate in this build");
    assert!(fault.reason.contains("lemnos-npu"), "{}", fault.reason);
    let _ = fs::remove_file(&path);
}

/// With no `lemnosd` at the socket the model still loads; each frame faults with the reason,
/// and a frame inside the backoff costs no connection attempt.
#[cfg(feature = "lemnos-npu")]
#[test]
fn an_edgetpu_model_with_no_lemnosd_faults_each_frame_without_stalling() {
    let _exclusive = exclusive();
    let socket = temp_file("no_lemnosd.sock");
    let (cfg, path) = edgetpu_classify(
        eidos_daedalus::ml::MlAccelerator::Auto,
        &socket.to_string_lossy(),
        "nolemnosd",
    );
    let lease = solid_rgb_frame(32, 32, [1, 2, 3], 1);
    let frame = common::styx_frame(&lease);
    let ctx = Ctx::new();
    let mut state = ClassifyState::default();
    let first = classify(&ctx, &frame, cfg.clone(), &mut state).expect_err("no lemnosd");
    assert!(first.reason.contains("NPU link"), "{}", first.reason);
    let t = std::time::Instant::now();
    let second = classify(&ctx, &frame, cfg, &mut state).expect_err("still backing off");
    assert!(
        second.reason.contains("waiting to retry"),
        "{}",
        second.reason
    );
    assert!(t.elapsed() < std::time::Duration::from_millis(50));
    let _ = fs::remove_file(&path);
}

/// An SSD-form model on an 8x8 RGB input whose `TFLite_Detection_PostProcess` op reads
/// constant encodings and scores (so its detections do not depend on the frame): anchor 0 is
/// `[ymin 0.1, xmin 0.2, ymax 0.5, xmax 0.6]` scoring 0.9 for class 1, anchor 1 a box at the
/// bottom right scoring 0.4 for class 0, anchor 2 one scoring 0.2 for class 1.
fn build_constant_ssd_bytes() -> Vec<u8> {
    let f32_bytes = |v: &[f32]| -> Vec<u8> { v.iter().flat_map(|x| x.to_le_bytes()).collect() };
    let params = DetectionPostProcessParams {
        max_detections: 4,
        max_classes_per_detection: 1,
        detections_per_class: 4,
        use_regular_nms: false,
        nms_score_threshold: 0.1,
        nms_iou_threshold: 0.5,
        num_classes: 2,
        y_scale: 10.0,
        x_scale: 10.0,
        h_scale: 5.0,
        w_scale: 5.0,
    };
    let tensor = |name: &str, shape: Vec<usize>, dtype, buffer| TfliteTensor {
        name: name.to_owned(),
        shape,
        dtype,
        buffer,
        scales: if dtype == DType::U8 {
            vec![1.0 / 255.0]
        } else {
            Vec::new()
        },
        zero_points: if dtype == DType::U8 {
            vec![0]
        } else {
            Vec::new()
        },
    };
    serialize_tflite(&TfliteModel {
        version: 3,
        description: "constant ssd".to_owned(),
        opcodes: vec![OpCode {
            builtin: BuiltinOp::Custom,
            custom_code: DETECTION_POSTPROCESS_CUSTOM_OP.to_owned(),
            version: 1,
        }],
        buffers: vec![
            Vec::new(),
            f32_bytes(&[0.0; 12]),
            f32_bytes(&[0.0, 0.1, 0.9, 0.0, 0.4, 0.05, 0.0, 0.05, 0.2]),
            f32_bytes(&[0.3, 0.4, 0.4, 0.4, 0.8, 0.8, 0.2, 0.2, 0.5, 0.1, 0.2, 0.1]),
        ],
        subgraphs: vec![TfliteSubgraph {
            name: "main".to_owned(),
            inputs: vec![0],
            outputs: vec![4, 5, 6, 7],
            tensors: vec![
                tensor("image", vec![1, 8, 8, 3], DType::U8, 0),
                tensor("enc", vec![1, 3, 4], DType::F32, 1),
                tensor("scores", vec![1, 3, 3], DType::F32, 2),
                tensor("anchors", vec![3, 4], DType::F32, 3),
                tensor("boxes", vec![], DType::F32, 0),
                tensor("classes", vec![], DType::F32, 0),
                tensor("scores_out", vec![], DType::F32, 0),
                tensor("count", vec![], DType::F32, 0),
            ],
            operators: vec![TfliteOp {
                opcode_index: 0,
                inputs: vec![1, 2, 3],
                outputs: vec![4, 5, 6, 7],
                options: OpOptions::None,
                custom_options: detection_postprocess_options(&params),
            }],
        }],
    })
}

#[test]
fn an_ssd_form_model_gives_its_detections_mapped_by_the_stretch_with_zero_warm_allocs() {
    let _exclusive = exclusive();
    let model_path = temp_file("constant_ssd.tflite");
    fs::write(&model_path, build_constant_ssd_bytes()).unwrap();
    let lbl_path = temp_file("ssd_labels.txt");
    fs::write(&lbl_path, "1  bicycle\n").unwrap();
    let ctx = Ctx::new();
    // 64x32: a stretch maps x by 64 and y by 32 (a letterbox would not).
    let lease = solid_rgb_frame(64, 32, [10, 20, 30], 1);
    let frame = common::styx_frame(&lease);
    let cfg = YoloDetectConfig {
        model_path: model_path.to_string_lossy().into(),
        labels_path: lbl_path.to_string_lossy().into(),
        confidence: 0.25,
        draw_overlay: true,
        ..YoloDetectConfig::default()
    };
    let mut state = YoloDetectState::default();
    let (dets, overlay) = yolo_detect(&ctx, &frame, cfg.clone(), &mut state).expect("ssd");
    assert!(overlay.is_some());
    assert_eq!((dets.frame_width, dets.frame_height), (64, 32));
    // Anchor 2 (0.2) is under the node's confidence; the op's own threshold (0.1) kept it.
    assert_eq!(dets.items.len(), 2, "{:?}", dets.items);
    let close = |a: f32, b: f32| (a - b).abs() < 1e-3;
    let d0 = &dets.items[0];
    assert_eq!((d0.class_id, d0.label.as_str()), (1, "bicycle"));
    assert!(close(d0.confidence, 0.9));
    assert!(
        close(d0.x1, 0.2 * 64.0) && close(d0.y1, 0.1 * 32.0),
        "{d0:?}"
    );
    assert!(
        close(d0.x2, 0.6 * 64.0) && close(d0.y2, 0.5 * 32.0),
        "{d0:?}"
    );
    let d1 = &dets.items[1];
    assert_eq!((d1.class_id, d1.label.as_str()), (0, "class_0"));
    assert!(close(d1.confidence, 0.4));
    assert!(
        close(d1.x1, 0.7 * 64.0) && close(d1.y2, 0.9 * 32.0),
        "{d1:?}"
    );

    for _ in 0..2 {
        drop(yolo_detect(&ctx, &frame, cfg.clone(), &mut state).expect("warm ssd"));
    }
    let cfgs: Vec<YoloDetectConfig> = (0..5).map(|_| cfg.clone()).collect();
    let (allocs, res) = allocations_during(|| {
        for c in cfgs {
            drop(yolo_detect(&ctx, &frame, c, &mut state)?);
        }
        Ok::<(), daedalus_cpu_author::Fault>(())
    });
    assert!(res.is_ok());
    assert_eq!(
        allocs, 0,
        "an SSD-form yolo_detect allocated {allocs} times once warm"
    );
    let _ = fs::remove_file(&model_path);
    let _ = fs::remove_file(&lbl_path);
}

/// Published SSD MobileNet v2 and EfficientDet-Lite0 (CPU builds) on Grace Hopper's portrait:
/// both find the person and the tie. `EIDOS_SSD_MODEL_DIR` names the directory holding the
/// models and `coco_labels.txt`, `EIDOS_SSD_IMAGE` the JPEG; with either unset (the files are
/// not in the repo) it passes with a note.
#[test]
#[allow(clippy::print_stdout)]
fn published_ssd_form_detectors_find_the_person_and_the_tie() {
    let _exclusive = exclusive();
    let (Ok(dir), Ok(image)) = (
        std::env::var("EIDOS_SSD_MODEL_DIR"),
        std::env::var("EIDOS_SSD_IMAGE"),
    ) else {
        println!("skipped: set EIDOS_SSD_MODEL_DIR and EIDOS_SSD_IMAGE to run this test");
        return;
    };
    let dir = PathBuf::from(dir);
    let jpeg = fs::read(&image).unwrap_or_else(|e| panic!("EIDOS_SSD_IMAGE={image}: {e}"));
    let lease = Arc::new(eidos_io::decode_jpeg(&jpeg).expect("decode the image"));
    let frame = common::styx_frame(&lease);
    let labels = dir.join("coco_labels.txt");
    // The same labels as `id  name` lines without the unused ids, as other copies of the file
    // are written: the names must come out the same.
    let numbered = temp_file("coco_numbered.txt");
    if let Ok(text) = fs::read_to_string(&labels) {
        let lines: String = text
            .lines()
            .enumerate()
            .filter(|(_, l)| *l != "n/a")
            .map(|(i, l)| format!("{i}  {l}\n"))
            .collect();
        fs::write(&numbered, lines).unwrap();
    }
    let ctx = Ctx::new();
    let mut ran = 0;
    for name in [
        "ssd_mobilenet_v2_coco_quant_postprocess.tflite",
        "efficientdet_lite0_320_ptq.tflite",
    ] {
        let model = dir.join(name);
        if !model.exists() || !labels.exists() {
            println!(
                "skipped: {} is absent (set EIDOS_SSD_MODEL_DIR)",
                model.display()
            );
            continue;
        }
        for lbl in [&labels, &numbered] {
            let cfg = YoloDetectConfig {
                model_path: model.to_string_lossy().into(),
                labels_path: lbl.to_string_lossy().into(),
                confidence: 0.3,
                draw_overlay: false,
                ..YoloDetectConfig::default()
            };
            let mut state = YoloDetectState::default();
            let (dets, _) = yolo_detect(&ctx, &frame, cfg, &mut state).expect("detect");
            for d in &dets.items {
                println!(
                    "[{name}] {} ({}) {:.3} [{:.0}, {:.0}, {:.0}, {:.0}]",
                    d.label, d.class_id, d.confidence, d.x1, d.y1, d.x2, d.y2
                );
            }
            let find = |label: &str| dets.items.iter().find(|d| d.label == label);
            let person = find("person").expect("a person");
            let tie = find("tie").expect("a tie");
            assert_eq!((person.class_id, tie.class_id), (0, 31));
            // The portrait fills the frame; the tie sits at the collar, inside the person.
            assert!(
                person.x2 - person.x1 > 0.8 * dets.frame_width as f32,
                "{person:?}"
            );
            assert!(
                tie.x1 > person.x1 && tie.x2 < person.x2 && tie.y1 > 0.5 * dets.frame_height as f32,
                "{tie:?}"
            );
        }
        ran += 1;
    }
    println!("ran {ran} published SSD-form detectors");
    let _ = fs::remove_file(&numbered);
}
