//! Camera calibration from planar targets, as a node: `calibration.camera`.
//!
//! The node takes frames of a target (a chessboard, a ChArUco board, or tags,
//! with or without a layout) and keeps the views it judges good (see
//! `eidos_calibration::TargetSession`). Per frame it reports what the frame
//! gave: the `view` (detected, kept or keepable, or the reason it was
//! refused), the running `coverage` of the image by corners, the `views` kept,
//! the `tilt_spread_deg`, whether a solve is running (`solving`), and the same
//! with the detected boards' corners as one JSON text (`frame_json`) for the
//! host. With `preview` set, the boards are drawn on a copy of the very frame
//! they were found in (`preview`).
//!
//! Commands are counters: `solve`, `capture` and `reset` act on the tick
//! their value changes (from 0 at the start), so a press between two ticks is
//! never lost and a held value acts once. `capture` (config `capture_mode`
//! = `manual`) keeps the frame's views that would be kept; with `auto` every
//! keepable view is kept as it comes. `drop_views` removes views by id.
//! `view_id` asks for one kept view's corners: the same tick gives them as
//! `view_json` (detected, and reprojected through the last solve of the kept
//! views when it fitted that view; see [`view_corners_json`]).
//!
//! A solve runs off the frame path, on a snapshot of the kept views
//! ([`worker`]): frames keep being detected while it runs, and the
//! `calibration` (`eidos:camera_calibration`, with its uncertainty, at the
//! frame size), the `report` and `result_json` (both as one JSON text) come
//! out on the first tick after it ends. No float the node gives is NaN or
//! infinite: the JSON writes such a value as null, and the report fails with
//! a reason when the fit gave one.
//!
//! Inputs: `frame` (a `styx:frame` whose luma is read in place: GREY, R8, or
//! the Y plane of NV12, NV21, I420 or YV12; the node builds the frame's half
//! level itself, as `eidos:pyramid.build` does, so a frame from any node, a
//! camera source in another plugin included, reaches it as it is);
//! `target` (`eidos:calibration_target`; without one the node keeps no views
//! and says so in `view.reason`); `prior` (`eidos:camera_prior`, used with a
//! fixed `lens_model` only); `solve`, `capture`, `reset` (`int` counters);
//! `drop_views` (`eidos:calibration_view_ids`); `view_id` (`int`, a kept
//! view's id; named apart from the `view` output, as a port name has one type).
//! The kept views stay until the target or the frame size changes, or
//! `reset`.
//!
//! Frame stamps: the `view` output carries the frame's `timestamp_ns` (the
//! pairing key) and `sequence` (the camera's frame sequence), and so does
//! `frame_json`; each kept view in `frame_json`'s `kept` list carries the
//! `timestamp_ns` of the frame it was kept from.
//!
//! The node is stateful and not `shareable`: it owns the views.

mod preview;
mod worker;

use std::sync::Arc;

use daedalus::host::HostValue;
use daedalus::prelude::{NodeConfig, WireForm, node};
use daedalus_cpu_author::{Ctx, Fault, Timed};
use daedalus_types::{Code, Error as TypeError, FromLiteral, Literal, TypeExpr, TypeKey, Typed};
use eidos_calibration::Point2;
use eidos_calibration::{
    LensModel, Outcome, Point3, Se3Transform, SessionConfig, Solution, TargetSession, TargetView,
    ViewCorners, distortion_order, field_of_view, square_object_corners, transform_point,
};
use eidos_detectors::calibration_target::{
    CharucoBoard, ChessboardBoard, LayoutTag, TargetDetector, TargetSpec,
};
use serde::{Deserialize, Serialize};

use crate::aruco::{Dictionary, LevelSource, OverlayFramePool};
use crate::frames::{StyxFrame, read_frame};
use crate::mapping::LensSetting;
use crate::pyramid::PyramidBuilderState;
use crate::support::{OutputPool, frame_size, node_error};
use crate::types::{
    CAMERA_PRIOR_TYPE, CameraCalibration, CameraPrior, CameraUncertainty, FLOAT_TYPE, FrameStamp,
    INT_LIST_TYPE, INT_TYPE, KnownTagPoses, Pose3, STRING_TYPE, UncertaintyKind, field, field_def,
    literal_opt_field, pose3_value, prior_value,
};
use preview::PreviewScratch;
use worker::{Finished, SolveWorker};

pub const CALIBRATION_TARGET_TYPE_KEY: &str = "eidos:calibration_target";
pub const CALIBRATION_VIEW_IDS_TYPE_KEY: &str = "eidos:calibration_view_ids";
pub const CALIBRATION_VIEW_TYPE_KEY: &str = "eidos:calibration_view";
pub const CALIBRATION_COVERAGE_TYPE_KEY: &str = "eidos:calibration_coverage";
pub const CALIBRATION_REPORT_TYPE_KEY: &str = "eidos:calibration_report";
pub const CAMERA_PRIOR_TYPE_KEY: &str = "eidos:camera_prior";

/// The kind of target (`kind` of `eidos:calibration_target`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TargetKind {
    /// A plain chessboard: `cols` by `rows` inner corners, `square_m` metres.
    Chessboard,
    /// A ChArUco board: `squares_x` by `squares_y` squares, `square_m` and the
    /// marker's `marker_m` in metres, the `dictionary` of its markers.
    Charuco,
    /// Tags of `tag_size_m` metres (their side), of the `dictionary`; with a
    /// `layout` only its tags count, at their layout corners.
    #[default]
    Tags,
}

/// The target a calibration looks for (`eidos:calibration_target`). Graph
/// constants deserialize into it: `{"kind": "charuco", "squares_x": 7,
/// "squares_y": 5, "square_m": 0.04, "marker_m": 0.03, "dictionary":
/// "aruco_4x4_50"}`. Only the fields of the `kind` are read.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CalibrationTarget {
    pub kind: TargetKind,
    /// Chessboard: inner corners across and down.
    #[serde(default = "default_count")]
    pub cols: u32,
    #[serde(default = "default_count")]
    pub rows: u32,
    /// Chessboard and ChArUco: the square's side, metres.
    #[serde(default = "default_length")]
    pub square_m: f64,
    /// ChArUco: squares across and down.
    #[serde(default = "default_count")]
    pub squares_x: u32,
    #[serde(default = "default_count")]
    pub squares_y: u32,
    /// ChArUco: the marker's side, metres.
    #[serde(default = "default_length")]
    pub marker_m: f64,
    /// Tags and ChArUco: the marker dictionary.
    #[serde(default = "default_dictionary")]
    pub dictionary: Dictionary,
    /// Tags: the tag's side, metres.
    #[serde(default)]
    pub tag_size_m: f64,
    /// Tags: the layout of the tags (their corners in the layout's plane), when
    /// they have one.
    #[serde(default)]
    pub layout: Option<KnownTagPoses>,
}

fn default_count() -> u32 {
    5
}

fn default_length() -> f64 {
    0.02
}

fn default_dictionary() -> Dictionary {
    Dictionary::AprilTag36h11
}

impl Default for CalibrationTarget {
    fn default() -> Self {
        Self {
            kind: TargetKind::Tags,
            cols: default_count(),
            rows: default_count(),
            square_m: default_length(),
            squares_x: default_count(),
            squares_y: default_count(),
            marker_m: default_length(),
            dictionary: default_dictionary(),
            tag_size_m: 0.0,
            layout: None,
        }
    }
}

/// Views to remove (`eidos:calibration_view_ids`): the ids the report and
/// the frame outputs gave them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CalibrationViewIds {
    pub views: Vec<u32>,
}

/// What one frame gave (`eidos:calibration_view`). `targets` counts the
/// detected views (a board is one; each tag without a layout is one), and
/// the other fields are over them: `accepted` when any was kept this tick
/// (`view_id` is the first kept one), `acceptable` when any would be kept now
/// (with `capture_mode` = `auto` it equals `accepted`), `reason` the first refusal
/// (`not_detected` when nothing was found, `no_target` without a `target`),
/// absent when a view was kept or would be. `stamp` is the frame's.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct CalibrationFrameView {
    #[serde(flatten)]
    pub stamp: FrameStamp,
    pub detected: bool,
    pub targets: u32,
    pub corner_count: u32,
    pub accepted: bool,
    pub acceptable: bool,
    pub accepted_count: u32,
    pub view_id: Option<u32>,
    pub cells_added: u32,
    pub sharpness: f64,
    pub reason: Option<String>,
}

/// The corners of the kept views on the image grid (`eidos:calibration_coverage`):
/// `counts[row][column]`, and the cells with a corner.
#[derive(serde::Serialize, Clone, Debug, Default, PartialEq)]
pub struct CalibrationCoverage {
    pub grid: u32,
    pub cells: u32,
    pub counts: Vec<Vec<u32>>,
}

/// One kept view in the fit (`per_view` of the report): its reprojection
/// error, and the target's pose in the camera's optical frame (`x` right,
/// `y` down, `z` forward) the fit gave it: a target point `p` is at
/// `rotation * p + translation` in the camera, metres.
#[derive(serde::Serialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct ViewRms {
    pub view_id: u32,
    pub tag: u32,
    pub rms_px: f64,
    pub camera_from_target: Pose3,
}

/// A solve (`eidos:calibration_report`). `pass` is whether every check
/// passed; `reasons` are the checks that failed. `error` is set (and the rest
/// empty) when no fit was made. Every float is finite: a fit that gave a
/// non-finite value fails with a reason, and the value is 0 or absent.
#[derive(serde::Serialize, Clone, Debug, Default, PartialEq)]
pub struct CalibrationReport {
    pub pass: bool,
    pub reasons: Vec<String>,
    pub error: Option<String>,
    /// `pinhole` or `fisheye`, and whether it was `chosen` by held-out error
    /// or `given`.
    pub lens: String,
    pub lens_source: String,
    /// The image size the fit is for.
    pub width: u32,
    pub height: u32,
    /// The fitted intrinsics, pixels, and the lens coefficients in the lens
    /// model's order (`pinhole`: `k1`, `k2`, `p1`, `p2`, `k3`; `fisheye`:
    /// `k1` to `k4`).
    pub fx: Option<f64>,
    pub fy: Option<f64>,
    pub cx: Option<f64>,
    pub cy: Option<f64>,
    pub distortion: Vec<f64>,
    /// The field of view through the fitted lens, degrees (see
    /// `eidos_calibration::FieldOfView`): a fisheye's can pass 180.
    pub fov_horizontal_deg: Option<f64>,
    pub fov_vertical_deg: Option<f64>,
    pub fov_diagonal_deg: Option<f64>,
    pub views: u32,
    /// The RMS reprojection error over every corner, and the mean of the
    /// views' RMS errors, pixels.
    pub rms_px: f64,
    pub mean_px: f64,
    pub held_out_px: Option<f64>,
    pub focal_sigma: Option<f64>,
    /// The principal point's sigmas, pixels (`cx`, `cy`).
    pub principal_sigma_px: Option<[f64; 2]>,
    pub focal_asymmetry: f64,
    pub iterations: u32,
    pub converged: bool,
    pub per_view: Vec<ViewRms>,
    pub coverage: CalibrationCoverage,
    pub tilt_max_deg: f64,
    pub tilt_spread_deg: f64,
}

/// How views are kept (`capture_mode` of `calibration.camera`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, WireForm, Serialize, Deserialize)]
pub enum CaptureMode {
    /// Every view that would be kept is kept as it comes.
    #[default]
    #[serde(rename = "auto")]
    Auto,
    /// Views are kept only on a `capture`: the views of that tick's frame that
    /// would be kept. Every frame still says whether they would be.
    #[serde(rename = "manual")]
    Manual,
}

impl CaptureMode {
    /// Ordered list of supported capture modes (`one_of:...`) for `PortRule::policy`.
    pub const CHOICES_POLICY: &'static str = "one_of:auto,manual";
}

impl Typed for CaptureMode {
    const KEY: TypeKey = TypeKey::new("eidos:calibration_capture");
    const EXPR: TypeExpr = TypeExpr::Enum(&[
        daedalus_types::Variant {
            name: "auto",
            payload: None,
        },
        daedalus_types::Variant {
            name: "manual",
            payload: None,
        },
    ]);
}

impl FromLiteral for CaptureMode {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let name = match value {
            Literal::Str(s) | Literal::Enum(s, None) => *s,
            _ => {
                return Err(TypeError::new(
                    Code::InvalidLiteral,
                    "expected \"auto\" or \"manual\"",
                ));
            }
        };
        match name.to_ascii_lowercase().as_str() {
            "auto" => Ok(Self::Auto),
            "manual" => Ok(Self::Manual),
            _ => Err(TypeError::new(
                Code::InvalidLiteral,
                "unknown CaptureMode variant",
            )),
        }
    }
}

impl CaptureMode {
    /// `auto` or `manual`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Manual => "manual",
        }
    }
}

/// The node's settings (`calibration.camera`).
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct CalibrationConfig {
    #[port(
        default = "auto",
        description = "Lens model: auto (chosen by held-out error from the views; a prior is not used), pinhole or fisheye.",
        label = "Lens model",
        group = "Lens",
        policy = "one_of:auto,pinhole,fisheye",
        advanced = false
    )]
    pub lens_model: LensSetting,
    #[port(
        default = "auto",
        description = "How views are kept: auto (every keepable view as it comes) or manual (on a capture only).",
        label = "Capture",
        group = "Views",
        policy = "one_of:auto,manual",
        advanced = false
    )]
    pub capture_mode: CaptureMode,
    #[port(
        default = false,
        description = "Draw the detected boards on a copy of each frame (the preview output).",
        label = "Preview",
        group = "Views",
        advanced = false
    )]
    pub preview: bool,
}

/// Fixed settings of `calibration.camera` (not ports): the views kept, the
/// smallest corner spacing (0: 40 px for tags, 20 px for boards), the smallest
/// edge sharpness (0 keeps every view), the maximum target tilt, and the
/// automatic-capture pacing / stability gates.
const MAX_VIEWS: u32 = 100;
const MIN_SIZE_PX: f64 = 0.0;
const MIN_SHARPNESS: f64 = 0.0;
const MAX_TILT_DEG: f64 = 72.0;
/// Minimum time between accepted views in `CaptureMode::Auto` when frame
/// timestamps are present (500 ms).
const AUTO_CAPTURE_COOLDOWN_NS: u64 = 500_000_000;
/// Maximum consecutive-frame gap over which board motion is measured (250 ms).
const AUTO_STABILITY_WINDOW_NS: u64 = 250_000_000;
/// Maximum mean corner displacement (pixels) between consecutive frames for
/// automatic capture when sharpness is below [`AUTO_SHARP_BYPASS`].
const AUTO_MAX_MOTION_PX: f64 = 6.0;
/// Sharpness threshold above which a crisp global-shutter frame bypasses the
/// frame-to-frame motion gate.
const AUTO_SHARP_BYPASS: f64 = 1.3;

impl Default for CalibrationConfig {
    fn default() -> Self {
        Self {
            lens_model: LensSetting::Auto,
            capture_mode: CaptureMode::Auto,
            preview: false,
        }
    }
}

/// One detected target in a frame, for the host and the preview: its tag id
/// (0 for a board), whether its view is kept or would be, its corners and the
/// outline around them (the corners' convex hull), image pixels.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct FoundBoard {
    pub tag: u32,
    pub acceptable: bool,
    pub corners: Vec<[f64; 2]>,
    pub outline: Vec<[f64; 2]>,
}

/// The state of `calibration.camera`: the detector and the kept views, built
/// for one target and frame size, the commands' last counts and the solve.
#[derive(Default)]
pub struct CalibrationCameraState {
    target: Option<CalibrationTarget>,
    size: (u32, u32),
    detector: Option<TargetDetector>,
    session: Option<TargetSession>,
    /// Bumped whenever the kept views start over (new target or size,
    /// `reset`): a solve started before belongs to views that are gone.
    generation: u64,
    solve_seen: u64,
    capture_seen: u64,
    reset_seen: u64,
    worker: SolveWorker,
    /// The last solve of the kept views that fitted, for `view_id`: dropped when
    /// the views start over (its `generation` is then an old one).
    solution: Option<(u64, Solution)>,
    /// The searched level: an uncached one as its host copy, made once per
    /// frame and shared with the other stages.
    source: LevelSource,
    preview_pool: OverlayFramePool,
    preview_scratch: PreviewScratch,
    view_pool: OutputPool<CalibrationFrameView>,
    coverage_pool: OutputPool<CalibrationCoverage>,
    kept_scratch: Vec<KeptJson>,
    /// Capture timestamp of the last frame that kept a view in
    /// `CaptureMode::Auto` (cleared on reset, target change, or size change).
    last_auto_accept_ns: Option<u64>,
    /// Timestamp and matched `(tag, obj_x, obj_y, img_x, img_y)` corners of
    /// the previous detected frame for automatic-capture motion gating.
    prev_auto_ns: u64,
    prev_auto_corners: Vec<(u32, f64, f64, f64, f64)>,
    /// The frame's half level, from a fixed pool (or the hardware companion
    /// the frame carries): built here, so the frame is read in place. A
    /// pyramid the planner inserted between a camera source of another plugin
    /// and this node would copy the frame, which `styx:frame` refuses.
    pyramid: PyramidBuilderState,
}

/// Whether the counter `input` changed since `seen` (which starts at 0), and
/// records it: a command.
fn changed(input: Option<u64>, seen: &mut u64) -> bool {
    match input {
        Some(count) if count != *seen => {
            *seen = count;
            true
        }
        _ => false,
    }
}

/// The lens a config names, `None` for `auto`.
fn lens_of(setting: LensSetting) -> Option<LensModel> {
    match setting {
        LensSetting::Auto => None,
        LensSetting::Pinhole => Some(LensModel::Pinhole),
        LensSetting::Fisheye => Some(LensModel::Fisheye),
    }
}

/// The layout's tags in their plane: each tag's corners (in its own order) at
/// the layout position. All tags must lie in one plane.
pub fn layout_of(layout: &KnownTagPoses) -> Result<Vec<LayoutTag>, Fault> {
    let mut tags = Vec::new();
    let mut plane: Option<f64> = None;
    for tag in &layout.tags {
        if !(tag.side.is_finite() && tag.side > 0.0) {
            return Err(Fault {
                code: 1,
                reason: "layout tag needs a side above 0",
            });
        }
        let pose: Se3Transform = tag.reference_from_tag.to_se3();
        let corners: [Point3; 4] =
            square_object_corners(tag.side).map(|c| transform_point(&pose, c));
        let z = corners[0].z;
        for c in &corners {
            let reference = *plane.get_or_insert(z);
            if (c.z - reference).abs() > 1e-6 * tag.side.max(1e-3) {
                return Err(Fault {
                    code: 1,
                    reason: "the tags of a layout must lie in one plane",
                });
            }
        }
        tags.push(LayoutTag {
            id: tag.id,
            corners: corners.map(|c| Point2 { x: c.x, y: c.y }),
        });
    }
    if tags.is_empty() {
        return Err(Fault {
            code: 1,
            reason: "a layout needs at least one tag",
        });
    }
    Ok(tags)
}

/// The detector's target from the `target` input.
pub fn spec_of(target: &CalibrationTarget) -> Result<TargetSpec, Fault> {
    match target.kind {
        TargetKind::Chessboard => ChessboardBoard::new(target.rows, target.cols, target.square_m)
            .map(TargetSpec::Chessboard)
            .map_err(|_| Fault {
                code: 1,
                reason: "invalid chessboard target parameters",
            }),
        TargetKind::Charuco => CharucoBoard::new(
            target.squares_x,
            target.squares_y,
            target.square_m,
            target.marker_m,
            target.dictionary.kind(),
        )
        .map(TargetSpec::Charuco)
        .map_err(|_| Fault {
            code: 1,
            reason: "invalid ChArUco target parameters",
        }),
        TargetKind::Tags => {
            let layout = match &target.layout {
                Some(layout) => Some(layout_of(layout)?),
                None => None,
            };
            if layout.is_none() && !(target.tag_size_m.is_finite() && target.tag_size_m > 0.0) {
                return Err(Fault {
                    code: 1,
                    reason: "tags need tag_size_m above 0",
                });
            }
            Ok(TargetSpec::Tags {
                dictionary: target.dictionary.kind(),
                tag_size: target.tag_size_m,
                layout,
            })
        }
    }
}

/// The session's settings for a frame of `width` x `height`: the config's,
/// the prior (for a fixed lens only), and the target's defaults.
pub fn session_config(
    config: &CalibrationConfig,
    target: Option<&CalibrationTarget>,
    prior: Option<&CameraPrior>,
    width: u32,
    height: u32,
) -> Result<SessionConfig, Fault> {
    let mut session = SessionConfig::new(width, height);
    session.lens = lens_of(config.lens_model);
    session.prior = match (prior, session.lens) {
        (Some(prior), Some(lens)) => Some(
            prior
                .to_calibration_prior(lens, width, height)
                .map_err(|_| Fault {
                    code: 1,
                    reason: "invalid camera calibration prior",
                })?,
        ),
        _ => None,
    };
    session.max_views = MAX_VIEWS as usize;
    session.min_sharpness = MIN_SHARPNESS;
    session.max_tilt_deg = MAX_TILT_DEG;
    let tags = matches!(target.map(|t| t.kind), Some(TargetKind::Tags) | None);
    session.min_cell_px = if MIN_SIZE_PX > 0.0 {
        MIN_SIZE_PX
    } else if tags {
        40.0
    } else {
        20.0
    };
    session.min_points = match target {
        Some(t) if t.kind == TargetKind::Tags && t.layout.is_some() => 8,
        Some(t) if t.kind == TargetKind::Charuco => {
            let total = usize::try_from(
                t.squares_x
                    .saturating_sub(1)
                    .saturating_mul(t.squares_y.saturating_sub(1)),
            )
            .unwrap_or(0);
            (total / 4).clamp(8, 12).min(total.max(6))
        }
        Some(t) if t.kind == TargetKind::Chessboard => {
            let total = usize::try_from(t.cols.saturating_mul(t.rows)).unwrap_or(0);
            (total / 4).clamp(8, 12).min(total.max(4))
        }
        _ => 4,
    };
    Ok(session)
}

/// The fitted camera at the frame size, with its uncertainty: the fit's
/// covariance and sigmas, `kind` `solved`.
pub fn camera_of(solution: &Solution, width: u32, height: u32) -> CameraCalibration {
    let mut camera = CameraCalibration::from_calibration(&solution.calibration, width, height);
    let lens = solution.calibration.lens_model;
    let n_d = distortion_order(lens).len();
    let n = 4 + n_d;
    let cov = &solution.covariance;
    let formed = cov.len() == n * n;
    let sigma = |i: usize| {
        if formed {
            cov[i * n + i].max(0.0).sqrt()
        } else {
            0.0
        }
    };
    let mut uncertainty = CameraUncertainty {
        kind: UncertaintyKind::Solved,
        rms_px: solution.rms_px,
        views: solution.views as u32,
        sigma_fx: sigma(0),
        sigma_fy: sigma(1),
        sigma_cx: sigma(2),
        sigma_cy: sigma(3),
        distortion_count: n_d as u8,
        ..CameraUncertainty::default()
    };
    for j in 0..n_d {
        uncertainty.sigma_distortion[j] = sigma(4 + j);
    }
    if formed {
        uncertainty.covariance[..n * n].copy_from_slice(cov);
        uncertainty.covariance_count = (n * n) as u8;
    }
    camera.uncertainty = Some(uncertainty);
    camera
}

pub fn coverage_of(solution_coverage: &eidos_calibration::Coverage) -> CalibrationCoverage {
    let mut out = CalibrationCoverage::default();
    fill_coverage(solution_coverage, &mut out);
    out
}

fn fill_coverage(solution_coverage: &eidos_calibration::Coverage, dst: &mut CalibrationCoverage) {
    let grid = eidos_calibration::COVERAGE_GRID;
    dst.grid = grid as u32;
    dst.cells = solution_coverage.cells;
    if dst.counts.len() != grid {
        dst.counts.resize_with(grid, Vec::new);
    }
    for (row_dst, row_src) in dst.counts.iter_mut().zip(solution_coverage.counts.iter()) {
        row_dst.clear();
        row_dst.extend_from_slice(row_src);
    }
}

/// `value` when finite, else `None`.
fn finite(value: f64) -> Option<f64> {
    value.is_finite().then_some(value)
}

/// The report of a fit at `width` x `height`. A non-finite value from the fit
/// is 0 or absent, and fails the report with a reason naming it.
pub fn report_of(solution: &Solution, width: u32, height: u32) -> CalibrationReport {
    let lens = solution.calibration.lens_model;
    let k = solution.calibration.intrinsics;
    let d = solution.calibration.distortion;
    let coefficients: Vec<f64> = match lens {
        LensModel::Pinhole => vec![d.k1, d.k2, d.p1, d.p2, d.k3],
        LensModel::Fisheye => vec![d.k1, d.k2, d.k3, d.k4],
    };
    let mut reasons = solution.reasons.clone();
    let mut non_finite = Vec::new();
    let mut keep = |name: &'static str, value: f64| -> f64 {
        if value.is_finite() {
            value
        } else {
            non_finite.push(name);
            0.0
        }
    };
    let rms_px = keep("rms_px", solution.rms_px);
    let focal_asymmetry = keep("focal_asymmetry", solution.focal_asymmetry);
    let tilt_max_deg = keep("tilt_max_deg", solution.tilt.max_deg);
    let tilt_spread_deg = keep("tilt_spread_deg", solution.tilt.spread_deg);
    let fx = keep("fx", k.fx);
    let fy = keep("fy", k.fy);
    let cx = keep("cx", k.cx);
    let cy = keep("cy", k.cy);
    let distortion: Vec<f64> = coefficients
        .iter()
        .map(|&c| keep("distortion", c))
        .collect();
    let per_view: Vec<ViewRms> = solution
        .per_view
        .iter()
        .map(|v| {
            let pose = Pose3::from_se3(&v.camera_from_target);
            let (t, q) = (pose.translation, pose.rotation);
            let finite_pose = [t.x, t.y, t.z, q.w, q.x, q.y, q.z]
                .iter()
                .all(|c| c.is_finite());
            if !finite_pose {
                keep("per_view.camera_from_target", f64::NAN);
            }
            ViewRms {
                view_id: v.view_id,
                tag: v.tag,
                rms_px: keep("per_view.rms_px", v.rms_px),
                camera_from_target: if finite_pose { pose } else { Pose3::default() },
            }
        })
        .collect();
    let mean_px = if per_view.is_empty() {
        0.0
    } else {
        per_view.iter().map(|v| v.rms_px).sum::<f64>() / per_view.len() as f64
    };
    non_finite.dedup();
    for name in &non_finite {
        reasons.push(format!("the fit gave a non-finite {name}"));
    }
    let fov = non_finite
        .is_empty()
        .then(|| field_of_view(&solution.calibration, width, height))
        .flatten();
    CalibrationReport {
        pass: solution.pass && non_finite.is_empty(),
        reasons,
        error: None,
        lens: match lens {
            LensModel::Pinhole => "pinhole".to_owned(),
            LensModel::Fisheye => "fisheye".to_owned(),
        },
        lens_source: if solution.lens_chosen {
            "chosen".to_owned()
        } else {
            "given".to_owned()
        },
        width,
        height,
        fx: Some(fx),
        fy: Some(fy),
        cx: Some(cx),
        cy: Some(cy),
        distortion,
        fov_horizontal_deg: fov.map(|f| f.horizontal_deg),
        fov_vertical_deg: fov.map(|f| f.vertical_deg),
        fov_diagonal_deg: fov.map(|f| f.diagonal_deg),
        views: solution.views as u32,
        rms_px,
        mean_px,
        held_out_px: solution.held_out_px.and_then(finite),
        focal_sigma: solution.focal_sigma.and_then(finite),
        principal_sigma_px: solution
            .principal_sigma_px
            .filter(|s| s.iter().all(|v| v.is_finite())),
        focal_asymmetry,
        iterations: solution.iterations,
        converged: solution.converged,
        per_view,
        coverage: coverage_of(&solution.coverage),
        tilt_max_deg,
        tilt_spread_deg,
    }
}

/// The report of a solve that made no fit: its `error` and the coverage.
fn error_report(
    error: String,
    coverage: CalibrationCoverage,
    width: u32,
    height: u32,
) -> CalibrationReport {
    CalibrationReport {
        error: Some(error),
        width,
        height,
        coverage,
        ..CalibrationReport::default()
    }
}

/// The convex hull of `points`, counter-clockwise in image coordinates
/// (Andrew's monotone chain); fewer than three points are returned as given.
fn outline_of(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut sorted: Vec<[f64; 2]> = points.to_vec();
    if sorted.len() < 3 {
        return sorted;
    }
    sorted.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    sorted.dedup();
    let cross = |o: [f64; 2], a: [f64; 2], b: [f64; 2]| {
        (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    };
    let mut hull: Vec<[f64; 2]> = Vec::with_capacity(sorted.len() * 2);
    for &p in &sorted {
        while hull.len() >= 2 && cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0.0 {
            hull.pop();
        }
        hull.push(p);
    }
    hull.pop();
    let upper_start = hull.len();
    for &p in sorted.iter().rev() {
        while hull.len() >= upper_start + 2
            && cross(hull[hull.len() - 2], hull[hull.len() - 1], p) <= 0.0
        {
            hull.pop();
        }
        hull.push(p);
    }
    hull.pop();
    hull
}

/// Judges the views one frame gave, in `session`: with `keep`, each is kept or
/// refused; without, each is only judged. The frame's report says what
/// happened to them (see [`CalibrationFrameView`]), and the boards give their
/// corners for the host and the preview. No views is `not_detected`. A kept
/// view remembers the frame's capture time, `stamp.timestamp_ns`.
pub fn judge_views(
    session: &mut TargetSession,
    found: &[TargetView],
    keep: bool,
    stamp: FrameStamp,
) -> (CalibrationFrameView, Vec<FoundBoard>) {
    let mut view = CalibrationFrameView {
        stamp,
        ..CalibrationFrameView::default()
    };
    let mut boards = Vec::with_capacity(found.len());
    let mut first_refusal: Option<&'static str> = None;
    for target_view in found {
        view.detected = true;
        view.targets += 1;
        view.corner_count += target_view.points.len() as u32;
        view.sharpness = view.sharpness.max(target_view.sharpness);
        let acceptable = if keep {
            match session.observe_at(target_view, stamp.timestamp_ns) {
                Outcome::Accepted {
                    view_id,
                    cells_added,
                    ..
                } => {
                    view.accepted = true;
                    view.accepted_count += 1;
                    view.view_id.get_or_insert(view_id);
                    view.cells_added += cells_added;
                    true
                }
                Outcome::Refused(reason) => {
                    first_refusal.get_or_insert(reason.name());
                    false
                }
            }
        } else {
            match session.judge(target_view) {
                Ok(()) => true,
                Err(reason) => {
                    first_refusal.get_or_insert(reason.name());
                    false
                }
            }
        };
        view.acceptable |= acceptable;
        let corners: Vec<[f64; 2]> = target_view
            .points
            .iter()
            .filter(|p| p.image.x.is_finite() && p.image.y.is_finite())
            .map(|p| [p.image.x, p.image.y])
            .collect();
        boards.push(FoundBoard {
            tag: target_view.tag,
            acceptable,
            outline: outline_of(&corners),
            corners,
        });
    }
    if !view.sharpness.is_finite() {
        view.sharpness = 0.0;
    }
    view.reason = if view.acceptable {
        None
    } else if !view.detected {
        Some("not_detected".to_owned())
    } else {
        first_refusal.map(str::to_owned)
    };
    (view, boards)
}

/// A kept view, in `frame_json`'s `kept` list.
#[derive(Serialize)]
struct KeptJson {
    view_id: u32,
    tag: u32,
    corner_count: u32,
    tilt_deg: f64,
    timestamp_ns: u64,
}

/// What one tick tells the host, as `frame_json`: the frame's stamp (from
/// `view`), its size, the frame's view, the kept views and the boards found.
#[derive(Serialize)]
struct FrameJson<'a> {
    width: u32,
    height: u32,
    capture_mode: &'static str,
    #[serde(flatten)]
    view: &'a CalibrationFrameView,
    views: u32,
    coverage: &'a CalibrationCoverage,
    tilt_spread_deg: f64,
    solving: bool,
    boards: &'a [FoundBoard],
    kept: &'a [KeptJson],
}

/// One kept view's corners, as `view_json`: [`ViewCorners`] (the detected
/// corners, and where the fit puts them), or, for an id no kept view has,
/// the id and `error`.
#[derive(Serialize)]
struct ViewJson<'a> {
    view_id: u32,
    tag: Option<u32>,
    timestamp_ns: Option<u64>,
    detected: &'a [[f64; 2]],
    reprojected: &'a [Option<[f64; 2]>],
    rms_px: Option<f64>,
    error: Option<&'static str>,
}

/// Kept view `view_id`'s corners as JSON text (`view_json` of
/// `calibration.camera`): `{view_id, tag, timestamp_ns, detected,
/// reprojected, rms_px, error}`, image pixels. `detected` are the corners
/// the view was kept with; `reprojected`, parallel to them, puts each through
/// `solution` (its calibration and the view's pose in it), null for a corner
/// behind the camera, and is empty (`rms_px` null) when `solution` is `None`
/// or did not fit the view (kept after it). An id no kept view has gives
/// `error` `not_kept` and empty lists.
pub fn view_corners_json(
    session: &TargetSession,
    view_id: u32,
    solution: Option<&Solution>,
) -> Result<String, Fault> {
    let corners: Option<ViewCorners> = session.view_corners(view_id, solution);
    json(&match &corners {
        Some(c) => ViewJson {
            view_id,
            tag: Some(c.tag),
            timestamp_ns: Some(c.timestamp_ns),
            detected: &c.detected,
            reprojected: &c.reprojected,
            rms_px: c.rms_px,
            error: None,
        },
        None => ViewJson {
            view_id,
            tag: None,
            timestamp_ns: None,
            detected: &[],
            reprojected: &[],
            rms_px: None,
            error: Some("not_kept"),
        },
    })
}

/// What a finished solve tells the host, as `result_json`: the report and,
/// when it fitted, the calibration as it is stored and fed to other graphs.
#[derive(Serialize)]
struct ResultJson<'a> {
    report: &'a CalibrationReport,
    calibration: Option<&'a CameraCalibration>,
}

/// JSON text of `value`. serde_json writes a non-finite float as null.
fn json<T: Serialize>(value: &T) -> Result<String, Fault> {
    serde_json::to_string(value).map_err(|_| Fault {
        code: 1,
        reason: "calibration output could not be written as JSON",
    })
}

/// Frames of a target in, the views and the calibration out.
///
/// Per tick: `reset` and `drop_views` act first; then the frame's views are
/// judged, and kept (with `capture_mode` = `auto`, or on a `capture`) or refused,
/// with the reason. A `solve` starts a fit of the kept views off the frame
/// path; when it ends, the next tick gives the `calibration` (at the frame
/// size, `kind` `solved`) with the `report`, pass or fail, and `result_json`.
/// With too few kept views, or no lens fits them, the report has the `error`
/// and no calibration. A `view_id` (a kept view's id, consumed: each feed is one
/// request) gives that view's corners as `view_json` on the same tick, after
/// the solve's result: reprojected through the last solve that fitted.
#[node(
    id = "eidos:calibration.camera",
    summary = "Camera calibration from a planar target (chessboard, ChArUco or tags, with a layout optional): views judged per frame, manual or automatic capture, coverage, a solve off the frame path with its checks",
    inputs(
        "frame",
        "target",
        "prior",
        "solve",
        "capture",
        "drop_views",
        "reset",
        "view_id",
        config = CalibrationConfig
    ),
    outputs(
        "view",
        "coverage",
        "views",
        "tilt_spread_deg",
        "solving",
        "calibration",
        "report",
        "preview",
        "frame_json",
        "result_json",
        "view_json"
    ),
    metrics(detect_ns = "ns", preview_ns = "ns", views = "count"),
    state(CalibrationCameraState)
)]
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn calibration_camera(
    ctx: &Ctx,
    frame: &StyxFrame,
    target: Option<CalibrationTarget>,
    prior: Option<CameraPrior>,
    solve: Option<u64>,
    capture: Option<u64>,
    drop_views: Option<CalibrationViewIds>,
    reset: Option<u64>,
    view_id: Option<u64>,
    config: CalibrationConfig,
    state: &mut CalibrationCameraState,
) -> Result<
    (
        Arc<CalibrationFrameView>,
        Arc<CalibrationCoverage>,
        u32,
        f64,
        bool,
        Option<CameraCalibration>,
        Option<Arc<CalibrationReport>>,
        Option<StyxFrame>,
        String,
        Option<String>,
        Option<String>,
    ),
    Fault,
> {
    let stamp = FrameStamp::of(frame);
    let requested_view = view_id;
    let input_frame = frame;
    let needs_pyramid = matches!(
        target.as_ref(),
        Some(CalibrationTarget {
            kind: TargetKind::Tags,
            ..
        })
    );
    let pyramid = if needs_pyramid {
        Some(state.pyramid.build(input_frame).map_err(node_error)?)
    } else {
        None
    };
    let active_frame = pyramid.as_ref().map_or(input_frame, |p| p.frame());
    let frame = read_frame(active_frame).map_err(node_error)?;
    let frame_ref = frame.frame_ref();
    let (width, height) = frame_size(&frame_ref);
    let solve_now = changed(solve, &mut state.solve_seen);
    let capture_now = changed(capture, &mut state.capture_seen);
    let reset_now = changed(reset, &mut state.reset_seen);

    // A new target or frame size starts over: its views are not the old ones'.
    if state.target != target || state.size != (width, height) || state.session.is_none() {
        state.detector = match &target {
            Some(t) => Some(TargetDetector::new(spec_of(t)?)),
            None => None,
        };
        state.session = Some(TargetSession::new(session_config(
            &config,
            target.as_ref(),
            prior.as_ref(),
            width,
            height,
        )?));
        state.target = target.clone();
        state.size = (width, height);
        state.generation += 1;
        state.last_auto_accept_ns = None;
        state.prev_auto_ns = 0;
        state.prev_auto_corners.clear();
    }
    let settings = session_config(&config, target.as_ref(), prior.as_ref(), width, height)?;

    let CalibrationCameraState {
        detector,
        session,
        source,
        generation,
        worker,
        preview_pool,
        preview_scratch,
        view_pool,
        coverage_pool,
        kept_scratch,
        last_auto_accept_ns,
        prev_auto_ns,
        prev_auto_corners,
        solution: last_solution,
        ..
    } = state;
    let session = session.as_mut().expect("built above");
    session.set_config(settings);
    if reset_now {
        session.reset();
        *generation += 1;
        *last_auto_accept_ns = None;
        *prev_auto_ns = 0;
        prev_auto_corners.clear();
    }
    if let Some(ids) = drop_views {
        session.drop_views(&ids.views);
    }

    let base_keep = match config.capture_mode {
        CaptureMode::Auto => true,
        CaptureMode::Manual => capture_now,
    };
    let (view_val, boards) =
        ctx.timed(CalibrationCameraMetric::DetectNs, || -> Result<_, Fault> {
            Ok(match detector.as_mut() {
                Some(detector) => {
                    let found = if let Some(pyramid) = pyramid.as_ref() {
                        let level1 = pyramid.read_level1().map_err(node_error)?;
                        let (level, _) = source
                            .select_pyramid(
                                &frame,
                                level1.as_ref(),
                                pyramid.level1_source(),
                                None,
                                1,
                                true,
                            )
                            .map_err(node_error)?;
                        detector.detect_ref(frame_ref, level).map_err(node_error)?
                    } else {
                        detector
                            .detect_ref(frame_ref, frame_ref)
                            .map_err(node_error)?
                    };
                    let mut auto_block: Option<&'static str> = None;
                    if config.capture_mode == CaptureMode::Auto
                        && stamp.timestamp_ns > 0
                        && !found.is_empty()
                    {
                        if let Some(last_ts) = *last_auto_accept_ns
                            && stamp.timestamp_ns >= last_ts
                            && stamp.timestamp_ns - last_ts < AUTO_CAPTURE_COOLDOWN_NS
                        {
                            auto_block = Some("cooldown");
                        } else if *prev_auto_ns > 0
                            && stamp.timestamp_ns > *prev_auto_ns
                            && stamp.timestamp_ns - *prev_auto_ns < AUTO_STABILITY_WINDOW_NS
                        {
                            let mut sum_shift = 0.0f64;
                            let mut matched = 0usize;
                            let mut max_sharpness = 0.0f64;
                            for tv in &found {
                                max_sharpness = max_sharpness.max(tv.sharpness);
                                for p in &tv.points {
                                    if !(p.image.x.is_finite() && p.image.y.is_finite()) {
                                        continue;
                                    }
                                    if let Some(&(_, _, _, px, py)) =
                                        prev_auto_corners.iter().find(|&&(tag, ox, oy, _, _)| {
                                            tag == tv.tag
                                                && (ox - p.object.x).abs() <= 1e-9
                                                && (oy - p.object.y).abs() <= 1e-9
                                        })
                                    {
                                        sum_shift += (p.image.x - px).hypot(p.image.y - py);
                                        matched += 1;
                                    }
                                }
                            }
                            if matched >= 4 {
                                let mean_shift = sum_shift / matched as f64;
                                if mean_shift > AUTO_MAX_MOTION_PX
                                    && max_sharpness < AUTO_SHARP_BYPASS
                                {
                                    auto_block = Some("moving");
                                }
                            }
                        }
                        // Update previous-frame corners for the next tick's stability check.
                        *prev_auto_ns = stamp.timestamp_ns;
                        prev_auto_corners.clear();
                        for tv in &found {
                            for p in &tv.points {
                                if p.image.x.is_finite() && p.image.y.is_finite() {
                                    prev_auto_corners.push((
                                        tv.tag, p.object.x, p.object.y, p.image.x, p.image.y,
                                    ));
                                }
                            }
                        }
                    }
                    let keep = base_keep && auto_block.is_none();
                    let (mut view_val, mut boards) = judge_views(session, &found, keep, stamp);
                    if let Some(reason) = auto_block
                        && view_val.acceptable
                        && !view_val.accepted
                    {
                        view_val.acceptable = false;
                        view_val.reason = Some(reason.to_owned());
                        for board in &mut boards {
                            board.acceptable = false;
                        }
                    }
                    if config.capture_mode == CaptureMode::Auto
                        && view_val.accepted
                        && stamp.timestamp_ns > 0
                    {
                        *last_auto_accept_ns = Some(stamp.timestamp_ns);
                    }
                    (view_val, boards)
                }
                None => (
                    CalibrationFrameView {
                        stamp,
                        reason: Some("no_target".to_owned()),
                        ..CalibrationFrameView::default()
                    },
                    Vec::new(),
                ),
            })
        })?;

    let view = view_pool.fill::<Fault>(
        || Ok(CalibrationFrameView::default()),
        |dst| {
            *dst = view_val;
            Ok(())
        },
    )?;
    let session_cov = session.coverage();
    let coverage = coverage_pool.fill::<Fault>(
        || Ok(CalibrationCoverage::default()),
        |dst| {
            fill_coverage(&session_cov, dst);
            Ok(())
        },
    )?;
    let tilt = session.tilt();
    let tilt_spread_deg = finite(tilt.spread_deg).unwrap_or(0.0);
    let views = session.views() as u32;
    ctx.metric(CalibrationCameraMetric::Views, u64::from(views));

    // The solve: a finished one is given now; one asked for starts on the
    // views kept by now, and is given on a later tick.
    let finished = worker.poll();
    if solve_now {
        worker.request();
    }
    let started = worker.start_pending(session, (width, height), *generation);
    let (calibration, report) = match finished.or(started) {
        None => (None, None),
        Some(Finished {
            result,
            size: (w, h),
            generation: started_on,
        }) => match result {
            _ if started_on != *generation => (
                None,
                Some(error_report(
                    "the kept views changed while the solve ran (reset, new target or frame size)"
                        .to_owned(),
                    (*coverage).clone(),
                    w,
                    h,
                )),
            ),
            Ok(solution) => {
                let fitted = (
                    Some(camera_of(&solution, w, h)),
                    Some(report_of(&solution, w, h)),
                );
                *last_solution = Some((*generation, solution));
                fitted
            }
            Err(error) => (None, Some(error_report(error, (*coverage).clone(), w, h))),
        },
    };
    let solving = worker.busy();
    if last_solution
        .as_ref()
        .is_some_and(|(made_on, _)| made_on != generation)
    {
        *last_solution = None;
    }
    let view_json = match requested_view {
        Some(id) => Some(match u32::try_from(id) {
            Ok(id) => view_corners_json(session, id, last_solution.as_ref().map(|(_, s)| s))?,
            Err(_) => json(&ViewJson {
                view_id: u32::MAX,
                tag: None,
                timestamp_ns: None,
                detected: &[],
                reprojected: &[],
                rms_px: None,
                error: Some("not_kept"),
            })?,
        }),
        None => None,
    };

    let preview = if config.preview {
        Some(ctx.timed(CalibrationCameraMetric::PreviewNs, || {
            preview::draw_boards(preview_pool, preview_scratch, active_frame, &boards)
        })?)
    } else {
        None
    };
    kept_scratch.clear();
    kept_scratch.extend(session.kept_views().map(|k| KeptJson {
        view_id: k.view_id,
        tag: k.tag,
        corner_count: k.corner_count,
        tilt_deg: k.tilt_deg,
        timestamp_ns: k.timestamp_ns,
    }));
    let frame_json = json(&FrameJson {
        width,
        height,
        capture_mode: config.capture_mode.name(),
        view: &view,
        views,
        coverage: &coverage,
        tilt_spread_deg,
        solving,
        boards: &boards,
        kept: kept_scratch.as_slice(),
    })?;
    let result_json = match &report {
        Some(report) => Some(json(&ResultJson {
            report,
            calibration: calibration.as_ref(),
        })?),
        None => None,
    };
    Ok((
        view,
        coverage,
        views,
        tilt_spread_deg,
        solving,
        calibration,
        report.map(Arc::new),
        preview,
        frame_json,
        result_json,
        view_json,
    ))
}

// Hand-off types: their type expressions, literals and host inspection values.

impl FromLiteral for TargetKind {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let name = match value {
            Literal::Str(s) | Literal::Enum(s, None) => *s,
            _ => {
                return Err(TypeError::new(
                    Code::InvalidLiteral,
                    "expected \"chessboard\", \"charuco\", or \"tags\"",
                ));
            }
        };
        match name.to_ascii_lowercase().as_str() {
            "chessboard" => Ok(Self::Chessboard),
            "charuco" => Ok(Self::Charuco),
            "tags" => Ok(Self::Tags),
            _ => Err(TypeError::new(
                Code::InvalidLiteral,
                "unknown TargetKind variant",
            )),
        }
    }
}

impl FromLiteral for CalibrationTarget {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let Literal::Struct(fields) = value else {
            return Err(TypeError::new(
                Code::InvalidLiteral,
                "expected a CalibrationTarget struct",
            ));
        };
        let d = Self::default();
        Ok(Self {
            kind: literal_opt_field(fields, "kind")?.unwrap_or(d.kind),
            cols: literal_opt_field(fields, "cols")?.unwrap_or(d.cols),
            rows: literal_opt_field(fields, "rows")?.unwrap_or(d.rows),
            square_m: literal_opt_field(fields, "square_m")?.unwrap_or(d.square_m),
            squares_x: literal_opt_field(fields, "squares_x")?.unwrap_or(d.squares_x),
            squares_y: literal_opt_field(fields, "squares_y")?.unwrap_or(d.squares_y),
            marker_m: literal_opt_field(fields, "marker_m")?.unwrap_or(d.marker_m),
            dictionary: literal_opt_field(fields, "dictionary")?.unwrap_or(d.dictionary),
            tag_size_m: literal_opt_field(fields, "tag_size_m")?.unwrap_or(d.tag_size_m),
            layout: literal_opt_field(fields, "layout")?,
        })
    }
}

impl FromLiteral for CalibrationViewIds {
    fn from_literal(value: &Literal) -> Result<Self, TypeError> {
        let Literal::Struct(fields) = value else {
            return Err(TypeError::new(
                Code::InvalidLiteral,
                "expected a CalibrationViewIds struct",
            ));
        };
        let views = match fields.iter().find(|(k, _)| *k == "views") {
            Some((_, Literal::List(items))) => items
                .iter()
                .map(u32::from_literal)
                .collect::<Result<Vec<_>, _>>()?,
            Some(_) => {
                return Err(TypeError::new(
                    Code::InvalidLiteral,
                    "expected a list of view ids",
                ));
            }
            None => Vec::new(),
        };
        Ok(Self { views })
    }
}

impl Typed for CalibrationTarget {
    const KEY: TypeKey = TypeKey::new(CALIBRATION_TARGET_TYPE_KEY);
    const EXPR: TypeExpr = TypeExpr::Struct(&[
        field_def!("kind", STRING_TYPE),
        field_def!("cols", INT_TYPE),
        field_def!("rows", INT_TYPE),
        field_def!("square_m", FLOAT_TYPE),
        field_def!("squares_x", INT_TYPE),
        field_def!("squares_y", INT_TYPE),
        field_def!("marker_m", FLOAT_TYPE),
        field_def!("dictionary", STRING_TYPE),
        field_def!("tag_size_m", FLOAT_TYPE),
        field_def!(
            "layout",
            TypeExpr::Optional(&<KnownTagPoses as Typed>::EXPR)
        ),
    ]);
}

impl CalibrationTarget {
    pub fn to_host_value(&self) -> HostValue {
        let kind = match self.kind {
            TargetKind::Chessboard => "chessboard",
            TargetKind::Charuco => "charuco",
            TargetKind::Tags => "tags",
        };
        HostValue::Struct(vec![
            field("kind", HostValue::Text(kind.to_owned())),
            field("cols", HostValue::Int(i64::from(self.cols))),
            field("rows", HostValue::Int(i64::from(self.rows))),
            field("square_m", HostValue::Float(self.square_m)),
            field("squares_x", HostValue::Int(i64::from(self.squares_x))),
            field("squares_y", HostValue::Int(i64::from(self.squares_y))),
            field("marker_m", HostValue::Float(self.marker_m)),
            field("dictionary", HostValue::Text(self.dictionary.name())),
            field("tag_size_m", HostValue::Float(self.tag_size_m)),
            field(
                "layout",
                self.layout
                    .as_ref()
                    .map_or(HostValue::Unit, KnownTagPoses::to_host_value),
            ),
        ])
    }
}

impl Typed for CalibrationViewIds {
    const KEY: TypeKey = TypeKey::new(CALIBRATION_VIEW_IDS_TYPE_KEY);
    const EXPR: TypeExpr = TypeExpr::Struct(&[field_def!("views", INT_LIST_TYPE)]);
}

impl CalibrationViewIds {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![field(
            "views",
            HostValue::List(
                self.views
                    .iter()
                    .map(|&v| HostValue::Int(i64::from(v)))
                    .collect(),
            ),
        )])
    }
}

impl Typed for CameraPrior {
    const KEY: TypeKey = TypeKey::new(CAMERA_PRIOR_TYPE_KEY);
    const EXPR: TypeExpr = CAMERA_PRIOR_TYPE;
}

impl CameraPrior {
    pub fn to_host_value(&self) -> HostValue {
        prior_value(Some(*self))
    }
}

fn optional_text(value: &Option<String>) -> HostValue {
    value
        .as_ref()
        .map_or(HostValue::Unit, |text| HostValue::Text(text.clone()))
}

impl Typed for CalibrationFrameView {
    const KEY: TypeKey = TypeKey::new(CALIBRATION_VIEW_TYPE_KEY);
    const EXPR: TypeExpr = crate::wire_forms::CALIBRATION_FRAME_VIEW_EXPR;
}

impl CalibrationFrameView {
    pub fn to_host_value(&self) -> HostValue {
        self.stamp.host_struct([
            field("detected", HostValue::Bool(self.detected)),
            field("targets", HostValue::Int(i64::from(self.targets))),
            field("corner_count", HostValue::Int(i64::from(self.corner_count))),
            field("accepted", HostValue::Bool(self.accepted)),
            field("acceptable", HostValue::Bool(self.acceptable)),
            field(
                "accepted_count",
                HostValue::Int(i64::from(self.accepted_count)),
            ),
            field(
                "view_id",
                self.view_id
                    .map_or(HostValue::Unit, |id| HostValue::Int(i64::from(id))),
            ),
            field("cells_added", HostValue::Int(i64::from(self.cells_added))),
            field("sharpness", HostValue::Float(self.sharpness)),
            field("reason", optional_text(&self.reason)),
        ])
    }
}

fn counts_value(counts: &[Vec<u32>]) -> HostValue {
    HostValue::List(
        counts
            .iter()
            .map(|row| HostValue::List(row.iter().map(|&c| HostValue::Int(i64::from(c))).collect()))
            .collect(),
    )
}

impl Typed for CalibrationCoverage {
    const KEY: TypeKey = TypeKey::new(CALIBRATION_COVERAGE_TYPE_KEY);
    const EXPR: TypeExpr = crate::wire_forms::CALIBRATION_COVERAGE_EXPR;
}

impl CalibrationCoverage {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            field("grid", HostValue::Int(i64::from(self.grid))),
            field("cells", HostValue::Int(i64::from(self.cells))),
            field("counts", counts_value(&self.counts)),
        ])
    }
}

impl Typed for CalibrationReport {
    const KEY: TypeKey = TypeKey::new(CALIBRATION_REPORT_TYPE_KEY);
    const EXPR: TypeExpr = crate::wire_forms::CALIBRATION_REPORT_EXPR;
}

impl CalibrationReport {
    pub fn to_host_value(&self) -> HostValue {
        // A non-finite float is no value (the report keeps none; this is the
        // guard for a report built by hand).
        let optional_float =
            |v: Option<f64>| v.and_then(finite).map_or(HostValue::Unit, HostValue::Float);
        let float = |v: f64| finite(v).map_or(HostValue::Unit, HostValue::Float);
        HostValue::Struct(vec![
            field("pass", HostValue::Bool(self.pass)),
            field(
                "reasons",
                HostValue::List(
                    self.reasons
                        .iter()
                        .map(|r| HostValue::Text(r.clone()))
                        .collect(),
                ),
            ),
            field("error", optional_text(&self.error)),
            field("lens", HostValue::Text(self.lens.clone())),
            field("lens_source", HostValue::Text(self.lens_source.clone())),
            field("width", HostValue::Int(i64::from(self.width))),
            field("height", HostValue::Int(i64::from(self.height))),
            field("fx", optional_float(self.fx)),
            field("fy", optional_float(self.fy)),
            field("cx", optional_float(self.cx)),
            field("cy", optional_float(self.cy)),
            field(
                "distortion",
                HostValue::List(self.distortion.iter().map(|&c| float(c)).collect()),
            ),
            field(
                "fov_horizontal_deg",
                optional_float(self.fov_horizontal_deg),
            ),
            field("fov_vertical_deg", optional_float(self.fov_vertical_deg)),
            field("fov_diagonal_deg", optional_float(self.fov_diagonal_deg)),
            field("views", HostValue::Int(i64::from(self.views))),
            field("rms_px", float(self.rms_px)),
            field("mean_px", float(self.mean_px)),
            field("held_out_px", optional_float(self.held_out_px)),
            field("focal_sigma", optional_float(self.focal_sigma)),
            field(
                "principal_sigma_px",
                self.principal_sigma_px.map_or(HostValue::Unit, |[cx, cy]| {
                    HostValue::List(vec![float(cx), float(cy)])
                }),
            ),
            field("focal_asymmetry", float(self.focal_asymmetry)),
            field("iterations", HostValue::Int(i64::from(self.iterations))),
            field("converged", HostValue::Bool(self.converged)),
            field(
                "per_view",
                HostValue::List(
                    self.per_view
                        .iter()
                        .map(|v| {
                            HostValue::Struct(vec![
                                field("view_id", HostValue::Int(i64::from(v.view_id))),
                                field("tag", HostValue::Int(i64::from(v.tag))),
                                field("rms_px", float(v.rms_px)),
                                field("camera_from_target", pose3_value(&v.camera_from_target)),
                            ])
                        })
                        .collect(),
                ),
            ),
            field(
                "coverage",
                HostValue::Struct(vec![
                    field("grid", HostValue::Int(i64::from(self.coverage.grid))),
                    field("cells", HostValue::Int(i64::from(self.coverage.cells))),
                    field("counts", counts_value(&self.coverage.counts)),
                ]),
            ),
            field("tilt_max_deg", float(self.tilt_max_deg)),
            field("tilt_spread_deg", float(self.tilt_spread_deg)),
        ])
    }
}
