//! `motion.track_points`: pyramidal Lucas-Kanade tracking of image points
//! from the previous frame into this one.
//!
//! The node keeps the previous frame's luma in its state (a copy, as
//! `motion.sparse_flow` keeps it) and names each frame with a generation, so
//! the tracker reuses the previous frame's pyramid instead of packing it again
//! (`SparseLucasKanade::track_chained_into`). The first frame, and a frame of
//! another size than the last, track nothing: every point is `pending`.
//!
//! A point that is not a finite position is `invalid`, and one outside the
//! frame is `out_of_bounds`; neither is tracked, and neither makes the call
//! fail. The output has one point per input point, in order, so a bad point
//! in one tick is still there, with its status, in the next.

use std::sync::Arc;

use daedalus::macros::node;
use daedalus::runtime::NodeError;
use daedalus::{DaedalusToValue, NodeConfig};
use eidos_core::FrameLease;
use eidos_frame::LumaPolicy;
use eidos_frame::catalog::frame_size;
use eidos_motion::catalog::PreviousLuma;
use eidos_motion::{
    FlowVector, FrameGeneration, MotionPoint, SparseFlowObservation, SparseFlowStatus,
    SparseLucasKanade, SparseLucasKanadeArgs, SparseLucasKanadeConfig,
};

use crate::support::{CachedStage, OutputPool, node_error, wait_complete};
use crate::types::{ImagePoints, TrackStatus, TrackedPoint, TrackedPoints};

/// `motion.track_points`: the window, the pyramid and the iteration limits
/// (`SparseLucasKanadeConfig`, OpenCV's `calcOpticalFlowPyrLK` terms).
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig, DaedalusToValue)]
pub struct TrackPointsConfig {
    #[port(
        default = 7,
        min = 1,
        max = 63,
        description = "The tracking window is 2 * window_radius + 1 pixels square."
    )]
    pub window_radius: u32,
    #[port(
        default = 3,
        min = 1,
        max = 8,
        description = "Pyramid levels including the full-size one."
    )]
    pub pyramid_levels: u8,
    #[port(
        default = 10,
        min = 1,
        max = 1000,
        description = "Newton steps per pyramid level at most."
    )]
    pub max_iterations: u16,
    #[port(
        default = 0.01,
        min = 0.000001,
        max = 10.0,
        description = "A step at most this long, in pixels, ends a level."
    )]
    pub epsilon: f64,
    #[port(
        default = 0.0001,
        min = 0.0,
        max = 1.0,
        description = "Windows with a weaker smallest gradient eigenvalue than this are low texture."
    )]
    pub min_eigenvalue: f64,
}

impl Default for TrackPointsConfig {
    fn default() -> Self {
        Self {
            window_radius: 7,
            pyramid_levels: 3,
            max_iterations: 10,
            epsilon: 0.01,
            min_eigenvalue: 0.0001,
        }
    }
}

impl TrackPointsConfig {
    /// The tracker's configuration.
    pub(crate) fn tracker(&self) -> SparseLucasKanade {
        SparseLucasKanade::new(SparseLucasKanadeConfig {
            window_radius: self.window_radius,
            pyramid_levels: self.pyramid_levels,
            max_iterations: self.max_iterations,
            epsilon: self.epsilon as f32,
            min_eigenvalue: self.min_eigenvalue as f32,
            luma_policy: LumaPolicy::PreferNative,
        })
    }
}

/// What became of one input point before tracking: tracked (the next
/// entry of the tracker's output), or fixed with a status.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Slot {
    Track,
    Fixed(TrackStatus),
}

#[derive(Default)]
pub struct TrackPointsState {
    stage: CachedStage<TrackPointsConfig, SparseLucasKanade>,
    previous: PreviousLuma,
    /// The generation of the frame `previous` holds.
    previous_generation: Option<u64>,
    /// The last generation handed out; each call takes the next.
    generation: u64,
    slots: Vec<Slot>,
    points: Vec<MotionPoint>,
    observations: Vec<SparseFlowObservation>,
    outputs: OutputPool<TrackedPoints>,
}

fn status_of(status: SparseFlowStatus) -> TrackStatus {
    match status {
        SparseFlowStatus::Pending => TrackStatus::Pending,
        SparseFlowStatus::Tracked => TrackStatus::Tracked,
        SparseFlowStatus::OutOfBounds => TrackStatus::OutOfBounds,
        SparseFlowStatus::LowTexture => TrackStatus::LowTexture,
        SparseFlowStatus::NotConverged => TrackStatus::NotConverged,
    }
}

/// Tracks `points` from the previous frame into `frame`: one output point
/// per input point, in order, at its position in `frame` with its status.
/// Invalid and out-of-frame inputs are reported as `invalid` and
/// `out_of_bounds` at their input position, and the rest are tracked.
#[node(
    id = "motion.track_points",
    summary = "Pyramidal Lucas-Kanade tracking of image points from the previous frame, with a status per point",
    inputs("frame", "points", config = TrackPointsConfig),
    outputs("tracked"),
    state(TrackPointsState)
)]
pub fn track_points(
    frame: Arc<FrameLease>,
    points: &ImagePoints,
    config: TrackPointsConfig,
    state: &mut TrackPointsState,
) -> Result<Arc<TrackedPoints>, NodeError> {
    wait_complete(&frame)?;
    let TrackPointsState {
        stage,
        previous,
        previous_generation,
        generation,
        slots,
        points: motion_points,
        observations,
        outputs,
    } = state;
    let tracker = stage.get(config, TrackPointsConfig::tracker);
    let (width, height) = frame_size(&frame);
    // Classified in f32, the precision the tracker checks positions in.
    slots.clear();
    motion_points.clear();
    for point in &points.points {
        let (x, y) = (point.x as f32, point.y as f32);
        if !x.is_finite() || !y.is_finite() {
            slots.push(Slot::Fixed(TrackStatus::Invalid));
        } else if x < 0.0 || y < 0.0 || x >= width as f32 || y >= height as f32 {
            slots.push(Slot::Fixed(TrackStatus::OutOfBounds));
        } else {
            slots.push(Slot::Track);
            motion_points.push(MotionPoint { x, y });
        }
    }
    *generation += 1;
    let current = *generation;
    observations.clear();
    match (previous.of_size(&frame), *previous_generation) {
        (Some(prev), Some(prev_generation)) if !motion_points.is_empty() => tracker
            .track_chained_into(
                SparseLucasKanadeArgs {
                    prev,
                    current: &frame,
                    points: motion_points.as_slice(),
                },
                FrameGeneration(prev_generation),
                FrameGeneration(current),
                observations,
            )
            .map_err(node_error)?,
        _ => {
            observations.clear();
            observations.extend(motion_points.iter().map(|&start| SparseFlowObservation {
                flow: FlowVector {
                    start,
                    end: start,
                    dx: 0.0,
                    dy: 0.0,
                },
                status: SparseFlowStatus::Pending,
                error: 0.0,
            }));
        }
    }
    previous.store(&frame).map_err(node_error)?;
    *previous_generation = Some(current);
    outputs.fill(
        || Ok::<_, NodeError>(TrackedPoints::default()),
        |out| {
            out.points.clear();
            let mut tracked = observations.iter();
            for (slot, input) in slots.iter().zip(&points.points) {
                let point = match slot {
                    Slot::Fixed(status) => TrackedPoint {
                        x: input.x,
                        y: input.y,
                        status: *status,
                        error: 0.0,
                    },
                    Slot::Track => {
                        let Some(observation) = tracked.next() else {
                            return Err(NodeError::Handler(
                                "point tracker returned fewer points than it was given".to_owned(),
                            ));
                        };
                        TrackedPoint {
                            x: f64::from(observation.flow.end.x),
                            y: f64::from(observation.flow.end.y),
                            status: status_of(observation.status),
                            error: f64::from(observation.error),
                        }
                    }
                };
                out.points.push(point);
            }
            Ok::<(), NodeError>(())
        },
    )
}
