//! The config of the tracked detector groups: their ports, and the settings
//! of the stages and of the group's `TrackedTagDetector` derived from them.

use daedalus::prelude::NodeConfig;
use eidos_aruco::SUBPIXEL_QUAD_EDGE_OFFSET;
use eidos_detectors::aruco::{
    TagTrackerConfig, TrackedTagConfig, TrackedTagDetector, TrackedTagStages,
};
use eidos_temporal::PredictionMode;

use super::params::{Dictionary, InputTransferSetting, LossSearch, Sampler};
use super::{DecodeConfig, MaskPrepConfig, QuadConfig, RefineConfig, ValidateConfig};

/// The ports of the tracked detector groups (`eidos:detectors.aruco_tracked`,
/// `eidos:detectors.apriltag_tracked`): the stage ports of the detector
/// group (same names, defaults and meaning) and the tracking ports. The
/// groups differ only in their default `dictionary`; either one takes any
/// family through that port.
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct TrackedGroupConfig {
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
        description = "When the frame carries no hardware half-level (`StyxFrame::second`) at `pyramid_level`: true box-downscales the frame in the node, false thresholds the full frame.",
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
        policy = "one_of:apriltag_36h11,apriltag_16h5,apriltag_25h9,apriltag_36h10,aruco_4x4_50,aruco_4x4_100,aruco_4x4_250,aruco_4x4_1000,aruco_5x5_50,aruco_5x5_100,aruco_5x5_250,aruco_5x5_1000,aruco_6x6_50,aruco_6x6_100,aruco_6x6_250,aruco_6x6_1000,aruco_7x7_50,aruco_7x7_100,aruco_7x7_250,aruco_7x7_1000,aruco_original,aruco_mip_36h12",
        advanced = false
    )]
    pub dictionary: Dictionary,
    #[port(
        default = "mean3x3_otsu",
        description = "How each bit cell is read and thresholded.",
        label = "Bit sampler",
        group = "Decode",
        policy = "one_of:point,cross5_mean,mean3x3,mean3x3_otsu,mean3x3_border_adaptive,mean3x3_border_sweep3,mean3x3_minmax,mean3x3_threshold_sweep5,mean3x3_threshold_sweep7,mean3x3_best_hamming,mean3x3_best_hamming_perspective",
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
    #[port(
        default = "from_frame",
        description = "The curve undone before corner edges are located: from_frame (the frame's colour space; unknown frames read as codes), linear, srgb or bt709. Set it for gamma-encoded frames that declare no colour space.",
        label = "Input transfer",
        group = "Refinement",
        policy = "one_of:from_frame,linear,srgb,bt709",
        advanced = true
    )]
    pub input_transfer: InputTransferSetting,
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
        step = 1.0,
        description = "Window margin around a track's predicted corners, in full-frame pixels, times one plus the frames it has been missed.",
        label = "Search window margin",
        unit = "px",
        group = "Tracking",
        advanced = false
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
        policy = "one_of:off,next_frame,same_frame,recover",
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

impl Default for TrackedGroupConfig {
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
            input_transfer: refine.input_transfer,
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

impl TrackedGroupConfig {
    /// The mask stage settings.
    pub fn mask(&self) -> MaskPrepConfig {
        MaskPrepConfig {
            radius: self.radius,
            offset: self.offset,
            invert: self.invert,
            pyramid_level: self.pyramid_level,
            downscale_missing: self.downscale_missing,
            preview: false,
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
            preview: false,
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
            preview: false,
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
            input_transfer: self.input_transfer,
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
            probation_pass: TrackedTagConfig::DEFAULT.probation_pass,
            direct_relock: TrackedTagConfig::DEFAULT.direct_relock,
            relock_velocity_extrapolation: TrackedTagConfig::DEFAULT.relock_velocity_extrapolation,
            relock_max_velocity_px: TrackedTagConfig::DEFAULT.relock_max_velocity_px,
        }
    }

    /// The detector these settings describe.
    pub fn detector(&self) -> TrackedTagDetector {
        let decoder = self.decode().decoder();
        let marker_cells = decoder.marker_cells();
        TrackedTagDetector::new(
            TrackedTagStages {
                mask: self.mask().stage_config(),
                quads: self.quads().stage_config(),
                decoder,
                validator: self.validate().validator(),
                refiner: eidos_aruco::CornerRefiner::new(self.refine().stage_config())
                    .with_marker_cells(marker_cells),
                edge_offset: SUBPIXEL_QUAD_EDGE_OFFSET,
            },
            self.tracking(),
        )
    }

    /// The detector using the same adaptive-mean mask stages as the staged
    /// Daedalus graph's `aruco.mask_prep_runs` nodes.
    pub fn staged_mask_detector(&self) -> TrackedTagDetector {
        let mut detector = self.detector();
        detector.set_full_tile_extrema(None);
        detector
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
