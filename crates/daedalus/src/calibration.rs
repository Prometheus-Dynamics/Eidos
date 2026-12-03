//! Camera calibration from planar targets, as a node: `calibration.camera`.
//!
//! The node takes grey frames of a target (a chessboard, a ChArUco board, or
//! tags, with or without a layout) and keeps the views it judges good (see
//! `eidos_calibration::TargetSession`). Per frame it reports what the frame
//! gave: the `view` (detected, accepted or the reason it was refused), the
//! running `coverage` of the image by corners, the `views` kept and the
//! `tilt_spread_deg`. A solve (`solve`, acted on at its rising edge) fits the
//! kept views and gives the `calibration` (`eidos:camera_calibration`, with its
//! uncertainty, at the frame size) and the `report` (the checks with every
//! reason they fail, or the error when there is no fit). `drop_views` removes
//! views by id, and `reset` clears them (`reset` is also acted on at its rising
//! edge).
//!
//! Inputs: `frame` (a grey `styx:frame`, live or replayed); `target`
//! (`eidos:calibration_target`; without one the node keeps no views and says
//! so in `view.reason`); `prior` (`eidos:camera_prior`, used with a fixed
//! `lens_model` only); `solve`, `reset` (`bool`); `drop_views`
//! (`eidos:calibration_view_ids`). The kept views stay until the target or the
//! frame size changes, or `reset`.
//!
//! The node is stateful and not `shareable`: it owns the views. Each tick
//! allocates its small outputs; the views themselves are bounded by
//! `MAX_VIEWS`.

use std::sync::Arc;

use daedalus::host::HostValue;
use daedalus::prelude::{NodeConfig, node};
use daedalus_cpu_author::{Ctx, Fault};
use daedalus_types::{Code, Error as TypeError, FromLiteral, Literal, TypeExpr, TypeKey, Typed};
use eidos_calibration::Point2;
use eidos_calibration::{
    LensModel, Outcome, Point3, Se3Transform, SessionConfig, Solution, TargetSession, TargetView,
    distortion_order, square_object_corners, transform_point,
};
use eidos_detectors::calibration_target::{
    CharucoBoard, ChessboardBoard, LayoutTag, TargetDetector, TargetSpec,
};
use serde::{Deserialize, Serialize};

use crate::aruco::{Dictionary, LevelSource};
use crate::frames::read_frame;
use crate::mapping::LensSetting;
use crate::pyramid::FramePyramid;
use crate::support::{frame_size, node_error};
use crate::types::{
    BOOL_TYPE, CAMERA_PRIOR_TYPE, CameraCalibration, CameraPrior, CameraUncertainty,
    FLOAT_LIST_TYPE, FLOAT_TYPE, INT_LIST_TYPE, INT_TYPE, KnownTagPoses, STRING_LIST_TYPE,
    STRING_TYPE, UncertaintyKind, field, field_def, literal_opt_field, prior_value,
};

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
/// the other fields are over them: `accepted` when any was kept (`view_id`
/// is the first kept one), `reason` the first refusal (`not_detected` when
/// nothing was found, `no_target` without a `target`), `reason` absent when a
/// view was kept.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CalibrationFrameView {
    pub detected: bool,
    pub targets: u32,
    pub corner_count: u32,
    pub accepted: bool,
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

/// The reprojection error of one kept view (`per_view` of the report).
#[derive(serde::Serialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct ViewRms {
    pub view_id: u32,
    pub tag: u32,
    pub rms_px: f64,
}

/// A solve (`eidos:calibration_report`). `pass` is whether every check
/// passed; `reasons` are the checks that failed. `error` is set (and the rest
/// empty) when no fit was made.
#[derive(serde::Serialize, Clone, Debug, Default, PartialEq)]
pub struct CalibrationReport {
    pub pass: bool,
    pub reasons: Vec<String>,
    pub error: Option<String>,
    /// `pinhole` or `fisheye`, and whether it was `chosen` by held-out error
    /// or `given`.
    pub lens: String,
    pub lens_source: String,
    pub views: u32,
    pub rms_px: f64,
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

/// The node's settings (`calibration.camera`).
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig)]
pub struct CalibrationConfig {
    #[port(
        default = "auto",
        description = "Lens model: auto (chosen by held-out error from the views; a prior is not used), pinhole or fisheye.",
        label = "Lens model",
        group = "Lens",
        advanced = false
    )]
    pub lens_model: LensSetting,
}

/// Fixed settings of `calibration.camera` (not ports): the views kept, the
/// smallest corner spacing (0: 40 px for tags, 20 px for boards) and the
/// smallest edge sharpness (0 keeps every view).
const MAX_VIEWS: u32 = 400;
const MIN_SIZE_PX: f64 = 0.0;
const MIN_SHARPNESS: f64 = 0.0;

impl Default for CalibrationConfig {
    fn default() -> Self {
        Self {
            lens_model: LensSetting::Auto,
        }
    }
}

/// The state of `calibration.camera`: the detector and the kept views, built
/// for one target and frame size.
#[derive(Default)]
pub struct CalibrationCameraState {
    target: Option<CalibrationTarget>,
    size: (u32, u32),
    detector: Option<TargetDetector>,
    session: Option<TargetSession>,
    solve_high: bool,
    reset_high: bool,
    /// The searched level: an uncached one as its host copy, made once per
    /// frame and shared with the other stages.
    source: LevelSource,
}

/// Whether `input` is high now and was not last tick: the rising edge.
fn rising(input: Option<bool>, was_high: &mut bool) -> bool {
    let high = input.unwrap_or(false);
    let rose = high && !*was_high;
    *was_high = high;
    rose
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
        Some(t) if t.kind == TargetKind::Charuco => 6,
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
    CalibrationCoverage {
        grid: eidos_calibration::COVERAGE_GRID as u32,
        cells: solution_coverage.cells,
        counts: solution_coverage
            .counts
            .iter()
            .map(|row| row.to_vec())
            .collect(),
    }
}

pub fn report_of(solution: &Solution) -> CalibrationReport {
    let lens = solution.calibration.lens_model;
    CalibrationReport {
        pass: solution.pass,
        reasons: solution.reasons.clone(),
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
        views: solution.views as u32,
        rms_px: solution.rms_px,
        held_out_px: solution.held_out_px,
        focal_sigma: solution.focal_sigma,
        principal_sigma_px: solution.principal_sigma_px,
        focal_asymmetry: solution.focal_asymmetry,
        iterations: solution.iterations,
        converged: solution.converged,
        per_view: solution
            .per_view
            .iter()
            .map(|v| ViewRms {
                view_id: v.view_id,
                tag: v.tag,
                rms_px: v.rms_px,
            })
            .collect(),
        coverage: coverage_of(&solution.coverage),
        tilt_max_deg: solution.tilt.max_deg,
        tilt_spread_deg: solution.tilt.spread_deg,
    }
}

/// Judges the views one frame gave, in `session`: each is kept or refused,
/// and the frame's report says what happened to them (see
/// [`CalibrationFrameView`]). No views is `not_detected`.
pub fn judge_views(session: &mut TargetSession, found: &[TargetView]) -> CalibrationFrameView {
    let mut view = CalibrationFrameView::default();
    let mut first_refusal: Option<&'static str> = None;
    for target_view in found {
        view.detected = true;
        view.targets += 1;
        view.corner_count += target_view.points.len() as u32;
        view.sharpness = view.sharpness.max(target_view.sharpness);
        match session.observe(target_view) {
            Outcome::Accepted {
                view_id,
                cells_added,
                ..
            } => {
                view.accepted = true;
                view.accepted_count += 1;
                view.view_id.get_or_insert(view_id);
                view.cells_added += cells_added;
            }
            Outcome::Refused(reason) => {
                first_refusal.get_or_insert(reason.name());
            }
        }
    }
    view.reason = if view.accepted {
        None
    } else if !view.detected {
        Some("not_detected".to_owned())
    } else {
        first_refusal.map(str::to_owned)
    };
    view
}

/// Grey frames of a target in, the views and the calibration out.
///
/// Per tick: the frame's views are judged and kept (or refused, with the
/// reason); `drop_views` and `reset` act first. On a rising edge of `solve`
/// the kept views are fitted: the `calibration` comes out (at the frame size,
/// `kind` `solved`) with the `report`, pass or fail. With too few kept views,
/// or no lens fits them, the report has the `error` and no calibration.
#[node(
    id = "eidos:calibration.camera",
    summary = "Camera calibration from a planar target (chessboard, ChArUco or tags, with a layout optional): views kept per frame, coverage, a solve with its checks",
    inputs(
        "frame",
        "target",
        "prior",
        "solve",
        "drop_views",
        "reset",
        config = CalibrationConfig
    ),
    outputs("view", "coverage", "views", "tilt_spread_deg", "calibration", "report"),
    state(CalibrationCameraState)
)]
#[allow(clippy::type_complexity)]
pub fn calibration_camera(
    _ctx: &Ctx,
    frame: &FramePyramid,
    target: Option<CalibrationTarget>,
    prior: Option<CameraPrior>,
    solve: Option<bool>,
    drop_views: Option<CalibrationViewIds>,
    reset: Option<bool>,
    config: CalibrationConfig,
    state: &mut CalibrationCameraState,
) -> Result<
    (
        Arc<CalibrationFrameView>,
        Arc<CalibrationCoverage>,
        u32,
        f64,
        Option<CameraCalibration>,
        Option<Arc<CalibrationReport>>,
    ),
    Fault,
> {
    let pyramid = frame;
    let frame = read_frame(pyramid.frame()).map_err(node_error)?;
    let level1 = pyramid.read_level1().map_err(node_error)?;
    let (width, height) = frame_size(&frame.frame_ref());
    let solve_now = rising(solve, &mut state.solve_high);
    let reset_now = rising(reset, &mut state.reset_high);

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
    }
    let settings = session_config(&config, target.as_ref(), prior.as_ref(), width, height)?;

    let CalibrationCameraState {
        detector,
        session,
        source,
        ..
    } = state;
    let session = session.as_mut().expect("built above");
    session.set_config(settings);
    if reset_now {
        session.reset();
    }
    if let Some(ids) = drop_views {
        session.drop_views(&ids.views);
    }

    let mut view = CalibrationFrameView::default();
    match detector.as_mut() {
        None => view.reason = Some("no_target".to_owned()),
        Some(detector) => {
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
            let found = detector
                .detect_ref(frame.frame_ref(), level)
                .map_err(node_error)?;
            view = judge_views(session, &found);
        }
    }

    let coverage = coverage_of(&session.coverage());
    let tilt = session.tilt();
    let views = session.views() as u32;
    let (calibration, report) = if solve_now {
        match session.solve() {
            Ok(solution) => (
                Some(camera_of(&solution, width, height)),
                Some(Arc::new(report_of(&solution))),
            ),
            Err(error) => (
                None,
                Some(Arc::new(CalibrationReport {
                    error: Some(error),
                    lens: String::new(),
                    lens_source: String::new(),
                    coverage: coverage.clone(),
                    ..CalibrationReport::default()
                })),
            ),
        }
    } else {
        (None, None)
    };
    Ok((
        Arc::new(view),
        Arc::new(coverage),
        views,
        tilt.spread_deg,
        calibration,
        report,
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
    const EXPR: TypeExpr = TypeExpr::Struct(&[
        field_def!("detected", BOOL_TYPE),
        field_def!("targets", INT_TYPE),
        field_def!("corner_count", INT_TYPE),
        field_def!("accepted", BOOL_TYPE),
        field_def!("accepted_count", INT_TYPE),
        field_def!("view_id", TypeExpr::Optional(&INT_TYPE)),
        field_def!("cells_added", INT_TYPE),
        field_def!("sharpness", FLOAT_TYPE),
        field_def!("reason", TypeExpr::Optional(&STRING_TYPE)),
    ]);
}

impl CalibrationFrameView {
    pub fn to_host_value(&self) -> HostValue {
        HostValue::Struct(vec![
            field("detected", HostValue::Bool(self.detected)),
            field("targets", HostValue::Int(i64::from(self.targets))),
            field("corner_count", HostValue::Int(i64::from(self.corner_count))),
            field("accepted", HostValue::Bool(self.accepted)),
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

const INT_GRID_TYPE: TypeExpr = TypeExpr::List(&INT_LIST_TYPE);

const CALIBRATION_COVERAGE_TYPE: TypeExpr = TypeExpr::Struct(&[
    field_def!("grid", INT_TYPE),
    field_def!("cells", INT_TYPE),
    field_def!("counts", INT_GRID_TYPE),
]);

impl Typed for CalibrationCoverage {
    const KEY: TypeKey = TypeKey::new(CALIBRATION_COVERAGE_TYPE_KEY);
    const EXPR: TypeExpr = CALIBRATION_COVERAGE_TYPE;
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

const VIEW_RMS_TYPE: TypeExpr = TypeExpr::Struct(&[
    field_def!("view_id", INT_TYPE),
    field_def!("tag", INT_TYPE),
    field_def!("rms_px", FLOAT_TYPE),
]);

impl Typed for CalibrationReport {
    const KEY: TypeKey = TypeKey::new(CALIBRATION_REPORT_TYPE_KEY);
    const EXPR: TypeExpr = TypeExpr::Struct(&[
        field_def!("pass", BOOL_TYPE),
        field_def!("reasons", STRING_LIST_TYPE),
        field_def!("error", TypeExpr::Optional(&STRING_TYPE)),
        field_def!("lens", STRING_TYPE),
        field_def!("lens_source", STRING_TYPE),
        field_def!("views", INT_TYPE),
        field_def!("rms_px", FLOAT_TYPE),
        field_def!("held_out_px", TypeExpr::Optional(&FLOAT_TYPE)),
        field_def!("focal_sigma", TypeExpr::Optional(&FLOAT_TYPE)),
        field_def!("principal_sigma_px", TypeExpr::Optional(&FLOAT_LIST_TYPE)),
        field_def!("focal_asymmetry", FLOAT_TYPE),
        field_def!("iterations", INT_TYPE),
        field_def!("converged", BOOL_TYPE),
        field_def!("per_view", TypeExpr::List(&VIEW_RMS_TYPE)),
        field_def!("coverage", CALIBRATION_COVERAGE_TYPE),
        field_def!("tilt_max_deg", FLOAT_TYPE),
        field_def!("tilt_spread_deg", FLOAT_TYPE),
    ]);
}

impl CalibrationReport {
    pub fn to_host_value(&self) -> HostValue {
        let optional_float = |v: Option<f64>| v.map_or(HostValue::Unit, HostValue::Float);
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
            field("views", HostValue::Int(i64::from(self.views))),
            field("rms_px", HostValue::Float(self.rms_px)),
            field("held_out_px", optional_float(self.held_out_px)),
            field("focal_sigma", optional_float(self.focal_sigma)),
            field(
                "principal_sigma_px",
                self.principal_sigma_px.map_or(HostValue::Unit, |[cx, cy]| {
                    HostValue::List(vec![HostValue::Float(cx), HostValue::Float(cy)])
                }),
            ),
            field("focal_asymmetry", HostValue::Float(self.focal_asymmetry)),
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
                                field("rms_px", HostValue::Float(v.rms_px)),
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
            field("tilt_max_deg", HostValue::Float(self.tilt_max_deg)),
            field("tilt_spread_deg", HostValue::Float(self.tilt_spread_deg)),
        ])
    }
}
