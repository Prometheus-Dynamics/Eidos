//! Zero-dependency pure-Rust TFLite (`"TFL3"`) FlatBuffer parser, EdgeTPU
//! `edgetpu-custom-op` delegate payload extractor, and zero-warm-alloc CPU
//! INT8/F32 interpreter.
//!
//! Compiles in `#![no_std]` + `alloc` with zero `unsafe` code and zero C/C++
//! dependencies.

use alloc::boxed::Box;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use crate::backend::{
    AcceleratorKind, DType, EdgeTpuDelegatePayload, InferenceBackend, MlError, NpuDelegate,
    TensorSpec,
};
use crate::ops::{
    AddQuantParams, Conv2dParams, DepthwiseConv2dParams, Pool2dParams, add_f32, add_i8,
    avg_pool2d_f32, avg_pool2d_i8, conv2d_f32, conv2d_i8, depthwise_conv2d_f32,
    depthwise_conv2d_i8, fully_connected_f32, fully_connected_i8, max_pool2d_f32, max_pool2d_i8,
    relu_i8, relu6_i8, softmax_f32, softmax_i8,
};
use crate::quant::{
    FixedMultiplier, QuantParams, quantize_multiplier, requantize_multiplier, sigmoid_f32,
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
    FullyConnected,
    Logistic,
    MaxPool2d,
    Relu,
    Relu6,
    Reshape,
    Softmax,
    Custom,
    Dequantize,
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
            9 => Self::FullyConnected,
            14 => Self::Logistic,
            17 => Self::MaxPool2d,
            19 => Self::Relu,
            21 => Self::Relu6,
            22 => Self::Reshape,
            25 => Self::Softmax,
            32 => Self::Custom,
            108 => Self::Dequantize,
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
                            (4, Some(ot)) => OpOptions::Pool2d {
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
                            (15 | 17, Some(ot)) => OpOptions::ActivationOnly(
                                FusedActivation::from_u8(ot.u8_field(0, 0)?),
                            ),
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
    /// the model, ready for direct handoff to Lemnos `npu/1`.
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
}

/// Pre-allocated typed scratch buffers so [`TfliteInterpreter::run`] executes
/// every INT8 and F32 operator with **zero heap allocations**.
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
}

/// Pure-Rust TFLite CPU (and optional EdgeTPU NPU delegate) interpreter.
///
/// Pre-allocates all tensor arenas, scratch buffers, and per-channel
/// requantization multipliers during [`TfliteInterpreter::new`] so steady-state
/// [`InferenceBackend::run`] performs **zero heap allocations**.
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

#[inline]
fn fill_i8_from_bytes(bytes: &[u8], dst: &mut Vec<i8>) {
    dst.clear();
    for &b in bytes {
        dst.push(b as i8);
    }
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
        model: TfliteModel,
        npu_delegate: Option<Box<dyn NpuDelegate>>,
    ) -> Result<Self, MlError> {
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
        let scratch = RunScratch {
            i8_a: Vec::with_capacity(max_i8_elems),
            i8_b: Vec::with_capacity(max_i8_elems),
            i8_out: Vec::with_capacity(max_i8_elems),
            i32_bias: Vec::with_capacity(max_i32_elems),
            f32_a: Vec::with_capacity(max_mixed),
            f32_b: Vec::with_capacity(max_f32_elems),
            f32_bias: Vec::with_capacity(max_f32_elems),
            f32_out: Vec::with_capacity(max_mixed),
            u8_tmp: Vec::with_capacity(max_bytes),
        };

        // Precompute per-op fixed-point multipliers so `run()` does 0 float/heap setup.
        let mut ops = Vec::with_capacity(sg.operators.len());
        let mut uses_npu = false;
        for (op_idx, op) in sg.operators.iter().enumerate() {
            let opcode = model
                .opcodes
                .get(op.opcode_index)
                .ok_or(MlError::IndexOutOfBounds("operator opcode_index"))?;
            let mut multipliers = Vec::new();
            let mut add_params = None;
            let mut edgetpu_payload = None;

            if opcode.custom_code == EDGETPU_CUSTOM_OP {
                uses_npu = true;
                edgetpu_payload = Some(EdgeTpuDelegatePayload {
                    subgraph_index: 0,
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
            } else if matches!(
                opcode.builtin,
                BuiltinOp::Conv2d | BuiltinOp::DepthwiseConv2d | BuiltinOp::FullyConnected
            ) && op.inputs.len() >= 2
                && !op.outputs.is_empty()
            {
                let in_t = &sg.tensors[op.inputs[0] as usize];
                let w_t = &sg.tensors[op.inputs[1] as usize];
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
            } else if opcode.builtin == BuiltinOp::Add
                && op.inputs.len() >= 2
                && !op.outputs.is_empty()
            {
                let a_t = &sg.tensors[op.inputs[0] as usize];
                let b_t = &sg.tensors[op.inputs[1] as usize];
                let out_t = &sg.tensors[op.outputs[0] as usize];
                let qa = a_t.primary_quant();
                let qb = b_t.primary_quant();
                let qo = out_t.primary_quant();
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
            }

            ops.push(PrecomputedOp {
                builtin: opcode.builtin,
                op: op.clone(),
                multipliers,
                add_params,
                edgetpu_payload,
            });
        }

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
        })
    }

    pub fn model(&self) -> &TfliteModel {
        &self.model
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
        let sg = &self.model.subgraphs[0];
        for pop in &self.ops {
            if let Some(payload) = &pop.edgetpu_payload {
                let Some(delegate) = self.npu_delegate.as_mut() else {
                    return Err(MlError::NpuUnavailable(
                        "model requires edgetpu-custom-op delegate (Lemnos npu/1)",
                    ));
                };
                // Copy inputs out cleanly and collect output slices without aliasing.
                let in_copies: Vec<Vec<u8>> = payload
                    .input_tensors
                    .iter()
                    .map(|&idx| self.arena[idx].clone())
                    .collect();
                let in_refs: Vec<&[u8]> = in_copies.iter().map(Vec::as_slice).collect();
                let mut out_copies: Vec<Vec<u8>> = payload
                    .output_tensors
                    .iter()
                    .map(|&idx| vec![0u8; self.arena[idx].len()])
                    .collect();
                let mut out_refs: Vec<&mut [u8]> =
                    out_copies.iter_mut().map(Vec::as_mut_slice).collect();
                delegate.invoke(payload, &in_refs, &mut out_refs)?;
                for (&idx, buf) in payload.output_tensors.iter().zip(out_copies) {
                    self.arena[idx].copy_from_slice(&buf);
                }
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
                    let (act_min, act_max) = act.i8_bounds(out_t.primary_quant());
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
                        in_zp: in0_t.primary_quant().zero_point,
                        weight_zp: w_t.primary_quant().zero_point,
                        out_zp: out_t.primary_quant().zero_point,
                        act_min,
                        act_max,
                    };
                    match in0_t.dtype {
                        DType::I8 => {
                            fill_i8_from_bytes(&self.arena[in0_idx], &mut self.scratch.i8_a);
                            fill_i8_from_bytes(&self.arena[w_idx], &mut self.scratch.i8_b);
                            let has_bias = if let Some(bi) = b_idx {
                                fill_i32_from_bytes(&self.arena[bi], &mut self.scratch.i32_bias);
                                true
                            } else {
                                false
                            };
                            let out_elems = out_t.elem_count();
                            self.scratch.i8_out.resize(out_elems, 0);
                            conv2d_i8(
                                &self.scratch.i8_a,
                                &self.scratch.i8_b,
                                has_bias.then_some(self.scratch.i32_bias.as_slice()),
                                &pop.multipliers,
                                &params,
                                &mut self.scratch.i8_out,
                            );
                            for (s, d) in self
                                .scratch
                                .i8_out
                                .iter()
                                .zip(self.arena[out_idx].iter_mut())
                            {
                                *d = *s as u8;
                            }
                        }
                        DType::F32 => {
                            fill_f32_from_bytes(&self.arena[in0_idx], &mut self.scratch.f32_a);
                            fill_f32_from_bytes(&self.arena[w_idx], &mut self.scratch.f32_b);
                            let has_bias = if let Some(bi) = b_idx {
                                fill_f32_from_bytes(&self.arena[bi], &mut self.scratch.f32_bias);
                                true
                            } else {
                                false
                            };
                            let (fmin, fmax) = act.f32_bounds();
                            self.scratch.f32_out.resize(out_t.elem_count(), 0.0);
                            conv2d_f32(
                                &self.scratch.f32_a,
                                &self.scratch.f32_b,
                                has_bias.then_some(self.scratch.f32_bias.as_slice()),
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
                    let (act_min, act_max) = act.i8_bounds(out_t.primary_quant());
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
                        in_zp: in0_t.primary_quant().zero_point,
                        weight_zp: w_t.primary_quant().zero_point,
                        out_zp: out_t.primary_quant().zero_point,
                        act_min,
                        act_max,
                    };
                    match in0_t.dtype {
                        DType::I8 => {
                            fill_i8_from_bytes(&self.arena[in0_idx], &mut self.scratch.i8_a);
                            fill_i8_from_bytes(&self.arena[w_idx], &mut self.scratch.i8_b);
                            let has_bias = if let Some(bi) = b_idx {
                                fill_i32_from_bytes(&self.arena[bi], &mut self.scratch.i32_bias);
                                true
                            } else {
                                false
                            };
                            self.scratch.i8_out.resize(out_t.elem_count(), 0);
                            depthwise_conv2d_i8(
                                &self.scratch.i8_a,
                                &self.scratch.i8_b,
                                has_bias.then_some(self.scratch.i32_bias.as_slice()),
                                &pop.multipliers,
                                &params,
                                &mut self.scratch.i8_out,
                            );
                            for (s, d) in self
                                .scratch
                                .i8_out
                                .iter()
                                .zip(self.arena[out_idx].iter_mut())
                            {
                                *d = *s as u8;
                            }
                        }
                        DType::F32 => {
                            fill_f32_from_bytes(&self.arena[in0_idx], &mut self.scratch.f32_a);
                            fill_f32_from_bytes(&self.arena[w_idx], &mut self.scratch.f32_b);
                            let has_bias = if let Some(bi) = b_idx {
                                fill_f32_from_bytes(&self.arena[bi], &mut self.scratch.f32_bias);
                                true
                            } else {
                                false
                            };
                            let (fmin, fmax) = act.f32_bounds();
                            self.scratch.f32_out.resize(out_t.elem_count(), 0.0);
                            depthwise_conv2d_f32(
                                &self.scratch.f32_a,
                                &self.scratch.f32_b,
                                has_bias.then_some(self.scratch.f32_bias.as_slice()),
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
                    let (act_min, act_max) = act.i8_bounds(out_t.primary_quant());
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
                        DType::I8 => {
                            fill_i8_from_bytes(&self.arena[in0_idx], &mut self.scratch.i8_a);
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
                            for (s, d) in self
                                .scratch
                                .i8_out
                                .iter()
                                .zip(self.arena[out_idx].iter_mut())
                            {
                                *d = *s as u8;
                            }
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
                        DType::I8 => {
                            fill_i8_from_bytes(&self.arena[in0_idx], &mut self.scratch.i8_a);
                            fill_i8_from_bytes(&self.arena[w_idx], &mut self.scratch.i8_b);
                            let has_bias = if let Some(bi) = b_idx {
                                fill_i32_from_bytes(&self.arena[bi], &mut self.scratch.i32_bias);
                                true
                            } else {
                                false
                            };
                            let (act_min, act_max) = act.i8_bounds(out_t.primary_quant());
                            self.scratch.i8_out.resize(batches * out_c, 0);
                            fully_connected_i8(
                                &self.scratch.i8_a,
                                &self.scratch.i8_b,
                                has_bias.then_some(self.scratch.i32_bias.as_slice()),
                                &pop.multipliers,
                                batches,
                                in_c,
                                out_c,
                                in0_t.primary_quant().zero_point,
                                w_t.primary_quant().zero_point,
                                out_t.primary_quant().zero_point,
                                act_min,
                                act_max,
                                &mut self.scratch.i8_out,
                            );
                            for (s, d) in self
                                .scratch
                                .i8_out
                                .iter()
                                .zip(self.arena[out_idx].iter_mut())
                            {
                                *d = *s as u8;
                            }
                        }
                        DType::F32 => {
                            fill_f32_from_bytes(&self.arena[in0_idx], &mut self.scratch.f32_a);
                            fill_f32_from_bytes(&self.arena[w_idx], &mut self.scratch.f32_b);
                            let has_bias = if let Some(bi) = b_idx {
                                fill_f32_from_bytes(&self.arena[bi], &mut self.scratch.f32_bias);
                                true
                            } else {
                                false
                            };
                            let (fmin, fmax) = act.f32_bounds();
                            self.scratch.f32_out.resize(batches * out_c, 0.0);
                            fully_connected_f32(
                                &self.scratch.f32_a,
                                &self.scratch.f32_b,
                                has_bias.then_some(self.scratch.f32_bias.as_slice()),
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
                BuiltinOp::Add => {
                    let in1_idx = pop.op.inputs[1] as usize;
                    match in0_t.dtype {
                        DType::I8 => {
                            fill_i8_from_bytes(&self.arena[in0_idx], &mut self.scratch.i8_a);
                            fill_i8_from_bytes(&self.arena[in1_idx], &mut self.scratch.i8_b);
                            self.scratch.i8_out.resize(self.scratch.i8_a.len(), 0);
                            let ap = pop
                                .add_params
                                .ok_or(MlError::InvalidFormat("missing add quant params"))?;
                            add_i8(
                                &self.scratch.i8_a,
                                &self.scratch.i8_b,
                                &ap,
                                &mut self.scratch.i8_out,
                            );
                            for (s, d) in self
                                .scratch
                                .i8_out
                                .iter()
                                .zip(self.arena[out_idx].iter_mut())
                            {
                                *d = *s as u8;
                            }
                        }
                        DType::F32 => {
                            fill_f32_from_bytes(&self.arena[in0_idx], &mut self.scratch.f32_a);
                            fill_f32_from_bytes(&self.arena[in1_idx], &mut self.scratch.f32_b);
                            let act = match pop.op.options {
                                OpOptions::ActivationOnly(a) => a,
                                _ => FusedActivation::None,
                            };
                            let (fmin, fmax) = act.f32_bounds();
                            self.scratch.f32_out.resize(self.scratch.f32_a.len(), 0.0);
                            add_f32(
                                &self.scratch.f32_a,
                                &self.scratch.f32_b,
                                fmin,
                                fmax,
                                &mut self.scratch.f32_out,
                            );
                            write_f32_slice_into_bytes(
                                &self.scratch.f32_out,
                                &mut self.arena[out_idx],
                            );
                        }
                        _ => return Err(MlError::UnsupportedOp("add dtype")),
                    }
                }
                BuiltinOp::Relu | BuiltinOp::Relu6 => match in0_t.dtype {
                    DType::I8 => {
                        fill_i8_from_bytes(&self.arena[in0_idx], &mut self.scratch.i8_a);
                        let q = in0_t.primary_quant();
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
                        for (s, d) in self
                            .scratch
                            .i8_out
                            .iter()
                            .zip(self.arena[out_idx].iter_mut())
                        {
                            *d = *s as u8;
                        }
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
                BuiltinOp::Logistic => {
                    if in0_t.dtype == DType::F32 {
                        fill_f32_from_bytes(&self.arena[in0_idx], &mut self.scratch.f32_a);
                        self.scratch.f32_out.clear();
                        for &v in &self.scratch.f32_a {
                            self.scratch.f32_out.push(sigmoid_f32(v));
                        }
                        write_f32_slice_into_bytes(&self.scratch.f32_out, &mut self.arena[out_idx]);
                    } else {
                        return Err(MlError::UnsupportedOp("logistic dtype"));
                    }
                }
                BuiltinOp::Softmax => {
                    let classes = out_t.shape.last().copied().unwrap_or(1);
                    match in0_t.dtype {
                        DType::I8 => {
                            fill_i8_from_bytes(&self.arena[in0_idx], &mut self.scratch.i8_a);
                            self.scratch.i8_out.resize(self.scratch.i8_a.len(), 0);
                            softmax_i8(
                                &self.scratch.i8_a,
                                in0_t.primary_quant().scale,
                                classes,
                                &mut self.scratch.i8_out,
                            );
                            for (s, d) in self
                                .scratch
                                .i8_out
                                .iter()
                                .zip(self.arena[out_idx].iter_mut())
                            {
                                *d = *s as u8;
                            }
                        }
                        DType::F32 => {
                            fill_f32_from_bytes(&self.arena[in0_idx], &mut self.scratch.f32_a);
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
                BuiltinOp::Reshape => {
                    self.scratch.u8_tmp.clear();
                    self.scratch.u8_tmp.extend_from_slice(&self.arena[in0_idx]);
                    let copy_len = self.scratch.u8_tmp.len().min(self.arena[out_idx].len());
                    self.arena[out_idx][..copy_len]
                        .copy_from_slice(&self.scratch.u8_tmp[..copy_len]);
                }
                BuiltinOp::Quantize => {
                    fill_f32_from_bytes(&self.arena[in0_idx], &mut self.scratch.f32_a);
                    let qo = out_t.primary_quant();
                    for (&v, d) in self
                        .scratch
                        .f32_a
                        .iter()
                        .zip(self.arena[out_idx].iter_mut())
                    {
                        *d = qo.quantize_i8(v) as u8;
                    }
                }
                BuiltinOp::Dequantize => {
                    let qi = in0_t.primary_quant();
                    self.scratch.f32_out.clear();
                    for &b in &self.arena[in0_idx] {
                        self.scratch.f32_out.push(qi.dequantize_i8(b as i8));
                    }
                    write_f32_slice_into_bytes(&self.scratch.f32_out, &mut self.arena[out_idx]);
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
                BuiltinOp::FullyConnected => 9,
                BuiltinOp::Logistic => 14,
                BuiltinOp::MaxPool2d => 17,
                BuiltinOp::Relu => 19,
                BuiltinOp::Relu6 => 21,
                BuiltinOp::Reshape => 22,
                BuiltinOp::Softmax => 25,
                BuiltinOp::Custom => 32,
                BuiltinOp::Dequantize => 108,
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
                OpOptions::Pool2d { .. } => 4u8,
                OpOptions::Softmax { .. } => 9u8,
                OpOptions::ActivationOnly(_) => 15u8,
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
            OpOptions::None => 0,
        }
    }
}
