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
use daedalus::{DaedalusToValue, NodeConfig};
use eidos_aruco::SUBPIXEL_QUAD_EDGE_OFFSET;
use eidos_core::FrameLease;
use eidos_detectors::aruco::{
    TagTrackerConfig, TrackedFrameReport, TrackedTagArgs, TrackedTagConfig, TrackedTagDetector,
    TrackedTagOutput, TrackedTagSlices, TrackedTagStages,
};
use eidos_frame::ResidentLuma;
use eidos_temporal::PredictionMode;

use super::mask::LevelSource;
use super::params::{Dictionary, LossSearch, Sampler};
use super::{DecodeConfig, MaskPrepConfig, QuadConfig, RefineConfig, ValidateConfig};
use crate::support::{
    FRAME_WAIT, OutputPool, frame_failed, frame_size, frame_stalled, node_error, wait_complete,
};
use crate::types::{Detections, RefinedCorners, RejectedMarkers};
use styx_core::buffer::ProgressWait;

/// Every parameter of the tracked detector: the stage ports of the
/// detector group (same names, defaults and meaning) and the tracking
/// ports.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig, DaedalusToValue)]
pub struct TrackedDetectConfig {
    // Mask prep.
    #[port(
        default = 3,
        min = 1,
        max = 15,
        description = "Window radius in pixels; the mean window is `2 * radius + 1` wide.",
        label = "Mask window radius",
        unit = "px",
        group = "Mask prep",
        advanced = false
    )]
    pub radius: usize,
    #[port(
        default = 7,
        min = -255,
        max = 255,
        description = "Subtracted from the local mean before comparing.",
        label = "Mask threshold offset",
        unit = "grey levels",
        group = "Mask prep",
        advanced = false,
    )]
    pub offset: i16,
    #[port(
        default = true,
        description = "Mark pixels darker than the local mean (marker borders) as foreground.",
        label = "Mark dark pixels as foreground",
        group = "Mask prep",
        advanced = true
    )]
    pub invert: bool,
    #[port(
        default = 1,
        min = 0,
        max = 3,
        description = "Pyramid level to threshold: 0 is the full frame, 1 the half-size level, 2 the quarter-size one.",
        label = "Pyramid level",
        group = "Mask prep",
        advanced = false
    )]
    pub pyramid_level: u8,
    #[port(
        default = true,
        description = "When the frame carries no companion at `pyramid_level`: true box-downscales the frame in the node, false thresholds the full frame.",
        label = "Build missing pyramid level",
        group = "Mask prep",
        advanced = true
    )]
    pub downscale_missing: bool,
    // Candidate quads.
    #[port(
        default = 4,
        min = 1,
        max = 4096,
        description = "Smallest bounding-box width of a candidate.",
        label = "Smallest candidate width",
        unit = "px",
        group = "Candidate quads",
        advanced = true
    )]
    pub min_width: u32,
    #[port(
        default = 4,
        min = 1,
        max = 4096,
        description = "Smallest bounding-box height of a candidate.",
        label = "Smallest candidate height",
        unit = "px",
        group = "Candidate quads",
        advanced = true
    )]
    pub min_height: u32,
    #[port(
        default = 4,
        min = 4,
        max = 100000,
        description = "Fewest contour points of a candidate.",
        label = "Fewest contour points",
        group = "Candidate quads",
        advanced = true
    )]
    pub min_points: usize,
    #[port(
        default = 50,
        min = 1,
        max = 500,
        description = "Douglas-Peucker tolerance as a fraction of the contour perimeter, in thousandths.",
        label = "Contour simplification tolerance",
        unit = "permille of perimeter",
        group = "Candidate quads",
        advanced = true
    )]
    pub dp_fraction_x1000: u32,
    #[port(
        default = 100,
        min = 0,
        max = 10000,
        description = "Smallest Douglas-Peucker tolerance, in hundredths of a pixel.",
        label = "Smallest simplification tolerance",
        unit = "px/100",
        group = "Candidate quads",
        advanced = true
    )]
    pub dp_min_x100: u32,
    #[port(
        default = 12,
        min = 0,
        max = 65535,
        description = "Skip components without a hole whose larger bounding-box side reaches this; 0 traces all.",
        label = "Largest solid component side",
        unit = "px",
        group = "Candidate quads",
        advanced = true
    )]
    pub solid_max_side: u32,
    #[port(
        default = 12,
        min = 0,
        max = 65535,
        description = "Contours from this bounding-box side on that Douglas-Peucker leaves with 5 to 8 vertices are retried on the hull of those vertices (below 16 px only when the contour encloses at least 88% of that quad); 0 turns it off.",
        label = "Hull fallback from side",
        unit = "px",
        group = "Candidate quads",
        advanced = true
    )]
    pub hull_fallback_min_side: u32,
    // Decode.
    #[port(
        default = "aruco_4x4_50",
        description = "Marker dictionary, ArUco or AprilTag.",
        label = "Tag family",
        group = "Decode",
        advanced = false
    )]
    pub dictionary: Dictionary,
    #[port(
        default = "mean3x3_otsu",
        description = "How each bit cell is read and thresholded.",
        label = "Bit sampler",
        group = "Decode",
        advanced = true
    )]
    pub sampler: Sampler,
    #[port(
        default = 128,
        min = 0,
        max = 255,
        description = "Fixed threshold of the fixed-threshold samplers, and the fallback of the adaptive ones.",
        label = "Fixed bit threshold",
        unit = "grey levels",
        group = "Decode",
        advanced = true
    )]
    pub threshold: u8,
    #[port(
        default = -1,
        min = -1,
        max = 64,
        description = "Most bits the decoder corrects; -1 uses the dictionary's own maximum.",
        label = "Most corrected bits",
        unit = "bits",
        group = "Decode",
        advanced = true,
    )]
    pub max_correction_bits: i16,
    #[port(
        default = true,
        description = "Refine the corners of weak decodes and decode them again.",
        label = "Refine weak decodes",
        group = "Decode",
        advanced = true
    )]
    pub refine_weak: bool,
    #[port(
        default = true,
        description = "Reject quads whose sampled border is mostly bright (Otsu level) before the dictionary lookup.",
        label = "Require dark border",
        group = "Decode",
        advanced = true
    )]
    pub require_dark_border: bool,
    // Validation.
    #[port(
        default = true,
        description = "Reject quads that are not strictly convex.",
        label = "Require convex quads",
        group = "Validation",
        advanced = true
    )]
    pub require_convex: bool,
    #[port(
        default = 38,
        min = 0,
        max = 4000,
        description = "Smallest quad perimeter, in per mille of the frame's larger dimension; 0 turns the gate off.",
        label = "Smallest quad perimeter",
        unit = "permille of frame",
        group = "Validation",
        advanced = true
    )]
    pub min_perimeter_permille: u16,
    #[port(
        default = 50,
        min = 0,
        max = 250,
        description = "Smallest distance between neighbouring corners, in per mille of the perimeter; 0 turns the gate off.",
        label = "Smallest corner spacing",
        unit = "permille of perimeter",
        group = "Validation",
        advanced = true
    )]
    pub min_corner_distance_permille: u16,
    #[port(
        default = 3,
        min = 0,
        max = 1000,
        description = "Smallest distance of every corner from the frame edge, in pixels.",
        label = "Minimum distance from frame edge",
        unit = "px",
        group = "Validation",
        advanced = true
    )]
    pub min_distance_to_border: u16,
    #[port(
        default = 60,
        min = 0,
        max = 100,
        description = "Corrected bits allowed, in percent of the dictionary's maximum, rounded down.",
        label = "Error correction allowance",
        unit = "percent of dictionary",
        group = "Validation",
        advanced = false
    )]
    pub error_correction_percent: u8,
    #[port(
        default = 35,
        min = 0,
        max = 100,
        description = "Largest share of border cells, in percent, that may read bright.",
        label = "Largest bright border share",
        unit = "percent",
        group = "Validation",
        advanced = true
    )]
    pub max_border_error_percent: u8,
    #[port(
        default = 20,
        min = 0,
        max = 255,
        description = "Smallest luma difference between the mean bright and mean dark cells.",
        label = "Minimum contrast",
        unit = "grey levels",
        group = "Validation",
        advanced = false
    )]
    pub min_contrast: u8,
    // Refinement.
    #[port(
        default = 0.06,
        min = 0.0,
        max = 0.5,
        description = "First-pass search radius as a fraction of the side length.",
        label = "Corner search rate",
        group = "Refinement",
        advanced = true
    )]
    pub search_rate: f32,
    #[port(
        default = 3.0,
        min = 0.5,
        max = 15.75,
        description = "Lower bound of the first-pass radius, in pixels.",
        label = "Smallest corner search radius",
        unit = "px",
        group = "Refinement",
        advanced = true
    )]
    pub min_radius: f32,
    #[port(
        default = 12.0,
        min = 0.5,
        max = 15.75,
        description = "Upper bound of the first-pass radius, in pixels.",
        label = "Largest corner search radius",
        unit = "px",
        group = "Refinement",
        advanced = true
    )]
    pub max_radius: f32,
    #[port(
        default = 3.0,
        min = 0.0,
        max = 15.75,
        description = "Largest radius of the polishing passes (a tenth of the side, at least 1.5 px); 0 skips them.",
        label = "Polish radius",
        unit = "px",
        group = "Refinement",
        advanced = true
    )]
    pub polish_radius: f32,
    #[port(
        default = 4.0,
        min = 0.0,
        max = 255.0,
        description = "Weakest accepted edge step, as the luma difference across one pixel.",
        label = "Smallest refinement step",
        unit = "px",
        group = "Refinement",
        advanced = true
    )]
    pub min_step: f32,
    #[port(
        default = 32,
        min = 4,
        max = 64,
        description = "Most edge points per side.",
        label = "Samples per side",
        group = "Refinement",
        advanced = true
    )]
    pub max_side_samples: usize,
    // Tracking.
    #[port(
        default = 8,
        min = 1,
        max = 100000,
        description = "Search the whole frame at least every this many frames (N); new tags are found at most N - 1 frames after they appear.",
        label = "Full search interval",
        unit = "frames",
        group = "Tracking",
        advanced = false
    )]
    pub full_search_every: u32,
    #[port(
        default = 16.0,
        min = 0.0,
        max = 4096.0,
        description = "Window margin around a track's predicted corners, in full-frame pixels, times one plus the frames it has been missed.",
        label = "Search window margin",
        unit = "px",
        group = "Tracking",
        advanced = false,
        meta(step = 1.0)
    )]
    pub roi_margin: f32,
    #[port(
        default = 0.5,
        min = 0.0,
        max = 16.0,
        description = "Window margin as a fraction of the tag's mean side.",
        label = "Window margin per tag side",
        unit = "fraction of side",
        group = "Tracking",
        advanced = true
    )]
    pub roi_margin_side: f32,
    #[port(
        default = 0.75,
        min = 0.0,
        max = 16.0,
        description = "Window margin as a fraction of the predicted corner travel since the last sighting.",
        label = "Window margin per corner travel",
        unit = "fraction of travel",
        group = "Tracking",
        advanced = true
    )]
    pub roi_margin_velocity: f32,
    #[port(
        default = 32,
        min = 1,
        max = 4096,
        description = "Most tracks held (the track table is allocated for this many); tags past it are reported on full searches only.",
        label = "Most tracks",
        group = "Tracking",
        advanced = false
    )]
    pub max_tracks: usize,
    #[port(
        default = 12,
        min = 0,
        max = 1000,
        description = "A track missed on more than this many consecutive frames is dropped; until then its window is searched every frame, so a tag lost for a few frames is found again the frame it is back.",
        label = "Frames before a track is dropped",
        unit = "frames",
        group = "Tracking",
        advanced = true
    )]
    pub max_missed_frames: u32,
    #[port(
        default = 3,
        min = 0,
        max = 1000,
        description = "The window margin grows per miss, and recovery's widened window applies, for at most this many misses.",
        label = "Misses before window growth stops",
        unit = "misses",
        group = "Tracking",
        advanced = true
    )]
    pub margin_growth_misses: u32,
    #[port(
        default = 3,
        min = 1,
        max = 1000,
        description = "Constant-velocity prediction extrapolates at most this many frames past the last sighting.",
        label = "Prediction horizon",
        unit = "frames",
        group = "Tracking",
        advanced = true
    )]
    pub prediction_horizon_frames: u32,
    #[port(
        default = "recover",
        description = "What a missed track brings on: off, a full search the next frame, the same frame again in full, or staged recovery (a widened window on the same frame, a full search only after loss_full_search_after misses).",
        label = "Search on track loss",
        group = "Tracking",
        advanced = false
    )]
    pub loss_search: LossSearch,
    #[port(
        default = 2.0,
        min = 1.0,
        max = 64.0,
        description = "Recovery: the widened window's margin, as a multiple of the track's normal margin.",
        label = "Recovery window scale",
        unit = "x",
        group = "Tracking",
        advanced = true
    )]
    pub recovery_margin_scale: f32,
    #[port(
        default = 1,
        min = 0,
        max = 1000,
        description = "Recovery: a full search follows the tracked frame on which a track reaches this many consecutive misses; 0 never escalates.",
        label = "Full search after misses",
        unit = "misses",
        group = "Tracking",
        advanced = true
    )]
    pub loss_full_search_after: u32,
    #[port(
        default = true,
        description = "Recovery: a missed track whose prediction leaves the frame ends without a search.",
        label = "End tracks leaving the frame",
        group = "Tracking",
        advanced = true
    )]
    pub end_tracks_leaving_frame: bool,
    #[port(
        default = 12.0,
        min = 0.0,
        max = 255.0,
        description = "Recovery: a blind miss brings on its full search only on a frame whose change measure is at least this (the scene moved); 0 escalates on every blind miss.",
        label = "Loss escalation change",
        group = "Tracking",
        advanced = true
    )]
    pub loss_escalation_change: f32,
    #[port(
        default = 24.0,
        min = 0.0,
        max = 255.0,
        description = "A frame whose mean absolute grey change from the previous frame (sampled pixels) exceeds this is a full search; 0 turns the cue off.",
        label = "Frame change threshold",
        unit = "grey levels",
        group = "Tracking",
        advanced = true
    )]
    pub change_threshold: f32,
    #[port(
        default = 8,
        min = 1,
        max = 256,
        description = "Grid step of the change cue on the thresholded level, in pixels.",
        label = "Frame change grid step",
        unit = "px",
        group = "Tracking",
        advanced = true
    )]
    pub change_step: usize,
    #[port(
        default = true,
        description = "Predict tracks with constant velocity; false keeps their last corners.",
        label = "Constant-velocity prediction",
        group = "Tracking",
        advanced = true
    )]
    pub constant_velocity: bool,
    #[port(
        default = false,
        description = "Search this frame in full (on demand); the track table is kept.",
        label = "Force a full search",
        group = "Tracking",
        advanced = false
    )]
    pub full_search: bool,
    #[port(
        default = 3,
        min = -255,
        max = 255,
        description = "Adaptive-mean offset of the window searches (tracked passes and recovery); full search keeps the mask offset.",
        label = "Window threshold offset",
        unit = "grey levels",
        group = "Tracking",
        advanced = true,
    )]
    pub window_threshold_offset: i16,
}

impl Default for TrackedDetectConfig {
    fn default() -> Self {
        let mask = MaskPrepConfig::default();
        let quads = QuadConfig::default();
        let decode = DecodeConfig::default();
        let validate = ValidateConfig::default();
        let refine = RefineConfig::default();
        let tracking = TagTrackerConfig::DEFAULT;
        Self {
            radius: mask.radius,
            offset: mask.offset,
            invert: mask.invert,
            pyramid_level: mask.pyramid_level,
            downscale_missing: mask.downscale_missing,
            min_width: quads.min_width,
            min_height: quads.min_height,
            min_points: quads.min_points,
            dp_fraction_x1000: quads.dp_fraction_x1000,
            dp_min_x100: quads.dp_min_x100,
            solid_max_side: quads.solid_max_side,
            hull_fallback_min_side: quads.hull_fallback_min_side,
            dictionary: decode.dictionary,
            sampler: decode.sampler,
            threshold: decode.threshold,
            max_correction_bits: decode.max_correction_bits,
            refine_weak: decode.refine_weak,
            require_dark_border: decode.require_dark_border,
            require_convex: validate.require_convex,
            min_perimeter_permille: validate.min_perimeter_permille,
            min_corner_distance_permille: validate.min_corner_distance_permille,
            min_distance_to_border: validate.min_distance_to_border,
            error_correction_percent: validate.error_correction_percent,
            max_border_error_percent: validate.max_border_error_percent,
            min_contrast: validate.min_contrast,
            search_rate: refine.search_rate,
            min_radius: refine.min_radius,
            max_radius: refine.max_radius,
            polish_radius: refine.polish_radius,
            min_step: refine.min_step,
            max_side_samples: refine.max_side_samples,
            full_search_every: tracking.full_search_every,
            roi_margin: tracking.roi_margin,
            roi_margin_side: tracking.roi_margin_side,
            roi_margin_velocity: tracking.roi_margin_velocity,
            max_tracks: tracking.max_tracks,
            max_missed_frames: tracking.max_missed_frames,
            margin_growth_misses: tracking.margin_growth_misses,
            prediction_horizon_frames: tracking.prediction_horizon_frames,
            loss_search: LossSearch::Recover,
            recovery_margin_scale: tracking.recovery_margin_scale,
            loss_full_search_after: tracking.loss_full_search_after,
            end_tracks_leaving_frame: tracking.end_tracks_leaving_frame,
            loss_escalation_change: tracking.loss_escalation_change,
            change_threshold: tracking.change_threshold,
            change_step: TrackedTagConfig::DEFAULT.change_step,
            constant_velocity: true,
            full_search: false,
            window_threshold_offset: TrackedTagConfig::DEFAULT.window_threshold_offset,
        }
    }
}

impl TrackedDetectConfig {
    /// The mask stage settings.
    pub fn mask(&self) -> MaskPrepConfig {
        MaskPrepConfig {
            radius: self.radius,
            offset: self.offset,
            invert: self.invert,
            pyramid_level: self.pyramid_level,
            downscale_missing: self.downscale_missing,
        }
    }

    /// The quad stage settings (sub-pixel corners on).
    pub fn quads(&self) -> QuadConfig {
        QuadConfig {
            min_width: self.min_width,
            min_height: self.min_height,
            min_points: self.min_points,
            dp_fraction_x1000: self.dp_fraction_x1000,
            dp_min_x100: self.dp_min_x100,
            solid_max_side: self.solid_max_side,
            hull_fallback_min_side: self.hull_fallback_min_side,
            // The tracked detector sets its level searches' floor itself.
            min_side: 0,
        }
    }

    /// The decode settings (its own validation off).
    pub fn decode(&self) -> DecodeConfig {
        DecodeConfig {
            dictionary: self.dictionary,
            sampler: self.sampler,
            threshold: self.threshold,
            max_correction_bits: self.max_correction_bits,
            validate: false,
            refine_weak: self.refine_weak,
            require_dark_border: self.require_dark_border,
        }
    }

    /// The validation settings.
    pub fn validate(&self) -> ValidateConfig {
        ValidateConfig {
            dictionary: self.dictionary,
            require_convex: self.require_convex,
            min_perimeter_permille: self.min_perimeter_permille,
            min_corner_distance_permille: self.min_corner_distance_permille,
            min_distance_to_border: self.min_distance_to_border,
            error_correction_percent: self.error_correction_percent,
            max_border_error_percent: self.max_border_error_percent,
            min_contrast: self.min_contrast,
        }
    }

    /// The refinement settings.
    pub fn refine(&self) -> RefineConfig {
        RefineConfig {
            search_rate: self.search_rate,
            min_radius: self.min_radius,
            max_radius: self.max_radius,
            polish_radius: self.polish_radius,
            min_step: self.min_step,
            max_side_samples: self.max_side_samples,
        }
    }

    /// The tracker settings.
    pub fn tracking(&self) -> TrackedTagConfig {
        TrackedTagConfig {
            tracking: TagTrackerConfig {
                full_search_every: self.full_search_every,
                max_tracks: self.max_tracks,
                roi_margin: self.roi_margin,
                roi_margin_side: self.roi_margin_side,
                roi_margin_velocity: self.roi_margin_velocity,
                max_missed_frames: self.max_missed_frames,
                margin_growth_misses: self.margin_growth_misses,
                prediction_horizon_frames: self.prediction_horizon_frames,
                loss_search: self.loss_search.policy(),
                recovery_margin_scale: self.recovery_margin_scale,
                loss_full_search_after: self.loss_full_search_after,
                end_tracks_leaving_frame: self.end_tracks_leaving_frame,
                loss_escalation_change: self.loss_escalation_change,
                change_threshold: self.change_threshold,
                prediction: if self.constant_velocity {
                    PredictionMode::ConstantVelocity
                } else {
                    PredictionMode::ConstantPosition
                },
                ..TagTrackerConfig::DEFAULT
            },
            change_step: self.change_step,
            window_threshold_offset: self.window_threshold_offset,
            // The full-search window pass is a detector option (bench flag),
            // not a graph port: the group does not carry the bit it needs.
            full_window_pass: false,
            window_only_margin: TrackedTagConfig::DEFAULT.window_only_margin,
            // Part of the one default, not a port.
            coarse_pass: TrackedTagConfig::DEFAULT.coarse_pass,
            fine_pass: TrackedTagConfig::DEFAULT.fine_pass,
        }
    }

    /// The detector these settings describe.
    pub fn detector(&self) -> TrackedTagDetector {
        TrackedTagDetector::new(
            TrackedTagStages {
                mask: self.mask().stage_config(),
                quads: self.quads().stage_config(),
                decoder: self.decode().decoder(),
                validator: self.validate().validator(),
                refiner: eidos_aruco::CornerRefiner::new(self.refine().stage_config()),
                edge_offset: SUBPIXEL_QUAD_EDGE_OFFSET,
            },
            self.tracking(),
        )
    }

    /// The settings that shape the detector: everything but the per-frame
    /// `full_search` request, so toggling it keeps the tracks.
    pub(crate) fn shape(&self) -> Self {
        Self {
            full_search: false,
            ..*self
        }
    }
}

/// Node state: the detector with its track table, the level source and the
/// reused outputs.
#[derive(Default)]
pub struct TrackedDetectState {
    detector: Option<(TrackedDetectConfig, TrackedTagDetector)>,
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
    inputs("frame", config = TrackedDetectConfig),
    outputs("detections", "rejected", "refined_corners"),
    state(TrackedDetectState)
)]
#[allow(clippy::type_complexity)]
pub fn tracked_detect(
    frame: Arc<FrameLease>,
    config: TrackedDetectConfig,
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
    let sliced = frame
        .progress()
        .is_some_and(|progress| !progress.is_complete());
    let (frame_width, frame_height) = match frame.pyramid_level(config.pyramid_level) {
        Some(level) if sliced => {
            *report = detect_sliced(
                detector,
                TrackedTagArgs { frame, level },
                slices,
                resident,
                out,
            )?;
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

/// `args.frame` and its level while their rows are still being written:
/// the detector begins on the frame, takes each slice's rows as they become
/// final, and finishes once the frame is complete. A frame that fails or
/// stalls is abandoned. An uncached level is copied into host memory as its
/// rows become final, and the detector reads the copy.
fn detect_sliced(
    detector: &mut TrackedTagDetector,
    args: TrackedTagArgs<'_>,
    slices: &mut TrackedTagSlices,
    resident: &mut ResidentLuma,
    out: &mut TrackedTagOutput,
) -> Result<TrackedFrameReport, NodeError> {
    let Some(progress) = args.frame.progress() else {
        let level = resident.resident(0, args.level).map_err(node_error)?;
        let args = TrackedTagArgs { level, ..args };
        return detector.apply_into(args, out).map_err(node_error);
    };
    let heights = (frame_size(args.frame).1, frame_size(args.level).1);
    // Rows final so far, within each buffer (a level without progress of
    // its own is complete).
    let final_rows = || {
        (
            progress.rows().min(heights.0),
            args.level
                .progress()
                .map_or(heights.1, |level| level.rows().min(heights.1)),
        )
    };
    // The level the detector reads: its copy when uncached (filled to the
    // rows final so far), else the level itself.
    resident.begin(0, args.level).map_err(node_error)?;
    fn read<'a>(args: TrackedTagArgs<'a>, resident: &'a ResidentLuma) -> TrackedTagArgs<'a> {
        TrackedTagArgs {
            level: resident.get(0, args.level),
            ..args
        }
    }
    detector
        .begin_frame(read(args, resident), slices)
        .map_err(node_error)?;
    let mut ready = (0, 0);
    loop {
        let rows = final_rows();
        if rows != ready {
            ready = rows;
            if let Err(error) = resident
                .copy_rows(0, args.level, ready.1 as usize)
                .and_then(|()| {
                    detector.rows_ready(
                        read(args, resident),
                        ready.0 as usize,
                        ready.1 as usize,
                        slices,
                    )
                })
            {
                detector.abandon(slices);
                return Err(node_error(error));
            }
        }
        match progress.wait(ready.0 + 1, FRAME_WAIT) {
            ProgressWait::Rows(_) => {}
            ProgressWait::Complete => break,
            ProgressWait::Failed => {
                detector.abandon(slices);
                return Err(frame_failed());
            }
            ProgressWait::TimedOut => {
                detector.abandon(slices);
                return Err(frame_stalled());
            }
        }
    }
    if let Err(error) = resident.copy_rows(0, args.level, usize::MAX) {
        detector.abandon(slices);
        return Err(node_error(error));
    }
    detector
        .finish(read(args, resident), slices, out)
        .map_err(node_error)
}
