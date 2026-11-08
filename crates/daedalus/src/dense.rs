//! The dense reconstruction as a node: `dense.map`.
//!
//! One node wraps [`DenseMapper`], the keyframe pipeline of the dense bench
//! (`dense_map_replay`): every `key_every`-th posed frame is a keyframe, its
//! depth comes from a plane sweep against up to `VIEWS` posed neighbours
//! within `WINDOW` frames, the depth is fused into a TSDF volume, and the
//! surface is meshed.
//!
//! Inputs: `frame` (`styx:framelease`, GREY), `pose` (`eidos:map_pose`, the
//! output of `mapping.live_map`, one per frame: its `pose.reference_from_camera`
//! is used when `valid`) and `calibration` (`eidos:camera_calibration`,
//! optional). Without a calibration the node waits and says so in `timing`.
//!
//! Outputs, all per tick unless noted:
//! - `timing` (`eidos:dense_timing`): the tick's work and the volume's size.
//! - `depth` (`eidos:dense_depth`, at most `depth_hz` times a second, after a
//!   keyframe): inverse depth as 8-bit bytes at half the sweep size, for a
//!   preview.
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
use std::borrow::Cow;
use std::collections::VecDeque;
use std::sync::Arc;

use daedalus::data::daedalus_type::DaedalusTypeExpr;
use daedalus::data::model::{StructField, StructFieldValue, TypeExpr, Value, ValueType};
use daedalus::data::to_value::ToValue;
use daedalus::macros::node;
use daedalus::runtime::{ExecutionContext, NodeError};
use daedalus::{DaedalusToValue, NodeConfig};
use eidos_calibration::{CameraCalibration as Calibration, Se3Transform};
use eidos_core::FrameLease;
use eidos_depth::{
    CoarseToFine, DepthMap, FamilyCombine, MAX_SWEEP_DIRECTIONS, PlaneFill, PlaneFillConfig,
    PlaneSweep, PlaneSweepConfig, SgmPaths, SweepView, downsample_halvings,
};
use eidos_reconstruction::{
    DepthImage, ExtractionConfig, IntegrationConfig, MeshExtractor, PostConfig, TriangleMesh,
    TsdfConfig, TsdfIntegrator, TsdfVolume, post_process,
};

use crate::backend::{BackendStatus, ComputeBackend, resolve_backend};
use crate::mapping::{MapPose, pose_type, pose_value};
#[cfg(feature = "gpu")]
use crate::retry::Retry;
use crate::support::{OutputPool, node_error, wait_complete};
use crate::types::CameraCalibration;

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
const WINDOW: u32 = 45;
const CAUSAL: bool = false;
const VIEWS: u32 = 2;
const HALVINGS: u32 = 2;
const COARSE_BAND: u32 = 3;
const COARSE_HALVINGS: u32 = 2;
const COARSE_PLANES: u32 = 24;
const CENSUS_RADIUS: u32 = 3;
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

/// Whether a mesh job's GPU load sizes its pieces by their cost on arrival
/// (`EIDOS_DENSE_LOAD_PIECE=fixed`: 64 blocks a piece, as before; adaptive by
/// default).
#[cfg(feature = "gpu")]
fn load_adaptive() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("EIDOS_DENSE_LOAD_PIECE").map_or(true, |v| v != "fixed"))
}

/// Blocks whose read-back voxels a push drops (see `voxels_to_drop`).
const DROP_BLOCKS: usize = 512;

/// Whether a keyframe's sweep and fill run while a mesh job's GPU load is
/// in flight (`EIDOS_DENSE_LOAD_OVERLAP=0` makes keyframes wait for the
/// whole mesh job, as before; on by default).
fn load_overlap() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("EIDOS_DENSE_LOAD_OVERLAP").map_or(true, |v| v != "0"))
}
const MAX_PENDING: u32 = 16;
const ADAPTIVE_SPACING: bool = true;

/// How far past a tick's wall-clock deadline a step may end (see
/// [`Deadline::admits_not`]): the budget plus this bounds a tick's work.
const OVERRUN: std::time::Duration = std::time::Duration::from_micros(1000);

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
    /// unit) run as with [`passed`](Self::passed); a longer one waits for
    /// the next tick rather than starting with little budget left.
    fn admits_not(self, steps: u64, expected: std::time::Duration) -> bool {
        self.passed_after(
            steps,
            std::time::Instant::now() + expected.saturating_sub(OVERRUN),
        )
    }

    /// Whether the tick is over, `steps` run so far.
    fn passed(self, steps: u64) -> bool {
        match self {
            Self::Wall(at) => std::time::Instant::now() >= at,
            Self::Steps(end) => steps >= end,
        }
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
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig, DaedalusToValue)]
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
        description = "Nearest depth swept, metres.",
        label = "Nearest depth",
        unit = "m",
        group = "Sweep",
        advanced = false,
        meta(step = 0.01)
    )]
    pub min_depth_m: f64,
    #[port(
        default = 8.0,
        min = 0.1,
        max = 1000.0,
        description = "Farthest depth swept, metres.",
        label = "Farthest depth",
        unit = "m",
        group = "Sweep",
        advanced = false,
        meta(step = 0.1)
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
        description = "Where the plane sweep runs: auto (measured on the device: the GPU if it holds the CPU's keyframe rate at less of the vision core), cpu, or gpu (the engine's GPU; the CPU when the build or the engine has none). timing.backend says which runs, status.backend_detail why.",
        label = "Compute backend",
        group = "Backend",
        advanced = false
    )]
    pub backend: ComputeBackend,
    #[port(
        default = false,
        description = "Under auto, a GPU that falls behind its measurement goes off for the run (the explicit auto-off policy). Off by default: the GPU is measured again after a backoff capped at 8 s, on one keyframe. backend cpu is the manual off.",
        label = "GPU auto-off",
        group = "Backend",
        advanced = true
    )]
    pub gpu_auto_off: bool,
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
    /// Where the sweep runs: `cpu`, `gpu`, or `cpu_no_gpu_build` /
    /// `cpu_no_adapter` when the GPU was asked for without one.
    pub backend: &'static str,
    /// The GPU time of the last keyframe swept on the GPU, submit to ready,
    /// milliseconds (0 on the CPU; seen on the next tick's poll, so an upper
    /// bound by up to a frame).
    pub gpu_ms: f64,
    /// Keyframes waiting for their sweep (or in it), keyframes in their fill
    /// or integration, and whether a mesh job is in progress, after this tick.
    pub queued_sweeps: u64,
    pub queued_integrations: u64,
    pub mesh_pending: u64,
    /// Milliseconds this tick spent blocked on the GPU (only at the stream's
    /// end or without a budget: a budgeted tick never waits).
    pub wait_ms: f64,
}

/// The inverse depth of a keyframe, 8 bits, half the sweep size
/// (`eidos:dense_depth`): near is bright, no depth is 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DenseDepth {
    pub frame: u64,
    pub width: u64,
    pub height: u64,
    pub inverse_depth: Vec<u8>,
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
    /// Why the node runs on its backend, under `auto`: the measurement's
    /// inputs and choice, or the fallback's reason (empty otherwise). Shared
    /// with the mapper, so a tick's status clones a reference, not the text.
    pub backend_detail: Arc<str>,
    /// GPU volumes lost to a GPU failure so far: each closed its submap
    /// (the mesh it had sent stays) and a fresh volume went on on the CPU.
    pub lost_volumes: u64,
}

// ---------------------------------------------------------------- type keys

fn entry(name: &str, value: Value) -> StructFieldValue {
    StructFieldValue {
        name: name.to_owned(),
        value,
    }
}

fn struct_type(fields: &[(&str, TypeExpr)]) -> TypeExpr {
    TypeExpr::Struct(
        fields
            .iter()
            .map(|(name, ty)| StructField {
                name: (*name).to_owned(),
                ty: ty.clone(),
            })
            .collect(),
    )
}

fn int() -> TypeExpr {
    TypeExpr::Scalar(ValueType::Int)
}

fn float() -> TypeExpr {
    TypeExpr::Scalar(ValueType::Float)
}

fn string_type() -> TypeExpr {
    TypeExpr::Scalar(ValueType::String)
}

fn bytes_type() -> TypeExpr {
    TypeExpr::Scalar(ValueType::Bytes)
}

fn bytes(v: &[u8]) -> Value {
    Value::Bytes(Cow::Owned(v.to_vec()))
}

fn list(item: TypeExpr) -> TypeExpr {
    TypeExpr::List(Box::new(item))
}

/// The keyed chunk and transform types carry a `u64` as an int: the epoch is
/// masked to 63 bits, so it stays non-negative.
const EPOCH_MASK: u64 = i64::MAX as u64;

impl DenseChunk {
    fn type_expr() -> TypeExpr {
        struct_type(&[
            ("submap", int()),
            ("revision", int()),
            ("kind", string_type()),
            ("vertices", int()),
            ("triangles", int()),
            ("positions", bytes_type()),
            ("normals", bytes_type()),
            ("grey", bytes_type()),
            ("indices", bytes_type()),
        ])
    }

    fn to_value(&self) -> Value {
        Value::Struct(vec![
            entry("submap", Value::Int(self.submap as i64)),
            entry("revision", Value::Int(self.revision as i64)),
            entry("kind", Value::String(Cow::Borrowed(self.kind))),
            entry("vertices", Value::Int(self.vertices as i64)),
            entry("triangles", Value::Int(self.triangles as i64)),
            entry("positions", bytes(&self.positions)),
            entry("normals", bytes(&self.normals)),
            entry("grey", bytes(&self.grey)),
            entry("indices", bytes(&self.indices)),
        ])
    }
}

impl DaedalusTypeExpr for DenseMeshChunks {
    const TYPE_KEY: &'static str = DENSE_MESH_CHUNKS_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        struct_type(&[
            ("frame", int()),
            ("t_ns", int()),
            ("epoch", int()),
            ("chunks", list(DenseChunk::type_expr())),
        ])
    }
}

impl ToValue for DenseMeshChunks {
    fn to_value(&self) -> Value {
        Value::Struct(vec![
            entry("frame", Value::Int(self.frame as i64)),
            entry("t_ns", Value::Int(self.t_ns)),
            entry("epoch", Value::Int(self.epoch as i64)),
            entry(
                "chunks",
                Value::List(self.chunks.iter().map(DenseChunk::to_value).collect()),
            ),
        ])
    }
}

impl DaedalusTypeExpr for DenseTransforms {
    const TYPE_KEY: &'static str = DENSE_TRANSFORMS_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        struct_type(&[
            ("frame", int()),
            ("t_ns", int()),
            ("epoch", int()),
            (
                "entries",
                list(struct_type(&[
                    ("submap", int()),
                    ("revision", int()),
                    ("pose", pose_type()),
                ])),
            ),
        ])
    }
}

impl ToValue for DenseTransforms {
    fn to_value(&self) -> Value {
        Value::Struct(vec![
            entry("frame", Value::Int(self.frame as i64)),
            entry("t_ns", Value::Int(self.t_ns)),
            entry("epoch", Value::Int(self.epoch as i64)),
            entry(
                "entries",
                Value::List(
                    self.entries
                        .iter()
                        .map(|e| {
                            Value::Struct(vec![
                                entry("submap", Value::Int(e.submap as i64)),
                                entry("revision", Value::Int(e.revision as i64)),
                                entry("pose", pose_value(&e.pose)),
                            ])
                        })
                        .collect(),
                ),
            ),
        ])
    }
}

impl DaedalusTypeExpr for DenseStatus {
    const TYPE_KEY: &'static str = DENSE_STATUS_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        struct_type(&[
            ("frame", int()),
            ("t_ns", int()),
            ("epoch", int()),
            ("keyframes", int()),
            ("submaps", int()),
            ("bytes", int()),
            ("backend_detail", string_type()),
            ("lost_volumes", int()),
        ])
    }
}

impl ToValue for DenseStatus {
    fn to_value(&self) -> Value {
        Value::Struct(vec![
            entry("frame", Value::Int(self.frame as i64)),
            entry("t_ns", Value::Int(self.t_ns)),
            entry("epoch", Value::Int(self.epoch as i64)),
            entry("keyframes", Value::Int(self.keyframes as i64)),
            entry("submaps", Value::Int(self.submaps as i64)),
            entry("bytes", Value::Int(self.bytes as i64)),
            entry(
                "backend_detail",
                Value::String(Cow::Owned(String::from(&*self.backend_detail))),
            ),
            entry("lost_volumes", Value::Int(self.lost_volumes as i64)),
        ])
    }
}

impl DaedalusTypeExpr for DenseTiming {
    const TYPE_KEY: &'static str = DENSE_TIMING_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        struct_type(&[
            ("frame", int()),
            ("t_ns", int()),
            ("state", string_type()),
            ("processed", int()),
            ("keyframes", int()),
            ("dropped_keyframes", int()),
            ("dropped_no_neighbour", int()),
            ("pending", int()),
            ("keyframe_rate", float()),
            ("sweep_ms", float()),
            ("fill_ms", float()),
            ("integrate_ms", float()),
            ("mesh_ms", float()),
            ("budget_ms", float()),
            ("budget_steps", int()),
            ("spacing", int()),
            ("cost_ms", float()),
            ("arrived", int()),
            ("dropped_blocks", int()),
            ("submaps", int()),
            ("blocks", int()),
            ("volume_bytes", int()),
            ("backend", string_type()),
            ("gpu_ms", float()),
            ("queued_sweeps", int()),
            ("queued_integrations", int()),
            ("mesh_pending", int()),
            ("wait_ms", float()),
        ])
    }
}

impl ToValue for DenseTiming {
    fn to_value(&self) -> Value {
        Value::Struct(vec![
            entry("frame", Value::Int(self.frame as i64)),
            entry("t_ns", Value::Int(self.t_ns)),
            entry("state", Value::String(Cow::Borrowed(self.state))),
            entry("processed", Value::Int(self.processed as i64)),
            entry("keyframes", Value::Int(self.keyframes as i64)),
            entry(
                "dropped_keyframes",
                Value::Int(self.dropped_keyframes as i64),
            ),
            entry(
                "dropped_no_neighbour",
                Value::Int(self.dropped_no_neighbour as i64),
            ),
            entry("pending", Value::Int(self.pending as i64)),
            entry("keyframe_rate", Value::Float(self.keyframe_rate)),
            entry("sweep_ms", Value::Float(self.sweep_ms)),
            entry("fill_ms", Value::Float(self.fill_ms)),
            entry("integrate_ms", Value::Float(self.integrate_ms)),
            entry("mesh_ms", Value::Float(self.mesh_ms)),
            entry("budget_ms", Value::Float(self.budget_ms)),
            entry("budget_steps", Value::Int(self.budget_steps as i64)),
            entry("spacing", Value::Int(self.spacing as i64)),
            entry("cost_ms", Value::Float(self.cost_ms)),
            entry("arrived", Value::Int(self.arrived as i64)),
            entry("dropped_blocks", Value::Int(self.dropped_blocks as i64)),
            entry("submaps", Value::Int(self.submaps as i64)),
            entry("blocks", Value::Int(self.blocks as i64)),
            entry("volume_bytes", Value::Int(self.volume_bytes as i64)),
            entry("backend", Value::String(Cow::Borrowed(self.backend))),
            entry("gpu_ms", Value::Float(self.gpu_ms)),
            entry("queued_sweeps", Value::Int(self.queued_sweeps as i64)),
            entry(
                "queued_integrations",
                Value::Int(self.queued_integrations as i64),
            ),
            entry("mesh_pending", Value::Int(self.mesh_pending as i64)),
            entry("wait_ms", Value::Float(self.wait_ms)),
        ])
    }
}

impl DaedalusTypeExpr for DenseDepth {
    const TYPE_KEY: &'static str = DENSE_DEPTH_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        struct_type(&[
            ("frame", int()),
            ("width", int()),
            ("height", int()),
            ("inverse_depth", bytes_type()),
        ])
    }
}

impl ToValue for DenseDepth {
    fn to_value(&self) -> Value {
        Value::Struct(vec![
            entry("frame", Value::Int(self.frame as i64)),
            entry("width", Value::Int(self.width as i64)),
            entry("height", Value::Int(self.height as i64)),
            entry("inverse_depth", bytes(&self.inverse_depth)),
        ])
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
/// by default, one record per step after this call). Steps that a GPU
/// path ends early are not recorded.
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
    /// Milliseconds this push spent blocked on the GPU (a sweep, an update
    /// or a mesh read waited for, at the stream's end or without a budget).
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
    /// On the GPU: the depth image is up, the walk is done, the voxel
    /// update is submitted.
    #[cfg_attr(not(feature = "gpu"), allow(dead_code))]
    uploaded: bool,
    #[cfg_attr(not(feature = "gpu"), allow(dead_code))]
    walked: bool,
    #[cfg_attr(not(feature = "gpu"), allow(dead_code))]
    submitted: bool,
    /// The sweep ran on the GPU (what `Auto`'s check judges).
    #[cfg_attr(not(feature = "gpu"), allow(dead_code))]
    gpu_swept: bool,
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
    /// The voxels the GPU updated since the last mesh read back into the
    /// CPU volume (with the volume on the GPU), then the extraction begins.
    Load,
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
/// Entries (blocks or seams) of the GPU volume a mesh job's load writes
/// into the CPU volume in its first step; later steps are sized by their
/// cost.
#[cfg(feature = "gpu")]
const LOAD_PIECE: usize = 64;
/// A step's piece at most, entries.
#[cfg(feature = "gpu")]
const LOAD_PIECE_MAX: usize = 1024;
/// A read's bytes at most (the packed reads' host-cached buffer): a load
/// reads its entries in as few reads as fit, and writes them a piece a step.
#[cfg(feature = "gpu")]
const LOAD_MAX_BYTES: usize = crate::gpu::GATHER_MAX_BLOCKS * crate::gpu::BLOCK_BYTES as usize;

/// The warm-up's blank update: a scratch volume and integrator, a blank
/// depth image, and its step.
#[cfg(feature = "gpu")]
struct DryIntegrate {
    volume: TsdfVolume,
    integrator: TsdfIntegrator,
    depth: Vec<f32>,
    weight: Vec<f32>,
    grey: Vec<u8>,
    stage: u8,
}

/// Rows of the integrator's ray table made per warm-up step.
#[cfg(feature = "gpu")]
const WARM_RAY_ROWS: usize = 40;

/// The extraction's settings.
fn extraction_config() -> ExtractionConfig {
    ExtractionConfig {
        min_weight: MIN_WEIGHT as f32,
    }
}

/// A mesh job's read of the GPU volume: the voxels the extraction reads,
/// each entry's first byte in the packed reads (and the end), the entries
/// of the read in flight or arrived (`entry..read_end`, from `read_start`),
/// the piece written into the CPU volume a step (`entry..end`), and
/// scratch kept between loads.
#[cfg(feature = "gpu")]
impl GpuLoad {
    /// Starts the next read on the GPU: whole entries from `entry`, at
    /// least one, as many as fit [`LOAD_MAX_BYTES`]. One read is the whole
    /// load unless it is larger: it is packed and copied before the next
    /// keyframe's sweep reaches the GPU's queue, not behind it.
    fn issue(
        &mut self,
        gpu: &mut crate::gpu::GpuTsdf,
        readback: &mut crate::gpu::Readback,
    ) -> Result<(), String> {
        let entries = self.offsets.len() - 1;
        let start = self.offsets[self.entry];
        let fit = self.offsets[self.entry + 1..].partition_point(|&o| o - start <= LOAD_MAX_BYTES);
        let end = self.entry + fit.max(1);
        debug_assert!(end <= entries);
        self.read_start = self.entry;
        self.read_end = end;
        let blocks = self.reads.blocks.len();
        let (b0, b1) = (self.entry.min(blocks), end.min(blocks));
        let (s0, s1) = (self.entry.max(blocks) - blocks, end.max(blocks) - blocks);
        let len = gpu.read_entries(
            &self.reads.blocks[b0..b1],
            &self.reads.seams[s0..s1],
            &self.lens[s0..s1],
            readback,
        )?;
        debug_assert_eq!(len, self.offsets[end] - start);
        Ok(())
    }
}

#[cfg(feature = "gpu")]
#[derive(Default)]
struct GpuLoad {
    reads: eidos_reconstruction::MeshReads,
    offsets: Vec<usize>,
    lens: Vec<u32>,
    cache: std::collections::HashMap<u32, u32>,
    entry: usize,
    end: usize,
    read_start: usize,
    read_end: usize,
    bytes: Vec<u8>,
    words: Vec<u32>,
    local: Vec<u16>,
    ids: Vec<u32>,
    /// The piece size now, entries (0: [`LOAD_PIECE`]): sized so a piece's
    /// arrival costs the vision core about [`LOAD_TARGET_MS`].
    piece: usize,
}

/// The vision core's time a mesh load's piece should cost on arrival (its
/// copy out of the readback and into the CPU volume), ms.
#[cfg(feature = "gpu")]
const LOAD_TARGET_MS: f64 = 0.8;

/// What a load step did.
#[cfg_attr(not(feature = "gpu"), allow(dead_code))]
enum LoadStep {
    /// A piece is on its way.
    Waiting,
    Done,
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

/// One imported reference checked by the frame import's test hook
/// ([`DenseMapper::check_frame_imports`]).
#[cfg(all(feature = "gpu", target_os = "linux"))]
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq)]
pub struct FrameImportCheck {
    /// The keyframe (its frame index).
    pub key: u64,
    /// The pixels that differ from the CPU's half, and of how many; or the
    /// readback's error.
    pub differ: Result<(usize, usize), String>,
}

/// A GPU part of `dense.map` that can fail and is tried again: the fault
/// injection of the tests ([`DenseMapper::inject_gpu_faults`]) and the tries
/// counted per part ([`DenseMapper::gpu_tries`]).
#[cfg(feature = "gpu")]
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuPart {
    /// [`ComputeBackend::Auto`]'s probe at the setup.
    Probe = 0,
    /// A keyframe's sweep on the GPU.
    Sweep = 1,
    /// The GPU volume's making.
    VolumeBuild = 2,
    /// A keyframe's update of the GPU volume.
    VolumeUpdate = 3,
}

#[cfg(feature = "gpu")]
const GPU_PARTS: usize = 4;

/// The failed GPU parts of a mapper and their backoff (see `crate::retry`):
/// a failed part is tried again while the CPU serves, never given up.
#[cfg(feature = "gpu")]
#[derive(Default)]
struct GpuHealth {
    /// The engine's GPU context failing to come up (`ctx.gpu()`).
    context: Retry,
    probe: Retry,
    sweep: Retry,
    volume: Retry,
    /// `Auto`'s fallback: the GPU fell behind its measurement; measured
    /// again after this backoff, on one keyframe (`trial`).
    slow: Retry,
    trial: bool,
    /// Trials of a slow GPU so far.
    trials: u64,
    /// Keyframes the GPU swept slower than its measurement allows.
    slow_keyframes: u64,
    /// GPU volumes lost (their submap closed, a fresh volume on the CPU).
    lost_volumes: u64,
    /// Failures still to inject per part (tests), and the tries per part.
    inject: [u32; GPU_PARTS],
    tries: [u64; GPU_PARTS],
    /// The GPU sweep time the tests make every keyframe take, ms (0: the
    /// measured one).
    inject_sweep_ms: f64,
}

#[cfg(feature = "gpu")]
impl GpuHealth {
    /// One try of `part`: counted, and failed while failures are injected.
    fn try_part(&mut self, part: GpuPart) -> Result<(), String> {
        self.tries[part as usize] += 1;
        let left = &mut self.inject[part as usize];
        if *left > 0 {
            *left -= 1;
            return Err(format!("injected {part:?} fault"));
        }
        Ok(())
    }
}

/// Posed frames this far apart (metres) are kept in the sparse neighbour ring,
/// the newest `SPARSE_KEPT` of them.
const SPARSE_M: f64 = 0.10;
const SPARSE_KEPT: usize = 64;
/// A keyframe is novel (preferred) when its view is this far from the last
/// keyframe's, in metres or degrees.
const NOVEL_M: f64 = 0.05;
/// A keyframe is queued only once the camera has moved this far (metres) from
/// the last keyframe: the nearest neighbour `pick` accepts is this far away,
/// so a camera parked closer than this has no neighbour to sweep against.
const MIN_BASELINE_M: f64 = 0.10;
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
    /// Steps run so far (keyframe and mesh steps, GPU warm-up pieces), and at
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
    /// Where the sweep runs, and the GPU sweep when it is the GPU (the
    /// node sets both: `set_gpu`).
    backend: BackendStatus,
    #[cfg(feature = "gpu")]
    gpu: Option<Box<crate::gpu::GpuSweep>>,
    /// The volume's voxels on the GPU (their update too), and the mesher's
    /// read of them in progress.
    #[cfg(feature = "gpu")]
    gpu_tsdf: Option<Box<crate::gpu::GpuTsdf>>,
    #[cfg(feature = "gpu")]
    gpu_load: Option<Box<GpuLoad>>,
    /// [`ComputeBackend::Auto`] chose the CPU by its measurement (or a
    /// software adapter), or the explicit `gpu_auto_off` policy turned the
    /// GPU off: the sweep stays on the CPU. Never set by a failure (a failed
    /// part is tried again: `health`).
    #[cfg(feature = "gpu")]
    gpu_declined: bool,
    /// The GPU sweep parked by `Auto`'s fallback while the GPU falls behind,
    /// kept built so its trial after the backoff makes nothing.
    #[cfg(feature = "gpu")]
    gpu_spare: Option<Box<crate::gpu::GpuSweep>>,
    /// The failed GPU parts, their backoff, and the counts of it.
    #[cfg(feature = "gpu")]
    health: GpuHealth,
    /// [`ComputeBackend::Auto`]: the probe's result once measured, the slow
    /// keyframes in a row against it, the volume to leave the GPU at the next
    /// freeze, and the inputs for the status.
    #[cfg(feature = "gpu")]
    gpu_probe: Option<crate::gpu::probe::ProbeResult>,
    #[cfg(feature = "gpu")]
    auto_decided: bool,
    #[cfg(feature = "gpu")]
    gpu_slow: u32,
    #[cfg(feature = "gpu")]
    gpu_fallback: bool,
    backend_detail: Arc<str>,
    #[cfg(feature = "gpu")]
    gpu_tsdf_due: bool,
    /// The GPU state is all built (no more warm-up pieces).
    #[cfg(feature = "gpu")]
    gpu_warm: bool,
    /// The warm-up's blank update in progress, and whether it ran.
    #[cfg(feature = "gpu")]
    gpu_dry: Option<Box<DryIntegrate>>,
    #[cfg(feature = "gpu")]
    gpu_dry_done: bool,
    #[cfg(feature = "gpu")]
    gpu_reads: GpuLoad,
    #[cfg(feature = "gpu")]
    gpu_readback: crate::gpu::Readback,
    /// The GPU time of the last keyframe swept there, ms.
    gpu_ms: f64,
    /// The frame import's test hook (see [`DenseMapper::check_frame_imports`]):
    /// each imported reference against the CPU's half, when on.
    #[cfg(all(feature = "gpu", target_os = "linux"))]
    import_checks: Option<Vec<FrameImportCheck>>,
    /// Milliseconds the mesh load blocked on its readback since the last
    /// push's report.
    load_wait_ms: f64,
    /// The last frame's time and the frame period seen (ms, 0 until two
    /// frames came), for the GPU's keyframe spacing.
    last_t_ns: Option<i64>,
    frame_ms: f64,
    /// The mesh job's last step ended waiting on the GPU (its load).
    mesh_waiting: bool,
    /// The last time a step of each mesh stage and keyframe stage took
    /// (see [`Deadline::admits_not`]).
    mesh_step_time: [std::time::Duration; MESH_STAGES],
    job_step_time: [std::time::Duration; JOB_STAGES],
    /// The GPU setup's time, ms (0 until it ran; see `gpu_setup`).
    setup_ms: f64,
    /// The voxels a mesh read back are still being dropped, a step a push
    /// (`DROP_BLOCKS` blocks each).
    voxels_to_drop: bool,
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

/// Up to `count` candidates, each 10 to 80 cm from the keyframe and within 25
/// degrees of its view, the ones nearest 35 cm away first (as the bench).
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
            ((0.10..=0.80).contains(&d) && angle(pose) < 25.0).then_some(((d - 0.35).abs(), *frame))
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
    out.shrink_to_fit();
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
            directions[0] = Some([0.0, 1.0, 0.0]);
        }
        let sweep = PlaneSweep::new(PlaneSweepConfig {
            min_depth: config.min_depth_m,
            max_depth: config.max_depth_m,
            planes: config.planes as usize,
            census_radius: CENSUS_RADIUS as usize,
            cost_radius: 2,
            p2: 240,
            min_margin: 0.25,
            directions,
            opposite: config.sweep_opposite,
            combine: FamilyCombine::Cost,
            paths: Some(SgmPaths::Four),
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
            #[cfg(feature = "gpu")]
            gpu: None,
            #[cfg(feature = "gpu")]
            gpu_tsdf: None,
            #[cfg(feature = "gpu")]
            gpu_load: None,
            #[cfg(feature = "gpu")]
            gpu_declined: false,
            #[cfg(feature = "gpu")]
            gpu_spare: None,
            #[cfg(feature = "gpu")]
            health: GpuHealth::default(),
            #[cfg(feature = "gpu")]
            gpu_probe: None,
            #[cfg(feature = "gpu")]
            auto_decided: false,
            #[cfg(feature = "gpu")]
            gpu_slow: 0,
            #[cfg(feature = "gpu")]
            gpu_fallback: false,
            backend_detail: Arc::default(),
            #[cfg(feature = "gpu")]
            gpu_tsdf_due: false,
            #[cfg(feature = "gpu")]
            gpu_warm: false,
            #[cfg(feature = "gpu")]
            gpu_dry: None,
            #[cfg(feature = "gpu")]
            gpu_dry_done: false,
            #[cfg(feature = "gpu")]
            gpu_reads: Default::default(),
            #[cfg(feature = "gpu")]
            gpu_readback: crate::gpu::Readback::new(),
            gpu_ms: 0.0,
            #[cfg(all(feature = "gpu", target_os = "linux"))]
            import_checks: None,
            load_wait_ms: 0.0,
            last_t_ns: None,
            frame_ms: 0.0,
            mesh_waiting: false,
            mesh_step_time: [std::time::Duration::ZERO; MESH_STAGES],
            job_step_time: [std::time::Duration::ZERO; JOB_STAGES],
            setup_ms: 0.0,
            voxels_to_drop: false,
        })
    }

    /// Where the sweep runs (`cpu` unless the node gave a GPU).
    pub fn backend(&self) -> BackendStatus {
        self.backend
    }

    /// The GPU time of the last keyframe swept on the GPU, submit to ready,
    /// milliseconds (0 on the CPU).
    pub fn gpu_ms(&self) -> f64 {
        self.gpu_ms
    }

    /// Halves the camera frame of keyframe `key` (this tick's frame) into the
    /// sweep's reference on the GPU, from its dmabuf (`imports`); frames
    /// without one keep the copy path (see `gpu::frame_ref`).
    #[cfg(all(feature = "gpu", target_os = "linux"))]
    pub fn import_frame(
        &mut self,
        key: u64,
        frame: &Arc<FrameLease>,
        imports: &daedalus::gpu::GpuFrameImports,
    ) {
        let Some(gpu) = self.gpu.as_mut() else {
            return;
        };
        let shared = daedalus::transport::SharedFrame::new(frame.clone());
        // Never waits: a frame still being written, or not in a dmabuf, takes
        // the copy path.
        let Ok(input) = imports.import(&shared, std::time::Duration::ZERO) else {
            return;
        };
        let (width, height) = (self.width, self.height);
        if let Err(e) = gpu.import_reference(key, input, width, height) {
            crate::gpu::trace(
                &format_args!("frame import: {e}"),
                std::time::Instant::now(),
            );
        }
    }

    /// Test hook: from now on, each keyframe whose sweep takes its reference
    /// from the imported frame first reads that reference back (blocking)
    /// and compares it with the CPU's half ([`Self::frame_import_checks`]).
    /// Never on in deployment.
    #[cfg(all(feature = "gpu", target_os = "linux"))]
    #[doc(hidden)]
    pub fn check_frame_imports(&mut self) {
        self.import_checks.get_or_insert_with(Vec::new);
    }

    /// The checks [`Self::check_frame_imports`] recorded, in keyframe order.
    #[cfg(all(feature = "gpu", target_os = "linux"))]
    #[doc(hidden)]
    pub fn frame_import_checks(&self) -> &[FrameImportCheck] {
        self.import_checks.as_deref().unwrap_or_default()
    }

    /// The GPU setup's time, ms (0 until it ran, and on the CPU).
    pub fn setup_ms(&self) -> f64 {
        self.setup_ms
    }

    /// [`ComputeBackend::Auto`] on `device`: decided once, by the probe on
    /// the frame `grey` (the whole frame's luma; see `gpu::probe`), then as
    /// [`set_gpu`](Self::set_gpu) on every tick while the GPU holds up. A
    /// probe that fails is tried again after its backoff (`crate::retry`),
    /// the CPU sweeping meanwhile.
    #[cfg(feature = "gpu")]
    pub fn set_gpu_auto(&mut self, device: &crate::gpu::GpuDevice, grey: &BorrowedLuma<'_>) {
        let now = self.clock_ns();
        if !self.auto_decided && self.health.probe.due(now) {
            let share = crate::gpu::probe::core_share(self.budget_ms());
            let chosen = if device.is_software() {
                self.note_backend(format!("software adapter {}", device.info.name));
                Some(false)
            } else {
                let retried = self.health.probe.failing();
                match self
                    .health
                    .try_part(GpuPart::Probe)
                    .and_then(|()| self.run_probe(device, grey))
                {
                    Ok(probe) => {
                        let gpu = probe.times.prefers_gpu(share);
                        self.health.probe.recovered();
                        let detail = probe.describe(share);
                        self.note_backend(if retried {
                            format!("probe recovered: {detail}")
                        } else {
                            detail
                        });
                        self.gpu_probe = Some(probe);
                        Some(gpu)
                    }
                    Err(e) => {
                        let wait = self.health.probe.failed(now);
                        self.note_backend(format!(
                            "probe failed (try {}): {e}; the CPU sweeps, the probe runs again in {wait} ms",
                            self.health.probe.failures()
                        ));
                        self.backend = BackendStatus::CpuGpuFault;
                        None
                    }
                }
            };
            if let Some(gpu) = chosen {
                self.auto_decided = true;
                if !gpu {
                    self.gpu_declined = true;
                    self.backend = BackendStatus::CpuMeasured;
                }
            }
        }
        if self.auto_decided && !self.gpu_declined {
            self.set_gpu(Some(device));
        }
    }

    /// The mapper's clock: the last frame's time (ns, 0 before the first).
    #[cfg(feature = "gpu")]
    fn clock_ns(&self) -> i64 {
        self.last_t_ns.unwrap_or(0)
    }

    /// Test hook: the next `failures` tries of `part` fail (as a lost device
    /// or a driver error would), the ones after succeed.
    #[cfg(feature = "gpu")]
    #[doc(hidden)]
    pub fn inject_gpu_faults(&mut self, part: GpuPart, failures: u32) {
        self.health.inject[part as usize] = failures;
    }

    /// Test hook: every keyframe swept on the GPU from now on counts as
    /// taking `ms` there (0: the measured time), for `Auto`'s fallback.
    #[cfg(feature = "gpu")]
    #[doc(hidden)]
    pub fn inject_gpu_sweep_ms(&mut self, ms: f64) {
        self.health.inject_sweep_ms = ms;
    }

    /// Tries of `part` so far, the injected failures included.
    #[cfg(feature = "gpu")]
    #[doc(hidden)]
    pub fn gpu_tries(&self, part: GpuPart) -> u64 {
        self.health.tries[part as usize]
    }

    /// Keyframes the GPU swept slower than `Auto`'s measurement allows.
    #[cfg(feature = "gpu")]
    pub fn slow_gpu_keyframes(&self) -> u64 {
        self.health.slow_keyframes
    }

    /// Trials of a GPU that fell behind (`Auto` measuring it again).
    #[cfg(feature = "gpu")]
    #[doc(hidden)]
    pub fn gpu_trials(&self) -> u64 {
        self.health.trials
    }

    /// GPU volumes lost to a GPU failure: each closed its submap, and a fresh
    /// volume went on on the CPU.
    pub fn lost_volumes(&self) -> u64 {
        #[cfg(feature = "gpu")]
        {
            self.health.lost_volumes
        }
        #[cfg(not(feature = "gpu"))]
        {
            0
        }
    }

    #[cfg(feature = "gpu")]
    fn run_probe(
        &mut self,
        device: &crate::gpu::GpuDevice,
        grey: &BorrowedLuma<'_>,
    ) -> Result<crate::gpu::probe::ProbeResult, String> {
        let (mut half, mut scratch) = (Vec::new(), Vec::new());
        halve(
            grey.data(),
            self.width,
            self.height,
            grey.stride(),
            HALVINGS as usize,
            &mut half,
            &mut scratch,
        )?;
        let (w, h) = (self.width >> HALVINGS, self.height >> HALVINGS);
        crate::gpu::probe::probe(
            device,
            device.pipeline_cache_path().as_deref(),
            crate::gpu::probe::core_share(self.budget_ms()),
            self.sweep.config(),
            &self.half,
            &half,
            (w, h),
            &self.integrator,
            &self.volume,
        )
    }

    /// [`set_gpu_auto`](Self::set_gpu_auto) with `probe` as its measurement
    /// (tests: the fallback, from times the GPU cannot hold).
    #[doc(hidden)]
    #[cfg(feature = "gpu")]
    pub fn set_gpu_probed(
        &mut self,
        device: &crate::gpu::GpuDevice,
        probe: crate::gpu::probe::ProbeResult,
    ) {
        self.auto_decided = true;
        self.gpu_probe = Some(probe);
        self.set_gpu(Some(device));
    }

    /// Stores this mapper's probe beside `device`'s pipeline cache, noisy or
    /// not (tests: a warm start without depending on a quiet machine).
    #[doc(hidden)]
    #[cfg(feature = "gpu")]
    pub fn store_gpu_probe(&self, device: &crate::gpu::GpuDevice) {
        if let (Some(probe), Some(cache)) = (self.gpu_probe.as_ref(), device.pipeline_cache_path())
        {
            crate::gpu::probe::store_probe(
                device,
                &cache,
                self.sweep.config(),
                (self.width >> HALVINGS, self.height >> HALVINGS),
                probe,
            );
        }
    }

    /// The plane sweep's config (what `gpu::probe::choose_variant`
    /// takes for this node).
    pub fn sweep_config(&self) -> PlaneSweepConfig {
        *self.sweep.config()
    }

    /// Reads the engine's GPU context with `read`, under the failure policy.
    /// `Ok(Some(answer))` is the context's answer. A failure is noted and
    /// counted in the backoff; for `backend = gpu` it is the node's error
    /// (the graph backs the node off and runs it again), under `auto` the
    /// tick goes on on the CPU (`Ok(None)`) and `read` runs again only once
    /// the backoff has passed.
    #[cfg(feature = "gpu")]
    #[doc(hidden)]
    pub fn read_engine_gpu<T>(
        &mut self,
        backend: ComputeBackend,
        now_ns: i64,
        read: impl FnOnce() -> Result<Option<T>, NodeError>,
    ) -> Result<Option<Option<T>>, NodeError> {
        let required = backend == ComputeBackend::Gpu;
        if !required && !self.health.context.due(now_ns) {
            return Ok(None);
        }
        match read() {
            Ok(answer) => {
                if self.health.context.recovered() {
                    self.note_backend("GPU context recovered".into());
                }
                Ok(Some(answer))
            }
            Err(error) => {
                let wait = self.health.context.failed(now_ns);
                self.backend = BackendStatus::CpuGpuFault;
                self.note_backend(format!(
                    "GPU context failed (try {}): {error}; asked again in {wait} ms",
                    self.health.context.failures()
                ));
                if required { Err(error) } else { Ok(None) }
            }
        }
    }

    /// Why the node runs where it does, for its status (and stderr, once).
    #[cfg(feature = "gpu")]
    fn note_backend(&mut self, detail: String) {
        #[allow(clippy::print_stderr)]
        {
            eprintln!("eidos dense backend: {detail}");
        }
        // Only on a change (the decision, a fallback, a failure, a retry, a
        // recovery: a retry at most every `Retry::CAP_MS`); each tick's
        // status shares it.
        self.backend_detail = Arc::from(detail);
    }

    /// Whether the sweep runs on the GPU now.
    #[cfg(all(feature = "gpu", target_os = "linux"))]
    fn gpu_sweeps(&self) -> bool {
        self.gpu.is_some()
    }

    /// Why the node runs where it does (empty unless it measured).
    pub fn backend_detail(&self) -> &str {
        &self.backend_detail
    }

    /// [`ComputeBackend::Auto`], after a keyframe finished (`gpu_swept`: on
    /// the GPU): three in a row at which the GPU's measured time no longer
    /// satisfies the rule the probe chose it by send the sweep to the CPU at
    /// once, and the volume at the next freeze (moving a filled volume would
    /// stall for its whole read). The GPU is measured again after a capped
    /// backoff, on its first keyframe alone (a slow GPU costs one slow
    /// keyframe a try); with [`DenseConfig::gpu_auto_off`] it stays off.
    #[cfg(feature = "gpu")]
    fn check_auto(&mut self, gpu_swept: bool) {
        let Some(mut times) = self.gpu_probe.as_ref().map(|p| p.times) else {
            return;
        };
        if !gpu_swept || self.gpu.is_none() || self.gpu_ms <= 0.0 {
            return;
        }
        times.gpu_sweep_ms = if self.health.inject_sweep_ms > 0.0 {
            self.health.inject_sweep_ms
        } else {
            self.gpu_ms
        };
        if let Some(tsdf) = self.gpu_tsdf.as_ref() {
            times.gpu_update_ms = tsdf.gpu_ms();
        }
        let share = crate::gpu::probe::core_share(self.budget_ms());
        if times.prefers_gpu(share) {
            self.gpu_slow = 0;
            if std::mem::take(&mut self.health.trial) {
                self.health.slow.recovered();
                // The volume stays (or comes back at the next freeze).
                self.gpu_fallback = false;
                self.backend = BackendStatus::Gpu;
                self.note_backend(format!(
                    "recovered: sweep {:.1} ms + update {:.1} ms on the GPU hold the rule again; t_cpu {:.1} ms",
                    times.gpu_sweep_ms,
                    times.gpu_update_ms,
                    times.t_cpu()
                ));
            }
            return;
        }
        self.health.slow_keyframes += 1;
        self.gpu_slow += 1;
        if self.gpu_slow < 3 && !self.health.trial {
            return;
        }
        self.gpu_slow = 0;
        self.health.trial = false;
        self.gpu_fallback = true;
        self.backend = BackendStatus::CpuFallback;
        let why = format!(
            "fallback: sweep {:.1} ms + update {:.1} ms on the GPU no longer hold the rule; t_cpu {:.1} ms",
            times.gpu_sweep_ms,
            times.gpu_update_ms,
            times.t_cpu()
        );
        if self.config.gpu_auto_off {
            // The explicit policy: off for this run.
            self.gpu = None;
            self.gpu_declined = true;
            self.note_backend(format!("{why}; off (gpu_auto_off)"));
        } else {
            // Parked, built: the trial after the backoff makes nothing.
            self.gpu_spare = self.gpu.take();
            let wait = self.health.slow.failed(self.clock_ns());
            self.note_backend(format!("{why}; measured again in {wait} ms"));
        }
    }

    /// Records where the sweep was asked to run and could not (the CPU
    /// fallbacks of [`BackendStatus`]); the sweep stays on the CPU.
    pub fn set_backend_status(&mut self, status: BackendStatus) {
        if !status.is_gpu() {
            self.backend = status;
            #[cfg(feature = "gpu")]
            {
                if self.health.context.failing() {
                    self.backend = BackendStatus::CpuGpuFault;
                }
                self.gpu = None;
                self.gpu_spare = None;
            }
        }
    }

    /// Sweeps the keyframes from the next one on with the GPU sweep on
    /// `device` ([`crate::gpu::GpuSweep`]: the same depth as the CPU's, to
    /// within a plane step), or on the CPU with `None`. A keyframe whose
    /// sweep the GPU cannot run (more views than it keeps) is swept on the
    /// CPU. A keyframe in progress finishes where it began. Called every
    /// tick (as the node does): the first call builds the sweep's GPU state,
    /// the next the volume's (one set of pipelines a tick), while the
    /// volume is still empty. A GPU part that failed is made again here once
    /// its backoff has passed (`crate::retry`), the CPU serving meanwhile.
    #[cfg(feature = "gpu")]
    pub fn set_gpu(&mut self, device: Option<&crate::gpu::GpuDevice>) {
        let now = self.clock_ns();
        match device {
            Some(device) if self.gpu.is_none() => {
                if self.gpu_declined {
                    return;
                }
                if self.gpu_spare.is_some() {
                    // `Auto`'s fallback: the parked sweep's trial, once due.
                    if self.health.slow.due(now) {
                        self.gpu = self.gpu_spare.take();
                        self.health.trial = true;
                        self.health.trials += 1;
                        self.backend = BackendStatus::Gpu;
                        self.note_backend(format!(
                            "measuring the GPU again (try {}): its next keyframe decides",
                            self.health.slow.failures()
                        ));
                    }
                    return;
                }
                if !self.health.sweep.due(now) {
                    return;
                }
                if self.health.sweep.failing() {
                    self.note_backend(format!(
                        "GPU sweep tried again (try {})",
                        self.health.sweep.failures() + 1
                    ));
                }
                // Its pipelines and buffers are built a piece an idle tick
                // (`warm_gpu`), or at the first keyframe's submit.
                self.gpu = Some(Box::new(match self.gpu_probe.as_ref() {
                    Some(probe) => crate::gpu::GpuSweep::deferred_variant(
                        device,
                        *self.sweep.config(),
                        probe.variant,
                    ),
                    None => crate::gpu::GpuSweep::deferred(
                        device,
                        *self.sweep.config(),
                        crate::gpu::SweepForm::for_device(device),
                    ),
                }));
                self.gpu_warm = false;
                self.backend = BackendStatus::Gpu;
                // The volume's GPU state on the next call: one set of
                // pipelines built a tick.
                self.gpu_tsdf_due = self.gpu_tsdf.is_none() && self.volume.block_count() == 0;
                if crate::gpu::setup_blocking() {
                    // The setup builds it all on this tick.
                    self.set_gpu(Some(device));
                }
            }
            Some(device) => {
                // The volume moves to the GPU while it is empty: one already
                // holding blocks stays on the CPU (until its freeze). A
                // volume that failed to be made is tried again while the
                // volume is empty, once its backoff has passed.
                let wanted = std::mem::take(&mut self.gpu_tsdf_due) || self.health.volume.failing();
                if wanted
                    && self.gpu_tsdf.is_none()
                    && self.volume.block_count() == 0
                    && self.health.volume.due(now)
                {
                    let form = self.gpu_probe.as_ref().map_or_else(
                        || crate::gpu::SweepForm::for_device(device),
                        |probe| probe.variant.form,
                    );
                    let retried = self.health.volume.failing();
                    match self
                        .health
                        .try_part(GpuPart::VolumeBuild)
                        .and_then(|()| crate::gpu::GpuTsdf::deferred(device, form))
                    {
                        Ok(tsdf) => {
                            self.gpu_tsdf = Some(Box::new(tsdf));
                            // Its pipelines warm a piece an idle tick.
                            self.gpu_warm = false;
                            self.gpu_dry_done = false;
                            if retried {
                                self.note_backend("GPU volume made again".to_string());
                            }
                        }
                        Err(e) => {
                            let wait = self.health.volume.failed(now);
                            self.note_backend(format!(
                                "GPU volume not made (try {}): {e}; the volume stays on the CPU, tried again in {wait} ms while it is empty",
                                self.health.volume.failures()
                            ));
                        }
                    }
                    // No CPU copy of the voxels: the mesher reads the blocks
                    // it needs back from the GPU, and drops them after.
                    self.volume.set_voxels_elsewhere(self.gpu_tsdf.is_some());
                }
            }
            None => {
                self.gpu = None;
                self.gpu_spare = None;
                self.backend = BackendStatus::Cpu;
            }
        }
    }

    /// A GPU sweep failed (`error`): its GPU state is dropped, the keyframe
    /// is swept on the CPU, and the sweep is made again after its backoff.
    #[cfg(feature = "gpu")]
    fn lose_gpu_sweep(&mut self, error: &str) {
        self.gpu = None;
        self.gpu_spare = None;
        self.health.trial = false;
        self.gpu_warm = false;
        self.backend = BackendStatus::CpuGpuFault;
        let wait = self.health.sweep.failed(self.clock_ns());
        self.note_backend(format!(
            "GPU sweep failed (try {}): {error}; the CPU sweeps, the GPU tried again in {wait} ms",
            self.health.sweep.failures()
        ));
    }

    /// The GPU volume failed (`error`): its voxels, on the GPU only, are lost.
    /// Its submap is closed (the mesh it published stays), a fresh volume
    /// goes on on the CPU, and the GPU volume is made again while the volume
    /// is empty (a freeze) once its backoff has passed. A mesh job on the
    /// lost volume is dropped.
    #[cfg(feature = "gpu")]
    fn lose_gpu_volume(&mut self, error: &str) {
        self.gpu_tsdf = None;
        if let Some(load) = self.gpu_load.take() {
            self.gpu_reads = *load;
        }
        self.gpu_dry = None;
        self.gpu_dry_done = false;
        self.gpu_readback = crate::gpu::Readback::new();
        self.mesh_job = None;
        self.mesh_waiting = false;
        // The submap is closed: the next keyframe anchors a new one.
        if self.keyframes_in_submap > 0 {
            self.submaps += 1;
        }
        self.volume.release();
        self.volume.set_voxels_elsewhere(false);
        self.voxels_to_drop = false;
        self.extractor = MeshExtractor::new();
        self.keyframes_in_submap = 0;
        self.current_revision = 0;
        self.dirty = false;
        self.gpu_tsdf_due = false;
        self.health.lost_volumes += 1;
        let wait = self.health.volume.failed(self.clock_ns());
        self.note_backend(format!(
            "GPU volume lost (try {}): {error}; its submap closed, a fresh volume on the CPU, the GPU volume tried again in {wait} ms",
            self.health.volume.failures()
        ));
    }

    /// A GPU volume update finished: a failing volume has recovered.
    #[cfg(feature = "gpu")]
    fn gpu_volume_ok(&mut self) {
        if self.health.volume.recovered() {
            self.note_backend("GPU volume recovered".to_string());
        }
    }

    /// Whether the volume's voxels are on the GPU.
    pub fn volume_on_gpu(&self) -> bool {
        #[cfg(feature = "gpu")]
        {
            self.gpu_tsdf.is_some()
        }
        #[cfg(not(feature = "gpu"))]
        {
            false
        }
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
        ((cost / self.budget_units()).ceil() as u64)
            .max(every)
            .max(self.gpu_spacing())
    }

    /// Whether the GPU node has a keyframe waiting already (see
    /// `keyframe_due`).
    fn gpu_queue_full(&self) -> bool {
        #[cfg(feature = "gpu")]
        if self.gpu.is_some() {
            return self.pending.len() + self.ready.len() >= 1;
        }
        false
    }

    /// On the GPU, the frames its last keyframe took from the sweep's
    /// submission to ready plus the last volume update's GPU time: the node
    /// then accepts keyframes no faster than the GPU finishes them, rather
    /// than by the vision core's small share of the work (0 on the CPU, before
    /// a GPU keyframe is measured).
    fn gpu_spacing(&self) -> u64 {
        #[cfg(feature = "gpu")]
        if self.gpu.is_some() && self.gpu_ms > 0.0 && self.frame_ms > 0.0 {
            let update = self.gpu_tsdf.as_ref().map_or(0.0, |t| t.gpu_ms());
            return ((self.gpu_ms + update) / self.frame_ms).ceil() as u64;
        }
        0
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
        // On the GPU, one keyframe waits behind the one in progress at most:
        // the GPU finishes them at its own pace, and a longer queue is only
        // latency (and a long flush).
        if self.gpu_queue_full() {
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
        let frame = self.frames;
        self.frames += 1;
        // The voxel drop's step counts as mesh work (the tick's report).
        let mut drop_ms = 0.0;
        if self.voxels_to_drop {
            let tick = std::time::Instant::now();
            self.voxels_to_drop = !self.volume.drop_voxels_step(DROP_BLOCKS);
            stage_trace(&"mesh drop voxels (step)", tick);
            drop_ms = tick.elapsed().as_secs_f64() * 1e3;
        }
        #[cfg(all(feature = "gpu", target_os = "linux"))]
        for gpu in [self.gpu.as_mut(), self.gpu_spare.as_mut()]
            .into_iter()
            .flatten()
        {
            gpu.release_frame();
        }
        if let Some(last) = self.last_t_ns
            && t_ns > last
        {
            self.frame_ms = (t_ns - last) as f64 / 1e6;
        }
        self.last_t_ns = Some(t_ns);
        let mut buffer = self.spare.pop().unwrap_or_default();
        halve(
            grey.data(),
            self.width,
            self.height,
            grey.stride(),
            HALVINGS as usize,
            &mut buffer,
            &mut self.scratch,
        )?;
        let window = u64::from(WINDOW);
        if let Some(p) = pose {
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
        let mut report = PushReport {
            mesh_ms: drop_ms,
            ..PushReport::default()
        };
        let mut counted = 0.0;
        // The stream's last frame runs every keyframe still waiting, whatever
        // the budget: no later frame comes to share the core with.
        let deadline = (self.budgeted() && !end_of_stream).then(|| {
            if self.budget_steps() > 0 {
                Deadline::Steps(self.steps + u64::from(self.budget_steps()))
            } else {
                Deadline::Wall(
                    std::time::Instant::now()
                        + std::time::Duration::from_secs_f64(self.budget_ms() / 1e3),
                )
            }
        });
        let mut finished = 0;
        loop {
            if self.mesh_job.is_some() {
                if !self.advance_mesh(deadline, &mut report)? {
                    // While the GPU packs and copies a piece of the mesh's
                    // load, the next keyframe's sweep and fill go on (they
                    // do not touch the volume); its integration waits.
                    if self.mesh_waiting
                        && load_overlap()
                        && deadline.is_some_and(|d| !d.passed(self.steps))
                    {
                        if self.active.is_none()
                            && finished < KEYFRAMES_PER_TICK
                            && let Some(job) = self.ready.pop_front()
                        {
                            self.active = Some(Box::new(job));
                        }
                        if self.active.is_some() {
                            self.advance_active(deadline, &mut report)?;
                        }
                    }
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
        // The GPU state built a piece at a time while the tick has time
        // left (before the first keyframe, mostly).
        #[cfg(feature = "gpu")]
        if let Some(deadline) = deadline
            && !deadline.passed(self.steps)
        {
            // As many pieces as the tick's budget leaves room for: another
            // only while the time left exceeds the last piece's (a step each
            // with a step budget).
            let mut last = std::time::Duration::ZERO;
            if self.gpu.is_some() && !self.gpu_warm && crate::gpu::setup_blocking() {
                self.gpu_setup(&mut report)?;
            }
            while self.gpu.is_some() && !self.gpu_warm {
                let now = std::time::Instant::now();
                if deadline.passed_after(self.steps, now + last) {
                    break;
                }
                self.warm_gpu(&mut report)?;
                self.steps += 1;
                last = now.elapsed();
            }
            // A volume page ahead of the blocks, made on spare time rather
            // than in the update that first needs it.
            if self.gpu_warm
                && let Some(tsdf) = self.gpu_tsdf.as_mut()
            {
                let tick = std::time::Instant::now();
                // Two pages ahead: a keyframe's new blocks seldom pass that.
                if let Err(error) =
                    tsdf.reserve_ahead(self.volume.block_count(), 2 * crate::gpu::TSDF_PAGE_BLOCKS)
                {
                    self.lose_gpu_volume(&error);
                }
                report.integrate_ms += tick.elapsed().as_secs_f64() * 1e3;
            }
        }
        self.count_work(&report, &mut counted);
        report.wait_ms += std::mem::take(&mut self.load_wait_ms);
        Ok(report)
    }

    /// One piece of the GPU state (`GpuSweep::warm`, `GpuTsdf::warm`):
    /// pipelines, the rays, the sweep's buffers; nothing once built.
    #[cfg(feature = "gpu")]
    fn warm_gpu(&mut self, report: &mut PushReport) -> Result<(), String> {
        if self.gpu_warm {
            return Ok(());
        }
        let tick = std::time::Instant::now();
        let (hw, hh) = (self.width >> HALVINGS, self.height >> HALVINGS);
        let coarse = self.coarse_to_fine();
        let mut did = false;
        // A piece that fails drops its GPU part (the CPU serves, the part is
        // tried again after its backoff), as a failure in a keyframe does.
        if let Some(gpu) = self.gpu.as_mut() {
            match gpu.warm(&self.half, hw, hh, coarse) {
                Ok(piece) => did = piece,
                Err(error) => {
                    self.lose_gpu_sweep(&error);
                    return Ok(());
                }
            }
        }
        if !did && let Some(tsdf) = self.gpu_tsdf.as_mut() {
            match tsdf.warm(Some((hw, hh))) {
                Ok(piece) => did = piece,
                Err(error) => {
                    self.lose_gpu_volume(&error);
                    return Ok(());
                }
            }
        }
        // The integrator's ray table too (its walk's first `begin` would
        // make it whole in one step).
        if !did && self.gpu_tsdf.is_some() {
            did = !self.integrator.warm(&self.half, hw, hh, WARM_RAY_ROWS);
        }
        // Then a whole update of a blank image into a scratch volume, its
        // steps on idle ticks: the update's first draws, bindings and
        // uploads before a keyframe's (the real volume's first update takes
        // every block fresh, so the pages it wrote do not matter).
        if !did && self.gpu_tsdf.is_some() && !self.gpu_dry_done {
            match self.dry_integrate_step(hw, hh) {
                Ok(piece) => did = piece,
                Err(error) => {
                    self.lose_gpu_volume(&error);
                    return Ok(());
                }
            }
            self.gpu_dry_done = !did;
        }
        // Done once the sweep and the volume (made on the second tick) have
        // nothing left to build.
        self.gpu_warm = !did && self.gpu.is_some() && !self.gpu_tsdf_due;
        if self.gpu_warm && !crate::gpu::setup_blocking() {
            crate::gpu::mark_warm();
        }
        report.sweep_ms += tick.elapsed().as_secs_f64() * 1e3;
        Ok(())
    }

    /// The GPU setup (see `gpu::setup_blocking`): the warm-up's pieces all
    /// at once, then the volume's page pool and nothing left to make later.
    #[cfg(feature = "gpu")]
    fn gpu_setup(&mut self, report: &mut PushReport) -> Result<(), String> {
        let tick = std::time::Instant::now();
        // Bounded: a piece waiting on the GPU (the blank update) polls.
        for _ in 0..1_000_000 {
            if self.gpu_warm || self.gpu.is_none() {
                break;
            }
            self.warm_gpu(report)?;
        }
        self.volume.reserve_blocks(MAX_BLOCKS as usize);
        if let Some(tsdf) = self.gpu_tsdf.as_mut() {
            match tsdf.reserve_pool(crate::gpu::pool_blocks(MAX_BLOCKS as usize)) {
                Ok(pages) => {
                    crate::gpu::trace(&format_args!("setup: {pages} volume pages"), tick);
                }
                Err(error) => self.lose_gpu_volume(&error),
            }
        }
        crate::gpu::trace(&"setup", tick);
        crate::gpu::mark_warm();
        self.setup_ms = tick.elapsed().as_secs_f64() * 1e3;
        Ok(())
    }

    /// One step of the warm-up's blank update (see `warm_gpu`); false once
    /// done (or when the real volume has blocks already).
    #[cfg(feature = "gpu")]
    fn dry_integrate_step(&mut self, hw: usize, hh: usize) -> Result<bool, String> {
        if self.volume.block_count() > 0 {
            return Ok(false);
        }
        let Some(gpu) = self.gpu_tsdf.as_mut() else {
            return Ok(false);
        };
        if self.gpu_dry.is_none() {
            let mut volume =
                TsdfVolume::new(*self.volume.config()).map_err(|e| format!("{e:?}"))?;
            volume.set_voxels_elsewhere(true);
            // Depth only in a small patch at the centre: a few blocks, so
            // the update's GPU work (which a real one would wait behind) is
            // small.
            let mut depth = vec![0.0f32; hw * hh];
            for y in hh / 2..(hh / 2 + 16).min(hh) {
                for x in hw / 2..(hw / 2 + 16).min(hw) {
                    depth[y * hw + x] = 1.5;
                }
            }
            self.gpu_dry = Some(Box::new(DryIntegrate {
                volume,
                integrator: self.integrator.clone(),
                depth,
                weight: vec![1.0; hw * hh],
                grey: vec![128; hw * hh],
                stage: 0,
            }));
            return Ok(true);
        }
        let dry = self.gpu_dry.as_mut().expect("made above");
        let depth = DepthImage::tight(&dry.depth, hw, hh)
            .and_then(|d| d.with_weight(&dry.weight))
            .and_then(|d| d.with_grey(&dry.grey, hw))
            .map_err(|e| format!("{e:?}"))?;
        let pose = eidos_calibration::se3_identity();
        match dry.stage {
            0 => {
                dry.integrator
                    .begin(&mut dry.volume, &depth, &self.half, &pose)
                    .map_err(|e| format!("{e:?}"))?;
                gpu.upload_image(&depth)?;
                dry.stage = 1;
            }
            1 => {
                if dry
                    .integrator
                    .advance_to_update(&mut dry.volume, &depth, 1)
                    .map_err(|e| format!("{e:?}"))?
                {
                    dry.stage = 2;
                }
            }
            2 => {
                let plan = dry.integrator.update_plan();
                gpu.submit(&dry.volume, &plan, &depth, &self.half)?;
                dry.stage = 3;
            }
            _ => {
                if !gpu.poll_checked()? {
                    return Ok(true);
                }
                self.gpu_dry = None;
                return Ok(false);
            }
        }
        Ok(true)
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
        // Whatever a mesh read back is dropped now (no later push).
        if std::mem::take(&mut self.voxels_to_drop) {
            while !self.volume.drop_voxels_step(usize::MAX) {}
        }
        self.count_work(&report, &mut counted);
        report.wait_ms += std::mem::take(&mut self.load_wait_ms);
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
            uploaded: false,
            walked: false,
            submitted: false,
            gpu_swept: false,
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
        // The job is out of the mapper while it runs, so a GPU failure can
        // be handled on the mapper in the middle of a step (the box moves,
        // nothing is allocated).
        let Some(mut job) = self.active.take() else {
            return Ok(true);
        };
        let result = self.advance_job(&mut job, deadline, report);
        self.active = Some(job);
        result
    }

    #[cfg_attr(not(feature = "gpu"), allow(unused_labels))]
    fn advance_job(
        &mut self,
        job: &mut Job,
        deadline: Option<Deadline>,
        report: &mut PushReport,
    ) -> Result<bool, String> {
        let units = if deadline.is_some() { 1 } else { usize::MAX };
        let (hw, hh) = (self.width >> HALVINGS, self.height >> HALVINGS);
        let coarse = self.coarse_to_fine();
        let fill_planes = FILL_PLANES;
        let (min_depth, max_depth) = (self.config.min_depth_m, self.config.max_depth_m);
        let weight_m = DEPTH_WEIGHT_M;
        let mut first = true;
        // The step before this one: its stage and start, timed at the top of
        // the next (a step that ends the call is not timed).
        let mut last: Option<(JobStage, std::time::Instant)> = None;
        'steps: loop {
            if let Some((stage, at)) = last.take() {
                self.job_step_time[stage as usize] = at.elapsed();
            }
            if !first
                && let Some(deadline) = deadline
                && deadline.admits_not(self.steps, self.job_step_time[job.stage as usize])
            {
                return Ok(false);
            }
            first = false;
            self.steps += 1;
            let tick = std::time::Instant::now();
            last = Some((job.stage, tick));
            let traced = step_trace_on().then(|| {
                let unit = match job.stage {
                    JobStage::Sweep => self.sweep.unit_name(),
                    JobStage::Fill => self.filler.unit_name(),
                    _ => self.integrator.unit_name(),
                };
                (job.stage, unit, thread_cpu_ns())
            });
            match job.stage {
                JobStage::Sweep => {
                    let neighbours = job
                        .neighbours
                        .iter()
                        .map(|(pose, grey)| view_of(grey, *pose, hw, hh))
                        .collect::<Result<Vec<_>, String>>()?;
                    // On the GPU: submitted at once on the first step, taken
                    // on the tick its readback has arrived; the tick ends
                    // while it is in flight (the core is free meanwhile).
                    // Without a deadline (whole keyframes) it waits.
                    // A GPU failure (a lost device, a failed readback)
                    // drops the GPU sweep: this keyframe is swept again on
                    // the CPU, at once, and the GPU tried again later.
                    #[cfg(feature = "gpu")]
                    if let Some(gpu) = self.gpu.as_mut()
                        && (gpu.is_pending()
                            || (!job.swept
                                && crate::gpu::GpuSweep::supports(gpu.config(), neighbours.len())
                                    .is_ok()))
                    {
                        let reference = if job.swept {
                            None
                        } else {
                            Some(view_of(&job.key_grey, job.key_pose, hw, hh)?)
                        };
                        let health = &mut self.health;
                        let half = &self.half;
                        #[cfg(all(feature = "gpu", target_os = "linux"))]
                        let import_checks = &mut self.import_checks;
                        let mut waited_ms = 0.0;
                        let step = (|| -> Result<bool, String> {
                            if let Some(reference) = reference {
                                health.try_part(GpuPart::Sweep)?;
                                #[cfg(all(feature = "gpu", target_os = "linux"))]
                                if gpu.use_imported_reference(job.key)
                                    && let Some(checks) = import_checks.as_mut()
                                {
                                    // The test hook's blocking check against
                                    // the CPU's half (never in deployment).
                                    checks.push(FrameImportCheck {
                                        key: job.key,
                                        differ: gpu.check_imported_reference(&job.key_grey),
                                    });
                                }
                                gpu.submit(half, reference, &neighbours, coarse)?;
                                job.swept = true;
                            }
                            let ready = if deadline.is_some() {
                                gpu.poll()? == crate::gpu::ReadState::Ready
                            } else {
                                let waited = std::time::Instant::now();
                                let ready = gpu.wait()? == crate::gpu::ReadState::Ready;
                                waited_ms = waited.elapsed().as_secs_f64() * 1e3;
                                ready
                            };
                            if ready {
                                gpu.take(&mut job.map).ok_or("GPU sweep not ready")??;
                            }
                            Ok(ready)
                        })();
                        report.wait_ms += waited_ms;
                        match step {
                            Ok(ready) => {
                                if ready {
                                    self.gpu_ms = gpu.gpu_ms();
                                    job.gpu_swept = true;
                                    job.stage = JobStage::Fill;
                                }
                                report.sweep_ms += tick.elapsed().as_secs_f64() * 1e3;
                                if !ready {
                                    return Ok(false);
                                }
                            }
                            Err(error) => {
                                self.lose_gpu_sweep(&error);
                                job.swept = false;
                                report.sweep_ms += tick.elapsed().as_secs_f64() * 1e3;
                            }
                        }
                        continue;
                    }
                    if !job.swept {
                        let reference = view_of(&job.key_grey, job.key_pose, hw, hh)?;
                        self.sweep
                            .begin(&self.half, reference, &neighbours, coarse)
                            .map_err(|e| format!("{e:?}"))?;
                        job.swept = true;
                    }
                    let done = self
                        .sweep
                        .advance(&self.half, &neighbours, &mut job.map, units)
                        .map_err(|e| format!("{e:?}"))?
                        .is_some();
                    report.sweep_ms += tick.elapsed().as_secs_f64() * 1e3;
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
                        let neighbours = job
                            .neighbours
                            .iter()
                            .map(|(pose, grey)| view_of(grey, *pose, hw, hh))
                            .collect::<Result<Vec<_>, String>>()?;
                        let reference = view_of(&job.key_grey, job.key_pose, hw, hh)?;
                        let done = self
                            .filler
                            .advance(
                                &self.half,
                                reference,
                                &neighbours,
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
                    report.fill_ms += tick.elapsed().as_secs_f64() * 1e3;
                }
                // A mesh job's load in flight (see `push`): the volume
                // must not change until it is read.
                JobStage::Integrate if self.mesh_job.is_some() => return Ok(false),
                JobStage::Integrate => {
                    let depth =
                        DepthImage::tight(&job.map.depth, hw, hh).map_err(|e| format!("{e:?}"))?;
                    // On the GPU: the CPU walks the image and allocates the
                    // blocks (in units, as the CPU integration), then the
                    // voxel update is submitted and taken on a later tick.
                    // A GPU failure here loses the GPU volume (its voxels
                    // are there only): the keyframe is integrated again into
                    // a fresh volume on the CPU (`lose_gpu_volume`).
                    #[cfg(feature = "gpu")]
                    if let Some(gpu) = self.gpu_tsdf.as_mut() {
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
                        macro_rules! on_gpu {
                            ($label:lifetime, $result:expr) => {
                                match $result {
                                    Ok(value) => value,
                                    Err(error) => break $label error,
                                }
                            };
                        }
                        let error: String = 'gpu: {
                            if !job.integrating {
                                self.integrator
                                    .begin(&mut self.volume, &depth, &self.half, &job.key_pose)
                                    .map_err(|e| format!("{e:?}"))?;
                                crate::gpu::trace(&"integrate begin", tick);
                                job.integrating = true;
                                report.integrate_ms += tick.elapsed().as_secs_f64() * 1e3;
                                continue 'steps;
                            }
                            // A step each, cut by data: the image up (the
                            // submit after the walk sends only the visits),
                            // the walk in units, the submit, the finish.
                            if !job.uploaded {
                                on_gpu!('gpu, gpu.upload_image(&depth));
                                job.uploaded = true;
                                report.integrate_ms += tick.elapsed().as_secs_f64() * 1e3;
                                continue 'steps;
                            }
                            if !job.walked {
                                job.walked = self
                                    .integrator
                                    .advance_to_update(&mut self.volume, &depth, units)
                                    .map_err(|e| format!("{e:?}"))?;
                                crate::gpu::trace(&"integrate walk", tick);
                                report.integrate_ms += tick.elapsed().as_secs_f64() * 1e3;
                                continue 'steps;
                            }
                            if !job.submitted {
                                // The pages the walk's new blocks need, one a
                                // step, so no submit makes a page inline.
                                if !gpu.holds(self.volume.block_count())
                                    && on_gpu!('gpu, gpu.reserve_ahead(self.volume.block_count(), 0))
                                {
                                    report.integrate_ms += tick.elapsed().as_secs_f64() * 1e3;
                                    continue 'steps;
                                }
                                on_gpu!('gpu, self.health.try_part(GpuPart::VolumeUpdate));
                                let plan = self.integrator.update_plan();
                                on_gpu!('gpu, gpu.submit(&self.volume, &plan, &depth, &self.half));
                                job.submitted = true;
                                report.integrate_ms += tick.elapsed().as_secs_f64() * 1e3;
                                if deadline.is_some() && gpu.has_encoded() {
                                    // The queue's submission is the next
                                    // tick's first step (`GpuTsdf::poll`).
                                    return Ok(false);
                                }
                                continue 'steps;
                            }
                            let done = if deadline.is_some() {
                                on_gpu!('gpu, gpu.poll_checked())
                            } else {
                                let waited = std::time::Instant::now();
                                gpu.wait();
                                report.wait_ms += waited.elapsed().as_secs_f64() * 1e3;
                                true
                            };
                            if !done {
                                report.integrate_ms += tick.elapsed().as_secs_f64() * 1e3;
                                return Ok(false);
                            }
                            let integrated = self.integrator.finish_update(0);
                            crate::gpu::trace(&"integrate finish", tick);
                            report.dropped_blocks += integrated.dropped_blocks as u64;
                            report.integrate_ms += tick.elapsed().as_secs_f64() * 1e3;
                            job.stage = JobStage::Done;
                            self.gpu_volume_ok();
                            continue 'steps;
                        };
                        self.lose_gpu_volume(&error);
                        job.integrating = false;
                        job.uploaded = false;
                        job.walked = false;
                        job.submitted = false;
                        report.integrate_ms += tick.elapsed().as_secs_f64() * 1e3;
                        continue;
                    }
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
                    report.integrate_ms += tick.elapsed().as_secs_f64() * 1e3;
                    if let Some(integrated) = integrated {
                        report.dropped_blocks += integrated.dropped_blocks as u64;
                        job.stage = JobStage::Done;
                    }
                }
                JobStage::Done => return Ok(true),
            }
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
                    wall_ms: tick.elapsed().as_secs_f64() * 1e3,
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
        #[cfg(feature = "gpu")]
        {
            if job.gpu_swept && self.health.sweep.recovered() {
                self.note_backend("GPU sweep recovered".to_string());
            }
            self.check_auto(job.gpu_swept);
        }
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
        let stage = if self.volume_on_gpu() {
            MeshStage::Load
        } else {
            MeshStage::Begin
        };
        self.mesh_job = Some(MeshJob { kind, t_ns, stage });
    }

    fn begin_extraction(&mut self) {
        self.extractor.begin(&self.volume, &extraction_config());
    }

    /// One step of a mesh job's load: the voxels the extraction reads
    /// (the blocks it rebuilds whole, their other neighbours' seams) packed
    /// on the GPU, then read back a piece of about [`LOAD_PIECE`] entries a
    /// tick (whole entries) and written into the CPU volume as each arrives.
    #[cfg(feature = "gpu")]
    fn load_step(&mut self, wait: bool) -> Result<LoadStep, String> {
        let step_start = std::time::Instant::now();
        let Some(gpu) = self.gpu_tsdf.as_mut() else {
            return Ok(LoadStep::Done);
        };
        let load = match self.gpu_load.as_mut() {
            Some(load) => load,
            None => {
                // A load writes voxels: the last mesh's are dropped first.
                if std::mem::take(&mut self.voxels_to_drop) {
                    while !self.volume.drop_voxels_step(usize::MAX) {}
                }
                let mut load = Box::new(std::mem::take(&mut self.gpu_reads));
                load.offsets.clear();
                load.entry = 0;
                load.end = 0;
                load.read_start = 0;
                load.read_end = 0;
                self.extractor
                    .reads(&self.volume, &extraction_config(), &mut load.reads);
                // Each entry's first byte: the blocks, then the seams (a
                // seam's length by its reach, the reaches repeating).
                let block_bytes = crate::gpu::BLOCK_BYTES as usize;
                let mut at = 0usize;
                for _ in &load.reads.blocks {
                    load.offsets.push(at);
                    at += block_bytes;
                }
                load.lens.clear();
                load.cache.clear();
                for &[_, reach] in &load.reads.seams {
                    let len = *load
                        .cache
                        .entry(reach)
                        .or_insert_with(|| eidos_reconstruction::MeshReads::seam_len(reach) as u32);
                    load.lens.push(len);
                    load.offsets.push(at);
                    at += 8 * len as usize;
                }
                load.offsets.push(at);
                if at == 0 {
                    self.gpu_reads = *load;
                    return Ok(LoadStep::Done);
                }
                self.gpu_load.insert(load)
            }
        };
        let entries = load.offsets.len() - 1;
        if load.read_end == load.entry {
            load.issue(gpu, &mut self.gpu_readback)?;
            if !wait {
                // The tick ends while the GPU packs and copies.
                return Ok(LoadStep::Waiting);
            }
        }
        let state = if wait {
            let waited = std::time::Instant::now();
            let state = self.gpu_readback.wait();
            self.load_wait_ms += waited.elapsed().as_secs_f64() * 1e3;
            state
        } else {
            self.gpu_readback.poll()
        };
        match state {
            crate::gpu::ReadState::Ready => {}
            crate::gpu::ReadState::Failed => {
                if let Some(load) = self.gpu_load.take() {
                    self.gpu_reads = *load;
                }
                return Err("GPU volume readback failed".into());
            }
            _ => return Ok(LoadStep::Waiting),
        }
        // This step's piece of the arrived read: whole entries.
        let piece = if wait {
            usize::MAX
        } else if load.piece == 0 {
            LOAD_PIECE
        } else {
            load.piece
        };
        load.end = load.read_end.min(load.entry.saturating_add(piece));
        let read_base = load.offsets[load.read_start];
        let start = load.offsets[load.entry];
        load.bytes.resize(load.offsets[load.end] - start, 0);
        self.gpu_readback
            .read_range(start - read_base, &mut load.bytes)?;
        let bytes = &load.bytes;
        let blocks = load.reads.blocks.len();
        for e in load.entry..load.end {
            let (from, to) = (load.offsets[e] - start, load.offsets[e + 1] - start);
            load.words.clear();
            load.words.extend(
                bytes[from..to]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|w| u32::from_le_bytes(*w)),
            );
            if e < blocks {
                self.volume
                    .set_block_words(load.reads.blocks[e] as usize, &load.words);
            } else {
                let [block, reach] = load.reads.seams[e - blocks];
                eidos_reconstruction::MeshReads::seam_voxels(reach, &mut load.local);
                load.ids.clear();
                load.ids
                    .extend(load.local.iter().map(|&v| (block << 9) | u32::from(v)));
                self.volume.set_voxel_words(&load.ids, &load.words);
            }
        }
        if load.end == load.read_end {
            self.gpu_readback.take();
        }
        let done = load.end - load.entry;
        stage_trace(
            &format_args!(
                "mesh load step: {done} entries, {} bytes",
                load.offsets[load.end] - start
            ),
            step_start,
        );
        load.entry = load.end;
        if load.entry >= entries {
            let load = self.gpu_load.take().expect("a load");
            self.gpu_reads = *load;
            return Ok(LoadStep::Done);
        }
        // The next piece's size by this step's cost, the poll and the writes
        // into the volume (see `LOAD_TARGET_MS`): at most double the last, at
        // most half after a step over a millisecond. Its packing is the next
        // step's, on its own tick: about a millisecond whatever the size on
        // the CM5, so counting it here shrank the pieces to nothing.
        let took = step_start.elapsed().as_secs_f64() * 1e3;
        if took > 0.0 && load_adaptive() {
            let last = if load.piece == 0 {
                LOAD_PIECE
            } else {
                load.piece
            };
            let cap = if took > 1.0 { last / 2 } else { 2 * last };
            load.piece = ((done as f64 * LOAD_TARGET_MS / took) as usize)
                .min(cap)
                .clamp(16, LOAD_PIECE_MAX);
        }
        Ok(LoadStep::Waiting)
    }

    /// Runs the mesh job's steps: to its end without a deadline, else one
    /// step at a time until the deadline (at least one step per call).
    /// Returns whether the job is done.
    fn advance_mesh(
        &mut self,
        deadline: Option<Deadline>,
        report: &mut PushReport,
    ) -> Result<bool, String> {
        self.mesh_waiting = false;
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
                MeshStage::Load => {
                    // A failed read loses the GPU volume, and this job with
                    // it (`lose_gpu_volume`).
                    #[cfg(feature = "gpu")]
                    let step = match self.load_step(deadline.is_none()) {
                        Ok(step) => step,
                        Err(error) => {
                            self.lose_gpu_volume(&error);
                            return Ok(true);
                        }
                    };
                    #[cfg(feature = "gpu")]
                    crate::gpu::trace(&"mesh load", tick);
                    #[cfg(not(feature = "gpu"))]
                    let step = LoadStep::Done;
                    self.mesh_step_time[stage as usize] = tick.elapsed();
                    report.mesh_ms += tick.elapsed().as_secs_f64() * 1e3;
                    match step {
                        LoadStep::Waiting if deadline.is_some() => {
                            // The tick ends while the GPU packs and copies.
                            self.mesh_job = Some(job);
                            self.mesh_waiting = true;
                            return Ok(false);
                        }
                        LoadStep::Waiting => continue,
                        LoadStep::Done => {}
                    }
                    job.stage = MeshStage::Begin;
                    continue;
                }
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
                    // The GPU volume starts over with the CPU's.
                    #[cfg(feature = "gpu")]
                    if let Some(gpu) = self.gpu_tsdf.as_mut() {
                        gpu.clear();
                        self.volume.reserve_blocks(MAX_BLOCKS as usize);
                    }
                    // After a fallback the volume comes to the CPU now, empty.
                    #[cfg(feature = "gpu")]
                    if self.gpu_fallback {
                        self.gpu_fallback = false;
                        self.gpu_tsdf = None;
                        self.volume.set_voxels_elsewhere(false);
                    }
                    // A volume left on the CPU (a fallback since recovered,
                    // a GPU volume that could not be made) moves to the GPU
                    // while it is empty, when the sweep is there.
                    #[cfg(feature = "gpu")]
                    if self.gpu_tsdf.is_none() && self.gpu.is_some() && !self.gpu_declined {
                        self.gpu_tsdf_due = true;
                    }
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
                // With the voxels on the GPU the ones read back go again.
                if self.volume_on_gpu() {
                    // Dropped a step a push (see `push`): at once it was a
                    // several-millisecond emit tick on the A76.
                    self.voxels_to_drop = true;
                }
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

    /// The CPU volume's memory, bytes (its voxels only while the mesher
    /// reads them when they are on the GPU).
    pub fn volume_memory_bytes(&self) -> usize {
        self.volume.memory_bytes()
    }

    /// Bytes of mesh geometry held: the volume's last piece, which is bounded
    /// by the current submap (see [`DenseStatus::bytes`]).
    pub fn geometry_bytes(&self) -> u64 {
        mesh_bytes(&self.piece)
    }

    /// The preview of the last keyframe, if one is ready: its frame and its
    /// inverse depth at half the sweep size.
    pub fn take_preview(&mut self, out: &mut Vec<u8>) -> Option<(u64, usize, usize)> {
        let map = self.preview.take()?;
        let (w, h) = (map.width() / 2, map.height() / 2);
        out.clear();
        out.resize(w * h, 0);
        let max_depth = self.config.max_depth_m as f32;
        let (far, near) = (1.0 / max_depth, 1.0f32 / 0.8);
        for y in 0..h {
            for x in 0..w {
                let d = map.depth[(2 * y) * map.width() + 2 * x];
                if d > 0.0 {
                    out[y * w + x] =
                        (1.0 + 254.0 * ((1.0 / d - far) / (near - far)).clamp(0.0, 1.0)) as u8;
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
    preview: Vec<u8>,
    /// The camera frames' dmabuf imports for the GPU frame import (see
    /// [`DenseMapper::import_frame`]), made on its first use.
    #[cfg(all(feature = "gpu", target_os = "linux"))]
    frame_imports: Option<daedalus::gpu::GpuFrameImports>,
    /// The engine's device for the sweep, looked up on the first tick that
    /// asks for one (`None` inside: the context has no GPU). Taken once, so
    /// later ticks neither query nor copy the adapter's description.
    #[cfg(feature = "gpu")]
    device: Option<Option<crate::gpu::GpuDevice>>,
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
    id = "dense.map",
    summary = "Dense reconstruction: keyframe plane sweeps from the posed frames, fused into a bounded TSDF with a rate-limited mesh",
    inputs("frame", "pose", "calibration", config = DenseConfig),
    outputs("timing", "depth", "mesh_chunk", "transforms", "status"),
    state(DenseState),
    device_from = "backend"
)]
#[allow(clippy::type_complexity)]
pub fn dense_map(
    ctx: &ExecutionContext,
    frame: Arc<FrameLease>,
    pose: Arc<MapPose>,
    calibration: Option<CameraCalibration>,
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
    NodeError,
> {
    // The macro reads the output ports from the tuple written out here.
    dense_map_tick(Some(ctx), frame, pose, calibration, config, state)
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
/// `ctx` is the node's execution context, whose GPU the sweep runs on when
/// the config asks for it (`None`: no GPU).
pub fn dense_map_tick(
    ctx: Option<&ExecutionContext>,
    frame: Arc<FrameLease>,
    pose: Arc<MapPose>,
    calibration: Option<CameraCalibration>,
    config: DenseConfig,
    state: &mut DenseState,
) -> Result<DenseOutputs, NodeError> {
    wait_complete(&frame)?;
    // Read in place even when the CPU reads the frame uncached: the mapper
    // reads it once, halving it into its own buffer, which is the one copy.
    let image = BorrowedLuma::from_frame(&frame).map_err(node_error)?;
    let t_ns = frame.meta().timestamp as i64;

    // An uncalibrated camera (`fx` or `fy` 0) is no calibration: the node waits.
    let Some(calibration) = calibration.filter(CameraCalibration::is_calibrated) else {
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
    let camera = calibration.calibration();
    if state.built.as_ref() != Some(&key) {
        // A new config or frame size: a new mapper, so a new run.
        let mut mapper = DenseMapper::new(config, &camera, key.width as usize, key.height as usize)
            .map_err(NodeError::Handler)?;
        mapper.set_chunked(true);
        state.mapper = Some(Box::new(mapper));
        state.built = Some(key);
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
    // Nothing GPU until the mapping runs: the first tick with a pose starts
    // it (the device, `auto`'s probe, the GPU state built on the idle ticks
    // before the first keyframe), and it stays on when the pose is lost.
    #[cfg(feature = "gpu")]
    let gpu_started =
        config.backend != ComputeBackend::Cpu && (posed.is_some() || state.device.is_some());
    // The engine's device, once: only a tick with an execution context (the
    // graph's) records the answer. A context that fails to come up is `auto`
    // on the CPU, asked again after its backoff, or the error for `gpu`.
    #[cfg(feature = "gpu")]
    if gpu_started
        && state.device.is_none()
        && let Some(ctx) = ctx
    {
        let answer = state
            .mapper
            .as_mut()
            .expect("built above")
            .read_engine_gpu(config.backend, t_ns, || {
                Ok(crate::gpu::engine_gpu(ctx)?.and_then(crate::gpu::GpuDevice::from_context))
            })?;
        if answer.is_some() {
            state.device = answer;
        }
    }
    let epoch = state.epoch.unwrap_or(0);
    let mapper = state.mapper.as_mut().expect("built above");
    // The sweep's backend: the config's, on the engine's GPU when it has one.
    #[cfg(feature = "gpu")]
    if gpu_started || config.backend == ComputeBackend::Cpu {
        let device = if config.backend == ComputeBackend::Cpu {
            None
        } else {
            state.device.as_ref().and_then(Option::as_ref)
        };
        let status = resolve_backend(config.backend, device.is_some());
        match device {
            Some(device) if config.backend == ComputeBackend::Auto => {
                mapper.set_gpu_auto(device, &image);
            }
            Some(device) => mapper.set_gpu(Some(device)),
            None => mapper.set_backend_status(status),
        }
    }
    #[cfg(not(feature = "gpu"))]
    {
        let _ = ctx;
        mapper.set_backend_status(resolve_backend(config.backend, false));
    }
    #[cfg(all(feature = "gpu", target_os = "linux"))]
    let arrived = mapper.arrived();
    let report = mapper
        .push(&image, t_ns, posed)
        .map_err(NodeError::Handler)?;
    // A keyframe accepted on this frame: its reference halved on the GPU
    // from the camera's own frame, when the frame import is on.
    #[cfg(all(feature = "gpu", target_os = "linux"))]
    if mapper.arrived() > arrived
        && mapper.gpu_sweeps()
        && let Some(ctx) = ctx
        && let Some(Some(gpu)) =
            mapper.read_engine_gpu(config.backend, t_ns, || crate::gpu::engine_gpu(ctx))?
    {
        let imports = state
            .frame_imports
            .get_or_insert_with(|| daedalus::gpu::GpuFrameImports::new(gpu, 8));
        mapper.import_frame(mapper.frames() - 1, &frame, imports);
    }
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
            || Ok::<_, NodeError>(DenseDepth::default()),
            |out| {
                out.frame = preview_frame;
                out.width = w as u64;
                out.height = h as u64;
                out.inverse_depth.clear();
                out.inverse_depth.extend_from_slice(&state.preview);
                Ok::<(), NodeError>(())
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
        mapper.lost_volumes(),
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
            gpu_ms: mapper.gpu_ms(),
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
) -> Result<Arc<DenseStatus>, NodeError> {
    let epoch = state.epoch.unwrap_or(0);
    state.statuses.fill(
        || Ok::<_, NodeError>(DenseStatus::default()),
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
            Ok::<(), NodeError>(())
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
    gpu_ms: f64,
    queues: [u64; 4],
}

fn timing_output(
    state: &mut DenseState,
    frame: u64,
    t_ns: i64,
    name: &'static str,
    counts: Option<TimingCounts>,
) -> Result<Arc<DenseTiming>, NodeError> {
    state.timings.fill(
        || Ok::<_, NodeError>(DenseTiming::default()),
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
                timing.gpu_ms = c.gpu_ms;
                timing.queued_sweeps = c.queues[1];
                timing.queued_integrations = c.queues[2];
                timing.mesh_pending = c.queues[3];
                timing.wait_ms = c.report.wait_ms;
                timing.keyframe_rate = c.keyframes as f64 / (frame as f64 + 1.0);
            }
            Ok::<(), NodeError>(())
        },
    )
}
