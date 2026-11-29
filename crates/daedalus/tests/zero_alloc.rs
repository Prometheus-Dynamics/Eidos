//! A running detector graph makes no heap allocation in Eidos code per
//! frame.
//!
//! Daedalus itself allocates a fixed amount per tick (payload handles,
//! node-state bookkeeping, host-bridge queues). To separate that from the
//! nodes' work, the same template is compiled twice: once with the Eidos
//! nodes, once with "shadow" nodes that have the same ids, ports, config
//! types and state shape but do no work and return a prebuilt output. A
//! counting allocator tallies each graph's allocations per frame on the
//! test thread (the serial executor runs every node there); in steady
//! state the two counts must be equal, frame after frame.
#![allow(unsafe_code)]

mod common;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::Arc;

use common::{TestGraph, half_level};
use daedalus::layers::graph::Lit;
use daedalus::prelude::{LoadedHost, Registry, node};
use daedalus_cpu::Fault;
use daedalus_types::{TypeExpr, TypeKey, Typed};
use eidos_aruco::ArucoDictionaryKind;
use eidos_core::FrameLease;
use eidos_daedalus::aruco::{
    DecodeConfig, Dictionary, Lens, LossSearch, MaskPrepConfig, MultiTagPoseConfig, PoseConfig,
    QuadConfig, RefineConfig, Sampler, TrackWindows, TrackWindowsConfig, TrackedGroupConfig,
    ValidateConfig,
};
use eidos_daedalus::templates::{
    CameraInput, DetectorTemplate, MaskRoute, MultiTagPoseTemplate, StructuredInput,
    TrackedDetectorTemplate, TrackingOverrides, detector_graph, ports, tracked_detector_graph,
};
use eidos_daedalus::types::{
    CameraCalibration, CameraExtrinsics, Detections, KnownTagPoses, KnownTagValue, Mask,
    MultiTagPose, Pose3, Quads, RefinedCorners, RejectedMarkers, Runs, TagPoseSolutions, TagPoses,
    Vector3,
};

struct CountingAllocator;

thread_local! {
    static COUNTING: Cell<bool> = const { Cell::new(false) };
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
}

fn note_allocation() {
    // `try_with` because the allocator also runs while thread-locals are
    // being torn down.
    let _ = COUNTING.try_with(|counting| {
        if counting.get() {
            let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
        }
    });
}

// SAFETY: every method forwards to `System` with the caller's arguments
// unchanged, so `System`'s guarantees carry over; the bookkeeping only
// touches const-initialised thread-locals, which never allocate.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        note_allocation();
        // SAFETY: forwarded unchanged; the caller upholds `alloc`'s contract.
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        note_allocation();
        // SAFETY: forwarded unchanged; the caller upholds `alloc_zeroed`'s
        // contract.
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        note_allocation();
        // SAFETY: forwarded unchanged; the caller upholds `realloc`'s
        // contract for `ptr`, which `System` allocated.
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: forwarded unchanged; `ptr` came from `System` with
        // `layout`.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

/// Heap allocation calls made by `call` on this thread.
fn allocations_during(call: impl FnOnce()) -> u64 {
    ALLOCATIONS.with(|count| count.set(0));
    COUNTING.with(|counting| counting.set(true));
    call();
    COUNTING.with(|counting| counting.set(false));
    ALLOCATIONS.with(Cell::get)
}

/// Held by every test: the stages' level and host-copy cache is
/// process-wide, and these tests replay the same frames, so a test running
/// beside another would see its cached levels evicted and rebuilt.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

// Shadow nodes: the Eidos node signatures, no work.

/// A prebuilt output, shared like the Eidos nodes share theirs.
struct Prebuilt<T>(Option<Arc<T>>);

impl<T> Default for Prebuilt<T> {
    fn default() -> Self {
        Self(None)
    }
}

impl<T> Prebuilt<T> {
    fn get(&mut self, make: impl FnOnce() -> T) -> Arc<T> {
        Arc::clone(self.0.get_or_insert_with(|| Arc::new(make())))
    }
}

type SlotMask = Prebuilt<Mask>;
type SlotRuns = Prebuilt<Runs>;
type SlotQuads = Prebuilt<Quads>;
type SlotDetections = Prebuilt<Detections>;
type SlotRefinedCorners = Prebuilt<RefinedCorners>;
type SlotMultiTagPose = Prebuilt<MultiTagPose>;

#[derive(Default)]
struct ShadowPoseState {
    poses: Prebuilt<TagPoses>,
    solutions: Prebuilt<TagPoseSolutions>,
}

fn empty_mask() -> Mask {
    Mask {
        mask: eidos_frame::allocate_mask(1, 1).expect("mask"),
        placement: Default::default(),
    }
}

#[node(id = "eidos:aruco.mask_prep", inputs(port(name = frame, type_key = "styx:framelease"), port(name = level, type_key = "styx:framelease"), config = MaskPrepConfig), outputs("mask"), state(SlotMask))]
fn shadow_mask_prep(
    _frame: &FrameLease,
    _level: Option<&FrameLease>,
    _config: MaskPrepConfig,
    state: &mut SlotMask,
) -> Result<Arc<Mask>, Fault> {
    Ok(state.get(empty_mask))
}

#[node(id = "eidos:aruco.mask_prep_runs", inputs(port(name = frame, type_key = "styx:framelease"), port(name = level, type_key = "styx:framelease"), config = MaskPrepConfig), outputs("runs"), state(SlotRuns))]
fn shadow_mask_prep_runs(
    _frame: &FrameLease,
    _level: Option<&FrameLease>,
    _config: MaskPrepConfig,
    state: &mut SlotRuns,
) -> Result<Arc<Runs>, Fault> {
    Ok(state.get(Runs::default))
}

#[node(id = "eidos:aruco.quads", inputs("mask", config = QuadConfig), outputs("quads"), state(SlotQuads))]
fn shadow_quads(
    mask: &Mask,
    _config: QuadConfig,
    state: &mut SlotQuads,
) -> Result<Arc<Quads>, Fault> {
    let placement = mask.placement;
    Ok(state.get(|| Quads {
        frame_width: placement.frame_width,
        frame_height: placement.frame_height,
        ..Quads::default()
    }))
}

#[node(id = "eidos:aruco.quads_from_runs", inputs("runs", config = QuadConfig), outputs("quads"), state(SlotQuads))]
fn shadow_quads_from_runs(
    runs: &Runs,
    _config: QuadConfig,
    state: &mut SlotQuads,
) -> Result<Arc<Quads>, Fault> {
    let placement = runs.placement;
    Ok(state.get(|| Quads {
        frame_width: placement.frame_width,
        frame_height: placement.frame_height,
        ..Quads::default()
    }))
}

#[node(id = "eidos:aruco.decode", inputs(port(name = frame, type_key = "styx:framelease"), "quads", config = DecodeConfig), outputs("detections"), state(SlotDetections))]
fn shadow_decode(
    _frame: &FrameLease,
    _quads: &Quads,
    _config: DecodeConfig,
    state: &mut SlotDetections,
) -> Result<Arc<Detections>, Fault> {
    Ok(state.get(Detections::default))
}

#[derive(Default)]
struct ShadowValidateState {
    kept: Prebuilt<Detections>,
    rejected: Prebuilt<RejectedMarkers>,
}

#[node(
    id = "eidos:aruco.validate",
    inputs(port(name = frame, type_key = "styx:framelease"), "detections", config = ValidateConfig),
    outputs("detections", "rejected"),
    state(ShadowValidateState)
)]
fn shadow_validate(
    _frame: &FrameLease,
    _detections: &Detections,
    _config: ValidateConfig,
    state: &mut ShadowValidateState,
) -> Result<(Arc<Detections>, Arc<RejectedMarkers>), Fault> {
    Ok((
        state.kept.get(Detections::default),
        state.rejected.get(RejectedMarkers::default),
    ))
}

#[node(id = "eidos:aruco.refine", inputs(port(name = frame, type_key = "styx:framelease"), "detections", config = RefineConfig), outputs("refined_corners"), state(SlotRefinedCorners))]
fn shadow_refine(
    _frame: &FrameLease,
    _detections: &Detections,
    _config: RefineConfig,
    state: &mut SlotRefinedCorners,
) -> Result<Arc<RefinedCorners>, Fault> {
    Ok(state.get(RefinedCorners::default))
}

#[node(id = "eidos:aruco.pose", inputs("detections", "refined_corners", "camera", config = PoseConfig), outputs("poses", "solutions"), state(ShadowPoseState))]
fn shadow_pose(
    _detections: &Detections,
    _refined_corners: Option<&RefinedCorners>,
    _camera: Option<CameraCalibration>,
    _config: PoseConfig,
    state: &mut ShadowPoseState,
) -> Result<(Arc<TagPoses>, Arc<TagPoseSolutions>), Fault> {
    Ok((
        state.poses.get(TagPoses::default),
        state.solutions.get(TagPoseSolutions::default),
    ))
}

#[node(id = "eidos:aruco.multi_tag_pose", inputs("detections", "refined_corners", "known_tags", "camera", "extrinsics", config = MultiTagPoseConfig), outputs("camera_pose"), state(SlotMultiTagPose))]
fn shadow_multi_tag_pose(
    _detections: &Detections,
    _refined_corners: Option<&RefinedCorners>,
    _known_tags: &KnownTagPoses,
    _camera: Option<CameraCalibration>,
    _extrinsics: Option<CameraExtrinsics>,
    _config: MultiTagPoseConfig,
    state: &mut SlotMultiTagPose,
) -> Result<Arc<MultiTagPose>, Fault> {
    Ok(state.get(MultiTagPose::default))
}

#[derive(Default)]
struct ShadowTrackedState {
    kept: Prebuilt<Detections>,
    rejected: Prebuilt<RejectedMarkers>,
    refined: Prebuilt<RefinedCorners>,
}

// Shadow nodes of the tracked stage nodes. Which of them run, and which
// conditional outputs they push, follows the frame's plan: the shadows
// replay the plan of `TrackedTagDetector` on the same frames (`SCHEDULE`),
// which the tracked stage nodes reproduce exactly (`tests/tracked_stages.rs`).

/// What one frame of a tracked detector does.
#[derive(Clone, Copy, Debug, Default)]
struct FrameSchedule {
    full: bool,
    recovery: bool,
    same_frame: bool,
}

thread_local! {
    static SCHEDULE: std::cell::RefCell<Vec<FrameSchedule>> =
        const { std::cell::RefCell::new(Vec::new()) };
    static TICK: Cell<usize> = const { Cell::new(0) };
}

/// The schedule of the frame being processed (the plan shadow advances it).
fn scheduled(advance: bool) -> FrameSchedule {
    let tick = TICK.with(|tick| {
        let now = tick.get();
        if advance {
            tick.set(now + 1);
            now
        } else {
            now.saturating_sub(1)
        }
    });
    SCHEDULE.with(|schedule| schedule.borrow().get(tick).copied().unwrap_or_default())
}

/// Stands in for `TrackState` (same type key).
#[derive(Default)]
struct ShadowTrackState;

impl Typed for ShadowTrackState {
    const KEY: TypeKey = TypeKey::new("eidos:track_state");
    const EXPR: TypeExpr = TypeExpr::Opaque(Self::KEY);
}

#[derive(Default)]
struct ShadowTrackPlanState {
    track: Prebuilt<ShadowTrackState>,
    windows: Prebuilt<TrackWindows>,
    probation: Prebuilt<TrackWindows>,
}

#[node(
    id = "eidos:detectors.track_plan",
    inputs(port(name = frame, type_key = "styx:framelease"), config = TrackedGroupConfig),
    outputs(
        "track",
        port(name = full_frame, type_key = "styx:framelease"),
        "windows",
        "probation",
        port(name = search_frame, type_key = "styx:framelease"),
        "sliced_quads",
        "coarse_windows",
        "band_windows"
    ),
    state(ShadowTrackPlanState)
)]
#[allow(clippy::type_complexity)]
fn shadow_track_plan(
    frame: Arc<FrameLease>,
    _config: TrackedGroupConfig,
    state: &mut ShadowTrackPlanState,
) -> Result<
    (
        Arc<ShadowTrackState>,
        Option<Arc<FrameLease>>,
        Option<Arc<TrackWindows>>,
        Option<Arc<TrackWindows>>,
        Option<Arc<FrameLease>>,
        Option<Arc<Quads>>,
        Option<Arc<TrackWindows>>,
        Option<Arc<TrackWindows>>,
    ),
    Fault,
> {
    let plan = scheduled(true);
    let track = state.track.get(ShadowTrackState::default);
    if plan.full {
        Ok((
            track,
            Some(Arc::clone(&frame)),
            None,
            None,
            Some(frame),
            None,
            None,
            None,
        ))
    } else {
        let windows = state.windows.get(TrackWindows::default);
        Ok((
            track,
            None,
            Some(Arc::clone(&windows)),
            Some(state.probation.get(TrackWindows::default)),
            None,
            None,
            Some(Arc::clone(&windows)),
            Some(windows),
        ))
    }
}

#[node(
    id = "eidos:detectors.track_windows",
    inputs(
        port(name = frame, type_key = "styx:framelease"),
        "windows",
        "full_quads",
        "sliced_quads",
        "track",
        config = TrackWindowsConfig
    ),
    outputs("quads"),
    state(SlotQuads)
)]
#[allow(clippy::too_many_arguments)]
fn shadow_track_windows(
    _frame: &FrameLease,
    windows: Option<&TrackWindows>,
    full_quads: Option<Arc<Quads>>,
    _sliced_quads: Option<Arc<Quads>>,
    _track: Option<&ShadowTrackState>,
    _config: TrackWindowsConfig,
    state: &mut SlotQuads,
) -> Result<Option<Arc<Quads>>, Fault> {
    Ok(match windows {
        Some(_) => Some(state.get(Quads::default)),
        None => full_quads,
    })
}

#[derive(Default)]
struct ShadowTrackLossState {
    windows: Prebuilt<TrackWindows>,
}

#[node(
    id = "eidos:detectors.track_probation",
    inputs(port(name = frame, type_key = "styx:framelease"), "track", "probation"),
    outputs("detections", "rejected", "refined_corners")
)]
#[allow(clippy::type_complexity)]
fn shadow_track_probation(
    _frame: &FrameLease,
    _track: &ShadowTrackState,
    _probation: &TrackWindows,
) -> Result<
    (
        Option<Arc<Detections>>,
        Option<Arc<RejectedMarkers>>,
        Option<Arc<RefinedCorners>>,
    ),
    Fault,
> {
    Ok((None, None, None))
}

#[node(
    id = "eidos:detectors.track_loss",
    inputs(
        port(name = frame, type_key = "styx:framelease"),
        "track",
        "windows",
        "detections",
        "refined_corners",
        "probation_detections",
        "probation_refined_corners"
    ),
    outputs(
        port(name = second_frame, type_key = "styx:framelease"),
        "recovery_windows",
        port(name = full_frame, type_key = "styx:framelease"),
        "second_pass"
    ),
    state(ShadowTrackLossState)
)]
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn shadow_track_loss(
    frame: Arc<FrameLease>,
    _track: &ShadowTrackState,
    _windows: &TrackWindows,
    _detections: &Detections,
    _refined_corners: &RefinedCorners,
    _probation_detections: Option<&Detections>,
    _probation_refined_corners: Option<&RefinedCorners>,
    state: &mut ShadowTrackLossState,
) -> Result<
    (
        Option<Arc<FrameLease>>,
        Option<Arc<TrackWindows>>,
        Option<Arc<FrameLease>>,
        bool,
    ),
    Fault,
> {
    let plan = scheduled(false);
    if plan.recovery {
        let windows = state.windows.get(TrackWindows::default);
        Ok((Some(frame), Some(windows), None, true))
    } else if plan.same_frame {
        Ok((Some(Arc::clone(&frame)), None, Some(frame), true))
    } else {
        Ok((None, None, None, false))
    }
}

#[node(
    id = "eidos:detectors.track_coarse",
    inputs(
        port(name = frame, type_key = "styx:framelease"),
        "track",
        "windows",
        "second_pass",
        "detections",
        "refined_corners",
        "probation_detections",
        "probation_refined_corners"
    ),
    outputs("detections", "rejected", "refined_corners")
)]
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn shadow_track_coarse(
    _frame: &FrameLease,
    _track: &ShadowTrackState,
    _windows: &TrackWindows,
    _second_pass: Option<bool>,
    _detections: &Detections,
    _refined_corners: &RefinedCorners,
    _probation_detections: Option<&Detections>,
    _probation_refined_corners: Option<&RefinedCorners>,
) -> Result<
    (
        Option<Arc<Detections>>,
        Option<Arc<RejectedMarkers>>,
        Option<Arc<RefinedCorners>>,
    ),
    Fault,
> {
    Ok((None, None, None))
}

#[node(
    id = "eidos:detectors.track_fine_windows",
    inputs(
        port(name = frame, type_key = "styx:framelease"),
        "track",
        "windows",
        port(name = full_frame, type_key = "styx:framelease"),
        "detections",
        "rejected",
        "refined_corners"
    ),
    outputs("detections", "rejected", "refined_corners")
)]
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn shadow_track_fine_windows(
    _frame: &FrameLease,
    _track: &ShadowTrackState,
    _windows: Option<&TrackWindows>,
    _full_frame: Option<&FrameLease>,
    detections: Arc<Detections>,
    rejected: Arc<RejectedMarkers>,
    refined_corners: Arc<RefinedCorners>,
) -> Result<(Arc<Detections>, Arc<RejectedMarkers>, Arc<RefinedCorners>), Fault> {
    Ok((detections, rejected, refined_corners))
}

#[node(
    id = "eidos:detectors.track_fine_band",
    inputs(
        port(name = frame, type_key = "styx:framelease"),
        "track",
        "windows",
        "second_pass"
    ),
    outputs("detections", "rejected", "refined_corners")
)]
#[allow(clippy::type_complexity)]
fn shadow_track_fine_band(
    _frame: &FrameLease,
    _track: &ShadowTrackState,
    _windows: &TrackWindows,
    _second_pass: Option<bool>,
) -> Result<
    (
        Option<Arc<Detections>>,
        Option<Arc<RejectedMarkers>>,
        Option<Arc<RefinedCorners>>,
    ),
    Fault,
> {
    Ok((None, None, None))
}

#[node(
    id = "eidos:detectors.track_update",
    inputs(
        "track",
        "detections",
        "rejected",
        "refined_corners",
        "second_quads",
        "second_detections",
        "second_rejected",
        "second_refined_corners",
        "probation_detections",
        "probation_rejected",
        "probation_refined_corners",
        "coarse_detections",
        "coarse_rejected",
        "coarse_refined_corners",
        "band_detections",
        "band_rejected",
        "band_refined_corners",
        port(name = full_frame, type_key = "styx:framelease"),
        "full_rejected"
    ),
    outputs("detections", "rejected", "refined_corners"),
    state(ShadowTrackedState)
)]
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn shadow_track_update(
    _track: &ShadowTrackState,
    detections: Arc<Detections>,
    rejected: Arc<RejectedMarkers>,
    refined_corners: Arc<RefinedCorners>,
    second_quads: Option<&Quads>,
    second_detections: Option<Arc<Detections>>,
    second_rejected: Option<Arc<RejectedMarkers>>,
    second_refined_corners: Option<Arc<RefinedCorners>>,
    _probation_detections: Option<Arc<Detections>>,
    _probation_rejected: Option<Arc<RejectedMarkers>>,
    _probation_refined_corners: Option<Arc<RefinedCorners>>,
    _coarse_detections: Option<Arc<Detections>>,
    _coarse_rejected: Option<Arc<RejectedMarkers>>,
    _coarse_refined_corners: Option<Arc<RefinedCorners>>,
    _band_detections: Option<Arc<Detections>>,
    _band_rejected: Option<Arc<RejectedMarkers>>,
    _band_refined_corners: Option<Arc<RefinedCorners>>,
    _full_frame: Option<&FrameLease>,
    _full_rejected: Option<&RejectedMarkers>,
    state: &mut ShadowTrackedState,
) -> Result<(Arc<Detections>, Arc<RejectedMarkers>, Arc<RefinedCorners>), Fault> {
    let plan = scheduled(false);
    Ok(
        match (
            second_quads,
            second_detections,
            second_rejected,
            second_refined_corners,
        ) {
            (Some(_), Some(full), Some(full_rejected), Some(full_refined)) if plan.same_frame => {
                (full, full_rejected, full_refined)
            }
            (Some(_), Some(_), Some(_), Some(_)) => (
                state.kept.get(Detections::default),
                state.rejected.get(RejectedMarkers::default),
                state.refined.get(RefinedCorners::default),
            ),
            _ => (detections, rejected, refined_corners),
        },
    )
}

fn shadow_registry() -> Registry {
    let mut registry = Registry::new();
    for record in [
        &SHADOW_MASK_PREP_NODE,
        &SHADOW_MASK_PREP_RUNS_NODE,
        &SHADOW_QUADS_NODE,
        &SHADOW_QUADS_FROM_RUNS_NODE,
        &SHADOW_DECODE_NODE,
        &SHADOW_VALIDATE_NODE,
        &SHADOW_REFINE_NODE,
        &SHADOW_POSE_NODE,
        &SHADOW_MULTI_TAG_POSE_NODE,
        &SHADOW_TRACK_PLAN_NODE,
        &SHADOW_TRACK_WINDOWS_NODE,
        &SHADOW_TRACK_LOSS_NODE,
        &SHADOW_TRACK_PROBATION_NODE,
        &SHADOW_TRACK_COARSE_NODE,
        &SHADOW_TRACK_FINE_WINDOWS_NODE,
        &SHADOW_TRACK_FINE_BAND_NODE,
        &SHADOW_TRACK_UPDATE_NODE,
    ] {
        registry.register(record).expect("register shadow node");
    }
    eidos_daedalus::register_copy_nodes(&mut registry).expect("register copy nodes");
    registry
}

/// The camera of the pose tails, 600 px focal length on the 640x400
/// scenes.
fn camera() -> CameraCalibration {
    CameraCalibration {
        lens: Lens::Fisheye,
        fx: 600.0,
        fy: 600.0,
        cx: 320.0,
        cy: 200.0,
        width: 640,
        height: 400,
        ..CameraCalibration::default()
    }
}

fn extrinsics() -> CameraExtrinsics {
    CameraExtrinsics {
        rig_from_camera: Pose3 {
            translation: Vector3 {
                x: 0.0,
                y: 0.0,
                z: 0.5,
            },
            ..Pose3::default()
        },
    }
}

fn compile_serial(registry: &Registry, template: &DetectorTemplate) -> LoadedHost {
    let mut host = common::compile(registry, detector_graph(template).expect("graph"));
    // Held inputs: pushed once, seen every frame.
    if template.camera == CameraInput::GraphInput {
        host.host()
            .feed_typed(ports::CAMERA, Arc::new(camera()))
            .expect("feed camera");
    }
    if template
        .multi_tag_pose
        .as_ref()
        .is_some_and(|multi| multi.extrinsics == StructuredInput::GraphInput)
    {
        host.host()
            .feed_typed(ports::EXTRINSICS, Arc::new(extrinsics()))
            .expect("feed extrinsics");
    }
    host
}

/// One frame through `host`: push, tick, take and drop every output.
fn round_trip(host: &mut LoadedHost, frame: &Arc<FrameLease>) -> usize {
    host.host()
        .feed_typed(ports::FRAME, Arc::clone(frame))
        .expect("feed frame");
    let report = host.step().expect("tick");
    assert_eq!(report.faults, 0, "step faulted: {report:?}");
    let mut detections = 0;
    if let Ok(Some(found)) = host.host().take_value(ports::DETECTIONS)
        && let Some(det) = found.typed::<Detections>()
    {
        detections = det.detections.items.len();
    }
    for port in [
        ports::REJECTED,
        ports::REFINED_CORNERS,
        ports::POSES,
        ports::POSE_SOLUTIONS,
        ports::MULTI_TAG_POSE,
    ] {
        let _ = host.host().take_value(port);
    }
    detections
}

/// Allocations per frame over `frames`, after two warm-up passes: a node
/// alternates between pooled outputs while the graph still holds the last
/// one, and each pooled output grows to the largest frame it has seen.
/// Three measured passes, every frame of each: the counts repeat exactly.
fn allocations_per_frame(host: &mut LoadedHost, frames: &[Arc<FrameLease>]) -> (Vec<u64>, usize) {
    for frame in frames.iter().chain(frames) {
        round_trip(host, frame);
    }
    let mut detections = 0;
    let mut counts: Vec<u64> = Vec::new();
    for _ in 0..3 {
        counts.extend(
            frames
                .iter()
                .chain(frames)
                .map(|frame| allocations_during(|| detections += round_trip(host, frame))),
        );
    }
    (counts, detections / 3)
}

#[test]
fn detector_graph_allocates_nothing_in_eidos_nodes_per_frame() {
    let _serial = serial();
    let kind = ArucoDictionaryKind::Aruco4x4_50;
    let frames: Vec<Arc<FrameLease>> = (0..4)
        .map(|index| {
            Arc::new(common::with_half_level(common::marker_scene(
                kind,
                &[3, 10, 17, 24],
                640,
                400,
                index * 5,
                index as u64 + 1,
            )))
        })
        .collect();
    // Also a frame with no companion: mask prep downscales it itself.
    let mut frames_without_level = frames.clone();
    frames_without_level.push(Arc::new(common::marker_scene(
        kind,
        &[3, 10, 17, 24],
        640,
        400,
        3,
        9,
    )));

    let eidos = common::registry();
    let shadow = shadow_registry();

    let pose = PoseConfig::default();
    // The scene's markers on a wall 2 m away, for the multi-tag pose tail.
    let tag = |id: u32, x: f64| KnownTagValue {
        id,
        side: 0.1,
        reference_from_tag: Pose3 {
            translation: Vector3 { x, y: 0.0, z: 2.0 },
            ..Pose3::default()
        },
        ..KnownTagValue::default()
    };
    let known_tags = KnownTagPoses {
        tags: vec![tag(3, -0.6), tag(10, -0.2), tag(17, 0.2), tag(24, 0.6)],
    };
    let multi_tag_pose = MultiTagPoseTemplate {
        config: MultiTagPoseConfig::default(),
        known_tags: known_tags.clone(),
        extrinsics: StructuredInput::Constant(extrinsics()),
    };
    let held_multi_tag_pose = MultiTagPoseTemplate {
        config: MultiTagPoseConfig::default(),
        known_tags,
        extrinsics: StructuredInput::GraphInput,
    };
    let templates = [
        DetectorTemplate::default(),
        DetectorTemplate {
            route: MaskRoute::Mask,
            pose: Some(pose),
            multi_tag_pose: Some(multi_tag_pose.clone()),
            camera: CameraInput::Constant(camera()),
            ..DetectorTemplate::default()
        },
        DetectorTemplate {
            validate_stage: false,
            ..DetectorTemplate::default()
        },
        DetectorTemplate {
            refine: false,
            pose: Some(pose),
            multi_tag_pose: Some(held_multi_tag_pose),
            camera: CameraInput::GraphInput,
            ..DetectorTemplate::default()
        },
        // No camera: the pose tails report uncalibrated.
        DetectorTemplate {
            pose: Some(pose),
            multi_tag_pose: Some(multi_tag_pose),
            ..DetectorTemplate::default()
        },
    ];
    for template in &templates {
        for frames in [&frames, &frames_without_level] {
            let (counts, detections) =
                allocations_per_frame(&mut compile_serial(&eidos, template), frames);
            let (baseline, _) =
                allocations_per_frame(&mut compile_serial(&shadow, template), frames);
            assert!(
                detections >= 4 * frames.len(),
                "{template:?}: the frames should decode markers, got {detections}"
            );
            assert_eq!(
                counts, baseline,
                "{template:?}: allocations per frame, Eidos nodes vs shadow nodes"
            );
        }
    }
}

/// The tracked group (its stage nodes) with `config`'s schedule and loss
/// policy.
fn tracked_group_graph(registry: &Registry, config: &TrackedGroupConfig) -> LoadedHost {
    let template = TrackedDetectorTemplate {
        tracking: TrackingOverrides {
            loss_search: Some(config.loss_search),
            loss_escalation_change: Some(config.loss_escalation_change),
            ..TrackingOverrides::default()
        },
        ..TrackedDetectorTemplate::new(Dictionary::Aruco4x4_50, config.full_search_every)
    };
    common::compile(
        registry,
        tracked_detector_graph(&template).expect("tracked group graph"),
    )
}

#[test]
fn tracked_stage_nodes_allocate_nothing_in_eidos_code_per_frame() {
    let _serial = serial();
    let kind = ArucoDictionaryKind::Aruco4x4_50;
    // Markers drifting, jumping (recovery windows, losses), and two
    // leaving: the passes cover full searches, tracked frames, recovery
    // passes and, with `same_frame`, frames searched again in full.
    let mut frames: Vec<Arc<FrameLease>> = Vec::new();
    let mut shift = 0;
    for index in 0..12usize {
        shift += match index {
            4 => 20,
            8 => 90,
            _ => 3,
        };
        let ids: &[u32] = if index == 10 {
            &[3, 10]
        } else {
            &[3, 10, 17, 24]
        };
        frames.push(Arc::new(common::with_half_level(common::marker_scene(
            kind,
            ids,
            640,
            400,
            shift,
            index as u64 + 1,
        ))));
    }
    let eidos = common::registry();
    let shadow = shadow_registry();
    let uncached: Vec<Arc<FrameLease>> = frames
        .iter()
        .map(|frame| Arc::new(common::uncached(frame)))
        .collect();
    let mut seen = FrameSchedule::default();
    for loss_search in [LossSearch::Recover, LossSearch::SameFrame] {
        let config = TrackedGroupConfig {
            full_search_every: 5,
            loss_search,
            loss_escalation_change: 0.0,
            ..TrackedGroupConfig::default()
        };
        // The plan of every tick `allocations_per_frame` runs (two warm-up
        // passes and three measured ones, each over `frames` twice), from
        // the detector itself.
        let mut detector = config.detector();
        let mut out = eidos_detectors::aruco::TrackedTagOutput::default();
        let schedule: Vec<FrameSchedule> = (0..10)
            .flat_map(|_| frames.iter())
            .map(|frame| {
                let level = half_level(frame);
                let report = detector
                    .apply_into(
                        eidos_detectors::aruco::TrackedTagArgs {
                            frame: (&**frame).into(),
                            level: (&level).into(),
                        },
                        &mut out,
                    )
                    .expect("detector");
                FrameSchedule {
                    full: !report.tracked_pass,
                    recovery: report.recovery_pass,
                    same_frame: report.tracked_pass && report.plan.full_search.is_some(),
                }
            })
            .collect();
        for plan in &schedule {
            seen.full |= plan.full;
            seen.recovery |= plan.recovery;
            seen.same_frame |= plan.same_frame;
        }
        SCHEDULE.with(|cell| *cell.borrow_mut() = schedule);
        let (counts, detections) =
            allocations_per_frame(&mut tracked_group_graph(&eidos, &config), &frames);
        TICK.with(|tick| tick.set(0));
        let (baseline, _) =
            allocations_per_frame(&mut tracked_group_graph(&shadow, &config), &frames);
        assert!(
            detections >= 2 * frames.len(),
            "the frames should decode markers, got {detections}"
        );
        assert_eq!(
            counts, baseline,
            "tracked stage nodes ({loss_search:?}): allocations per frame, Eidos nodes vs shadow nodes"
        );
        // The same frames over uncached dma-bufs: the stages read the level
        // in place, and nothing more is allocated.
        TICK.with(|tick| tick.set(0));
        let (counts, _) =
            allocations_per_frame(&mut tracked_group_graph(&eidos, &config), &uncached);
        TICK.with(|tick| tick.set(0));
        let (baseline, _) =
            allocations_per_frame(&mut tracked_group_graph(&shadow, &config), &uncached);
        assert_eq!(
            counts, baseline,
            "tracked stage nodes ({loss_search:?}, uncached): allocations per frame, Eidos nodes vs shadow nodes"
        );
    }
    assert!(
        seen.full && seen.recovery && seen.same_frame,
        "the frames should cover every path: {seen:?}"
    );
}

// Config ports cost nothing per frame: a node reading a derived config
// (with an enum constant) allocates exactly what one without config does.

#[node(id = "probe:probe.plain", inputs(port(name = frame, type_key = "styx:framelease")), outputs(port(name = frame, type_key = "styx:framelease")))]
fn probe_plain(frame: Arc<FrameLease>) -> Result<Arc<FrameLease>, Fault> {
    Ok(frame)
}

#[node(id = "probe:probe.configured", inputs(port(name = frame, type_key = "styx:framelease"), config = DecodeConfig), outputs(port(name = frame, type_key = "styx:framelease")))]
fn probe_configured(
    frame: Arc<FrameLease>,
    config: DecodeConfig,
) -> Result<Arc<FrameLease>, Fault> {
    assert_eq!(config.dictionary, Dictionary::AprilTag36h11);
    assert_eq!(config.sampler, Sampler::Point);
    Ok(frame)
}

#[test]
fn derived_config_ports_allocate_nothing_per_frame() {
    let _serial = serial();
    let mut registry = Registry::new();
    registry.register(&PROBE_PLAIN_NODE).expect("probe plain");
    registry
        .register(&PROBE_CONFIGURED_NODE)
        .expect("probe configured");
    let frame = Arc::new(common::marker_scene(
        ArucoDictionaryKind::Aruco4x4_50,
        &[3],
        160,
        96,
        0,
        1,
    ));
    let mut counts = Vec::new();
    for id in ["probe:probe.plain", "probe:probe.configured"] {
        let mut b = TestGraph::new();
        b.host_frame_input("frame", false);
        b.add_node(id, "probe");
        b.from_host("frame", "probe", "frame");
        b.to_host("probe", "frame", "out");
        if id.ends_with("configured") {
            b.set_const("probe", "dictionary", Lit::Str("apriltag_36h11".into()));
            b.set_const("probe", "sampler", Lit::Str("POINT".into()));
        }
        let mut host = common::compile(&registry, b.build());
        let mut step = || {
            host.host()
                .feed_typed("frame", Arc::clone(&frame))
                .expect("feed frame");
            let report = host.step().expect("tick");
            assert_eq!(report.faults, 0, "step faulted: {report:?}");
            assert!(host.host().take_value("out").expect("take").is_some());
        };
        for _ in 0..4 {
            step();
        }
        counts.push(
            (0..8)
                .map(|_| allocations_during(&mut step))
                .collect::<Vec<_>>(),
        );
    }
    assert_eq!(
        counts[0], counts[1],
        "allocations per frame without and with config"
    );
}

/// The tracked group, then (with `with_pose`) the tag pose and the multi-tag
/// pose on its detections.
fn tracked_pose_graph(
    registry: &Registry,
    known_tags: &KnownTagPoses,
    with_pose: bool,
) -> LoadedHost {
    let every = TrackedGroupConfig::default().full_search_every;
    let mut template = TrackedDetectorTemplate::new(Dictionary::Aruco4x4_50, every);
    if with_pose {
        template.pose = Some(PoseConfig::default());
        template.multi_tag_pose = Some(MultiTagPoseTemplate {
            config: MultiTagPoseConfig::default(),
            known_tags: known_tags.clone(),
            extrinsics: StructuredInput::Constant(extrinsics()),
        });
        template.camera = CameraInput::Constant(camera());
    }
    common::compile(
        registry,
        tracked_detector_graph(&template).expect("tracked pose graph"),
    )
}

/// The tag pose and multi-tag pose stages add no heap allocation per tick:
/// with them, the graph's count equals the count of the tracked group alone,
/// frame by frame, over 192 steady-state ticks.
///
/// This is the assertion the test can make. Literal zero per tick is not
/// reachable: Daedalus's graph bookkeeping allocates on some ticks. The
/// comparison with the shadow graph is not used: on this sequence the Eidos
/// group itself allocates once more than its shadow on the ticks where two
/// tracks leave (2 against 1, the same in both graphs with or without the
/// pose tails), so that difference is not attributed to graph overhead here.
#[test]
fn pose_tails_allocate_nothing_per_tick_over_tracked_group() {
    let _serial = serial();
    let kind = ArucoDictionaryKind::Aruco4x4_50;
    // Markers drifting, jumping, and one frame where two leave: full
    // searches, tracked frames and lost tracks all run in the window.
    let mut frames: Vec<Arc<FrameLease>> = Vec::new();
    let mut shift = 0;
    for index in 0..24usize {
        shift += match index {
            6 => 30,
            15 => 90,
            _ => 3,
        };
        let ids: &[u32] = if index == 19 {
            &[3, 10]
        } else {
            &[3, 10, 17, 24]
        };
        frames.push(Arc::new(common::with_half_level(common::marker_scene(
            kind,
            ids,
            640,
            400,
            shift,
            index as u64 + 1,
        ))));
    }
    let tag = |id: u32, x: f64| KnownTagValue {
        id,
        side: 0.1,
        reference_from_tag: Pose3 {
            translation: Vector3 { x, y: 0.0, z: 2.0 },
            ..Pose3::default()
        },
        ..KnownTagValue::default()
    };
    let known_tags = KnownTagPoses {
        tags: vec![tag(3, -0.6), tag(10, -0.2), tag(17, 0.2), tag(24, 0.6)],
    };
    let eidos = common::registry();

    let mut with_pose = tracked_pose_graph(&eidos, &known_tags, true);
    let mut group_only = tracked_pose_graph(&eidos, &known_tags, false);
    // Warm-up: two passes, so the pooled outputs have grown.
    for frame in frames.iter().chain(&frames) {
        round_trip(&mut with_pose, frame);
        round_trip(&mut group_only, frame);
    }
    // Steady state: three passes over the frames, each tick counted in both
    // graphs; every tick's counts must match.
    let passes = 3;
    let mut detected = 0;
    for pass in 0..passes {
        for (index, frame) in frames.iter().enumerate() {
            let mut found = 0;
            let counts = allocations_during(|| found = round_trip(&mut with_pose, frame));
            let group_counts = allocations_during(|| {
                round_trip(&mut group_only, frame);
            });
            detected += found;
            assert_eq!(
                counts, group_counts,
                "pass {pass} frame {index}: tick allocations with the pose tails against the tracked group alone"
            );
        }
    }
    assert!(
        detected >= 2 * passes * frames.len(),
        "the frames should decode markers, got {detected}"
    );
}
