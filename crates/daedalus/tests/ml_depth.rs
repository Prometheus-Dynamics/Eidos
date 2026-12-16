//! `eidos:ml.depth`: monocular relative inverse depth as `eidos:dense_depth`.
//!
//! - Its depth is the model run directly through the interpreter on the area-resized frame (or
//!   the pinhole remap of a fisheye frame's centre), encoded as the type documents, bit for bit.
//! - The relative-depth marking reaches `export.depth_json`, which then emits no points.
//! - A warm node allocates nothing; an Edge TPU model is refused on the CPU and needs
//!   `lemnos-npu`, as for the other ML nodes.
//! - With `EIDOS_MIDAS_MODEL_DIR` set (a directory of MiDaS small 256 int8 builds, the CPU ones
//!   and their Edge TPU twins), the published models run through the node; without it those
//!   tests pass with a note. `EIDOS_MDEPTH_FISHEYE_FRAME` (a raw 1280x800 grey frame of a
//!   fisheye camera, with `EIDOS_MDEPTH_FISHEYE_CAMERA` its `fx,fy,cx,cy,k1,k2,k3,k4`) runs the
//!   pinhole remap on a real fisheye frame.

mod common;

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use common::alloc::{CountingAllocator, allocations_during, exclusive};
use common::{TestGraph, compile, registry};
use daedalus::layers::graph::Lit;
use daedalus::prelude::{LoadOptions, LoadedHost};
use daedalus_cpu::Ctx;
use eidos_calibration::{NewCamera, UndistortRemap};
use eidos_core::{
    ColorRange, ColorSpace, FourCc, FrameLease, FrameLeaseCompat as _, MediaFormat, Resolution,
    frame_from_visible_bytes,
};
use eidos_daedalus::aruco::Lens;
use eidos_daedalus::dense::{DEPTH_KIND_METRIC, DEPTH_KIND_RELATIVE_INVERSE, DenseDepth};
use eidos_daedalus::ids;
use eidos_daedalus::ml::MlAccelerator;
use eidos_daedalus::ml_depth::{
    MlDepthConfig, MlDepthState, PINHOLE_SUPERSAMPLE, ml_depth, pinhole_intrinsics,
};
use eidos_daedalus::types::CameraCalibration;
use eidos_ml::backend::{DType, InferenceBackend};
use eidos_ml::tflite::builder::serialize_tflite;
use eidos_ml::tflite::{
    BuiltinOp, FusedActivation, OpCode, OpOptions, PaddingKind, TfliteInterpreter, TfliteModel,
    TfliteOp, TfliteSubgraph, TfliteTensor,
};
use eidos_ml::{AreaResize, RemapTaps};

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

fn temp_file(name: &str) -> PathBuf {
    let mut p = std::env::temp_dir();
    p.push(format!(
        "eidos_ml_depth_test_{}_{}",
        std::process::id(),
        name
    ));
    p
}

fn frame_of(code: FourCc, w: u32, h: u32, bytes: &[u8], ts_ns: u64) -> Arc<FrameLease> {
    let format = MediaFormat::new(
        code,
        Resolution::new(w, h).unwrap(),
        ColorSpace::Unknown,
        ColorRange::Full,
    );
    Arc::new(frame_from_visible_bytes(format, ts_ns, bytes).unwrap())
}

/// A textured scene that changes with `seed`, `bpp` bytes per pixel.
fn scene(w: u32, h: u32, bpp: usize, seed: u32) -> Vec<u8> {
    let mut bytes = Vec::with_capacity((w * h) as usize * bpp);
    for y in 0..h {
        for x in 0..w {
            for c in 0..bpp as u32 {
                let floor = if y > h / 3 { (y - h / 3) * 200 / h } else { 0 };
                let check = ((x / 13 + y / 9 + seed) % 2) * 40;
                bytes.push(((floor + check + x * (c + 1) / 7 + seed * 17) % 256) as u8);
            }
        }
    }
    bytes
}

fn grey_frame(w: u32, h: u32, seed: u32) -> Arc<FrameLease> {
    frame_of(
        FourCc::GREY,
        w,
        h,
        &scene(w, h, 1, seed),
        u64::from(seed) + 1,
    )
}

/// A uint8 "depth" model, `[1, size, size, 3] -> [1, size, size, 1]`: a 1x1 convolution that
/// weighs the channels 1/4, 1/2, 1/4 (the legacy uint8 scheme, every tensor uint8 but the bias).
fn synthetic_depth_model(size: usize) -> Vec<u8> {
    let u8_tensor =
        |name: &str, shape: Vec<usize>, buffer: usize, scale: f32, zp: i32| TfliteTensor {
            name: name.to_owned(),
            shape,
            dtype: DType::U8,
            buffer,
            scales: vec![scale],
            zero_points: vec![zp],
        };
    serialize_tflite(&TfliteModel {
        version: 3,
        description: "synthetic depth".to_owned(),
        opcodes: vec![OpCode {
            builtin: BuiltinOp::Conv2d,
            custom_code: String::new(),
            version: 1,
        }],
        buffers: vec![Vec::new(), vec![160, 192, 160], 0i32.to_le_bytes().to_vec()],
        subgraphs: vec![TfliteSubgraph {
            name: "main".to_owned(),
            inputs: vec![0],
            outputs: vec![3],
            tensors: vec![
                u8_tensor("rgb", vec![1, size, size, 3], 0, 1.0 / 255.0, 0),
                u8_tensor("w", vec![1, 1, 1, 3], 1, 1.0 / 128.0, 128),
                TfliteTensor {
                    name: "b".to_owned(),
                    shape: vec![1],
                    dtype: DType::I32,
                    buffer: 2,
                    scales: vec![1.0 / 255.0 / 128.0],
                    zero_points: vec![0],
                },
                u8_tensor("depth", vec![1, size, size, 1], 0, 1.0 / 255.0, 3),
            ],
            operators: vec![TfliteOp {
                opcode_index: 0,
                inputs: vec![0, 1, 2],
                outputs: vec![3],
                options: OpOptions::Conv2d {
                    padding: PaddingKind::Valid,
                    stride_w: 1,
                    stride_h: 1,
                    dilation_w: 1,
                    dilation_h: 1,
                    activation: FusedActivation::None,
                },
                custom_options: Vec::new(),
            }],
        }],
    })
}

/// Relative inverse depth as `eidos:dense_depth` documents it: `1 + round(65534 * r / r_max)`
/// with `r` the dequantized output (negative read as 0). The positive scale cancels, so `r` is
/// taken as `q - zero_point`.
fn encode_reference(interp: &TfliteInterpreter) -> Vec<u16> {
    let spec = &interp.outputs()[0];
    let bytes = interp.output_bytes(0).unwrap();
    let r: Vec<f64> = match spec.dtype {
        DType::U8 => bytes
            .iter()
            .map(|&q| f64::from((i32::from(q) - spec.quant.zero_point).max(0)))
            .collect(),
        DType::I8 => bytes
            .iter()
            .map(|&q| f64::from((i32::from(q as i8) - spec.quant.zero_point).max(0)))
            .collect(),
        other => panic!("unexpected output dtype {other:?}"),
    };
    let m = r.iter().copied().fold(0.0, f64::max);
    r.iter()
        .map(|&v| {
            if m > 0.0 {
                1 + (65534.0 * v / m).round() as u16
            } else {
                1
            }
        })
        .collect()
}

/// The model run directly: `fill` writes its input tensor, then the interpreter runs.
fn run_directly(bytes: &[u8], fill: impl FnOnce(&mut [u8])) -> Vec<u16> {
    let model = TfliteModel::from_bytes(bytes).unwrap();
    let mut interp = TfliteInterpreter::new(model, None).unwrap();
    fill(interp.input_bytes_mut(0).unwrap());
    interp.run().unwrap();
    encode_reference(&interp)
}

/// The model run directly on the area resize of `frame`.
fn direct_area(bytes: &[u8], frame: &FrameLease, size: u32) -> Vec<u16> {
    run_directly(bytes, |input| {
        AreaResize::new()
            .frame_ref_to_rgb_u8(frame.frame_ref(), size, size, input)
            .unwrap();
    })
}

fn depth_config(path: &std::path::Path) -> MlDepthConfig {
    MlDepthConfig {
        model_path: path.to_string_lossy().into(),
        accelerator: MlAccelerator::Cpu,
        ..MlDepthConfig::default()
    }
}

#[test]
fn ml_depth_equals_the_model_run_directly_on_the_area_resized_frame() {
    let _exclusive = exclusive();
    let path = temp_file("synthetic.tflite");
    let model = synthetic_depth_model(8);
    fs::write(&path, &model).unwrap();
    let ctx = Ctx::new();
    let mut state = MlDepthState::default();
    let frames = [
        grey_frame(40, 25, 0),
        grey_frame(40, 25, 1),
        frame_of(FourCc::RG24, 37, 23, &scene(37, 23, 3, 2), 3),
        frame_of(FourCc::BGRA, 16, 10, &scene(16, 10, 4, 3), 4),
        frame_of(FourCc::YUYV, 32, 12, &scene(32, 12, 2, 4), 5),
    ];
    for frame in &frames {
        let (depth, preview) = ml_depth(
            &ctx,
            &common::styx_frame(frame),
            None,
            None,
            depth_config(&path),
            &mut state,
        )
        .expect("ml.depth");
        assert!(preview.is_none());
        assert_eq!((depth.width, depth.height), (8, 8));
        assert_eq!(depth.kind, DEPTH_KIND_RELATIVE_INVERSE);
        assert_eq!((depth.scale, depth.shift), (1.0, 0.0));
        assert_eq!(depth.depth_mm, direct_area(&model, frame, 8));
        assert_eq!(depth.depth_mm.iter().max(), Some(&65535));
        assert!(depth.depth_mm.iter().all(|&v| v >= 1));
    }
    let _ = fs::remove_file(&path);
}

#[test]
fn ml_depth_allocates_nothing_once_warm() {
    let _exclusive = exclusive();
    let path = temp_file("warm.tflite");
    fs::write(&path, synthetic_depth_model(8)).unwrap();
    let frame = common::styx_frame(&grey_frame(40, 25, 0));
    let ctx = Ctx::new();
    let mut state = MlDepthState::default();
    let cfg = MlDepthConfig {
        preview: true,
        ..depth_config(&path)
    };
    for _ in 0..3 {
        drop(ml_depth(&ctx, &frame, None, None, cfg.clone(), &mut state).expect("warm"));
    }
    let cfgs: Vec<MlDepthConfig> = (0..5).map(|_| cfg.clone()).collect();
    let (allocs, res) = allocations_during(|| {
        for c in cfgs {
            drop(ml_depth(&ctx, &frame, None, None, c, &mut state)?);
        }
        Ok::<(), daedalus_cpu_author::Fault>(())
    });
    assert!(res.is_ok());
    assert_eq!(allocs, 0, "a warm eidos:ml.depth allocated {allocs} times");
    let _ = fs::remove_file(&path);
}

#[test]
fn the_relative_marking_survives_export_depth_json() {
    let _exclusive = exclusive();
    let path = temp_file("json.tflite");
    fs::write(&path, synthetic_depth_model(8)).unwrap();
    let mut b = TestGraph::new();
    b.host_frame_input("frame", false);
    b.add_node(ids::ML_DEPTH, "mono");
    b.from_host("frame", "mono", "frame");
    b.set_const(
        "mono",
        "model_path",
        Lit::Str(path.to_string_lossy().into()),
    );
    b.set_const("mono", "accelerator", Lit::Str("cpu".to_owned()));
    b.set_const("mono", "preview", Lit::Bool(true));
    b.add_node(ids::DEPTH_JSON, "export");
    b.connect("mono", "depth", "export", "depth");
    b.set_const("export", "stride", Lit::Int(1));
    b.to_host("export", "json", "json");
    b.to_host("mono", "preview", "preview");
    let mut host = compile(&registry(), b.build());
    common::feed_frame(host.host(), "frame", &grey_frame(40, 25, 0));
    let report = host.step().expect("step");
    assert_eq!(report.faults, 0, "{report:?}");
    let json = host
        .host()
        .take::<String>("json")
        .expect("take json")
        .expect("json");
    let parsed: serde_json::Value = serde_json::from_str(&json).expect("valid json");
    assert_eq!(parsed["kind"], DEPTH_KIND_RELATIVE_INVERSE);
    assert_eq!(parsed["scale"], 1.0);
    assert_eq!(parsed["shift"], 0.0);
    assert_eq!(
        (parsed["width"].as_u64(), parsed["height"].as_u64()),
        (Some(8), Some(8))
    );
    assert_eq!(parsed["grid_w"], 8);
    assert!(!parsed["grid_b64"].as_str().unwrap().is_empty());
    assert_eq!(
        parsed["points"].as_array().map(Vec::len),
        Some(0),
        "relative depth must not unproject as metres"
    );
    let preview = host
        .host()
        .take_value("preview")
        .expect("take preview")
        .expect("preview frame");
    assert!(preview.bytes().is_some() || preview.foreign_handle().is_some());

    // Metric depth still unprojects, and says so.
    let metric = DenseDepth {
        frame: 1,
        width: 4,
        height: 2,
        depth_mm: vec![1500; 8],
        ..DenseDepth::default()
    };
    let json = eidos_daedalus::stereo_export::format_depth_json(
        &metric,
        None,
        None,
        eidos_daedalus::stereo_export::DepthJsonConfig {
            stride: 1,
            ..Default::default()
        },
    );
    let parsed: serde_json::Value = serde_json::from_str(&json).expect("valid json");
    assert_eq!(parsed["kind"], DEPTH_KIND_METRIC);
    assert_eq!(parsed["points"].as_array().map(Vec::len), Some(8));
    let _ = fs::remove_file(&path);
}

/// The room camera of the fisheye replays (equidistant, 1280x800).
fn fisheye_camera() -> CameraCalibration {
    CameraCalibration {
        lens: Lens::Fisheye,
        fx: 569.07,
        fy: 567.11,
        cx: 616.95,
        cy: 356.22,
        k1: -0.0211,
        k2: 0.0402,
        k3: -0.0124,
        k4: -0.0022,
        width: 1280,
        height: 800,
        ..CameraCalibration::default()
    }
}

/// The model run directly on the pinhole view of `frame` built straight from the calibration.
fn direct_pinhole(
    bytes: &[u8],
    frame: &FrameLease,
    cam: &CameraCalibration,
    size: u32,
    fov: f64,
) -> Vec<u16> {
    let s = PINHOLE_SUPERSAMPLE;
    let view = pinhole_intrinsics(size * s, size * s, fov);
    let (w, h) = common::size(frame);
    let map = UndistortRemap::build(
        &cam.calibration(),
        (w, h),
        (size * s, size * s),
        NewCamera::Explicit(view),
    )
    .unwrap();
    let taps = RemapTaps::from_points(&map.points, size, size, s, w, h).unwrap();
    run_directly(bytes, |input| {
        taps.frame_ref_to_rgb_u8(frame.frame_ref(), input).unwrap();
    })
}

#[test]
fn a_fisheye_frame_goes_through_the_pinhole_view_of_its_centre() {
    let _exclusive = exclusive();
    let path = temp_file("pinhole.tflite");
    let model = synthetic_depth_model(16);
    fs::write(&path, &model).unwrap();
    let ctx = Ctx::new();
    let mut state = MlDepthState::default();
    let cam = fisheye_camera();
    let cfg = MlDepthConfig {
        pinhole_fov_deg: 90.0,
        ..depth_config(&path)
    };
    for seed in 0..2 {
        let frame = grey_frame(1280, 800, seed);
        let styx = common::styx_frame(&frame);
        let (depth, _) =
            ml_depth(&ctx, &styx, Some(&cam), None, cfg.clone(), &mut state).expect("pinhole");
        assert_eq!(
            depth.depth_mm,
            direct_pinhole(&model, &frame, &cam, 16, 90.0)
        );
        assert_ne!(depth.depth_mm, direct_area(&model, &frame, 16));
        // Without a calibration, or with the field of view at 0, it is the whole frame again.
        let (whole, _) = ml_depth(&ctx, &styx, None, None, cfg.clone(), &mut state).expect("whole");
        assert_eq!(whole.depth_mm, direct_area(&model, &frame, 16));
        let off = MlDepthConfig {
            pinhole_fov_deg: 0.0,
            ..cfg.clone()
        };
        let (whole, _) = ml_depth(&ctx, &styx, Some(&cam), None, off, &mut state).expect("off");
        assert_eq!(whole.depth_mm, direct_area(&model, &frame, 16));
    }
    // A calibration at another size is scaled to the frame: half the camera on a half frame
    // samples the same view.
    let half = CameraCalibration {
        fx: cam.fx / 2.0,
        fy: cam.fy / 2.0,
        cx: cam.cx / 2.0,
        cy: cam.cy / 2.0,
        width: 640,
        height: 400,
        ..cam
    };
    let frame = grey_frame(640, 400, 5);
    let (scaled, _) = ml_depth(
        &ctx,
        &common::styx_frame(&frame),
        Some(&cam),
        None,
        cfg,
        &mut state,
    )
    .expect("scaled");
    assert_eq!(
        scaled.depth_mm,
        direct_pinhole(&model, &frame, &half, 16, 90.0)
    );
    let _ = fs::remove_file(&path);
}

/// A depth model compiled for the Edge TPU: its one op is `edgetpu-custom-op`.
fn edgetpu_depth_model() -> Vec<u8> {
    let tensor = |name: &str, shape: Vec<usize>| TfliteTensor {
        name: name.to_owned(),
        shape,
        dtype: DType::U8,
        buffer: 0,
        scales: vec![1.0 / 255.0],
        zero_points: vec![0],
    };
    serialize_tflite(&TfliteModel {
        version: 3,
        description: "edgetpu depth".to_owned(),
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
            tensors: vec![
                tensor("in", vec![1, 16, 16, 3]),
                tensor("out", vec![1, 16, 16, 1]),
            ],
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

fn edgetpu_run(path: &std::path::Path, accelerator: MlAccelerator, socket: &str) -> String {
    let cfg = MlDepthConfig {
        model_path: path.to_string_lossy().into(),
        accelerator,
        lemnos_socket: socket.to_owned(),
        ..MlDepthConfig::default()
    };
    let frame = common::styx_frame(&grey_frame(32, 32, 0));
    ml_depth(
        &Ctx::new(),
        &frame,
        None,
        None,
        cfg,
        &mut MlDepthState::default(),
    )
    .expect_err("no Edge TPU here")
    .reason
    .to_owned()
}

#[test]
fn an_edgetpu_depth_model_is_refused_on_the_cpu_and_needs_the_npu_link() {
    let _exclusive = exclusive();
    let path = temp_file("edgetpu.tflite");
    fs::write(&path, edgetpu_depth_model()).unwrap();
    let reason = edgetpu_run(&path, MlAccelerator::Cpu, "");
    assert!(reason.contains("Edge TPU"), "{reason}");
    let socket = temp_file("no_lemnosd.sock");
    let reason = edgetpu_run(&path, MlAccelerator::Auto, &socket.to_string_lossy());
    if cfg!(feature = "lemnos-npu") {
        // The delegate is the Lemnos one: the model loads, and the run faults at the link.
        assert!(reason.contains("NPU link"), "{reason}");
    } else {
        assert!(reason.contains("lemnos-npu"), "{reason}");
    }
    let _ = fs::remove_file(&path);
}

/// The MiDaS models in `EIDOS_MIDAS_MODEL_DIR`, or `None` (with a note) when it is unset.
fn midas_dir() -> Option<PathBuf> {
    match std::env::var("EIDOS_MIDAS_MODEL_DIR") {
        Ok(dir) => Some(PathBuf::from(dir)),
        Err(_) => {
            #[allow(clippy::print_stdout)]
            {
                println!("skipped: set EIDOS_MIDAS_MODEL_DIR to run the published MiDaS models");
            }
            None
        }
    }
}

const MIDAS_CPU: [&str; 3] = [
    "midas_v21_small_256_int8.tflite",
    "midas_v21_small_256_int8_bilinear.tflite",
    "midas_v21_small_256_int8_nearest.tflite",
];

/// The published MiDaS small int8 CPU builds through the node, on grey 1280x800 frames and a
/// colour one: the node's depth is the model run directly, bit for bit. Their Edge TPU builds
/// are refused on the CPU and, with `lemnos-npu`, load and fault at the absent NPU link.
#[test]
#[allow(clippy::print_stdout)]
fn published_midas_through_ml_depth_equals_the_interpreter() {
    let _exclusive = exclusive();
    let Some(dir) = midas_dir() else { return };
    let ctx = Ctx::new();
    let colour = frame_of(FourCc::RG24, 640, 480, &scene(640, 480, 3, 9), 9);
    let frames = [grey_frame(1280, 800, 0), grey_frame(1280, 800, 1), colour];
    let mut ran = 0;
    for name in MIDAS_CPU {
        let path = dir.join(name);
        let Ok(model) = fs::read(&path) else {
            println!("skipped: {} is absent", path.display());
            continue;
        };
        let mut state = MlDepthState::default();
        for frame in &frames {
            let (depth, _) = ml_depth(
                &ctx,
                &common::styx_frame(frame),
                None,
                None,
                depth_config(&path),
                &mut state,
            )
            .expect("midas");
            assert_eq!((depth.width, depth.height), (256, 256));
            assert_eq!(depth.depth_mm, direct_area(&model, frame, 256), "{name}");
        }
        let edgetpu = dir.join(name.replace(".tflite", "_edgetpu.tflite"));
        if edgetpu.exists() {
            let reason = edgetpu_run(&edgetpu, MlAccelerator::Cpu, "");
            assert!(reason.contains("Edge TPU"), "{reason}");
            let socket = temp_file("no_lemnosd_midas.sock");
            let reason = edgetpu_run(&edgetpu, MlAccelerator::Npu, &socket.to_string_lossy());
            if cfg!(feature = "lemnos-npu") {
                assert!(reason.contains("NPU link"), "{reason}");
            } else {
                assert!(reason.contains("lemnos-npu"), "{reason}");
            }
        }
        ran += 1;
    }
    println!("ran {ran} published MiDaS builds through eidos:ml.depth");
}

/// The node's own stage metrics for the MiDaS CPU build over `EIDOS_MDEPTH_TIMING_FRAMES`
/// (default 30) grey 1280x800 frames, after a warm-up: medians in microseconds. Run it on one
/// core (`taskset -c N`) for the one-core figures.
#[test]
#[allow(clippy::print_stdout)]
fn published_midas_stage_timing() {
    let _exclusive = exclusive();
    let Some(dir) = midas_dir() else { return };
    let path = dir.join(MIDAS_CPU[0]);
    if !path.exists() {
        println!("skipped: {} is absent", path.display());
        return;
    }
    let n: usize = std::env::var("EIDOS_MDEPTH_TIMING_FRAMES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(30);
    let mut b = TestGraph::new();
    b.host_frame_input("frame", false);
    b.add_node(ids::ML_DEPTH, "mono");
    b.from_host("frame", "mono", "frame");
    b.set_const(
        "mono",
        "model_path",
        Lit::Str(path.to_string_lossy().into()),
    );
    b.set_const("mono", "accelerator", Lit::Str("cpu".to_owned()));
    b.to_host("mono", "depth", "depth");
    let mut host = common::compile_with(
        &registry(),
        b.build(),
        LoadOptions {
            node_metrics: true,
            ..LoadOptions::default()
        },
    );
    let frames: Vec<_> = (0..4).map(|s| grey_frame(1280, 800, s)).collect();
    // (sum, count) per metric after the warm-up, then the mean over the timed frames.
    let snapshot = |host: &LoadedHost| -> std::collections::BTreeMap<String, (f64, f64)> {
        host.metric_rows()
            .iter()
            .filter(|r| r.name.ends_with("_ns"))
            .map(|r| (r.name.to_string(), (r.sum as f64, r.count as f64)))
            .collect()
    };
    let mut warm = Default::default();
    for i in 0..n + 3 {
        if i == 3 {
            warm = snapshot(&host);
        }
        common::feed_frame(host.host(), "frame", &frames[i % frames.len()]);
        let report = host.step().expect("step");
        assert_eq!(report.faults, 0, "{report:?}");
        drop(host.host().take::<DenseDepth>("depth"));
    }
    for (name, (sum, count)) in snapshot(&host) {
        let (s0, c0) = warm.get(&name).copied().unwrap_or_default();
        println!(
            "ml.depth {name}: mean {:.0} us over {} frames",
            (sum - s0) / (count - c0).max(1.0) / 1000.0,
            count - c0
        );
    }
}

/// The pinhole remap on a real fisheye frame (`EIDOS_MDEPTH_FISHEYE_FRAME`, raw grey
/// 1280x800) with the MiDaS CPU build: it runs, and equals the model on the remapped view.
#[test]
#[allow(clippy::print_stdout)]
fn published_midas_on_a_real_fisheye_frame_through_the_pinhole_view() {
    let _exclusive = exclusive();
    let Some(dir) = midas_dir() else { return };
    let (Ok(frame_path), Ok(camera)) = (
        std::env::var("EIDOS_MDEPTH_FISHEYE_FRAME"),
        std::env::var("EIDOS_MDEPTH_FISHEYE_CAMERA"),
    ) else {
        println!(
            "skipped: set EIDOS_MDEPTH_FISHEYE_FRAME and EIDOS_MDEPTH_FISHEYE_CAMERA to run this test"
        );
        return;
    };
    let k: Vec<f64> = camera
        .split(',')
        .map(|v| v.trim().parse().expect("a number"))
        .collect();
    assert_eq!(k.len(), 8, "fx,fy,cx,cy,k1,k2,k3,k4");
    let cam = CameraCalibration {
        lens: Lens::Fisheye,
        fx: k[0],
        fy: k[1],
        cx: k[2],
        cy: k[3],
        k1: k[4],
        k2: k[5],
        k3: k[6],
        k4: k[7],
        width: 1280,
        height: 800,
        ..CameraCalibration::default()
    };
    let bytes = fs::read(&frame_path).expect("read the fisheye frame");
    let frame = frame_of(FourCc::GREY, 1280, 800, &bytes[..1280 * 800], 1);
    let path = dir.join(MIDAS_CPU[0]);
    let model = fs::read(&path).expect("the MiDaS CPU build");
    let cfg = MlDepthConfig {
        pinhole_fov_deg: 90.0,
        ..depth_config(&path)
    };
    let (depth, _) = ml_depth(
        &Ctx::new(),
        &common::styx_frame(&frame),
        Some(&cam),
        None,
        cfg,
        &mut MlDepthState::default(),
    )
    .expect("pinhole");
    assert_eq!(
        depth.depth_mm,
        direct_pinhole(&model, &frame, &cam, 256, 90.0)
    );
    let centre = depth.depth_mm[128 * 256 + 128];
    println!("pinhole 90: 256x256 relative inverse depth, centre {centre}");
}

#[test]
fn ml_depth_emits_exact_stamp_and_relative_inverse_depth_kind() {
    let _exclusive = exclusive();
    let path = temp_file("stamp_kind.tflite");
    fs::write(&path, synthetic_depth_model(8)).unwrap();

    let format = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(32, 24).unwrap(),
        ColorSpace::Unknown,
        ColorRange::Full,
    );
    let layouts = eidos_core::eidos_packed_layouts(FourCc::GREY, 32, 24, None, None).unwrap();
    let span = layouts.span().unwrap();
    let pool: eidos_core::FramePool<()> =
        eidos_core::FramePool::host(2, eidos_core::BufferSize::new(span, 0)).unwrap();
    let entry = eidos_core::FrameEntry::new(77, 987_654_321, format, layouts);
    let mut lease = pool.acquire(entry).unwrap();
    {
        let mut planes = lease.write().unwrap();
        let p0 = planes.plane(0).unwrap();
        p0.data.fill(128);
    }
    let frame = Arc::new(lease);

    let (depth, _) = ml_depth(
        &Ctx::new(),
        &common::styx_frame(&frame),
        None,
        None,
        depth_config(&path),
        &mut MlDepthState::default(),
    )
    .expect("ml.depth");
    assert_eq!(depth.timestamp_ns, 987_654_321);
    assert_eq!(depth.sequence, 77);
    assert_eq!(depth.kind, DEPTH_KIND_RELATIVE_INVERSE);

    let host_val = depth.to_host_value();
    let daedalus::host::HostValue::Struct(fields) = host_val else {
        panic!("expected struct host value");
    };
    let field = |name: &str| {
        &fields
            .iter()
            .find(|(k, _)| k == name)
            .unwrap_or_else(|| panic!("missing {name}"))
            .1
    };
    assert_eq!(
        field("timestamp_ns"),
        &daedalus::host::HostValue::Int(987_654_321)
    );
    assert_eq!(field("sequence"), &daedalus::host::HostValue::Int(77));
    assert_eq!(
        field("depth_kind"),
        &daedalus::host::HostValue::Text(DEPTH_KIND_RELATIVE_INVERSE.to_owned())
    );

    let json = eidos_daedalus::stereo_export::format_depth_json(
        &depth,
        None,
        None,
        eidos_daedalus::stereo_export::DepthJsonConfig::default(),
    );
    let parsed: serde_json::Value = serde_json::from_str(&json).expect("valid depth json");
    assert_eq!(parsed["timestamp_ns"], 987_654_321);
    assert_eq!(parsed["sequence"], 77);
    assert_eq!(parsed["kind"], DEPTH_KIND_RELATIVE_INVERSE);
    assert_eq!(parsed["depth_kind"], DEPTH_KIND_RELATIVE_INVERSE);
    let _ = fs::remove_file(&path);
}

#[test]
fn ml_depth_faults_cleanly_when_model_path_is_empty_missing_or_unreadable() {
    let _exclusive = exclusive();
    let frame = common::styx_frame(&grey_frame(32, 24, 1));
    let ctx = Ctx::new();

    // 1. Empty model_path must return a clear structured fault, never fail silently.
    let err_empty = ml_depth(
        &ctx,
        &frame,
        None,
        None,
        MlDepthConfig::default(),
        &mut MlDepthState::default(),
    )
    .expect_err("empty model_path must fault");
    assert!(
        err_empty.reason.contains("model_path"),
        "expected model_path diagnostic, got `{}`",
        err_empty.reason
    );

    // 2. Non-existent file path.
    let missing = temp_file("definitely_does_not_exist.tflite");
    let _ = fs::remove_file(&missing);
    let err_missing = ml_depth(
        &ctx,
        &frame,
        None,
        None,
        depth_config(&missing),
        &mut MlDepthState::default(),
    )
    .expect_err("missing model_path must fault");
    assert!(
        err_missing.reason.contains("not found"),
        "expected not found diagnostic, got `{}`",
        err_missing.reason
    );

    // 3. Unreadable / invalid model bytes (e.g. a directory or corrupt file).
    let corrupt = temp_file("corrupt.tflite");
    fs::write(&corrupt, b"not a tflite flatbuffer").unwrap();
    let err_corrupt = ml_depth(
        &ctx,
        &frame,
        None,
        None,
        depth_config(&corrupt),
        &mut MlDepthState::default(),
    )
    .expect_err("corrupt model must fault");
    assert!(
        err_corrupt.reason.contains("invalid") || err_corrupt.reason.contains("tflite"),
        "expected invalid tflite diagnostic, got `{}`",
        err_corrupt.reason
    );
    let _ = fs::remove_file(&corrupt);
}
