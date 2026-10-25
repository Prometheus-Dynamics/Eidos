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
//! Inputs: `frame` (a grey `FrameLease`, live or replayed); `target`
//! (`eidos:calibration_target`; without one the node keeps no views and says
//! so in `view.reason`); `prior` (`eidos:camera_prior`, used with a fixed
//! `lens_model` only); `solve`, `reset` (`bool`); `drop_views`
//! (`eidos:calibration_view_ids`). The kept views stay until the target or the
//! frame size changes, or `reset`.
//!
//! The node is stateful and not `shareable`: it owns the views. Each tick
//! allocates its small outputs; the views themselves are bounded by
//! `max_views`.

use std::sync::Arc;

use daedalus::data::daedalus_type::DaedalusTypeExpr;
use daedalus::data::model::{TypeExpr, Value};
use daedalus::data::to_value::ToValue;
use daedalus::macros::node;
use daedalus::runtime::NodeError;
use daedalus::{DaedalusToValue, NodeConfig};
use eidos_calibration::Point2;
use eidos_calibration::{
    LensModel, Outcome, Point3, Se3Transform, SessionConfig, Solution, TargetSession, TargetView,
    distortion_order, square_object_corners, transform_point,
};
use eidos_core::FrameLease;
use eidos_detectors::calibration_target::{
    CharucoBoard, ChessboardBoard, LayoutTag, TargetDetector, TargetSpec,
};
use serde::{Deserialize, Serialize};

use crate::aruco::{Dictionary, LevelSource};
use crate::mapping::LensSetting;
use crate::support::{frame_size, node_error, wait_complete};
use crate::types::{
    CameraCalibration, CameraPrior, CameraUncertainty, KnownTagPoses, UncertaintyKind, bool_type,
    camera_prior_type, field, float, int, list, prior_value, string_type, struct_type,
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
#[derive(Clone, Copy, Debug, PartialEq, NodeConfig, DaedalusToValue)]
pub struct CalibrationConfig {
    #[port(
        default = "auto",
        description = "Lens model: auto (chosen by held-out error from the views; a prior is not used), pinhole or fisheye.",
        label = "Lens model",
        group = "Lens",
        advanced = false
    )]
    pub lens_model: LensSetting,
    #[port(
        default = 400,
        min = 12,
        max = 100000,
        description = "Most views kept. Once full, a new view replaces the kept view nearest another one, when it is more distinct.",
        label = "Most views kept",
        group = "Views",
        advanced = true
    )]
    pub max_views: u32,
    #[port(
        default = 0.0,
        min = 0.0,
        max = 100000.0,
        description = "Smallest corner spacing a view may have, pixels (0: 40 for tags, 20 for boards).",
        label = "Smallest view corner spacing",
        unit = "px",
        group = "Views",
        advanced = true,
        meta(step = 1.0)
    )]
    pub min_size_px: f64,
    #[port(
        default = 0.0,
        min = 0.0,
        max = 1.0,
        description = "Smallest edge sharpness a view may have (mean gradient over the view's contrast; 0 keeps every view).",
        label = "Smallest view sharpness",
        group = "Views",
        advanced = true
    )]
    pub min_sharpness: f64,
}

impl Default for CalibrationConfig {
    fn default() -> Self {
        Self {
            lens_model: LensSetting::Auto,
            max_views: 400,
            min_size_px: 0.0,
            min_sharpness: 0.0,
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
pub fn layout_of(layout: &KnownTagPoses) -> Result<Vec<LayoutTag>, NodeError> {
    let mut tags = Vec::new();
    let mut plane: Option<f64> = None;
    for tag in &layout.tags {
        if !(tag.side.is_finite() && tag.side > 0.0) {
            return Err(NodeError::Handler(format!(
                "layout tag {} needs a side above 0",
                tag.id
            )));
        }
        let pose: Se3Transform = tag.reference_from_tag.to_se3();
        let corners: [Point3; 4] =
            square_object_corners(tag.side).map(|c| transform_point(&pose, c));
        let z = corners[0].z;
        for c in &corners {
            let reference = *plane.get_or_insert(z);
            if (c.z - reference).abs() > 1e-6 * tag.side.max(1e-3) {
                return Err(NodeError::Handler(
                    "the tags of a layout must lie in one plane (a target view is planar)"
                        .to_owned(),
                ));
            }
        }
        tags.push(LayoutTag {
            id: tag.id,
            corners: corners.map(|c| Point2 { x: c.x, y: c.y }),
        });
    }
    if tags.is_empty() {
        return Err(NodeError::Handler(
            "a layout needs at least one tag".to_owned(),
        ));
    }
    Ok(tags)
}

/// The detector's target from the `target` input.
pub fn spec_of(target: &CalibrationTarget) -> Result<TargetSpec, NodeError> {
    let handler = |error: String| NodeError::Handler(error);
    match target.kind {
        TargetKind::Chessboard => ChessboardBoard::new(target.rows, target.cols, target.square_m)
            .map(TargetSpec::Chessboard)
            .map_err(|error| handler(format!("{error:?}"))),
        TargetKind::Charuco => CharucoBoard::new(
            target.squares_x,
            target.squares_y,
            target.square_m,
            target.marker_m,
            target.dictionary.kind(),
        )
        .map(TargetSpec::Charuco)
        .map_err(|error| handler(format!("{error:?}"))),
        TargetKind::Tags => {
            let layout = match &target.layout {
                Some(layout) => Some(layout_of(layout)?),
                None => None,
            };
            if layout.is_none() && !(target.tag_size_m.is_finite() && target.tag_size_m > 0.0) {
                return Err(handler("tags need tag_size_m above 0".to_owned()));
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
) -> Result<SessionConfig, NodeError> {
    let mut session = SessionConfig::new(width, height);
    session.lens = lens_of(config.lens_model);
    session.prior = match (prior, session.lens) {
        (Some(prior), Some(lens)) => Some(
            prior
                .to_calibration_prior(lens, width, height)
                .map_err(NodeError::Handler)?,
        ),
        _ => None,
    };
    session.max_views = config.max_views as usize;
    session.min_sharpness = config.min_sharpness;
    let tags = matches!(target.map(|t| t.kind), Some(TargetKind::Tags) | None);
    session.min_cell_px = if config.min_size_px > 0.0 {
        config.min_size_px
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
    id = "calibration.camera",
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
    frame: Arc<FrameLease>,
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
    NodeError,
> {
    wait_complete(&frame)?;
    let (width, height) = frame_size(&frame);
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
            let (level, _) = source.select(&frame, 1, true).map_err(node_error)?;
            let found = detector.detect(&frame, level).map_err(node_error)?;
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

// Hand-off types: their type expressions and values.

impl DaedalusTypeExpr for CalibrationTarget {
    const TYPE_KEY: &'static str = CALIBRATION_TARGET_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        struct_type(&[
            ("kind", string_type()),
            ("cols", int()),
            ("rows", int()),
            ("square_m", float()),
            ("squares_x", int()),
            ("squares_y", int()),
            ("marker_m", float()),
            ("dictionary", string_type()),
            ("tag_size_m", float()),
            (
                "layout",
                TypeExpr::optional(<KnownTagPoses as DaedalusTypeExpr>::type_expr()),
            ),
        ])
    }
}

impl ToValue for CalibrationTarget {
    fn to_value(&self) -> Value {
        let kind = match self.kind {
            TargetKind::Chessboard => "chessboard",
            TargetKind::Charuco => "charuco",
            TargetKind::Tags => "tags",
        };
        Value::Struct(vec![
            field("kind", Value::String(kind.into())),
            field("cols", Value::Int(i64::from(self.cols))),
            field("rows", Value::Int(i64::from(self.rows))),
            field("square_m", Value::Float(self.square_m)),
            field("squares_x", Value::Int(i64::from(self.squares_x))),
            field("squares_y", Value::Int(i64::from(self.squares_y))),
            field("marker_m", Value::Float(self.marker_m)),
            field("dictionary", Value::String(self.dictionary.name().into())),
            field("tag_size_m", Value::Float(self.tag_size_m)),
            field(
                "layout",
                self.layout.as_ref().map_or(Value::Unit, |l| l.to_value()),
            ),
        ])
    }
}

impl DaedalusTypeExpr for CalibrationViewIds {
    const TYPE_KEY: &'static str = CALIBRATION_VIEW_IDS_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        struct_type(&[("views", list(int()))])
    }
}

impl ToValue for CalibrationViewIds {
    fn to_value(&self) -> Value {
        Value::Struct(vec![field(
            "views",
            Value::List(
                self.views
                    .iter()
                    .map(|&v| Value::Int(i64::from(v)))
                    .collect(),
            ),
        )])
    }
}

impl DaedalusTypeExpr for CameraPrior {
    const TYPE_KEY: &'static str = CAMERA_PRIOR_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        camera_prior_type()
    }
}

impl ToValue for CameraPrior {
    fn to_value(&self) -> Value {
        prior_value(Some(*self))
    }
}

fn optional_text(value: &Option<String>) -> Value {
    value
        .as_ref()
        .map_or(Value::Unit, |text| Value::String(text.clone().into()))
}

impl DaedalusTypeExpr for CalibrationFrameView {
    const TYPE_KEY: &'static str = CALIBRATION_VIEW_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        struct_type(&[
            ("detected", bool_type()),
            ("targets", int()),
            ("corner_count", int()),
            ("accepted", bool_type()),
            ("accepted_count", int()),
            ("view_id", TypeExpr::optional(int())),
            ("cells_added", int()),
            ("sharpness", float()),
            ("reason", TypeExpr::optional(string_type())),
        ])
    }
}

impl ToValue for CalibrationFrameView {
    fn to_value(&self) -> Value {
        Value::Struct(vec![
            field("detected", Value::Bool(self.detected)),
            field("targets", Value::Int(i64::from(self.targets))),
            field("corner_count", Value::Int(i64::from(self.corner_count))),
            field("accepted", Value::Bool(self.accepted)),
            field("accepted_count", Value::Int(i64::from(self.accepted_count))),
            field(
                "view_id",
                self.view_id
                    .map_or(Value::Unit, |id| Value::Int(i64::from(id))),
            ),
            field("cells_added", Value::Int(i64::from(self.cells_added))),
            field("sharpness", Value::Float(self.sharpness)),
            field("reason", optional_text(&self.reason)),
        ])
    }
}

fn counts_value(counts: &[Vec<u32>]) -> Value {
    Value::List(
        counts
            .iter()
            .map(|row| Value::List(row.iter().map(|&c| Value::Int(i64::from(c))).collect()))
            .collect(),
    )
}

impl DaedalusTypeExpr for CalibrationCoverage {
    const TYPE_KEY: &'static str = CALIBRATION_COVERAGE_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        struct_type(&[
            ("grid", int()),
            ("cells", int()),
            ("counts", list(list(int()))),
        ])
    }
}

impl ToValue for CalibrationCoverage {
    fn to_value(&self) -> Value {
        Value::Struct(vec![
            field("grid", Value::Int(i64::from(self.grid))),
            field("cells", Value::Int(i64::from(self.cells))),
            field("counts", counts_value(&self.counts)),
        ])
    }
}

impl DaedalusTypeExpr for CalibrationReport {
    const TYPE_KEY: &'static str = CALIBRATION_REPORT_TYPE_KEY;

    fn type_expr() -> TypeExpr {
        struct_type(&[
            ("pass", bool_type()),
            ("reasons", list(string_type())),
            ("error", TypeExpr::optional(string_type())),
            ("lens", string_type()),
            ("lens_source", string_type()),
            ("views", int()),
            ("rms_px", float()),
            ("held_out_px", TypeExpr::optional(float())),
            ("focal_sigma", TypeExpr::optional(float())),
            ("principal_sigma_px", TypeExpr::optional(list(float()))),
            ("focal_asymmetry", float()),
            ("iterations", int()),
            ("converged", bool_type()),
            (
                "per_view",
                list(struct_type(&[
                    ("view_id", int()),
                    ("tag", int()),
                    ("rms_px", float()),
                ])),
            ),
            (
                "coverage",
                struct_type(&[
                    ("grid", int()),
                    ("cells", int()),
                    ("counts", list(list(int()))),
                ]),
            ),
            ("tilt_max_deg", float()),
            ("tilt_spread_deg", float()),
        ])
    }
}

impl ToValue for CalibrationReport {
    fn to_value(&self) -> Value {
        let optional_float = |v: Option<f64>| v.map_or(Value::Unit, Value::Float);
        Value::Struct(vec![
            field("pass", Value::Bool(self.pass)),
            field(
                "reasons",
                Value::List(
                    self.reasons
                        .iter()
                        .map(|r| Value::String(r.clone().into()))
                        .collect(),
                ),
            ),
            field("error", optional_text(&self.error)),
            field("lens", Value::String(self.lens.clone().into())),
            field(
                "lens_source",
                Value::String(self.lens_source.clone().into()),
            ),
            field("views", Value::Int(i64::from(self.views))),
            field("rms_px", Value::Float(self.rms_px)),
            field("held_out_px", optional_float(self.held_out_px)),
            field("focal_sigma", optional_float(self.focal_sigma)),
            field(
                "principal_sigma_px",
                self.principal_sigma_px.map_or(Value::Unit, |[cx, cy]| {
                    Value::List(vec![Value::Float(cx), Value::Float(cy)])
                }),
            ),
            field("focal_asymmetry", Value::Float(self.focal_asymmetry)),
            field("iterations", Value::Int(i64::from(self.iterations))),
            field("converged", Value::Bool(self.converged)),
            field(
                "per_view",
                Value::List(
                    self.per_view
                        .iter()
                        .map(|v| {
                            Value::Struct(vec![
                                field("view_id", Value::Int(i64::from(v.view_id))),
                                field("tag", Value::Int(i64::from(v.tag))),
                                field("rms_px", Value::Float(v.rms_px)),
                            ])
                        })
                        .collect(),
                ),
            ),
            field(
                "coverage",
                Value::Struct(vec![
                    field("grid", Value::Int(i64::from(self.coverage.grid))),
                    field("cells", Value::Int(i64::from(self.coverage.cells))),
                    field("counts", counts_value(&self.coverage.counts)),
                ]),
            ),
            field("tilt_max_deg", Value::Float(self.tilt_max_deg)),
            field("tilt_spread_deg", Value::Float(self.tilt_spread_deg)),
        ])
    }
}
