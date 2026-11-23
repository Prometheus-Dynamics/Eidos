//! The compute backend a node runs on.
//!
//! The GPU kernels are compiled only with a GPU cargo feature (`gpu`: wgpu, so
//! Vulkan, Metal or DX12), as NEON, x86 and RVV are, and a node that has them
//! takes a [`ComputeBackend`] in its config. The default is
//! [`ComputeBackend::Auto`]: the node measures. Without the feature, without a
//! device on the engine (its `EngineConfig::gpu` is off, or the machine has no
//! adapter) or on a software adapter it runs the CPU path; otherwise it runs
//! its real kernels on both backends once per device (`gpu::probe`, with the `gpu` feature)
//! and takes the GPU if that holds the CPU's keyframe rate at less of the
//! vision core, and falls back to the CPU if the GPU later stops doing so
//! ([`BackendStatus::CpuFallback`]), measuring it again after a capped
//! backoff (a node's explicit auto-off policy keeps it off). A GPU part that
//! fails is never given up: the CPU serves and the part is tried again after
//! a backoff capped at 8 s ([`BackendStatus::CpuGpuFault`]); `cpu` is the
//! manual off. The measurement does not see the tick
//! tail: a consumer that needs the tail proven keeps the engine's GPU off, or
//! sets [`ComputeBackend::Cpu`], until its own A/B passes. A node with no probe
//! (`gpu.invert`) takes the CPU under `Auto`.
//!
//! [`ComputeBackend::Cpu`] and [`ComputeBackend::Gpu`] are explicit overrides.
//! A node asked for `Gpu` runs its CPU path when the build has no GPU backend
//! or the engine has no GPU device, and says so in its status
//! ([`BackendStatus`]); it never fails over it. The GPU path runs on the
//! engine's own wgpu device, shared by every GPU node of the graph.
//!
//! The GPU backend of this build is named by [`gpu_backend_name`]: `wgpu`
//! with the `gpu` feature, `none` without. A second GPU backend (CUDA) would
//! be a feature of its own beside `gpu`, picked by the same config value.

use daedalus::prelude::Type;
use daedalus_types::{Code, Error as TypeError, FromLiteral, Literal};
use serde::{Deserialize, Serialize};

/// Where a node with GPU kernels runs (`eidos:compute_backend`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Type, Serialize, Deserialize)]
#[type_key("eidos:compute_backend")]
pub enum ComputeBackend {
    /// Measured on the device (see the module docs). The default.
    #[default]
    #[serde(rename = "auto")]
    Auto,
    /// The CPU path (scalar, or the vector backends the build has).
    #[serde(rename = "cpu")]
    Cpu,
    /// The GPU path of the build's GPU backend, the CPU path without one.
    #[serde(rename = "gpu")]
    Gpu,
}

impl FromLiteral for ComputeBackend {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let name = match value {
            Literal::Str(s) => *s,
            Literal::Enum(s, None) => *s,
            _ => {
                return Err(TypeError::new(
                    Code::InvalidLiteral,
                    "expected \"auto\", \"cpu\", or \"gpu\" for ComputeBackend",
                ));
            }
        };
        match name {
            "auto" | "Auto" => Ok(Self::Auto),
            "cpu" | "Cpu" => Ok(Self::Cpu),
            "gpu" | "Gpu" => Ok(Self::Gpu),
            _ => Err(TypeError::new(
                Code::InvalidLiteral,
                "unknown ComputeBackend variant (expected auto, cpu, or gpu)",
            )),
        }
    }
}

/// Where a node with GPU kernels did run, for its status output.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BackendStatus {
    /// The CPU, as configured.
    #[default]
    Cpu,
    /// The GPU, as configured.
    Gpu,
    /// The CPU although the GPU was asked for: the build has no GPU backend.
    CpuNoGpuBuild,
    /// The CPU although the GPU was asked for: the engine has no wgpu device
    /// (its GPU is off, or there is no adapter).
    CpuNoAdapter,
    /// The CPU under [`ComputeBackend::Auto`]: the measurement chose it, or
    /// the adapter is a software one.
    CpuMeasured,
    /// The CPU under [`ComputeBackend::Auto`] after the GPU fell behind what
    /// its measurement promised: the sweep at once, the volume from the next
    /// submap on.
    CpuFallback,
    /// The CPU while a GPU part failed: tried again after a capped backoff,
    /// the GPU again once it works.
    CpuGpuFault,
}

impl BackendStatus {
    /// `cpu`, `gpu`, `cpu_no_gpu_build`, `cpu_no_adapter`, `cpu_measured`,
    /// `cpu_fallback` or `cpu_gpu_fault`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Cpu => "cpu",
            Self::Gpu => "gpu",
            Self::CpuNoGpuBuild => "cpu_no_gpu_build",
            Self::CpuNoAdapter => "cpu_no_adapter",
            Self::CpuMeasured => "cpu_measured",
            Self::CpuFallback => "cpu_fallback",
            Self::CpuGpuFault => "cpu_gpu_fault",
        }
    }

    /// Whether the GPU path runs.
    pub fn is_gpu(self) -> bool {
        self == Self::Gpu
    }
}

/// The GPU backend this build has: `wgpu` (the `gpu` feature) or `none`.
pub fn gpu_backend_name() -> &'static str {
    if cfg!(feature = "gpu") {
        "wgpu"
    } else {
        "none"
    }
}

/// Where a node configured with `backend` runs: the GPU when it is asked for
/// and `has_device` (the engine has a wgpu device: `EngineConfig::gpu` set,
/// and an adapter), else the CPU with the reason. Logs the fallback once per
/// process.
pub fn resolve_backend(backend: ComputeBackend, has_device: bool) -> BackendStatus {
    match backend {
        ComputeBackend::Cpu => BackendStatus::Cpu,
        // Quietly: nothing asked for the GPU. The node measures when it has
        // a device.
        ComputeBackend::Auto if has_device && cfg!(feature = "gpu") => BackendStatus::Gpu,
        ComputeBackend::Auto => BackendStatus::Cpu,
        ComputeBackend::Gpu if !cfg!(feature = "gpu") => {
            warn_once(
                "eidos: GPU backend asked for, but this build has none (feature `gpu`): running on the CPU",
            );
            BackendStatus::CpuNoGpuBuild
        }
        ComputeBackend::Gpu if has_device => BackendStatus::Gpu,
        ComputeBackend::Gpu => {
            warn_once(
                "eidos: GPU backend asked for, but the engine has no wgpu device (EngineConfig gpu off, or no adapter): running on the CPU",
            );
            BackendStatus::CpuNoAdapter
        }
    }
}

/// Logs `message` the first time a fallback happens in this process.
fn warn_once(message: &str) {
    static WARNED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if !WARNED.swap(true, std::sync::atomic::Ordering::Relaxed) {
        tracing_warn(message);
    }
}

#[allow(clippy::print_stderr)]
fn tracing_warn(message: &str) {
    // eidos-daedalus has no logging dependency of its own: the line goes to
    // stderr once, and the node's status carries it on every tick.
    eprintln!("{message}");
}
