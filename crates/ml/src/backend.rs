//! Pluggable `InferenceBackend` trait, tensor descriptors, and the [`NpuDelegate`] hook an
//! accelerator plugs into. The delegates themselves live with their transports (the Lemnos
//! `npu/1` one is `eidos-daedalus`'s `lemnos-npu` feature), so this crate depends on none.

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
    /// The device is up but can't take this model as configured: what it needs against what it
    /// has (a run does not retry this, unlike [`MlError::Io`]).
    NpuRefused(String),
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
            Self::NpuRefused(msg) => write!(f, "NPU refused the model: {msg}"),
            Self::Io(msg) => write!(f, "ML I/O error: {msg}"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for MlError {}

/// Extracted `edgetpu-custom-op` delegate payload from an EdgeTPU-compiled
/// `.tflite` model. The bytes are the op's raw `custom_options` (a FlexBuffers map
/// holding the compiled DarwiNN package); a delegate converts them into whatever its
/// device loads (Lemnos `npu/1` takes them framed as an `LTPU` program).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EdgeTpuDelegatePayload {
    pub subgraph_index: usize,
    pub op_index: usize,
    pub input_tensors: Vec<usize>,
    pub output_tensors: Vec<usize>,
    /// Raw custom_options FlexBuffer / compiled EdgeTPU executable payload bytes.
    pub executable_bytes: Vec<u8>,
}

/// Per-stage nanosecond breakdown reported by an [`NpuDelegate`] for its most
/// recent [`NpuDelegate::invoke`] call.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NpuInvokeTiming {
    /// Host-to-device input copy / DMA transfer time in nanoseconds.
    pub h2d_ns: u64,
    /// Pure accelerator execution time in nanoseconds.
    pub invoke_ns: u64,
    /// Device-to-host output readback / DMA transfer time in nanoseconds.
    pub d2h_ns: u64,
}

/// Most tensors one accelerator op may take each way: the interpreter lends them to
/// [`NpuDelegate::invoke`] from a fixed array of this many, with no allocation per run.
/// Lemnos `npu/1` on the Coral attaches at most 32 slots per program.
pub const NPU_MAX_SLOTS: usize = 32;

/// Pluggable delegate trait for hardware NPUs (Coral EdgeTPU, Rockchip RKNPU, etc.).
///
/// `invoke` gets the op's input and output tensors in place, in the op's order: `inputs[k]` is
/// the interpreter's own tensor and `outputs[k]` the tensor the result goes to, each exactly the
/// tensor's length. A delegate copies them to and from its device once, with no staging copy in
/// the interpreter.
pub trait NpuDelegate: Send {
    fn name(&self) -> &str;
    fn device_path(&self) -> &str;
    fn invoke(
        &mut self,
        payload: &EdgeTpuDelegatePayload,
        inputs: &[&[u8]],
        outputs: &mut [&mut [u8]],
    ) -> Result<(), MlError>;

    /// Per-stage H2D / invoke / D2H timings from the most recent `invoke` call.
    fn last_timing(&self) -> NpuInvokeTiming {
        NpuInvokeTiming::default()
    }
}

/// Linux USB discovery status for Google Coral USB Accelerator devices.
#[cfg(feature = "std")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CoralUsbStatus {
    /// No Coral USB device (`1a6e:089a` or `18d1:9302`) found in sysfs.
    NotFound,
    /// Uninitialized DFU bootloader (`1a6e:089a`, Global Unichip Corp.) awaiting
    /// Lemnos `coral-loader` firmware upload.
    DfuBootloader { sysfs_path: String },
    /// Firmware-loaded Coral EdgeTPU (`18d1:9302`, Google Inc.) ready for
    /// Lemnos `coral-edgetpu` (`npu/1`) or DarwiNN bulk runtime.
    Ready { sysfs_path: String },
}

/// Scans `/sys/bus/usb/devices` on Linux for a Google Coral USB Accelerator
/// (`1a6e:089a` DFU stage-1 or `18d1:9302` runtime stage-2) with zero external
/// dependencies.
#[cfg(feature = "std")]
pub fn detect_coral_usb() -> CoralUsbStatus {
    let Ok(entries) = std::fs::read_dir("/sys/bus/usb/devices") else {
        return CoralUsbStatus::NotFound;
    };
    let mut dfu_match: Option<String> = None;
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(vid) = std::fs::read_to_string(path.join("idVendor")) else {
            continue;
        };
        let Ok(pid) = std::fs::read_to_string(path.join("idProduct")) else {
            continue;
        };
        let vid = vid.trim().to_ascii_lowercase();
        let pid = pid.trim().to_ascii_lowercase();
        if vid == "18d1" && pid == "9302" {
            return CoralUsbStatus::Ready {
                sysfs_path: path.to_string_lossy().into_owned(),
            };
        }
        if vid == "1a6e" && pid == "089a" && dfu_match.is_none() {
            dfu_match = Some(path.to_string_lossy().into_owned());
        }
    }
    match dfu_match {
        Some(sysfs_path) => CoralUsbStatus::DfuBootloader { sysfs_path },
        None => CoralUsbStatus::NotFound,
    }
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
