//! `RESIZE_BILINEAR` in the TFLite interpreter against an independent numpy implementation
//! of TFLite's reference formulas (`data/resize_bilinear_ref.py`, which generated
//! `data/resize_bilinear_cases.rs`): float32, uint8 and int8; up- and downscaling; each of
//! no flag, `align_corners` and `half_pixel_centers`; the integer path (same quantization in
//! and out) and the dequantize-interpolate-requantize path (different quantization).

use eidos_ml::backend::{DType, InferenceBackend, MlError};
use eidos_ml::tflite::builder::serialize_tflite;
use eidos_ml::tflite::{
    BuiltinOp, OpCode, OpOptions, TfliteInterpreter, TfliteModel, TfliteOp, TfliteSubgraph,
    TfliteTensor,
};

struct Case {
    dtype: DType,
    in_shape: [usize; 4],
    out_hw: [usize; 2],
    align_corners: bool,
    half_pixel_centers: bool,
    in_q: (f32, i32),
    out_q: (f32, i32),
    want: &'static [f32],
}

include!("data/resize_bilinear_cases.rs");

/// The input the reference script builds for `dtype` (element `i` of the flat tensor).
fn input_bytes(dtype: DType, n: usize) -> Vec<u8> {
    (0..n)
        .flat_map(|i| {
            let u = ((i * 73 + 11) % 256) as u8;
            match dtype {
                DType::F32 => (((i * 37) % 101) as f32 / 7.0 - 5.0).to_le_bytes().to_vec(),
                DType::U8 => vec![u],
                _ => vec![(i32::from(u) - 128) as i8 as u8],
            }
        })
        .collect()
}

fn resize_model(c: &Case, out_shape: Vec<usize>) -> TfliteModel {
    let q = |(s, z): (f32, i32)| {
        if c.dtype == DType::F32 {
            (Vec::new(), Vec::new())
        } else {
            (vec![s], vec![z])
        }
    };
    let ((in_s, in_z), (out_s, out_z)) = (q(c.in_q), q(c.out_q));
    let size: Vec<u8> = [c.out_hw[0] as i32, c.out_hw[1] as i32]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    TfliteModel {
        version: 3,
        description: "resize bilinear".to_owned(),
        opcodes: vec![OpCode {
            builtin: BuiltinOp::ResizeBilinear,
            custom_code: String::new(),
            version: 3,
        }],
        buffers: vec![Vec::new(), size],
        subgraphs: vec![TfliteSubgraph {
            name: "main".to_owned(),
            inputs: vec![0],
            outputs: vec![2],
            tensors: vec![
                TfliteTensor {
                    name: "in".to_owned(),
                    shape: c.in_shape.to_vec(),
                    dtype: c.dtype,
                    buffer: 0,
                    scales: in_s,
                    zero_points: in_z,
                },
                TfliteTensor {
                    name: "size".to_owned(),
                    shape: vec![2],
                    dtype: DType::I32,
                    buffer: 1,
                    scales: Vec::new(),
                    zero_points: Vec::new(),
                },
                TfliteTensor {
                    name: "out".to_owned(),
                    shape: out_shape,
                    dtype: c.dtype,
                    buffer: 0,
                    scales: out_s,
                    zero_points: out_z,
                },
            ],
            operators: vec![TfliteOp {
                opcode_index: 0,
                inputs: vec![0, 1],
                outputs: vec![2],
                options: OpOptions::ResizeBilinear {
                    align_corners: c.align_corners,
                    half_pixel_centers: c.half_pixel_centers,
                },
                custom_options: Vec::new(),
            }],
        }],
    }
}

#[test]
fn resize_bilinear_matches_the_reference_for_every_type_and_flag() {
    assert_eq!(CASES.len(), 24);
    for (k, c) in CASES.iter().enumerate() {
        // The output shape is left empty: the interpreter takes it from the size tensor.
        let blob = serialize_tflite(&resize_model(c, Vec::new()));
        let model = TfliteModel::from_bytes(&blob).expect("parse");
        let mut interp = TfliteInterpreter::new(model, None).expect("interpreter");
        let [n, _, _, ch] = c.in_shape;
        assert_eq!(
            interp.outputs()[0].shape,
            [n, c.out_hw[0], c.out_hw[1], ch],
            "case {k}"
        );
        let elems: usize = c.in_shape.iter().product();
        interp
            .input_bytes_mut(0)
            .unwrap()
            .copy_from_slice(&input_bytes(c.dtype, elems));
        interp.run().expect("run");
        let out = interp.output_bytes(0).unwrap();
        let got: Vec<f32> = match c.dtype {
            DType::F32 => out
                .as_chunks::<4>()
                .0
                .iter()
                .map(|b| f32::from_le_bytes(*b))
                .collect(),
            DType::U8 => out.iter().map(|&b| f32::from(b)).collect(),
            _ => out.iter().map(|&b| f32::from(b as i8)).collect(),
        };
        assert_eq!(got.len(), c.want.len(), "case {k}");
        for (i, (g, w)) in got.iter().zip(c.want).enumerate() {
            assert!(
                (g - w).abs() <= 1e-6 * w.abs().max(1.0),
                "case {k} ({:?}, align_corners {}, half_pixel_centers {}, in {:?} out {:?}): \
                 element {i} is {g}, the reference {w}",
                c.dtype,
                c.align_corners,
                c.half_pixel_centers,
                c.in_q,
                c.out_q
            );
        }
    }
}

#[test]
fn resize_bilinear_options_round_trip_and_bad_models_are_refused() {
    let c = &CASES[2];
    let model = resize_model(c, Vec::new());
    let parsed = TfliteModel::from_bytes(&serialize_tflite(&model)).unwrap();
    assert_eq!(
        parsed.subgraphs[0].operators[0].options,
        model.subgraphs[0].operators[0].options
    );
    // An output shape that disagrees with the size tensor.
    let bad = resize_model(c, vec![1, 2, 2, 2]);
    assert!(matches!(
        TfliteInterpreter::new(bad, None),
        Err(MlError::InvalidFormat(_))
    ));
    // Both flags: TFLite refuses the combination.
    let mut both = resize_model(c, Vec::new());
    both.subgraphs[0].operators[0].options = OpOptions::ResizeBilinear {
        align_corners: true,
        half_pixel_centers: true,
    };
    assert!(matches!(
        TfliteInterpreter::new(both, None),
        Err(MlError::InvalidFormat(_))
    ));
}
