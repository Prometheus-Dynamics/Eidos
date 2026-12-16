//! Zero-dependency pure-Rust TFLite (`"TFL3"`) FlatBuffer parser, EdgeTPU
//! `edgetpu-custom-op` delegate payload extractor, and zero-warm-alloc CPU
//! INT8/F32 interpreter.
//!
//! Besides the builtin ops in [`BuiltinOp`], the CPU interpreter runs one custom
//! op: `TFLite_Detection_PostProcess` (see [`crate::detection_postprocess`]).
//! Quantized `RELU`/`RELU6` requantize when their output's quantization differs from their
//! input's.
//!
//! Compiles in `#![no_std]` + `alloc` with zero `unsafe` code and zero C/C++
//! dependencies.

use alloc::boxed::Box;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use crate::backend::{
    AcceleratorKind, DType, EdgeTpuDelegatePayload, InferenceBackend, MlError, NPU_MAX_SLOTS,
    NpuDelegate, NpuInvokeTiming, TensorSpec,
};
use crate::detection_postprocess::{
    DETECTION_POSTPROCESS_CUSTOM_OP, DetectionPostProcessInputs, DetectionPostProcessOutputs,
    DetectionPostProcessParams, DetectionPostProcessScratch, detection_postprocess,
};
use crate::ops::{
    AddQuantParams, Conv2dParams, DepthwiseConv2dParams, Pool2dParams, ResizeBilinearParams,
    avg_pool2d_f32, avg_pool2d_i8, conv2d_f32, conv2d_i8, depthwise_conv2d_f32,
    depthwise_conv2d_i8, fully_connected_f32, fully_connected_i8, max_pool2d_f32, max_pool2d_i8,
    relu_i8, relu6_i8, resize_bilinear_f32, resize_bilinear_i8_bytes, resize_bilinear_u8,
    softmax_f32,
};
use crate::quant::{
    FixedMultiplier, QuantParams, exp_f32, multiply_by_quantized_multiplier, quantize_multiplier,
    requantize_multiplier, sigmoid_f32,
};

/// Custom opcode name used by Coral EdgeTPU-compiled `.tflite` models.
pub const EDGETPU_CUSTOM_OP: &str = "edgetpu-custom-op";

// ---------------------------------------------------------------------------
// Minimal safe, bounds-checked FlatBuffer reader (zero unsafe)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct FbBuf<'a>(&'a [u8]);

impl<'a> FbBuf<'a> {
    #[inline]
    fn u8_at(&self, off: usize) -> Result<u8, MlError> {
        self.0
            .get(off)
            .copied()
            .ok_or(MlError::InvalidFormat("flatbuffer u8 out of bounds"))
    }

    #[inline]
    fn i8_at(&self, off: usize) -> Result<i8, MlError> {
        Ok(self.u8_at(off)? as i8)
    }

    #[inline]
    fn u16_at(&self, off: usize) -> Result<u16, MlError> {
        let s = self
            .0
            .get(off..off + 2)
            .ok_or(MlError::InvalidFormat("flatbuffer u16 out of bounds"))?;
        Ok(u16::from_le_bytes([s[0], s[1]]))
    }

    #[inline]
    fn i32_at(&self, off: usize) -> Result<i32, MlError> {
        let s = self
            .0
            .get(off..off + 4)
            .ok_or(MlError::InvalidFormat("flatbuffer i32 out of bounds"))?;
        Ok(i32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }

    #[inline]
    fn u32_at(&self, off: usize) -> Result<u32, MlError> {
        let s = self
            .0
            .get(off..off + 4)
            .ok_or(MlError::InvalidFormat("flatbuffer u32 out of bounds"))?;
        Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }

    #[inline]
    fn i64_at(&self, off: usize) -> Result<i64, MlError> {
        let s = self
            .0
            .get(off..off + 8)
            .ok_or(MlError::InvalidFormat("flatbuffer i64 out of bounds"))?;
        Ok(i64::from_le_bytes([
            s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7],
        ]))
    }

    #[inline]
    fn f32_at(&self, off: usize) -> Result<f32, MlError> {
        Ok(f32::from_bits(self.u32_at(off)?))
    }

    fn follow_uoffset(&self, pos: usize) -> Result<usize, MlError> {
        let rel = self.u32_at(pos)? as usize;
        let target = pos
            .checked_add(rel)
            .ok_or(MlError::InvalidFormat("flatbuffer uoffset overflow"))?;
        if target > self.0.len() {
            return Err(MlError::InvalidFormat("flatbuffer uoffset out of bounds"));
        }
        Ok(target)
    }

    fn read_string(&self, pos: usize) -> Result<String, MlError> {
        let start = self.follow_uoffset(pos)?;
        let len = self.u32_at(start)? as usize;
        let bytes = self
            .0
            .get(start + 4..start + 4 + len)
            .ok_or(MlError::InvalidFormat("flatbuffer string out of bounds"))?;
        Ok(core::str::from_utf8(bytes).unwrap_or("").to_string())
    }

    fn read_byte_vec(&self, pos: usize) -> Result<&'a [u8], MlError> {
        let start = self.follow_uoffset(pos)?;
        let len = self.u32_at(start)? as usize;
        self.0
            .get(start + 4..start + 4 + len)
            .ok_or(MlError::InvalidFormat("flatbuffer byte vec out of bounds"))
    }

    fn read_i32_vec(&self, pos: usize) -> Result<Vec<i32>, MlError> {
        let start = self.follow_uoffset(pos)?;
        let len = self.u32_at(start)? as usize;
        let mut out = Vec::with_capacity(len);
        for i in 0..len {
            out.push(self.i32_at(start + 4 + i * 4)?);
        }
        Ok(out)
    }

    fn read_f32_vec(&self, pos: usize) -> Result<Vec<f32>, MlError> {
        let start = self.follow_uoffset(pos)?;
        let len = self.u32_at(start)? as usize;
        let mut out = Vec::with_capacity(len);
        for i in 0..len {
            out.push(self.f32_at(start + 4 + i * 4)?);
        }
        Ok(out)
    }

    fn read_i64_vec(&self, pos: usize) -> Result<Vec<i64>, MlError> {
        let start = self.follow_uoffset(pos)?;
        let len = self.u32_at(start)? as usize;
        let mut out = Vec::with_capacity(len);
        for i in 0..len {
            out.push(self.i64_at(start + 4 + i * 8)?);
        }
        Ok(out)
    }

    fn read_table_vec(&self, pos: usize) -> Result<Vec<FbTable<'a>>, MlError> {
        let start = self.follow_uoffset(pos)?;
        let len = self.u32_at(start)? as usize;
        let mut out = Vec::with_capacity(len);
        for i in 0..len {
            let elem_pos = start + 4 + i * 4;
            let tbl_off = self.follow_uoffset(elem_pos)?;
            out.push(FbTable::new(*self, tbl_off)?);
        }
        Ok(out)
    }
}

#[derive(Clone, Copy)]
struct FbTable<'a> {
    buf: FbBuf<'a>,
    pos: usize,
    vtable: usize,
    vtable_len: usize,
}

impl<'a> FbTable<'a> {
    fn new(buf: FbBuf<'a>, pos: usize) -> Result<Self, MlError> {
        let soff = buf.i32_at(pos)?;
        let vtable = (pos as isize - soff as isize) as usize;
        let vtable_len = usize::from(buf.u16_at(vtable)?);
        if vtable + vtable_len > buf.0.len() || vtable_len < 4 {
            return Err(MlError::InvalidFormat("invalid flatbuffer vtable"));
        }
        Ok(Self {
            buf,
            pos,
            vtable,
            vtable_len,
        })
    }

    #[inline]
    fn field_pos(&self, slot: usize) -> Option<usize> {
        let voff = 4 + slot * 2;
        if voff + 2 > self.vtable_len {
            return None;
        }
        let rel = usize::from(self.buf.u16_at(self.vtable + voff).ok()?);
        if rel == 0 {
            return None;
        }
        let abs = self.pos.checked_add(rel)?;
        (abs < self.buf.0.len()).then_some(abs)
    }

    fn u8_field(&self, slot: usize, default: u8) -> Result<u8, MlError> {
        match self.field_pos(slot) {
            Some(p) => self.buf.u8_at(p),
            None => Ok(default),
        }
    }

    fn i8_field(&self, slot: usize, default: i8) -> Result<i8, MlError> {
        match self.field_pos(slot) {
            Some(p) => self.buf.i8_at(p),
            None => Ok(default),
        }
    }

    fn i32_field(&self, slot: usize, default: i32) -> Result<i32, MlError> {
        match self.field_pos(slot) {
            Some(p) => self.buf.i32_at(p),
            None => Ok(default),
        }
    }

    fn u32_field(&self, slot: usize, default: u32) -> Result<u32, MlError> {
        match self.field_pos(slot) {
            Some(p) => self.buf.u32_at(p),
            None => Ok(default),
        }
    }

    fn f32_field(&self, slot: usize, default: f32) -> Result<f32, MlError> {
        match self.field_pos(slot) {
            Some(p) => self.buf.f32_at(p),
            None => Ok(default),
        }
    }

    fn bool_field(&self, slot: usize, default: bool) -> Result<bool, MlError> {
        match self.field_pos(slot) {
            Some(p) => Ok(self.buf.u8_at(p)? != 0),
            None => Ok(default),
        }
    }

    fn table_field(&self, slot: usize) -> Result<Option<FbTable<'a>>, MlError> {
        match self.field_pos(slot) {
            Some(p) => {
                let off = self.buf.follow_uoffset(p)?;
                Ok(Some(FbTable::new(self.buf, off)?))
            }
            None => Ok(None),
        }
    }
}

// ---------------------------------------------------------------------------
// Parsed TFLite IR
// ---------------------------------------------------------------------------

/// TFLite `BuiltinOperator` opcodes supported by `eidos-ml`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuiltinOp {
    Add,
    AveragePool2d,
    Concatenation,
    Conv2d,
    DepthwiseConv2d,
    Dequantize,
    FullyConnected,
    Logistic,
    MaxPool2d,
    Mul,
    Relu,
    Relu6,
    Reshape,
    /// `RESIZE_BILINEAR` (23), with TFLite's reference semantics for no flag,
    /// `align_corners` and `half_pixel_centers` (both at once is refused, as TFLite does), the
    /// output size from a constant size tensor; f32, and uint8/int8 in the integer domain when
    /// the input and output quantization match, else through f32.
    ResizeBilinear,
    Softmax,
    Custom,
    Pad,
    Transpose,
    Mean,
    Sub,
    Squeeze,
    StridedSlice,
    Split,
    PadV2,
    Slice,
    ResizeNearestNeighbor,
    LeakyRelu,
    SplitV,
    Quantize,
    Unknown(i32),
}

impl BuiltinOp {
    pub fn from_code(code: i32) -> Self {
        match code {
            0 => Self::Add,
            1 => Self::AveragePool2d,
            2 => Self::Concatenation,
            3 => Self::Conv2d,
            4 => Self::DepthwiseConv2d,
            6 => Self::Dequantize,
            9 => Self::FullyConnected,
            14 => Self::Logistic,
            17 => Self::MaxPool2d,
            18 => Self::Mul,
            19 => Self::Relu,
            21 => Self::Relu6,
            22 => Self::Reshape,
            23 => Self::ResizeBilinear,
            25 => Self::Softmax,
            32 => Self::Custom,
            34 => Self::Pad,
            39 => Self::Transpose,
            40 => Self::Mean,
            41 => Self::Sub,
            43 => Self::Squeeze,
            45 => Self::StridedSlice,
            49 => Self::Split,
            60 => Self::PadV2,
            65 => Self::Slice,
            97 => Self::ResizeNearestNeighbor,
            98 => Self::LeakyRelu,
            102 => Self::SplitV,
            114 => Self::Quantize,
            other => Self::Unknown(other),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaddingKind {
    Same,
    Valid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FusedActivation {
    None,
    Relu,
    ReluN1To1,
    Relu6,
}

impl FusedActivation {
    fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Relu,
            2 => Self::ReluN1To1,
            3 => Self::Relu6,
            _ => Self::None,
        }
    }

    fn i8_bounds(self, q: QuantParams) -> (i8, i8) {
        match self {
            Self::None => (i8::MIN, i8::MAX),
            Self::Relu => (q.zero_point.clamp(-128, 127) as i8, i8::MAX),
            Self::ReluN1To1 => (q.quantize_i8(-1.0), q.quantize_i8(1.0)),
            Self::Relu6 => (q.zero_point.clamp(-128, 127) as i8, q.quantize_i8(6.0)),
        }
    }

    fn f32_bounds(self) -> (f32, f32) {
        match self {
            Self::None => (f32::NEG_INFINITY, f32::INFINITY),
            Self::Relu => (0.0, f32::INFINITY),
            Self::ReluN1To1 => (-1.0, 1.0),
            Self::Relu6 => (0.0, 6.0),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OpCode {
    pub builtin: BuiltinOp,
    pub custom_code: String,
    pub version: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TfliteTensor {
    pub name: String,
    pub shape: Vec<usize>,
    pub dtype: DType,
    pub buffer: usize,
    pub scales: Vec<f32>,
    pub zero_points: Vec<i32>,
}

impl TfliteTensor {
    #[inline]
    pub fn elem_count(&self) -> usize {
        self.shape.iter().copied().product::<usize>().max(1)
    }

    pub fn primary_quant(&self) -> QuantParams {
        QuantParams {
            scale: self.scales.first().copied().unwrap_or(1.0),
            zero_point: self.zero_points.first().copied().unwrap_or(0),
        }
    }

    /// Returns quantization params in the signed `i8` domain (`zp - 128` for
    /// `DType::U8`, unchanged for `DType::I8`).
    #[inline]
    pub fn shifted_quant(&self) -> QuantParams {
        let q = self.primary_quant();
        if self.dtype == DType::U8 {
            q.u8_as_shifted_i8()
        } else {
            q
        }
    }

    pub fn to_spec(&self) -> TensorSpec {
        TensorSpec {
            name: self.name.clone(),
            shape: self.shape.clone(),
            dtype: self.dtype,
            quant: self.primary_quant(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OpOptions {
    None,
    Conv2d {
        padding: PaddingKind,
        stride_w: usize,
        stride_h: usize,
        dilation_w: usize,
        dilation_h: usize,
        activation: FusedActivation,
    },
    DepthwiseConv2d {
        padding: PaddingKind,
        stride_w: usize,
        stride_h: usize,
        depth_multiplier: usize,
        activation: FusedActivation,
    },
    Pool2d {
        padding: PaddingKind,
        stride_w: usize,
        stride_h: usize,
        filter_w: usize,
        filter_h: usize,
        activation: FusedActivation,
    },
    ActivationOnly(FusedActivation),
    Softmax {
        beta: f32,
    },
    Concatenation {
        axis: i32,
        activation: FusedActivation,
    },
    StridedSlice {
        begin_mask: i32,
        end_mask: i32,
        ellipsis_mask: i32,
        new_axis_mask: i32,
        shrink_axis_mask: i32,
    },
    ResizeNearestNeighbor {
        align_corners: bool,
        half_pixel_centers: bool,
    },
    ResizeBilinear {
        align_corners: bool,
        half_pixel_centers: bool,
    },
    LeakyRelu {
        alpha: f32,
    },
    Reducer {
        keep_dims: bool,
    },
    Split {
        num_splits: i32,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct TfliteOp {
    pub opcode_index: usize,
    pub inputs: Vec<i32>,
    pub outputs: Vec<i32>,
    pub options: OpOptions,
    pub custom_options: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TfliteSubgraph {
    pub name: String,
    pub tensors: Vec<TfliteTensor>,
    pub inputs: Vec<usize>,
    pub outputs: Vec<usize>,
    pub operators: Vec<TfliteOp>,
}

/// Parsed TFLite model (pure Rust, `#![no_std]` + `alloc`).
#[derive(Clone, Debug, PartialEq)]
pub struct TfliteModel {
    pub version: u32,
    pub description: String,
    pub opcodes: Vec<OpCode>,
    pub subgraphs: Vec<TfliteSubgraph>,
    pub buffers: Vec<Vec<u8>>,
}

impl TfliteModel {
    /// Parses a binary `.tflite` FlatBuffer blob (verifying the `"TFL3"` file
    /// identifier).
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, MlError> {
        if bytes.len() < 8 {
            return Err(MlError::InvalidFormat("tflite buffer shorter than 8 bytes"));
        }
        if &bytes[4..8] != b"TFL3" {
            return Err(MlError::InvalidFormat("missing TFL3 FlatBuffer identifier"));
        }
        let buf = FbBuf(bytes);
        let root_off = buf.follow_uoffset(0)?;
        let root = FbTable::new(buf, root_off)?;

        let version = root.u32_field(0, 3)?;

        // Field 1: operator_codes
        let mut opcodes = Vec::new();
        if let Some(p) = root.field_pos(1) {
            for tbl in buf.read_table_vec(p)? {
                let dep = i32::from(tbl.i8_field(0, 0)?);
                let custom_code = match tbl.field_pos(1) {
                    Some(cp) => buf.read_string(cp)?,
                    None => String::new(),
                };
                let op_ver = tbl.i32_field(2, 1)?;
                let code32 = tbl.i32_field(3, 0)?;
                let effective = if code32 != 0 {
                    code32
                } else if !custom_code.is_empty() && dep == 0 {
                    32 // CUSTOM
                } else {
                    dep
                };
                opcodes.push(OpCode {
                    builtin: BuiltinOp::from_code(effective),
                    custom_code,
                    version: op_ver,
                });
            }
        }

        // Field 3: description
        let description = match root.field_pos(3) {
            Some(p) => buf.read_string(p)?,
            None => String::new(),
        };

        // Field 4: buffers
        let mut buffers = Vec::new();
        if let Some(p) = root.field_pos(4) {
            for tbl in buf.read_table_vec(p)? {
                let data = match tbl.field_pos(0) {
                    Some(dp) => buf.read_byte_vec(dp)?.to_vec(),
                    None => Vec::new(),
                };
                buffers.push(data);
            }
        }

        // Field 2: subgraphs
        let mut subgraphs = Vec::new();
        if let Some(p) = root.field_pos(2) {
            for sg_tbl in buf.read_table_vec(p)? {
                let mut tensors = Vec::new();
                if let Some(tp) = sg_tbl.field_pos(0) {
                    for t_tbl in buf.read_table_vec(tp)? {
                        let shape_i32 = match t_tbl.field_pos(0) {
                            Some(sp) => buf.read_i32_vec(sp)?,
                            None => Vec::new(),
                        };
                        let shape = shape_i32.into_iter().map(|d| d.max(0) as usize).collect();
                        let ttype = t_tbl.u8_field(1, 0)?;
                        let dtype = match ttype {
                            0 => DType::F32,
                            2 => DType::I32,
                            3 => DType::U8,
                            4 => DType::I64,
                            9 => DType::I8,
                            _ => {
                                return Err(MlError::InvalidFormat(
                                    "unsupported TFLite TensorType",
                                ));
                            }
                        };
                        let buffer = t_tbl.u32_field(2, 0)? as usize;
                        let name = match t_tbl.field_pos(3) {
                            Some(np) => buf.read_string(np)?,
                            None => String::new(),
                        };
                        let (scales, zero_points) = match t_tbl.table_field(4)? {
                            Some(q_tbl) => {
                                let sc = match q_tbl.field_pos(2) {
                                    Some(qp) => buf.read_f32_vec(qp)?,
                                    None => Vec::new(),
                                };
                                let zp = match q_tbl.field_pos(3) {
                                    Some(qp) => buf
                                        .read_i64_vec(qp)?
                                        .into_iter()
                                        .map(|z| z as i32)
                                        .collect(),
                                    None => Vec::new(),
                                };
                                (sc, zp)
                            }
                            None => (Vec::new(), Vec::new()),
                        };
                        tensors.push(TfliteTensor {
                            name,
                            shape,
                            dtype,
                            buffer,
                            scales,
                            zero_points,
                        });
                    }
                }

                let inputs = match sg_tbl.field_pos(1) {
                    Some(ip) => buf
                        .read_i32_vec(ip)?
                        .into_iter()
                        .filter(|&i| i >= 0)
                        .map(|i| i as usize)
                        .collect(),
                    None => Vec::new(),
                };
                let outputs = match sg_tbl.field_pos(2) {
                    Some(op) => buf
                        .read_i32_vec(op)?
                        .into_iter()
                        .filter(|&i| i >= 0)
                        .map(|i| i as usize)
                        .collect(),
                    None => Vec::new(),
                };

                let mut operators = Vec::new();
                if let Some(op_p) = sg_tbl.field_pos(3) {
                    for op_tbl in buf.read_table_vec(op_p)? {
                        let opcode_index = op_tbl.u32_field(0, 0)? as usize;
                        let op_inputs = match op_tbl.field_pos(1) {
                            Some(p) => buf.read_i32_vec(p)?,
                            None => Vec::new(),
                        };
                        let op_outputs = match op_tbl.field_pos(2) {
                            Some(p) => buf.read_i32_vec(p)?,
                            None => Vec::new(),
                        };
                        let opt_type = op_tbl.u8_field(3, 0)?;
                        let options = match (opt_type, op_tbl.table_field(4)?) {
                            (1, Some(ot)) => OpOptions::Conv2d {
                                padding: if ot.u8_field(0, 0)? == 1 {
                                    PaddingKind::Valid
                                } else {
                                    PaddingKind::Same
                                },
                                stride_w: ot.i32_field(1, 1)?.max(1) as usize,
                                stride_h: ot.i32_field(2, 1)?.max(1) as usize,
                                activation: FusedActivation::from_u8(ot.u8_field(3, 0)?),
                                dilation_w: ot.i32_field(4, 1)?.max(1) as usize,
                                dilation_h: ot.i32_field(5, 1)?.max(1) as usize,
                            },
                            (2, Some(ot)) => OpOptions::DepthwiseConv2d {
                                padding: if ot.u8_field(0, 0)? == 1 {
                                    PaddingKind::Valid
                                } else {
                                    PaddingKind::Same
                                },
                                stride_w: ot.i32_field(1, 1)?.max(1) as usize,
                                stride_h: ot.i32_field(2, 1)?.max(1) as usize,
                                depth_multiplier: ot.i32_field(3, 1)?.max(1) as usize,
                                activation: FusedActivation::from_u8(ot.u8_field(4, 0)?),
                            },
                            (4 | 5, Some(ot)) => OpOptions::Pool2d {
                                padding: if ot.u8_field(0, 0)? == 1 {
                                    PaddingKind::Valid
                                } else {
                                    PaddingKind::Same
                                },
                                stride_w: ot.i32_field(1, 1)?.max(1) as usize,
                                stride_h: ot.i32_field(2, 1)?.max(1) as usize,
                                filter_w: ot.i32_field(3, 1)?.max(1) as usize,
                                filter_h: ot.i32_field(4, 1)?.max(1) as usize,
                                activation: FusedActivation::from_u8(ot.u8_field(5, 0)?),
                            },
                            (9, Some(ot)) => OpOptions::Softmax {
                                beta: ot.f32_field(0, 1.0)?,
                            },
                            (10, Some(ot)) => OpOptions::Concatenation {
                                axis: ot.i32_field(0, 0)?,
                                activation: FusedActivation::from_u8(ot.u8_field(1, 0)?),
                            },
                            // AddOptions, MulOptions, SubOptions.
                            (11 | 21 | 28, Some(ot)) => OpOptions::ActivationOnly(
                                FusedActivation::from_u8(ot.u8_field(0, 0)?),
                            ),
                            // ResizeBilinearOptions: slots 0 and 1 are the deprecated sizes.
                            (15, Some(ot)) => OpOptions::ResizeBilinear {
                                align_corners: ot.bool_field(2, false)?,
                                half_pixel_centers: ot.bool_field(3, false)?,
                            },
                            (32, Some(ot)) => OpOptions::StridedSlice {
                                begin_mask: ot.i32_field(0, 0)?,
                                end_mask: ot.i32_field(1, 0)?,
                                ellipsis_mask: ot.i32_field(2, 0)?,
                                new_axis_mask: ot.i32_field(3, 0)?,
                                shrink_axis_mask: ot.i32_field(4, 0)?,
                            },
                            (34, Some(ot)) => OpOptions::Reducer {
                                keep_dims: ot.bool_field(0, false)?,
                            },
                            (36 | 79, Some(ot)) => OpOptions::Split {
                                num_splits: ot.i32_field(0, 1)?,
                            },
                            (74, Some(ot)) => OpOptions::ResizeNearestNeighbor {
                                align_corners: ot.bool_field(0, false)?,
                                half_pixel_centers: ot.bool_field(1, false)?,
                            },
                            (75, Some(ot)) => OpOptions::LeakyRelu {
                                alpha: ot.f32_field(0, 0.2)?,
                            },
                            _ => OpOptions::None,
                        };
                        let custom_options = match op_tbl.field_pos(5) {
                            Some(cp) => buf.read_byte_vec(cp)?.to_vec(),
                            None => Vec::new(),
                        };
                        operators.push(TfliteOp {
                            opcode_index,
                            inputs: op_inputs,
                            outputs: op_outputs,
                            options,
                            custom_options,
                        });
                    }
                }

                let name = match sg_tbl.field_pos(4) {
                    Some(np) => buf.read_string(np)?,
                    None => String::new(),
                };
                subgraphs.push(TfliteSubgraph {
                    name,
                    tensors,
                    inputs,
                    outputs,
                    operators,
                });
            }
        }

        if subgraphs.is_empty() {
            return Err(MlError::InvalidFormat("tflite model contains no subgraphs"));
        }
        Ok(Self {
            version,
            description,
            opcodes,
            subgraphs,
            buffers,
        })
    }

    /// Extracts all `edgetpu-custom-op` delegate executable payloads present in
    /// the model, for an [`NpuDelegate`] to convert and load.
    pub fn edgetpu_delegates(&self) -> Vec<EdgeTpuDelegatePayload> {
        let mut out = Vec::new();
        for (sg_idx, sg) in self.subgraphs.iter().enumerate() {
            for (op_idx, op) in sg.operators.iter().enumerate() {
                if let Some(code) = self.opcodes.get(op.opcode_index)
                    && code.custom_code == EDGETPU_CUSTOM_OP
                {
                    out.push(EdgeTpuDelegatePayload {
                        subgraph_index: sg_idx,
                        op_index: op_idx,
                        input_tensors: op
                            .inputs
                            .iter()
                            .filter(|&&i| i >= 0)
                            .map(|&i| i as usize)
                            .collect(),
                        output_tensors: op
                            .outputs
                            .iter()
                            .filter(|&&i| i >= 0)
                            .map(|&i| i as usize)
                            .collect(),
                        executable_bytes: op.custom_options.clone(),
                    });
                }
            }
        }
        out
    }

    /// Returns `true` if any operator targets Coral EdgeTPU (`edgetpu-custom-op`).
    pub fn has_edgetpu_ops(&self) -> bool {
        self.opcodes
            .iter()
            .any(|c| c.custom_code == EDGETPU_CUSTOM_OP)
    }

    /// When subgraph 0's outputs include the four outputs of a `TFLite_Detection_PostProcess`
    /// op, their positions among the model's outputs: `[boxes, classes, scores, count]`.
    pub fn detection_postprocess_outputs(&self) -> Option<[usize; 4]> {
        let sg = self.subgraphs.first()?;
        let op = sg.operators.iter().rev().find(|op| {
            self.opcodes
                .get(op.opcode_index)
                .is_some_and(|c| c.custom_code == DETECTION_POSTPROCESS_CUSTOM_OP)
        })?;
        let mut at = [0usize; 4];
        for (slot, &t) in at.iter_mut().zip(op.outputs.get(..4)?) {
            let t = usize::try_from(t).ok()?;
            *slot = sg.outputs.iter().position(|&o| o == t)?;
        }
        Some(at)
    }
}

/// Reads `params` for each `TFLite_Detection_PostProcess` op of subgraph 0, checks its tensors
/// and gives its outputs their shapes (`[1, M, 4]`, `[1, M]`, `[1, M]`, `[1]`), which models
/// leave dynamic. Returns the params per op index.
fn prepare_detection_postprocess(
    model: &mut TfliteModel,
) -> Result<Vec<Option<DetectionPostProcessParams>>, MlError> {
    let Some(sg) = model.subgraphs.first_mut() else {
        return Ok(Vec::new());
    };
    let mut per_op = Vec::with_capacity(sg.operators.len());
    for op in &sg.operators {
        let is_det = model
            .opcodes
            .get(op.opcode_index)
            .is_some_and(|c| c.custom_code == DETECTION_POSTPROCESS_CUSTOM_OP);
        if !is_det {
            per_op.push(None);
            continue;
        }
        let params = DetectionPostProcessParams::from_custom_options(&op.custom_options)?;
        let tensor = |i: Option<&i32>| -> Result<usize, MlError> {
            i.copied()
                .and_then(|i| usize::try_from(i).ok())
                .filter(|&i| i < sg.tensors.len())
                .ok_or(MlError::InvalidFormat(
                    "TFLite_Detection_PostProcess needs 3 inputs and 4 outputs",
                ))
        };
        let (enc, cls, anc) = (
            tensor(op.inputs.first())?,
            tensor(op.inputs.get(1))?,
            tensor(op.inputs.get(2))?,
        );
        let outs = [
            tensor(op.outputs.first())?,
            tensor(op.outputs.get(1))?,
            tensor(op.outputs.get(2))?,
            tensor(op.outputs.get(3))?,
        ];
        let n = sg.tensors[anc].elem_count() / 4;
        let code = sg.tensors[enc].shape.last().copied().unwrap_or(0);
        let ncwb = sg.tensors[cls].shape.last().copied().unwrap_or(0);
        if sg.tensors[anc].elem_count() != n * 4
            || code < 4
            || sg.tensors[enc].elem_count() != n * code
            || ncwb < params.num_classes
            || ncwb > params.num_classes + 1
            || sg.tensors[cls].elem_count() != n * ncwb
        {
            return Err(MlError::InvalidFormat(
                "TFLite_Detection_PostProcess input shapes disagree with its anchors",
            ));
        }
        if outs.iter().any(|&o| sg.tensors[o].dtype != DType::F32) {
            return Err(MlError::InvalidFormat(
                "TFLite_Detection_PostProcess outputs must be float32",
            ));
        }
        let m = params.output_slots();
        sg.tensors[outs[0]].shape = vec![1, m, 4];
        sg.tensors[outs[1]].shape = vec![1, m];
        sg.tensors[outs[2]].shape = vec![1, m];
        sg.tensors[outs[3]].shape = vec![1];
        per_op.push(Some(params));
    }
    Ok(per_op)
}

/// Checks each `RESIZE_BILINEAR` of subgraph 0 and gives its output the shape its constant
/// size tensor names (`[batches, height, width, channels]`), as models may leave it dynamic.
fn prepare_resize_bilinear(model: &mut TfliteModel) -> Result<(), MlError> {
    let Some(sg) = model.subgraphs.first_mut() else {
        return Ok(());
    };
    for op in &sg.operators {
        let is_resize = model
            .opcodes
            .get(op.opcode_index)
            .is_some_and(|c| c.builtin == BuiltinOp::ResizeBilinear);
        if !is_resize {
            continue;
        }
        if let OpOptions::ResizeBilinear {
            align_corners: true,
            half_pixel_centers: true,
        } = op.options
        {
            return Err(MlError::InvalidFormat(
                "RESIZE_BILINEAR with both align_corners and half_pixel_centers",
            ));
        }
        let idx = |i: Option<&i32>| {
            i.copied()
                .and_then(|i| usize::try_from(i).ok())
                .filter(|&i| i < sg.tensors.len())
                .ok_or(MlError::InvalidFormat(
                    "RESIZE_BILINEAR needs an input, a size and an output",
                ))
        };
        let (input, size, output) = (
            idx(op.inputs.first())?,
            idx(op.inputs.get(1))?,
            idx(op.outputs.first())?,
        );
        let &[n, _, _, c] = sg.tensors[input].shape.as_slice() else {
            return Err(MlError::InvalidFormat("RESIZE_BILINEAR input must be 4-D"));
        };
        let size_bytes = model
            .buffers
            .get(sg.tensors[size].buffer)
            .map_or(&[][..], Vec::as_slice);
        if size_bytes.len() >= 8 && sg.tensors[size].dtype == DType::I32 {
            let h =
                i32::from_le_bytes([size_bytes[0], size_bytes[1], size_bytes[2], size_bytes[3]]);
            let w =
                i32::from_le_bytes([size_bytes[4], size_bytes[5], size_bytes[6], size_bytes[7]]);
            let (Ok(h @ 1..), Ok(w @ 1..)) = (usize::try_from(h), usize::try_from(w)) else {
                return Err(MlError::InvalidFormat(
                    "RESIZE_BILINEAR size must be positive",
                ));
            };
            let shape = vec![n, h, w, c];
            let out = &mut sg.tensors[output].shape;
            if !out.is_empty() && *out != shape {
                return Err(MlError::InvalidFormat(
                    "RESIZE_BILINEAR output shape disagrees with its size tensor",
                ));
            }
            *out = shape;
        } else if sg.tensors[output].shape.len() != 4 {
            return Err(MlError::InvalidFormat(
                "RESIZE_BILINEAR with a computed size needs a 4-D output shape",
            ));
        }
    }
    Ok(())
}

/// Copies or dequantizes (per-tensor params) `bytes` of tensor `t` into `dst` as `f32`.
fn tensor_to_f32(bytes: &[u8], t: &TfliteTensor, dst: &mut Vec<f32>) -> Result<(), MlError> {
    let q = t.primary_quant();
    match t.dtype {
        DType::F32 => fill_f32_from_bytes(bytes, dst),
        DType::U8 => {
            dst.clear();
            dst.extend(bytes.iter().map(|&b| q.dequantize_u8(b)));
        }
        DType::I8 => {
            dst.clear();
            dst.extend(bytes.iter().map(|&b| q.dequantize_i8(b as i8)));
        }
        _ => {
            return Err(MlError::UnsupportedOp("tensor dtype is not f32, u8 or i8"));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Zero-warm-alloc CPU Interpreter (+ optional NPU delegate hook)
// ---------------------------------------------------------------------------

struct PrecomputedOp {
    builtin: BuiltinOp,
    op: TfliteOp,
    multipliers: Vec<FixedMultiplier>,
    add_params: Option<AddQuantParams>,
    edgetpu_payload: Option<EdgeTpuDelegatePayload>,
    /// Pre-converted constant INT8/shifted-U8 weights (empty if dynamic or F32).
    weights_i8: Vec<i8>,
    /// Pre-converted constant F32 weights (empty if dynamic or quantized).
    weights_f32: Vec<f32>,
    /// Pre-converted constant I32 bias (empty if absent or dynamic).
    bias_i32: Vec<i32>,
    /// Pre-converted constant F32 bias (empty if absent or dynamic).
    bias_f32: Vec<f32>,
    /// Options of a `TFLite_Detection_PostProcess` op (its constant anchors, dequantized, are
    /// in `weights_f32`).
    det_post: Option<DetectionPostProcessParams>,
}

/// Pre-allocated typed scratch buffers so [`TfliteInterpreter::run`] executes
/// every INT8, F32, and NPU delegate operator with **zero heap allocations**.
#[derive(Default)]
struct RunScratch {
    i8_a: Vec<i8>,
    i8_b: Vec<i8>,
    i8_out: Vec<i8>,
    i32_bias: Vec<i32>,
    f32_a: Vec<f32>,
    f32_b: Vec<f32>,
    f32_bias: Vec<f32>,
    f32_out: Vec<f32>,
    u8_tmp: Vec<u8>,
    edgetpu_out_bufs: Vec<Vec<u8>>,
    /// `TFLite_Detection_PostProcess`: inputs as `f32`, working storage, outputs.
    det_enc: Vec<f32>,
    det_scores: Vec<f32>,
    det_anchors: Vec<f32>,
    det: DetectionPostProcessScratch,
    det_boxes: Vec<f32>,
    det_classes: Vec<f32>,
    det_out_scores: Vec<f32>,
}

/// Pure-Rust TFLite CPU (and optional EdgeTPU NPU delegate) interpreter.
///
/// Pre-allocates all tensor arenas, scratch buffers, constant weight/bias
/// caches, and per-channel requantization multipliers during
/// [`TfliteInterpreter::new`] so steady-state [`InferenceBackend::run`]
/// performs **zero heap allocations**.
pub struct TfliteInterpreter {
    model: TfliteModel,
    input_specs: Vec<TensorSpec>,
    output_specs: Vec<TensorSpec>,
    /// Pre-allocated tensor storage (one flat byte buffer per tensor in subgraph 0).
    arena: Vec<Vec<u8>>,
    scratch: RunScratch,
    ops: Vec<PrecomputedOp>,
    npu_delegate: Option<Box<dyn NpuDelegate>>,
    active_accel: AcceleratorKind,
    last_npu_timing: NpuInvokeTiming,
}

fn compute_pad(in_dim: usize, k: usize, stride: usize, dil: usize, kind: PaddingKind) -> usize {
    match kind {
        PaddingKind::Valid => 0,
        PaddingKind::Same => {
            let out_dim = in_dim.div_ceil(stride);
            let eff_k = (k - 1) * dil + 1;
            let total = ((out_dim.saturating_sub(1)) * stride + eff_k).saturating_sub(in_dim);
            total / 2
        }
    }
}

/// Loads `I8` or `U8` arena bytes into `i8` scratch (`U8` is shifted by `^ 0x80`
/// so `(u - zp_u) == (s - (zp_u - 128))` holds identically for all INT8 kernels).
#[inline]
fn fill_i8_quant(bytes: &[u8], dtype: DType, dst: &mut Vec<i8>) {
    dst.clear();
    if dtype == DType::U8 {
        for &b in bytes {
            dst.push((b ^ 0x80) as i8);
        }
    } else {
        for &b in bytes {
            dst.push(b as i8);
        }
    }
}

/// Writes `i8` scratch back into an `I8` or `U8` arena buffer (`U8` unshifted by `^ 0x80`).
#[inline]
fn write_i8_quant(src: &[i8], dtype: DType, dst: &mut [u8]) {
    if dtype == DType::U8 {
        for (&s, d) in src.iter().zip(dst.iter_mut()) {
            *d = (s as u8) ^ 0x80;
        }
    } else {
        for (&s, d) in src.iter().zip(dst.iter_mut()) {
            *d = s as u8;
        }
    }
}

#[inline]
fn read_i32_stack(bytes: &[u8], out: &mut [i32]) -> usize {
    let mut n = 0;
    for c in bytes.chunks_exact(4) {
        if n >= out.len() {
            break;
        }
        out[n] = i32::from_le_bytes([c[0], c[1], c[2], c[3]]);
        n += 1;
    }
    n
}

#[inline]
fn build_unary_lut_q(
    in_dtype: DType,
    in_q: QuantParams,
    out_dtype: DType,
    out_q: QuantParams,
    f: impl Fn(f32) -> f32,
) -> [u8; 256] {
    let mut lut = [0u8; 256];
    for (raw, slot) in lut.iter_mut().enumerate() {
        let x = if in_dtype == DType::U8 {
            in_q.dequantize_u8(raw as u8)
        } else {
            in_q.dequantize_i8(raw as u8 as i8)
        };
        let y = f(x);
        *slot = if out_dtype == DType::U8 {
            out_q.quantize_u8(y)
        } else {
            out_q.quantize_i8(y) as u8
        };
    }
    lut
}

fn broadcast_strides(shape: &[usize], out_rank: usize) -> [usize; 8] {
    let mut strides = [0usize; 8];
    let rank = shape.len().min(out_rank);
    let mut s = 1usize;
    for k in 0..rank {
        let dim = shape[shape.len() - 1 - k];
        let out_axis = out_rank - 1 - k;
        strides[out_axis] = if dim > 1 { s } else { 0 };
        s *= dim.max(1);
    }
    strides
}

fn contiguous_strides(shape: &[usize]) -> [usize; 8] {
    let mut strides = [0usize; 8];
    let mut s = 1usize;
    for k in (0..shape.len().min(8)).rev() {
        strides[k] = s;
        s *= shape[k].max(1);
    }
    strides
}

#[derive(Clone, Copy)]
enum BinaryKind {
    Add,
    Sub,
    Mul,
}

fn exec_binary_i8(
    kind: BinaryKind,
    a: &[i8],
    a_shape: &[usize],
    b: &[i8],
    b_shape: &[usize],
    out_shape: &[usize],
    add_p: Option<AddQuantParams>,
    mul_p: Option<(i32, i32, i32, FixedMultiplier, i8, i8)>,
    out: &mut [i8],
) -> Result<(), MlError> {
    let eval = |va: i8, vb: i8| -> i8 {
        match kind {
            BinaryKind::Add | BinaryKind::Sub => {
                let p = add_p.unwrap();
                let shift = u32::from(p.left_shift.min(20));
                let shifted_a = (i32::from(va) - p.a_zp) << shift;
                let shifted_b = (i32::from(vb) - p.b_zp) << shift;
                let scaled_a = multiply_by_quantized_multiplier(shifted_a, p.a_mult);
                let scaled_b = multiply_by_quantized_multiplier(shifted_b, p.b_mult);
                let raw = if matches!(kind, BinaryKind::Sub) {
                    scaled_a.saturating_sub(scaled_b)
                } else {
                    scaled_a.saturating_add(scaled_b)
                };
                let out_v = multiply_by_quantized_multiplier(raw, p.out_mult) + p.out_zp;
                out_v.clamp(i32::from(p.act_min), i32::from(p.act_max)) as i8
            }
            BinaryKind::Mul => {
                let (a_zp, b_zp, out_zp, mult, act_min, act_max) = mul_p.unwrap();
                let prod = (i32::from(va) - a_zp) * (i32::from(vb) - b_zp);
                let out_v = multiply_by_quantized_multiplier(prod, mult) + out_zp;
                out_v.clamp(i32::from(act_min), i32::from(act_max)) as i8
            }
        }
    };

    if a.len() == out.len() && b.len() == out.len() {
        for ((&va, &vb), dst) in a.iter().zip(b.iter()).zip(out.iter_mut()) {
            *dst = eval(va, vb);
        }
        return Ok(());
    }
    if a.len() == out.len() && b.len() == 1 {
        let vb = b[0];
        for (&va, dst) in a.iter().zip(out.iter_mut()) {
            *dst = eval(va, vb);
        }
        return Ok(());
    }
    if b.len() == out.len() && a.len() == 1 {
        let va = a[0];
        for (&vb, dst) in b.iter().zip(out.iter_mut()) {
            *dst = eval(va, vb);
        }
        return Ok(());
    }

    let rank = out_shape.len();
    if rank > 8 {
        return Err(MlError::UnsupportedOp("binary op rank > 8"));
    }
    let sa = broadcast_strides(a_shape, rank);
    let sb = broadcast_strides(b_shape, rank);
    let mut coord = [0usize; 8];
    for dst in out.iter_mut() {
        let mut ia = 0usize;
        let mut ib = 0usize;
        for d in 0..rank {
            ia += coord[d] * sa[d];
            ib += coord[d] * sb[d];
        }
        *dst = eval(a[ia], b[ib]);
        for d in (0..rank).rev() {
            coord[d] += 1;
            if coord[d] < out_shape[d] {
                break;
            }
            coord[d] = 0;
        }
    }
    Ok(())
}

fn exec_binary_f32(
    kind: BinaryKind,
    a: &[f32],
    a_shape: &[usize],
    b: &[f32],
    b_shape: &[usize],
    out_shape: &[usize],
    fmin: f32,
    fmax: f32,
    out: &mut [f32],
) -> Result<(), MlError> {
    let eval = |va: f32, vb: f32| -> f32 {
        let v = match kind {
            BinaryKind::Add => va + vb,
            BinaryKind::Sub => va - vb,
            BinaryKind::Mul => va * vb,
        };
        v.clamp(fmin, fmax)
    };
    if a.len() == out.len() && b.len() == out.len() {
        for ((&va, &vb), dst) in a.iter().zip(b.iter()).zip(out.iter_mut()) {
            *dst = eval(va, vb);
        }
        return Ok(());
    }
    if a.len() == out.len() && b.len() == 1 {
        let vb = b[0];
        for (&va, dst) in a.iter().zip(out.iter_mut()) {
            *dst = eval(va, vb);
        }
        return Ok(());
    }
    if b.len() == out.len() && a.len() == 1 {
        let va = a[0];
        for (&vb, dst) in b.iter().zip(out.iter_mut()) {
            *dst = eval(va, vb);
        }
        return Ok(());
    }
    let rank = out_shape.len();
    if rank > 8 {
        return Err(MlError::UnsupportedOp("binary op rank > 8"));
    }
    let sa = broadcast_strides(a_shape, rank);
    let sb = broadcast_strides(b_shape, rank);
    let mut coord = [0usize; 8];
    for dst in out.iter_mut() {
        let mut ia = 0usize;
        let mut ib = 0usize;
        for d in 0..rank {
            ia += coord[d] * sa[d];
            ib += coord[d] * sb[d];
        }
        *dst = eval(a[ia], b[ib]);
        for d in (0..rank).rev() {
            coord[d] += 1;
            if coord[d] < out_shape[d] {
                break;
            }
            coord[d] = 0;
        }
    }
    Ok(())
}

fn exec_softmax_quant(
    src_bytes: &[u8],
    in_dtype: DType,
    in_scale: f32,
    beta: f32,
    out_dtype: DType,
    out_q: QuantParams,
    classes: usize,
    dst_bytes: &mut [u8],
) {
    if classes == 0 {
        return;
    }
    let eff_scale = in_scale * beta;
    let mut exp_lut = [0.0f32; 256];
    for (d, slot) in exp_lut.iter_mut().enumerate() {
        *slot = exp_f32(-(d as f32) * eff_scale);
    }
    let rows = src_bytes.len() / classes;
    for r in 0..rows {
        let src = &src_bytes[r * classes..(r + 1) * classes];
        let dst = &mut dst_bytes[r * classes..(r + 1) * classes];
        let mut max_v = i32::MIN;
        for &b in src {
            let v = if in_dtype == DType::U8 {
                i32::from(b)
            } else {
                i32::from(b as i8)
            };
            if v > max_v {
                max_v = v;
            }
        }
        let mut sum = 0.0f32;
        for &b in src {
            let v = if in_dtype == DType::U8 {
                i32::from(b)
            } else {
                i32::from(b as i8)
            };
            sum += exp_lut[(max_v - v).clamp(0, 255) as usize];
        }
        let inv_sum = if sum > 0.0 { 1.0 / sum } else { 0.0 };
        for (&b, out) in src.iter().zip(dst.iter_mut()) {
            let v = if in_dtype == DType::U8 {
                i32::from(b)
            } else {
                i32::from(b as i8)
            };
            let prob = exp_lut[(max_v - v).clamp(0, 255) as usize] * inv_sum;
            *out = if out_dtype == DType::U8 {
                out_q.quantize_u8(prob)
            } else {
                out_q.quantize_i8(prob) as u8
            };
        }
    }
}

#[inline]
fn grow_f32(v: &mut Vec<f32>, n: usize) {
    v.reserve(n.saturating_sub(v.len()));
}

#[inline]
fn fill_i32_from_bytes(bytes: &[u8], dst: &mut Vec<i32>) {
    dst.clear();
    for c in bytes.chunks_exact(4) {
        dst.push(i32::from_le_bytes([c[0], c[1], c[2], c[3]]));
    }
}

#[inline]
fn fill_f32_from_bytes(bytes: &[u8], dst: &mut Vec<f32>) {
    dst.clear();
    for c in bytes.chunks_exact(4) {
        dst.push(f32::from_le_bytes([c[0], c[1], c[2], c[3]]));
    }
}

#[inline]
fn write_f32_slice_into_bytes(src: &[f32], dst: &mut [u8]) {
    for (&v, chunk) in src.iter().zip(dst.chunks_exact_mut(4)) {
        chunk.copy_from_slice(&v.to_le_bytes());
    }
}

impl TfliteInterpreter {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, MlError> {
        let model = TfliteModel::from_bytes(bytes)?;
        Self::new(model, None)
    }

    pub fn new(
        mut model: TfliteModel,
        npu_delegate: Option<Box<dyn NpuDelegate>>,
    ) -> Result<Self, MlError> {
        let det_params = prepare_detection_postprocess(&mut model)?;
        prepare_resize_bilinear(&mut model)?;
        let sg = model
            .subgraphs
            .first()
            .ok_or(MlError::InvalidFormat("no subgraph 0"))?;

        let input_specs: Vec<TensorSpec> = sg
            .inputs
            .iter()
            .map(|&idx| {
                sg.tensors
                    .get(idx)
                    .map(TfliteTensor::to_spec)
                    .ok_or(MlError::IndexOutOfBounds("subgraph input tensor index"))
            })
            .collect::<Result<_, _>>()?;
        let output_specs: Vec<TensorSpec> = sg
            .outputs
            .iter()
            .map(|&idx| {
                sg.tensors
                    .get(idx)
                    .map(TfliteTensor::to_spec)
                    .ok_or(MlError::IndexOutOfBounds("subgraph output tensor index"))
            })
            .collect::<Result<_, _>>()?;

        // Pre-allocate tensor arena; initialize constant tensors from model buffers.
        let mut arena = Vec::with_capacity(sg.tensors.len());
        let mut max_i8_elems = 0usize;
        let mut max_f32_elems = 0usize;
        let mut max_i32_elems = 0usize;
        let mut max_bytes = 0usize;
        for t in &sg.tensors {
            let spec = t.to_spec();
            let elems = spec.elem_count();
            let need = spec.byte_len();
            max_bytes = max_bytes.max(need);
            match t.dtype {
                DType::I8 | DType::U8 => max_i8_elems = max_i8_elems.max(elems),
                DType::F32 => max_f32_elems = max_f32_elems.max(elems),
                DType::I32 => max_i32_elems = max_i32_elems.max(elems),
                DType::I64 => {}
            }
            let mut slot = vec![0u8; need];
            if let Some(buf) = model.buffers.get(t.buffer)
                && !buf.is_empty()
            {
                let copy_len = buf.len().min(slot.len());
                slot[..copy_len].copy_from_slice(&buf[..copy_len]);
            }
            arena.push(slot);
        }
        // Also ensure f32 scratch fits Quantize/Dequantize conversions when mixed dtypes appear.
        let max_mixed = max_f32_elems.max(max_i8_elems);
        let mut scratch = RunScratch {
            i8_a: Vec::with_capacity(max_i8_elems),
            i8_b: Vec::with_capacity(max_i8_elems),
            i8_out: Vec::with_capacity(max_i8_elems),
            i32_bias: Vec::with_capacity(max_i32_elems),
            f32_a: Vec::with_capacity(max_mixed),
            f32_b: Vec::with_capacity(max_f32_elems),
            f32_bias: Vec::with_capacity(max_f32_elems),
            f32_out: Vec::with_capacity(max_mixed),
            u8_tmp: Vec::with_capacity(max_bytes),
            edgetpu_out_bufs: Vec::new(),
            ..RunScratch::default()
        };

        // Precompute per-op fixed-point multipliers and constant weights/biases so
        // `run()` does 0 float/heap setup and never re-decodes constant weights.
        let mut ops = Vec::with_capacity(sg.operators.len());
        let mut uses_npu = false;
        let mut max_edgetpu_out = 0usize;
        for (op_idx, op) in sg.operators.iter().enumerate() {
            let opcode = model
                .opcodes
                .get(op.opcode_index)
                .ok_or(MlError::IndexOutOfBounds("operator opcode_index"))?;
            let mut multipliers = Vec::new();
            let mut add_params = None;
            let mut edgetpu_payload = None;
            let mut weights_i8 = Vec::new();
            let mut weights_f32 = Vec::new();
            let mut bias_i32 = Vec::new();
            let mut bias_f32 = Vec::new();
            let det_post = det_params.get(op_idx).copied().flatten();

            if let Some(params) = det_post {
                // `prepare_detection_postprocess` checked the indices and shapes.
                let t = |k: usize| &sg.tensors[op.inputs[k] as usize];
                let (enc_t, cls_t, anc_t) = (t(0), t(1), t(2));
                let n = anc_t.elem_count() / 4;
                let anc_is_const = model
                    .buffers
                    .get(anc_t.buffer)
                    .is_some_and(|b| !b.is_empty());
                if anc_is_const {
                    tensor_to_f32(&arena[op.inputs[2] as usize], anc_t, &mut weights_f32)?;
                } else {
                    grow_f32(&mut scratch.det_anchors, n * 4);
                }
                grow_f32(&mut scratch.det_enc, enc_t.elem_count());
                grow_f32(&mut scratch.det_scores, cls_t.elem_count());
                scratch.det.reserve(n, &params);
                let m = params.output_slots();
                grow_f32(&mut scratch.det_boxes, m * 4);
                grow_f32(&mut scratch.det_classes, m);
                grow_f32(&mut scratch.det_out_scores, m);
            } else if opcode.custom_code == EDGETPU_CUSTOM_OP {
                uses_npu = true;
                let input_tensors: Vec<usize> = op
                    .inputs
                    .iter()
                    .filter(|&&i| i >= 0)
                    .map(|&i| i as usize)
                    .collect();
                let output_tensors: Vec<usize> = op
                    .outputs
                    .iter()
                    .filter(|&&i| i >= 0)
                    .map(|&i| i as usize)
                    .collect();
                if input_tensors.len() > NPU_MAX_SLOTS || output_tensors.len() > NPU_MAX_SLOTS {
                    return Err(MlError::InvalidFormat(
                        "edgetpu-custom-op has more tensors than NPU_MAX_SLOTS",
                    ));
                }
                let all = || input_tensors.iter().chain(&output_tensors);
                if all().any(|&t| t >= sg.tensors.len()) {
                    return Err(MlError::IndexOutOfBounds("edgetpu-custom-op tensor index"));
                }
                if all()
                    .enumerate()
                    .any(|(k, t)| all().skip(k + 1).any(|u| u == t))
                {
                    return Err(MlError::InvalidFormat(
                        "edgetpu-custom-op names one tensor twice",
                    ));
                }
                max_edgetpu_out = max_edgetpu_out.max(output_tensors.len());
                edgetpu_payload = Some(EdgeTpuDelegatePayload {
                    subgraph_index: 0,
                    op_index: op_idx,
                    input_tensors,
                    output_tensors,
                    executable_bytes: op.custom_options.clone(),
                });
            } else if matches!(
                opcode.builtin,
                BuiltinOp::Conv2d | BuiltinOp::DepthwiseConv2d | BuiltinOp::FullyConnected
            ) && op.inputs.len() >= 2
                && !op.outputs.is_empty()
            {
                let in_t = &sg.tensors[op.inputs[0] as usize];
                let w_idx = op.inputs[1] as usize;
                let w_t = &sg.tensors[w_idx];
                let out_t = &sg.tensors[op.outputs[0] as usize];
                let in_s = in_t.primary_quant().scale;
                let out_s = out_t.primary_quant().scale;
                if w_t.scales.is_empty() {
                    multipliers.push(requantize_multiplier(in_s, 1.0, out_s));
                } else {
                    for &ws in &w_t.scales {
                        multipliers.push(requantize_multiplier(in_s, ws, out_s));
                    }
                }
                let w_is_const = model.buffers.get(w_t.buffer).is_some_and(|b| !b.is_empty());
                if w_is_const {
                    match w_t.dtype {
                        DType::I8 | DType::U8 => {
                            fill_i8_quant(&arena[w_idx], w_t.dtype, &mut weights_i8);
                        }
                        DType::F32 => {
                            fill_f32_from_bytes(&arena[w_idx], &mut weights_f32);
                        }
                        _ => {}
                    }
                }
                if let Some(bi) = op
                    .inputs
                    .get(2)
                    .copied()
                    .filter(|&i| i >= 0)
                    .map(|i| i as usize)
                {
                    let b_t = &sg.tensors[bi];
                    let b_is_const = model.buffers.get(b_t.buffer).is_some_and(|b| !b.is_empty());
                    if b_is_const {
                        match b_t.dtype {
                            DType::I32 => fill_i32_from_bytes(&arena[bi], &mut bias_i32),
                            DType::F32 => fill_f32_from_bytes(&arena[bi], &mut bias_f32),
                            _ => {}
                        }
                    }
                }
            } else if matches!(opcode.builtin, BuiltinOp::Add | BuiltinOp::Sub)
                && op.inputs.len() >= 2
                && !op.outputs.is_empty()
            {
                let a_t = &sg.tensors[op.inputs[0] as usize];
                let b_t = &sg.tensors[op.inputs[1] as usize];
                let out_t = &sg.tensors[op.outputs[0] as usize];
                let qa = a_t.shifted_quant();
                let qb = b_t.shifted_quant();
                let qo = out_t.shifted_quant();
                let twice_max = 2.0 * qa.scale.max(qb.scale).max(1e-8);
                let act = match op.options {
                    OpOptions::ActivationOnly(a) => a,
                    _ => FusedActivation::None,
                };
                let (act_min, act_max) = act.i8_bounds(qo);
                add_params = Some(AddQuantParams {
                    a_zp: qa.zero_point,
                    b_zp: qb.zero_point,
                    out_zp: qo.zero_point,
                    left_shift: 15,
                    a_mult: quantize_multiplier(qa.scale / twice_max),
                    b_mult: quantize_multiplier(qb.scale / twice_max),
                    out_mult: quantize_multiplier(twice_max / ((1u32 << 15) as f32 * qo.scale)),
                    act_min,
                    act_max,
                });
            } else if opcode.builtin == BuiltinOp::Mul
                && op.inputs.len() >= 2
                && !op.outputs.is_empty()
            {
                let a_t = &sg.tensors[op.inputs[0] as usize];
                let b_t = &sg.tensors[op.inputs[1] as usize];
                let out_t = &sg.tensors[op.outputs[0] as usize];
                let qa = a_t.primary_quant();
                let qb = b_t.primary_quant();
                let qo = out_t.primary_quant();
                multipliers.push(requantize_multiplier(qa.scale, qb.scale, qo.scale));
            }

            ops.push(PrecomputedOp {
                builtin: opcode.builtin,
                op: op.clone(),
                multipliers,
                add_params,
                edgetpu_payload,
                weights_i8,
                weights_f32,
                bias_i32,
                bias_f32,
                det_post,
            });
        }

        // Empty places the outputs are swapped into while a delegate runs: no capacity needed.
        scratch.edgetpu_out_bufs = (0..max_edgetpu_out).map(|_| Vec::new()).collect();

        let active_accel = if uses_npu && npu_delegate.is_some() {
            AcceleratorKind::Npu
        } else {
            AcceleratorKind::Cpu
        };

        Ok(Self {
            model,
            input_specs,
            output_specs,
            arena,
            scratch,
            ops,
            npu_delegate,
            active_accel,
            last_npu_timing: NpuInvokeTiming::default(),
        })
    }

    pub fn model(&self) -> &TfliteModel {
        &self.model
    }

    /// Cumulative NPU delegate H2D / invoke / D2H timings from the most recent
    /// [`InferenceBackend::run`] call (all zeros on pure-CPU models).
    pub fn last_npu_timing(&self) -> NpuInvokeTiming {
        self.last_npu_timing
    }
}

impl InferenceBackend for TfliteInterpreter {
    fn name(&self) -> &str {
        if self.active_accel == AcceleratorKind::Npu {
            "eidos-ml-tflite-npu"
        } else {
            "eidos-ml-tflite-cpu"
        }
    }

    fn active_accelerator(&self) -> AcceleratorKind {
        self.active_accel
    }

    fn inputs(&self) -> &[TensorSpec] {
        &self.input_specs
    }

    fn outputs(&self) -> &[TensorSpec] {
        &self.output_specs
    }

    fn input_bytes_mut(&mut self, index: usize) -> Result<&mut [u8], MlError> {
        let sg = &self.model.subgraphs[0];
        let t_idx = *sg
            .inputs
            .get(index)
            .ok_or(MlError::IndexOutOfBounds("input tensor index"))?;
        self.arena
            .get_mut(t_idx)
            .map(Vec::as_mut_slice)
            .ok_or(MlError::IndexOutOfBounds("input arena slot"))
    }

    fn output_bytes(&self, index: usize) -> Result<&[u8], MlError> {
        let sg = &self.model.subgraphs[0];
        let t_idx = *sg
            .outputs
            .get(index)
            .ok_or(MlError::IndexOutOfBounds("output tensor index"))?;
        self.arena
            .get(t_idx)
            .map(Vec::as_slice)
            .ok_or(MlError::IndexOutOfBounds("output arena slot"))
    }

    fn run(&mut self) -> Result<(), MlError> {
        self.last_npu_timing = NpuInvokeTiming::default();
        let sg = &self.model.subgraphs[0];
        for pop in &self.ops {
            if let Some(payload) = &pop.edgetpu_payload {
                let Some(delegate) = self.npu_delegate.as_mut() else {
                    return Err(MlError::NpuUnavailable(
                        "model requires edgetpu-custom-op delegate (Lemnos npu/1)",
                    ));
                };
                // The delegate gets the tensors in place: the outputs are moved out of the arena
                // for the call (a swap of `Vec` headers, never a copy or an allocation) so the
                // inputs can be lent from it at the same time. `new` checked that the payload's
                // tensors are distinct and at most `NPU_MAX_SLOTS` each way.
                let n_in = payload.input_tensors.len();
                let n_out = payload.output_tensors.len();
                for (slot, &idx) in payload.output_tensors.iter().enumerate() {
                    core::mem::swap(
                        &mut self.arena[idx],
                        &mut self.scratch.edgetpu_out_bufs[slot],
                    );
                }
                let invoked = {
                    let mut in_refs: [&[u8]; NPU_MAX_SLOTS] = [&[]; NPU_MAX_SLOTS];
                    for (slot, &idx) in payload.input_tensors.iter().enumerate() {
                        in_refs[slot] = self.arena[idx].as_slice();
                    }
                    let mut out_refs: [&mut [u8]; NPU_MAX_SLOTS] =
                        core::array::from_fn(|_| <&mut [u8]>::default());
                    for (slot, buf) in self.scratch.edgetpu_out_bufs[..n_out]
                        .iter_mut()
                        .enumerate()
                    {
                        out_refs[slot] = buf.as_mut_slice();
                    }
                    delegate.invoke(payload, &in_refs[..n_in], &mut out_refs[..n_out])
                };
                for (slot, &idx) in payload.output_tensors.iter().enumerate() {
                    core::mem::swap(
                        &mut self.arena[idx],
                        &mut self.scratch.edgetpu_out_bufs[slot],
                    );
                }
                invoked?;
                let dt = delegate.last_timing();
                self.last_npu_timing.h2d_ns = self.last_npu_timing.h2d_ns.saturating_add(dt.h2d_ns);
                self.last_npu_timing.invoke_ns =
                    self.last_npu_timing.invoke_ns.saturating_add(dt.invoke_ns);
                self.last_npu_timing.d2h_ns = self.last_npu_timing.d2h_ns.saturating_add(dt.d2h_ns);
                continue;
            }

            let out_idx = *pop
                .op
                .outputs
                .first()
                .ok_or(MlError::InvalidFormat("operator has no outputs"))?
                as usize;
            let in0_idx = *pop
                .op
                .inputs
                .first()
                .ok_or(MlError::InvalidFormat("operator has no inputs"))?
                as usize;
            let in0_t = &sg.tensors[in0_idx];
            let out_t = &sg.tensors[out_idx];

            match pop.builtin {
                BuiltinOp::Conv2d => {
                    let w_idx = pop.op.inputs[1] as usize;
                    let b_idx = pop
                        .op
                        .inputs
                        .get(2)
                        .copied()
                        .filter(|&i| i >= 0)
                        .map(|i| i as usize);
                    let w_t = &sg.tensors[w_idx];
                    let (padding, stride_w, stride_h, dilation_w, dilation_h, act) =
                        match pop.op.options {
                            OpOptions::Conv2d {
                                padding,
                                stride_w,
                                stride_h,
                                dilation_w,
                                dilation_h,
                                activation,
                            } => (
                                padding, stride_w, stride_h, dilation_w, dilation_h, activation,
                            ),
                            _ => (PaddingKind::Same, 1, 1, 1, 1, FusedActivation::None),
                        };
                    let (in_h, in_w, in_c) = (in0_t.shape[1], in0_t.shape[2], in0_t.shape[3]);
                    let (out_h, out_w, out_c) = (out_t.shape[1], out_t.shape[2], out_t.shape[3]);
                    let (k_h, k_w) = (w_t.shape[1], w_t.shape[2]);
                    let pad_h = compute_pad(in_h, k_h, stride_h, dilation_h, padding);
                    let pad_w = compute_pad(in_w, k_w, stride_w, dilation_w, padding);
                    let in_q = in0_t.shifted_quant();
                    let w_q = w_t.shifted_quant();
                    let out_q = out_t.shifted_quant();
                    let (act_min, act_max) = act.i8_bounds(out_q);
                    let params = Conv2dParams {
                        in_h,
                        in_w,
                        in_c,
                        out_h,
                        out_w,
                        out_c,
                        k_h,
                        k_w,
                        stride_h,
                        stride_w,
                        pad_h,
                        pad_w,
                        dilation_h,
                        dilation_w,
                        in_zp: in_q.zero_point,
                        weight_zp: w_q.zero_point,
                        out_zp: out_q.zero_point,
                        act_min,
                        act_max,
                    };
                    match in0_t.dtype {
                        DType::I8 | DType::U8 => {
                            fill_i8_quant(
                                &self.arena[in0_idx],
                                in0_t.dtype,
                                &mut self.scratch.i8_a,
                            );
                            let w_slice = if !pop.weights_i8.is_empty() {
                                pop.weights_i8.as_slice()
                            } else {
                                fill_i8_quant(
                                    &self.arena[w_idx],
                                    w_t.dtype,
                                    &mut self.scratch.i8_b,
                                );
                                self.scratch.i8_b.as_slice()
                            };
                            let b_slice = if !pop.bias_i32.is_empty() {
                                Some(pop.bias_i32.as_slice())
                            } else if let Some(bi) = b_idx {
                                fill_i32_from_bytes(&self.arena[bi], &mut self.scratch.i32_bias);
                                Some(self.scratch.i32_bias.as_slice())
                            } else {
                                None
                            };
                            let out_elems = out_t.elem_count();
                            self.scratch.i8_out.resize(out_elems, 0);
                            conv2d_i8(
                                &self.scratch.i8_a,
                                w_slice,
                                b_slice,
                                &pop.multipliers,
                                &params,
                                &mut self.scratch.i8_out,
                            );
                            write_i8_quant(
                                &self.scratch.i8_out,
                                out_t.dtype,
                                &mut self.arena[out_idx],
                            );
                        }
                        DType::F32 => {
                            fill_f32_from_bytes(&self.arena[in0_idx], &mut self.scratch.f32_a);
                            let w_slice = if !pop.weights_f32.is_empty() {
                                pop.weights_f32.as_slice()
                            } else {
                                fill_f32_from_bytes(&self.arena[w_idx], &mut self.scratch.f32_b);
                                self.scratch.f32_b.as_slice()
                            };
                            let b_slice = if !pop.bias_f32.is_empty() {
                                Some(pop.bias_f32.as_slice())
                            } else if let Some(bi) = b_idx {
                                fill_f32_from_bytes(&self.arena[bi], &mut self.scratch.f32_bias);
                                Some(self.scratch.f32_bias.as_slice())
                            } else {
                                None
                            };
                            let (fmin, fmax) = act.f32_bounds();
                            self.scratch.f32_out.resize(out_t.elem_count(), 0.0);
                            conv2d_f32(
                                &self.scratch.f32_a,
                                w_slice,
                                b_slice,
                                &params,
                                fmin,
                                fmax,
                                &mut self.scratch.f32_out,
                            );
                            write_f32_slice_into_bytes(
                                &self.scratch.f32_out,
                                &mut self.arena[out_idx],
                            );
                        }
                        _ => return Err(MlError::UnsupportedOp("conv2d dtype")),
                    }
                }
                BuiltinOp::DepthwiseConv2d => {
                    let w_idx = pop.op.inputs[1] as usize;
                    let b_idx = pop
                        .op
                        .inputs
                        .get(2)
                        .copied()
                        .filter(|&i| i >= 0)
                        .map(|i| i as usize);
                    let w_t = &sg.tensors[w_idx];
                    let (padding, stride_w, stride_h, depth_multiplier, act) = match pop.op.options
                    {
                        OpOptions::DepthwiseConv2d {
                            padding,
                            stride_w,
                            stride_h,
                            depth_multiplier,
                            activation,
                        } => (padding, stride_w, stride_h, depth_multiplier, activation),
                        _ => (PaddingKind::Same, 1, 1, 1, FusedActivation::None),
                    };
                    let (in_h, in_w, in_c) = (in0_t.shape[1], in0_t.shape[2], in0_t.shape[3]);
                    let (out_h, out_w) = (out_t.shape[1], out_t.shape[2]);
                    let (k_h, k_w) = (w_t.shape[1], w_t.shape[2]);
                    let pad_h = compute_pad(in_h, k_h, stride_h, 1, padding);
                    let pad_w = compute_pad(in_w, k_w, stride_w, 1, padding);
                    let in_q = in0_t.shifted_quant();
                    let w_q = w_t.shifted_quant();
                    let out_q = out_t.shifted_quant();
                    let (act_min, act_max) = act.i8_bounds(out_q);
                    let params = DepthwiseConv2dParams {
                        in_h,
                        in_w,
                        in_c,
                        out_h,
                        out_w,
                        depth_multiplier,
                        k_h,
                        k_w,
                        stride_h,
                        stride_w,
                        pad_h,
                        pad_w,
                        in_zp: in_q.zero_point,
                        weight_zp: w_q.zero_point,
                        out_zp: out_q.zero_point,
                        act_min,
                        act_max,
                    };
                    match in0_t.dtype {
                        DType::I8 | DType::U8 => {
                            fill_i8_quant(
                                &self.arena[in0_idx],
                                in0_t.dtype,
                                &mut self.scratch.i8_a,
                            );
                            let w_slice = if !pop.weights_i8.is_empty() {
                                pop.weights_i8.as_slice()
                            } else {
                                fill_i8_quant(
                                    &self.arena[w_idx],
                                    w_t.dtype,
                                    &mut self.scratch.i8_b,
                                );
                                self.scratch.i8_b.as_slice()
                            };
                            let b_slice = if !pop.bias_i32.is_empty() {
                                Some(pop.bias_i32.as_slice())
                            } else if let Some(bi) = b_idx {
                                fill_i32_from_bytes(&self.arena[bi], &mut self.scratch.i32_bias);
                                Some(self.scratch.i32_bias.as_slice())
                            } else {
                                None
                            };
                            self.scratch.i8_out.resize(out_t.elem_count(), 0);
                            depthwise_conv2d_i8(
                                &self.scratch.i8_a,
                                w_slice,
                                b_slice,
                                &pop.multipliers,
                                &params,
                                &mut self.scratch.i8_out,
                            );
                            write_i8_quant(
                                &self.scratch.i8_out,
                                out_t.dtype,
                                &mut self.arena[out_idx],
                            );
                        }
                        DType::F32 => {
                            fill_f32_from_bytes(&self.arena[in0_idx], &mut self.scratch.f32_a);
                            let w_slice = if !pop.weights_f32.is_empty() {
                                pop.weights_f32.as_slice()
                            } else {
                                fill_f32_from_bytes(&self.arena[w_idx], &mut self.scratch.f32_b);
                                self.scratch.f32_b.as_slice()
                            };
                            let b_slice = if !pop.bias_f32.is_empty() {
                                Some(pop.bias_f32.as_slice())
                            } else if let Some(bi) = b_idx {
                                fill_f32_from_bytes(&self.arena[bi], &mut self.scratch.f32_bias);
                                Some(self.scratch.f32_bias.as_slice())
                            } else {
                                None
                            };
                            let (fmin, fmax) = act.f32_bounds();
                            self.scratch.f32_out.resize(out_t.elem_count(), 0.0);
                            depthwise_conv2d_f32(
                                &self.scratch.f32_a,
                                w_slice,
                                b_slice,
                                &params,
                                fmin,
                                fmax,
                                &mut self.scratch.f32_out,
                            );
                            write_f32_slice_into_bytes(
                                &self.scratch.f32_out,
                                &mut self.arena[out_idx],
                            );
                        }
                        _ => return Err(MlError::UnsupportedOp("depthwise_conv2d dtype")),
                    }
                }
                BuiltinOp::MaxPool2d | BuiltinOp::AveragePool2d => {
                    let (padding, stride_w, stride_h, k_w, k_h, act) = match pop.op.options {
                        OpOptions::Pool2d {
                            padding,
                            stride_w,
                            stride_h,
                            filter_w,
                            filter_h,
                            activation,
                        } => (padding, stride_w, stride_h, filter_w, filter_h, activation),
                        _ => (PaddingKind::Valid, 2, 2, 2, 2, FusedActivation::None),
                    };
                    let (in_h, in_w, channels) = (in0_t.shape[1], in0_t.shape[2], in0_t.shape[3]);
                    let (out_h, out_w) = (out_t.shape[1], out_t.shape[2]);
                    let pad_h = compute_pad(in_h, k_h, stride_h, 1, padding);
                    let pad_w = compute_pad(in_w, k_w, stride_w, 1, padding);
                    let (act_min, act_max) = act.i8_bounds(out_t.shifted_quant());
                    let params = Pool2dParams {
                        in_h,
                        in_w,
                        channels,
                        out_h,
                        out_w,
                        k_h,
                        k_w,
                        stride_h,
                        stride_w,
                        pad_h,
                        pad_w,
                        act_min,
                        act_max,
                    };
                    match in0_t.dtype {
                        DType::I8 | DType::U8 => {
                            fill_i8_quant(
                                &self.arena[in0_idx],
                                in0_t.dtype,
                                &mut self.scratch.i8_a,
                            );
                            self.scratch.i8_out.resize(out_t.elem_count(), 0);
                            if pop.builtin == BuiltinOp::MaxPool2d {
                                max_pool2d_i8(
                                    &self.scratch.i8_a,
                                    &params,
                                    &mut self.scratch.i8_out,
                                );
                            } else {
                                avg_pool2d_i8(
                                    &self.scratch.i8_a,
                                    &params,
                                    &mut self.scratch.i8_out,
                                );
                            }
                            write_i8_quant(
                                &self.scratch.i8_out,
                                out_t.dtype,
                                &mut self.arena[out_idx],
                            );
                        }
                        DType::F32 => {
                            fill_f32_from_bytes(&self.arena[in0_idx], &mut self.scratch.f32_a);
                            let (fmin, fmax) = act.f32_bounds();
                            self.scratch.f32_out.resize(out_t.elem_count(), 0.0);
                            if pop.builtin == BuiltinOp::MaxPool2d {
                                max_pool2d_f32(
                                    &self.scratch.f32_a,
                                    &params,
                                    fmin,
                                    fmax,
                                    &mut self.scratch.f32_out,
                                );
                            } else {
                                avg_pool2d_f32(
                                    &self.scratch.f32_a,
                                    &params,
                                    fmin,
                                    fmax,
                                    &mut self.scratch.f32_out,
                                );
                            }
                            write_f32_slice_into_bytes(
                                &self.scratch.f32_out,
                                &mut self.arena[out_idx],
                            );
                        }
                        _ => return Err(MlError::UnsupportedOp("pool2d dtype")),
                    }
                }
                BuiltinOp::FullyConnected => {
                    let w_idx = pop.op.inputs[1] as usize;
                    let b_idx = pop
                        .op
                        .inputs
                        .get(2)
                        .copied()
                        .filter(|&i| i >= 0)
                        .map(|i| i as usize);
                    let w_t = &sg.tensors[w_idx];
                    let act = match pop.op.options {
                        OpOptions::ActivationOnly(a) => a,
                        _ => FusedActivation::None,
                    };
                    let out_c = w_t.shape[0];
                    let in_c = w_t.shape[1];
                    let batches = in0_t.elem_count() / in_c.max(1);
                    match in0_t.dtype {
                        DType::I8 | DType::U8 => {
                            fill_i8_quant(
                                &self.arena[in0_idx],
                                in0_t.dtype,
                                &mut self.scratch.i8_a,
                            );
                            let w_slice = if !pop.weights_i8.is_empty() {
                                pop.weights_i8.as_slice()
                            } else {
                                fill_i8_quant(
                                    &self.arena[w_idx],
                                    w_t.dtype,
                                    &mut self.scratch.i8_b,
                                );
                                self.scratch.i8_b.as_slice()
                            };
                            let b_slice = if !pop.bias_i32.is_empty() {
                                Some(pop.bias_i32.as_slice())
                            } else if let Some(bi) = b_idx {
                                fill_i32_from_bytes(&self.arena[bi], &mut self.scratch.i32_bias);
                                Some(self.scratch.i32_bias.as_slice())
                            } else {
                                None
                            };
                            let in_q = in0_t.shifted_quant();
                            let w_q = w_t.shifted_quant();
                            let out_q = out_t.shifted_quant();
                            let (act_min, act_max) = act.i8_bounds(out_q);
                            self.scratch.i8_out.resize(batches * out_c, 0);
                            fully_connected_i8(
                                &self.scratch.i8_a,
                                w_slice,
                                b_slice,
                                &pop.multipliers,
                                batches,
                                in_c,
                                out_c,
                                in_q.zero_point,
                                w_q.zero_point,
                                out_q.zero_point,
                                act_min,
                                act_max,
                                &mut self.scratch.i8_out,
                            );
                            write_i8_quant(
                                &self.scratch.i8_out,
                                out_t.dtype,
                                &mut self.arena[out_idx],
                            );
                        }
                        DType::F32 => {
                            fill_f32_from_bytes(&self.arena[in0_idx], &mut self.scratch.f32_a);
                            let w_slice = if !pop.weights_f32.is_empty() {
                                pop.weights_f32.as_slice()
                            } else {
                                fill_f32_from_bytes(&self.arena[w_idx], &mut self.scratch.f32_b);
                                self.scratch.f32_b.as_slice()
                            };
                            let b_slice = if !pop.bias_f32.is_empty() {
                                Some(pop.bias_f32.as_slice())
                            } else if let Some(bi) = b_idx {
                                fill_f32_from_bytes(&self.arena[bi], &mut self.scratch.f32_bias);
                                Some(self.scratch.f32_bias.as_slice())
                            } else {
                                None
                            };
                            let (fmin, fmax) = act.f32_bounds();
                            self.scratch.f32_out.resize(batches * out_c, 0.0);
                            fully_connected_f32(
                                &self.scratch.f32_a,
                                w_slice,
                                b_slice,
                                batches,
                                in_c,
                                out_c,
                                fmin,
                                fmax,
                                &mut self.scratch.f32_out,
                            );
                            write_f32_slice_into_bytes(
                                &self.scratch.f32_out,
                                &mut self.arena[out_idx],
                            );
                        }
                        _ => return Err(MlError::UnsupportedOp("fully_connected dtype")),
                    }
                }
                BuiltinOp::Add | BuiltinOp::Sub | BuiltinOp::Mul => {
                    let in1_idx = pop.op.inputs[1] as usize;
                    let in1_t = &sg.tensors[in1_idx];
                    let kind = match pop.builtin {
                        BuiltinOp::Add => BinaryKind::Add,
                        BuiltinOp::Sub => BinaryKind::Sub,
                        _ => BinaryKind::Mul,
                    };
                    let act = match pop.op.options {
                        OpOptions::ActivationOnly(a) => a,
                        _ => FusedActivation::None,
                    };
                    match in0_t.dtype {
                        DType::I8 | DType::U8 => {
                            fill_i8_quant(
                                &self.arena[in0_idx],
                                in0_t.dtype,
                                &mut self.scratch.i8_a,
                            );
                            fill_i8_quant(
                                &self.arena[in1_idx],
                                in1_t.dtype,
                                &mut self.scratch.i8_b,
                            );
                            self.scratch.i8_out.resize(out_t.elem_count(), 0);
                            let mul_p = if matches!(kind, BinaryKind::Mul) {
                                let qa = in0_t.shifted_quant();
                                let qb = in1_t.shifted_quant();
                                let qo = out_t.shifted_quant();
                                let (act_min, act_max) = act.i8_bounds(qo);
                                let mult = pop.multipliers.first().copied().unwrap_or_default();
                                Some((
                                    qa.zero_point,
                                    qb.zero_point,
                                    qo.zero_point,
                                    mult,
                                    act_min,
                                    act_max,
                                ))
                            } else {
                                None
                            };
                            exec_binary_i8(
                                kind,
                                &self.scratch.i8_a,
                                &in0_t.shape,
                                &self.scratch.i8_b,
                                &in1_t.shape,
                                &out_t.shape,
                                pop.add_params,
                                mul_p,
                                &mut self.scratch.i8_out,
                            )?;
                            write_i8_quant(
                                &self.scratch.i8_out,
                                out_t.dtype,
                                &mut self.arena[out_idx],
                            );
                        }
                        DType::F32 => {
                            fill_f32_from_bytes(&self.arena[in0_idx], &mut self.scratch.f32_a);
                            fill_f32_from_bytes(&self.arena[in1_idx], &mut self.scratch.f32_b);
                            let (fmin, fmax) = act.f32_bounds();
                            self.scratch.f32_out.resize(out_t.elem_count(), 0.0);
                            exec_binary_f32(
                                kind,
                                &self.scratch.f32_a,
                                &in0_t.shape,
                                &self.scratch.f32_b,
                                &in1_t.shape,
                                &out_t.shape,
                                fmin,
                                fmax,
                                &mut self.scratch.f32_out,
                            )?;
                            write_f32_slice_into_bytes(
                                &self.scratch.f32_out,
                                &mut self.arena[out_idx],
                            );
                        }
                        _ => return Err(MlError::UnsupportedOp("binary op dtype")),
                    }
                }
                BuiltinOp::Relu | BuiltinOp::Relu6 => match in0_t.dtype {
                    DType::I8 | DType::U8
                        if in0_t.dtype != out_t.dtype
                            || in0_t.primary_quant() != out_t.primary_quant() =>
                    {
                        // Requantizing ReLU (TFLite's `ReluX`): the output is
                        // `zp_out + (x - zp_in) * in_scale / out_scale` in fixed point, clamped to the
                        // activation's quantized range. One table entry per input value.
                        let (qi, qo) = (in0_t.primary_quant(), out_t.primary_quant());
                        let mult = quantize_multiplier(qi.scale / qo.scale);
                        let (qmin, qmax) = if out_t.dtype == DType::U8 {
                            (0, 255)
                        } else {
                            (-128, 127)
                        };
                        let act_min = qo.zero_point.max(qmin);
                        let act_max = if pop.builtin == BuiltinOp::Relu6 {
                            // `zp + round(6 / scale)`, the scale positive.
                            qmax.min(qo.zero_point + (6.0 / qo.scale + 0.5) as i32)
                        } else {
                            qmax
                        };
                        let mut lut = [0u8; 256];
                        for (raw, slot) in lut.iter_mut().enumerate() {
                            let q = if in0_t.dtype == DType::U8 {
                                raw as i32
                            } else {
                                i32::from(raw as u8 as i8)
                            };
                            let v = qo.zero_point
                                + multiply_by_quantized_multiplier(q - qi.zero_point, mult);
                            let v = v.clamp(act_min, act_max);
                            *slot = if out_t.dtype == DType::U8 {
                                v as u8
                            } else {
                                v as i8 as u8
                            };
                        }
                        self.scratch.u8_tmp.clear();
                        self.scratch.u8_tmp.extend_from_slice(&self.arena[in0_idx]);
                        for (&b, d) in self
                            .scratch
                            .u8_tmp
                            .iter()
                            .zip(self.arena[out_idx].iter_mut())
                        {
                            *d = lut[usize::from(b)];
                        }
                    }
                    DType::I8 | DType::U8 => {
                        fill_i8_quant(&self.arena[in0_idx], in0_t.dtype, &mut self.scratch.i8_a);
                        let q = in0_t.shifted_quant();
                        let zp = q.zero_point.clamp(-128, 127) as i8;
                        self.scratch.i8_out.resize(self.scratch.i8_a.len(), 0);
                        if pop.builtin == BuiltinOp::Relu {
                            relu_i8(&self.scratch.i8_a, zp, &mut self.scratch.i8_out);
                        } else {
                            relu6_i8(
                                &self.scratch.i8_a,
                                zp,
                                q.quantize_i8(6.0),
                                &mut self.scratch.i8_out,
                            );
                        }
                        write_i8_quant(&self.scratch.i8_out, out_t.dtype, &mut self.arena[out_idx]);
                    }
                    DType::F32 => {
                        fill_f32_from_bytes(&self.arena[in0_idx], &mut self.scratch.f32_a);
                        let max_v = if pop.builtin == BuiltinOp::Relu6 {
                            6.0
                        } else {
                            f32::INFINITY
                        };
                        self.scratch.f32_out.clear();
                        for &v in &self.scratch.f32_a {
                            self.scratch.f32_out.push(v.clamp(0.0, max_v));
                        }
                        write_f32_slice_into_bytes(&self.scratch.f32_out, &mut self.arena[out_idx]);
                    }
                    _ => return Err(MlError::UnsupportedOp("relu dtype")),
                },
                BuiltinOp::LeakyRelu => {
                    let alpha = match pop.op.options {
                        OpOptions::LeakyRelu { alpha } => alpha,
                        _ => 0.2,
                    };
                    match in0_t.dtype {
                        DType::I8 | DType::U8 => {
                            let lut = build_unary_lut_q(
                                in0_t.dtype,
                                in0_t.primary_quant(),
                                out_t.dtype,
                                out_t.primary_quant(),
                                |x| if x >= 0.0 { x } else { x * alpha },
                            );
                            self.scratch.u8_tmp.clear();
                            self.scratch.u8_tmp.extend_from_slice(&self.arena[in0_idx]);
                            for (&b, d) in self
                                .scratch
                                .u8_tmp
                                .iter()
                                .zip(self.arena[out_idx].iter_mut())
                            {
                                *d = lut[usize::from(b)];
                            }
                        }
                        DType::F32 => {
                            fill_f32_from_bytes(&self.arena[in0_idx], &mut self.scratch.f32_a);
                            self.scratch.f32_out.clear();
                            for &v in &self.scratch.f32_a {
                                self.scratch
                                    .f32_out
                                    .push(if v >= 0.0 { v } else { v * alpha });
                            }
                            write_f32_slice_into_bytes(
                                &self.scratch.f32_out,
                                &mut self.arena[out_idx],
                            );
                        }
                        _ => return Err(MlError::UnsupportedOp("leaky_relu dtype")),
                    }
                }
                BuiltinOp::Logistic => match in0_t.dtype {
                    DType::I8 | DType::U8 => {
                        let lut = build_unary_lut_q(
                            in0_t.dtype,
                            in0_t.primary_quant(),
                            out_t.dtype,
                            out_t.primary_quant(),
                            sigmoid_f32,
                        );
                        self.scratch.u8_tmp.clear();
                        self.scratch.u8_tmp.extend_from_slice(&self.arena[in0_idx]);
                        for (&b, d) in self
                            .scratch
                            .u8_tmp
                            .iter()
                            .zip(self.arena[out_idx].iter_mut())
                        {
                            *d = lut[usize::from(b)];
                        }
                    }
                    DType::F32 => {
                        fill_f32_from_bytes(&self.arena[in0_idx], &mut self.scratch.f32_a);
                        self.scratch.f32_out.clear();
                        for &v in &self.scratch.f32_a {
                            self.scratch.f32_out.push(sigmoid_f32(v));
                        }
                        write_f32_slice_into_bytes(&self.scratch.f32_out, &mut self.arena[out_idx]);
                    }
                    _ => return Err(MlError::UnsupportedOp("logistic dtype")),
                },
                BuiltinOp::Softmax => {
                    let classes = out_t.shape.last().copied().unwrap_or(1);
                    let beta = match pop.op.options {
                        OpOptions::Softmax { beta } => beta,
                        _ => 1.0,
                    };
                    match in0_t.dtype {
                        DType::I8 | DType::U8 => {
                            self.scratch.u8_tmp.clear();
                            self.scratch.u8_tmp.extend_from_slice(&self.arena[in0_idx]);
                            exec_softmax_quant(
                                &self.scratch.u8_tmp,
                                in0_t.dtype,
                                in0_t.primary_quant().scale,
                                beta,
                                out_t.dtype,
                                out_t.primary_quant(),
                                classes,
                                &mut self.arena[out_idx],
                            );
                        }
                        DType::F32 => {
                            fill_f32_from_bytes(&self.arena[in0_idx], &mut self.scratch.f32_a);
                            if (beta - 1.0).abs() > 1e-6 {
                                for v in &mut self.scratch.f32_a {
                                    *v *= beta;
                                }
                            }
                            self.scratch.f32_out.resize(self.scratch.f32_a.len(), 0.0);
                            softmax_f32(&self.scratch.f32_a, classes, &mut self.scratch.f32_out);
                            write_f32_slice_into_bytes(
                                &self.scratch.f32_out,
                                &mut self.arena[out_idx],
                            );
                        }
                        _ => return Err(MlError::UnsupportedOp("softmax dtype")),
                    }
                }
                BuiltinOp::Reshape | BuiltinOp::Squeeze => {
                    self.scratch.u8_tmp.clear();
                    self.scratch.u8_tmp.extend_from_slice(&self.arena[in0_idx]);
                    let copy_len = self.scratch.u8_tmp.len().min(self.arena[out_idx].len());
                    self.arena[out_idx][..copy_len]
                        .copy_from_slice(&self.scratch.u8_tmp[..copy_len]);
                }
                BuiltinOp::Quantize => {
                    let qo = out_t.primary_quant();
                    match (in0_t.dtype, out_t.dtype) {
                        (DType::F32, DType::I8) => {
                            fill_f32_from_bytes(&self.arena[in0_idx], &mut self.scratch.f32_a);
                            for (&v, d) in self
                                .scratch
                                .f32_a
                                .iter()
                                .zip(self.arena[out_idx].iter_mut())
                            {
                                *d = qo.quantize_i8(v) as u8;
                            }
                        }
                        (DType::F32, DType::U8) => {
                            fill_f32_from_bytes(&self.arena[in0_idx], &mut self.scratch.f32_a);
                            for (&v, d) in self
                                .scratch
                                .f32_a
                                .iter()
                                .zip(self.arena[out_idx].iter_mut())
                            {
                                *d = qo.quantize_u8(v);
                            }
                        }
                        (DType::I8 | DType::U8, DType::I8 | DType::U8) => {
                            let lut = build_unary_lut_q(
                                in0_t.dtype,
                                in0_t.primary_quant(),
                                out_t.dtype,
                                qo,
                                |x| x,
                            );
                            self.scratch.u8_tmp.clear();
                            self.scratch.u8_tmp.extend_from_slice(&self.arena[in0_idx]);
                            for (&b, d) in self
                                .scratch
                                .u8_tmp
                                .iter()
                                .zip(self.arena[out_idx].iter_mut())
                            {
                                *d = lut[usize::from(b)];
                            }
                        }
                        _ => return Err(MlError::UnsupportedOp("quantize dtype pair")),
                    }
                }
                BuiltinOp::Dequantize => {
                    let qi = in0_t.primary_quant();
                    self.scratch.f32_out.clear();
                    match in0_t.dtype {
                        DType::I8 => {
                            for &b in &self.arena[in0_idx] {
                                self.scratch.f32_out.push(qi.dequantize_i8(b as i8));
                            }
                        }
                        DType::U8 => {
                            for &b in &self.arena[in0_idx] {
                                self.scratch.f32_out.push(qi.dequantize_u8(b));
                            }
                        }
                        _ => return Err(MlError::UnsupportedOp("dequantize dtype")),
                    }
                    write_f32_slice_into_bytes(&self.scratch.f32_out, &mut self.arena[out_idx]);
                }
                BuiltinOp::Concatenation => {
                    let (axis_i32, act) = match pop.op.options {
                        OpOptions::Concatenation { axis, activation } => (axis, activation),
                        _ => (-1, FusedActivation::None),
                    };
                    let rank = out_t.shape.len();
                    let axis = if axis_i32 < 0 {
                        (rank as i32 + axis_i32).max(0) as usize
                    } else {
                        (axis_i32 as usize).min(rank.saturating_sub(1))
                    };
                    let outer: usize = out_t.shape[..axis]
                        .iter()
                        .copied()
                        .product::<usize>()
                        .max(1);
                    let inner: usize = out_t.shape[axis + 1..]
                        .iter()
                        .copied()
                        .product::<usize>()
                        .max(1);
                    let out_axis_dim = out_t.shape.get(axis).copied().unwrap_or(1);
                    let elem_bytes = out_t.dtype.byte_size();
                    let out_q = out_t.primary_quant();
                    let (fmin, fmax) = act.f32_bounds();

                    let mut axis_offset = 0usize;
                    for &inp_i32 in &pop.op.inputs {
                        if inp_i32 < 0 {
                            continue;
                        }
                        let inp_idx = inp_i32 as usize;
                        let inp_t = &sg.tensors[inp_idx];
                        let in_axis_dim = inp_t.shape.get(axis).copied().unwrap_or(1);
                        let chunk_elems = in_axis_dim * inner;
                        self.scratch.u8_tmp.clear();
                        self.scratch.u8_tmp.extend_from_slice(&self.arena[inp_idx]);

                        match out_t.dtype {
                            DType::I8 | DType::U8 => {
                                let in_q = inp_t.primary_quant();
                                let same_q = inp_t.dtype == out_t.dtype
                                    && (in_q.scale - out_q.scale).abs() <= 1e-12
                                    && in_q.zero_point == out_q.zero_point
                                    && act == FusedActivation::None;
                                if same_q {
                                    for o in 0..outer {
                                        let src_off = o * chunk_elems;
                                        let dst_off = (o * out_axis_dim + axis_offset) * inner;
                                        self.arena[out_idx][dst_off..dst_off + chunk_elems]
                                            .copy_from_slice(
                                                &self.scratch.u8_tmp
                                                    [src_off..src_off + chunk_elems],
                                            );
                                    }
                                } else {
                                    let lut = build_unary_lut_q(
                                        inp_t.dtype,
                                        in_q,
                                        out_t.dtype,
                                        out_q,
                                        |x| x.clamp(fmin, fmax),
                                    );
                                    for o in 0..outer {
                                        let src_off = o * chunk_elems;
                                        let dst_off = (o * out_axis_dim + axis_offset) * inner;
                                        let src =
                                            &self.scratch.u8_tmp[src_off..src_off + chunk_elems];
                                        let dst = &mut self.arena[out_idx]
                                            [dst_off..dst_off + chunk_elems];
                                        for (&b, d) in src.iter().zip(dst.iter_mut()) {
                                            *d = lut[usize::from(b)];
                                        }
                                    }
                                }
                            }
                            DType::F32 | DType::I32 | DType::I64 => {
                                let chunk_bytes = chunk_elems * elem_bytes;
                                for o in 0..outer {
                                    let src_off = o * chunk_bytes;
                                    let dst_off =
                                        (o * out_axis_dim + axis_offset) * inner * elem_bytes;
                                    self.arena[out_idx][dst_off..dst_off + chunk_bytes]
                                        .copy_from_slice(
                                            &self.scratch.u8_tmp[src_off..src_off + chunk_bytes],
                                        );
                                }
                            }
                        }
                        axis_offset += in_axis_dim;
                    }
                }
                BuiltinOp::Pad | BuiltinOp::PadV2 => {
                    let pad_idx = pop.op.inputs[1] as usize;
                    let rank = in0_t.shape.len();
                    if rank > 8 {
                        return Err(MlError::UnsupportedOp("pad rank > 8"));
                    }
                    let mut pad_vals = [0i32; 16];
                    read_i32_stack(&self.arena[pad_idx], &mut pad_vals);
                    let mut pad_before = [0usize; 8];
                    for d in 0..rank {
                        pad_before[d] = pad_vals[d * 2].max(0) as usize;
                    }
                    let elem_bytes = out_t.dtype.byte_size();
                    // Determine pad fill value (PadV2 optional input 2, else zero_point / 0.0).
                    let const_idx = pop
                        .op
                        .inputs
                        .get(2)
                        .copied()
                        .filter(|&i| i >= 0)
                        .map(|i| i as usize);
                    let mut pad_bytes = [0u8; 8];
                    if let Some(ci) = const_idx
                        && self.arena[ci].len() >= elem_bytes
                    {
                        pad_bytes[..elem_bytes].copy_from_slice(&self.arena[ci][..elem_bytes]);
                    } else if out_t.dtype == DType::I8 {
                        pad_bytes[0] =
                            (out_t.primary_quant().zero_point.clamp(-128, 127) as i8) as u8;
                    } else if out_t.dtype == DType::U8 {
                        pad_bytes[0] = out_t.primary_quant().zero_point.clamp(0, 255) as u8;
                    }

                    // Fill output with pad_bytes.
                    if elem_bytes == 1 {
                        self.arena[out_idx].fill(pad_bytes[0]);
                    } else {
                        for chunk in self.arena[out_idx].chunks_exact_mut(elem_bytes) {
                            chunk.copy_from_slice(&pad_bytes[..elem_bytes]);
                        }
                    }

                    // Copy input rows along innermost contiguous axis.
                    self.scratch.u8_tmp.clear();
                    self.scratch.u8_tmp.extend_from_slice(&self.arena[in0_idx]);
                    let out_strides = contiguous_strides(&out_t.shape);
                    let inner_len = in0_t.shape.last().copied().unwrap_or(1);
                    let inner_bytes = inner_len * elem_bytes;
                    let outer_rank = rank.saturating_sub(1);
                    let outer_total: usize = in0_t.shape[..outer_rank]
                        .iter()
                        .copied()
                        .product::<usize>()
                        .max(1);
                    let mut coord = [0usize; 8];
                    for o in 0..outer_total {
                        let mut dst_elem = pad_before[rank - 1];
                        for d in 0..outer_rank {
                            dst_elem += (coord[d] + pad_before[d]) * out_strides[d];
                        }
                        let src_off = o * inner_bytes;
                        let dst_off = dst_elem * elem_bytes;
                        self.arena[out_idx][dst_off..dst_off + inner_bytes]
                            .copy_from_slice(&self.scratch.u8_tmp[src_off..src_off + inner_bytes]);
                        for d in (0..outer_rank).rev() {
                            coord[d] += 1;
                            if coord[d] < in0_t.shape[d] {
                                break;
                            }
                            coord[d] = 0;
                        }
                    }
                }
                BuiltinOp::Transpose => {
                    let perm_idx = pop.op.inputs[1] as usize;
                    let rank = in0_t.shape.len();
                    if rank > 8 {
                        return Err(MlError::UnsupportedOp("transpose rank > 8"));
                    }
                    let mut perm_i32 = [0i32; 8];
                    let pn = read_i32_stack(&self.arena[perm_idx], &mut perm_i32);
                    let mut perm = [0usize; 8];
                    for d in 0..rank {
                        perm[d] = if d < pn {
                            perm_i32[d].max(0) as usize
                        } else {
                            rank - 1 - d
                        };
                    }
                    let elem_bytes = out_t.dtype.byte_size();
                    let in_strides = contiguous_strides(&in0_t.shape);
                    let mut mapped_in_strides = [0usize; 8];
                    for d in 0..rank {
                        mapped_in_strides[d] = in_strides[perm[d]];
                    }
                    self.scratch.u8_tmp.clear();
                    self.scratch.u8_tmp.extend_from_slice(&self.arena[in0_idx]);
                    let total = out_t.elem_count();
                    let mut coord = [0usize; 8];
                    for dst_i in 0..total {
                        let mut src_i = 0usize;
                        for d in 0..rank {
                            src_i += coord[d] * mapped_in_strides[d];
                        }
                        if elem_bytes == 1 {
                            self.arena[out_idx][dst_i] = self.scratch.u8_tmp[src_i];
                        } else {
                            let so = src_i * elem_bytes;
                            let doff = dst_i * elem_bytes;
                            self.arena[out_idx][doff..doff + elem_bytes]
                                .copy_from_slice(&self.scratch.u8_tmp[so..so + elem_bytes]);
                        }
                        for d in (0..rank).rev() {
                            coord[d] += 1;
                            if coord[d] < out_t.shape[d] {
                                break;
                            }
                            coord[d] = 0;
                        }
                    }
                }
                BuiltinOp::StridedSlice => {
                    let begin_idx = pop.op.inputs[1] as usize;
                    let end_idx = pop.op.inputs[2] as usize;
                    let stride_idx = pop.op.inputs[3] as usize;
                    let (begin_mask, end_mask, ellipsis_mask, new_axis_mask, shrink_axis_mask) =
                        match pop.op.options {
                            OpOptions::StridedSlice {
                                begin_mask,
                                end_mask,
                                ellipsis_mask,
                                new_axis_mask,
                                shrink_axis_mask,
                            } => (
                                begin_mask,
                                end_mask,
                                ellipsis_mask,
                                new_axis_mask,
                                shrink_axis_mask,
                            ),
                            _ => (0, 0, 0, 0, 0),
                        };
                    let rank = in0_t.shape.len();
                    if rank > 8 {
                        return Err(MlError::UnsupportedOp("strided_slice rank > 8"));
                    }
                    let mut b_raw = [0i32; 8];
                    let mut e_raw = [0i32; 8];
                    let mut s_raw = [1i32; 8];
                    let spec_n = read_i32_stack(&self.arena[begin_idx], &mut b_raw);
                    let _ = read_i32_stack(&self.arena[end_idx], &mut e_raw);
                    let _ = read_i32_stack(&self.arena[stride_idx], &mut s_raw);

                    // Expand spec into input axes (handling ellipsis_mask & new_axis_mask).
                    let mut starts = [0isize; 8];
                    let mut steps = [1isize; 8];
                    let mut lens = [1usize; 8];
                    let mut in_axis = 0usize;
                    let non_new_specs = (0..spec_n)
                        .filter(|&k| {
                            (new_axis_mask & (1 << k)) == 0 && (ellipsis_mask & (1 << k)) == 0
                        })
                        .count();
                    for k in 0..spec_n {
                        if (new_axis_mask & (1 << k)) != 0 {
                            continue;
                        }
                        if (ellipsis_mask & (1 << k)) != 0 {
                            let expand = rank.saturating_sub(non_new_specs);
                            for _ in 0..expand {
                                if in_axis < rank {
                                    starts[in_axis] = 0;
                                    steps[in_axis] = 1;
                                    lens[in_axis] = in0_t.shape[in_axis];
                                    in_axis += 1;
                                }
                            }
                            continue;
                        }
                        if in_axis >= rank {
                            break;
                        }
                        let dim = in0_t.shape[in_axis] as isize;
                        let step = if s_raw[k] == 0 { 1 } else { s_raw[k] as isize };
                        let shrink = (shrink_axis_mask & (1 << k)) != 0;
                        let mut start = if (begin_mask & (1 << k)) != 0 && !shrink {
                            if step > 0 { 0 } else { dim - 1 }
                        } else {
                            let mut v = b_raw[k] as isize;
                            if v < 0 {
                                v += dim;
                            }
                            v.clamp(0, if step > 0 { dim } else { dim - 1 })
                        };
                        if shrink {
                            start = start.clamp(0, dim.saturating_sub(1));
                            starts[in_axis] = start;
                            steps[in_axis] = 1;
                            lens[in_axis] = 1;
                        } else {
                            let stop = if (end_mask & (1 << k)) != 0 {
                                if step > 0 { dim } else { -1 }
                            } else {
                                let mut v = e_raw[k] as isize;
                                if v < 0 {
                                    v += dim;
                                }
                                if step > 0 {
                                    v.clamp(0, dim)
                                } else {
                                    v.clamp(-1, dim - 1)
                                }
                            };
                            let count = if step > 0 {
                                if stop > start {
                                    ((stop - start + step - 1) / step) as usize
                                } else {
                                    0
                                }
                            } else if start > stop {
                                ((start - stop + (-step) - 1) / (-step)) as usize
                            } else {
                                0
                            };
                            starts[in_axis] = start;
                            steps[in_axis] = step;
                            lens[in_axis] = count;
                        }
                        in_axis += 1;
                    }
                    while in_axis < rank {
                        starts[in_axis] = 0;
                        steps[in_axis] = 1;
                        lens[in_axis] = in0_t.shape[in_axis];
                        in_axis += 1;
                    }

                    let elem_bytes = out_t.dtype.byte_size();
                    let in_strides = contiguous_strides(&in0_t.shape);
                    self.scratch.u8_tmp.clear();
                    self.scratch.u8_tmp.extend_from_slice(&self.arena[in0_idx]);
                    let total: usize = lens[..rank].iter().copied().product();
                    let mut coord = [0usize; 8];
                    for dst_i in 0..total {
                        let mut src_i = 0usize;
                        for d in 0..rank {
                            let idx_d = (starts[d] + (coord[d] as isize) * steps[d]) as usize;
                            src_i += idx_d * in_strides[d];
                        }
                        if elem_bytes == 1 {
                            self.arena[out_idx][dst_i] = self.scratch.u8_tmp[src_i];
                        } else {
                            let so = src_i * elem_bytes;
                            let doff = dst_i * elem_bytes;
                            self.arena[out_idx][doff..doff + elem_bytes]
                                .copy_from_slice(&self.scratch.u8_tmp[so..so + elem_bytes]);
                        }
                        for d in (0..rank).rev() {
                            coord[d] += 1;
                            if coord[d] < lens[d] {
                                break;
                            }
                            coord[d] = 0;
                        }
                    }
                }
                BuiltinOp::Slice => {
                    let begin_idx = pop.op.inputs[1] as usize;
                    let size_idx = pop.op.inputs[2] as usize;
                    let rank = in0_t.shape.len();
                    if rank > 8 {
                        return Err(MlError::UnsupportedOp("slice rank > 8"));
                    }
                    let mut b_raw = [0i32; 8];
                    let mut sz_raw = [0i32; 8];
                    read_i32_stack(&self.arena[begin_idx], &mut b_raw);
                    read_i32_stack(&self.arena[size_idx], &mut sz_raw);
                    let mut starts = [0usize; 8];
                    let mut lens = [1usize; 8];
                    for d in 0..rank {
                        starts[d] = b_raw[d].max(0) as usize;
                        lens[d] = if sz_raw[d] < 0 {
                            in0_t.shape[d].saturating_sub(starts[d])
                        } else {
                            sz_raw[d] as usize
                        };
                    }
                    let elem_bytes = out_t.dtype.byte_size();
                    let in_strides = contiguous_strides(&in0_t.shape);
                    self.scratch.u8_tmp.clear();
                    self.scratch.u8_tmp.extend_from_slice(&self.arena[in0_idx]);
                    let total: usize = lens[..rank].iter().copied().product();
                    let mut coord = [0usize; 8];
                    for dst_i in 0..total {
                        let mut src_i = 0usize;
                        for d in 0..rank {
                            src_i += (starts[d] + coord[d]) * in_strides[d];
                        }
                        if elem_bytes == 1 {
                            self.arena[out_idx][dst_i] = self.scratch.u8_tmp[src_i];
                        } else {
                            let so = src_i * elem_bytes;
                            let doff = dst_i * elem_bytes;
                            self.arena[out_idx][doff..doff + elem_bytes]
                                .copy_from_slice(&self.scratch.u8_tmp[so..so + elem_bytes]);
                        }
                        for d in (0..rank).rev() {
                            coord[d] += 1;
                            if coord[d] < lens[d] {
                                break;
                            }
                            coord[d] = 0;
                        }
                    }
                }
                BuiltinOp::ResizeBilinear => {
                    let (align_corners, half_pixel_centers) = match pop.op.options {
                        OpOptions::ResizeBilinear {
                            align_corners,
                            half_pixel_centers,
                        } => (align_corners, half_pixel_centers),
                        _ => (false, false),
                    };
                    let size_idx = *pop
                        .op
                        .inputs
                        .get(1)
                        .ok_or(MlError::InvalidFormat("RESIZE_BILINEAR has no size input"))?
                        as usize;
                    let mut size = [0i32; 8];
                    let size_n = read_i32_stack(&self.arena[size_idx], &mut size);
                    let (&[batches, in_h, in_w, channels], &[_, out_h, out_w, _]) =
                        (in0_t.shape.as_slice(), out_t.shape.as_slice())
                    else {
                        return Err(MlError::ShapeMismatch(
                            "RESIZE_BILINEAR tensors must be 4-D",
                        ));
                    };
                    if size_n < 2
                        || usize::try_from(size[0]) != Ok(out_h)
                        || usize::try_from(size[1]) != Ok(out_w)
                    {
                        return Err(MlError::ShapeMismatch(
                            "RESIZE_BILINEAR size disagrees with its output shape",
                        ));
                    }
                    let p = ResizeBilinearParams {
                        batches,
                        in_h,
                        in_w,
                        channels,
                        out_h,
                        out_w,
                        align_corners,
                        half_pixel_centers,
                    };
                    let same_quant = in0_t.primary_quant() == out_t.primary_quant();
                    match (in0_t.dtype, out_t.dtype) {
                        (DType::F32, DType::F32) => {
                            fill_f32_from_bytes(&self.arena[in0_idx], &mut self.scratch.f32_a);
                            self.scratch.f32_out.clear();
                            self.scratch.f32_out.resize(out_t.elem_count(), 0.0);
                            resize_bilinear_f32(&self.scratch.f32_a, &p, &mut self.scratch.f32_out);
                            write_f32_slice_into_bytes(
                                &self.scratch.f32_out,
                                &mut self.arena[out_idx],
                            );
                        }
                        (DType::I8, DType::I8) | (DType::U8, DType::U8)
                            if same_quant && in0_idx != out_idx =>
                        {
                            // Same quantization: interpolate the stored integers directly.
                            let (src, dst) = if in0_idx < out_idx {
                                let (lo, hi) = self.arena.split_at_mut(out_idx);
                                (lo[in0_idx].as_slice(), hi[0].as_mut_slice())
                            } else {
                                let (lo, hi) = self.arena.split_at_mut(in0_idx);
                                (hi[0].as_slice(), lo[out_idx].as_mut_slice())
                            };
                            if out_t.dtype == DType::I8 {
                                resize_bilinear_i8_bytes(src, &p, dst);
                            } else {
                                resize_bilinear_u8(src, &p, dst);
                            }
                        }
                        (DType::I8 | DType::U8, DType::I8 | DType::U8) => {
                            // Different quantization: dequantize, interpolate, requantize.
                            tensor_to_f32(&self.arena[in0_idx], in0_t, &mut self.scratch.f32_a)?;
                            self.scratch.f32_out.clear();
                            self.scratch.f32_out.resize(out_t.elem_count(), 0.0);
                            resize_bilinear_f32(&self.scratch.f32_a, &p, &mut self.scratch.f32_out);
                            let qo = out_t.primary_quant();
                            let dst = &mut self.arena[out_idx];
                            for (&v, d) in self.scratch.f32_out.iter().zip(dst.iter_mut()) {
                                *d = if out_t.dtype == DType::I8 {
                                    qo.quantize_i8(v) as u8
                                } else {
                                    qo.quantize_u8(v)
                                };
                            }
                        }
                        _ => return Err(MlError::UnsupportedOp("RESIZE_BILINEAR dtype pair")),
                    }
                }
                BuiltinOp::ResizeNearestNeighbor => {
                    let (align_corners, half_pixel_centers) = match pop.op.options {
                        OpOptions::ResizeNearestNeighbor {
                            align_corners,
                            half_pixel_centers,
                        } => (align_corners, half_pixel_centers),
                        _ => (false, false),
                    };
                    let (batches, in_h, in_w, channels) = (
                        in0_t.shape[0],
                        in0_t.shape[1],
                        in0_t.shape[2],
                        in0_t.shape[3],
                    );
                    let (out_h, out_w) = (out_t.shape[1], out_t.shape[2]);
                    let elem_bytes = out_t.dtype.byte_size();
                    let row_bytes = channels * elem_bytes;
                    let scale_h = if align_corners && out_h > 1 {
                        (in_h.saturating_sub(1)) as f32 / (out_h - 1) as f32
                    } else {
                        in_h as f32 / out_h.max(1) as f32
                    };
                    let scale_w = if align_corners && out_w > 1 {
                        (in_w.saturating_sub(1)) as f32 / (out_w - 1) as f32
                    } else {
                        in_w as f32 / out_w.max(1) as f32
                    };
                    self.scratch.u8_tmp.clear();
                    self.scratch.u8_tmp.extend_from_slice(&self.arena[in0_idx]);
                    for b in 0..batches {
                        for oy in 0..out_h {
                            let sy_f = if half_pixel_centers {
                                ((oy as f32 + 0.5) * scale_h) as usize
                            } else if align_corners {
                                (oy as f32 * scale_h + 0.5) as usize
                            } else {
                                (oy as f32 * scale_h) as usize
                            };
                            let sy = sy_f.min(in_h.saturating_sub(1));
                            for ox in 0..out_w {
                                let sx_f = if half_pixel_centers {
                                    ((ox as f32 + 0.5) * scale_w) as usize
                                } else if align_corners {
                                    (ox as f32 * scale_w + 0.5) as usize
                                } else {
                                    (ox as f32 * scale_w) as usize
                                };
                                let sx = sx_f.min(in_w.saturating_sub(1));
                                let src_off = ((b * in_h + sy) * in_w + sx) * row_bytes;
                                let dst_off = ((b * out_h + oy) * out_w + ox) * row_bytes;
                                self.arena[out_idx][dst_off..dst_off + row_bytes].copy_from_slice(
                                    &self.scratch.u8_tmp[src_off..src_off + row_bytes],
                                );
                            }
                        }
                    }
                }
                BuiltinOp::Split | BuiltinOp::SplitV => {
                    let (data_idx, axis_idx) = if pop.builtin == BuiltinOp::Split {
                        (pop.op.inputs[1] as usize, pop.op.inputs[0] as usize)
                    } else {
                        (pop.op.inputs[0] as usize, pop.op.inputs[2] as usize)
                    };
                    let data_t = &sg.tensors[data_idx];
                    let mut ax_buf = [0i32; 1];
                    read_i32_stack(&self.arena[axis_idx], &mut ax_buf);
                    let rank = data_t.shape.len();
                    let axis = if ax_buf[0] < 0 {
                        (rank as i32 + ax_buf[0]).max(0) as usize
                    } else {
                        (ax_buf[0] as usize).min(rank.saturating_sub(1))
                    };
                    let outer: usize = data_t.shape[..axis]
                        .iter()
                        .copied()
                        .product::<usize>()
                        .max(1);
                    let inner: usize = data_t.shape[axis + 1..]
                        .iter()
                        .copied()
                        .product::<usize>()
                        .max(1);
                    let in_axis_dim = data_t.shape[axis];
                    let elem_bytes = data_t.dtype.byte_size();
                    self.scratch.u8_tmp.clear();
                    self.scratch.u8_tmp.extend_from_slice(&self.arena[data_idx]);

                    let mut axis_offset = 0usize;
                    for &out_i32 in &pop.op.outputs {
                        if out_i32 < 0 {
                            continue;
                        }
                        let o_idx = out_i32 as usize;
                        let o_t = &sg.tensors[o_idx];
                        let o_axis_dim = o_t.shape.get(axis).copied().unwrap_or(1);
                        let chunk_bytes = o_axis_dim * inner * elem_bytes;
                        for o in 0..outer {
                            let src_off = (o * in_axis_dim + axis_offset) * inner * elem_bytes;
                            let dst_off = o * chunk_bytes;
                            self.arena[o_idx][dst_off..dst_off + chunk_bytes].copy_from_slice(
                                &self.scratch.u8_tmp[src_off..src_off + chunk_bytes],
                            );
                        }
                        axis_offset += o_axis_dim;
                    }
                }
                BuiltinOp::Mean => {
                    let axes_idx = pop.op.inputs[1] as usize;
                    let rank = in0_t.shape.len();
                    if rank > 8 {
                        return Err(MlError::UnsupportedOp("mean rank > 8"));
                    }
                    let mut axes_raw = [0i32; 8];
                    let an = read_i32_stack(&self.arena[axes_idx], &mut axes_raw);
                    let mut reduced = [false; 8];
                    for &a in &axes_raw[..an] {
                        let ax = if a < 0 {
                            (rank as i32 + a).max(0) as usize
                        } else {
                            a as usize
                        };
                        if ax < rank {
                            reduced[ax] = true;
                        }
                    }
                    let mut kept_dims = [0usize; 8];
                    let mut kept_n = 0usize;
                    let mut reduce_count = 1usize;
                    for d in 0..rank {
                        if reduced[d] {
                            reduce_count *= in0_t.shape[d].max(1);
                        } else {
                            kept_dims[kept_n] = in0_t.shape[d];
                            kept_n += 1;
                        }
                    }
                    let kept_strides = contiguous_strides(&kept_dims[..kept_n]);
                    let out_elems = out_t.elem_count();
                    self.scratch.f32_out.clear();
                    self.scratch.f32_out.resize(out_elems, 0.0);

                    let in_q = in0_t.primary_quant();
                    let total = in0_t.elem_count();
                    let mut coord = [0usize; 8];
                    match in0_t.dtype {
                        DType::F32 => {
                            fill_f32_from_bytes(&self.arena[in0_idx], &mut self.scratch.f32_a)
                        }
                        DType::I8 | DType::U8 => {
                            self.scratch.u8_tmp.clear();
                            self.scratch.u8_tmp.extend_from_slice(&self.arena[in0_idx]);
                        }
                        _ => return Err(MlError::UnsupportedOp("mean dtype")),
                    }
                    for src_i in 0..total {
                        let mut dst_i = 0usize;
                        let mut ki = 0usize;
                        for d in 0..rank {
                            if !reduced[d] {
                                dst_i += coord[d] * kept_strides[ki];
                                ki += 1;
                            }
                        }
                        let v = match in0_t.dtype {
                            DType::F32 => self.scratch.f32_a[src_i],
                            DType::I8 => in_q.dequantize_i8(self.scratch.u8_tmp[src_i] as i8),
                            DType::U8 => in_q.dequantize_u8(self.scratch.u8_tmp[src_i]),
                            _ => 0.0,
                        };
                        self.scratch.f32_out[dst_i] += v;
                        for d in (0..rank).rev() {
                            coord[d] += 1;
                            if coord[d] < in0_t.shape[d] {
                                break;
                            }
                            coord[d] = 0;
                        }
                    }
                    let inv = 1.0 / (reduce_count.max(1) as f32);
                    for v in &mut self.scratch.f32_out {
                        *v *= inv;
                    }
                    let out_q = out_t.primary_quant();
                    match out_t.dtype {
                        DType::F32 => {
                            write_f32_slice_into_bytes(
                                &self.scratch.f32_out,
                                &mut self.arena[out_idx],
                            );
                        }
                        DType::I8 => {
                            for (&v, d) in self
                                .scratch
                                .f32_out
                                .iter()
                                .zip(self.arena[out_idx].iter_mut())
                            {
                                *d = out_q.quantize_i8(v) as u8;
                            }
                        }
                        DType::U8 => {
                            for (&v, d) in self
                                .scratch
                                .f32_out
                                .iter()
                                .zip(self.arena[out_idx].iter_mut())
                            {
                                *d = out_q.quantize_u8(v);
                            }
                        }
                        _ => return Err(MlError::UnsupportedOp("mean output dtype")),
                    }
                }
                BuiltinOp::Custom => {
                    let Some(params) = pop.det_post.as_ref() else {
                        return Err(MlError::UnsupportedOp("unsupported TFLite custom op"));
                    };
                    let ins = &pop.op.inputs;
                    let (enc_idx, cls_idx, anc_idx) =
                        (ins[0] as usize, ins[1] as usize, ins[2] as usize);
                    let (enc_t, cls_t, anc_t) = (
                        &sg.tensors[enc_idx],
                        &sg.tensors[cls_idx],
                        &sg.tensors[anc_idx],
                    );
                    let s = &mut self.scratch;
                    tensor_to_f32(&self.arena[enc_idx], enc_t, &mut s.det_enc)?;
                    tensor_to_f32(&self.arena[cls_idx], cls_t, &mut s.det_scores)?;
                    let anchors: &[f32] = if pop.weights_f32.is_empty() {
                        tensor_to_f32(&self.arena[anc_idx], anc_t, &mut s.det_anchors)?;
                        &s.det_anchors
                    } else {
                        &pop.weights_f32
                    };
                    let m = params.output_slots();
                    s.det_boxes.clear();
                    s.det_boxes.resize(m * 4, 0.0);
                    s.det_classes.clear();
                    s.det_classes.resize(m, 0.0);
                    s.det_out_scores.clear();
                    s.det_out_scores.resize(m, 0.0);
                    let count = detection_postprocess(
                        params,
                        DetectionPostProcessInputs {
                            box_encodings: &s.det_enc,
                            box_code_size: enc_t.shape.last().copied().unwrap_or(0),
                            class_scores: &s.det_scores,
                            classes_with_background: cls_t.shape.last().copied().unwrap_or(0),
                            anchors,
                        },
                        &mut s.det,
                        DetectionPostProcessOutputs {
                            boxes: &mut s.det_boxes,
                            classes: &mut s.det_classes,
                            scores: &mut s.det_out_scores,
                        },
                    )?;
                    let outs = &pop.op.outputs;
                    write_f32_slice_into_bytes(&s.det_boxes, &mut self.arena[outs[0] as usize]);
                    write_f32_slice_into_bytes(&s.det_classes, &mut self.arena[outs[1] as usize]);
                    write_f32_slice_into_bytes(
                        &s.det_out_scores,
                        &mut self.arena[outs[2] as usize],
                    );
                    write_f32_slice_into_bytes(&[count as f32], &mut self.arena[outs[3] as usize]);
                }
                _ => return Err(MlError::UnsupportedOp("unimplemented TFLite builtin op")),
            }
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Minimal Pure-Rust TFLite FlatBuffer Serializer (for deterministic tests &
// synthetic models without Python / flatc)
// ---------------------------------------------------------------------------

/// Lightweight FlatBuffer writer for emitting valid `"TFL3"` `.tflite` binaries
/// in pure Rust (used by unit/integration tests and synthetic models).
pub mod builder {
    use super::*;

    struct FbWriter {
        buf: Vec<u8>,
    }

    impl FbWriter {
        fn new() -> Self {
            Self {
                buf: Vec::with_capacity(512),
            }
        }

        fn align(&mut self, a: usize) {
            let rem = self.buf.len() % a;
            if rem != 0 {
                self.buf.resize(self.buf.len() + (a - rem), 0);
            }
        }

        fn push_u8(&mut self, v: u8) {
            self.buf.push(v);
        }

        fn push_u32(&mut self, v: u32) {
            self.buf.extend_from_slice(&v.to_le_bytes());
        }

        fn push_i32(&mut self, v: i32) {
            self.buf.extend_from_slice(&v.to_le_bytes());
        }

        fn push_i64(&mut self, v: i64) {
            self.buf.extend_from_slice(&v.to_le_bytes());
        }

        fn write_string(&mut self, s: &str) -> usize {
            self.align(4);
            let pos = self.buf.len();
            self.push_u32(s.len() as u32);
            self.buf.extend_from_slice(s.as_bytes());
            self.push_u8(0);
            pos
        }

        fn write_byte_vec(&mut self, data: &[u8]) -> usize {
            self.align(4);
            let pos = self.buf.len();
            self.push_u32(data.len() as u32);
            self.buf.extend_from_slice(data);
            pos
        }

        fn write_i32_vec(&mut self, data: &[i32]) -> usize {
            self.align(4);
            let pos = self.buf.len();
            self.push_u32(data.len() as u32);
            for &v in data {
                self.push_i32(v);
            }
            pos
        }

        fn write_f32_vec(&mut self, data: &[f32]) -> usize {
            self.align(4);
            let pos = self.buf.len();
            self.push_u32(data.len() as u32);
            for &v in data {
                self.push_u32(v.to_bits());
            }
            pos
        }

        fn write_i64_vec(&mut self, data: &[i64]) -> usize {
            self.align(8);
            let pos = self.buf.len();
            self.push_u32(data.len() as u32);
            self.align(8);
            // Actually FlatBuffer i64 vectors put len at pos (4-byte aligned, then 8-byte elems directly after at pos+4).
            self.buf.truncate(pos);
            self.align(4);
            let pos = self.buf.len();
            self.push_u32(data.len() as u32);
            for &v in data {
                self.push_i64(v);
            }
            pos
        }

        fn write_offset_vec(&mut self, targets: &[usize]) -> usize {
            self.align(4);
            let pos = self.buf.len();
            self.push_u32(targets.len() as u32);
            for &t in targets {
                let here = self.buf.len();
                self.push_u32(t.wrapping_sub(here) as u32);
            }
            pos
        }

        /// Writes a FlatBuffer table where each entry in `fields` is
        /// `Option<FieldVal>`. Emits vtable immediately BEFORE the table so
        /// `soffset_t = table_pos - vtable_pos > 0`.
        fn write_table(&mut self, fields: &[Option<FieldVal>]) -> usize {
            self.align(4);
            let vtable_pos = self.buf.len();
            let vtable_size = 4 + fields.len() * 2;
            // Reserve vtable + alignment to 4 bytes for table start.
            self.buf.resize(vtable_pos + vtable_size, 0);
            self.align(4);
            let table_pos = self.buf.len();
            // soffset to vtable
            self.push_i32((table_pos - vtable_pos) as i32);

            let mut rel_offsets = vec![0u16; fields.len()];
            for (slot, fv) in fields.iter().enumerate() {
                let Some(val) = fv else { continue };
                match *val {
                    FieldVal::U8(b) => {
                        rel_offsets[slot] = (self.buf.len() - table_pos) as u16;
                        self.push_u8(b);
                    }
                    FieldVal::I8(b) => {
                        rel_offsets[slot] = (self.buf.len() - table_pos) as u16;
                        self.push_u8(b as u8);
                    }
                    FieldVal::I32(v) => {
                        self.align(4);
                        rel_offsets[slot] = (self.buf.len() - table_pos) as u16;
                        self.push_i32(v);
                    }
                    FieldVal::U32(v) => {
                        self.align(4);
                        rel_offsets[slot] = (self.buf.len() - table_pos) as u16;
                        self.push_u32(v);
                    }
                    FieldVal::Offset(target) => {
                        self.align(4);
                        let here = self.buf.len();
                        rel_offsets[slot] = (here - table_pos) as u16;
                        // FlatBuffer uoffset is forward; our target was written earlier,
                        // so we instead write children AFTER tables? No: FlatBuffer uoffset
                        // is unsigned (`u32`) added to `here`. Let's use patch slots!
                        let _ = target;
                        self.push_u32(0);
                    }
                }
            }
            let table_size = self.buf.len() - table_pos;
            self.buf[vtable_pos..vtable_pos + 2]
                .copy_from_slice(&(vtable_size as u16).to_le_bytes());
            self.buf[vtable_pos + 2..vtable_pos + 4]
                .copy_from_slice(&(table_size as u16).to_le_bytes());
            for (slot, &rel) in rel_offsets.iter().enumerate() {
                let p = vtable_pos + 4 + slot * 2;
                self.buf[p..p + 2].copy_from_slice(&rel.to_le_bytes());
            }
            table_pos
        }
    }

    #[derive(Clone, Copy)]
    enum FieldVal {
        U8(u8),
        I8(i8),
        I32(i32),
        U32(u32),
        Offset(usize),
    }

    /// Encodes `p` as the FlexBuffer map a `TFLite_Detection_PostProcess` op carries in its
    /// `custom_options` (every slot 4 bytes wide, keys sorted as the format requires).
    pub fn detection_postprocess_options(p: &DetectionPostProcessParams) -> Vec<u8> {
        enum V {
            I(usize),
            F(f32),
            B(bool),
        }
        let entries: [(&str, V); 11] = [
            ("detections_per_class", V::I(p.detections_per_class)),
            ("h_scale", V::F(p.h_scale)),
            (
                "max_classes_per_detection",
                V::I(p.max_classes_per_detection),
            ),
            ("max_detections", V::I(p.max_detections)),
            ("nms_iou_threshold", V::F(p.nms_iou_threshold)),
            ("nms_score_threshold", V::F(p.nms_score_threshold)),
            ("num_classes", V::I(p.num_classes)),
            ("use_regular_nms", V::B(p.use_regular_nms)),
            ("w_scale", V::F(p.w_scale)),
            ("x_scale", V::F(p.x_scale)),
            ("y_scale", V::F(p.y_scale)),
        ];
        let u32_of = |v: usize| u32::try_from(v).unwrap_or(u32::MAX);
        let mut b = Vec::new();
        let mut key_at = [0usize; 11];
        for (slot, (k, _)) in key_at.iter_mut().zip(&entries) {
            *slot = b.len();
            b.extend_from_slice(k.as_bytes());
            b.push(0);
        }
        while b.len() % 4 != 0 {
            b.push(0);
        }
        b.extend_from_slice(&(entries.len() as u32).to_le_bytes());
        let keys = b.len();
        for &k in &key_at {
            let at = b.len();
            b.extend_from_slice(&u32_of(at - k).to_le_bytes());
        }
        let at = b.len();
        b.extend_from_slice(&u32_of(at - keys).to_le_bytes());
        b.extend_from_slice(&4u32.to_le_bytes());
        b.extend_from_slice(&(entries.len() as u32).to_le_bytes());
        let values = b.len();
        for (_, v) in &entries {
            match *v {
                V::I(i) => b.extend_from_slice(&i32::try_from(i).unwrap_or(i32::MAX).to_le_bytes()),
                V::F(f) => b.extend_from_slice(&f.to_le_bytes()),
                V::B(x) => b.extend_from_slice(&u32::from(x).to_le_bytes()),
            }
        }
        for (_, v) in &entries {
            // Packed type: value type << 2 | 32-bit width.
            b.push(match v {
                V::I(_) => (1 << 2) | 2,
                V::F(_) => (3 << 2) | 2,
                V::B(_) => (26 << 2) | 2,
            });
        }
        let at = b.len();
        b.extend_from_slice(&u32_of(at - values).to_le_bytes());
        b.push((9 << 2) | 2); // MAP of 4-byte slots
        b.push(4); // the root offset is 4 bytes wide
        b
    }

    /// Emits a valid forward-offset `"TFL3"` FlatBuffer binary from a
    /// [`TfliteModel`]!
    ///
    /// Uses a two-pass / reverse-order layout? Even simpler: FlatBuffer offsets
    /// are `u32` forward offsets from the field address to the target object, so
    /// writing parent tables FIRST with placeholder `u32` offsets and then
    /// writing children AFTER and patching `target - field_pos` guarantees every
    /// `u32` offset is strictly positive!
    pub fn serialize_tflite(model: &TfliteModel) -> Vec<u8> {
        let mut w = FbWriter::new();
        // Header: 4-byte root offset placeholder + "TFL3" file identifier.
        w.push_u32(0);
        w.buf.extend_from_slice(b"TFL3");

        let root_pos = write_model(&mut w, model);
        let root_off = root_pos as u32;
        w.buf[0..4].copy_from_slice(&root_off.to_le_bytes());
        w.buf
    }

    fn patch_uoffset(w: &mut FbWriter, field_pos: usize, target_pos: usize) {
        let rel = (target_pos - field_pos) as u32;
        w.buf[field_pos..field_pos + 4].copy_from_slice(&rel.to_le_bytes());
    }

    fn write_table_with_patches(
        w: &mut FbWriter,
        fields: &[Option<FieldVal>],
    ) -> (usize, Vec<Option<usize>>) {
        w.align(4);
        let vtable_pos = w.buf.len();
        let vtable_size = 4 + fields.len() * 2;
        w.buf.resize(vtable_pos + vtable_size, 0);
        w.align(4);
        let table_pos = w.buf.len();
        w.push_i32((table_pos - vtable_pos) as i32);

        let mut rel_offsets = vec![0u16; fields.len()];
        let mut patch_positions = vec![None; fields.len()];
        for (slot, fv) in fields.iter().enumerate() {
            let Some(val) = fv else { continue };
            match *val {
                FieldVal::U8(b) => {
                    rel_offsets[slot] = (w.buf.len() - table_pos) as u16;
                    w.push_u8(b);
                }
                FieldVal::I8(b) => {
                    rel_offsets[slot] = (w.buf.len() - table_pos) as u16;
                    w.push_u8(b as u8);
                }
                FieldVal::I32(v) => {
                    w.align(4);
                    rel_offsets[slot] = (w.buf.len() - table_pos) as u16;
                    w.push_i32(v);
                }
                FieldVal::U32(v) => {
                    w.align(4);
                    rel_offsets[slot] = (w.buf.len() - table_pos) as u16;
                    w.push_u32(v);
                }
                FieldVal::Offset(_) => {
                    w.align(4);
                    let here = w.buf.len();
                    rel_offsets[slot] = (here - table_pos) as u16;
                    patch_positions[slot] = Some(here);
                    w.push_u32(0);
                }
            }
        }
        let table_size = w.buf.len() - table_pos;
        w.buf[vtable_pos..vtable_pos + 2].copy_from_slice(&(vtable_size as u16).to_le_bytes());
        w.buf[vtable_pos + 2..vtable_pos + 4].copy_from_slice(&(table_size as u16).to_le_bytes());
        for (slot, &rel) in rel_offsets.iter().enumerate() {
            let p = vtable_pos + 4 + slot * 2;
            w.buf[p..p + 2].copy_from_slice(&rel.to_le_bytes());
        }
        (table_pos, patch_positions)
    }

    fn write_model(w: &mut FbWriter, m: &TfliteModel) -> usize {
        let (tbl, patches) = write_table_with_patches(
            w,
            &[
                Some(FieldVal::U32(m.version)),
                Some(FieldVal::Offset(0)), // opcodes
                Some(FieldVal::Offset(0)), // subgraphs
                Some(FieldVal::Offset(0)), // description
                Some(FieldVal::Offset(0)), // buffers
            ],
        );

        // 1. opcodes vec
        w.align(4);
        let opcodes_vec = w.buf.len();
        w.push_u32(m.opcodes.len() as u32);
        let mut op_slots = Vec::with_capacity(m.opcodes.len());
        for _ in &m.opcodes {
            op_slots.push(w.buf.len());
            w.push_u32(0);
        }
        for (slot_pos, oc) in op_slots.into_iter().zip(&m.opcodes) {
            let code_i32 = match oc.builtin {
                BuiltinOp::Add => 0,
                BuiltinOp::AveragePool2d => 1,
                BuiltinOp::Concatenation => 2,
                BuiltinOp::Conv2d => 3,
                BuiltinOp::DepthwiseConv2d => 4,
                BuiltinOp::Dequantize => 6,
                BuiltinOp::FullyConnected => 9,
                BuiltinOp::Logistic => 14,
                BuiltinOp::MaxPool2d => 17,
                BuiltinOp::Mul => 18,
                BuiltinOp::Relu => 19,
                BuiltinOp::Relu6 => 21,
                BuiltinOp::Reshape => 22,
                BuiltinOp::Softmax => 25,
                BuiltinOp::Custom => 32,
                BuiltinOp::Pad => 34,
                BuiltinOp::Transpose => 39,
                BuiltinOp::Mean => 40,
                BuiltinOp::Sub => 41,
                BuiltinOp::Squeeze => 43,
                BuiltinOp::StridedSlice => 45,
                BuiltinOp::Split => 49,
                BuiltinOp::PadV2 => 60,
                BuiltinOp::Slice => 65,
                BuiltinOp::ResizeNearestNeighbor => 97,
                BuiltinOp::ResizeBilinear => 23,
                BuiltinOp::LeakyRelu => 98,
                BuiltinOp::SplitV => 102,
                BuiltinOp::Quantize => 114,
                BuiltinOp::Unknown(v) => v,
            };
            let dep = if code_i32 < 127 { code_i32 as i8 } else { 127 };
            let (oc_tbl, oc_p) = write_table_with_patches(
                w,
                &[
                    Some(FieldVal::I8(dep)),
                    (!oc.custom_code.is_empty()).then_some(FieldVal::Offset(0)),
                    Some(FieldVal::I32(oc.version)),
                    Some(FieldVal::I32(code_i32)),
                ],
            );
            if let Some(cp) = oc_p[1] {
                let sp = w.write_string(&oc.custom_code);
                patch_uoffset(w, cp, sp);
            }
            patch_uoffset(w, slot_pos, oc_tbl);
        }
        patch_uoffset(w, patches[1].unwrap(), opcodes_vec);

        // 2. subgraphs vec
        w.align(4);
        let sg_vec = w.buf.len();
        w.push_u32(m.subgraphs.len() as u32);
        let mut sg_slots = Vec::with_capacity(m.subgraphs.len());
        for _ in &m.subgraphs {
            sg_slots.push(w.buf.len());
            w.push_u32(0);
        }
        for (slot_pos, sg) in sg_slots.into_iter().zip(&m.subgraphs) {
            let sg_tbl = write_subgraph(w, sg);
            patch_uoffset(w, slot_pos, sg_tbl);
        }
        patch_uoffset(w, patches[2].unwrap(), sg_vec);

        // 3. description
        let desc_pos = w.write_string(&m.description);
        patch_uoffset(w, patches[3].unwrap(), desc_pos);

        // 4. buffers vec
        w.align(4);
        let buf_vec = w.buf.len();
        w.push_u32(m.buffers.len() as u32);
        let mut buf_slots = Vec::with_capacity(m.buffers.len());
        for _ in &m.buffers {
            buf_slots.push(w.buf.len());
            w.push_u32(0);
        }
        for (slot_pos, data) in buf_slots.into_iter().zip(&m.buffers) {
            let (b_tbl, b_p) =
                write_table_with_patches(w, &[(!data.is_empty()).then_some(FieldVal::Offset(0))]);
            if let Some(dp) = b_p[0] {
                let d_pos = w.write_byte_vec(data);
                patch_uoffset(w, dp, d_pos);
            }
            patch_uoffset(w, slot_pos, b_tbl);
        }
        patch_uoffset(w, patches[4].unwrap(), buf_vec);

        let _ = (FbWriter::write_offset_vec, FbWriter::write_table);
        tbl
    }

    fn write_subgraph(w: &mut FbWriter, sg: &TfliteSubgraph) -> usize {
        let (tbl, patches) = write_table_with_patches(
            w,
            &[
                Some(FieldVal::Offset(0)), // tensors
                Some(FieldVal::Offset(0)), // inputs
                Some(FieldVal::Offset(0)), // outputs
                Some(FieldVal::Offset(0)), // operators
                Some(FieldVal::Offset(0)), // name
            ],
        );

        // tensors
        w.align(4);
        let t_vec = w.buf.len();
        w.push_u32(sg.tensors.len() as u32);
        let mut t_slots = Vec::with_capacity(sg.tensors.len());
        for _ in &sg.tensors {
            t_slots.push(w.buf.len());
            w.push_u32(0);
        }
        for (slot_pos, t) in t_slots.into_iter().zip(&sg.tensors) {
            let ttype = match t.dtype {
                DType::F32 => 0u8,
                DType::I32 => 2u8,
                DType::U8 => 3u8,
                DType::I64 => 4u8,
                DType::I8 => 9u8,
            };
            let has_q = !t.scales.is_empty() || !t.zero_points.is_empty();
            let (t_tbl, t_p) = write_table_with_patches(
                w,
                &[
                    Some(FieldVal::Offset(0)),
                    Some(FieldVal::U8(ttype)),
                    Some(FieldVal::U32(t.buffer as u32)),
                    Some(FieldVal::Offset(0)),
                    has_q.then_some(FieldVal::Offset(0)),
                ],
            );
            let shape_i32: Vec<i32> = t.shape.iter().map(|&d| d as i32).collect();
            let sp = w.write_i32_vec(&shape_i32);
            patch_uoffset(w, t_p[0].unwrap(), sp);
            let np = w.write_string(&t.name);
            patch_uoffset(w, t_p[3].unwrap(), np);
            if let Some(qp) = t_p[4] {
                let (q_tbl, q_p) = write_table_with_patches(
                    w,
                    &[
                        None,
                        None,
                        (!t.scales.is_empty()).then_some(FieldVal::Offset(0)),
                        (!t.zero_points.is_empty()).then_some(FieldVal::Offset(0)),
                    ],
                );
                if let Some(sc_p) = q_p[2] {
                    let v = w.write_f32_vec(&t.scales);
                    patch_uoffset(w, sc_p, v);
                }
                if let Some(zp_p) = q_p[3] {
                    let z64: Vec<i64> = t.zero_points.iter().map(|&z| i64::from(z)).collect();
                    let v = w.write_i64_vec(&z64);
                    patch_uoffset(w, zp_p, v);
                }
                patch_uoffset(w, qp, q_tbl);
            }
            patch_uoffset(w, slot_pos, t_tbl);
        }
        patch_uoffset(w, patches[0].unwrap(), t_vec);

        let ins: Vec<i32> = sg.inputs.iter().map(|&i| i as i32).collect();
        let ip = w.write_i32_vec(&ins);
        patch_uoffset(w, patches[1].unwrap(), ip);

        let outs: Vec<i32> = sg.outputs.iter().map(|&i| i as i32).collect();
        let op = w.write_i32_vec(&outs);
        patch_uoffset(w, patches[2].unwrap(), op);

        // operators
        w.align(4);
        let op_vec = w.buf.len();
        w.push_u32(sg.operators.len() as u32);
        let mut op_slots = Vec::with_capacity(sg.operators.len());
        for _ in &sg.operators {
            op_slots.push(w.buf.len());
            w.push_u32(0);
        }
        for (slot_pos, o) in op_slots.into_iter().zip(&sg.operators) {
            let opt_type = match o.options {
                OpOptions::None => 0u8,
                OpOptions::Conv2d { .. } => 1u8,
                OpOptions::DepthwiseConv2d { .. } => 2u8,
                OpOptions::Pool2d { .. } => 5u8,
                OpOptions::Softmax { .. } => 9u8,
                OpOptions::Concatenation { .. } => 10u8,
                OpOptions::ActivationOnly(_) => 11u8,
                OpOptions::ResizeBilinear { .. } => 15u8,
                OpOptions::StridedSlice { .. } => 32u8,
                OpOptions::Reducer { .. } => 34u8,
                OpOptions::Split { .. } => 36u8,
                OpOptions::ResizeNearestNeighbor { .. } => 74u8,
                OpOptions::LeakyRelu { .. } => 75u8,
            };
            let (o_tbl, o_p) = write_table_with_patches(
                w,
                &[
                    Some(FieldVal::U32(o.opcode_index as u32)),
                    Some(FieldVal::Offset(0)),
                    Some(FieldVal::Offset(0)),
                    Some(FieldVal::U8(opt_type)),
                    (opt_type != 0).then_some(FieldVal::Offset(0)),
                    (!o.custom_options.is_empty()).then_some(FieldVal::Offset(0)),
                ],
            );
            let oip = w.write_i32_vec(&o.inputs);
            patch_uoffset(w, o_p[1].unwrap(), oip);
            let oop = w.write_i32_vec(&o.outputs);
            patch_uoffset(w, o_p[2].unwrap(), oop);
            if let Some(opt_p) = o_p[4] {
                let ot = write_op_options(w, o.options);
                patch_uoffset(w, opt_p, ot);
            }
            if let Some(cp) = o_p[5] {
                let cv = w.write_byte_vec(&o.custom_options);
                patch_uoffset(w, cp, cv);
            }
            patch_uoffset(w, slot_pos, o_tbl);
        }
        patch_uoffset(w, patches[3].unwrap(), op_vec);

        let np = w.write_string(&sg.name);
        patch_uoffset(w, patches[4].unwrap(), np);
        tbl
    }

    fn act_u8(a: FusedActivation) -> u8 {
        match a {
            FusedActivation::None => 0,
            FusedActivation::Relu => 1,
            FusedActivation::ReluN1To1 => 2,
            FusedActivation::Relu6 => 3,
        }
    }

    fn write_op_options(w: &mut FbWriter, opts: OpOptions) -> usize {
        match opts {
            OpOptions::Conv2d {
                padding,
                stride_w,
                stride_h,
                dilation_w,
                dilation_h,
                activation,
            } => {
                write_table_with_patches(
                    w,
                    &[
                        Some(FieldVal::U8(u8::from(padding == PaddingKind::Valid))),
                        Some(FieldVal::I32(stride_w as i32)),
                        Some(FieldVal::I32(stride_h as i32)),
                        Some(FieldVal::U8(act_u8(activation))),
                        Some(FieldVal::I32(dilation_w as i32)),
                        Some(FieldVal::I32(dilation_h as i32)),
                    ],
                )
                .0
            }
            OpOptions::DepthwiseConv2d {
                padding,
                stride_w,
                stride_h,
                depth_multiplier,
                activation,
            } => {
                write_table_with_patches(
                    w,
                    &[
                        Some(FieldVal::U8(u8::from(padding == PaddingKind::Valid))),
                        Some(FieldVal::I32(stride_w as i32)),
                        Some(FieldVal::I32(stride_h as i32)),
                        Some(FieldVal::I32(depth_multiplier as i32)),
                        Some(FieldVal::U8(act_u8(activation))),
                    ],
                )
                .0
            }
            OpOptions::Pool2d {
                padding,
                stride_w,
                stride_h,
                filter_w,
                filter_h,
                activation,
            } => {
                write_table_with_patches(
                    w,
                    &[
                        Some(FieldVal::U8(u8::from(padding == PaddingKind::Valid))),
                        Some(FieldVal::I32(stride_w as i32)),
                        Some(FieldVal::I32(stride_h as i32)),
                        Some(FieldVal::I32(filter_w as i32)),
                        Some(FieldVal::I32(filter_h as i32)),
                        Some(FieldVal::U8(act_u8(activation))),
                    ],
                )
                .0
            }
            OpOptions::ActivationOnly(a) => {
                write_table_with_patches(w, &[Some(FieldVal::U8(act_u8(a)))]).0
            }
            OpOptions::Softmax { beta } => {
                write_table_with_patches(w, &[Some(FieldVal::U32(beta.to_bits()))]).0
            }
            OpOptions::Concatenation { axis, activation } => {
                write_table_with_patches(
                    w,
                    &[
                        Some(FieldVal::I32(axis)),
                        Some(FieldVal::U8(act_u8(activation))),
                    ],
                )
                .0
            }
            OpOptions::StridedSlice {
                begin_mask,
                end_mask,
                ellipsis_mask,
                new_axis_mask,
                shrink_axis_mask,
            } => {
                write_table_with_patches(
                    w,
                    &[
                        Some(FieldVal::I32(begin_mask)),
                        Some(FieldVal::I32(end_mask)),
                        Some(FieldVal::I32(ellipsis_mask)),
                        Some(FieldVal::I32(new_axis_mask)),
                        Some(FieldVal::I32(shrink_axis_mask)),
                    ],
                )
                .0
            }
            OpOptions::ResizeNearestNeighbor {
                align_corners,
                half_pixel_centers,
            } => {
                write_table_with_patches(
                    w,
                    &[
                        Some(FieldVal::U8(u8::from(align_corners))),
                        Some(FieldVal::U8(u8::from(half_pixel_centers))),
                    ],
                )
                .0
            }
            OpOptions::ResizeBilinear {
                align_corners,
                half_pixel_centers,
            } => {
                write_table_with_patches(
                    w,
                    &[
                        None,
                        None,
                        Some(FieldVal::U8(u8::from(align_corners))),
                        Some(FieldVal::U8(u8::from(half_pixel_centers))),
                    ],
                )
                .0
            }
            OpOptions::LeakyRelu { alpha } => {
                write_table_with_patches(w, &[Some(FieldVal::U32(alpha.to_bits()))]).0
            }
            OpOptions::Reducer { keep_dims } => {
                write_table_with_patches(w, &[Some(FieldVal::U8(u8::from(keep_dims)))]).0
            }
            OpOptions::Split { num_splits } => {
                write_table_with_patches(w, &[Some(FieldVal::I32(num_splits))]).0
            }
            OpOptions::None => 0,
        }
    }
}
