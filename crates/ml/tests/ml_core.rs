//! Unit & integration tests for `eidos-ml`:
//! 1. Synthetic MCU INT8 quantized CNN (Conv2d -> DepthwiseConv2d -> Pointwise ->
//!    MaxPool2d -> AvgPool2d -> ReLU/ReLU6 -> Add -> Softmax) with 0 heap allocs.
//! 2. Pure-Rust `.tflite` (`"TFL3"`) FlatBuffer round-trip parse + INT8 execution
//!    with 0 steady-state heap allocations during `run()`.
//! 3. Coral EdgeTPU `edgetpu-custom-op` payload extraction & `NpuDelegate` hook.
//! 4. YOLOv8 / YOLOv5 box decode + letterbox coordinate round-trip + class-aware
//!    IoU NMS + Top-K classification decode (0 warm heap allocs).

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use eidos_ml::backend::{
    AcceleratorKind, DType, EdgeTpuDelegatePayload, InferenceBackend, MlError, NpuDelegate,
};
use eidos_ml::ops::{
    AddQuantParams, Conv2dParams, DepthwiseConv2dParams, Pool2dParams, add_i8, avg_pool2d_i8,
    conv2d_i8, depthwise_conv2d_i8, max_pool2d_i8, pointwise_conv2d_i8, relu_i8, relu6_i8,
    softmax_i8,
};
use eidos_ml::quant::{quantize_multiplier, requantize_multiplier};
use eidos_ml::tflite::builder::serialize_tflite;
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
fn lemnos_npu_delegate_load_attach_run_and_timing() {
    use eidos_ml::{
        LemnosNpuCounters, LemnosNpuDelegate, LemnosNpuInfo, LemnosNpuTransport, LemnosRunJob,
        LemnosRunStatus,
    };

    struct MockTransport {
        loaded_program: Option<Vec<u8>>,
        slots: Vec<Vec<u8>>,
        jobs: u64,
        unloaded: u32,
    }
    impl LemnosNpuTransport for MockTransport {
        fn device_path(&self) -> &str {
            "/dev/apex_0"
        }
        fn info(&mut self) -> Result<LemnosNpuInfo, MlError> {
            Ok(LemnosNpuInfo {
                max_program_bytes: 1024,
                max_programs: 4,
                max_attached: 8,
            })
        }
        fn load(&mut self, program_bytes: &[u8]) -> Result<u32, MlError> {
            self.loaded_program = Some(program_bytes.to_vec());
            Ok(42)
        }
        fn unload(&mut self, program: u32) -> Result<(), MlError> {
            assert_eq!(program, 42);
            self.unloaded += 1;
            Ok(())
        }
        fn attach(&mut self, program: u32, slot: u16, bytes: u32) -> Result<u32, MlError> {
            assert_eq!(program, 42);
            if self.slots.len() <= usize::from(slot) {
                self.slots.resize(usize::from(slot) + 1, Vec::new());
            }
            self.slots[usize::from(slot)] = vec![0u8; bytes as usize];
            Ok(u32::from(slot) + 100)
        }
        fn write_slot(&mut self, program: u32, slot: u16, data: &[u8]) -> Result<(), MlError> {
            assert_eq!(program, 42);
            self.slots[usize::from(slot)].copy_from_slice(data);
            Ok(())
        }
        fn submit_and_wait(&mut self, job: LemnosRunJob) -> Result<LemnosRunStatus, MlError> {
            assert_eq!(job.program, 42);
            self.jobs += 1;
            let src = self.slots[0].clone();
            for (o, &i) in self.slots[1].iter_mut().zip(src.iter()) {
                *o = i.wrapping_mul(3);
            }
            Ok(LemnosRunStatus::Done)
        }
        fn read_slot(&mut self, program: u32, slot: u16, out: &mut [u8]) -> Result<(), MlError> {
            assert_eq!(program, 42);
            out.copy_from_slice(&self.slots[usize::from(slot)]);
            Ok(())
        }
        fn counters(&mut self) -> Result<LemnosNpuCounters, MlError> {
            Ok(LemnosNpuCounters {
                jobs: self.jobs,
                errors: 0,
            })
        }
    }

    let model = TfliteModel {
        version: 3,
        description: "lemnos-npu1-test".to_owned(),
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
                    dtype: DType::U8,
                    buffer: 0,
                    scales: vec![1.0],
                    zero_points: vec![0],
                },
                TfliteTensor {
                    name: "out".to_owned(),
                    shape: vec![1, 4],
                    dtype: DType::U8,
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
                custom_options: vec![0xDE, 0xAD, 0xBE, 0xEF],
            }],
        }],
    };
    let blob = serialize_tflite(&model);
    let parsed = TfliteModel::from_bytes(&blob).expect("parse");
    let delegate = LemnosNpuDelegate::new(MockTransport {
        loaded_program: None,
        slots: Vec::new(),
        jobs: 0,
        unloaded: 0,
    });
    let mut interp =
        TfliteInterpreter::new(parsed, Some(Box::new(delegate))).expect("init lemnos npu");
    assert_eq!(interp.active_accelerator(), AcceleratorKind::Npu);
    interp
        .input_bytes_mut(0)
        .unwrap()
        .copy_from_slice(&[2, 5, 10, 20]);
    interp.run().expect("run 1");
    assert_eq!(interp.output_bytes(0).unwrap(), &[6, 15, 30, 60]);
    interp
        .input_bytes_mut(0)
        .unwrap()
        .copy_from_slice(&[1, 3, 7, 9]);
    interp.run().expect("run 2");
    assert_eq!(interp.output_bytes(0).unwrap(), &[3, 9, 21, 27]);
    // Verify timing struct is populated without panicking.
    let _t = interp.last_npu_timing();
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
