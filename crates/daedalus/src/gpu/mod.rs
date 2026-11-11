//! The `gpu` backend (wgpu: Vulkan, Metal, DX12): the GPU paths of the nodes
//! that have one, behind the `gpu` feature. See [`crate::backend`] for how a
//! node chooses it.
//!
//! The kernels are WGSL kept portable to the small GPUs Eidos runs on
//! (Broadcom V3D through Mesa v3dv, Arm Mali): buffers of packed `u32`
//! words, no subgroups, at most 16 KiB of workgroup memory and 256
//! invocations per workgroup, no 64-bit integers, no atomics, no `f16`.
//!
//! Persistent GPU state (pipelines, buffers, a TSDF volume) lives in the
//! node's state. A node submits on one tick and takes the result on a later
//! one ([`Readback`]): the vision core never waits on the GPU inside a tick,
//! except in the whole-keyframe mode that has no budget.

mod aruco;
mod audit;
mod bitset;
mod block_matching;
mod color;
mod consistency;
mod contour_analysis;
mod contour_tracing;
mod device;
mod draw;
mod fast;
mod fill;
mod filter_adjust;
mod filter_blur;
mod filter_common;
mod filter_convolution;
mod filter_edges;
mod filter_pyramid;
#[cfg(target_os = "linux")]
mod frame_ref;
mod frame_rows;
mod geometry;
mod good_features;
mod guided;
mod image;
pub(crate) mod invert;
mod kernel;
mod lanes;
mod lucas_kanade;
mod mask_components;
mod mask_filters;
mod mask_ops;
mod mask_threshold;
mod matcher;
mod mesh;
mod motion;
mod pnp;
pub mod probe;
mod pyramid;
mod raycast;
mod readback;
mod run_quads;
mod sampling;
mod schur;
mod semidense;
mod stereo;
mod subpix;
mod sweep;
mod temporal;
mod tracked_windows;
mod tsdf;
mod wide;

pub use aruco::{
    GPU_ARUCO_MAX_COORDINATE, GPU_ARUCO_MAX_SIDE, GpuArucoDecode, GpuCornerRefine, GpuDecodeQuads,
    GpuDecoded, GpuRefineQuads, GpuRefined,
};
pub(crate) use audit::mark_warm;
pub use audit::{copy_report, creates, creates_after_warm, reset as reset_audit};
pub use bitset::{BITSET_WGSL, GpuBitsetCheck, RowScan};
pub use block_matching::{GPU_BLOCK_MATCHING_MAX_BLOCK_RADIUS, GpuBlockMatching};
pub use color::{ColorImage, ColorMaskSource, GpuColor, MaskImage, YuvImage, YuvLayout};
pub use consistency::{CONSISTENCY_MAX_OTHERS, GpuConsistency};
pub use contour_analysis::{GPU_CONTOUR_ANALYSIS_MAX_POINTS, GpuContourAnalysis};
pub use contour_tracing::{GPU_CONTOUR_MAX_PIXELS, GpuContourTracing};
pub use device::{GpuClass, GpuDevice};
pub use draw::{DrawImage, DrawSurface, GpuDraw};
pub use fast::GpuFast;
pub use fill::{FILL_MAX_VIEWS, GpuPlaneFill};
pub use filter_adjust::{GpuAdjustments, GpuSharpen, GpuWindowNormalize};
pub use filter_blur::{GpuBlur, GpuFastGuided};
pub use filter_convolution::GpuConvolution;
pub use filter_edges::{GpuEdges, GradientImages};
pub use filter_pyramid::GpuImagePyramid;
pub use frame_rows::{GpuFrameRows, WindowStatsPlanes};
pub use geometry::{GeometryImage, GpuGeometry};
pub use good_features::{GPU_GOOD_FEATURES_MAX_PIXELS, GpuGoodFeatures};
pub use guided::{GpuGuided, GuidedAlignJob, GuidedAligned};
pub use image::GpuDownsampleRemap;
pub use invert::GpuInvert;
pub use lanes::{EXACT_WGSL, GpuLaneCheck, LANE_BYTE_OPS, LANE_FLOAT_OPS, LANES_WGSL, LaneRows};
pub use lucas_kanade::{GPU_LK_MAX_RADIUS, GpuSparseLucasKanade};
pub use mask_components::{GPU_COMPONENTS_MAX_PIXELS, GpuComponents};
pub use mask_filters::GpuMaskFilters;
pub use mask_ops::{GpuMaskOps, MaskRegion};
pub use mask_threshold::{GPU_GAUSSIAN_MAX_RADIUS, GlobalLevel, GpuMaskThreshold, WindowThreshold};
pub use matcher::{GPU_KNN_MAX, GpuMatcher};
pub use mesh::GpuMeshExtractor;
pub use motion::{GpuMotion, GpuRunningAverage, GpuRunningVariance, LumaImage};
pub use pnp::{GPU_PNP_MAX_POINTS, GpuPnp, NormalEquations};
pub use pyramid::GpuPyramid;
pub use raycast::GpuRaycaster;
pub use readback::{ReadState, Readback};
pub use run_quads::{GPU_RUN_QUADS_MAX_PIXELS, GpuRunQuads};
pub use sampling::GpuSampling;
pub use schur::{GPU_SCHUR_MAX_TERMS, GpuSchur};
pub use semidense::{GpuSemiDense, SEMIDENSE_MAX_PIXELS};
pub use stereo::{GpuStereoBm, GpuStereoSgbm};
pub use subpix::{GPU_SUBPIX_MAX_HALF_WINDOW, GpuCornerSubPix};
pub use sweep::{BoxKernel, GpuSweep, MAX_GPU_PLANES, MAX_GPU_VIEWS, SgmKernel, SweepForm};
pub use temporal::GpuDepthFilter;
pub use tracked_windows::GpuTrackedWindows;
pub use tsdf::{BLOCK_BYTES, GATHER_MAX_BLOCKS, GpuTsdf, TSDF_PAGE_BLOCKS};
pub use wide::{GpuWideCheck, WIDE_CHECK_OPS, WIDE_WGSL};

/// Times this process took a device for Eidos ([`GpuDevice::open`],
/// [`GpuDevice::from_context`]) or ran the backend probe ([`probe::probe`]).
static DEVICE_USES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

pub(crate) fn note_device_use() {
    DEVICE_USES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// Times this process took a device for Eidos or ran the backend probe. Only
/// a GPU-capable node asks: `gpu.invert` on its first tick with a GPU in its
/// context, `dense.map` on its first tick with a pose. Loading the plugin,
/// registering its nodes and running a graph without such a node never do
/// (tests).
#[doc(hidden)]
pub fn device_uses() -> usize {
    DEVICE_USES.load(std::sync::atomic::Ordering::Relaxed)
}

/// The engine's GPU context of a node's tick: the one place a node reads it.
/// `None` is an engine without a GPU. An error is never swallowed here: a node
/// asked for `gpu` returns it, and `dense.map` under `auto` reads through
/// `DenseMapper::read_engine_gpu` (the CPU meanwhile, noted, asked again after
/// the capped backoff).
pub(crate) fn engine_gpu(
    ctx: &daedalus::runtime::ExecutionContext,
) -> Result<Option<&daedalus::gpu::GpuContextHandle>, daedalus::runtime::NodeError> {
    ctx.gpu()
}

/// Whether the GPU node builds its whole GPU state on its first tick, before
/// any keyframe: every pipeline, buffer and texture of the sweep, the volume's
/// pages for the map's whole block budget and the update's scratch, so no
/// later tick makes one (`EIDOS_GPU_SETUP=0`: a piece per idle tick instead,
/// as before; on by default). The first tick is then the setup's, long.
pub(crate) fn setup_blocking() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("EIDOS_GPU_SETUP").map_or(true, |v| v != "0"))
}

/// The volume's blocks the setup makes pages for (`EIDOS_GPU_POOL_BLOCKS`,
/// the map's budget by default).
pub(crate) fn pool_blocks(budget: usize) -> usize {
    std::env::var("EIDOS_GPU_POOL_BLOCKS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(budget)
}

/// Whether the volume update's per-keyframe inputs (the depth image, greys,
/// visits, bounds, the mesher's read lists) are host-mapped buffers written in
/// place (`EIDOS_GPU_MAPPED_UPLOADS=0`: device buffers written through the
/// queue; mapped by default where the device has host-mapped memory).
pub(crate) fn mapped_uploads() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("EIDOS_GPU_MAPPED_UPLOADS").map_or(true, |v| v != "0"))
}

/// Whether the mesher's volume reads land in a host-cached buffer the CPU
/// reads in place (`EIDOS_GPU_MAPPED_READS=0`: a device buffer read through
/// a staging copy and a map; in place by default where the device has it).
pub(crate) fn mapped_reads() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("EIDOS_GPU_MAPPED_READS").map_or(true, |v| v != "0"))
}

/// Whether a volume update is encoded on one step and given to the queue on
/// the next (`EIDOS_GPU_SPLIT_SUBMIT=0`: both in one step; split by default).
pub(crate) fn split_submit() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("EIDOS_GPU_SPLIT_SUBMIT").map_or(true, |v| v != "0"))
}

/// Diagnostics (`EIDOS_GPU_TRACE=1`): a GPU-path step or call over
/// 1.5 ms, with its label, on stderr; for locating a board's long ticks.
pub(crate) fn trace(label: &dyn std::fmt::Display, since: std::time::Instant) {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *ON.get_or_init(|| std::env::var_os("EIDOS_GPU_TRACE").is_some()) {
        static MIN: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
        let min = *MIN.get_or_init(|| {
            std::env::var("EIDOS_GPU_TRACE_MS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1.5)
        });
        let ms = since.elapsed().as_secs_f64() * 1e3;
        if ms > min {
            #[allow(clippy::print_stderr)]
            {
                eprintln!("eidos gpu trace: {label} {ms:.2} ms");
            }
        }
    }
}

/// With `EIDOS_GPU_TIMELINE=1`, prints `label` at its wall time since the
/// first event (milliseconds): every GPU submission, poll result and wait of
/// the dense path, to lay against the per-pass GPU profile.
pub(crate) fn timeline(label: &dyn std::fmt::Display) {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    if *ON.get_or_init(|| std::env::var("EIDOS_GPU_TIMELINE").is_ok_and(|v| v == "1")) {
        let t = START.get_or_init(std::time::Instant::now).elapsed();
        #[allow(clippy::print_stderr)]
        {
            eprintln!("eidos gpu timeline: {:.3} {label}", t.as_secs_f64() * 1e3);
        }
    }
}

/// Uses `buffer` once on the GPU (a 4-byte clear), so a driver that backs
/// its memory at the first use does that on the warm-up's tick (the
/// experiment log's round 7).
pub(crate) fn touch_buffer(gpu: &GpuDevice, buffer: &daedalus::gpu::wgpu::Buffer) {
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    encoder.clear_buffer(buffer, 0, Some(4));
    gpu.submit([encoder.finish()]);
}

/// Uses `texture` once on the GPU (one texel written), as `touch_buffer`.
pub(crate) fn touch_texture(gpu: &GpuDevice, texture: &daedalus::gpu::GpuTexture) {
    let texel = vec![0u8; texture.texel_bytes()];
    gpu.queue.write_texture(
        texture.texture().as_image_copy(),
        &texel,
        daedalus::gpu::wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: None,
            rows_per_image: None,
        },
        daedalus::gpu::wgpu::Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
    );
    gpu.submit([]);
}

/// Workgroup counts for `groups` workgroups in one dimension, split into two
/// when they exceed the 65535 a dimension allows.
pub(crate) fn workgroups(groups: u32) -> (u32, u32) {
    if groups <= 65535 {
        (groups.max(1), 1)
    } else {
        (65535, groups.div_ceil(65535))
    }
}
