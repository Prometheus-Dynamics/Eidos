//! The dense reconstruction as a node: `dense.map`.
//!
//! One node wraps [`DenseMapper`], the keyframe pipeline of the dense bench
//! (`dense_map_replay`): every `key_every`-th posed frame is a keyframe, its
//! depth comes from a plane sweep against up to `VIEWS` posed neighbours
//! within `WINDOW` frames, the depth is fused into a TSDF volume, and the
//! surface is meshed.
//!
//! Inputs: `frame` (`styx:frame`, GREY), `pose` (`eidos:map_pose`, the
//! output of `mapping.live_map`, one per frame: its `pose.reference_from_camera`
//! is used when `valid`) and `calibration` (`eidos:camera_calibration`,
//! optional). Without a calibration the node waits and says so in `timing`.
//!
//! Outputs, all per tick unless noted:
//! - `timing` (`eidos:dense_timing`): the tick's work and the volume's size.
//! - `depth` (`eidos:dense_depth`, at most `depth_hz` times a second, after a
//!   keyframe): depth in millimetres as `u16` at half the sweep size, for a
//!   preview (0 = no depth).
//! - `mesh_chunk` (`eidos:dense_mesh_chunks`, only on ticks that have one): the
//!   submap meshes, in submap-local coordinates. A frozen submap's chunk is
//!   sent once, when it freezes (`kind` `frozen`, revision 0); the volume's
//!   chunk (`kind` `current`) is sent at most `mesh_hz` times a second on the
//!   frame timestamps (`None` between) and replaces the last.
//!   Each chunk is `inverse(anchor) x world` for its vertices, so the chunks
//!   transformed by their submap's pose (`transforms`) are the whole
//!   mesh. A batch holds the chunks of one tick (a flush at the end of a
//!   stream can finish several keyframes in one tick).
//! - `transforms` (`eidos:dense_transforms`, only on ticks that have one): the
//!   world-from-submap pose and revision of each submap that was created or
//!   corrected this tick. Created: its anchor (the pose of its first keyframe),
//!   revision 0. Corrections (`DenseMapper::correct_submap`) bump the revision
//!   and resend only the pose; the geometry is never resent.
//! - `status` (`eidos:dense_status`, every tick): `keyframes`, `submaps` (the
//!   frozen count), `bytes` (the mesh geometry the mapper holds: the volume's
//!   last piece, bounded by the current submap) and the `epoch`.
//!
//! The epoch (`eidos:dense_*` batches and status) identifies the mapper's run:
//! it is set when the node creates a mapper (the first calibrated frame, a new
//! build key: config, width or height) and when the node drops it (the
//! calibration is lost). A consumer drops everything it holds when the epoch
//! changes. A refit keeps it. Its first value is the start time (nanoseconds,
//! masked to 63 bits), so a restarted node does not reuse one.
//!
//! Work per tick, on one core shared with the tag and live-map work of the
//! same graph (never a core of its own). The default is a budget: every step
//! of a keyframe's sweep, fill and integration, and of the mesh emit (a plane,
//! a row of the fill, a block batch, a few mesh blocks), runs until the tick's
//! `budget_ms` is spent, so a keyframe takes several ticks. The keyframes are
//! spaced to fit that budget: the work of each keyframe is measured (an EWMA
//! over the keyframes, mesh work included) and the next keyframe waits
//! `ceil(cost / budget)` frames, at least `key_every` (`ADAPTIVE_SPACING`). A
//! keyframe with a new view (5 cm or 5 degrees from the last one) is preferred;
//! without one it waits twice the spacing. So a keyframe is queued only when
//! the budget can finish it, and the queue (`MAX_PENDING`) is a safety net that
//! should not drop. `timing` reports the budget, the spacing, the measured cost,
//! and the keyframe rate. `budget_steps` replaces the time with a count of
//! steps per tick (the cost and spacing then count steps too), so a run does
//! the same work on any machine: tests and replays use it, deployments the
//! time. With `budget_ms` 0 (and no step budget) the mapper runs whole keyframes:
//! a keyframe's sweep, fill and integration, and the emit, run in one tick (the
//! tick blocks for a whole keyframe, about 0.5 s on x86 and more on the CM5), and
//! every `key_every`-th posed frame is a keyframe, dropped from the queue when
//! it overflows. That mode suits a machine where nothing else runs, not a graph
//! that shares its core. A non-causal keyframe waits `WINDOW` frames for its
//! later neighbours (`CAUSAL` uses only earlier frames and waits for none), and
//! `end_frame` flushes the stream's tail with earlier neighbours only.
//!
//! The TSDF is bounded: `MAX_BLOCKS` caps the allocated blocks. Integration
//! past the cap skips the new blocks (reported as `dropped_blocks`), and the
//! volume is then frozen as a submap, its mesh sent as a chunk, and a fresh
//! volume starts. `SUBMAP_KEYFRAMES` freezes a submap every so many keyframes,
//! as the bench does. The node keeps no frozen geometry: the mesh it holds is
//! the current submap's, so both the TSDF and the geometry stay bounded while
//! the scene grows.
//!
//! The node is stateful and not `shareable`: the volume and the frames are its
//! own. Single core: nothing in this module spawns threads.

use eidos_frame::BorrowedLuma;
use std::collections::VecDeque;
use std::sync::Arc;

use daedalus::host::HostValue;
use daedalus::prelude::{NodeConfig, node};
use daedalus_cpu_author::{Ctx, Fault, Timed};
use daedalus_types::{TypeExpr, TypeKey, Typed};
use eidos_calibration::{CameraCalibration as Calibration, Se3Transform};
use eidos_depth::{
    CoarseToFine, DepthMap, FamilyCombine, MAX_SWEEP_DIRECTIONS, PlaneFill, PlaneFillConfig,
    PlaneSweep, PlaneSweepConfig, SgmPaths, SweepView, downsample_halvings,
};
use eidos_reconstruction::{
    DepthImage, ExtractionConfig, IntegrationConfig, MeshExtractor, PostConfig, TriangleMesh,
    TsdfConfig, TsdfIntegrator, TsdfVolume, post_process,
};

use crate::backend::{BackendStatus, ComputeBackend, resolve_backend};
use crate::frames::{IntoFrameRef, StyxFrame, read_frame};
use crate::mapping::{MapPose, pose_value};
use crate::support::{OutputPool, node_error, pass_advanced, pass_of};
use crate::types::{CameraCalibration, CameraExtrinsics, FrameStamp};

pub const DENSE_TIMING_TYPE_KEY: &str = "eidos:dense_timing";
pub const DENSE_DEPTH_TYPE_KEY: &str = "eidos:dense_depth";
pub const DENSE_MESH_CHUNKS_TYPE_KEY: &str = "eidos:dense_mesh_chunks";
pub const DENSE_TRANSFORMS_TYPE_KEY: &str = "eidos:dense_transforms";
pub const DENSE_STATUS_TYPE_KEY: &str = "eidos:dense_status";

/// Fixed settings of `dense.map` (not ports): the values the node has always
/// run with. Keyframes take neighbours from `WINDOW` frames either side (a
/// non-causal keyframe waits that long; `CAUSAL` uses earlier frames only),
/// `VIEWS` per keyframe. `HALVINGS` is the frame's downscale before the sweep
/// (2: quarter size) and `COARSE_*` the coarse-to-fine sweep (a band of
/// `COARSE_BAND` planes around its result, 0 for a full search).
/// `CENSUS_RADIUS` 3 is a 7x7 census window; `FILL_PLANES` fills
/// textureless regions from a plane where the neighbours agree.
/// Fusion: `DEPTH_WEIGHT_M` is the weight (M / depth)^2, capped at 1 and
/// normalized per keyframe (0 for none); `SILHOUETTE_WEIGHT` 1 weighs
/// observations near silhouettes as any other; `MAX_WEIGHT` caps a voxel's
/// accumulated weight; `MIN_WEIGHT` is the weight a surface voxel needs to be
/// meshed (2: seen by two keyframes). `SUBMAP_KEYFRAMES` freezes a submap and
/// releases its volume; `MAX_BLOCKS` caps the volume's blocks (past it new
/// blocks are skipped and the submap is frozen); `MIN_COMPONENT` drops mesh
/// pieces of fewer triangles. Pacing: `KEYFRAMES_PER_TICK` keyframes per tick
/// at most, `MAX_PENDING` keyframes queued (a safety net; adaptive spacing
/// keeps the queue short), and `ADAPTIVE_SPACING` spaces keyframes by the
/// measured cost so the work fits the budget (`DenseConfig::budget_ms`).
const WINDOW: u32 = 20;
const CAUSAL: bool = false;
const VIEWS: u32 = 2;
const HALVINGS: u32 = 2;
const COARSE_BAND: u32 = 2;
const COARSE_HALVINGS: u32 = 2;
const COARSE_PLANES: u32 = 24;
const CENSUS_RADIUS: u32 = 3;
const GRID_STEP: usize = 8;
const SPECKLE_MAX_SIZE: usize = 40;
const SPECKLE_REL_DIFF: f32 = 0.05;
const FILL_PLANES: bool = true;
const DEPTH_WEIGHT_M: f64 = 3.0;
const SILHOUETTE_WEIGHT: f64 = 1.0;
const MAX_WEIGHT: f64 = 16.0;
const MIN_WEIGHT: f64 = 2.0;
const SUBMAP_KEYFRAMES: u32 = 20;
const MAX_BLOCKS: u32 = 49152;
const MIN_COMPONENT: u32 = 30;
const KEYFRAMES_PER_TICK: u32 = 1;

/// With `EIDOS_GPU_TRACE` set, prints a node step over the trace threshold
/// (`EIDOS_GPU_TRACE_MS`, 1.5 ms by default), on either backend.
fn stage_trace(label: &dyn std::fmt::Display, since: std::time::Instant) {
    static MIN: std::sync::OnceLock<Option<f64>> = std::sync::OnceLock::new();
    let min = *MIN.get_or_init(|| {
        std::env::var_os("EIDOS_GPU_TRACE").map(|_| {
            std::env::var("EIDOS_GPU_TRACE_MS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1.5)
        })
    });
    if let Some(min) = min {
        let ms = since.elapsed().as_secs_f64() * 1e3;
        if ms > min {
            #[allow(clippy::print_stderr)]
            {
                eprintln!("eidos dense trace: {label} {ms:.2} ms");
            }
        }
    }
}

const MAX_PENDING: u32 = 16;
const ADAPTIVE_SPACING: bool = true;

/// How far past a tick's wall-clock deadline a step may end (see
/// [`Deadline::admits_not`]): the budget plus this bounds a tick's work.
const OVERRUN: std::time::Duration = std::time::Duration::from_micros(0);

/// Where a tick's work stops: at a wall-clock instant (`budget_ms`) or at a
/// step count (`budget_steps`, the same on every machine).
#[derive(Clone, Copy, Debug)]
enum Deadline {
    Wall(std::time::Instant),
    Steps(u64),
}

impl Deadline {
    /// Whether another step, expected to take `expected` (its kind's last
    /// time), should not start: the tick is over, or the step would end more
    /// than [`OVERRUN`] past the deadline. Steps under [`OVERRUN`] (every CPU
    /// unit) run until the tick is over; a longer one waits for the next tick
    /// rather than starting with little budget left.
    fn admits_not(self, steps: u64, expected: std::time::Duration) -> bool {
        self.passed_after(
            steps,
            std::time::Instant::now() + expected.saturating_sub(OVERRUN),
        )
    }

    /// Whether the tick would be over at `then` (the wall clock), or after
    /// another step.
    fn passed_after(self, steps: u64, then: std::time::Instant) -> bool {
        match self {
            Self::Wall(at) => then >= at,
            Self::Steps(end) => steps >= end,
        }
    }
}

/// Settings of `dense.map`. The defaults are the quality settings of the
/// bench run `--sweep-dirs up --fill-planes --max-depth 8` (quarter-size
/// sweep, coarse-to-fine band 3 over a 1/16-size coarse pass, submaps of 20
/// keyframes), plus the work and memory limits.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct DenseConfig {
    #[port(
        default = 6,
        min = 1,
        max = 100000,
        description = "Every this-many-th posed frame is a keyframe.",
        label = "Keyframe interval",
        unit = "frames",
        group = "Keyframes",
        advanced = false
    )]
    pub key_every: u32,
    #[port(
        default = 0.04,
        min = 0.001,
        max = 1.0,
        description = "Voxel edge length, metres.",
        label = "Voxel size",
        unit = "m",
        group = "Volume",
        advanced = false
    )]
    pub voxel_m: f64,
    #[port(
        default = 0.3,
        min = 0.01,
        max = 100.0,
        step = 0.01,
        description = "Nearest depth swept, metres.",
        label = "Nearest depth",
        unit = "m",
        group = "Sweep",
        advanced = false
    )]
    pub min_depth_m: f64,
    #[port(
        default = 8.0,
        min = 0.1,
        max = 1000.0,
        step = 0.1,
        description = "Farthest depth swept, metres.",
        label = "Farthest depth",
        unit = "m",
        group = "Sweep",
        advanced = false
    )]
    pub max_depth_m: f64,
    #[port(
        default = 96,
        min = 3,
        max = 512,
        description = "Depth planes per family, evenly spaced in inverse depth.",
        label = "Depth planes",
        unit = "planes",
        group = "Sweep",
        advanced = false
    )]
    pub planes: u32,
    #[port(
        default = true,
        description = "Sweep the plane family along the up axis (a floor).",
        label = "Sweep the floor family",
        group = "Sweep",
        advanced = false
    )]
    pub sweep_up: bool,
    #[port(
        default = false,
        description = "Also sweep the up axis's opposite family (a ceiling): a third more sweep work.",
        label = "Sweep the ceiling family",
        group = "Sweep",
        advanced = false
    )]
    pub sweep_opposite: bool,
    #[port(
        default = 1.0,
        min = 0.0,
        max = 30.0,
        description = "Volume mesh chunk updates per second at most, on the frame timestamps (0: none).",
        label = "Mesh rate",
        unit = "Hz",
        group = "Output",
        advanced = false
    )]
    pub mesh_hz: f64,
    #[port(
        default = 0.5,
        min = 0.0,
        max = 30.0,
        description = "Depth preview outputs per second at most (0: none).",
        label = "Depth preview rate",
        unit = "Hz",
        group = "Output",
        advanced = true
    )]
    pub depth_hz: f64,
    #[port(
        default = 2.0,
        min = 0.0,
        max = 1000.0,
        description = "Milliseconds of keyframe work and mesh steps per tick, on the shared core (about a quarter of an 8.3 ms frame at 120 fps; 0: whole keyframes in one tick, for a core of its own only).",
        label = "Per-tick work budget",
        unit = "ms",
        group = "Pacing",
        advanced = false
    )]
    pub budget_ms: f64,
    #[port(
        default = 0,
        min = 0,
        max = 1000000,
        description = "Steps of keyframe work and mesh steps per tick, in place of budget_ms (0: the time budget). The same work every run on any machine; the keyframe cost and spacing count steps. For tests and replays that must not depend on the host's speed.",
        label = "Per-tick step budget",
        unit = "steps",
        group = "Pacing",
        advanced = true
    )]
    pub budget_steps: u32,
    #[port(
        default = 0,
        min = 0,
        max = 100000000,
        description = "Frame count at which the stream ends (0: never): its keyframes still waiting then take past-only neighbours, and a mesh is emitted.",
        label = "Stream end frame",
        unit = "frames",
        group = "Run",
        advanced = true
    )]
    pub end_frame: u32,
    #[port(
        default = "auto",
        description = "Where the plane sweep runs: auto, cpu, or gpu. This build has no GPU layer (deferred), so every value runs on the CPU; gpu says cpu_no_gpu_build in timing.backend.",
        label = "Compute backend",
        group = "Backend",
        policy = "one_of:auto,cpu,gpu",
        advanced = false
    )]
    pub backend: ComputeBackend,
    #[port(
        default = false,
        description = "Inactive on next until the GPU layer is re-ported (TODO.md E1): no effect, nothing is measured or turned off.",
        label = "GPU auto-off",
        group = "Backend",
        advanced = true
    )]
    pub gpu_auto_off: bool,
    #[port(
        default = 0,
        min = 0,
        max = 1000000000,
        description = "Start the volume over at each new pass of a looping replay camera: a frame whose sequence divided by this is a higher pass than the last one drops the mapper (a new epoch, so the consumer clears). A pass is N consecutive sequence numbers. 0: never restart.",
        label = "Restart every",
        unit = "frames",
        group = "Volume",
        advanced = true
    )]
    pub restart_every_frames: u64,
}

impl Default for DenseConfig {
    fn default() -> Self {
        Self {
            key_every: 6,
            voxel_m: 0.04,
            min_depth_m: 0.3,
            max_depth_m: 8.0,
            planes: 96,
            sweep_up: true,
            sweep_opposite: false,
            mesh_hz: 1.0,
            depth_hz: 0.5,
            budget_ms: 2.0,
            budget_steps: 0,
            end_frame: 0,
            backend: ComputeBackend::Auto,
            gpu_auto_off: false,
            restart_every_frames: 0,
        }
    }
}

/// One tick's work (`eidos:dense_timing`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DenseTiming {
    pub frame: u64,
    pub t_ns: i64,
    /// `waiting` (no calibration), `running`, or `no_pose` (a frame with no
    /// pose yet is kept but not posed).
    pub state: &'static str,
    /// Keyframes processed this tick (0 or 1).
    pub processed: u64,
    /// Keyframes made, integrated and dropped so far.
    pub keyframes: u64,
    pub dropped_keyframes: u64,
    /// Keyframes dropped because no neighbour (or no frame) was left for them
    /// when they were due, so they never reached the work queue. Counted in
    /// `dropped_keyframes` too.
    pub dropped_no_neighbour: u64,
    /// Keyframes waiting for their neighbours or the tick limit.
    pub pending: u64,
    /// Keyframes finished per frame fed so far: the keyframe rate the stream
    /// gets (below one per `key_every` posed frames when work is dropped or
    /// still in progress).
    pub keyframe_rate: f64,
    pub sweep_ms: f64,
    pub fill_ms: f64,
    pub integrate_ms: f64,
    pub mesh_ms: f64,
    /// The per-tick budget in effect, milliseconds (0: whole keyframes, or
    /// a step budget).
    pub budget_ms: f64,
    /// The per-tick step budget in effect (0: none); with one, `cost_ms`
    /// counts steps.
    pub budget_steps: u64,
    /// Frames the spacing rule asks between keyframes now (`key_every` until
    /// the first keyframe is measured, or without a budget).
    pub spacing: u64,
    /// The measured work of a keyframe, EWMA, milliseconds (0 until one is
    /// finished): its sweep, fill, integration and the mesh work since the
    /// last keyframe.
    pub cost_ms: f64,
    /// Keyframes accepted so far, including any dropped from the queue.
    pub arrived: u64,
    /// Blocks the integration skipped past `MAX_BLOCKS`, this tick.
    pub dropped_blocks: u64,
    pub submaps: u64,
    pub blocks: u64,
    pub volume_bytes: u64,
    /// Where the sweep runs: `cpu`, or `cpu_no_gpu_build` when the GPU was
    /// asked for (this build has no GPU layer).
    pub backend: &'static str,
    /// GPU time per keyframe, milliseconds. Inactive on next until the GPU
    /// layer is re-ported (TODO.md E1): always 0, not a measurement; the
    /// field keeps the output's shape.
    pub gpu_ms: f64,
    /// Keyframes waiting for their sweep (or in it), keyframes in their fill
    /// or integration, and whether a mesh job is in progress, after this tick.
    pub queued_sweeps: u64,
    pub queued_integrations: u64,
    pub mesh_pending: u64,
    /// Milliseconds this tick spent blocked waiting on a device: always 0
    /// (no GPU layer in this build; the field keeps the output's shape).
    pub wait_ms: f64,
}

/// [`DenseDepth::kind`] of metric depth: `depth_mm` is millimetres. The
/// default, and what `dense.map` and `depth.stereo` write.
pub const DEPTH_KIND_METRIC: &str = "metric";
/// [`DenseDepth::kind`] of relative inverse depth (a monocular model's, from
/// `ml.depth`): no metric scale. A value `v` of `depth_mm` is `1 + 65534 * r /
/// r_max`, rounded, where `r` is the model's inverse depth (negative read as
/// 0) and `r_max` the largest `r` of the frame: so `v` grows toward the
/// camera, 65535 is the frame's nearest, 1 is infinitely far, and `v - 1` is
/// proportional to the model's output. 0 is still no depth.
pub const DEPTH_KIND_RELATIVE_INVERSE: &str = "relative_inverse";

/// A depth map (`eidos:dense_depth`): `width` x `height` values, row-major
/// with no padding, 0 = no depth. `dense.map` writes a keyframe's at half the
/// sweep size, `depth.stereo` the left frame's, `ml.depth` the model's output
/// size.
///
/// `kind` says what a value is: [`DEPTH_KIND_METRIC`] (the default)
/// millimetres, a depth over 65.535 m saturating at 65535;
/// [`DEPTH_KIND_RELATIVE_INVERSE`] a relative inverse depth with no metric
/// scale, which a consumer must not read as millimetres.
///
/// `scale` and `shift` hold a fit of relative depth to metres from references
/// (tags of known size, the floor plane): inverse depth in 1/m is `scale * v +
/// shift`. Identity (1 and 0, the default) is no fit; nothing fits them yet,
/// and metric depth leaves them at identity.
#[derive(Clone, Debug, PartialEq)]
pub struct DenseDepth {
    pub frame: u64,
    pub timestamp_ns: u64,
    pub sequence: u64,
    pub width: u64,
    pub height: u64,
    pub depth_mm: Vec<u16>,
    pub kind: &'static str,
    pub scale: f64,
    pub shift: f64,
}

impl Default for DenseDepth {
    fn default() -> Self {
        Self {
            frame: 0,
            timestamp_ns: 0,
            sequence: 0,
            width: 0,
            height: 0,
            depth_mm: Vec::new(),
            kind: DEPTH_KIND_METRIC,
            scale: 1.0,
            shift: 0.0,
        }
    }
}

/// One submap's mesh in submap-local coordinates (an item of
/// [`DenseMeshChunks`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DenseChunk {
    pub submap: u64,
    /// 0 for a frozen chunk; a current chunk counts its updates from 1 for
    /// each submap.
    pub revision: u64,
    /// `frozen` (final: it supersedes the current chunk of the same submap),
    /// `current` (the volume: replaced by the next), or `removed` (a tombstone
    /// with empty geometry). `removed` is reserved: no submap is dropped or
    /// merged, so the node never sends it.
    pub kind: &'static str,
    pub vertices: u64,
    pub triangles: u64,
    /// `x, y, z` per vertex, f32 little-endian, in submap-local coordinates.
    pub positions: Vec<u8>,
    /// Unit normals in submap-local coordinates, f32 little-endian.
    pub normals: Vec<u8>,
    /// Grey per vertex (empty when the volume keeps none).
    pub grey: Vec<u8>,
    /// Three u32 little-endian vertex indices per triangle, into this chunk.
    pub indices: Vec<u8>,
}

/// The chunks of one tick (`eidos:dense_mesh_chunks`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DenseMeshChunks {
    pub frame: u64,
    pub t_ns: i64,
    pub epoch: u64,
    pub chunks: Vec<DenseChunk>,
}

/// A submap's pose: `pose` maps its local frame into the world, `revision`
/// counts its corrections (0 at creation).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DenseSubmapTransform {
    pub submap: u64,
    pub revision: u64,
    pub pose: Se3Transform,
}

/// The submap transforms that changed this tick (`eidos:dense_transforms`).
#[derive(Clone, Debug, PartialEq)]
pub struct DenseTransforms {
    pub frame: u64,
    pub t_ns: i64,
    pub epoch: u64,
    pub entries: Vec<DenseSubmapTransform>,
}

/// The mapper's counts and the geometry it holds (`eidos:dense_status`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DenseStatus {
    pub frame: u64,
    pub t_ns: i64,
    pub epoch: u64,
    pub keyframes: u64,
    /// Frozen submaps.
    pub submaps: u64,
    /// Bytes of mesh geometry the mapper holds: the volume's last piece,
    /// bounded by the current submap (frozen submaps are sent as chunks and
    /// not kept). The TSDF volume is in `timing` (`volume_bytes`).
    pub bytes: u64,
    /// Why the node runs on its backend. Inactive on next until the GPU
    /// layer is re-ported (TODO.md E1): always empty, nothing is measured. Shared with the mapper, so a tick's status
    /// clones a reference, not the text.
    pub backend_detail: Arc<str>,
    /// GPU volumes lost. Inactive on next until the GPU layer is re-ported
    /// (TODO.md E1): always 0, not a count; the field keeps the output's
    /// shape.
    pub lost_volumes: u64,
}

// ---------------------------------------------------------------- type keys

fn entry(name: &str, value: HostValue) -> (String, HostValue) {
    (name.to_owned(), value)
}

fn bytes(v: &[u8]) -> HostValue {
    HostValue::List(v.iter().map(|&b| HostValue::Int(i64::from(b))).collect())
}

fn depth_list(v: &[u16]) -> HostValue {
    HostValue::List(v.iter().map(|&d| HostValue::Int(i64::from(d))).collect())
}

/// The keyed chunk and transform types carry a `u64` as an int: the epoch is
/// masked to 63 bits, so it stays non-negative.
const EPOCH_MASK: u64 = i64::MAX as u64;

impl DenseChunk {
    fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            entry("submap", HostValue::Int(self.submap as i64)),
            entry("revision", HostValue::Int(self.revision as i64)),
            entry("kind", HostValue::Text(self.kind.to_owned())),
            entry("vertices", HostValue::Int(self.vertices as i64)),
            entry("triangles", HostValue::Int(self.triangles as i64)),
            entry("positions", bytes(&self.positions)),
            entry("normals", bytes(&self.normals)),
            entry("grey", bytes(&self.grey)),
            entry("indices", bytes(&self.indices)),
        ])
    }
}

impl Typed for DenseMeshChunks {
    const KEY: TypeKey = TypeKey::new(DENSE_MESH_CHUNKS_TYPE_KEY);
    const EXPR: TypeExpr = crate::wire_forms::DENSE_MESH_CHUNKS_EXPR;
}

impl DenseMeshChunks {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            entry("frame", HostValue::Int(self.frame as i64)),
            entry("t_ns", HostValue::Int(self.t_ns)),
            entry("epoch", HostValue::Int(self.epoch as i64)),
            entry(
                "chunks",
                HostValue::List(self.chunks.iter().map(DenseChunk::to_host_value).collect()),
            ),
        ])
    }
}

impl Typed for DenseTransforms {
    const KEY: TypeKey = TypeKey::new(DENSE_TRANSFORMS_TYPE_KEY);
    const EXPR: TypeExpr = crate::wire_forms::DENSE_TRANSFORMS_EXPR;
}

impl DenseTransforms {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            entry("frame", HostValue::Int(self.frame as i64)),
            entry("t_ns", HostValue::Int(self.t_ns)),
            entry("epoch", HostValue::Int(self.epoch as i64)),
            entry(
                "entries",
                HostValue::List(
                    self.entries
                        .iter()
                        .map(|e| {
                            HostValue::Struct(vec![
                                entry("submap", HostValue::Int(e.submap as i64)),
                                entry("revision", HostValue::Int(e.revision as i64)),
                                entry("pose", pose_value(&e.pose)),
                            ])
                        })
                        .collect(),
                ),
            ),
        ])
    }
}

impl Typed for DenseStatus {
    const KEY: TypeKey = TypeKey::new(DENSE_STATUS_TYPE_KEY);
    const EXPR: TypeExpr = crate::wire_forms::DENSE_STATUS_EXPR;
}

impl DenseStatus {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            entry("frame", HostValue::Int(self.frame as i64)),
            entry("t_ns", HostValue::Int(self.t_ns)),
            entry("epoch", HostValue::Int(self.epoch as i64)),
            entry("keyframes", HostValue::Int(self.keyframes as i64)),
            entry("submaps", HostValue::Int(self.submaps as i64)),
            entry("bytes", HostValue::Int(self.bytes as i64)),
            entry(
                "backend_detail",
                HostValue::Text(String::from(&*self.backend_detail)),
            ),
            entry("lost_volumes", HostValue::Int(self.lost_volumes as i64)),
        ])
    }
}

impl Typed for DenseTiming {
    const KEY: TypeKey = TypeKey::new(DENSE_TIMING_TYPE_KEY);
    const EXPR: TypeExpr = crate::wire_forms::DENSE_TIMING_EXPR;
}

impl DenseTiming {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            entry("frame", HostValue::Int(self.frame as i64)),
            entry("t_ns", HostValue::Int(self.t_ns)),
            entry("state", HostValue::Text(self.state.to_owned())),
            entry("processed", HostValue::Int(self.processed as i64)),
            entry("keyframes", HostValue::Int(self.keyframes as i64)),
            entry(
                "dropped_keyframes",
                HostValue::Int(self.dropped_keyframes as i64),
            ),
            entry(
                "dropped_no_neighbour",
                HostValue::Int(self.dropped_no_neighbour as i64),
            ),
            entry("pending", HostValue::Int(self.pending as i64)),
            entry("keyframe_rate", HostValue::Float(self.keyframe_rate)),
            entry("sweep_ms", HostValue::Float(self.sweep_ms)),
            entry("fill_ms", HostValue::Float(self.fill_ms)),
            entry("integrate_ms", HostValue::Float(self.integrate_ms)),
            entry("mesh_ms", HostValue::Float(self.mesh_ms)),
            entry("budget_ms", HostValue::Float(self.budget_ms)),
            entry("budget_steps", HostValue::Int(self.budget_steps as i64)),
            entry("spacing", HostValue::Int(self.spacing as i64)),
            entry("cost_ms", HostValue::Float(self.cost_ms)),
            entry("arrived", HostValue::Int(self.arrived as i64)),
            entry("dropped_blocks", HostValue::Int(self.dropped_blocks as i64)),
            entry("submaps", HostValue::Int(self.submaps as i64)),
            entry("blocks", HostValue::Int(self.blocks as i64)),
            entry("volume_bytes", HostValue::Int(self.volume_bytes as i64)),
            entry("backend", HostValue::Text(self.backend.to_owned())),
            entry("gpu_ms", HostValue::Float(self.gpu_ms)),
            entry("queued_sweeps", HostValue::Int(self.queued_sweeps as i64)),
            entry(
                "queued_integrations",
                HostValue::Int(self.queued_integrations as i64),
            ),
            entry("mesh_pending", HostValue::Int(self.mesh_pending as i64)),
            entry("wait_ms", HostValue::Float(self.wait_ms)),
        ])
    }
}

impl Typed for DenseDepth {
    const KEY: TypeKey = TypeKey::new(DENSE_DEPTH_TYPE_KEY);
    const EXPR: TypeExpr = crate::wire_forms::DENSE_DEPTH_EXPR;
}

impl DenseDepth {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            entry("frame", HostValue::Int(self.frame as i64)),
            entry("timestamp_ns", HostValue::Int(self.timestamp_ns as i64)),
            entry("sequence", HostValue::Int(self.sequence as i64)),
            entry("width", HostValue::Int(self.width as i64)),
            entry("height", HostValue::Int(self.height as i64)),
            entry("depth_mm", depth_list(&self.depth_mm)),
            entry("kind", HostValue::Text(self.kind.to_owned())),
            entry("depth_kind", HostValue::Text(self.kind.to_owned())),
            entry("scale", HostValue::Float(self.scale)),
            entry("shift", HostValue::Float(self.shift)),
        ])
    }

    /// Whether `depth_mm` is millimetres ([`DEPTH_KIND_METRIC`]); relative
    /// depth is not.
    pub fn is_metric(&self) -> bool {
        self.kind == DEPTH_KIND_METRIC
    }
}

/// One step of a keyframe's work, as recorded by [`enable_step_trace`]: the
/// keyframe, its stage (`sweep`, `fill` or `integrate`), the unit the step
/// ran (the stage's own unit, before the step), whether the tick had a
/// deadline (a real-time tick; the end-of-stream drain has none), the wall
/// time and the thread's CPU time of the step, milliseconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepRecord {
    pub frame: u64,
    pub job: &'static str,
    pub unit: &'static str,
    pub realtime: bool,
    pub wall_ms: f64,
    pub cpu_ms: f64,
}

thread_local! {
    static STEP_TRACE: std::cell::RefCell<Option<Vec<StepRecord>>> =
        const { std::cell::RefCell::new(None) };
}

/// Starts recording the keyframe steps run on this thread (opt-in: off
/// by default, one record per step after this call).
pub fn enable_step_trace() {
    STEP_TRACE.with(|t| *t.borrow_mut() = Some(Vec::new()));
}

/// The steps recorded on this thread so far, recording stays on.
pub fn take_step_trace() -> Vec<StepRecord> {
    STEP_TRACE.with(|t| {
        t.borrow_mut()
            .as_mut()
            .map(std::mem::take)
            .unwrap_or_default()
    })
}

fn step_trace_on() -> bool {
    STEP_TRACE.with(|t| t.borrow().is_some())
}

fn record_step(record: StepRecord) {
    STEP_TRACE.with(|t| {
        if let Some(steps) = t.borrow_mut().as_mut() {
            steps.push(record);
        }
    });
}

/// This thread's CPU time, nanoseconds (Linux `schedstat`; 0 where it is
/// not available).
fn thread_cpu_ns() -> u64 {
    std::fs::read_to_string("/proc/thread-self/schedstat")
        .ok()
        .and_then(|t| t.split_whitespace().next().and_then(|v| v.parse().ok()))
        .unwrap_or(0)
}

// ---------------------------------------------------------------- the core

/// A kept frame: its grey at sweep size and its pose, if it has one.
struct Kept {
    frame: u64,
    grey: Vec<u8>,
    pose: Option<Se3Transform>,
}

/// Counts of one [`DenseMapper::push`]: the keyframes it finished and the
/// time its work took this tick (sweep, fill and integration).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PushReport {
    pub processed: u64,
    pub sweep_ms: f64,
    pub fill_ms: f64,
    pub integrate_ms: f64,
    pub mesh_ms: f64,
    pub dropped_blocks: u64,
    /// Milliseconds this push spent blocked waiting on a device: always 0
    /// (no GPU layer in this build).
    pub wait_ms: f64,
}

/// Where a keyframe's work is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum JobStage {
    #[default]
    Sweep,
    Fill,
    Integrate,
    Done,
}

/// A keyframe waiting for, or in, its sweep, fill and integration. It owns
/// what it needs (its frame and its chosen neighbours, copied when it became
/// ready), so frames leaving the window do not change it.
struct Job {
    key: u64,
    key_pose: Se3Transform,
    key_grey: Vec<u8>,
    /// The chosen neighbours: their poses and greys at sweep size.
    neighbours: Vec<(Se3Transform, Vec<u8>)>,
    map: DepthMap,
    fused: Vec<f32>,
    stage: JobStage,
    /// Whether the sweep (the mapper's sweep state) has begun for this job,
    /// the fill (its state too) has begun, and the integration (the
    /// integrator's state).
    swept: bool,
    filled: bool,
    integrating: bool,
}

/// The kinds of mesh job: an emit (the mesh of the submaps and the volume),
/// or a freeze (the volume's mesh becomes a submap and the volume is
/// released).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MeshKind {
    Emit,
    Freeze,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MeshStage {
    /// The extraction's plan (the blocks to rebuild), a step of its own.
    Begin,
    Extract,
    Assemble,
    Clean,
    Join,
    Store,
    Done,
}

const MESH_STAGES: usize = 9;
const JOB_STAGES: usize = 4;

/// A mesh job in progress: its stages run in steps, and the volume does not
/// change until it is done (keyframes wait).
#[derive(Clone, Copy, Debug)]
struct MeshJob {
    kind: MeshKind,
    t_ns: i64,
    stage: MeshStage,
}

/// Volume blocks rebuilt per mesh step (with a budget).
const MESH_BLOCKS: usize = 8;

/// The extraction's settings.
fn extraction_config() -> ExtractionConfig {
    ExtractionConfig {
        min_weight: MIN_WEIGHT as f32,
    }
}

/// The distance between two keyframes' camera centres, metres.
fn baseline(a: &Se3Transform, b: &Se3Transform) -> f64 {
    let (p, q) = (a.translation, b.translation);
    ((p.x - q.x).powi(2) + (p.y - q.y).powi(2) + (p.z - q.z).powi(2)).sqrt()
}

/// The camera-centre distance (metres) and the view angle (degrees) between
/// two poses: how far a keyframe's viewpoint is from the last one's.
fn view_change(a: &Se3Transform, b: &Se3Transform) -> (f64, f64) {
    let ma = a.rotation.m;
    let mb = b.rotation.m;
    let cos = ma[0][2] * mb[0][2] + ma[1][2] * mb[1][2] + ma[2][2] * mb[2][2];
    (baseline(a, b), cos.clamp(-1.0, 1.0).acos().to_degrees())
}

/// Posed frames this far apart (metres) are kept in the sparse neighbour ring,
/// the newest `SPARSE_KEPT` of them.
const SPARSE_M: f64 = 0.04;
const SPARSE_KEPT: usize = 64;
/// A keyframe is novel (preferred) when its view is this far from the last
/// keyframe's, in metres or degrees.
const NOVEL_M: f64 = 0.04;
/// A keyframe is queued only once the camera has moved this far (metres) from
/// the last keyframe: the nearest neighbour `pick` accepts is this far away,
/// so a camera parked closer than this has no neighbour to sweep against.
const MIN_BASELINE_M: f64 = 0.04;
const NOVEL_DEG: f64 = 5.0;
/// Weight of the newest keyframe in the measured cost (EWMA).
const COST_ALPHA: f64 = 0.25;
/// The keyframe pipeline without the graph: frames and poses in, the submap
/// chunks out (`take_chunks`), with the TSDF volume kept. `DenseMapper` is what the node runs
/// per tick, and what the parity test drives.
///
/// A keyframe is swept, filled and integrated in steps: with a budget
/// ([`DenseConfig::budget_ms`]) a tick runs steps until the budget is spent,
/// and a keyframe may take several ticks. The volume, the submaps and the
/// depths are those of the one-shot run, provided no keyframe is dropped
/// from the queue.
pub struct DenseMapper {
    config: DenseConfig,
    width: usize,
    height: usize,
    /// The calibration at sweep size.
    half: Calibration,
    /// A refit (see [`DenseMapper::set_calibration`]), applied when no keyframe
    /// is in progress, so a keyframe keeps the calibration it started with.
    pending_half: Option<Calibration>,
    sweep: PlaneSweep,
    filler: PlaneFill,
    volume: TsdfVolume,
    integrator: TsdfIntegrator,
    extractor: MeshExtractor,
    /// The volume's mesh at the last extraction (its allocations reused).
    /// Frozen submaps are not kept: a freeze sends its mesh as a chunk.
    piece: TriangleMesh,
    kept: VecDeque<Kept>,
    /// Posed frames at least `SPARSE_M` apart, the newest `SPARSE_KEPT` of
    /// them: the neighbour fallback when the window has none (a camera that
    /// moves slowly at a high frame rate covers no baseline within the window).
    sparse: VecDeque<Kept>,
    spare: Vec<Vec<u8>>,
    scratch: Vec<u8>,
    /// Keyframes waiting for their neighbours, in order.
    pending: VecDeque<u64>,
    /// Keyframes whose neighbours are chosen and copied, in order; the first
    /// one is taken into `active` to run.
    ready: VecDeque<Job>,
    active: Option<Box<Job>>,
    /// The mesh job in progress, its output once emitted, and whether one is
    /// waiting to be taken.
    mesh_job: Option<MeshJob>,
    /// The pose of the last keyframe finished (for the overflow policy).
    last_key_pose: Option<Se3Transform>,
    /// The frame and pose of the last keyframe accepted (for the spacing).
    arrival: Option<(u64, Se3Transform)>,
    /// Keyframes accepted, the measured cost of one (EWMA, ms), and the work
    /// of the tick loop so far (ms) and at the last keyframe finished.
    arrived: u64,
    cost_ms: Option<f64>,
    work_ms: f64,
    work_at_key_ms: f64,
    /// Steps run so far (keyframe and mesh steps), and at
    /// the last keyframe finished: the work count of a step budget.
    steps: u64,
    steps_at_key: u64,
    /// Frames fed so far, keyframes made, keyframes dropped.
    frames: u64,
    keyframes: u64,
    dropped_keyframes: u64,
    /// Keyframes dropped at snapshot time (no neighbour or frame left).
    dropped_no_neighbour: u64,
    /// Posed frames counted for the keyframe rule.
    posed: u64,
    keyframes_in_submap: u64,
    submaps: u64,
    /// Keyframes since the last mesh, and the time of the last one.
    dirty: bool,
    last_mesh_ns: Option<i64>,
    last_depth_ns: Option<i64>,
    /// The last keyframe's preview is ready for the node to take.
    preview: Option<DepthMap>,
    preview_frame: u64,
    /// Whether the submap chunks are packed (the node turns them on; a mapper
    /// that nothing drains keeps none).
    chunked: bool,
    /// Every submap's anchor and pose, by submap id. The current volume's is
    /// the last one, once its first keyframe has finished.
    submap_poses: Vec<SubmapPose>,
    /// The current volume's chunk revision (updates since its anchor).
    current_revision: u64,
    /// Chunks and transform changes not yet taken by the node.
    out_chunks: Vec<DenseChunk>,
    out_transforms: Vec<DenseSubmapTransform>,
    /// Where the sweep runs (the node sets it: `set_backend_status`).
    backend: BackendStatus,
    backend_detail: Arc<str>,
    /// The last time a step of each mesh stage and keyframe stage took
    /// (see [`Deadline::admits_not`]).
    mesh_step_time: [std::time::Duration; MESH_STAGES],
    job_step_time: [std::time::Duration; JOB_STAGES],
}

/// A submap's frame and pose. `anchor` is the submap's local frame: its
/// chunks are `inverse(anchor) x world`, so it never changes once geometry is
/// sent. `pose` is the world-from-submap the consumer applies; it equals the
/// anchor until a correction changes it, and `revision` counts those changes.
#[derive(Clone, Copy, Debug)]
struct SubmapPose {
    anchor: Se3Transform,
    pose: Se3Transform,
    revision: u64,
}

/// The fusion weights of a keyframe's depth: `(M / depth)^2` capped at 1,
/// normalized to a mean of 1 over the valid pixels (`depth_weight_m` 0: none).
/// A depth in metres as millimetres for `eidos:dense_depth`: rounded, at least
/// 1 (0 is no depth), saturating at 65535 (65.535 m).
pub(crate) fn depth_to_mm(depth_m: f32) -> u16 {
    (depth_m * 1000.0).round().clamp(1.0, 65535.0) as u16
}

fn fusion_weights(map: &DepthMap, width: usize, height: usize, m: f64, out: &mut Vec<f32>) {
    out.clear();
    out.resize(width * height, 0.0);
    for (i, &z) in map.depth.iter().enumerate().take(width * height) {
        if z.is_nan() || z <= 0.0 {
            continue;
        }
        out[i] = ((m as f32 / z).powi(2)).min(1.0);
    }
    let (sum, count) = out
        .iter()
        .filter(|w| **w > 0.0)
        .fold((0.0f64, 0usize), |(s, n), &w| (s + f64::from(w), n + 1));
    if count > 0 && sum > 0.0 {
        let scale = (count as f64 / sum) as f32;
        out.iter_mut().for_each(|w| *w *= scale);
    }
}

/// Up to `count` candidates, each 4 cm to 1.2 m from the keyframe and within
/// 30 degrees of its view, the ones nearest 35 cm away first (wide baselines
/// preferred when available, while handheld/bench motion >= 4 cm still sweeps).
fn pick(key: &Se3Transform, candidates: &[(u64, Se3Transform)], count: usize) -> Vec<u64> {
    let distance = |p: &Se3Transform| {
        let (a, b) = (key.translation, p.translation);
        ((a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)).sqrt()
    };
    let angle = |p: &Se3Transform| {
        let (ma, mb) = (key.rotation.m, p.rotation.m);
        let cos = ma[0][2] * mb[0][2] + ma[1][2] * mb[1][2] + ma[2][2] * mb[2][2];
        cos.clamp(-1.0, 1.0).acos().to_degrees()
    };
    let mut fit: Vec<(f64, u64)> = candidates
        .iter()
        .filter_map(|(frame, pose)| {
            let d = distance(pose);
            ((MIN_BASELINE_M..=1.20).contains(&d) && angle(pose) < 30.0)
                .then_some(((d - 0.35).abs(), *frame))
        })
        .collect();
    fit.sort_by(|a, b| a.0.total_cmp(&b.0));
    fit.into_iter().take(count).map(|f| f.1).collect()
}

/// `pixels` (`width` x `height`, `stride` apart) halved `halvings` times,
/// tight, into `out`.
fn halve(
    pixels: &[u8],
    width: usize,
    height: usize,
    stride: usize,
    halvings: usize,
    out: &mut Vec<u8>,
    scratch: &mut Vec<u8>,
) -> Result<(), String> {
    let full = BorrowedLuma::grey(pixels, width, height, stride).map_err(|e| format!("{e:?}"))?;
    downsample_halvings(full, halvings, scratch, out).map_err(|e| format!("{e:?}"))?;
    // `out` may hold a larger step's capacity (three halvings or more): kept
    // frames would hold it for their whole window.
    if out.capacity() > out.len().saturating_mul(2) {
        out.shrink_to_fit();
    }
    Ok(())
}

/// The calibration of the frames halved `halvings` times (the sweep size).
fn half_of(calibration: &Calibration, halvings: u32) -> Calibration {
    calibration.halved(halvings)
}

/// A sweep-size image of `grey` (`width` x `height`) with its pose.
fn view_of(
    grey: &[u8],
    pose: Se3Transform,
    width: usize,
    height: usize,
) -> Result<SweepView<'_>, String> {
    Ok(SweepView {
        image: BorrowedLuma::tight_grey(grey, width, height).map_err(|e| format!("{e:?}"))?,
        reference_from_camera: pose,
        calibration: None,
    })
}

impl DenseMapper {
    /// A mapper for frames of `width` x `height` with `calibration` (the full
    /// size one).
    pub fn new(
        config: DenseConfig,
        calibration: &Calibration,
        width: usize,
        height: usize,
    ) -> Result<Self, String> {
        let half = half_of(calibration, HALVINGS);
        let mut directions = [None; MAX_SWEEP_DIRECTIONS];
        if config.sweep_up {
            directions[0] = Some([0.0, 0.0, -1.0]);
        }
        let sweep = PlaneSweep::new(PlaneSweepConfig {
            min_depth: config.min_depth_m,
            max_depth: config.max_depth_m,
            planes: config.planes as usize,
            census_radius: CENSUS_RADIUS as usize,
            cost_radius: 2,
            grid_step: GRID_STEP,
            p2: 240,
            min_margin: 0.10,
            directions,
            opposite: config.sweep_opposite,
            slanted_min_offset: config.sweep_up.then(|| 0.06f64.min(config.min_depth_m)),
            slanted_max_offset: config.sweep_up.then(|| {
                let s_min = 0.06f64.min(config.min_depth_m);
                1.5f64.clamp(s_min + 0.05, config.max_depth_m)
            }),
            combine: FamilyCombine::Cost,
            paths: Some(SgmPaths::Four),
            speckle_max_size: SPECKLE_MAX_SIZE,
            speckle_rel_diff: SPECKLE_REL_DIFF,
            ..PlaneSweepConfig::default()
        });
        let volume = TsdfVolume::new(TsdfConfig {
            max_weight: MAX_WEIGHT as f32,
            max_blocks: MAX_BLOCKS as usize,
            ..TsdfConfig::with_voxel_size(config.voxel_m as f32)
        })
        .map_err(|e| format!("{e:?}"))?;
        let integrator = TsdfIntegrator::new(IntegrationConfig {
            min_depth: config.min_depth_m as f32,
            max_depth: config.max_depth_m as f32,
            silhouette_weight: SILHOUETTE_WEIGHT as f32,
            free_space_carving: false,
            ..IntegrationConfig::default()
        })
        .map_err(|e| format!("{e:?}"))?;
        Ok(Self {
            config,
            width,
            height,
            half,
            pending_half: None,
            sweep,
            filler: PlaneFill::new(PlaneFillConfig::default()),
            volume,
            integrator,
            extractor: MeshExtractor::new(),
            piece: TriangleMesh::default(),
            kept: VecDeque::new(),
            sparse: VecDeque::new(),
            spare: Vec::new(),
            scratch: Vec::new(),
            pending: VecDeque::new(),
            ready: VecDeque::new(),
            active: None,
            mesh_job: None,
            last_key_pose: None,
            arrival: None,
            arrived: 0,
            cost_ms: None,
            work_ms: 0.0,
            work_at_key_ms: 0.0,
            steps: 0,
            steps_at_key: 0,
            frames: 0,
            keyframes: 0,
            dropped_keyframes: 0,
            dropped_no_neighbour: 0,
            posed: 0,
            keyframes_in_submap: 0,
            submaps: 0,
            dirty: false,
            last_mesh_ns: None,
            last_depth_ns: None,
            preview: None,
            preview_frame: 0,
            chunked: false,
            submap_poses: Vec::new(),
            current_revision: 0,
            out_chunks: Vec::new(),
            out_transforms: Vec::new(),
            backend: BackendStatus::Cpu,
            backend_detail: Arc::default(),
            mesh_step_time: [std::time::Duration::ZERO; MESH_STAGES],
            job_step_time: [std::time::Duration::ZERO; JOB_STAGES],
        })
    }

    /// Where the sweep runs (always the CPU: the GPU layer is deferred).
    pub fn backend(&self) -> BackendStatus {
        self.backend
    }

    /// The plane sweep's config.
    pub fn sweep_config(&self) -> PlaneSweepConfig {
        *self.sweep.config()
    }

    /// Why the node runs where it does (empty: nothing is measured).
    pub fn backend_detail(&self) -> &str {
        &self.backend_detail
    }

    /// Records where the sweep was asked to run ([`BackendStatus`]); the
    /// sweep runs on the CPU.
    pub fn set_backend_status(&mut self, status: BackendStatus) {
        self.backend = status;
    }

    pub fn config(&self) -> &DenseConfig {
        &self.config
    }

    /// Frames fed so far.
    pub fn frames(&self) -> u64 {
        self.frames
    }

    /// The per-tick budget in milliseconds (0: whole keyframes, or a step
    /// budget).
    pub fn budget_ms(&self) -> f64 {
        if self.config.budget_steps > 0 {
            0.0
        } else {
            self.config.budget_ms
        }
    }

    /// The per-tick budget in steps (0: a time budget or whole keyframes).
    pub fn budget_steps(&self) -> u32 {
        self.config.budget_steps
    }

    /// Whether a tick's work is bounded (by time or by steps).
    fn budgeted(&self) -> bool {
        self.budget_steps() > 0 || self.budget_ms() > 0.0
    }

    /// The budget in its own unit: steps, else milliseconds.
    fn budget_units(&self) -> f64 {
        if self.budget_steps() > 0 {
            f64::from(self.budget_steps())
        } else {
            self.budget_ms()
        }
    }

    /// Whether keyframes are spaced by the measured cost (an adaptive
    /// spacing with a budget).
    fn adaptive(&self) -> bool {
        ADAPTIVE_SPACING && self.budgeted()
    }

    /// Frames the spacing rule asks between keyframes, given a measured cost
    /// (`key_every` at least).
    fn spacing_for(&self, cost: f64) -> u64 {
        let every = u64::from(self.config.key_every);
        ((cost / self.budget_units()).ceil() as u64).max(every)
    }

    /// The spacing now (`spacing_for` of the measured cost); `key_every`
    /// when it is not adaptive or no keyframe is measured yet.
    pub fn spacing(&self) -> u64 {
        match self.cost_ms {
            Some(cost) if self.adaptive() => self.spacing_for(cost),
            _ => u64::from(self.config.key_every),
        }
    }

    /// The measured cost of a keyframe (0 until one is finished): ms, or
    /// steps with a step budget.
    pub fn cost_ms(&self) -> f64 {
        self.cost_ms.unwrap_or(0.0)
    }

    /// Keyframes accepted so far (dropped ones included).
    pub fn arrived(&self) -> u64 {
        self.arrived
    }

    /// Whether the posed frame `frame` at `pose` is a keyframe. Fixed: every
    /// `key_every`-th posed frame. Either way a keyframe needs the camera to
    /// have moved `MIN_BASELINE_M` from the last keyframe (a parked camera
    /// queues none). Adaptive: no keyframe waits while another is queued until one is
    /// measured; after that a keyframe comes once the spacing has passed, and
    /// once its view is new (or twice the spacing has passed).
    fn keyframe_due(&self, frame: u64, pose: &Se3Transform) -> bool {
        let every = u64::from(self.config.key_every);
        // A camera that has not moved from the last keyframe has no baseline
        // to sweep against: no keyframe is queued until it has moved. This
        // holds for the fixed spacing too (a budget of 0 is fixed).
        let moved = self
            .arrival
            .is_none_or(|(_, last_pose)| view_change(&last_pose, pose).0 >= MIN_BASELINE_M);
        if !self.adaptive() {
            return self.posed.is_multiple_of(every) && moved;
        }
        let Some((last, last_pose)) = self.arrival else {
            return true;
        };
        if !moved {
            return false;
        }
        let (metres, degrees) = view_change(&last_pose, pose);
        let gap = frame - last;
        let Some(cost) = self.cost_ms else {
            return self.pending() == 0 && gap >= every;
        };
        let spacing = self.spacing_for(cost);
        if gap < spacing {
            return false;
        }
        (metres >= NOVEL_M || degrees >= NOVEL_DEG) || gap >= 2 * spacing
    }

    /// Adds the work of the tick's report not yet counted to the total.
    fn count_work(&mut self, report: &PushReport, counted: &mut f64) {
        let total = report.sweep_ms + report.fill_ms + report.integrate_ms + report.mesh_ms;
        self.work_ms += total - *counted;
        *counted = total;
    }

    /// A new camera calibration (a refit): the volume, the frames, the pending
    /// keyframes and a keyframe in progress are kept. The new calibration is
    /// used from the next keyframe on (a keyframe in progress keeps its own).
    pub fn set_calibration(&mut self, calibration: &Calibration) {
        self.pending_half = Some(half_of(calibration, HALVINGS));
    }

    /// Takes a pending refit in when no keyframe is in progress.
    fn apply_pending_calibration(&mut self) {
        if self.active.is_none()
            && let Some(half) = self.pending_half.take()
        {
            self.half = half;
        }
    }

    /// Feeds one frame (its grey at full size) and its pose, if posed, then
    /// runs the work due: keyframes (one per tick at most),
    /// a freeze of a full submap, and a mesh emit (the volume's chunk) when
    /// `mesh_hz` allows. With a budget each is run in steps until the budget
    /// is spent. The chunks come out with [`take_chunks`](Self::take_chunks).
    /// At `end_frame` (see [`DenseConfig::end_frame`]) the stream's tail is
    /// flushed, and every keyframe it leaves runs in that tick (whatever the
    /// budget), then the emit.
    pub fn push(
        &mut self,
        grey: &BorrowedLuma<'_>,
        t_ns: i64,
        pose: Option<Se3Transform>,
    ) -> Result<PushReport, String> {
        self.push_with_level1(grey, None, t_ns, pose)
    }

    /// Like [`push`](Self::push), reusing a precomputed 2x2-box half-resolution
    /// level (`level1`) when available so the first halving is not repeated.
    pub fn push_with_level1(
        &mut self,
        grey: &BorrowedLuma<'_>,
        level1: Option<&BorrowedLuma<'_>>,
        t_ns: i64,
        pose: Option<Se3Transform>,
    ) -> Result<PushReport, String> {
        let tick_start = std::time::Instant::now();
        let frame = self.frames;
        self.frames += 1;
        let window = u64::from(WINDOW);
        let mut buffer = self.spare.pop().unwrap_or_default();
        if let Some(p) = pose {
            if let Some(l1) = level1.filter(|l1| {
                HALVINGS >= 1 && l1.width() == self.width / 2 && l1.height() == self.height / 2
            }) {
                halve(
                    l1.data(),
                    l1.width(),
                    l1.height(),
                    l1.stride(),
                    (HALVINGS - 1) as usize,
                    &mut buffer,
                    &mut self.scratch,
                )?;
            } else {
                halve(
                    grey.data(),
                    self.width,
                    self.height,
                    grey.stride(),
                    HALVINGS as usize,
                    &mut buffer,
                    &mut self.scratch,
                )?;
            }
            let far = self
                .sparse
                .back()
                .and_then(|k| k.pose)
                .is_none_or(|last| baseline(&last, &p) >= SPARSE_M);
            if far {
                self.sparse.push_back(Kept {
                    frame,
                    grey: buffer.clone(),
                    pose,
                });
                if self.sparse.len() > SPARSE_KEPT {
                    self.sparse.pop_front();
                }
            }
        } else {
            buffer.clear();
        }
        self.kept.push_back(Kept {
            frame,
            grey: buffer,
            pose,
        });
        while self
            .kept
            .front()
            .is_some_and(|k| k.frame + 2 * window + 1 < frame)
        {
            if let Some(old) = self.kept.pop_front() {
                self.spare.push(old.grey);
            }
        }
        if let Some(pose) = pose {
            if self.keyframe_due(frame, &pose) {
                self.pending.push_back(frame);
                self.arrived += 1;
                self.arrival = Some((frame, pose));
            }
            self.posed += 1;
        }
        let end_of_stream =
            self.config.end_frame > 0 && self.frames == u64::from(self.config.end_frame);
        if end_of_stream {
            self.flush_tail();
        }
        // A keyframe whose neighbours have all come in is copied with them,
        // so the window moving on cannot change it.
        while let Some(&key) = self.pending.front() {
            if !(CAUSAL || frame >= key + window) {
                break;
            }
            self.pending.pop_front();
            self.enqueue(key, false);
        }
        self.drop_overflow();

        self.apply_pending_calibration();
        let mut report = PushReport::default();
        let mut counted = 0.0;
        // The stream's last frame runs every keyframe still waiting, whatever
        // the budget: no later frame comes to share the core with.
        let deadline = (self.budgeted() && !end_of_stream).then(|| {
            if self.budget_steps() > 0 {
                Deadline::Steps(self.steps + u64::from(self.budget_steps()))
            } else {
                Deadline::Wall(
                    tick_start + std::time::Duration::from_secs_f64(self.budget_ms() / 1e3),
                )
            }
        });
        let mut finished = 0;
        loop {
            if self.mesh_job.is_some() {
                if !self.advance_mesh(deadline, &mut report)? {
                    break;
                }
                continue;
            }
            if self.active.is_none()
                && (end_of_stream || finished < KEYFRAMES_PER_TICK)
                && let Some(job) = self.ready.pop_front()
            {
                self.active = Some(Box::new(job));
            }
            if self.active.is_some() {
                if !self.advance_active(deadline, &mut report)? {
                    break;
                }
                if let Some(job) = self.active.take() {
                    self.count_work(&report, &mut counted);
                    self.finish(*job, t_ns);
                    finished += 1;
                    report.processed += 1;
                }
                continue;
            }
            // No keyframe work this tick: the emit, when it is due.
            let keyframes_done =
                (finished >= KEYFRAMES_PER_TICK && !end_of_stream) || self.ready.is_empty();
            if keyframes_done && (self.mesh_due(t_ns) || (end_of_stream && self.dirty)) {
                self.start_job(MeshKind::Emit, t_ns);
                continue;
            }
            break;
        }
        self.count_work(&report, &mut counted);
        Ok(report)
    }

    /// Runs every keyframe that is ready, and the mesh work they lead to, to
    /// its end, whatever the budget, with no frame fed: the end of a test run,
    /// or of a stream once its frames are in. Keyframes still waiting for
    /// neighbours stay waiting (see [`flush_tail`](Self::flush_tail)).
    pub fn drain(&mut self, t_ns: i64) -> Result<PushReport, String> {
        self.apply_pending_calibration();
        let mut report = PushReport::default();
        let mut counted = 0.0;
        loop {
            if self.mesh_job.is_some() {
                self.advance_mesh(None, &mut report)?;
                continue;
            }
            if self.active.is_none() {
                let Some(job) = self.ready.pop_front() else {
                    break;
                };
                self.active = Some(Box::new(job));
            }
            self.advance_active(None, &mut report)?;
            if let Some(job) = self.active.take() {
                self.count_work(&report, &mut counted);
                self.finish(*job, t_ns);
                report.processed += 1;
            }
        }
        self.count_work(&report, &mut counted);
        Ok(report)
    }

    /// The end of the stream: every keyframe still waiting for its later
    /// neighbours is made ready with the earlier ones only, and the next
    /// emit is due whatever `mesh_hz` says.
    pub fn flush_tail(&mut self) {
        while let Some(key) = self.pending.pop_front() {
            self.enqueue(key, true);
        }
    }

    /// Makes keyframe `key` ready (its neighbours copied). A keyframe with
    /// no neighbour, or no frame left, is dropped and counted, so it cannot
    /// vanish from the timing.
    fn enqueue(&mut self, key: u64, causal: bool) {
        match self.snapshot(key, causal) {
            Some(job) => self.ready.push_back(job),
            None => {
                self.dropped_keyframes += 1;
                self.dropped_no_neighbour += 1;
            }
        }
    }

    /// Keeps at most `MAX_PENDING` keyframes waiting. Without a budget the
    /// oldest goes. With a budget the one whose pose is nearest its
    /// predecessor (the smallest baseline) goes, so the kept keyframes stay
    /// spread along the path; a keyframe in progress is never dropped.
    fn drop_overflow(&mut self) {
        while self.pending.len() + self.ready.len() + usize::from(self.active.is_some())
            > MAX_PENDING as usize
        {
            if self.budgeted() && self.ready.len() > 1 {
                let mut previous = self.last_key_pose;
                let mut best: Option<(f64, usize)> = None;
                for (i, job) in self.ready.iter().enumerate() {
                    let gap = previous.map_or(f64::INFINITY, |p| baseline(&p, &job.key_pose));
                    previous = Some(job.key_pose);
                    if best.is_none_or(|(g, _)| gap < g) {
                        best = Some((gap, i));
                    }
                }
                if let Some((_, i)) = best {
                    self.ready.remove(i);
                    self.dropped_keyframes += 1;
                    continue;
                }
            }
            if !self.ready.is_empty() {
                self.ready.pop_front();
            } else {
                self.pending.pop_front();
            }
            self.dropped_keyframes += 1;
        }
    }

    /// Keyframe `key`'s job, with its neighbours chosen and copied, or
    /// `None` when it has none (or its frame has gone). `CAUSAL` takes the
    /// earlier frames only.
    fn snapshot(&self, key: u64, causal: bool) -> Option<Job> {
        let window = u64::from(WINDOW);
        let key_index = self.kept.iter().position(|k| k.frame == key)?;
        let key_pose = self.kept[key_index].pose?;
        let candidates = |before: bool| -> Vec<(u64, Se3Transform)> {
            self.kept
                .iter()
                .filter(|k| {
                    k.frame != key
                        && k.frame + window >= key
                        && k.frame <= key + window
                        && (k.frame < key) == before
                })
                .filter_map(|k| k.pose.map(|p| (k.frame, p)))
                .collect()
        };
        let views = VIEWS as usize;
        let causal = causal || CAUSAL;
        let mut chosen: Vec<u64> = if causal {
            pick(&key_pose, &candidates(true), views)
        } else {
            let mut c = pick(&key_pose, &candidates(true), views.div_ceil(2));
            c.extend(pick(&key_pose, &candidates(false), views / 2));
            c
        };
        if chosen.is_empty() {
            // The window has no neighbour with a baseline (a slow camera at a
            // high frame rate): the sparse ring supplies them, whatever their
            // frame distance from the keyframe.
            let ring = |before: bool| -> Vec<(u64, Se3Transform)> {
                self.sparse
                    .iter()
                    .filter(|k| k.frame != key && (k.frame < key) == before)
                    .filter_map(|k| k.pose.map(|p| (k.frame, p)))
                    .collect()
            };
            chosen = if causal {
                pick(&key_pose, &ring(true), views)
            } else {
                let mut c = pick(&key_pose, &ring(true), views.div_ceil(2));
                c.extend(pick(&key_pose, &ring(false), views / 2));
                c
            };
        }
        if chosen.is_empty() {
            return None;
        }
        let neighbours = chosen
            .iter()
            .filter_map(|&f| {
                let k = self
                    .kept
                    .iter()
                    .chain(self.sparse.iter())
                    .find(|k| k.frame == f)?;
                Some((k.pose?, k.grey.clone()))
            })
            .collect();
        Some(Job {
            key,
            key_pose,
            key_grey: self.kept[key_index].grey.clone(),
            neighbours,
            map: DepthMap::new(),
            fused: Vec::new(),
            stage: JobStage::Sweep,
            swept: false,
            filled: false,
            integrating: false,
        })
    }

    /// Runs the active keyframe's steps: to its end without a deadline, else
    /// one step at a time until the deadline (at least one step per call).
    /// Returns whether the keyframe is done.
    fn advance_active(
        &mut self,
        deadline: Option<Deadline>,
        report: &mut PushReport,
    ) -> Result<bool, String> {
        // The job is out of the mapper while it runs (the box moves, nothing
        // is allocated).
        let Some(mut job) = self.active.take() else {
            return Ok(true);
        };
        let result = self.advance_job(&mut job, deadline, report);
        self.active = Some(job);
        result
    }

    fn advance_job(
        &mut self,
        job: &mut Job,
        deadline: Option<Deadline>,
        report: &mut PushReport,
    ) -> Result<bool, String> {
        #[allow(clippy::large_enum_variant)]
        enum NeighbourViews<'a> {
            Empty,
            One([SweepView<'a>; 1]),
            Two([SweepView<'a>; 2]),
            Many(Vec<SweepView<'a>>),
        }
        impl<'a> NeighbourViews<'a> {
            fn as_slice(&self) -> &[SweepView<'a>] {
                match self {
                    Self::Empty => &[],
                    Self::One(v) => v,
                    Self::Two(v) => v,
                    Self::Many(v) => v,
                }
            }
        }
        let (hw, hh) = (self.width >> HALVINGS, self.height >> HALVINGS);
        let neighbours = match job.neighbours.as_slice() {
            [] => NeighbourViews::Empty,
            [(p0, g0)] => NeighbourViews::One([view_of(g0, *p0, hw, hh)?]),
            [(p0, g0), (p1, g1)] => {
                NeighbourViews::Two([view_of(g0, *p0, hw, hh)?, view_of(g1, *p1, hw, hh)?])
            }
            many => NeighbourViews::Many(
                many.iter()
                    .map(|(pose, grey)| view_of(grey, *pose, hw, hh))
                    .collect::<Result<Vec<_>, String>>()?,
            ),
        };
        let neighbours = neighbours.as_slice();
        let coarse = self.coarse_to_fine();
        let fill_planes = FILL_PLANES;
        let (min_depth, max_depth) = (self.config.min_depth_m, self.config.max_depth_m);
        let weight_m = DEPTH_WEIGHT_M;
        let traced_on = step_trace_on();
        let mut first = true;
        let mut now = std::time::Instant::now();
        loop {
            if !first
                && let Some(deadline) = deadline
                && deadline.passed_after(
                    self.steps,
                    now + self.job_step_time[job.stage as usize].saturating_sub(OVERRUN),
                )
            {
                return Ok(false);
            }
            first = false;
            let units = match deadline {
                None => usize::MAX,
                Some(Deadline::Steps(_)) | Some(Deadline::Wall(_)) => 1,
            };
            self.steps += 1;
            let stage = job.stage;
            let traced = traced_on.then(|| {
                let unit = match stage {
                    JobStage::Sweep => self.sweep.unit_name(),
                    JobStage::Fill => self.filler.unit_name(),
                    _ => self.integrator.unit_name(),
                };
                (stage, unit, thread_cpu_ns())
            });
            match stage {
                JobStage::Sweep => {
                    if !job.swept {
                        if self.config.sweep_up {
                            let floor_dir = if job.key_pose.rotation.m[2][1].abs()
                                > job.key_pose.rotation.m[1][1].abs()
                            {
                                [0.0, 0.0, -1.0]
                            } else {
                                [0.0, 1.0, 0.0]
                            };
                            if self.sweep.config().directions[0] != Some(floor_dir) {
                                let mut cfg = *self.sweep.config();
                                cfg.directions[0] = Some(floor_dir);
                                self.sweep.set_config(cfg);
                            }
                        }
                        let reference = view_of(&job.key_grey, job.key_pose, hw, hh)?;
                        self.sweep
                            .begin(&self.half, reference, neighbours, coarse)
                            .map_err(|e| format!("{e:?}"))?;
                        job.swept = true;
                    }
                    let done = self
                        .sweep
                        .advance(&self.half, neighbours, &mut job.map, units)
                        .map_err(|e| format!("{e:?}"))?
                        .is_some();
                    if done {
                        job.stage = JobStage::Fill;
                    }
                }
                JobStage::Fill => {
                    if !job.filled {
                        let reference = view_of(&job.key_grey, job.key_pose, hw, hh)?;
                        if fill_planes {
                            self.filler
                                .begin(&self.half, reference, &job.map)
                                .map_err(|e| format!("{e:?}"))?;
                        }
                        job.filled = true;
                    } else if !fill_planes {
                        if weight_m > 0.0 {
                            fusion_weights(&job.map, hw, hh, weight_m, &mut job.fused);
                        }
                        job.stage = JobStage::Integrate;
                    } else {
                        let reference = view_of(&job.key_grey, job.key_pose, hw, hh)?;
                        let done = self
                            .filler
                            .advance(
                                &self.half,
                                reference,
                                neighbours,
                                (min_depth, max_depth),
                                &mut job.map,
                                units,
                            )
                            .map_err(|e| format!("{e:?}"))?
                            .is_some();
                        if done {
                            if weight_m > 0.0 {
                                fusion_weights(&job.map, hw, hh, weight_m, &mut job.fused);
                            }
                            job.stage = JobStage::Integrate;
                        }
                    }
                }
                // A mesh job's load in flight (see `push`): the volume
                // must not change until it is read.
                JobStage::Integrate if self.mesh_job.is_some() => return Ok(false),
                JobStage::Integrate => {
                    let depth =
                        DepthImage::tight(&job.map.depth, hw, hh).map_err(|e| format!("{e:?}"))?;
                    let depth = if weight_m > 0.0 {
                        depth
                            .with_weight(&job.fused)
                            .map_err(|e| format!("{e:?}"))?
                    } else {
                        depth
                    };
                    let depth = depth
                        .with_grey(&job.key_grey, hw)
                        .map_err(|e| format!("{e:?}"))?;
                    if !job.integrating {
                        self.integrator
                            .begin(&mut self.volume, &depth, &self.half, &job.key_pose)
                            .map_err(|e| format!("{e:?}"))?;
                        job.integrating = true;
                    }
                    let integrated = self
                        .integrator
                        .advance(&mut self.volume, &depth, units)
                        .map_err(|e| format!("{e:?}"))?;
                    if let Some(integrated) = integrated {
                        report.dropped_blocks += integrated.dropped_blocks as u64;
                        job.stage = JobStage::Done;
                    }
                }
                JobStage::Done => return Ok(true),
            }
            let after = std::time::Instant::now();
            let elapsed = after.duration_since(now);
            now = after;
            let elapsed_ms = elapsed.as_secs_f64() * 1e3;
            match stage {
                JobStage::Sweep => report.sweep_ms += elapsed_ms,
                JobStage::Fill => report.fill_ms += elapsed_ms,
                JobStage::Integrate => report.integrate_ms += elapsed_ms,
                JobStage::Done => {}
            }
            let per_unit = if units > 1 && units != usize::MAX {
                elapsed / (units as u32)
            } else {
                elapsed
            };
            self.job_step_time[stage as usize] = per_unit;
            if let Some((stage, unit, cpu0)) = traced {
                record_step(StepRecord {
                    frame: job.key,
                    job: match stage {
                        JobStage::Sweep => "sweep",
                        JobStage::Fill => "fill",
                        _ => "integrate",
                    },
                    unit,
                    realtime: deadline.is_some(),
                    wall_ms: elapsed_ms,
                    cpu_ms: thread_cpu_ns().saturating_sub(cpu0) as f64 / 1e6,
                });
            }
            if job.stage == JobStage::Done {
                return Ok(true);
            }
        }
    }

    /// The coarse-to-fine settings of the sweep (`None`: a full search).
    fn coarse_to_fine(&self) -> Option<CoarseToFine> {
        let band = COARSE_BAND as usize;
        (band > 0).then_some(CoarseToFine {
            band,
            halvings: COARSE_HALVINGS as usize,
            planes: COARSE_PLANES as usize,
        })
    }

    /// A finished keyframe: counted, its preview, and a freeze if its submap
    /// is full (the freeze is a job of its own, run before the next keyframe).
    fn finish(&mut self, job: Job, t_ns: i64) {
        self.keyframes += 1;
        if self.keyframes_in_submap == 0 {
            // A new volume: its anchor is this keyframe's pose, and its id is
            // the next one (frozen submaps are numbered in order).
            let id = self.submaps;
            debug_assert_eq!(self.submap_poses.len() as u64, id);
            self.submap_poses.push(SubmapPose {
                anchor: job.key_pose,
                pose: job.key_pose,
                revision: 0,
            });
            self.current_revision = 0;
            if self.chunked {
                self.out_transforms.push(DenseSubmapTransform {
                    submap: id,
                    revision: 0,
                    pose: job.key_pose,
                });
            }
        }
        self.keyframes_in_submap += 1;
        self.dirty = true;
        self.last_key_pose = Some(job.key_pose);
        // The keyframe's cost: the work since the last one finished.
        let sample = if self.budget_steps() > 0 {
            (self.steps - self.steps_at_key) as f64
        } else {
            self.work_ms - self.work_at_key_ms
        };
        self.work_at_key_ms = self.work_ms;
        self.steps_at_key = self.steps;
        self.cost_ms = Some(match self.cost_ms {
            None => sample,
            Some(cost) => cost + COST_ALPHA * (sample - cost),
        });
        // The preview of this keyframe, at most `depth_hz` times a second.
        let due = self.config.depth_hz > 0.0
            && self
                .last_depth_ns
                .is_none_or(|last| (t_ns - last) as f64 >= 1e9 / self.config.depth_hz);
        if due {
            self.last_depth_ns = Some(t_ns);
            self.preview = Some(job.map.clone());
            self.preview_frame = job.key;
        }

        let full_submap =
            SUBMAP_KEYFRAMES > 0 && self.keyframes_in_submap >= u64::from(SUBMAP_KEYFRAMES);
        let capped = MAX_BLOCKS > 0 && self.volume.block_count() >= MAX_BLOCKS as usize;
        if full_submap || capped {
            self.start_job(MeshKind::Freeze, t_ns);
        }
    }

    /// Starts a mesh job: the volume's extraction, then the piece, then its
    /// output (an emit) or its submap (a freeze).
    fn start_job(&mut self, kind: MeshKind, t_ns: i64) {
        self.mesh_job = Some(MeshJob {
            kind,
            t_ns,
            stage: MeshStage::Begin,
        });
    }

    fn begin_extraction(&mut self) {
        self.extractor.begin(&self.volume, &extraction_config());
    }

    /// Runs the mesh job's steps: to its end without a deadline, else one
    /// step at a time until the deadline (at least one step per call).
    /// Returns whether the job is done.
    fn advance_mesh(
        &mut self,
        deadline: Option<Deadline>,
        report: &mut PushReport,
    ) -> Result<bool, String> {
        let Some(mut job) = self.mesh_job.take() else {
            return Ok(true);
        };
        let blocks = if deadline.is_some() {
            MESH_BLOCKS
        } else {
            usize::MAX
        };
        let voxel = self.config.voxel_m as f32;
        let mut first = true;
        loop {
            if !first
                && let Some(deadline) = deadline
                && deadline.admits_not(self.steps, self.mesh_step_time[job.stage as usize])
            {
                self.mesh_job = Some(job);
                return Ok(false);
            }
            first = false;
            self.steps += 1;
            let tick = std::time::Instant::now();
            let stage = job.stage;
            match job.stage {
                MeshStage::Begin => {
                    self.begin_extraction();
                    job.stage = MeshStage::Extract;
                }
                MeshStage::Extract => {
                    if self.extractor.advance(&self.volume, blocks) {
                        job.stage = MeshStage::Assemble;
                    }
                }
                MeshStage::Assemble => {
                    self.extractor.finish(&self.volume, &mut self.piece);
                    job.stage = MeshStage::Clean;
                }
                MeshStage::Clean => {
                    post_process(
                        &mut self.piece,
                        &mut Vec::new(),
                        voxel,
                        &PostConfig {
                            min_component: MIN_COMPONENT as usize,
                            ..PostConfig::default()
                        },
                    );
                    job.stage = match job.kind {
                        MeshKind::Emit => MeshStage::Join,
                        MeshKind::Freeze => MeshStage::Store,
                    };
                }
                MeshStage::Join => {
                    // The volume's chunk, if it has an anchor (a volume that
                    // was just frozen has none until its first keyframe).
                    let id = self.submaps;
                    if self.chunked && self.submap_poses.len() as u64 == id + 1 {
                        self.current_revision += 1;
                        let anchor = self.submap_poses[id as usize].anchor;
                        self.out_chunks.push(local_chunk(
                            &anchor,
                            &self.piece,
                            id,
                            self.current_revision,
                            "current",
                        ));
                    }
                    job.stage = MeshStage::Done;
                }
                MeshStage::Store => {
                    let id = self.submaps;
                    if self.chunked {
                        let anchor = self.submap_poses[id as usize].anchor;
                        self.out_chunks
                            .push(local_chunk(&anchor, &self.piece, id, 0, "frozen"));
                    }
                    self.volume.release();
                    self.extractor = MeshExtractor::new();
                    self.keyframes_in_submap = 0;
                    self.submaps += 1;
                    self.current_revision = 0;
                    job.stage = MeshStage::Done;
                }
                MeshStage::Done => {}
            }
            stage_trace(&format_args!("mesh stage, now {:?}", job.stage), tick);
            self.mesh_step_time[stage as usize] = tick.elapsed();
            report.mesh_ms += tick.elapsed().as_secs_f64() * 1e3;
            if job.stage == MeshStage::Done {
                if job.kind == MeshKind::Emit {
                    self.dirty = false;
                    self.last_mesh_ns = Some(job.t_ns);
                }
                return Ok(true);
            }
        }
    }

    /// Whether a mesh is due at `t_ns`: keyframes were integrated since the
    /// last one and `mesh_hz` allows it.
    pub fn mesh_due(&self, t_ns: i64) -> bool {
        if self.config.mesh_hz <= 0.0 || !self.dirty {
            return false;
        }
        self.last_mesh_ns
            .is_none_or(|last| (t_ns - last) as f64 >= 1e9 / self.config.mesh_hz)
    }

    /// Turns the submap chunk outputs on or off. Off, the mapper packs no
    /// chunks and queues no transforms (the full mesh is unaffected).
    pub fn set_chunked(&mut self, on: bool) {
        self.chunked = on;
    }

    /// The chunks packed since the last take (see [`set_chunked`](Self::set_chunked)).
    pub fn take_chunks(&mut self) -> Vec<DenseChunk> {
        core::mem::take(&mut self.out_chunks)
    }

    /// The submap transforms created since the last take.
    pub fn take_transforms(&mut self) -> Vec<DenseSubmapTransform> {
        core::mem::take(&mut self.out_transforms)
    }

    /// Sets a submap's world-from-submap pose (a correction: loop closure or a
    /// pose-graph update). Its revision goes up and the new transform is
    /// queued; its geometry is not resent, since the chunks stay in the anchor
    /// frame. Returns false for an unknown submap id.
    pub fn correct_submap(&mut self, submap: u64, pose: Se3Transform) -> bool {
        let Some(entry) = self.submap_poses.get_mut(submap as usize) else {
            return false;
        };
        entry.pose = pose;
        entry.revision += 1;
        if self.chunked {
            self.out_transforms.push(DenseSubmapTransform {
                submap,
                revision: entry.revision,
                pose,
            });
        }
        true
    }

    /// The submap pose of `submap` (its world-from-submap and revision).
    pub fn submap_transform(&self, submap: u64) -> Option<DenseSubmapTransform> {
        let entry = self.submap_poses.get(submap as usize)?;
        Some(DenseSubmapTransform {
            submap,
            revision: entry.revision,
            pose: entry.pose,
        })
    }

    /// The CPU volume's memory, bytes.
    pub fn volume_memory_bytes(&self) -> usize {
        self.volume.memory_bytes()
    }

    /// Bytes of mesh geometry held: the volume's last piece, which is bounded
    /// by the current submap (see [`DenseStatus::bytes`]).
    pub fn geometry_bytes(&self) -> u64 {
        mesh_bytes(&self.piece)
    }

    /// The preview of the last keyframe, if one is ready: its frame and its
    /// depth in millimetres at half the sweep size (0 = no depth).
    pub fn take_preview(&mut self, out: &mut Vec<u16>) -> Option<(u64, usize, usize)> {
        let map = self.preview.take()?;
        let mw = map.width();
        let (w, h) = (mw / 2, map.height() / 2);
        out.clear();
        out.resize(w * h, 0);
        for y in 0..h {
            let row0 = (2 * y) * mw;
            let row1 = row0 + mw;
            for x in 0..w {
                let x2 = 2 * x;
                let samples = [
                    map.depth[row0 + x2],
                    map.depth[row0 + x2 + 1],
                    map.depth[row1 + x2],
                    map.depth[row1 + x2 + 1],
                ];
                let mut sum = 0.0f32;
                let mut count = 0u32;
                for d in samples {
                    if d.is_finite() && d > 0.0 {
                        sum += d;
                        count += 1;
                    }
                }
                if count > 0 {
                    out[y * w + x] = depth_to_mm(sum / count as f32);
                }
            }
        }
        Some((self.preview_frame, w, h))
    }

    /// The tick's state counts for the timing output.
    pub fn volume_stats(&self) -> (usize, usize, u64) {
        (
            self.submaps as usize,
            self.volume.block_count(),
            self.volume.memory_bytes() as u64,
        )
    }

    pub fn keyframes(&self) -> u64 {
        self.keyframes
    }

    pub fn dropped_keyframes(&self) -> u64 {
        self.dropped_keyframes
    }

    /// Keyframes dropped with no neighbour or frame left (see `enqueue`).
    pub fn dropped_no_neighbour(&self) -> u64 {
        self.dropped_no_neighbour
    }

    /// The work queued now: keyframes waiting for their neighbours, waiting
    /// for or in their sweep, in their fill or integration, and whether a
    /// mesh job is in progress.
    pub fn queues(&self) -> [u64; 4] {
        let active = self.active.as_ref().map(|j| j.stage);
        [
            self.pending.len() as u64,
            (self.ready.len() + usize::from(active == Some(JobStage::Sweep))) as u64,
            u64::from(matches!(active, Some(JobStage::Fill | JobStage::Integrate))),
            u64::from(self.mesh_job.is_some()),
        ]
    }

    /// Keyframes waiting for their neighbours, ready, or in progress.
    pub fn pending(&self) -> u64 {
        (self.pending.len() + self.ready.len() + usize::from(self.active.is_some())) as u64
    }

    pub fn submaps(&self) -> u64 {
        self.submaps
    }
}

/// Bytes of a mesh's arrays (positions and normals f32, grey u8, triangles u32).
fn mesh_bytes(mesh: &TriangleMesh) -> u64 {
    (mesh.positions.len() * 12
        + mesh.normals.len() * 12
        + mesh.grey.len()
        + mesh.triangles.len() * 12) as u64
}

/// A mesh in submap-local coordinates: each vertex `inverse(anchor) x p`, each
/// normal rotated by the anchor's transpose, and the grey and triangles as
/// they are. Computed in f64, stored as f32 like the full mesh.
fn local_chunk(
    anchor: &Se3Transform,
    mesh: &TriangleMesh,
    submap: u64,
    revision: u64,
    kind: &'static str,
) -> DenseChunk {
    let r = anchor.rotation.m;
    let t = anchor.translation;
    let mut chunk = DenseChunk {
        submap,
        revision,
        kind,
        vertices: mesh.positions.len() as u64,
        triangles: mesh.triangles.len() as u64,
        positions: Vec::with_capacity(mesh.positions.len() * 12),
        normals: Vec::with_capacity(mesh.normals.len() * 12),
        grey: mesh.grey.clone(),
        indices: Vec::with_capacity(mesh.triangles.len() * 12),
    };
    for p in &mesh.positions {
        let d = [
            f64::from(p[0]) - t.x,
            f64::from(p[1]) - t.y,
            f64::from(p[2]) - t.z,
        ];
        for column in 0..3 {
            let v = r[0][column] * d[0] + r[1][column] * d[1] + r[2][column] * d[2];
            chunk.positions.extend_from_slice(&(v as f32).to_le_bytes());
        }
    }
    for n in &mesh.normals {
        let n = [f64::from(n[0]), f64::from(n[1]), f64::from(n[2])];
        for column in 0..3 {
            let v = r[0][column] * n[0] + r[1][column] * n[1] + r[2][column] * n[2];
            chunk.normals.extend_from_slice(&(v as f32).to_le_bytes());
        }
    }
    for tri in &mesh.triangles {
        for v in tri {
            chunk.indices.extend_from_slice(&v.to_le_bytes());
        }
    }
    chunk
}

// ---------------------------------------------------------------- the node

/// What the node builds the mapper from. A change of any of them starts the
/// volume over.
#[derive(Clone, Debug, PartialEq)]
struct BuildKey {
    config: DenseConfig,
    width: u32,
    height: u32,
}

/// `dense.map`'s state: the mapper, its build key, the run's epoch and the
/// reused outputs.
#[derive(Default)]
pub struct DenseState {
    built: Option<BuildKey>,
    /// The calibration the mapper uses (a refit replaces it in place).
    calibration: Option<Calibration>,
    mapper: Option<Box<DenseMapper>>,
    /// The run's epoch (see the module docs): set on each mapper creation or
    /// drop, from the start time at the first.
    epoch: Option<u64>,
    depths: OutputPool<DenseDepth>,
    timings: OutputPool<DenseTiming>,
    statuses: OutputPool<DenseStatus>,
    preview: Vec<u16>,
    /// The last pass of a looping replay seen (`restart_every_frames`).
    pass: Option<u64>,
}

/// The epoch's first value: the start time, masked to 63 bits.
fn start_epoch() -> u64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64);
    nanos & EPOCH_MASK
}

/// Starts a new run: the consumer drops what it holds.
fn bump_epoch(state: &mut DenseState) {
    state.epoch = Some(match state.epoch {
        None => start_epoch(),
        Some(epoch) => epoch.wrapping_add(1) & EPOCH_MASK,
    });
}

/// `dense.map`: the dense reconstruction of the posed frames, with the mesh,
/// timing and a depth preview of each tick, and the submap chunks, transforms
/// and status of the chunked output.
#[node(
    id = "eidos:dense.map",
    summary = "Dense reconstruction: keyframe plane sweeps from the posed frames, fused into a bounded TSDF with a rate-limited mesh",
    inputs("frame", "pose", "calibration", "extrinsics", config = DenseConfig),
    outputs("timing", "depth", "mesh_chunk", "transforms", "status"),
    state(DenseState),
    metrics(dense_ns = "ns")
)]
#[allow(clippy::type_complexity)]
pub fn dense_map(
    ctx: &Ctx,
    frame: &StyxFrame,
    pose: Arc<MapPose>,
    calibration: Option<&CameraCalibration>,
    extrinsics: Option<&CameraExtrinsics>,
    config: DenseConfig,
    state: &mut DenseState,
) -> Result<
    (
        Arc<DenseTiming>,
        Option<Arc<DenseDepth>>,
        Option<Arc<DenseMeshChunks>>,
        Option<Arc<DenseTransforms>>,
        Arc<DenseStatus>,
    ),
    Fault,
> {
    let _ = extrinsics;
    // Read the frame in place (no cross-plugin pyramid conversion). If Styx
    // attached a hardware ISP half-size companion (`second()`), pass it
    // directly; otherwise `DenseMapper::push_with_level1` halves lazily only
    // when a pose is present.
    // A looping replay's new pass starts the volume over: the mapper is
    // dropped, and the next tick's build starts a new epoch.
    if pass_advanced(
        &mut state.pass,
        pass_of(FrameStamp::of(frame).sequence, config.restart_every_frames),
    ) {
        state.built = None;
        state.mapper = None;
    }
    ctx.timed(DenseMapMetric::DenseNs, || {
        let frame_read = read_frame(frame).map_err(node_error)?;
        let second = frame.second();
        let level1_read = second
            .as_ref()
            .map(read_frame)
            .transpose()
            .map_err(node_error)?;
        dense_map_tick_with_level1(
            Some(ctx),
            frame_read.frame_ref(),
            level1_read.as_ref().map(|r| r.frame_ref()),
            pose,
            calibration.copied(),
            config,
            state,
        )
    })
}

/// The outputs of a `dense.map` tick: timing, depth, mesh chunks,
/// transforms and status.
pub type DenseOutputs = (
    Arc<DenseTiming>,
    Option<Arc<DenseDepth>>,
    Option<Arc<DenseMeshChunks>>,
    Option<Arc<DenseTransforms>>,
    Arc<DenseStatus>,
);

/// One tick of `dense.map` (the node's handler), callable without a graph:
/// `ctx` is the node's execution context (`None` outside a graph). `frame` is
/// a borrowed view of any frame (an Eidos lease converts).
pub fn dense_map_tick<'a>(
    ctx: Option<&Ctx>,
    frame: impl IntoFrameRef<'a>,
    pose: Arc<MapPose>,
    calibration: Option<CameraCalibration>,
    config: DenseConfig,
    state: &mut DenseState,
) -> Result<DenseOutputs, Fault> {
    dense_map_tick_with_level1(ctx, frame, None, pose, calibration, config, state)
}

fn dense_map_tick_with_level1<'a>(
    ctx: Option<&Ctx>,
    frame: impl IntoFrameRef<'a>,
    level1: Option<eidos_core::FrameRef<'a>>,
    pose: Arc<MapPose>,
    calibration: Option<CameraCalibration>,
    config: DenseConfig,
    state: &mut DenseState,
) -> Result<DenseOutputs, Fault> {
    // Read in place: the mapper reads it once, halving it into its own
    // buffer, which is the one copy.
    let frame = frame.into_frame_ref();
    let image = BorrowedLuma::from_frame_ref(frame).map_err(node_error)?;
    let l1_image = level1
        .map(BorrowedLuma::from_frame_ref)
        .transpose()
        .map_err(node_error)?;
    let t_ns = frame.timestamp_ns() as i64;

    // Prefer an explicit calibrated `calibration` input; fall back to the
    // known or self-calibrated camera intrinsics carried by `pose.camera`
    // (from `mapping.live_map`), so single-camera graphs work without needing
    // a separate calibration wire on `dense.map`.
    let camera = calibration
        .filter(CameraCalibration::is_calibrated)
        .map(|c| c.calibration())
        .or_else(|| {
            pose.camera
                .filter(|c| c.intrinsics.fx > 0.0 && c.intrinsics.fy > 0.0)
        });
    let Some(camera) = camera else {
        state.built = None;
        if state.mapper.take().is_some() {
            bump_epoch(state);
        }
        let timing = timing_output(state, 0, t_ns, "waiting", None)?;
        let status = status_output(state, 0, t_ns, None)?;
        return Ok((timing, None, None, None, status));
    };
    let key = BuildKey {
        config,
        width: image.width() as u32,
        height: image.height() as u32,
    };
    if state.built.as_ref() != Some(&key) {
        // A new config or frame size: a new mapper, so a new run.
        let mut mapper = DenseMapper::new(config, &camera, key.width as usize, key.height as usize)
            .map_err(|msg| {
                if let Some(ctx) = ctx {
                    ctx.detail(&msg);
                }
                Fault {
                    code: 1,
                    reason: "dense mapper initialization failed",
                }
            })?;
        mapper.set_chunked(true);
        state.mapper = Some(Box::new(mapper));
        state.built = Some(key);
        state.pass = None;
        state.calibration = Some(camera);
        bump_epoch(state);
    } else if state.calibration.as_ref() != Some(&camera) {
        // A refit (self-calibration): the mapper keeps its volume and its work.
        if let Some(mapper) = state.mapper.as_mut() {
            mapper.set_calibration(&camera);
        }
        state.calibration = Some(camera);
    }
    let posed = pose.estimate.as_ref().map(|e| e.reference_from_camera);
    let epoch = state.epoch.unwrap_or(0);
    let mapper = state.mapper.as_mut().expect("built above");
    mapper.set_backend_status(resolve_backend(config.backend));
    let report = mapper
        .push_with_level1(&image, l1_image.as_ref(), t_ns, posed)
        .map_err(|msg| {
            if let Some(ctx) = ctx {
                ctx.detail(&msg);
            }
            Fault {
                code: 1,
                reason: "dense mapper push failed",
            }
        })?;
    let state_name = if posed.is_some() {
        "running"
    } else {
        "no_pose"
    };
    let frame_index = mapper.frames() - 1;

    let outputs_tick = std::time::Instant::now();
    let chunks = mapper.take_chunks();
    let transforms = mapper.take_transforms();
    let mesh_ms = report.mesh_ms;

    let mesh_chunk = (!chunks.is_empty()).then(|| {
        Arc::new(DenseMeshChunks {
            frame: frame_index,
            t_ns,
            epoch,
            chunks,
        })
    });
    let transform_out = (!transforms.is_empty()).then(|| {
        Arc::new(DenseTransforms {
            frame: frame_index,
            t_ns,
            epoch,
            entries: transforms,
        })
    });

    stage_trace(&"node outputs (mesh, chunks, transforms)", outputs_tick);
    let mut depth_out = None;
    if let Some((preview_frame, w, h)) = mapper.take_preview(&mut state.preview) {
        let out = state.depths.fill(
            || Ok::<_, Fault>(DenseDepth::default()),
            |out| {
                out.frame = preview_frame;
                out.timestamp_ns = frame.timestamp_ns();
                out.sequence = frame.id();
                out.width = w as u64;
                out.height = h as u64;
                out.depth_mm.clear();
                out.depth_mm.extend_from_slice(&state.preview);
                out.kind = DEPTH_KIND_METRIC;
                Ok::<(), Fault>(())
            },
        )?;
        depth_out = Some(out);
    }

    let mapper = state.mapper.as_ref().expect("built above");
    let status_counts = (
        mapper.keyframes(),
        mapper.submaps(),
        mapper.geometry_bytes(),
        Arc::clone(&mapper.backend_detail),
        0,
    );
    let (submaps, blocks, volume_bytes) = mapper.volume_stats();
    let timing = timing_output(
        state,
        frame_index,
        t_ns,
        state_name,
        Some(TimingCounts {
            report,
            mesh_ms,
            submaps,
            blocks,
            volume_bytes,
            keyframes: mapper.keyframes(),
            dropped_keyframes: mapper.dropped_keyframes(),
            dropped_no_neighbour: mapper.dropped_no_neighbour(),
            pending: mapper.pending(),
            budget_ms: mapper.budget_ms(),
            budget_steps: u64::from(mapper.budget_steps()),
            spacing: mapper.spacing(),
            cost_ms: mapper.cost_ms(),
            arrived: mapper.arrived(),
            backend: mapper.backend().name(),
            queues: mapper.queues(),
        }),
    )?;
    let status = status_output(state, frame_index, t_ns, Some(status_counts))?;
    Ok((timing, depth_out, mesh_chunk, transform_out, status))
}

/// The tick's status: the counts and the geometry held (all zero, with the
/// epoch of the last run, while the node waits).
fn status_output(
    state: &mut DenseState,
    frame: u64,
    t_ns: i64,
    counts: Option<(u64, u64, u64, Arc<str>, u64)>,
) -> Result<Arc<DenseStatus>, Fault> {
    let epoch = state.epoch.unwrap_or(0);
    state.statuses.fill(
        || Ok::<_, Fault>(DenseStatus::default()),
        |status| {
            status.frame = frame;
            status.t_ns = t_ns;
            status.epoch = epoch;
            // One member at a time: the detail is replaced only when it changed
            // (an empty `Arc<str>` does not allocate).
            let (keyframes, submaps, bytes, detail, lost_volumes) = counts.unwrap_or_default();
            status.keyframes = keyframes;
            status.lost_volumes = lost_volumes;
            status.submaps = submaps;
            status.bytes = bytes;
            if !Arc::ptr_eq(&status.backend_detail, &detail) {
                status.backend_detail = detail;
            }
            Ok::<(), Fault>(())
        },
    )
}

struct TimingCounts {
    report: PushReport,
    mesh_ms: f64,
    submaps: usize,
    blocks: usize,
    volume_bytes: u64,
    keyframes: u64,
    dropped_keyframes: u64,
    dropped_no_neighbour: u64,
    pending: u64,
    budget_ms: f64,
    budget_steps: u64,
    spacing: u64,
    cost_ms: f64,
    arrived: u64,
    backend: &'static str,
    queues: [u64; 4],
}

fn timing_output(
    state: &mut DenseState,
    frame: u64,
    t_ns: i64,
    name: &'static str,
    counts: Option<TimingCounts>,
) -> Result<Arc<DenseTiming>, Fault> {
    state.timings.fill(
        || Ok::<_, Fault>(DenseTiming::default()),
        |timing| {
            *timing = DenseTiming {
                frame,
                t_ns,
                state: name,
                backend: BackendStatus::Cpu.name(),
                ..DenseTiming::default()
            };
            if let Some(c) = &counts {
                timing.processed = c.report.processed;
                timing.sweep_ms = c.report.sweep_ms;
                timing.fill_ms = c.report.fill_ms;
                timing.integrate_ms = c.report.integrate_ms;
                timing.dropped_blocks = c.report.dropped_blocks;
                timing.mesh_ms = c.mesh_ms;
                timing.submaps = c.submaps as u64;
                timing.blocks = c.blocks as u64;
                timing.volume_bytes = c.volume_bytes;
                timing.keyframes = c.keyframes;
                timing.dropped_keyframes = c.dropped_keyframes;
                timing.dropped_no_neighbour = c.dropped_no_neighbour;
                timing.pending = c.pending;
                timing.budget_ms = c.budget_ms;
                timing.budget_steps = c.budget_steps;
                timing.spacing = c.spacing;
                timing.cost_ms = c.cost_ms;
                timing.arrived = c.arrived;
                timing.backend = c.backend;
                timing.queued_sweeps = c.queues[1];
                timing.queued_integrations = c.queues[2];
                timing.mesh_pending = c.queues[3];
                timing.wait_ms = c.report.wait_ms;
                timing.keyframe_rate = c.keyframes as f64 / (frame as f64 + 1.0);
            }
            Ok::<(), Fault>(())
        },
    )
}
