//! Camera calibration from a session of planar target views.
//!
//! A [`TargetSession`] keeps the views of a planar target (a chessboard, a
//! ChArUco board, or tags, each tag its own square) that a caller detects
//! frame by frame. Each view is kept or refused with its reason: too few
//! corners, too small in the image, blurred, degenerate, a duplicate pose, or
//! redundant once the store is full. The kept views are fitted by
//! [`calibrate_camera`], with the lens model chosen by held-out error when
//! none is given, and the fit is checked for a degenerate solution: the focal
//! sigma, fx against fy, the principal point, a lens coefficient at its bound,
//! and the held-out error. Every check that fails is a reason in the
//! [`Solution`]; the solution's `pass` is whether none did.
//!
//! The store is bounded: at most `max_views` views are kept. Once it is full a
//! new view replaces the kept view that lies nearest another kept view, when
//! the new view lies further from the rest than that one does, and is refused
//! as redundant otherwise. A view's place is its pose in the image: centre,
//! scale, tilt and in-plane rotation, as the live self-calibration measures
//! them.

use alloc::vec::Vec;
use eidos_core::prelude::*;

use crate::{
    CalibrationPointPair, CalibrationView, CameraCalibration, CameraCalibrationConfig, CameraPrior,
    LensModel, Point3, Se3Transform, calibrate_camera, estimate_homography_normalized,
    fit_view_pose, project_camera_point, rodrigues_to_matrix,
};

/// The image is split into this many columns and rows for the coverage map.
pub const COVERAGE_GRID: usize = 8;

/// Fewest kept views a solve is tried on (the lens choice holds out a
/// quarter of them).
pub const MIN_SOLVE_VIEWS: usize = 12;

/// Every this-th kept view is held out of the fit to choose the lens model.
const HELD_OUT_EVERY: usize = 4;

/// Views whose pose features lie closer than this to a kept view are the same
/// pose seen again (the features are normalised: image centre, log scale,
/// tilt and roll).
const DUPLICATE_DISTANCE: f64 = 0.02;

/// Largest fitted focal-length sigma, as a fraction of the focal length.
const MAX_FOCAL_SIGMA: f64 = 0.02;

/// Largest difference between fx and fy, as a fraction of the larger.
const MAX_FOCAL_ASYMMETRY: f64 = 0.02;

/// The principal point must lie within this fraction of the image size from
/// the image centre.
const MAX_PRINCIPAL_OFFSET: f64 = 0.2;

/// Largest held-out reprojection error, pixels.
const MAX_HELD_OUT_PX: f64 = 1.0;

/// Largest lens coefficient a plausible fit has. The fit itself is not
/// bounded: a bound that a step crosses is shortened to it, and the solve
/// stalls short of the minimum on views that fit exactly. A fit that needs a
/// coefficient at this value is bending to the views, and is refused.
const DISTORTION_BOUND: f64 = 1.0;

/// One planar target view in the image: the object `(x, y)` of each corner,
/// in the target's unit, and the observed pixel of that corner.
#[derive(Clone, Debug, PartialEq)]
pub struct TargetView {
    /// The tag id for a tag view, 0 for a board.
    pub tag: u32,
    pub points: Vec<CalibrationPointPair>,
    /// Edge sharpness in the frame: the mean gradient over the view's
    /// contrast (higher is sharper). 0 when unknown.
    pub sharpness: f64,
}

/// A view's place in the image, from its homography at the target's centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewGeometry {
    /// Image position of the target's centre, pixels.
    pub centre: [f64; 2],
    /// Median nearest-neighbour distance between the corners, pixels: the
    /// corner spacing (a tag's side, a board's square).
    pub cell_px: f64,
    /// Tilt of the target plane from the image plane, radians.
    pub tilt_rad: f64,
    /// Image direction the target is foreshortened along, radians.
    pub compressed_rad: f64,
    /// In-plane rotation of the target, radians.
    pub roll_rad: f64,
}

/// The view geometry of a planar view: its homography from the object plane,
/// the Jacobian of that map at the object centroid. The Jacobian's singular
/// values are in the ratio cos(tilt), and it carries no focal length, so the
/// tilt and the direction it is foreshortened along come from the image alone.
/// `None` for a degenerate view (fewer than four corners, or a homography at
/// infinity).
pub fn view_geometry(points: &[CalibrationPointPair]) -> Option<ViewGeometry> {
    if points.len() < 4 {
        return None;
    }
    let h = estimate_homography_normalized(points)?.m;
    let n = points.len() as f64;
    let x0 = points.iter().map(|p| p.object.x).sum::<f64>() / n;
    let y0 = points.iter().map(|p| p.object.y).sum::<f64>() / n;
    let nu = h[0][0] * x0 + h[0][1] * y0 + h[0][2];
    let nv = h[1][0] * x0 + h[1][1] * y0 + h[1][2];
    let d = h[2][0] * x0 + h[2][1] * y0 + h[2][2];
    if !d.is_finite() || d.abs() < 1e-12 {
        return None;
    }
    let d2 = d * d;
    let a = (h[0][0] * d - nu * h[2][0]) / d2;
    let b = (h[0][1] * d - nu * h[2][1]) / d2;
    let c = (h[1][0] * d - nv * h[2][0]) / d2;
    let e = (h[1][1] * d - nv * h[2][1]) / d2;
    // Eigen-decomposition of J J^T (2 by 2, symmetric).
    let (maa, mab, mbb) = (a * a + b * b, a * c + b * e, c * c + e * e);
    let mean = 0.5 * (maa + mbb);
    let radius = (0.25 * (maa - mbb) * (maa - mbb) + mab * mab).sqrt();
    let (major, minor) = (mean + radius, (mean - radius).max(0.0));
    if major <= 0.0 {
        return None;
    }
    let major_angle = 0.5 * (2.0 * mab).atan2(maa - mbb);
    let ratio = (minor / major).sqrt().min(1.0);
    Some(ViewGeometry {
        centre: [nu / d, nv / d],
        cell_px: median_spacing(points),
        tilt_rad: ratio.acos(),
        compressed_rad: major_angle + core::f64::consts::FRAC_PI_2,
        roll_rad: c.atan2(a),
    })
}

/// Median over the corners of the distance to the nearest other corner.
fn median_spacing(points: &[CalibrationPointPair]) -> f64 {
    let mut nearest: Vec<f64> = (0..points.len())
        .map(|i| {
            (0..points.len())
                .filter(|&j| j != i)
                .map(|j| {
                    let (p, q) = (points[i].image, points[j].image);
                    ((p.x - q.x).powi(2) + (p.y - q.y).powi(2)).sqrt()
                })
                .fold(f64::INFINITY, f64::min)
        })
        .collect();
    nearest.sort_by(f64::total_cmp);
    nearest.get(nearest.len() / 2).copied().unwrap_or(0.0)
}

/// The pose features a view is judged by (distance between views). Scale
/// is on a log2 scale, so a factor of two is one unit.
fn pose_feature(g: &ViewGeometry, width: f64, height: f64) -> [f64; 6] {
    let tilt = g.tilt_rad.sin();
    let axis = 2.0 * g.compressed_rad;
    [
        g.centre[0] / width,
        g.centre[1] / height,
        0.5 * g.cell_px.max(1e-9).log2(),
        tilt * axis.cos(),
        tilt * axis.sin(),
        0.5 * g.roll_rad.cos(),
    ]
}

fn feature_distance(a: &[f64; 6], b: &[f64; 6]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(x, y)| (x - y) * (x - y))
        .sum::<f64>()
        .sqrt()
}

/// Settings of a session.
#[derive(Clone, Debug, PartialEq)]
pub struct SessionConfig {
    /// The frame size the views are in, pixels.
    pub width: u32,
    pub height: u32,
    /// The lens model to fit; `None` chooses between pinhole and fisheye by
    /// held-out error.
    pub lens: Option<LensModel>,
    /// A camera the fit starts from and is pulled toward (its lens model is
    /// the fit's: a prior is used only with a fixed `lens`).
    pub prior: Option<CameraPrior>,
    /// Most views kept.
    pub max_views: usize,
    /// Fewest corners in a view.
    pub min_points: usize,
    /// Smallest corner spacing in a view, pixels.
    pub min_cell_px: f64,
    /// Smallest sharpness (see [`TargetView::sharpness`]); 0 keeps every view.
    pub min_sharpness: f64,
    /// Largest target-plane tilt from the image plane, degrees. Views tilted
    /// past this limit are refused as [`Rejection::Degenerate`]. Default `90.0`
    /// disables the cap.
    pub max_tilt_deg: f64,
}

impl SessionConfig {
    /// The defaults for a `width` x `height` frame: any lens, 400 views, 4
    /// corners, 40 px spacing (the live self-calibration's tag size), no
    /// sharpness or tilt limit.
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            lens: None,
            prior: None,
            max_views: 400,
            min_points: 4,
            min_cell_px: 40.0,
            min_sharpness: 0.0,
            max_tilt_deg: 90.0,
        }
    }
}

/// Why a view was not kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rejection {
    TooFewCorners,
    TooSmall,
    Blurry,
    Degenerate,
    DuplicatePose,
    Redundant,
}

impl Rejection {
    /// The name the reports use.
    pub fn name(self) -> &'static str {
        match self {
            Self::TooFewCorners => "too_few_corners",
            Self::TooSmall => "too_small",
            Self::Blurry => "blurry",
            Self::Degenerate => "degenerate",
            Self::DuplicatePose => "duplicate_pose",
            Self::Redundant => "redundant",
        }
    }
}

/// What a session did with one view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The view is kept under `view_id`. `cells_added` counts the coverage
    /// cells it is the first to touch; `replaced` is the view it took the
    /// place of, when the store was full.
    Accepted {
        view_id: u32,
        cells_added: u32,
        replaced: Option<u32>,
    },
    Refused(Rejection),
}

/// The corner counts of the coverage grid, `counts[row][column]`, and the
/// number of cells with a corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Coverage {
    pub counts: [[u32; COVERAGE_GRID]; COVERAGE_GRID],
    pub cells: u32,
}

/// The spread of the kept views' tilts, degrees.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TiltSpread {
    /// Largest tilt of a target plane (0 is fronto-parallel).
    pub max_deg: f64,
    /// Circular spread of the tilt directions, weighted by the tilts.
    pub spread_deg: f64,
}

/// A kept view's reprojection error in the final fit, and the target's pose
/// in the camera frame the fit gave it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewError {
    pub view_id: u32,
    pub tag: u32,
    pub rms_px: f64,
    /// The target's pose in the camera's optical frame (`x` right, `y` down,
    /// `z` forward): a target point `p` is at `R p + t` in the camera, in the
    /// target's unit (metres).
    pub camera_from_target: Se3Transform,
}

/// A kept view as the session holds it: its id, tag, corners, tilt and the
/// capture time of the frame it came from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeptView {
    pub view_id: u32,
    /// The tag id for a tag view, 0 for a board.
    pub tag: u32,
    pub corner_count: u32,
    /// Tilt of the target plane from the image plane, degrees.
    pub tilt_deg: f64,
    /// The frame's capture time, `CLOCK_MONOTONIC` nanoseconds; 0 when the
    /// view was kept without one ([`TargetSession::observe`]).
    pub timestamp_ns: u64,
}

/// One kept view's corners: where they were detected, and where the fit puts
/// them (`reprojected`, parallel to `detected`; empty when no fit covers the
/// view, `None` for a corner behind the camera). Image pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct ViewCorners {
    pub view_id: u32,
    pub tag: u32,
    pub timestamp_ns: u64,
    pub detected: Vec<[f64; 2]>,
    pub reprojected: Vec<Option<[f64; 2]>>,
    /// The view's RMS reprojection error in the fit, when one covers it.
    pub rms_px: Option<f64>,
}

/// A solve: the fit, its checks and the reasons it fails any of them.
#[derive(Clone, Debug, PartialEq)]
pub struct Solution {
    /// Whether every check passed (`reasons` is empty).
    pub pass: bool,
    /// The failed checks, one sentence each.
    pub reasons: Vec<String>,
    pub calibration: CameraCalibration,
    /// RMS reprojection error over every corner, pixels.
    pub rms_px: f64,
    /// The fit's covariance, `(4 + n)` square row-major (see
    /// [`crate::CameraCalibrationFit::covariance`]); empty when not formed.
    pub covariance: Vec<f64>,
    pub iterations: u32,
    pub converged: bool,
    /// Whether the lens was chosen by held-out error (`false`: it was given).
    pub lens_chosen: bool,
    /// The held-out reprojection error of the fitted lens, pixels.
    pub held_out_px: Option<f64>,
    /// Largest focal sigma as a fraction of its focal length.
    pub focal_sigma: Option<f64>,
    /// The sigmas of the principal point, pixels (`cx`, `cy`), from the
    /// covariance; `None` when it is not formed.
    pub principal_sigma_px: Option<[f64; 2]>,
    /// |fx - fy| over the larger focal length.
    pub focal_asymmetry: f64,
    pub views: usize,
    pub per_view: Vec<ViewError>,
    pub coverage: Coverage,
    pub tilt: TiltSpread,
}

/// A kept view.
#[derive(Clone, Debug)]
struct Kept {
    id: u32,
    tag: u32,
    points: Vec<CalibrationPointPair>,
    geometry: ViewGeometry,
    feature: [f64; 6],
    timestamp_ns: u64,
}

/// The views of one target, judged and kept, and their solve.
#[derive(Clone, Debug)]
pub struct TargetSession {
    config: SessionConfig,
    kept: Vec<Kept>,
    next_id: u32,
}

impl TargetSession {
    pub fn new(config: SessionConfig) -> Self {
        Self {
            config,
            kept: Vec::new(),
            next_id: 0,
        }
    }

    pub fn config(&self) -> &SessionConfig {
        &self.config
    }

    /// Replaces the settings. The kept views stay: they were judged under the
    /// old ones (clear the session when the frame size changes).
    pub fn set_config(&mut self, config: SessionConfig) {
        self.config = config;
    }

    /// The kept views.
    pub fn views(&self) -> usize {
        self.kept.len()
    }

    /// Drops every view, and starts the ids over.
    pub fn reset(&mut self) {
        self.kept.clear();
        self.next_id = 0;
    }

    /// Drops the views with these ids (ids not kept are ignored). Returns
    /// how many were dropped.
    pub fn drop_views(&mut self, ids: &[u32]) -> usize {
        let before = self.kept.len();
        self.kept.retain(|k| !ids.contains(&k.id));
        before - self.kept.len()
    }

    /// Judges one view without keeping it: `Ok` when [`Self::observe`] would
    /// keep it now, else why not. The session is not changed.
    pub fn judge(&self, view: &TargetView) -> Result<(), Rejection> {
        self.decide(view).map(|_| ())
    }

    /// The decision on one view: its geometry and pose feature, and the kept
    /// view (by index) it would replace when the store is full.
    fn decide(
        &self,
        view: &TargetView,
    ) -> Result<(ViewGeometry, [f64; 6], Option<usize>), Rejection> {
        let (w, h) = (f64::from(self.config.width), f64::from(self.config.height));
        if view.points.len() < self.config.min_points {
            return Err(Rejection::TooFewCorners);
        }
        let Some(geometry) = view_geometry(&view.points) else {
            return Err(Rejection::Degenerate);
        };
        if self.config.max_tilt_deg.is_finite()
            && self.config.max_tilt_deg > 0.0
            && self.config.max_tilt_deg < 90.0
            && geometry.tilt_rad.to_degrees() > self.config.max_tilt_deg
        {
            return Err(Rejection::Degenerate);
        }
        if geometry.cell_px < self.config.min_cell_px {
            return Err(Rejection::TooSmall);
        }
        if view.sharpness < self.config.min_sharpness {
            return Err(Rejection::Blurry);
        }
        let feature = pose_feature(&geometry, w, h);
        if self
            .kept
            .iter()
            .any(|k| feature_distance(&k.feature, &feature) < DUPLICATE_DISTANCE)
        {
            return Err(Rejection::DuplicatePose);
        }
        if self.kept.len() < self.config.max_views.max(1) {
            return Ok((geometry, feature, None));
        }
        // The kept view nearest another kept view is the most redundant.
        let (victim, victim_gap) = (0..self.kept.len()).map(|i| (i, self.nearest_gap(i))).fold(
            (0, f64::INFINITY),
            |best, (i, gap)| {
                if gap < best.1 { (i, gap) } else { best }
            },
        );
        let new_gap = self
            .kept
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != victim)
            .map(|(_, k)| feature_distance(&k.feature, &feature))
            .fold(f64::INFINITY, f64::min);
        if new_gap <= victim_gap {
            return Err(Rejection::Redundant);
        }
        Ok((geometry, feature, Some(victim)))
    }

    /// Judges one view and keeps it or says why not.
    pub fn observe(&mut self, view: &TargetView) -> Outcome {
        self.observe_at(view, 0)
    }

    /// [`Self::observe`] for a view of the frame captured at `timestamp_ns`
    /// (`CLOCK_MONOTONIC` nanoseconds), which the kept view remembers
    /// ([`Self::kept_views`]).
    pub fn observe_at(&mut self, view: &TargetView, timestamp_ns: u64) -> Outcome {
        let (w, h) = (f64::from(self.config.width), f64::from(self.config.height));
        let (geometry, feature, victim) = match self.decide(view) {
            Ok(decision) => decision,
            Err(rejection) => return Outcome::Refused(rejection),
        };
        let replaced = victim.map(|victim| {
            let id = self.kept[victim].id;
            self.kept.swap_remove(victim);
            id
        });
        // The coverage the kept views leave, without the view replaced.
        let before = self.coverage();
        let id = self.next_id;
        self.next_id += 1;
        let mut touched = [false; COVERAGE_GRID * COVERAGE_GRID];
        let mut cells_added = 0;
        for p in &view.points {
            let (row, column) = cell_index(p.image.x, p.image.y, w, h);
            let cell = row * COVERAGE_GRID + column;
            if !touched[cell] && before.counts[row][column] == 0 {
                cells_added += 1;
            }
            touched[cell] = true;
        }
        self.kept.push(Kept {
            id,
            tag: view.tag,
            points: view.points.clone(),
            geometry,
            feature,
            timestamp_ns,
        });
        Outcome::Accepted {
            view_id: id,
            cells_added,
            replaced,
        }
    }

    /// The smallest feature distance from kept view `index` to another kept
    /// view (infinite when there is none).
    fn nearest_gap(&self, index: usize) -> f64 {
        let feature = &self.kept[index].feature;
        self.kept
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != index)
            .map(|(_, k)| feature_distance(&k.feature, feature))
            .fold(f64::INFINITY, f64::min)
    }

    /// The kept views, in the order they are fitted.
    pub fn kept_views(&self) -> impl ExactSizeIterator<Item = KeptView> + '_ {
        self.kept.iter().map(|k| KeptView {
            view_id: k.id,
            tag: k.tag,
            corner_count: k.points.len() as u32,
            tilt_deg: k.geometry.tilt_rad.to_degrees(),
            timestamp_ns: k.timestamp_ns,
        })
    }

    /// The corners of kept view `view_id`: detected, and reprojected through
    /// `solution` when it fitted that view (its calibration and the view's
    /// pose). `None` when no kept view has the id.
    pub fn view_corners(&self, view_id: u32, solution: Option<&Solution>) -> Option<ViewCorners> {
        let kept = self.kept.iter().find(|k| k.id == view_id)?;
        let fitted = solution.and_then(|solution| {
            solution
                .per_view
                .iter()
                .find(|v| v.view_id == view_id)
                .map(|v| (solution.calibration, v))
        });
        let reprojected = match fitted {
            Some((calibration, view)) => kept
                .points
                .iter()
                .map(|pair| {
                    let pose = &view.camera_from_target;
                    let r = &pose.rotation.m;
                    let (x, y) = (pair.object.x, pair.object.y);
                    let camera = Point3 {
                        x: r[0][0] * x + r[0][1] * y + pose.translation.x,
                        y: r[1][0] * x + r[1][1] * y + pose.translation.y,
                        z: r[2][0] * x + r[2][1] * y + pose.translation.z,
                    };
                    (camera.z > 0.0)
                        .then(|| project_camera_point(camera, calibration))
                        .flatten()
                        .map(|pixel| [pixel.u, pixel.v])
                })
                .collect(),
            None => Vec::new(),
        };
        Some(ViewCorners {
            view_id,
            tag: kept.tag,
            timestamp_ns: kept.timestamp_ns,
            detected: kept
                .points
                .iter()
                .map(|pair| [pair.image.x, pair.image.y])
                .collect(),
            reprojected,
            rms_px: fitted.map(|(_, view)| view.rms_px),
        })
    }

    /// The corner counts of the kept views on the coverage grid.
    pub fn coverage(&self) -> Coverage {
        let (w, h) = (f64::from(self.config.width), f64::from(self.config.height));
        let mut counts = [[0u32; COVERAGE_GRID]; COVERAGE_GRID];
        for k in &self.kept {
            for p in &k.points {
                let (row, column) = cell_index(p.image.x, p.image.y, w, h);
                counts[row][column] += 1;
            }
        }
        let cells = counts.iter().flatten().filter(|&&c| c > 0).count() as u32;
        Coverage { counts, cells }
    }

    /// The tilt of the kept views.
    pub fn tilt(&self) -> TiltSpread {
        let mut max = 0.0f64;
        let (mut cos, mut sin, mut weight) = (0.0f64, 0.0f64, 0.0f64);
        for k in &self.kept {
            let tilt = k.geometry.tilt_rad;
            max = max.max(tilt);
            let w = tilt.sin();
            cos += w * (2.0 * k.geometry.compressed_rad).cos();
            sin += w * (2.0 * k.geometry.compressed_rad).sin();
            weight += w;
        }
        let spread = if weight > 0.0 {
            // The circular standard deviation of the doubled axes, halved.
            let resultant = (cos.hypot(sin) / weight).clamp(1e-12, 1.0);
            (0.5 * (-2.0 * resultant.ln()).sqrt()).to_degrees()
        } else {
            0.0
        };
        TiltSpread {
            max_deg: max.to_degrees(),
            spread_deg: spread,
        }
    }

    /// Fits the kept views and checks the fit. `Err` when no fit exists (too
    /// few views, no lens fits, the solver fails); a fit that fails a check is
    /// `Ok` with `pass` false.
    pub fn solve(&self) -> Result<Solution, String> {
        if self.kept.len() < MIN_SOLVE_VIEWS {
            return Err(format!(
                "a solve needs {MIN_SOLVE_VIEWS} kept views, there are {}",
                self.kept.len()
            ));
        }
        let (w, h) = (self.config.width as usize, self.config.height as usize);
        let views: Vec<CalibrationView> = self
            .kept
            .iter()
            .map(|k| CalibrationView {
                points: k.points.clone(),
            })
            .collect();
        let prior = self.config.prior;
        let (lens, lens_chosen) = match self.config.lens {
            Some(lens) => (lens, false),
            None => (choose_lens(&views, w, h, prior)?, true),
        };
        let fit = calibrate_camera(&views, camera_config(lens, prior))
            .map_err(|error| format!("calibration failed: {error:?}"))?;

        let mut reasons = Vec::new();
        if let Some(reason) = implausible(&fit.calibration, w, h) {
            reasons.push(reason);
        }
        let k = fit.calibration.intrinsics;
        let focal_asymmetry = (k.fx - k.fy).abs() / k.fx.max(k.fy);
        if focal_asymmetry > MAX_FOCAL_ASYMMETRY {
            reasons.push(format!(
                "fx {:.1} and fy {:.1} differ by {:.1}%",
                k.fx,
                k.fy,
                100.0 * focal_asymmetry
            ));
        }
        let n = (fit.covariance.len() as f64).sqrt().round() as usize;
        let positive = n * n == fit.covariance.len()
            && n >= 4
            && (0..n).all(|i| {
                let v = fit.covariance[i * n + i];
                v.is_finite() && v > 0.0
            });
        let principal_sigma_px = if positive {
            Some([
                fit.covariance[2 * n + 2].sqrt(),
                fit.covariance[3 * n + 3].sqrt(),
            ])
        } else {
            None
        };
        let focal_sigma = if positive {
            fit.intrinsics_sigma()
                .map(|sigma| (sigma.fx / k.fx.abs()).max(sigma.fy / k.fy.abs()))
        } else {
            None
        };
        match focal_sigma {
            Some(sigma) if sigma.is_finite() && sigma <= MAX_FOCAL_SIGMA => {}
            Some(sigma) if sigma.is_finite() => reasons.push(format!(
                "focal length uncertain by {:.1}% (limit {:.0}%)",
                100.0 * sigma,
                100.0 * MAX_FOCAL_SIGMA
            )),
            _ => reasons.push("the fit's covariance is not positive definite".to_owned()),
        }
        let held_out_px = held_out_error(&views, lens, prior);
        match held_out_px {
            None => reasons.push("the held-out views cannot be posed".to_owned()),
            Some(px) if px > MAX_HELD_OUT_PX => reasons.push(format!(
                "held-out error {px:.2} px (limit {MAX_HELD_OUT_PX} px)"
            )),
            Some(_) => {}
        }

        let per_view = self
            .kept
            .iter()
            .zip(&fit.view_rms)
            .zip(&fit.poses)
            .map(|((k, &rms_px), pose)| ViewError {
                view_id: k.id,
                tag: k.tag,
                rms_px,
                camera_from_target: Se3Transform {
                    rotation: rodrigues_to_matrix(pose.rotation),
                    translation: pose.translation,
                },
            })
            .collect();
        Ok(Solution {
            pass: reasons.is_empty(),
            reasons,
            calibration: fit.calibration,
            rms_px: fit.rms,
            covariance: fit.covariance,
            iterations: fit.iterations,
            converged: fit.converged,
            lens_chosen,
            held_out_px,
            focal_sigma,
            principal_sigma_px,
            focal_asymmetry,
            views: views.len(),
            per_view,
            coverage: self.coverage(),
            tilt: self.tilt(),
        })
    }
}

/// Coverage cell `(row, column)` of an image point.
fn cell_index(u: f64, v: f64, width: f64, height: f64) -> (usize, usize) {
    let grid = COVERAGE_GRID as f64;
    let column = (u / width * grid).floor().clamp(0.0, grid - 1.0) as usize;
    let row = (v / height * grid).floor().clamp(0.0, grid - 1.0) as usize;
    (row, column)
}

/// The solver's configuration for `lens`: the prior only when it is for
/// that lens.
fn camera_config(lens: LensModel, prior: Option<CameraPrior>) -> CameraCalibrationConfig {
    CameraCalibrationConfig {
        lens_model: lens,
        min_points_per_view: 4,
        prior: prior.filter(|prior| prior.calibration.lens_model == lens),
        ..CameraCalibrationConfig::default()
    }
}

/// Splits the views into the training views and the held-out views: every
/// [`HELD_OUT_EVERY`]th view is held out. Fewer than [`MIN_SOLVE_VIEWS`]
/// views are not split: both sides are all the views.
fn split_held_out(views: &[CalibrationView]) -> (Vec<CalibrationView>, Vec<&CalibrationView>) {
    if views.len() < MIN_SOLVE_VIEWS {
        return (views.to_vec(), views.iter().collect());
    }
    let mut training = Vec::new();
    let mut held = Vec::new();
    for (index, view) in views.iter().enumerate() {
        if index % HELD_OUT_EVERY == 0 {
            held.push(view);
        } else {
            training.push(view.clone());
        }
    }
    (training, held)
}

/// The model whose fit predicts the held-out views best. Each model that
/// fits the training views plausibly is scored on the held-out ones.
fn choose_lens(
    views: &[CalibrationView],
    width: usize,
    height: usize,
    prior: Option<CameraPrior>,
) -> Result<LensModel, String> {
    let (training, held) = split_held_out(views);
    let mut best: Option<(f64, LensModel)> = None;
    for lens in [LensModel::Pinhole, LensModel::Fisheye] {
        let Ok(fit) = calibrate_camera(&training, camera_config(lens, prior)) else {
            continue;
        };
        if implausible(&fit.calibration, width, height).is_some() {
            continue;
        }
        let Some(rms) = held_out_rms(&held, &fit.calibration) else {
            continue;
        };
        match best {
            Some((best_rms, _)) if best_rms <= rms => {}
            _ => best = Some((rms, lens)),
        }
    }
    best.map(|(_, lens)| lens)
        .ok_or_else(|| "no lens model fits the views".to_owned())
}

/// The held-out reprojection error of `lens`: fitted to the training views,
/// with the held-out views posed under that fit.
fn held_out_error(
    views: &[CalibrationView],
    lens: LensModel,
    prior: Option<CameraPrior>,
) -> Option<f64> {
    let (training, held) = split_held_out(views);
    let fit = calibrate_camera(&training, camera_config(lens, prior)).ok()?;
    held_out_rms(&held, &fit.calibration)
}

/// RMS reprojection error of the held-out views, each posed under
/// `calibration`.
fn held_out_rms(views: &[&CalibrationView], calibration: &CameraCalibration) -> Option<f64> {
    let (mut sum, mut count) = (0.0, 0usize);
    for view in views {
        if let Some((_, rms)) = fit_view_pose(view, calibration) {
            sum += rms * rms;
            count += 1;
        }
    }
    (count > 0).then(|| (sum / count as f64).sqrt())
}

/// The first reason a calibration is not plausible, or `None`: focal lengths
/// within a factor of three of the image's larger side, a principal point
/// inside the image and within [`MAX_PRINCIPAL_OFFSET`] of its centre, and no
/// lens coefficient at the distortion bound.
fn implausible(calibration: &CameraCalibration, width: usize, height: usize) -> Option<String> {
    let size = width.max(height) as f64;
    let k = calibration.intrinsics;
    let focal = |f: f64| f.is_finite() && (0.3 * size..=3.0 * size).contains(&f);
    if !focal(k.fx) || !focal(k.fy) {
        return Some(format!(
            "focal lengths {:.1} and {:.1} are outside the image's range",
            k.fx, k.fy
        ));
    }
    let (w, h) = (width as f64, height as f64);
    if !((0.0..=w).contains(&k.cx) && (0.0..=h).contains(&k.cy)) {
        return Some(format!(
            "principal point ({:.1}, {:.1}) is outside the image",
            k.cx, k.cy
        ));
    }
    if (k.cx - 0.5 * w).abs() > MAX_PRINCIPAL_OFFSET * w
        || (k.cy - 0.5 * h).abs() > MAX_PRINCIPAL_OFFSET * h
    {
        return Some(format!(
            "principal point ({:.1}, {:.1}) is over {:.0}% of the image size from its centre",
            k.cx,
            k.cy,
            100.0 * MAX_PRINCIPAL_OFFSET
        ));
    }
    let d = calibration.distortion;
    [
        ("k1", d.k1),
        ("k2", d.k2),
        ("k3", d.k3),
        ("k4", d.k4),
        ("p1", d.p1),
        ("p2", d.p2),
    ]
    .iter()
    .find(|(_, v)| v.abs() >= 0.999 * DISTORTION_BOUND)
    .map(|(name, v)| format!("{name} = {v:.3} is at the distortion bound"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        CameraIntrinsics, DistortionCoefficients, Point2, Point3, project_camera_point,
        square_object_corners,
    };

    const W: u32 = 640;
    const H: u32 = 480;

    /// Splitmix64, uniform on [0, 1).
    struct Rng(u64);

    impl Rng {
        fn uniform(&mut self) -> f64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^= z >> 31;
            ((z >> 11) as f64 + 0.5) / (1u64 << 53) as f64
        }

        fn range(&mut self, lo: f64, hi: f64) -> f64 {
            lo + (hi - lo) * self.uniform()
        }
    }

    fn truth(lens: LensModel) -> CameraCalibration {
        let distortion = match lens {
            LensModel::Pinhole => DistortionCoefficients {
                k1: -0.21,
                k2: 0.06,
                p1: 0.0008,
                p2: -0.0006,
                ..Default::default()
            },
            LensModel::Fisheye => DistortionCoefficients {
                k1: -0.25,
                k2: 0.08,
                k3: -0.02,
                k4: 0.005,
                ..Default::default()
            },
        };
        CameraCalibration {
            intrinsics: CameraIntrinsics {
                fx: 510.0,
                fy: 507.0,
                cx: 322.0,
                cy: 239.0,
                skew: 0.0,
            },
            distortion,
            undistort_iters: 5,
            lens_model: lens,
        }
    }

    /// A target's object points (x, y) in its own plane, and its pose in
    /// the camera: rotated by up to `tilt` radians, in front of the camera.
    fn pose_points(
        rng: &mut Rng,
        object: &[Point3],
        camera: &CameraCalibration,
        tilt: f64,
    ) -> Option<Vec<CalibrationPointPair>> {
        let axis = [
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        ];
        let norm = axis.iter().map(|v| v * v).sum::<f64>().sqrt();
        let angle = rng.range(0.0, tilt);
        let (s, c) = (angle.sin(), angle.cos());
        let k = axis.map(|v| v / norm);
        // Rodrigues: R = I + s K + (1 - c) K^2.
        let kx = [[0.0, -k[2], k[1]], [k[2], 0.0, -k[0]], [-k[1], k[0], 0.0]];
        let mut r = [[0.0; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                let kk: f64 = (0..3).map(|m| kx[i][m] * kx[m][j]).sum();
                r[i][j] = f64::from(u8::from(i == j)) + s * kx[i][j] + (1.0 - c) * kk;
            }
        }
        let depth = rng.range(0.9, 1.8);
        let shift = [rng.range(-0.25, 0.25), rng.range(-0.2, 0.2), depth];
        let mut points = Vec::new();
        for p in object {
            let world = [p.x, p.y, p.z];
            let cam: [f64; 3] = core::array::from_fn(|i| {
                (0..3).map(|j| r[i][j] * world[j]).sum::<f64>() + shift[i]
            });
            let pixel = project_camera_point(
                Point3 {
                    x: cam[0],
                    y: cam[1],
                    z: cam[2],
                },
                *camera,
            )?;
            if pixel.u < 0.0 || pixel.v < 0.0 || pixel.u >= f64::from(W) || pixel.v >= f64::from(H)
            {
                return None;
            }
            points.push(CalibrationPointPair {
                object: Point2 { x: p.x, y: p.y },
                image: Point2 {
                    x: pixel.u,
                    y: pixel.v,
                },
            });
        }
        Some(points)
    }

    fn chessboard_object() -> Vec<Point3> {
        let mut points = Vec::new();
        for row in 0..6 {
            for col in 0..9 {
                points.push(Point3 {
                    x: 0.025 * f64::from(col),
                    y: 0.025 * f64::from(row),
                    z: 0.0,
                });
            }
        }
        points
    }

    /// Views of one target kind, with noise on the corners, until `count`
    /// are in view.
    fn views_of(
        kind: &str,
        lens: LensModel,
        count: usize,
        noise: f64,
        seed: u64,
    ) -> Vec<TargetView> {
        let camera = truth(lens);
        let mut rng = Rng(seed);
        let mut views = Vec::new();
        let mut tries = 0;
        while views.len() < count && tries < 100 * count {
            tries += 1;
            let view = match kind {
                "chessboard" => pose_points(&mut rng, &chessboard_object(), &camera, 0.9),
                "charuco" => {
                    // A board with about 30% of its corners occluded.
                    let object = chessboard_object();
                    let kept: Vec<Point3> =
                        object.into_iter().filter(|_| rng.uniform() > 0.3).collect();
                    if kept.len() < 8 {
                        None
                    } else {
                        pose_points(&mut rng, &kept, &camera, 0.9)
                    }
                }
                "layout" => {
                    // A 4 by 3 layout of 0.1 m tags at 0.13 m pitch, each tag
                    // seen with probability 0.7 (at least three are kept).
                    let mut object = Vec::new();
                    for row in 0..3 {
                        for col in 0..4 {
                            if rng.uniform() < 0.7 {
                                let (cx, cy) = (0.13 * f64::from(col), 0.13 * f64::from(row));
                                for corner in square_object_corners(0.1) {
                                    object.push(Point3 {
                                        x: cx + corner.x,
                                        y: cy + corner.y,
                                        z: 0.0,
                                    });
                                }
                            }
                        }
                    }
                    if object.len() < 12 {
                        None
                    } else {
                        pose_points(&mut rng, &object, &camera, 0.9)
                    }
                }
                _ => {
                    // A single tag of 0.1 m: its own square.
                    pose_points(&mut rng, &square_object_corners(0.1), &camera, 0.9)
                }
            };
            let Some(mut points) = view else {
                continue;
            };
            for p in &mut points {
                p.image.x += noise * gaussian(&mut rng);
                p.image.y += noise * gaussian(&mut rng);
            }
            let tag = if kind == "tags" {
                views.len() as u32 + 1
            } else {
                0
            };
            views.push(TargetView {
                tag,
                points,
                sharpness: 1.0,
            });
        }
        views
    }

    fn gaussian(rng: &mut Rng) -> f64 {
        let (u, v) = (rng.uniform(), rng.uniform());
        (-2.0 * u.ln()).sqrt() * (2.0 * core::f64::consts::PI * v).cos()
    }

    fn session(lens: Option<LensModel>) -> TargetSession {
        let mut config = SessionConfig::new(W, H);
        config.lens = lens;
        config.min_cell_px = 4.0;
        TargetSession::new(config)
    }

    /// Feeds the views; returns how many were kept. Only duplicate poses
    /// and redundant views are refused (the synthetic views are all good).
    fn feed(s: &mut TargetSession, views: &[TargetView]) -> usize {
        let mut kept = 0;
        for view in views {
            match s.observe(view) {
                Outcome::Accepted { .. } => kept += 1,
                Outcome::Refused(Rejection::DuplicatePose | Rejection::Redundant) => {}
                Outcome::Refused(other) => panic!("a good view refused: {other:?}"),
            }
        }
        kept
    }

    fn assert_recovers(solution: &Solution, lens: LensModel, tolerance: f64) {
        let want = truth(lens).intrinsics;
        let got = solution.calibration.intrinsics;
        assert!(solution.pass, "{:?}", solution.reasons);
        assert_eq!(solution.calibration.lens_model, lens);
        for (name, a, b) in [
            ("fx", got.fx, want.fx),
            ("fy", got.fy, want.fy),
            ("cx", got.cx, want.cx),
            ("cy", got.cy, want.cy),
        ] {
            assert!(
                (a - b).abs() <= tolerance * want.fx,
                "{name} {a} vs {b} (tolerance {tolerance} of f)"
            );
        }
    }

    #[test]
    fn chessboard_views_recover_the_intrinsics() {
        let mut s = session(Some(LensModel::Pinhole));
        feed(
            &mut s,
            &views_of("chessboard", LensModel::Pinhole, 80, 0.1, 1),
        );
        assert!(s.views() >= 60, "kept {}", s.views());
        let solution = s.solve().expect("solve");
        assert_recovers(&solution, LensModel::Pinhole, 0.01);
        assert!(solution.rms_px < 0.5, "rms {}", solution.rms_px);
        assert!(!solution.covariance.is_empty());
    }

    #[test]
    fn kept_views_carry_their_capture_times_and_the_fit_reprojects_each_view() {
        let mut s = session(Some(LensModel::Pinhole));
        let views = views_of("chessboard", LensModel::Pinhole, 40, 0.1, 1);
        let mut kept = Vec::new();
        for (i, view) in views.iter().enumerate() {
            let timestamp_ns = 1_764_892_800_000_000_000 + i as u64 * 33_333_333;
            if let Outcome::Accepted { view_id, .. } = s.observe_at(view, timestamp_ns) {
                kept.push((view_id, timestamp_ns, view.points.len()));
            }
        }
        assert!(kept.len() >= 20, "kept {}", kept.len());
        let listed: Vec<KeptView> = s.kept_views().collect();
        assert_eq!(listed.len(), kept.len());
        for (view, &(view_id, timestamp_ns, corners)) in listed.iter().zip(&kept) {
            assert_eq!(view.view_id, view_id);
            assert_eq!(view.timestamp_ns, timestamp_ns);
            assert_eq!(view.corner_count as usize, corners);
            assert!(view.tilt_deg.is_finite() && view.tilt_deg >= 0.0);
        }

        let (first, first_ts, first_corners) = kept[0];
        let unfitted = s.view_corners(first, None).expect("kept view");
        assert_eq!(unfitted.timestamp_ns, first_ts);
        assert_eq!(unfitted.detected.len(), first_corners);
        assert!(unfitted.reprojected.is_empty() && unfitted.rms_px.is_none());
        assert!(s.view_corners(u32::MAX, None).is_none());

        let solution = s.solve().expect("solve");
        assert_eq!(solution.per_view.len(), kept.len());
        for per_view in &solution.per_view {
            // The target sits in front of the camera, at a sane distance.
            let t = per_view.camera_from_target.translation;
            assert!(t.z > 0.0 && t.z.is_finite(), "{t:?}");
            let corners = s
                .view_corners(per_view.view_id, Some(&solution))
                .expect("kept");
            assert_eq!(corners.reprojected.len(), corners.detected.len());
            assert_eq!(corners.rms_px, Some(per_view.rms_px));
            // The pose and calibration put the corners where the view's RMS says.
            let squared: f64 = corners
                .detected
                .iter()
                .zip(&corners.reprojected)
                .map(|(d, r)| {
                    let r = r.expect("in front of the camera");
                    (d[0] - r[0]).powi(2) + (d[1] - r[1]).powi(2)
                })
                .sum();
            let rms = (squared / corners.detected.len() as f64).sqrt();
            assert!(
                (rms - per_view.rms_px).abs() < 1e-6 + 1e-3 * per_view.rms_px,
                "view {}: reprojected rms {rms} vs fit {}",
                per_view.view_id,
                per_view.rms_px
            );
        }
    }

    #[test]
    fn charuco_views_with_occluded_corners_recover_the_intrinsics() {
        let mut s = session(Some(LensModel::Pinhole));
        feed(&mut s, &views_of("charuco", LensModel::Pinhole, 80, 0.1, 2));
        assert!(s.views() >= 20, "kept {}", s.views());
        let solution = s.solve().expect("solve");
        assert_recovers(&solution, LensModel::Pinhole, 0.01);
    }

    #[test]
    fn layout_tag_views_recover_the_intrinsics_and_the_lens_is_chosen() {
        let mut s = session(None);
        feed(&mut s, &views_of("layout", LensModel::Fisheye, 80, 0.2, 3));
        let solution = s.solve().expect("solve");
        assert!(solution.lens_chosen);
        assert_recovers(&solution, LensModel::Fisheye, 0.01);
    }

    #[test]
    fn single_tag_views_are_weaker_than_a_layout() {
        // One tag is four points, which fix its own homography: a single
        // square says less about the focal lengths than a layout of tags,
        // and its focal sigma says so.
        let mut single = session(Some(LensModel::Pinhole));
        feed(
            &mut single,
            &views_of("tags", LensModel::Pinhole, 300, 0.2, 12),
        );
        let mut layout = session(Some(LensModel::Pinhole));
        feed(
            &mut layout,
            &views_of("layout", LensModel::Pinhole, 80, 0.2, 12),
        );
        let single = single.solve().expect("solve");
        let layout = layout.solve().expect("solve");
        let (a, b) = (single.focal_sigma.unwrap(), layout.focal_sigma.unwrap());
        assert!(a > b, "single-tag sigma {a} vs layout {b}");
        assert_recovers(&layout, LensModel::Pinhole, 0.01);
    }

    #[test]
    fn a_fit_that_bends_to_noise_fails_its_checks() {
        // Views with a large corner error: the fit still runs, and the
        // held-out check, or the focal sigma, reports why it is not trusted.
        let mut s = session(Some(LensModel::Pinhole));
        feed(&mut s, &views_of("tags", LensModel::Pinhole, 60, 6.0, 4));
        match s.solve() {
            Err(_) => {}
            Ok(solution) => {
                assert!(!solution.pass);
                assert!(!solution.reasons.is_empty());
            }
        }
    }

    #[test]
    fn a_duplicate_pose_is_refused() {
        let mut s = session(Some(LensModel::Pinhole));
        let view = views_of("chessboard", LensModel::Pinhole, 1, 0.0, 5).remove(0);
        assert!(matches!(s.observe(&view), Outcome::Accepted { .. }));
        assert_eq!(s.observe(&view), Outcome::Refused(Rejection::DuplicatePose));
    }

    #[test]
    fn small_and_blurred_and_short_views_are_refused() {
        let mut config = SessionConfig::new(W, H);
        config.min_sharpness = 0.5;
        config.min_cell_px = 4.0;
        let mut s = TargetSession::new(config);
        let mut view = views_of("chessboard", LensModel::Pinhole, 1, 0.0, 6).remove(0);
        view.sharpness = 0.1;
        assert_eq!(s.observe(&view), Outcome::Refused(Rejection::Blurry));
        view.sharpness = 1.0;
        view.points.truncate(3);
        assert_eq!(s.observe(&view), Outcome::Refused(Rejection::TooFewCorners));
        let mut tiny = views_of("tags", LensModel::Pinhole, 1, 0.0, 7).remove(0);
        for p in &mut tiny.points {
            p.image.x *= 0.1;
            p.image.y *= 0.1;
        }
        tiny.sharpness = 1.0;
        assert_eq!(s.observe(&tiny), Outcome::Refused(Rejection::TooSmall));
    }

    #[test]
    fn the_store_is_bounded_and_keeps_the_diverse_views() {
        let mut config = SessionConfig::new(W, H);
        config.max_views = 40;
        config.min_cell_px = 4.0;
        config.lens = Some(LensModel::Pinhole);
        let mut s = TargetSession::new(config);
        let mut replaced = 0;
        for view in views_of("layout", LensModel::Pinhole, 300, 0.2, 8) {
            if let Outcome::Accepted {
                replaced: Some(_), ..
            } = s.observe(&view)
            {
                replaced += 1;
            }
        }
        assert_eq!(s.views(), 40);
        assert!(replaced > 0, "a full store takes diverse views in place");
        let solution = s.solve().expect("solve");
        assert_eq!(solution.views, 40);
        assert_recovers(&solution, LensModel::Pinhole, 0.01);
    }

    #[test]
    fn dropping_views_and_reset() {
        let mut s = session(Some(LensModel::Pinhole));
        let views = views_of("tags", LensModel::Pinhole, 20, 0.2, 9);
        for view in &views {
            s.observe(view);
        }
        let before = s.views();
        assert_eq!(s.drop_views(&[0, 1, 999]), 2);
        assert_eq!(s.views(), before - 2);
        s.reset();
        assert_eq!(s.views(), 0);
        assert!(s.solve().is_err());
    }

    #[test]
    fn coverage_and_tilt_follow_the_kept_views() {
        let mut s = session(Some(LensModel::Pinhole));
        feed(
            &mut s,
            &views_of("chessboard", LensModel::Pinhole, 25, 0.0, 10),
        );
        let coverage = s.coverage();
        assert!(coverage.cells >= 8, "cells {}", coverage.cells);
        let total: u32 = coverage.counts.iter().flatten().sum();
        assert!(total > 0);
        let tilt = s.tilt();
        assert!(tilt.max_deg > 5.0 && tilt.max_deg < 90.0, "{tilt:?}");
        assert!(tilt.spread_deg > 0.0);
    }

    #[test]
    fn geometry_of_a_fronto_parallel_square_is_untilted() {
        let square = square_object_corners(0.1);
        let pixels = [
            (100.0, 100.0),
            (180.0, 100.0),
            (180.0, 180.0),
            (100.0, 180.0),
        ];
        let points: Vec<CalibrationPointPair> = square
            .iter()
            .zip(pixels)
            .map(|(o, (u, v))| CalibrationPointPair {
                object: Point2 { x: o.x, y: o.y },
                image: Point2 { x: u, y: v },
            })
            .collect();
        let g = view_geometry(&points).expect("geometry");
        assert!(g.tilt_rad < 1e-6, "tilt {}", g.tilt_rad);
        assert!((g.cell_px - 80.0).abs() < 1e-6, "cell {}", g.cell_px);
        assert!((g.centre[0] - 140.0).abs() < 1e-6);
    }

    #[test]
    fn max_tilt_deg_rejects_grazing_views_and_keeps_moderate_tilt() {
        let mut config = SessionConfig::new(W, H);
        config.min_cell_px = 4.0;
        config.max_tilt_deg = 72.0;
        let mut s = TargetSession::new(config);
        let make_tilted = |cos_tilt: f64| -> TargetView {
            let square = square_object_corners(0.1);
            let half_w = 80.0;
            let half_h = 80.0 * cos_tilt;
            let pixels = [
                (320.0 - half_w, 200.0 - half_h),
                (320.0 + half_w, 200.0 - half_h),
                (320.0 + half_w, 200.0 + half_h),
                (320.0 - half_w, 200.0 + half_h),
            ];
            TargetView {
                tag: 0,
                sharpness: 1.0,
                points: square
                    .iter()
                    .zip(pixels)
                    .map(|(o, (u, v))| CalibrationPointPair {
                        object: Point2 { x: o.x, y: o.y },
                        image: Point2 { x: u, y: v },
                    })
                    .collect(),
            }
        };
        // 80 deg grazing view must be refused as Degenerate.
        let grazing = make_tilted(80.0_f64.to_radians().cos());
        assert_eq!(s.observe(&grazing), Outcome::Refused(Rejection::Degenerate));
        // 45 deg moderate tilt view must be accepted.
        let moderate = make_tilted(45.0_f64.to_radians().cos());
        assert!(matches!(s.observe(&moderate), Outcome::Accepted { .. }));
    }
}
