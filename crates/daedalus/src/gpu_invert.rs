//! `gpu.invert`: the grey frame inverted (255 - p), on the CPU or the GPU.
//!
//! The smallest node with a GPU path, kept as the pattern the heavy nodes
//! follow and as the probe of a GPU's upload, dispatch and readback: the
//! config's `backend` picks the path (CPU by default). The GPU path runs on
//! the engine's wgpu device (`EngineConfig::gpu`); asked for the GPU without
//! one, the node runs on the CPU and its `backend` output says why (see
//! [`crate::backend`]).
//!
//! On the GPU the node never waits: a tick uploads its frame and submits the
//! invert, and the result comes out on a later tick, once the GPU is done
//! (`image` is `None` until then). A frame that arrives while the last one
//! is still on the GPU is skipped. On the CPU every tick has its image.

use std::sync::Arc;

use daedalus::macros::node;
use daedalus::runtime::{ExecutionContext, NodeError};
use daedalus::{DaedalusToValue, NodeConfig};
use eidos_core::FrameLease;
use eidos_frame::BorrowedLuma;

use crate::backend::{BackendStatus, ComputeBackend, resolve_backend};
use crate::support::{node_error, wait_complete};
use crate::types::Bytes;

/// Settings of `gpu.invert`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, NodeConfig, DaedalusToValue)]
pub struct InvertConfig {
    #[port(
        default = "cpu",
        description = "Where the node runs: cpu, or gpu (the CPU when the build or the machine has no GPU; the backend output says which).",
        label = "Compute backend",
        group = "Backend",
        advanced = false
    )]
    pub backend: ComputeBackend,
}

impl Default for InvertConfig {
    fn default() -> Self {
        Self {
            backend: ComputeBackend::Cpu,
        }
    }
}

/// `gpu.invert`'s state: the device and the GPU kernel with its buffers once
/// used, the backoff of a failed GPU, and the output buffer.
#[derive(Default)]
pub struct InvertState {
    /// The engine's device, looked up on the first GPU tick (`None` inside:
    /// the context has no GPU).
    #[cfg(feature = "gpu")]
    device: Option<Option<crate::gpu::GpuDevice>>,
    #[cfg(feature = "gpu")]
    gpu: Option<crate::gpu::GpuInvert>,
    #[cfg(feature = "gpu")]
    in_flight: bool,
    /// A failed GPU (kernel, submit or readback): the CPU serves, and the
    /// GPU is tried again after the backoff.
    #[cfg(feature = "gpu")]
    retry: crate::retry::Retry,
    /// GPU tries (a kernel made or a frame submitted), and the failures
    /// still to inject (tests).
    #[cfg(feature = "gpu")]
    tries: u64,
    #[cfg(feature = "gpu")]
    inject: u32,
    tight: Vec<u8>,
}

#[cfg(feature = "gpu")]
impl InvertState {
    /// Test hook: the device a tick without a graph runs on (a graph's comes
    /// from its context, once).
    #[doc(hidden)]
    pub fn set_device(&mut self, device: crate::gpu::GpuDevice) {
        self.device = Some(Some(device));
    }

    /// Test hook: the next `failures` GPU tries fail (as a lost device
    /// would), the ones after succeed.
    #[doc(hidden)]
    pub fn inject_gpu_faults(&mut self, failures: u32) {
        self.inject = failures;
    }

    /// GPU tries so far (kernels made, frames submitted), injected failures
    /// included.
    #[doc(hidden)]
    pub fn gpu_tries(&self) -> u64 {
        self.tries
    }
}

/// Counts a GPU try; fails while failures are left to inject.
#[cfg(feature = "gpu")]
fn try_gpu(tries: &mut u64, inject: &mut u32) -> Result<(), String> {
    *tries += 1;
    if *inject > 0 {
        *inject -= 1;
        return Err("injected GPU fault".into());
    }
    Ok(())
}

/// The grey frame inverted, as tight bytes (`width * height`), and the
/// backend the tick ran on (`cpu`, `gpu`, `cpu_no_gpu_build`,
/// `cpu_no_adapter`, `cpu_gpu_fault`). A GPU that fails is never given up:
/// the tick's image comes from the CPU and the GPU is tried again after a
/// backoff capped at 8 s; `backend = cpu` is the manual off.
#[node(
    id = "gpu.invert",
    summary = "The grey frame inverted (255 - p), on the CPU or the GPU (config backend); the GPU result comes a tick or more later",
    inputs("frame", config = InvertConfig),
    outputs("image", "backend"),
    state(InvertState),
    device_from = "backend"
)]
pub fn gpu_invert(
    ctx: &ExecutionContext,
    frame: Arc<FrameLease>,
    config: InvertConfig,
    state: &mut InvertState,
) -> Result<(Option<Arc<Bytes>>, String), NodeError> {
    #[cfg(feature = "gpu")]
    if config.backend == ComputeBackend::Gpu {
        state.device.get_or_insert_with(|| {
            ctx.gpu
                .as_ref()
                .and_then(crate::gpu::GpuDevice::from_context)
        });
    }
    #[cfg(not(feature = "gpu"))]
    let _ = ctx;
    invert_tick(frame, config, state)
}

/// One tick of `gpu.invert` on the state's device, callable without a graph
/// (see [`InvertState::set_device`]).
#[cfg(feature = "gpu")]
#[doc(hidden)]
pub fn invert_tick(
    frame: Arc<FrameLease>,
    config: InvertConfig,
    state: &mut InvertState,
) -> Result<(Option<Arc<Bytes>>, String), NodeError> {
    tight_frame(&frame, state)?;
    // `backend = cpu` (the default) is the manual off: the GPU is never tried.
    let has_device = config.backend == ComputeBackend::Gpu && matches!(state.device, Some(Some(_)));
    let status = resolve_backend(config.backend, has_device);
    if has_device {
        let now = frame.meta().timestamp as i64;
        // A kernel that is up is used until it fails; a failed one is made
        // again once its backoff has passed.
        if state.gpu.is_some() || state.retry.due(now) {
            match gpu_tick(state) {
                Ok(out) => {
                    if out.is_some() && state.retry.recovered() {
                        log_invert("GPU recovered");
                    }
                    return Ok((out, status.name().to_string()));
                }
                Err(error) => {
                    // Dropped: the next try makes the kernel again.
                    state.gpu = None;
                    state.in_flight = false;
                    let wait = state.retry.failed(now);
                    log_invert(&format!(
                        "GPU failed (try {}): {error}; the CPU serves, the GPU tried again in {wait} ms",
                        state.retry.failures()
                    ));
                }
            }
        }
        return Ok((
            Some(cpu_invert(state)),
            status_name(BackendStatus::CpuGpuFault),
        ));
    }
    Ok((Some(cpu_invert(state)), status_name(status)))
}

/// One tick of `gpu.invert` without a GPU build.
#[cfg(not(feature = "gpu"))]
fn invert_tick(
    frame: Arc<FrameLease>,
    config: InvertConfig,
    state: &mut InvertState,
) -> Result<(Option<Arc<Bytes>>, String), NodeError> {
    tight_frame(&frame, state)?;
    let status = resolve_backend(config.backend, false);
    Ok((Some(cpu_invert(state)), status_name(status)))
}

/// The frame's grey rows into `state.tight`.
fn tight_frame(frame: &FrameLease, state: &mut InvertState) -> Result<(), NodeError> {
    wait_complete(frame)?;
    let image = BorrowedLuma::from_frame(frame).map_err(node_error)?;
    state.tight.clear();
    for y in 0..image.height() {
        state.tight.extend_from_slice(image.line(y));
    }
    Ok(())
}

fn cpu_invert(state: &InvertState) -> Arc<Bytes> {
    let bytes = state.tight.iter().map(|&p| 255 - p).collect();
    Arc::new(Bytes { bytes })
}

/// A transition of the GPU's health (failed, recovered): one line each.
#[cfg(feature = "gpu")]
fn log_invert(detail: &str) {
    #[allow(clippy::print_stderr)]
    {
        eprintln!("eidos gpu.invert: {detail}");
    }
}

fn status_name(status: BackendStatus) -> String {
    status.name().to_string()
}

/// One GPU tick: the last submission's result if it is done, and this
/// frame submitted when the GPU is free. An `Err` is a failed GPU (the
/// caller drops it and serves the CPU).
#[cfg(feature = "gpu")]
fn gpu_tick(state: &mut InvertState) -> Result<Option<Arc<Bytes>>, String> {
    let InvertState {
        device,
        gpu,
        in_flight,
        tries,
        inject,
        tight,
        ..
    } = state;
    let Some(Some(device)) = device.as_ref() else {
        return Ok(None);
    };
    if gpu
        .as_ref()
        .is_none_or(|kernel| kernel.len() != tight.len())
    {
        try_gpu(tries, inject)?;
        *gpu = Some(crate::gpu::GpuInvert::new(device, tight.len())?);
        *in_flight = false;
    }
    let Some(kernel) = gpu.as_mut() else {
        return Ok(None);
    };
    let mut out = None;
    if *in_flight {
        let mut bytes = Vec::new();
        if kernel.try_finish(&mut bytes) {
            *in_flight = false;
            out = Some(Arc::new(Bytes { bytes }));
        } else if kernel.readback().state() == crate::gpu::ReadState::Failed {
            return Err("GPU readback failed".into());
        }
    }
    if !*in_flight {
        try_gpu(tries, inject)?;
        kernel.submit(device, tight)?;
        *in_flight = true;
    }
    Ok(out)
}
