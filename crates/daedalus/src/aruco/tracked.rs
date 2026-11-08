//! The tracked detector as one node: full search on a schedule, windows
//! around predicted tags in between (`eidos_detectors::aruco::TrackedTagDetector`),
//! with the track table in node state.
//!
//! The node runs the same chain as the detector group (run route, decode
//! without its own validation, the validation gates, corner refinement) and
//! has the group's config ports, plus the tracking ports. Its outputs are
//! the group's: a graph can swap `eidos:detectors.apriltag` for
//! `eidos:detectors.apriltag_tracked` without rewiring. What a tracked
//! frame guarantees against full search is in the `TrackedTagDetector`
//! docs and `docs/daedalus.md`.

use std::sync::Arc;

use daedalus::macros::node;
use daedalus::runtime::NodeError;
use eidos_core::FrameLease;
use eidos_detectors::aruco::{
    TrackedFrameReport, TrackedTagArgs, TrackedTagDetector, TrackedTagOutput, TrackedTagSlices,
};
use eidos_frame::ResidentLuma;

use super::mask::LevelSource;
use super::sliced::{drive_slices, sliced_level};
use super::tracked_config::TrackedGroupConfig;
use crate::support::{OutputPool, frame_size, node_error, wait_complete};
use crate::types::{Detections, RefinedCorners, RejectedMarkers};

/// Node state: the detector with its track table, the level source and the
/// reused outputs.
#[derive(Default)]
pub struct TrackedDetectState {
    detector: Option<(TrackedGroupConfig, TrackedTagDetector)>,
    source: LevelSource,
    out: TrackedTagOutput,
    detections: OutputPool<Detections>,
    rejected: OutputPool<RejectedMarkers>,
    refined: OutputPool<RefinedCorners>,
    report: TrackedFrameReport,
    /// A sliced frame's state between its slices.
    slices: TrackedTagSlices,
    /// The searched level copied once into host memory when the CPU reads
    /// it uncached (`CpuAccess::Uncached`); read in place otherwise.
    resident: ResidentLuma,
}

impl TrackedDetectState {
    /// What the last frame did (full search or tracked, windows, tracks).
    pub fn last_report(&self) -> TrackedFrameReport {
        self.report
    }
}

/// Tracked ArUco/AprilTag detection: validated detections, rejections and
/// refined corners, like the detector group, searching only windows around
/// tracked tags between full searches.
///
/// A sliced frame, handed out while its rows are still being written
/// (`FrameLease::progress`) with its level as a companion that fills with
/// it, is detected as it arrives: the rows final when the node runs start
/// the work they allow, and each later slice the work it allows
/// (`TrackedTagDetector::begin_frame` / `rows_ready`), so only the rest is
/// left once the frame completes (`finish`). The detections are exactly
/// those of the complete frame. A sliced frame without that level is read
/// once complete. A frame that fails, or whose rows stop arriving for
/// half a second, is an error, and the tracks are as before it.
#[node(
    id = "detectors.tracked_detect",
    summary = "ArUco/AprilTag detection with tag tracking: full search on a schedule, windows around predicted tags in between",
    inputs("frame", config = TrackedGroupConfig),
    outputs("detections", "rejected", "refined_corners"),
    state(TrackedDetectState)
)]
#[allow(clippy::type_complexity)]
pub fn tracked_detect(
    frame: Arc<FrameLease>,
    config: TrackedGroupConfig,
    state: &mut TrackedDetectState,
) -> Result<(Arc<Detections>, Arc<RejectedMarkers>, Arc<RefinedCorners>), NodeError> {
    // The shared frame, for its level shared across the stages.
    let shared_frame = frame;
    let frame: &FrameLease = &shared_frame;
    let TrackedDetectState {
        detector: slot,
        source,
        out,
        detections,
        rejected,
        refined,
        report,
        slices,
        resident,
    } = state;
    let shape = config.shape();
    // Rebuilt (tracks dropped) only when a parameter other than the
    // per-frame `full_search` request changes.
    let detector = match slot.take() {
        Some((built_for, built)) if built_for == shape => &mut slot.insert((shape, built)).1,
        _ => &mut slot.insert((shape, config.detector())).1,
    };
    if config.full_search {
        detector.request_full_search();
    }
    let (frame_width, frame_height) = match sliced_level(frame, config.pyramid_level) {
        Some(level) => {
            drive_slices(
                detector,
                TrackedTagArgs { frame, level },
                slices,
                resident,
                |detector, args, slices| detector.begin_frame(args, slices),
            )?;
            let level = resident.get(0, level);
            *report = detector
                .finish(TrackedTagArgs { frame, level }, slices, out)
                .map_err(node_error)?;
            frame_size(frame)
        }
        _ => {
            wait_complete(frame)?;
            let (level, placement) = source
                .select(
                    &shared_frame,
                    config.pyramid_level,
                    config.downscale_missing,
                )
                .map_err(node_error)?;
            // The search reads the level many times: an uncached one is
            // copied once first.
            let level = resident.resident(0, level).map_err(node_error)?;
            *report = detector
                .apply_into(TrackedTagArgs { frame, level }, out)
                .map_err(node_error)?;
            (placement.frame_width, placement.frame_height)
        }
    };
    let marker_cells = detector.marker_cells();
    let kept = detections.fill::<NodeError>(
        || Ok(Detections::default()),
        |kept| {
            kept.frame_width = frame_width;
            kept.frame_height = frame_height;
            kept.marker_cells = marker_cells;
            kept.detections.items.clear();
            kept.detections
                .items
                .extend_from_slice(&out.validated.kept.items);
            kept.subpixel.items.clear();
            kept.subpixel.items.extend_from_slice(&out.corners.items);
            Ok(())
        },
    )?;
    let rejected = rejected.fill::<NodeError>(
        || Ok(RejectedMarkers::default()),
        |rejected| {
            rejected.items.clear();
            rejected.items.extend_from_slice(&out.validated.rejected);
            Ok(())
        },
    )?;
    let refined = refined.fill::<NodeError>(
        || Ok(RefinedCorners::default()),
        |refined| {
            refined.corners.items.clear();
            refined.corners.items.extend_from_slice(&out.refined.items);
            Ok(())
        },
    )?;
    Ok((kept, rejected, refined))
}
