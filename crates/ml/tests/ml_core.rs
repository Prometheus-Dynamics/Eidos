//! Unit & integration tests for `eidos-ml`:
//! 1. Synthetic MCU INT8 quantized CNN (Conv2d -> DepthwiseConv2d -> Pointwise ->
//!    MaxPool2d -> AvgPool2d -> ReLU/ReLU6 -> Add -> Softmax) with 0 heap allocs.
//! 2. Pure-Rust `.tflite` (`"TFL3"`) FlatBuffer round-trip parse + INT8 execution
//!    with 0 steady-state heap allocations during `run()`.
//! 3. Coral EdgeTPU `edgetpu-custom-op` payload extraction & `NpuDelegate` hook.
//! 4. YOLOv8 / YOLOv5 box decode + letterbox coordinate round-trip + class-aware
//!    IoU NMS + Top-K classification decode (0 warm heap allocs).
//! 5. The `TFLite_Detection_PostProcess` custom op on quantized inputs (fast and
//!    regular NMS, 0 warm heap allocs), and published SSD-form models when their
//!    files are present (`EIDOS_SSD_MODEL` and friends).
//! 6. Requantizing int8/uint8 ReLU, and a published int8 MiDaS v2.1 small depth model end to
//!    end when its file is present (`EIDOS_MIDAS_INT8_MODEL`).

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use eidos_ml::backend::{
    AcceleratorKind, DType, EdgeTpuDelegatePayload, InferenceBackend, MlError, NpuDelegate,
};
use eidos_ml::detection_postprocess::{
    DETECTION_POSTPROCESS_CUSTOM_OP, DetectionPostProcessParams,
};
use eidos_ml::ops::{
    AddQuantParams, Conv2dParams, DepthwiseConv2dParams, Pool2dParams, add_i8, avg_pool2d_i8,
    conv2d_i8, depthwise_conv2d_i8, max_pool2d_i8, pointwise_conv2d_i8, relu_i8, relu6_i8,
    softmax_i8,
};
use eidos_ml::quant::{quantize_multiplier, requantize_multiplier};
use eidos_ml::tflite::builder::{detection_postprocess_options, serialize_tflite};
use eidos_ml::tflite::{
    BuiltinOp, EDGETPU_CUSTOM_OP, FusedActivation, OpCode, OpOptions, PaddingKind,
    TfliteInterpreter, TfliteModel, TfliteOp, TfliteSubgraph, TfliteTensor,
};
use eidos_ml::vision::{
    ClassScore, Detection2d, LetterboxTransform, YoloFormat, decode_topk_f32_into,
    decode_yolo_f32_into, letterbox_rgb_to_i8,
};

struct CountingAlloc;

thread_local! {
    static TRACKING: Cell<bool> = const { Cell::new(false) };
    static THREAD_ALLOCS: Cell<usize> = const { Cell::new(0) };
}

#[allow(unsafe_code)]
unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if TRACKING.try_with(Cell::get).unwrap_or(false) {
            let _ = THREAD_ALLOCS.try_with(|c| c.set(c.get() + 1));
        }
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if TRACKING.try_with(Cell::get).unwrap_or(false) {
            let _ = THREAD_ALLOCS.try_with(|c| c.set(c.get() + 1));
        }
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: CountingAlloc = CountingAlloc;

fn count_allocs<R>(f: impl FnOnce() -> R) -> (usize, R) {
    THREAD_ALLOCS.with(|c| c.set(0));
    TRACKING.with(|c| c.set(true));
    let r = f();
    TRACKING.with(|c| c.set(false));
    let count = THREAD_ALLOCS.with(Cell::get);
    (count, r)
}

#[test]
fn mcu_int8_cnn_pipeline_runs_with_zero_heap_allocations() {
    // 4x4x2 input -> Conv2d(3x3, same, out_c=2) -> Depthwise(3x3, same) ->
    // Pointwise(1x1, out_c=2) -> Add residual -> ReLU6 -> MaxPool(2x2) ->
    // AvgPool(2x2) -> Softmax(2 classes) — all strictly on stack arrays!
    let input: [i8; 4 * 4 * 2] = [
        40, -10, 50, -5, 45, -8, 30, -12, 42, -6, 60, -4, 55, -7, 35, -9, 38, -11, 52, -3, 48, -6,
        33, -10, 36, -12, 44, -8, 41, -9, 29, -15,
    ];
    let mut conv_w = [0i8; 2 * 3 * 3 * 2];
    // Channel 0 detects positive channel-0 signal; channel 1 detects negative.
    conv_w[4 * 2] = 64; // center pixel, in_c=0 -> out_c=0
    conv_w[3 * 3 * 2 + 4 * 2 + 1] = 64; // center pixel, in_c=1 -> out_c=1
    let bias = [0i32; 2];
    let mult = [requantize_multiplier(0.02, 0.015625, 0.02)];

    let conv_p = Conv2dParams {
        in_h: 4,
        in_w: 4,
        in_c: 2,
        out_h: 4,
        out_w: 4,
        out_c: 2,
        k_h: 3,
        k_w: 3,
        stride_h: 1,
        stride_w: 1,
        pad_h: 1,
        pad_w: 1,
        dilation_h: 1,
        dilation_w: 1,
        in_zp: 0,
        weight_zp: 0,
        out_zp: 0,
        act_min: i8::MIN,
        act_max: i8::MAX,
    };
    let mut dw_w = [0i8; 3 * 3 * 2];
    dw_w[4 * 2] = 64;
    dw_w[4 * 2 + 1] = 64;
    let dw_p = DepthwiseConv2dParams {
        in_h: 4,
        in_w: 4,
        in_c: 2,
        out_h: 4,
        out_w: 4,
        depth_multiplier: 1,
        k_h: 3,
        k_w: 3,
        stride_h: 1,
        stride_w: 1,
        pad_h: 1,
        pad_w: 1,
        in_zp: 0,
        weight_zp: 0,
        out_zp: 0,
        act_min: i8::MIN,
        act_max: i8::MAX,
    };
    let pw_w: [i8; 4] = [64, 0, 0, 64];
    let add_p = AddQuantParams {
        a_zp: 0,
        b_zp: 0,
        out_zp: 0,
        left_shift: 15,
        a_mult: quantize_multiplier(0.5),
        b_mult: quantize_multiplier(0.5),
        out_mult: quantize_multiplier(2.0 / 32768.0),
        act_min: i8::MIN,
        act_max: i8::MAX,
    };
    let pool1_p = Pool2dParams {
        in_h: 4,
        in_w: 4,
        channels: 2,
        out_h: 2,
        out_w: 2,
        k_h: 2,
        k_w: 2,
        stride_h: 2,
        stride_w: 2,
        pad_h: 0,
        pad_w: 0,
        act_min: i8::MIN,
        act_max: i8::MAX,
    };
    let pool2_p = Pool2dParams {
        in_h: 2,
        in_w: 2,
        channels: 2,
        out_h: 1,
        out_w: 1,
        k_h: 2,
        k_w: 2,
        stride_h: 2,
        stride_w: 2,
        pad_h: 0,
        pad_w: 0,
        act_min: i8::MIN,
        act_max: i8::MAX,
    };

    let mut b1 = [0i8; 32];
    let mut b2 = [0i8; 32];
    let mut b3 = [0i8; 32];
    let mut b4 = [0i8; 32];
    let mut b5 = [0i8; 32];
    let mut b6 = [0i8; 8];
    let mut b7 = [0i8; 2];
    let mut probs = [0i8; 2];

    let (allocs, _) = count_allocs(|| {
        conv2d_i8(&input, &conv_w, Some(&bias), &mult, &conv_p, &mut b1);
        depthwise_conv2d_i8(&b1, &dw_w, Some(&bias), &mult, &dw_p, &mut b2);
        pointwise_conv2d_i8(
            &b2,
            &pw_w,
            Some(&bias),
            &mult,
            16,
            2,
            2,
            0,
            0,
            0,
            i8::MIN,
            i8::MAX,
            &mut b3,
        );
        add_i8(&b3, &input, &add_p, &mut b4);
        relu_i8(&b4, 0, &mut b5);
        relu6_i8(&b5, 0, 120, &mut b4);
        max_pool2d_i8(&b4, &pool1_p, &mut b6);
        avg_pool2d_i8(&b6, &pool2_p, &mut b7);
        softmax_i8(&b7, 0.1, 2, &mut probs);
    });

    assert_eq!(allocs, 0, "MCU INT8 CNN kernels must allocate 0 bytes");
    // Channel 0 had strongly positive signal, channel 1 was negative -> class 0 dominates!
    assert!(
        probs[0] > probs[1],
        "expected class 0 probability > class 1, got {probs:?}"
    );
}

fn build_int8_classifier_tflite() -> Vec<u8> {
    // Model: [1, 2, 2, 3] INT8 input -> AvgPool2d(2x2) -> [1, 1, 1, 3] ->
    // FullyConnected(3 -> 3) -> Softmax -> [1, 3] INT8 probabilities.
    // Weights map Red -> class 0, Green -> class 1, Blue -> class 2.
    let fc_weights: Vec<u8> = vec![
        64u8, 0, 0, // class 0 responds to R
        0, 64, 0, // class 1 responds to G
        0, 0, 64, // class 2 responds to B
    ];
    let fc_bias: Vec<u8> = [0i32, 0, 0]
        .into_iter()
        .flat_map(i32::to_le_bytes)
        .collect();

    let model = TfliteModel {
        version: 3,
        description: "eidos-ml-test-rgb-classifier".to_owned(),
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

#[test]
fn tflite_flatbuffer_round_trip_and_zero_alloc_int8_inference() {
    let bytes = build_int8_classifier_tflite();
    assert_eq!(&bytes[4..8], b"TFL3");

    let mut interp = TfliteInterpreter::from_bytes(&bytes).expect("parse tflite");
    assert_eq!(interp.active_accelerator(), AcceleratorKind::Cpu);
    assert_eq!(interp.inputs().len(), 1);
    assert_eq!(interp.outputs().len(), 1);

    // Feed a bright green 4x4 RGB image through letterbox -> INT8 input tensor!
    let mut rgb = vec![0u8; 4 * 4 * 3];
    for p in rgb.chunks_exact_mut(3) {
        p[0] = 10;
        p[1] = 240;
        p[2] = 15;
    }
    let q_in = interp.inputs()[0].quant;
    let mut in_i8 = [0i8; 2 * 2 * 3];
    letterbox_rgb_to_i8(&rgb, 4, 4, 2, 2, 0, q_in, &mut in_i8);
    let in_bytes = interp.input_bytes_mut(0).unwrap();
    for (s, d) in in_i8.iter().zip(in_bytes.iter_mut()) {
        *d = *s as u8;
    }

    // Warm run.
    interp.run().expect("warm run");

    // Steady-state inference MUST allocate 0 bytes!
    let (allocs, res) = count_allocs(|| {
        for _ in 0..5 {
            interp.run()?;
        }
        Ok::<(), MlError>(())
    });
    res.expect("inference ok");
    assert_eq!(
        allocs, 0,
        "TfliteInterpreter::run() must allocate 0 bytes once loaded, observed {allocs}"
    );

    let out_bytes = interp.output_bytes(0).unwrap();
    let q_out = interp.outputs()[0].quant;
    let p0 = q_out.dequantize_i8(out_bytes[0] as i8);
    let p1 = q_out.dequantize_i8(out_bytes[1] as i8);
    let p2 = q_out.dequantize_i8(out_bytes[2] as i8);
    assert!(
        p1 > p0 && p1 > p2 && p1 > 0.5,
        "green input must classify as class 1, got [{p0:.3}, {p1:.3}, {p2:.3}]"
    );
}

#[test]
fn tflite_edgetpu_custom_op_extracts_payload_and_invokes_npu_delegate() {
    let fake_executable = vec![0xED, 0x6E, 0x70, 0x75, 0x01, 0x02, 0x03, 0x04];
    let model = TfliteModel {
        version: 3,
        description: "coral-edgetpu-compiled".to_owned(),
        opcodes: vec![OpCode {
            builtin: BuiltinOp::Custom,
            custom_code: EDGETPU_CUSTOM_OP.to_owned(),
            version: 1,
        }],
        buffers: vec![Vec::new()],
        subgraphs: vec![TfliteSubgraph {
            name: "main".to_owned(),
            inputs: vec![0],
            outputs: vec![1],
            tensors: vec![
                TfliteTensor {
                    name: "in".to_owned(),
                    shape: vec![1, 4],
                    dtype: DType::I8,
                    buffer: 0,
                    scales: vec![1.0],
                    zero_points: vec![0],
                },
                TfliteTensor {
                    name: "out".to_owned(),
                    shape: vec![1, 4],
                    dtype: DType::I8,
                    buffer: 0,
                    scales: vec![1.0],
                    zero_points: vec![0],
                },
            ],
            operators: vec![TfliteOp {
                opcode_index: 0,
                inputs: vec![0],
                outputs: vec![1],
                options: OpOptions::None,
                custom_options: fake_executable.clone(),
            }],
        }],
    };
    let blob = serialize_tflite(&model);
    let parsed = TfliteModel::from_bytes(&blob).expect("parse edgetpu tflite");
    assert!(parsed.has_edgetpu_ops());
    let delegates = parsed.edgetpu_delegates();
    assert_eq!(delegates.len(), 1);
    assert_eq!(delegates[0].executable_bytes, fake_executable);

    struct MockLemnosNpu {
        invoked: bool,
    }
    impl NpuDelegate for MockLemnosNpu {
        fn name(&self) -> &str {
            "mock-lemnos-npu1"
        }
        fn device_path(&self) -> &str {
            "/dev/apex_0"
        }
        fn invoke(
            &mut self,
            payload: &EdgeTpuDelegatePayload,
            inputs: &[&[u8]],
            outputs: &mut [&mut [u8]],
        ) -> Result<(), MlError> {
            assert_eq!(payload.executable_bytes.len(), 8);
            self.invoked = true;
            for (i, o) in inputs[0].iter().zip(outputs[0].iter_mut()) {
                *o = i.wrapping_add(10);
            }
            Ok(())
        }
    }

    let mut interp =
        TfliteInterpreter::new(parsed, Some(Box::new(MockLemnosNpu { invoked: false })))
            .expect("init with npu delegate");
    assert_eq!(interp.active_accelerator(), AcceleratorKind::Npu);
    interp
        .input_bytes_mut(0)
        .unwrap()
        .copy_from_slice(&[1, 2, 3, 4]);
    interp.run().expect("npu delegate invoke");
    assert_eq!(interp.output_bytes(0).unwrap(), &[11, 12, 13, 14]);
}

/// The interpreter hands a delegate its tensors in place: no copy through scratch buffers and
/// no heap allocation per warm run, so the only copies are the delegate's own into and out of
/// the device's buffers.
#[test]
fn npu_delegate_runs_in_place_with_zero_warm_allocs() {
    const N: usize = 4096;
    let tensor = |name: &str| TfliteTensor {
        name: name.to_owned(),
        shape: vec![1, N],
        dtype: DType::U8,
        buffer: 0,
        scales: vec![1.0],
        zero_points: vec![0],
    };
    let model = TfliteModel {
        version: 3,
        description: "npu-in-place".to_owned(),
        opcodes: vec![OpCode {
            builtin: BuiltinOp::Custom,
            custom_code: EDGETPU_CUSTOM_OP.to_owned(),
            version: 1,
        }],
        buffers: vec![Vec::new()],
        subgraphs: vec![TfliteSubgraph {
            name: "main".to_owned(),
            inputs: vec![0],
            outputs: vec![1],
            tensors: vec![tensor("in"), tensor("out")],
            operators: vec![TfliteOp {
                opcode_index: 0,
                inputs: vec![0],
                outputs: vec![1],
                options: OpOptions::None,
                custom_options: vec![1, 2, 3],
            }],
        }],
    };
    let parsed = TfliteModel::from_bytes(&serialize_tflite(&model)).expect("parse");

    struct AddOne;
    impl NpuDelegate for AddOne {
        fn name(&self) -> &str {
            "add-one"
        }
        fn device_path(&self) -> &str {
            ""
        }
        fn invoke(
            &mut self,
            _payload: &EdgeTpuDelegatePayload,
            inputs: &[&[u8]],
            outputs: &mut [&mut [u8]],
        ) -> Result<(), MlError> {
            assert_eq!((inputs.len(), outputs.len()), (1, 1));
            for (o, i) in outputs[0].iter_mut().zip(inputs[0]) {
                *o = i.wrapping_add(1);
            }
            Ok(())
        }
    }

    let mut interp = TfliteInterpreter::new(parsed, Some(Box::new(AddOne))).expect("init");
    for (k, b) in interp.input_bytes_mut(0).unwrap().iter_mut().enumerate() {
        *b = k as u8;
    }
    interp.run().expect("cold run");
    interp.run().expect("warm-up run");
    let (allocs, ran) = count_allocs(|| (0..16).try_for_each(|_| interp.run()));
    ran.expect("warm runs");
    assert_eq!(allocs, 0, "{allocs} heap allocations over 16 warm NPU runs");
    let out = interp.output_bytes(0).unwrap();
    assert!(
        out.iter()
            .enumerate()
            .all(|(k, &b)| b == (k as u8).wrapping_add(1))
    );

    // An op that names one tensor as both input and output can't be lent in place: refused at
    // construction, never at a run.
    let mut twice = model.clone();
    twice.subgraphs[0].operators[0].outputs = vec![0];
    let parsed = TfliteModel::from_bytes(&serialize_tflite(&twice)).expect("parse");
    assert!(matches!(
        TfliteInterpreter::new(parsed, Some(Box::new(AddOne))),
        Err(MlError::InvalidFormat(_))
    ));
}

#[test]
fn yolov8_and_yolov5_decode_letterbox_nms_and_topk_zero_alloc() {
    // Source frame 1280x720 letterboxed to 640x640 (scale = 0.5, pad_x = 0, pad_y = 140).
    let lb = LetterboxTransform::compute(1280, 720, 640, 640);
    assert!((lb.scale - 0.5).abs() < 1e-6);
    assert!((lb.pad_y - 140.0).abs() < 1e-4);

    // Synthetic YOLOv8 [1, 4 + 3, 16] tensor (3 classes, 16 anchors):
    // - Anchor 0: class 1, conf 0.92 at letterbox center (320, 320), size (100, 100)
    // - Anchor 1: overlapping duplicate class 1, conf 0.78 at (325, 322), size (100, 100) -> suppressed by NMS!
    // - Anchor 2: class 2, conf 0.85 at same box (different class -> kept by class-aware NMS!)
    // - Anchor 3: low conf 0.10 -> filtered out!
    let n = 16usize;
    let c = 3usize;
    let mut tensor = vec![0.0f32; (4 + c) * n];
    let set_anchor =
        |t: &mut [f32], i: usize, cx: f32, cy: f32, bw: f32, bh: f32, cls: usize, conf: f32| {
            t[i] = cx;
            t[n + i] = cy;
            t[2 * n + i] = bw;
            t[3 * n + i] = bh;
            t[(4 + cls) * n + i] = conf;
        };
    set_anchor(&mut tensor, 0, 320.0, 320.0, 100.0, 100.0, 1, 0.92);
    set_anchor(&mut tensor, 1, 325.0, 322.0, 100.0, 100.0, 1, 0.78);
    set_anchor(&mut tensor, 2, 320.0, 320.0, 100.0, 100.0, 2, 0.85);
    set_anchor(&mut tensor, 3, 100.0, 200.0, 40.0, 40.0, 0, 0.10);

    let mut scratch: Vec<Detection2d> = Vec::with_capacity(16);
    let mut out: Vec<Detection2d> = Vec::with_capacity(16);

    let (allocs, _) = count_allocs(|| {
        decode_yolo_f32_into(
            &tensor,
            &[1, 4 + c, n],
            YoloFormat::Auto,
            lb,
            0.25,
            0.45,
            32,
            &mut scratch,
            &mut out,
        );
    });
    assert_eq!(
        allocs, 0,
        "YOLO decode + NMS must allocate 0 bytes once warm"
    );
    assert_eq!(out.len(), 2, "expected 2 surviving detections, got {out:?}");
    assert_eq!(out[0].class_id, 1);
    assert!((out[0].confidence - 0.92).abs() < 1e-6);
    // Letterbox [270, 270, 370, 370] -> source [(270-0)/0.5, (270-140)/0.5] = [540, 260, 740, 460].
    assert!((out[0].x1 - 540.0).abs() < 1e-3);
    assert!((out[0].y1 - 260.0).abs() < 1e-3);
    assert!((out[0].x2 - 740.0).abs() < 1e-3);
    assert!((out[0].y2 - 460.0).abs() < 1e-3);
    assert_eq!(out[1].class_id, 2);

    // Top-K classification decode (0 warm allocs).
    let logits = [0.2f32, 3.5, -1.0, 2.1, 0.5];
    let mut topk: Vec<ClassScore> = Vec::with_capacity(3);
    let (topk_allocs, _) = count_allocs(|| {
        decode_topk_f32_into(&logits, 3, true, &mut topk);
    });
    assert_eq!(topk_allocs, 0);
    assert_eq!(topk.len(), 3);
    assert_eq!(topk[0].class_id, 1);
    assert_eq!(topk[1].class_id, 3);
    assert_eq!(topk[2].class_id, 4);
    assert!(topk[0].confidence > 0.7);
}

#[test]
fn tflite_u8_and_yolo_ops_execute_with_zero_warm_allocs() {
    // Build a synthetic graph exercising U8 Quantize/Pad/ResizeNN/StridedSlice/
    // Concatenation (with requant)/Transpose/Mul (broadcast)/Sub/Logistic/Dequantize.
    let i32_bytes =
        |vals: &[i32]| -> Vec<u8> { vals.iter().flat_map(|&v| v.to_le_bytes()).collect() };
    let model = TfliteModel {
        version: 3,
        description: "u8-and-yolo-ops".to_owned(),
        opcodes: vec![
            OpCode {
                builtin: BuiltinOp::Pad,
                custom_code: String::new(),
                version: 1,
            },
            OpCode {
                builtin: BuiltinOp::ResizeNearestNeighbor,
                custom_code: String::new(),
                version: 1,
            },
            OpCode {
                builtin: BuiltinOp::StridedSlice,
                custom_code: String::new(),
                version: 1,
            },
            OpCode {
                builtin: BuiltinOp::Logistic,
                custom_code: String::new(),
                version: 1,
            },
            OpCode {
                builtin: BuiltinOp::Mul,
                custom_code: String::new(),
                version: 1,
            },
            OpCode {
                builtin: BuiltinOp::Concatenation,
                custom_code: String::new(),
                version: 1,
            },
            OpCode {
                builtin: BuiltinOp::Transpose,
                custom_code: String::new(),
                version: 1,
            },
            OpCode {
                builtin: BuiltinOp::Sub,
                custom_code: String::new(),
                version: 1,
            },
            OpCode {
                builtin: BuiltinOp::Dequantize,
                custom_code: String::new(),
                version: 1,
            },
        ],
        buffers: vec![
            Vec::new(),                           // 0: dynamic
            i32_bytes(&[0, 0, 0, 1, 0, 1, 0, 0]), // 1: pad [1,1,1,2] -> [1,2,2,2]
            i32_bytes(&[4, 4]),                   // 2: resize target 4x4
            i32_bytes(&[0, 0, 0, 0]),             // 3: slice begin
            i32_bytes(&[1, 4, 4, 1]),             // 4: slice end (ch 0..1)
            i32_bytes(&[1, 1, 1, 1]),             // 5: slice strides
            vec![200u8],                          // 6: U8 scalar for broadcast Mul
            i32_bytes(&[0, 3, 1, 2]),             // 7: perm NHWC -> NCHW
            vec![128u8],                          // 8: U8 zero scalar for Sub
        ],
        subgraphs: vec![TfliteSubgraph {
            name: "main".to_owned(),
            inputs: vec![0],
            outputs: vec![16],
            tensors: vec![
                // 0: input [1, 1, 1, 2] U8 (zp=128, scale=1/128)
                TfliteTensor {
                    name: "in".into(),
                    shape: vec![1, 1, 1, 2],
                    dtype: DType::U8,
                    buffer: 0,
                    scales: vec![1.0 / 128.0],
                    zero_points: vec![128],
                },
                // 1: paddings [4, 2] I32
                TfliteTensor {
                    name: "pads".into(),
                    shape: vec![4, 2],
                    dtype: DType::I32,
                    buffer: 1,
                    scales: vec![],
                    zero_points: vec![],
                },
                // 2: padded [1, 2, 2, 2] U8
                TfliteTensor {
                    name: "padded".into(),
                    shape: vec![1, 2, 2, 2],
                    dtype: DType::U8,
                    buffer: 0,
                    scales: vec![1.0 / 128.0],
                    zero_points: vec![128],
                },
                // 3: resize size [2] I32
                TfliteTensor {
                    name: "size".into(),
                    shape: vec![2],
                    dtype: DType::I32,
                    buffer: 2,
                    scales: vec![],
                    zero_points: vec![],
                },
                // 4: resized [1, 4, 4, 2] U8
                TfliteTensor {
                    name: "resized".into(),
                    shape: vec![1, 4, 4, 2],
                    dtype: DType::U8,
                    buffer: 0,
                    scales: vec![1.0 / 128.0],
                    zero_points: vec![128],
                },
                // 5,6,7: slice begin/end/strides
                TfliteTensor {
                    name: "sb".into(),
                    shape: vec![4],
                    dtype: DType::I32,
                    buffer: 3,
                    scales: vec![],
                    zero_points: vec![],
                },
                TfliteTensor {
                    name: "se".into(),
                    shape: vec![4],
                    dtype: DType::I32,
                    buffer: 4,
                    scales: vec![],
                    zero_points: vec![],
                },
                TfliteTensor {
                    name: "ss".into(),
                    shape: vec![4],
                    dtype: DType::I32,
                    buffer: 5,
                    scales: vec![],
                    zero_points: vec![],
                },
                // 8: sliced [1, 4, 4, 1] U8
                TfliteTensor {
                    name: "sliced".into(),
                    shape: vec![1, 4, 4, 1],
                    dtype: DType::U8,
                    buffer: 0,
                    scales: vec![1.0 / 128.0],
                    zero_points: vec![128],
                },
                // 9: sig [1, 4, 4, 1] U8 (scale=1/256, zp=0)
                TfliteTensor {
                    name: "sig".into(),
                    shape: vec![1, 4, 4, 1],
                    dtype: DType::U8,
                    buffer: 0,
                    scales: vec![1.0 / 256.0],
                    zero_points: vec![0],
                },
                // 10: scalar U8 []
                TfliteTensor {
                    name: "sc".into(),
                    shape: vec![],
                    dtype: DType::U8,
                    buffer: 6,
                    scales: vec![1.0 / 128.0],
                    zero_points: vec![128],
                },
                // 11: mulled [1, 4, 4, 1] U8
                TfliteTensor {
                    name: "mulled".into(),
                    shape: vec![1, 4, 4, 1],
                    dtype: DType::U8,
                    buffer: 0,
                    scales: vec![1.0 / 128.0],
                    zero_points: vec![128],
                },
                // 12: concat [1, 4, 4, 2] U8 (combines sig + mulled with different quant!)
                TfliteTensor {
                    name: "cat".into(),
                    shape: vec![1, 4, 4, 2],
                    dtype: DType::U8,
                    buffer: 0,
                    scales: vec![1.0 / 128.0],
                    zero_points: vec![128],
                },
                // 13: perm [4] I32
                TfliteTensor {
                    name: "perm".into(),
                    shape: vec![4],
                    dtype: DType::I32,
                    buffer: 7,
                    scales: vec![],
                    zero_points: vec![],
                },
                // 14: transposed [1, 2, 4, 4] U8
                TfliteTensor {
                    name: "tr".into(),
                    shape: vec![1, 2, 4, 4],
                    dtype: DType::U8,
                    buffer: 0,
                    scales: vec![1.0 / 128.0],
                    zero_points: vec![128],
                },
                // 15: sub_zero [] U8 + subbed [1, 2, 4, 4] U8 -> actually reuse tensor 15 as zero, 16 as F32 out
                TfliteTensor {
                    name: "z".into(),
                    shape: vec![],
                    dtype: DType::U8,
                    buffer: 8,
                    scales: vec![1.0 / 128.0],
                    zero_points: vec![128],
                },
                // 16: final F32 [1, 2, 4, 4]
                TfliteTensor {
                    name: "out".into(),
                    shape: vec![1, 2, 4, 4],
                    dtype: DType::F32,
                    buffer: 0,
                    scales: vec![],
                    zero_points: vec![],
                },
                // 17: subbed [1, 2, 4, 4] U8
                TfliteTensor {
                    name: "subbed".into(),
                    shape: vec![1, 2, 4, 4],
                    dtype: DType::U8,
                    buffer: 0,
                    scales: vec![1.0 / 128.0],
                    zero_points: vec![128],
                },
            ],
            operators: vec![
                TfliteOp {
                    opcode_index: 0,
                    inputs: vec![0, 1],
                    outputs: vec![2],
                    options: OpOptions::None,
                    custom_options: vec![],
                },
                TfliteOp {
                    opcode_index: 1,
                    inputs: vec![2, 3],
                    outputs: vec![4],
                    options: OpOptions::ResizeNearestNeighbor {
                        align_corners: false,
                        half_pixel_centers: true,
                    },
                    custom_options: vec![],
                },
                TfliteOp {
                    opcode_index: 2,
                    inputs: vec![4, 5, 6, 7],
                    outputs: vec![8],
                    options: OpOptions::StridedSlice {
                        begin_mask: 7,
                        end_mask: 7,
                        ellipsis_mask: 0,
                        new_axis_mask: 0,
                        shrink_axis_mask: 0,
                    },
                    custom_options: vec![],
                },
                TfliteOp {
                    opcode_index: 3,
                    inputs: vec![8],
                    outputs: vec![9],
                    options: OpOptions::None,
                    custom_options: vec![],
                },
                TfliteOp {
                    opcode_index: 4,
                    inputs: vec![9, 10],
                    outputs: vec![11],
                    options: OpOptions::ActivationOnly(FusedActivation::None),
                    custom_options: vec![],
                },
                TfliteOp {
                    opcode_index: 5,
                    inputs: vec![9, 11],
                    outputs: vec![12],
                    options: OpOptions::Concatenation {
                        axis: 3,
                        activation: FusedActivation::None,
                    },
                    custom_options: vec![],
                },
                TfliteOp {
                    opcode_index: 6,
                    inputs: vec![12, 13],
                    outputs: vec![14],
                    options: OpOptions::None,
                    custom_options: vec![],
                },
                TfliteOp {
                    opcode_index: 7,
                    inputs: vec![14, 15],
                    outputs: vec![17],
                    options: OpOptions::ActivationOnly(FusedActivation::None),
                    custom_options: vec![],
                },
                TfliteOp {
                    opcode_index: 8,
                    inputs: vec![17],
                    outputs: vec![16],
                    options: OpOptions::None,
                    custom_options: vec![],
                },
            ],
        }],
    };
    let blob = serialize_tflite(&model);
    let mut interp = TfliteInterpreter::from_bytes(&blob).expect("load u8+yolo ops model");
    interp
        .input_bytes_mut(0)
        .unwrap()
        .copy_from_slice(&[255, 128]);
    interp.run().expect("warm run");
    let (allocs, res) = count_allocs(|| {
        for _ in 0..5 {
            interp.run()?;
        }
        Ok::<(), MlError>(())
    });
    res.expect("steady run");
    assert_eq!(
        allocs, 0,
        "U8 + YOLO ops must allocate 0 bytes warm, got {allocs}"
    );
    let out_bytes = interp.output_bytes(0).unwrap();
    let out_f32: Vec<f32> = out_bytes
        .chunks_exact(4)
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect();
    assert_eq!(out_f32.len(), 32);
    // Channel 0 (sig(1.0) ≈ 0.731 at top-left 2x2) > 0.6; Channel 1 (sig * (72/128) ≈ 0.41) > 0.3.
    assert!(
        out_f32[0] > 0.65 && out_f32[0] < 0.80,
        "ch0[0]={}",
        out_f32[0]
    );
    assert!(
        out_f32[16] > 0.30 && out_f32[16] < 0.50,
        "ch1[0]={}",
        out_f32[16]
    );
}

#[test]
fn blocked_conv2d_and_depthwise_match_reference_across_odd_shapes_and_zero_points() {
    // Non-multiple-of-4 channels (in_c=19, out_c=13), stride=2, pad=1, non-zero weight_zp.
    let p = Conv2dParams {
        in_h: 9,
        in_w: 11,
        in_c: 19,
        out_h: 5,
        out_w: 6,
        out_c: 13,
        k_h: 3,
        k_w: 3,
        stride_h: 2,
        stride_w: 2,
        pad_h: 1,
        pad_w: 1,
        dilation_h: 1,
        dilation_w: 1,
        in_zp: -17,
        weight_zp: 5,
        out_zp: -3,
        act_min: -120,
        act_max: 120,
    };
    let input: Vec<i8> = (0..p.in_h * p.in_w * p.in_c)
        .map(|i| ((i as i32 * 37 + 11) % 200 - 100) as i8)
        .collect();
    let weights: Vec<i8> = (0..p.out_c * p.k_h * p.k_w * p.in_c)
        .map(|i| ((i as i32 * 23 - 7) % 100 - 50) as i8)
        .collect();
    let bias: Vec<i32> = (0..p.out_c).map(|i| (i as i32 - 6) * 250).collect();
    let mults = [quantize_multiplier(0.0025)];
    let mut got = vec![0i8; p.out_h * p.out_w * p.out_c];
    conv2d_i8(&input, &weights, Some(&bias), &mults, &p, &mut got);

    // Naive reference
    let filter_stride = p.k_h * p.k_w * p.in_c;
    let mut expected = vec![0i8; got.len()];
    for oy in 0..p.out_h {
        let iy0 = (oy * p.stride_h) as isize - p.pad_h as isize;
        for ox in 0..p.out_w {
            let ix0 = (ox * p.stride_w) as isize - p.pad_w as isize;
            for oc in 0..p.out_c {
                let mut acc = bias[oc];
                for ky in 0..p.k_h {
                    let iy = iy0 + ky as isize;
                    if iy < 0 || iy >= p.in_h as isize {
                        continue;
                    }
                    for kx in 0..p.k_w {
                        let ix = ix0 + kx as isize;
                        if ix < 0 || ix >= p.in_w as isize {
                            continue;
                        }
                        for ic in 0..p.in_c {
                            let a = i32::from(
                                input[(iy as usize * p.in_w + ix as usize) * p.in_c + ic],
                            ) - p.in_zp;
                            let w = i32::from(
                                weights[oc * filter_stride + (ky * p.k_w + kx) * p.in_c + ic],
                            ) - p.weight_zp;
                            acc += a * w;
                        }
                    }
                }
                let scaled = eidos_ml::quant::multiply_by_quantized_multiplier(acc, mults[0]);
                expected[(oy * p.out_w + ox) * p.out_c + oc] =
                    (scaled + p.out_zp).clamp(i32::from(p.act_min), i32::from(p.act_max)) as i8;
            }
        }
    }
    assert_eq!(got, expected, "conv2d_i8 blocked output must be bit-exact");

    // Also verify 1x1 pointwise with non-multiple-of-4 channels and pixels.
    let pw_p = Conv2dParams {
        in_h: 5,
        in_w: 7,
        in_c: 19,
        out_h: 5,
        out_w: 7,
        out_c: 13,
        k_h: 1,
        k_w: 1,
        stride_h: 1,
        stride_w: 1,
        pad_h: 0,
        pad_w: 0,
        dilation_h: 1,
        dilation_w: 1,
        in_zp: -17,
        weight_zp: 5,
        out_zp: -3,
        act_min: -120,
        act_max: 120,
    };
    let pw_in = &input[..pw_p.in_h * pw_p.in_w * pw_p.in_c];
    let pw_w = &weights[..pw_p.out_c * pw_p.in_c];
    let mut pw_got = vec![0i8; pw_p.out_h * pw_p.out_w * pw_p.out_c];
    conv2d_i8(pw_in, pw_w, Some(&bias), &mults, &pw_p, &mut pw_got);
    let mut pw_exp = vec![0i8; pw_got.len()];
    for pix in 0..(pw_p.out_h * pw_p.out_w) {
        for oc in 0..pw_p.out_c {
            let mut acc = bias[oc];
            for ic in 0..pw_p.in_c {
                acc += (i32::from(pw_in[pix * pw_p.in_c + ic]) - pw_p.in_zp)
                    * (i32::from(pw_w[oc * pw_p.in_c + ic]) - pw_p.weight_zp);
            }
            let scaled = eidos_ml::quant::multiply_by_quantized_multiplier(acc, mults[0]);
            pw_exp[pix * pw_p.out_c + oc] = (scaled + pw_p.out_zp)
                .clamp(i32::from(pw_p.act_min), i32::from(pw_p.act_max))
                as i8;
        }
    }
    assert_eq!(pw_got, pw_exp, "pointwise_conv2d_i8 must be bit-exact");

    // Also verify depthwise_conv2d_i8 with dm=1 and non-multiple-of-8 channels (19).
    let dw_p = DepthwiseConv2dParams {
        in_h: 9,
        in_w: 11,
        in_c: 19,
        out_h: 5,
        out_w: 6,
        depth_multiplier: 1,
        k_h: 3,
        k_w: 3,
        stride_h: 2,
        stride_w: 2,
        pad_h: 1,
        pad_w: 1,
        in_zp: -17,
        weight_zp: 5,
        out_zp: -3,
        act_min: -120,
        act_max: 120,
    };
    let dw_w = &weights[..dw_p.k_h * dw_p.k_w * dw_p.in_c];
    let dw_b: Vec<i32> = (0..dw_p.in_c).map(|i| (i as i32 - 9) * 100).collect();
    let mut dw_got = vec![0i8; dw_p.out_h * dw_p.out_w * dw_p.in_c];
    depthwise_conv2d_i8(&input, dw_w, Some(&dw_b), &mults, &dw_p, &mut dw_got);
    let mut dw_exp = vec![0i8; dw_got.len()];
    for oy in 0..dw_p.out_h {
        let iy0 = (oy * dw_p.stride_h) as isize - dw_p.pad_h as isize;
        for ox in 0..dw_p.out_w {
            let ix0 = (ox * dw_p.stride_w) as isize - dw_p.pad_w as isize;
            for ic in 0..dw_p.in_c {
                let mut acc = dw_b[ic];
                for ky in 0..dw_p.k_h {
                    let iy = iy0 + ky as isize;
                    if iy < 0 || iy >= dw_p.in_h as isize {
                        continue;
                    }
                    for kx in 0..dw_p.k_w {
                        let ix = ix0 + kx as isize;
                        if ix < 0 || ix >= dw_p.in_w as isize {
                            continue;
                        }
                        acc += (i32::from(
                            input[(iy as usize * dw_p.in_w + ix as usize) * dw_p.in_c + ic],
                        ) - dw_p.in_zp)
                            * (i32::from(dw_w[(ky * dw_p.k_w + kx) * dw_p.in_c + ic])
                                - dw_p.weight_zp);
                    }
                }
                let scaled = eidos_ml::quant::multiply_by_quantized_multiplier(acc, mults[0]);
                dw_exp[(oy * dw_p.out_w + ox) * dw_p.in_c + ic] = (scaled + dw_p.out_zp)
                    .clamp(i32::from(dw_p.act_min), i32::from(dw_p.act_max))
                    as i8;
            }
        }
    }
    assert_eq!(dw_got, dw_exp, "depthwise_conv2d_i8 dm=1 must be bit-exact");
}

/// An SSD-form graph that is only the `TFLite_Detection_PostProcess` op: I8 box encodings and
/// U8 class scores as graph inputs, U8-quantized constant anchors, and four float outputs
/// whose shapes the model leaves empty (as converters write them).
fn build_quantized_postprocess_model(regular: bool) -> TfliteModel {
    let params = DetectionPostProcessParams {
        max_detections: 3,
        max_classes_per_detection: 1,
        detections_per_class: 2,
        use_regular_nms: regular,
        nms_score_threshold: 0.1,
        nms_iou_threshold: 0.5,
        num_classes: 2,
        y_scale: 10.0,
        x_scale: 10.0,
        h_scale: 5.0,
        w_scale: 5.0,
    };
    // Anchors (ycenter, xcenter, h, w) in steps of 0.05: 0 and 1 overlap (IoU 0.6), 2 and 3
    // a little (IoU ~0.13), 4 is apart.
    let anchors_q: Vec<u8> = vec![
        5, 5, 4, 4, //
        5, 6, 4, 4, //
        15, 15, 4, 4, //
        15, 18, 4, 4, //
        10, 10, 2, 2,
    ];
    let tensor =
        |name: &str, shape: Vec<usize>, dtype, buffer, q: Option<(f32, i32)>| TfliteTensor {
            name: name.to_owned(),
            shape,
            dtype,
            buffer,
            scales: q.map(|(s, _)| vec![s]).unwrap_or_default(),
            zero_points: q.map(|(_, z)| vec![z]).unwrap_or_default(),
        };
    TfliteModel {
        version: 3,
        description: "ssd postprocess".to_owned(),
        opcodes: vec![OpCode {
            builtin: BuiltinOp::Custom,
            custom_code: DETECTION_POSTPROCESS_CUSTOM_OP.to_owned(),
            version: 1,
        }],
        buffers: vec![Vec::new(), anchors_q],
        subgraphs: vec![TfliteSubgraph {
            name: "main".to_owned(),
            inputs: vec![0, 1],
            outputs: vec![3, 4, 5, 6],
            tensors: vec![
                tensor("enc", vec![1, 5, 4], DType::I8, 0, Some((0.1, -3))),
                tensor(
                    "scores",
                    vec![1, 5, 3],
                    DType::U8,
                    0,
                    Some((1.0 / 256.0, 0)),
                ),
                tensor("anchors", vec![5, 4], DType::U8, 1, Some((0.05, 0))),
                tensor("boxes", vec![], DType::F32, 0, None),
                tensor("classes", vec![], DType::F32, 0, None),
                tensor("scores_out", vec![], DType::F32, 0, None),
                tensor("count", vec![], DType::F32, 0, None),
            ],
            operators: vec![TfliteOp {
                opcode_index: 0,
                inputs: vec![0, 1, 2],
                outputs: vec![3, 4, 5, 6],
                options: OpOptions::None,
                custom_options: detection_postprocess_options(&params),
            }],
        }],
    }
}

fn f32_values(bytes: &[u8]) -> Vec<f32> {
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| f32::from_le_bytes(*c))
        .collect()
}

#[test]
fn detection_postprocess_runs_on_quantized_inputs_with_zero_warm_allocs() {
    // Encodings: all zero (the I8 zero point, -3) except anchor 2's ty = 1.0 (q 7), which
    // moves its centre down by ha / 10 = 0.02.
    let mut enc = [-3i8; 20];
    enc[8] = 7;
    // Background, class 0, class 1 per anchor, in 1/256 steps.
    let scores: [u8; 15] = [0, 230, 77, 0, 205, 179, 0, 51, 154, 0, 128, 102, 0, 13, 5];
    for (regular, want_classes, want_scores, want_box2) in [
        // Fast: best class per anchor; anchor 1 overlaps 0 and goes, 4 is under 0.1.
        (false, [0.0, 1.0, 0.0], [230, 154, 128], 1usize),
        // Regular: class 0 keeps anchors 0 and 3, class 1 keeps 1 and 2 (0 suppressed).
        (true, [0.0, 1.0, 1.0], [230, 179, 154], 2usize),
    ] {
        let blob = serialize_tflite(&build_quantized_postprocess_model(regular));
        let model = TfliteModel::from_bytes(&blob).expect("parse");
        assert_eq!(model.detection_postprocess_outputs(), Some([0, 1, 2, 3]));
        let mut interp = TfliteInterpreter::new(model, None).expect("interpreter");
        let shapes: Vec<_> = interp.outputs().iter().map(|o| o.shape.clone()).collect();
        assert_eq!(shapes, [vec![1, 3, 4], vec![1, 3], vec![1, 3], vec![1]]);
        for (d, &q) in interp.input_bytes_mut(0).unwrap().iter_mut().zip(&enc) {
            *d = q as u8;
        }
        interp.input_bytes_mut(1).unwrap().copy_from_slice(&scores);
        interp.run().expect("first run");
        let (allocs, r) = count_allocs(|| interp.run());
        r.expect("warm run");
        assert_eq!(
            allocs, 0,
            "warm detection postprocess allocated {allocs} times"
        );

        let boxes = f32_values(interp.output_bytes(0).unwrap());
        let classes = f32_values(interp.output_bytes(1).unwrap());
        let got_scores = f32_values(interp.output_bytes(2).unwrap());
        let count = f32_values(interp.output_bytes(3).unwrap());
        assert_eq!(count, [3.0], "regular={regular}");
        assert_eq!(classes, want_classes, "regular={regular}");
        let want: Vec<f32> = want_scores.iter().map(|&q| q as f32 / 256.0).collect();
        assert_eq!(got_scores, want, "regular={regular}");
        // Anchor 0 decodes to itself; anchor 2 moved down by 0.02.
        let close = |a: &[f32], b: [f32; 4]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-5);
        assert!(close(&boxes[..4], [0.15, 0.15, 0.35, 0.35]), "{boxes:?}");
        let b2 = &boxes[want_box2 * 4..want_box2 * 4 + 4];
        assert!(close(b2, [0.67, 0.65, 0.87, 0.85]), "{boxes:?}");
    }
}

#[test]
fn detection_postprocess_with_bad_options_or_shapes_is_refused_at_load() {
    let mut model = build_quantized_postprocess_model(false);
    model.subgraphs[0].operators[0].custom_options = vec![1, 2, 3];
    assert!(matches!(
        TfliteInterpreter::new(model, None),
        Err(MlError::InvalidFormat(_))
    ));
    let mut model = build_quantized_postprocess_model(false);
    model.subgraphs[0].tensors[1].shape = vec![1, 5, 4];
    assert!(matches!(
        TfliteInterpreter::new(model, None),
        Err(MlError::InvalidFormat(_))
    ));
    let mut model = build_quantized_postprocess_model(false);
    model.subgraphs[0].tensors[4].dtype = DType::I32;
    assert!(TfliteInterpreter::new(model, None).is_err());
}

/// A published SSD-form model's file (`name`), from the path in the env var `var`. `None`, with
/// a note, when `var` is unset: the files are not in the repo.
#[allow(clippy::print_stdout)]
fn published_model(var: &str, name: &str) -> Option<Vec<u8>> {
    let Ok(path) = std::env::var(var) else {
        println!("skipped: set {var} to the path of {name} to run this test");
        return None;
    };
    Some(std::fs::read(&path).unwrap_or_else(|e| panic!("{var}={path}: {e}")))
}

/// Runs a published CPU SSD-form model on a synthetic image (a grey ramp), checks the
/// detections are well formed and a warm run allocates nothing, and returns them.
fn run_published_cpu_detector(bytes: &[u8], slots: usize) -> (usize, Vec<f32>, Vec<f32>, Vec<f32>) {
    let model = TfliteModel::from_bytes(bytes).expect("parse");
    assert!(!model.has_edgetpu_ops());
    let map = model
        .detection_postprocess_outputs()
        .expect("postprocess outputs");
    let mut interp = TfliteInterpreter::new(model, None).expect("interpreter");
    assert_eq!(interp.active_accelerator(), AcceleratorKind::Cpu);
    assert_eq!(interp.outputs()[map[0]].shape, [1, slots, 4]);
    assert_eq!(interp.outputs()[map[3]].shape, [1]);
    let input = interp.input_bytes_mut(0).unwrap();
    let n = input.len();
    for (i, d) in input.iter_mut().enumerate() {
        *d = (i * 255 / n) as u8;
    }
    interp.run().expect("cold run");
    let (allocs, r) = count_allocs(|| interp.run());
    r.expect("warm run");
    assert_eq!(
        allocs, 0,
        "a warm SSD-form model run allocated {allocs} times"
    );
    let boxes = f32_values(interp.output_bytes(map[0]).unwrap());
    let classes = f32_values(interp.output_bytes(map[1]).unwrap());
    let scores = f32_values(interp.output_bytes(map[2]).unwrap());
    let count = f32_values(interp.output_bytes(map[3]).unwrap())[0] as usize;
    assert!(count <= slots);
    for i in 0..count {
        assert!((0.0..=1.0).contains(&scores[i]), "score {}", scores[i]);
        assert!(i == 0 || scores[i] <= scores[i - 1], "scores best first");
        assert!((0.0..90.0).contains(&classes[i]) && classes[i].fract() == 0.0);
        let b = &boxes[i * 4..i * 4 + 4];
        assert!(
            b.iter().all(|v| v.is_finite()) && b[0] < b[2] && b[1] < b[3],
            "{b:?}"
        );
    }
    (count, boxes, classes, scores)
}

#[test]
#[allow(clippy::print_stdout)]
fn published_ssd_mobilenet_v2_runs_on_the_cpu() {
    let Some(bytes) = published_model(
        "EIDOS_SSD_MODEL",
        "ssd_mobilenet_v2_coco_quant_postprocess.tflite",
    ) else {
        return;
    };
    let (count, _, classes, scores) = run_published_cpu_detector(&bytes, 20);
    println!(
        "ssd_mobilenet_v2 on a grey ramp: {count} detections, best {:?}",
        classes.iter().zip(&scores).take(3).collect::<Vec<_>>()
    );
}

#[test]
#[allow(clippy::print_stdout)]
fn published_efficientdet_lite0_runs_on_the_cpu() {
    let Some(bytes) = published_model("EIDOS_EFFDET_MODEL", "efficientdet_lite0_320_ptq.tflite")
    else {
        return;
    };
    let (count, _, classes, scores) = run_published_cpu_detector(&bytes, 25);
    println!(
        "efficientdet_lite0 on a grey ramp: {count} detections, best {:?}",
        classes.iter().zip(&scores).take(3).collect::<Vec<_>>()
    );
}

#[test]
fn published_edgetpu_detectors_load_and_refuse_to_run_without_a_delegate() {
    for (var, name, slots) in [
        (
            "EIDOS_SSD_EDGETPU_MODEL",
            "ssd_mobilenet_v2_coco_quant_postprocess_edgetpu.tflite",
            20,
        ),
        (
            "EIDOS_EFFDET_EDGETPU_MODEL",
            "efficientdet_lite0_320_ptq_edgetpu.tflite",
            25,
        ),
    ] {
        let Some(bytes) = published_model(var, name) else {
            continue;
        };
        let model = TfliteModel::from_bytes(&bytes).expect("parse");
        assert!(model.has_edgetpu_ops());
        assert_eq!(model.edgetpu_delegates().len(), 1);
        assert_eq!(model.detection_postprocess_outputs(), Some([0, 1, 2, 3]));
        let mut interp = TfliteInterpreter::new(model, None).expect("an Edge TPU model loads");
        assert_eq!(interp.active_accelerator(), AcceleratorKind::Cpu);
        assert_eq!(interp.outputs()[0].shape, [1, slots, 4]);
        assert!(matches!(interp.run(), Err(MlError::NpuUnavailable(_))));
    }
}

/// A one-op `RELU`/`RELU6` model from `dtype` (scale 0.5, zero point `zp_in`) to `dtype` (scale
/// 0.25, zero point `zp_out`): the output requantizes.
fn requant_relu_model(op: BuiltinOp, dtype: DType, zp_in: i32, zp_out: i32) -> TfliteModel {
    let t = |name: &str, scale: f32, zp: i32| TfliteTensor {
        name: name.to_owned(),
        shape: vec![1, 256],
        dtype,
        buffer: 0,
        scales: vec![scale],
        zero_points: vec![zp],
    };
    TfliteModel {
        version: 3,
        description: "requantizing relu".to_owned(),
        opcodes: vec![OpCode {
            builtin: op,
            custom_code: String::new(),
            version: 1,
        }],
        buffers: vec![Vec::new()],
        subgraphs: vec![TfliteSubgraph {
            name: "main".to_owned(),
            inputs: vec![0],
            outputs: vec![1],
            tensors: vec![t("in", 0.5, zp_in), t("out", 0.25, zp_out)],
            operators: vec![TfliteOp {
                opcode_index: 0,
                inputs: vec![0],
                outputs: vec![1],
                options: OpOptions::None,
                custom_options: Vec::new(),
            }],
        }],
    }
}

#[test]
fn relu_requantizes_when_the_output_quantization_differs() {
    for (op, dtype, zp_in, zp_out) in [
        (BuiltinOp::Relu, DType::I8, -5, -128),
        (BuiltinOp::Relu6, DType::I8, 3, -100),
        (BuiltinOp::Relu, DType::U8, 120, 0),
        (BuiltinOp::Relu6, DType::U8, 128, 10),
    ] {
        let model = requant_relu_model(op, dtype, zp_in, zp_out);
        let mut interp = TfliteInterpreter::new(model, None).expect("interpreter");
        let (lo, hi) = if dtype == DType::U8 {
            (0, 255)
        } else {
            (-128, 127)
        };
        for (i, d) in interp.input_bytes_mut(0).unwrap().iter_mut().enumerate() {
            *d = i as u8;
        }
        interp.run().expect("run");
        let out = interp.output_bytes(0).unwrap();
        for (i, &got) in out.iter().enumerate() {
            let q = if dtype == DType::U8 {
                i as i32
            } else {
                i32::from(i as u8 as i8)
            };
            // The real value is (q - zp_in) * 0.5; on the output's 0.25 grid that is
            // 2 (q - zp_in), exact, so no rounding question arises.
            let top = if op == BuiltinOp::Relu6 {
                zp_out + 24
            } else {
                hi
            };
            let want = (zp_out + 2 * (q - zp_in)).clamp(zp_out.max(lo), top.min(hi));
            let got = if dtype == DType::U8 {
                i32::from(got)
            } else {
                i32::from(got as i8)
            };
            assert_eq!(got, want, "{op:?} {dtype:?} input {q}");
        }
    }
}

/// MiDaS v2.1 small, fully integer (uint8 RGB in, uint8 inverse relative depth out), on a
/// synthetic scene: sky above a perspective checkerboard floor with a box standing on it.
/// Checks the ops it covers, the output, that the floor's inverse depth grows toward the
/// camera, and that a warm run allocates nothing.
#[test]
#[allow(clippy::print_stdout)]
fn published_midas_small_int8_runs_end_to_end() {
    let Some(bytes) = published_model("EIDOS_MIDAS_INT8_MODEL", "midas_v21_small_256_int8.tflite")
    else {
        return;
    };
    let model = TfliteModel::from_bytes(&bytes).expect("parse");
    let used: Vec<BuiltinOp> = model.opcodes.iter().map(|c| c.builtin).collect();
    for op in [
        BuiltinOp::Conv2d,
        BuiltinOp::Add,
        BuiltinOp::DepthwiseConv2d,
        BuiltinOp::Relu,
        BuiltinOp::Pad,
        BuiltinOp::ResizeBilinear,
        BuiltinOp::Mul,
        BuiltinOp::Quantize,
        BuiltinOp::Sub,
    ] {
        assert!(used.contains(&op), "{op:?} not in the model");
    }
    let sg = &model.subgraphs[0];
    for op in &sg.operators {
        for &t in op.inputs.iter().take(1).chain(&op.outputs) {
            let dt = sg.tensors[t as usize].dtype;
            assert!(matches!(dt, DType::I8 | DType::U8), "{dt:?} activation");
        }
    }
    let mut interp = TfliteInterpreter::new(model, None).expect("interpreter");
    assert_eq!(interp.inputs()[0].shape, [1, 256, 256, 3]);
    assert_eq!(interp.inputs()[0].dtype, DType::U8);
    let out_t = &interp.outputs()[0];
    assert_eq!(out_t.shape, [1, 256, 256, 1]);
    assert_eq!(out_t.dtype, DType::U8);
    let q = out_t.quant;
    assert!((q.scale - 6.496).abs() < 1e-3 && q.zero_point == 0, "{q:?}");

    const HORIZON: usize = 90;
    let input = interp.input_bytes_mut(0).unwrap();
    for y in 0..256 {
        for x in 0..256 {
            let rgb: [f32; 3] = if (150..215).contains(&y) && (60..110).contains(&x) {
                [0.7, 0.2, 0.2]
            } else if (130..150).contains(&y) && (60..110).contains(&x) {
                [0.9, 0.4, 0.4]
            } else if y > HORIZON {
                let z = 200.0 / (y - HORIZON) as f32;
                let xw = (x as f32 - 128.0) * z / 200.0;
                if ((xw * 4.0).floor() + (z * 2.0).floor()).rem_euclid(2.0) > 0.5 {
                    [0.8, 0.75, 0.6]
                } else {
                    [0.3, 0.25, 0.2]
                }
            } else {
                [0.5, 0.7, 1.0 - 0.3 * y as f32 / 256.0]
            };
            for c in 0..3 {
                input[(y * 256 + x) * 3 + c] = (rgb[c] * 255.0) as u8;
            }
        }
    }
    interp.run().expect("cold run");
    let (allocs, r) = count_allocs(|| interp.run());
    r.expect("warm run");
    assert_eq!(allocs, 0, "a warm MiDaS run allocated {allocs} times");
    let depth = interp.output_bytes(0).unwrap();
    let band = |y0: usize, y1: usize| {
        let rows = &depth[y0 * 256..y1 * 256];
        rows.iter().map(|&v| f32::from(v)).sum::<f32>() / rows.len() as f32
    };
    let (far, mid, near) = (band(100, 120), band(160, 180), band(236, 256));
    println!(
        "MiDaS small int8, floor inverse depth by rows: far {far:.1} mid {mid:.1} near {near:.1}"
    );
    assert!(far < mid && mid < near, "{far} {mid} {near}");
}
