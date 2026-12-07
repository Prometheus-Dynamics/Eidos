//! Pluggable `InferenceBackend` trait, tensor descriptors, and Lemnos `npu/1`
//! EdgeTPU delegate hooks.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::quant::QuantParams;

/// Supported tensor element types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DType {
    F32,
    I8,
    U8,
    I32,
    I64,
}

impl DType {
    #[inline]
    pub const fn byte_size(self) -> usize {
        match self {
            Self::F32 | Self::I32 => 4,
            Self::I8 | Self::U8 => 1,
            Self::I64 => 8,
        }
    }
}

/// Target inference accelerator selection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AcceleratorKind {
    #[default]
    Auto,
    Cpu,
    Npu,
}

impl AcceleratorKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Cpu => "cpu",
            Self::Npu => "npu",
        }
    }
}

/// Tensor metadata exposed by an [`InferenceBackend`].
#[derive(Clone, Debug, PartialEq)]
pub struct TensorSpec {
    pub name: String,
    pub shape: Vec<usize>,
    pub dtype: DType,
    pub quant: QuantParams,
}

impl TensorSpec {
    pub fn elem_count(&self) -> usize {
        self.shape.iter().copied().product::<usize>().max(1)
    }

    pub fn byte_len(&self) -> usize {
        self.elem_count().saturating_mul(self.dtype.byte_size())
    }
}

/// Errors returned by model parsing, delegate handoff, or inference execution.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MlError {
    InvalidFormat(&'static str),
    UnsupportedOp(&'static str),
    ShapeMismatch(&'static str),
    IndexOutOfBounds(&'static str),
    NpuUnavailable(&'static str),
    Io(String),
}

impl fmt::Display for MlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFormat(msg) => write!(f, "invalid ML model format: {msg}"),
            Self::UnsupportedOp(msg) => write!(f, "unsupported ML operator: {msg}"),
            Self::ShapeMismatch(msg) => write!(f, "tensor shape mismatch: {msg}"),
            Self::IndexOutOfBounds(msg) => write!(f, "tensor index out of bounds: {msg}"),
            Self::NpuUnavailable(msg) => write!(f, "NPU delegate unavailable: {msg}"),
            Self::Io(msg) => write!(f, "ML I/O error: {msg}"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for MlError {}

/// Extracted `edgetpu-custom-op` delegate payload from an EdgeTPU-compiled
/// `.tflite` model, ready to be submitted directly to Lemnos `npu/1`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EdgeTpuDelegatePayload {
    pub subgraph_index: usize,
    pub op_index: usize,
    pub input_tensors: Vec<usize>,
    pub output_tensors: Vec<usize>,
    /// Raw custom_options FlexBuffer / compiled EdgeTPU executable payload bytes.
    pub executable_bytes: Vec<u8>,
}

/// Pluggable delegate trait for hardware NPUs (Coral EdgeTPU via Lemnos `npu/1`,
/// Rockchip RKNPU, etc.).
pub trait NpuDelegate: Send {
    fn name(&self) -> &str;
    fn device_path(&self) -> &str;
    fn invoke(
        &mut self,
        payload: &EdgeTpuDelegatePayload,
        inputs: &[&[u8]],
        outputs: &mut [&mut [u8]],
    ) -> Result<(), MlError>;
}

/// Pluggable inference engine interface shared across MCU INT8 models, Linux
/// CPU/NEON TFLite execution, and NPU delegates.
pub trait InferenceBackend: Send {
    fn name(&self) -> &str;
    fn active_accelerator(&self) -> AcceleratorKind;
    fn inputs(&self) -> &[TensorSpec];
    fn outputs(&self) -> &[TensorSpec];
    fn input_bytes_mut(&mut self, index: usize) -> Result<&mut [u8], MlError>;
    fn run(&mut self) -> Result<(), MlError>;
    fn output_bytes(&self, index: usize) -> Result<&[u8], MlError>;
}
