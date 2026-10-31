//! The compute backend a node runs on, chosen by the graph's author.
//!
//! GPU work is an explicit backend, as NEON, x86 and RVV are: the GPU
//! kernels are compiled only with a GPU cargo feature (`gpu`: wgpu, so
//! Vulkan, Metal or DX12), and a node that has them takes a
//! [`ComputeBackend`] in its config. The default is [`ComputeBackend::Cpu`].
//! Nothing chooses for the consumer: no planner cost model, no heuristics.
//!
//! A node asked for [`ComputeBackend::Gpu`] runs its CPU path when the build
//! has no GPU backend or the engine has no GPU device (its `EngineConfig::gpu`
//! is off, or the machine has no adapter), and says so in its status
//! ([`BackendStatus`]); it never fails over it. The GPU path runs on the
//! engine's own wgpu device, shared by every GPU node of the graph.
//!
//! The GPU backend of this build is named by [`gpu_backend_name`]: `wgpu`
//! with the `gpu` feature, `none` without. A second GPU backend (CUDA) would
//! be a feature of its own beside `gpu`, picked by the same config value.

use daedalus::DaedalusToValue;
use serde::{Deserialize, Serialize};

/// Where a node with GPU kernels runs (`eidos:compute_backend`).
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    Hash,
    daedalus::DaedalusTypeExpr,
    DaedalusToValue,
    Serialize,
    Deserialize,
)]
#[daedalus(type_key = "eidos:compute_backend")]
pub enum ComputeBackend {
    /// The CPU path (scalar, or the vector backends the build has). The
    /// default.
    #[default]
    #[serde(rename = "cpu")]
    Cpu,
    /// The GPU path of the build's GPU backend, the CPU path without one.
    #[serde(rename = "gpu")]
    Gpu,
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
}

impl BackendStatus {
    /// `cpu`, `gpu`, `cpu_no_gpu_build` or `cpu_no_adapter`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Cpu => "cpu",
            Self::Gpu => "gpu",
            Self::CpuNoGpuBuild => "cpu_no_gpu_build",
            Self::CpuNoAdapter => "cpu_no_adapter",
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
