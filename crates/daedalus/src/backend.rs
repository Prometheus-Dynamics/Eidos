//! The compute backend a node runs on.
//!
//! A node whose work could run on a GPU takes a [`ComputeBackend`] in its
//! config (`dense.map`'s `backend`). The GPU layer is deferred on this line
//! (it lives on the `dev` branch at 66b14d66): this build has no GPU
//! backend, so every value runs the node's CPU path (scalar, or the vector
//! backends the build has). [`ComputeBackend::Gpu`] runs the CPU path and
//! says so in the node's status ([`BackendStatus::CpuNoGpuBuild`]); it never
//! fails over it.

use daedalus::prelude::WireForm;
use daedalus_types::{
    Code, Error as TypeError, FromLiteral, Literal, TypeExpr, TypeKey, Typed, Variant,
};
use serde::{Deserialize, Serialize};

/// Where a node runs (`eidos:compute_backend`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, WireForm, Serialize, Deserialize)]
pub enum ComputeBackend {
    /// The default: the CPU in this build (no GPU layer).
    #[default]
    #[serde(rename = "auto")]
    Auto,
    /// The CPU path (scalar, or the vector backends the build has).
    #[serde(rename = "cpu")]
    Cpu,
    /// The GPU path. Inactive on next until the GPU layer is re-ported
    /// (TODO.md E1): it parses, and runs the CPU path, logged once.
    #[serde(rename = "gpu")]
    Gpu,
}

impl ComputeBackend {
    /// Ordered list of supported compute backends (`one_of:...`) for `PortRule::policy`.
    pub const CHOICES_POLICY: &'static str = "one_of:auto,cpu,gpu";
}

impl Typed for ComputeBackend {
    const KEY: TypeKey = TypeKey::new("eidos:compute_backend");
    const EXPR: TypeExpr = TypeExpr::Enum(&[
        Variant {
            name: "auto",
            payload: None,
        },
        Variant {
            name: "cpu",
            payload: None,
        },
        Variant {
            name: "gpu",
            payload: None,
        },
    ]);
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
        match name.to_ascii_lowercase().as_str() {
            "auto" => Ok(Self::Auto),
            "cpu" => Ok(Self::Cpu),
            "gpu" => Ok(Self::Gpu),
            _ => Err(TypeError::new(
                Code::InvalidLiteral,
                "unknown ComputeBackend variant (expected auto, cpu, or gpu)",
            )),
        }
    }
}

/// Where a node configured with a [`ComputeBackend`] did run, for its
/// status output.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BackendStatus {
    /// The CPU, as configured.
    #[default]
    Cpu,
    /// The CPU although the GPU was asked for: the build has no GPU backend.
    CpuNoGpuBuild,
}

impl BackendStatus {
    /// `cpu` or `cpu_no_gpu_build`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Cpu => "cpu",
            Self::CpuNoGpuBuild => "cpu_no_gpu_build",
        }
    }
}

/// Where a node configured with `backend` runs: the CPU, with the reason
/// when the GPU was asked for. Logs that fallback once per process.
pub fn resolve_backend(backend: ComputeBackend) -> BackendStatus {
    match backend {
        ComputeBackend::Cpu | ComputeBackend::Auto => BackendStatus::Cpu,
        ComputeBackend::Gpu => {
            warn_once(
                "eidos: GPU backend asked for, but this build has none (the GPU layer is deferred): running on the CPU",
            );
            BackendStatus::CpuNoGpuBuild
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
