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

/// `gpu.invert`'s state: the GPU kernel and its buffers once used, and the
/// output buffer.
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
    tight: Vec<u8>,
}

/// The grey frame inverted, as tight bytes (`width * height`), and the
/// backend the tick ran on (`cpu`, `gpu`, `cpu_no_gpu_build`,
/// `cpu_no_adapter`).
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
    wait_complete(&frame)?;
    let image = BorrowedLuma::from_frame(&frame).map_err(node_error)?;
    state.tight.clear();
    for y in 0..image.height() {
        state.tight.extend_from_slice(image.line(y));
    }
    #[cfg(feature = "gpu")]
    let has_device = config.backend == ComputeBackend::Gpu
        && state
            .device
            .get_or_insert_with(|| {
                ctx.gpu
                    .as_ref()
                    .and_then(crate::gpu::GpuDevice::from_context)
            })
            .is_some();
    #[cfg(not(feature = "gpu"))]
    let _ = ctx;
    #[cfg(feature = "gpu")]
    let status = resolve_backend(config.backend, has_device);
    #[cfg(not(feature = "gpu"))]
    let status = resolve_backend(config.backend, false);
    #[cfg(feature = "gpu")]
    if has_device {
        return gpu_tick(state).map(|out| (out, status.name().to_string()));
    }
    let bytes = state.tight.iter().map(|&p| 255 - p).collect();
    Ok((Some(Arc::new(Bytes { bytes })), status_name(status)))
}

fn status_name(status: BackendStatus) -> String {
    status.name().to_string()
}

/// One GPU tick: the last submission's result if it is done, and this
/// frame submitted when the GPU is free.
#[cfg(feature = "gpu")]
fn gpu_tick(state: &mut InvertState) -> Result<Option<Arc<Bytes>>, NodeError> {
    let Some(Some(device)) = state.device.as_ref() else {
        return Ok(None);
    };
    let len = state.tight.len();
    if state.gpu.as_ref().is_none_or(|kernel| kernel.len() != len) {
        let kernel = crate::gpu::GpuInvert::new(device, len).map_err(NodeError::Handler)?;
        state.gpu = Some(kernel);
        state.in_flight = false;
    }
    let Some(kernel) = state.gpu.as_mut() else {
        return Ok(None);
    };
    let mut out = None;
    if state.in_flight {
        let mut bytes = Vec::new();
        if kernel.try_finish(&mut bytes) {
            state.in_flight = false;
            out = Some(Arc::new(Bytes { bytes }));
        } else if kernel.readback().state() == crate::gpu::ReadState::Failed {
            return Err(NodeError::Handler("GPU readback failed".into()));
        }
    }
    if !state.in_flight {
        kernel
            .submit(device, &state.tight)
            .map_err(NodeError::Handler)?;
        state.in_flight = true;
    }
    Ok(out)
}
