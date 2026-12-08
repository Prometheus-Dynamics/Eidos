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

    /// Per-stage H2D / invoke / D2H timings from the most recent `invoke` call.
    fn last_timing(&self) -> NpuInvokeTiming {
        NpuInvokeTiming::default()
    }
}

// ---------------------------------------------------------------------------
// Lemnos `npu/1` Contract Mirror (`contracts/npu/src/lib.rs`)
// ---------------------------------------------------------------------------

/// Hardware limits reported by Lemnos `npu/1` `Npu::info`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LemnosNpuInfo {
    pub max_program_bytes: u32,
    pub max_programs: u16,
    pub max_attached: u16,
}

/// Completion outcome written to the result buffer by Lemnos `npu/1` (`RunStatus`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum LemnosRunStatus {
    #[default]
    Done = 0,
    Refused = 1,
    Failed = 2,
}

/// Run submission descriptor posted on the Lemnos `npu/1` job stream (`RunJob`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LemnosRunJob {
    pub identity: u64,
    pub program: u32,
    pub result: u32,
}

/// Cumulative counters returned by Lemnos `npu/1` `Npu::counters`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LemnosNpuCounters {
    pub jobs: u64,
    pub errors: u64,
}

/// Transport bridge for Lemnos `npu/1` (`contracts/npu/src/lib.rs`).
///
/// A host runtime (e.g. HeliOS / Lemnos client) implements this trait over the
/// `npu/1` control socket + shared job stream, and wraps it in
/// [`LemnosNpuDelegate`] to hand off compiled `edgetpu-custom-op` programs
/// directly from [`crate::TfliteInterpreter`].
pub trait LemnosNpuTransport: Send {
    fn device_path(&self) -> &str;
    fn info(&mut self) -> Result<LemnosNpuInfo, MlError>;
    /// Loads compiled program bytes onto the chip (`Npu::load`), returning the
    /// opaque program handle.
    fn load(&mut self, program_bytes: &[u8]) -> Result<u32, MlError>;
    /// Unloads a previously loaded program and detaches its slots (`Npu::unload`).
    fn unload(&mut self, program: u32) -> Result<(), MlError>;
    /// Attaches a stream buffer of `bytes` as `slot` of `program` (`Npu::attach`),
    /// returning the stream buffer id.
    fn attach(&mut self, program: u32, slot: u16, bytes: u32) -> Result<u32, MlError>;
    /// Copies host input bytes into an attached input slot buffer (H2D).
    fn write_slot(&mut self, program: u32, slot: u16, data: &[u8]) -> Result<(), MlError>;
    /// Submits a `RunJob` on the job stream and waits for completion.
    fn submit_and_wait(&mut self, job: LemnosRunJob) -> Result<LemnosRunStatus, MlError>;
    /// Reads completed output bytes from an attached output slot buffer (D2H).
    fn read_slot(&mut self, program: u32, slot: u16, out: &mut [u8]) -> Result<(), MlError>;
    /// Returns cumulative driver counters (`Npu::counters`).
    fn counters(&mut self) -> Result<LemnosNpuCounters, MlError>;
}

/// [`NpuDelegate`] adapter backed by a [`LemnosNpuTransport`] (`npu/1`).
///
/// Lazily calls `load` + `attach` once per distinct `(subgraph_index, op_index)`
/// payload, caches the program handle and slot bindings across frames, and
/// records separate `h2d_ns` / `invoke_ns` / `d2h_ns` timings on every run.
pub struct LemnosNpuDelegate<T: LemnosNpuTransport> {
    transport: T,
    loaded: Option<(usize, usize, u32)>,
    next_identity: u64,
    last_timing: NpuInvokeTiming,
}

impl<T: LemnosNpuTransport> LemnosNpuDelegate<T> {
    pub fn new(transport: T) -> Self {
        Self {
            transport,
            loaded: None,
            next_identity: 1,
            last_timing: NpuInvokeTiming::default(),
        }
    }

    pub fn transport(&self) -> &T {
        &self.transport
    }

    pub fn transport_mut(&mut self) -> &mut T {
        &mut self.transport
    }
}

impl<T: LemnosNpuTransport> Drop for LemnosNpuDelegate<T> {
    fn drop(&mut self) {
        if let Some((_, _, prog)) = self.loaded.take() {
            let _ = self.transport.unload(prog);
        }
    }
}

impl<T: LemnosNpuTransport> NpuDelegate for LemnosNpuDelegate<T> {
    fn name(&self) -> &str {
        "lemnos-npu-v1"
    }

    fn device_path(&self) -> &str {
        self.transport.device_path()
    }

    fn invoke(
        &mut self,
        payload: &EdgeTpuDelegatePayload,
        inputs: &[&[u8]],
        outputs: &mut [&mut [u8]],
    ) -> Result<(), MlError> {
        let key = (payload.subgraph_index, payload.op_index);
        let program = match self.loaded {
            Some((sg, op, prog)) if (sg, op) == key => prog,
            old => {
                if let Some((_, _, prev_prog)) = old {
                    let _ = self.transport.unload(prev_prog);
                }
                let info = self.transport.info()?;
                let total_slots = inputs.len() + outputs.len();
                if info.max_program_bytes > 0
                    && payload.executable_bytes.len() > info.max_program_bytes as usize
                {
                    return Err(MlError::InvalidFormat(
                        "edgetpu program exceeds npu/1 max_program_bytes",
                    ));
                }
                if info.max_attached > 0 && total_slots > usize::from(info.max_attached) {
                    return Err(MlError::InvalidFormat(
                        "edgetpu tensor count exceeds npu/1 max_attached",
                    ));
                }
                let prog = self.transport.load(&payload.executable_bytes)?;
                for (i, inp) in inputs.iter().enumerate() {
                    self.transport.attach(prog, i as u16, inp.len() as u32)?;
                }
                let out_base = inputs.len();
                for (i, out) in outputs.iter().enumerate() {
                    self.transport
                        .attach(prog, (out_base + i) as u16, out.len() as u32)?;
                }
                self.loaded = Some((key.0, key.1, prog));
                prog
            }
        };

        #[cfg(feature = "std")]
        let t_h2d = std::time::Instant::now();
        for (i, inp) in inputs.iter().enumerate() {
            self.transport.write_slot(program, i as u16, inp)?;
        }
        #[cfg(feature = "std")]
        let h2d_ns = t_h2d.elapsed().as_nanos() as u64;
        #[cfg(not(feature = "std"))]
        let h2d_ns = 0u64;

        let identity = self.next_identity;
        self.next_identity = self.next_identity.wrapping_add(1);
        #[cfg(feature = "std")]
        let t_inv = std::time::Instant::now();
        let status = self.transport.submit_and_wait(LemnosRunJob {
            identity,
            program,
            result: 0,
        })?;
        #[cfg(feature = "std")]
        let invoke_ns = t_inv.elapsed().as_nanos() as u64;
        #[cfg(not(feature = "std"))]
        let invoke_ns = 0u64;

        match status {
            LemnosRunStatus::Done => {}
            LemnosRunStatus::Refused => {
                return Err(MlError::NpuUnavailable("npu/1 run refused"));
            }
            LemnosRunStatus::Failed => {
                return Err(MlError::NpuUnavailable("npu/1 run failed on chip"));
            }
        }

        #[cfg(feature = "std")]
        let t_d2h = std::time::Instant::now();
        let out_base = inputs.len();
        for (i, out) in outputs.iter_mut().enumerate() {
            self.transport
                .read_slot(program, (out_base + i) as u16, out)?;
        }
        #[cfg(feature = "std")]
        let d2h_ns = t_d2h.elapsed().as_nanos() as u64;
        #[cfg(not(feature = "std"))]
        let d2h_ns = 0u64;

        self.last_timing = NpuInvokeTiming {
            h2d_ns,
            invoke_ns,
            d2h_ns,
        };
        Ok(())
    }

    fn last_timing(&self) -> NpuInvokeTiming {
        self.last_timing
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
