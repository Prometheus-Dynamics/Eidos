//! Self-calibration of the camera from tag views in the opening frames.
//!
//! The live mapper runs from the first frame again after calibration, so the
//! caller replays the opening frames through a [`TagCalibrator`] first and
//! then starts the mapper with [`crate::CameraSetup::Estimated`].
//!
//! The window is closed by the views' diversity, not by a frame count: the
//! tags must be seen over a span of time, in several places of the image, at
//! several tilts and in-plane rotations. A window that is still too narrow
//! keeps collecting until the caller's cap (frames or seconds), where the fit
//! is tried on whatever it has. A fit is accepted only when it passes the
//! checks of `check_fit`; a refusal says which check failed.

use eidos_frame::BorrowedLuma;
use std::collections::BTreeMap;

use eidos_aruco::ArucoDictionaryKind;
use eidos_calibration::{
    CalibrationPointPair, CalibrationView, CameraCalibration, CameraCalibrationConfig,
    CameraCalibrationFit, CameraPrior, LensModel, Point2, calibrate_camera, calibrate_camera_from,
    estimate_homography, fit_view_pose, square_object_corners,
};
use eidos_core::catalog::OpParams;
use eidos_detectors::aruco::TrackedTagOutput;
use eidos_detectors::catalog::TrackedDetectorParams;

use crate::api::{FitQuality, MapError, SelfCalibration};
use crate::mapper::{
    LevelPools, MAX_CALIBRATION_VIEWS, Provided, Sighting, calibration_views, detect_tags, lease,
    sightings_of,
};

/// Every this-th view is held out of the fit to choose the lens model.
const HELD_OUT_EVERY: usize = 4;

/// Fewest views the lens model is chosen from by held-out error; with fewer
/// the models are compared on the views they were fitted to.
const MIN_VIEWS_HELD_OUT: usize = 12;

/// Tags smaller than 40 pixels on a side are not views.
pub(crate) const MIN_VIEW_SIDE_PX: f64 = 40.0;

/// A tag seen again within this many seconds of its last view adds no view
/// (the views of one tag are spaced in time, not in frames).
pub(crate) const VIEW_GAP_S: f64 = 0.1;

/// The image is split into this many columns and rows for the coverage count.
const GRID: usize = 4;

/// Views the window needs before a fit is tried.
const WINDOW_MIN_VIEWS: usize = 30;

/// Seconds (of frame timestamps) the window needs before a fit is tried.
const WINDOW_MIN_SECONDS: f64 = 2.0;

/// Grid cells of the image that must hold a view's tag centre.
const WINDOW_MIN_CELLS: usize = 8;

/// The largest tilt of a tag plane away from the image plane, degrees.
const WINDOW_MIN_TILT_DEG: f64 = 30.0;

/// Circular spread of the tilt directions (the image directions the tags are
/// foreshortened along), degrees.
const WINDOW_MIN_TILT_SPREAD_DEG: f64 = 20.0;

/// Views at which the fit is refined, while the tags are still seen: the
/// first refit at 1000 views, the second at the view cap (1500). The first
/// fit is made as soon as the window is diverse, so mapping starts early.
const REFIT_VIEWS: [usize; 2] = [1000, 1500];

/// Views added after a refused fit before the window tries again.
const RETRY_VIEWS: usize = 25;

/// A refit that fails (the fit or its checks) is tried again after this wait,
/// doubled each time up to `REFIT_RETRY_CAP_MS`, in frame time: a failure
/// never uses up a refit, so the refits are never given up.
const REFIT_RETRY_FIRST_MS: i64 = 250;
const REFIT_RETRY_CAP_MS: i64 = 8000;

/// Seconds without a new view after which the tags are taken to have stopped:
/// no more views will come, so the window tries its fit once more on the views
/// it has (once per view count), rather than waiting for views that never come.
const TAG_LOSS_SECONDS: f64 = 1.0;

/// Largest fitted focal-length sigma, as a fraction of the focal length.
const MAX_FOCAL_SIGMA: f64 = 0.02;

/// Largest difference between fx and fy, as a fraction of the larger.
const MAX_FOCAL_ASYMMETRY: f64 = 0.02;

/// The principal point must lie within this fraction of the image size from
/// the image centre. A fit that moves it further is trading it against the
/// distortion over the views' region (a degenerate fit, seen at 120 fps).
const MAX_PRINCIPAL_OFFSET: f64 = 0.2;

/// Largest held-out reprojection error, pixels: the views the fit did not see
/// are posed under it and must be explained within this.
const MAX_HELD_OUT_PX: f64 = 1.0;

/// Largest lens coefficient the self-calibration fits (see
/// [`CameraCalibrationConfig::distortion_bound`]).
const DISTORTION_BOUND: f64 = 1.0;

/// What a calibration needs: the tags, the lens model and the image size.
#[derive(Clone, Debug, PartialEq)]
pub struct CalibrationConfig {
    pub tag_size_m: f64,
    pub dictionary: ArucoDictionaryKind,
    /// The lens model to estimate with; `None` chooses between pinhole and
    /// fisheye from the views (see `fit_camera`).
    pub lens: Option<LensModel>,
    pub width: usize,
    pub height: usize,
    /// A camera the fit starts from and is pulled toward, at this image size
    /// (see [`CameraPrior::resized`]). Used only with a lens model it has.
    pub prior: Option<CameraPrior>,
}

/// How varied the tag views of a window are.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ViewDiversity {
    /// Views counted (tags of 40 pixels or more, one per tag per 0.1 s).
    pub views: usize,
    /// Seconds from the first observed frame to the last.
    pub span_s: f64,
    /// Cells of the 4 by 4 image grid that hold a view's tag centre.
    pub cells: usize,
    /// Largest over smallest tag side, pixels.
    pub scale_ratio: f64,
    /// Largest tilt of a tag plane, degrees (0 is fronto-parallel).
    pub max_tilt_deg: f64,
    /// Circular spread of the tilt directions, degrees.
    pub tilt_spread_deg: f64,
    /// Circular spread of the in-plane tag rotations, degrees.
    pub roll_spread_deg: f64,
}

/// Where the window stands after a frame.
#[derive(Clone, Debug, PartialEq)]
pub enum CalibrationStep {
    /// The window is open. `status` says what it waits for, or why the last
    /// fit was refused.
    Collecting { status: String },
    /// The window closed and its fit passed the checks.
    Fitted(SelfCalibration),
}

/// Collects tag views from the frames it observes, then fits the camera.
pub struct TagCalibrator {
    config: CalibrationConfig,
    detector: eidos_detectors::aruco::TrackedTagDetector,
    out: TrackedTagOutput,
    /// Each sighting with its time in seconds from the first observed frame.
    sightings: Vec<(f64, Sighting)>,
    observed: usize,
    pools: LevelPools,
    /// Timestamps of the first and last observed frames, nanoseconds.
    first_ns: Option<i64>,
    last_ns: i64,
    diversity: Diversity,
    /// The view count at the last fit attempt.
    attempted_views: Option<usize>,
    /// Why the last fit was refused, until a fit passes.
    refusal: Option<String>,
    /// The accepted calibration (the first fit, then each accepted refit).
    current: Option<SelfCalibration>,
    /// Accepted refits so far (`current.revision` counts them too).
    revision: u32,
    /// Refit attempts so far (an index into `REFIT_VIEWS`).
    refits: usize,
    /// Views the last refit attempt used.
    refit_views: usize,
    /// Whether the last fit or refit passed every check.
    last_passed: bool,
    /// Refits failed in a row, and the frame time of the last failure and
    /// of the next try.
    refit_failures: u32,
    refit_failed_ns: i64,
    refit_retry_ns: i64,
    /// Refit failures still to inject (tests).
    refit_faults: u32,
}

impl TagCalibrator {
    /// A calibrator for `config`.
    pub fn new(config: CalibrationConfig) -> Self {
        let mut params = TrackedDetectorParams::from_params(&[]);
        params.dictionary = config.dictionary;
        Self {
            detector: params.detector(),
            out: TrackedTagOutput::default(),
            sightings: Vec::new(),
            observed: 0,
            pools: LevelPools::lazy(config.width, config.height, 6),
            first_ns: None,
            last_ns: 0,
            diversity: Diversity::default(),
            attempted_views: None,
            refusal: None,
            current: None,
            revision: 0,
            refits: 0,
            refit_views: 0,
            last_passed: false,
            refit_failures: 0,
            refit_failed_ns: 0,
            refit_retry_ns: 0,
            refit_faults: 0,
            config,
        }
    }

    /// Observes the next opening frame taken at `t_ns`. `tags` are the
    /// caller's detector output for it; `None` runs the internal detector.
    pub fn observe(
        &mut self,
        grey: BorrowedLuma<'_>,
        tags: Option<&TrackedTagOutput>,
        t_ns: i64,
    ) -> Result<(), MapError> {
        self.observe_with_pyramid(grey, &[], tags, t_ns)
    }

    /// [`Self::observe`] for a frame that carries its coarser levels
    /// (`pyramid`, finest first, each the 2x2 box reduction of the one above,
    /// as a camera ISP attaches them). Only the internal detector (`tags`
    /// `None`) reads the frame: it then takes the half-size level from
    /// `pyramid` instead of building it when that level is the 2x2 box
    /// reduction of the frame (checked on sampled rows, as
    /// [`FrameInput::with_pyramid`](crate::FrameInput::with_pyramid)), and
    /// builds it otherwise. With `tags` the frame is not copied at all.
    pub fn observe_with_pyramid<'a>(
        &mut self,
        grey: BorrowedLuma<'a>,
        pyramid: &'a [BorrowedLuma<'a>],
        tags: Option<&TrackedTagOutput>,
        t_ns: i64,
    ) -> Result<(), MapError> {
        if grey.width() != self.config.width || grey.height() != self.config.height {
            return Err(MapError::InvalidInput(format!(
                "frame is {}x{}, the calibration runs at {}x{}",
                grey.width(),
                grey.height(),
                self.config.width,
                self.config.height
            )));
        }
        let found: Vec<Sighting> = match tags {
            Some(out) => sightings_of(out),
            None => {
                let provided = (!pyramid.is_empty()).then_some(Provided {
                    views: pyramid,
                    trusted: false,
                });
                let (image, levels) = lease(grey, &self.pools, self.observed, provided)
                    .map_err(MapError::internal)?;
                let level = levels.level(1).ok_or_else(|| MapError::internal("level"))?;
                detect_tags(
                    &mut self.detector,
                    &mut self.out,
                    (&image).into(),
                    level.into(),
                )
                .map_err(MapError::internal)?
            }
        };
        self.record(t_ns, found);
        Ok(())
    }

    /// Adds the tags of the next frame, taken at `t_ns`.
    fn record(&mut self, t_ns: i64, found: Vec<Sighting>) {
        let first = *self.first_ns.get_or_insert(t_ns);
        self.last_ns = t_ns;
        let seconds = (t_ns - first) as f64 * 1e-9;
        for s in found {
            self.diversity.add(seconds, &s, &self.config);
            self.sightings.push((seconds, s));
        }
        self.observed += 1;
    }

    /// The diversity of the views observed so far.
    pub fn diversity(&self) -> ViewDiversity {
        let span_s = self
            .first_ns
            .map_or(0.0, |first| (self.last_ns - first) as f64 * 1e-9);
        self.diversity.summary(span_s)
    }

    /// Advances the window after the last observed frame. With `cap` (the
    /// caller's frame or time limit) the fit is tried on the views so far,
    /// whether or not the window is diverse, and its refusal is an error.
    /// Otherwise the fit is tried once the window is diverse, and again after
    /// 25 more views when it was refused.
    pub fn step(&mut self, cap: bool) -> Result<CalibrationStep, MapError> {
        let diversity = self.diversity();
        if !cap {
            if let Err(reason) = window_ready(&diversity) {
                return Ok(CalibrationStep::Collecting { status: reason });
            }
            let tags_stopped = self.seconds_since_view() >= TAG_LOSS_SECONDS;
            let due = self.attempted_views.is_none_or(|views| {
                diversity.views >= views + RETRY_VIEWS || (tags_stopped && diversity.views != views)
            });
            if !due {
                let cause = self.refusal.as_deref().unwrap_or("not tried");
                return Ok(CalibrationStep::Collecting {
                    status: format!(
                        "fit refused ({cause}), {} views, collecting {RETRY_VIEWS} more",
                        diversity.views
                    ),
                });
            }
        }
        self.attempted_views = Some(diversity.views);
        match self.fit() {
            Ok(fit) => {
                self.refusal = None;
                self.last_passed = true;
                self.current = Some(fit.clone());
                Ok(CalibrationStep::Fitted(fit))
            }
            Err(error) if cap => Err(error),
            Err(error) => {
                let status = format!("fit refused: {error}");
                self.refusal = Some(error.to_string());
                self.last_passed = false;
                Ok(CalibrationStep::Collecting { status })
            }
        }
    }

    /// Seconds from the last counted view to the last observed frame.
    fn seconds_since_view(&self) -> f64 {
        let now = self
            .first_ns
            .map_or(0.0, |first| (self.last_ns - first) as f64 * 1e-9);
        now - self.diversity.last_view_s.unwrap_or(now)
    }

    /// Fits the camera from the views observed so far, without the window's
    /// diversity test.
    pub fn finish(self) -> Result<SelfCalibration, MapError> {
        self.fit()
    }

    /// The accepted calibration: the first fit, then each accepted refit.
    pub fn current(&self) -> Option<&SelfCalibration> {
        self.current.as_ref()
    }

    /// Accepted refits so far (0 after the first fit).
    pub fn revision(&self) -> u32 {
        self.revision
    }

    /// Whether a refit is due: the first refit at `REFIT_VIEWS` views, the
    /// next at the next target, and a last one when the tags stop with views
    /// added since the previous refit. Never before the first fit. A refit
    /// that failed keeps its target and is due again once its backoff has
    /// passed (in frame time; at once if the clock went back).
    pub fn refit_due(&self) -> bool {
        if self.current.is_none() {
            return false;
        }
        if self.refit_failures > 0
            && self.last_ns < self.refit_retry_ns
            && self.last_ns >= self.refit_failed_ns
        {
            return false;
        }
        let views = self.diversity.views;
        let target = REFIT_VIEWS
            .get(self.refits)
            .is_some_and(|&target| views >= target);
        target || (self.seconds_since_view() >= TAG_LOSS_SECONDS && views > self.refit_views)
    }

    /// Test hook: the next `failures` refits fail (as a fit that does not
    /// converge would), the ones after run as usual.
    #[doc(hidden)]
    pub fn inject_refit_faults(&mut self, failures: u32) {
        self.refit_faults = failures;
    }

    /// Refits failed in a row (0 once a refit's fit passes its checks).
    pub fn refit_failures(&self) -> u32 {
        self.refit_failures
    }

    /// A failed refit: its target kept, tried again after the backoff.
    fn refit_failed(&mut self) {
        self.refits -= 1;
        self.refit_failures = self.refit_failures.saturating_add(1);
        let doublings = (self.refit_failures - 1).min(16);
        let wait_ms = (REFIT_RETRY_FIRST_MS << doublings).min(REFIT_RETRY_CAP_MS);
        self.refit_failed_ns = self.last_ns;
        self.refit_retry_ns = self.last_ns.saturating_add(wait_ms * 1_000_000);
        self.last_passed = false;
    }

    /// True once no further refit is expected and the latest fit passed every
    /// check: the view cap was reached, or the tags stopped after a passing
    /// fit. False while a refit is due, and after a refused fit.
    pub fn converged(&self) -> bool {
        self.current.is_some()
            && self.last_passed
            && !self.refit_due()
            && (self.refit_views >= MAX_CALIBRATION_VIEWS
                || self.seconds_since_view() >= TAG_LOSS_SECONDS)
    }

    /// Refits the camera from every view so far, cold from Zhang's start and
    /// without the prior (a refit warm-started from the accepted calibration
    /// was tried: it settled in a worse minimum whose held-out error still
    /// improved). The new fit replaces the accepted one only when it passes the
    /// checks of `check_fit`, its held-out error is no larger than the
    /// current calibration's on the same held-out views, and it moves the
    /// intrinsics by more than their sigmas. Returns the accepted calibration
    /// (its `revision` is then one more), or `None` when it is kept.
    pub fn refit(&mut self) -> Result<Option<SelfCalibration>, MapError> {
        let Some(current) = self.current.clone() else {
            return Ok(None);
        };
        let (width, height) = (self.config.width, self.config.height);
        let views = calibration_views(self.config.tag_size_m, width, height, &self.sightings);
        self.refits += 1;
        self.refit_views = self.diversity.views;
        let lens = current.calibration.lens_model;
        let start = current.calibration;
        let config = camera_config(lens, None);
        let injected = self.refit_faults > 0;
        self.refit_faults = self.refit_faults.saturating_sub(1);
        let Some(fit) = calibrate_camera_from(&views, config, None)
            .ok()
            .filter(|_| !injected)
        else {
            self.refit_failed();
            return Ok(None);
        };
        let Ok(quality) = check_fit(&fit, &views, lens, width, height, None) else {
            self.refit_failed();
            return Ok(None);
        };
        self.last_passed = true;
        self.refit_failures = 0;
        let (training, held) = split_held_out(&views);
        let new_held = calibrate_camera_from(&training, config, None)
            .ok()
            .and_then(|t| held_out_rms(&held, &t.calibration));
        let current_held = held_out_rms(&held, &start);
        let better = matches!((new_held, current_held), (Some(n), Some(c)) if n <= c);
        let (Some(sigma), k, old) = (
            fit.intrinsics_sigma(),
            fit.calibration.intrinsics,
            start.intrinsics,
        ) else {
            return Ok(None);
        };
        let moved = (k.fx - old.fx).abs() > sigma.fx
            || (k.fy - old.fy).abs() > sigma.fy
            || (k.cx - old.cx).abs() > sigma.cx
            || (k.cy - old.cy).abs() > sigma.cy;
        if !(better && moved) {
            return Ok(None);
        }
        self.revision += 1;
        let next = SelfCalibration {
            calibration: fit.calibration,
            rms_px: fit.rms,
            views: views.len(),
            frames: self.observed,
            quality,
        };
        self.current = Some(next.clone());
        Ok(Some(next))
    }

    fn fit(&self) -> Result<SelfCalibration, MapError> {
        let (width, height) = (self.config.width, self.config.height);
        let views = calibration_views(self.config.tag_size_m, width, height, &self.sightings);
        let prior = self.config.prior;
        let lens = match self.config.lens {
            Some(lens) => lens,
            None => choose_lens(&views, width, height, prior).map_err(MapError::Calibration)?,
        };
        let fit = calibrate_camera(&views, camera_config(lens, prior))
            .map_err(|error| MapError::Calibration(format!("calibration failed: {error:?}")))?;
        let quality =
            check_fit(&fit, &views, lens, width, height, prior).map_err(MapError::Calibration)?;
        Ok(SelfCalibration {
            calibration: fit.calibration,
            rms_px: fit.rms,
            views: views.len(),
            frames: self.observed,
            quality,
        })
    }
}

/// The window's first unmet condition, as the status text, or `Ok` when the
/// window is diverse enough to try a fit.
fn window_ready(d: &ViewDiversity) -> Result<(), String> {
    if d.views < WINDOW_MIN_VIEWS {
        return Err(format!("{} of {WINDOW_MIN_VIEWS} views", d.views));
    }
    if d.span_s < WINDOW_MIN_SECONDS {
        return Err(format!("{:.1} of {WINDOW_MIN_SECONDS} s", d.span_s));
    }
    if d.cells < WINDOW_MIN_CELLS {
        return Err(format!(
            "views cover {} of {} image cells, need {WINDOW_MIN_CELLS}",
            d.cells,
            GRID * GRID
        ));
    }
    if d.max_tilt_deg < WINDOW_MIN_TILT_DEG {
        return Err(format!(
            "tags tilt up to {:.0} deg, need {WINDOW_MIN_TILT_DEG}",
            d.max_tilt_deg
        ));
    }
    if d.tilt_spread_deg < WINDOW_MIN_TILT_SPREAD_DEG {
        return Err(format!(
            "tilt directions spread {:.0} deg, need {WINDOW_MIN_TILT_SPREAD_DEG}",
            d.tilt_spread_deg
        ));
    }
    Ok(())
}

/// The accumulated geometry of the counted views, updated per view.
#[derive(Clone, Debug, Default)]
struct Diversity {
    views: usize,
    /// Bit `row * GRID + column` for each cell holding a tag centre.
    cells: u32,
    min_side: f64,
    max_side: f64,
    max_tilt: f64,
    /// Tilt-weighted resultant of the doubled compressed-axis angles.
    axis_cos: f64,
    axis_sin: f64,
    axis_weight: f64,
    roll_cos: f64,
    roll_sin: f64,
    /// Time (seconds) of the last counted view of each tag.
    last_seen: BTreeMap<u32, f64>,
    /// Time (seconds) of the last counted view of any tag.
    last_view_s: Option<f64>,
}

impl Diversity {
    fn add(&mut self, seconds: f64, s: &Sighting, config: &CalibrationConfig) {
        let side = side_px(&s.corners);
        if side < MIN_VIEW_SIDE_PX {
            return;
        }
        if self
            .last_seen
            .get(&s.id)
            .is_some_and(|&t| seconds - t < VIEW_GAP_S)
        {
            return;
        }
        let Some(geometry) = tag_geometry(&s.corners, config.tag_size_m) else {
            return;
        };
        self.last_seen.insert(s.id, seconds);
        self.last_view_s = Some(seconds);
        self.views += 1;
        self.min_side = if self.views == 1 {
            side
        } else {
            self.min_side.min(side)
        };
        self.max_side = self.max_side.max(side);

        let column = ((geometry.centre.u / config.width as f64) * GRID as f64).floor();
        let row = ((geometry.centre.v / config.height as f64) * GRID as f64).floor();
        if column >= 0.0 && row >= 0.0 && (column as usize) < GRID && (row as usize) < GRID {
            self.cells |= 1 << (row as usize * GRID + column as usize);
        }

        let tilt = geometry.tilt_rad;
        self.max_tilt = self.max_tilt.max(tilt);
        let weight = tilt.sin();
        self.axis_cos += weight * (2.0 * geometry.compressed_rad).cos();
        self.axis_sin += weight * (2.0 * geometry.compressed_rad).sin();
        self.axis_weight += weight;
        self.roll_cos += geometry.roll_rad.cos();
        self.roll_sin += geometry.roll_rad.sin();
    }

    fn summary(&self, span_s: f64) -> ViewDiversity {
        if self.views == 0 {
            return ViewDiversity {
                span_s,
                ..ViewDiversity::default()
            };
        }
        // The circular standard deviation of an angle with mean resultant R
        // is sqrt(-2 ln R); the tilt axes are doubled, so halve their spread.
        let circular = |resultant: f64| (-2.0 * resultant.clamp(1e-12, 1.0).ln()).sqrt();
        let axis_resultant = if self.axis_weight > 0.0 {
            self.axis_cos.hypot(self.axis_sin) / self.axis_weight
        } else {
            0.0
        };
        let roll_resultant = self.roll_cos.hypot(self.roll_sin) / self.views as f64;
        ViewDiversity {
            views: self.views,
            span_s,
            cells: self.cells.count_ones() as usize,
            scale_ratio: self.max_side / self.min_side,
            max_tilt_deg: self.max_tilt.to_degrees(),
            tilt_spread_deg: if self.axis_weight > 0.0 {
                (0.5 * circular(axis_resultant)).to_degrees()
            } else {
                0.0
            },
            roll_spread_deg: circular(roll_resultant).to_degrees(),
        }
    }
}

/// A view's image-space geometry, from the homography of its tag. The local
/// Jacobian of the tag-to-image map at the tag centre has singular values in
/// the ratio cos(tilt) and no focal length in it, so the tilt and the
/// direction it is foreshortened along come from the image alone.
pub(crate) struct TagGeometry {
    pub(crate) centre: PixelCentre,
    /// Tilt of the tag plane from the image plane, radians.
    pub(crate) tilt_rad: f64,
    /// Image direction the tag is compressed along, radians.
    pub(crate) compressed_rad: f64,
    /// In-plane rotation of the tag, radians.
    pub(crate) roll_rad: f64,
}

#[derive(Clone, Copy)]
pub(crate) struct PixelCentre {
    pub(crate) u: f64,
    pub(crate) v: f64,
}

pub(crate) fn tag_geometry(
    corners: &[eidos_calibration::PixelCoordinate; 4],
    tag_size: f64,
) -> Option<TagGeometry> {
    let object = square_object_corners(tag_size);
    let pairs: Vec<CalibrationPointPair> = (0..4)
        .map(|i| CalibrationPointPair {
            object: Point2 {
                x: object[i].x,
                y: object[i].y,
            },
            image: Point2 {
                x: corners[i].u,
                y: corners[i].v,
            },
        })
        .collect();
    let h = estimate_homography(&pairs)?.m;
    let d = h[2][2];
    if !d.is_finite() || d.abs() < 1e-12 {
        return None;
    }
    // Jacobian of (u, v) with respect to the tag's (x, y) at the origin.
    let a = (h[0][0] * d - h[0][2] * h[2][0]) / (d * d);
    let b = (h[0][1] * d - h[0][2] * h[2][1]) / (d * d);
    let c = (h[1][0] * d - h[1][2] * h[2][0]) / (d * d);
    let e = (h[1][1] * d - h[1][2] * h[2][1]) / (d * d);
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
    Some(TagGeometry {
        centre: PixelCentre {
            u: h[0][2] / d,
            v: h[1][2] / d,
        },
        tilt_rad: ratio.acos(),
        compressed_rad: major_angle + std::f64::consts::FRAC_PI_2,
        roll_rad: c.atan2(a),
    })
}

fn side_px(corners: &[eidos_calibration::PixelCoordinate; 4]) -> f64 {
    (0..4)
        .map(|i| {
            let (p, q) = (corners[i], corners[(i + 1) % 4]);
            ((p.u - q.u).powi(2) + (p.v - q.v).powi(2)).sqrt()
        })
        .sum::<f64>()
        / 4.0
}

fn camera_config(lens: LensModel, prior: Option<CameraPrior>) -> CameraCalibrationConfig {
    CameraCalibrationConfig {
        lens_model: lens,
        min_points_per_view: 4,
        distortion_bound: DISTORTION_BOUND,
        prior: prior.filter(|prior| prior.calibration.lens_model == lens),
        ..CameraCalibrationConfig::default()
    }
}

/// Splits the views into the training views and the held-out views: every
/// [`HELD_OUT_EVERY`]th view is held out. Fewer than [`MIN_VIEWS_HELD_OUT`]
/// views are not split: both sides are all the views.
fn split_held_out(views: &[CalibrationView]) -> (Vec<CalibrationView>, Vec<&CalibrationView>) {
    if views.len() < MIN_VIEWS_HELD_OUT {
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

/// The held-out reprojection error of `lens`: fitted to the training views,
/// scored on the held-out ones.
fn held_out_error(
    views: &[CalibrationView],
    lens: LensModel,
    prior: Option<CameraPrior>,
) -> Option<f64> {
    let (training, held) = split_held_out(views);
    let fit = calibrate_camera(&training, camera_config(lens, prior)).ok()?;
    held_out_rms(&held, &fit.calibration)
}

/// The model whose fit predicts the held-out views best: every fourth view is
/// held out, each model is fitted to the rest, and each held-out view is
/// posed under the fit and scored by its reprojection error. A fit whose
/// focal lengths leave the range of the image size is not a candidate.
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
        .ok_or_else(|| "no lens model fits the tag views".to_owned())
}

/// The checks a fit must pass to close the window. A refusal names the first
/// check that failed; the window then keeps collecting.
///
/// - the calibration is plausible: focal lengths within a factor of three of
///   the image's larger side, a principal point inside the image, and no lens
///   coefficient at the distortion bound (a fit that needs the bound is
///   bending to the views);
/// - fx and fy agree to within [`MAX_FOCAL_ASYMMETRY`];
/// - the focal-length sigmas, from the fit's covariance, are within
///   [`MAX_FOCAL_SIGMA`] of the focal lengths;
/// - the held-out error is within [`MAX_HELD_OUT_PX`].
fn check_fit(
    fit: &CameraCalibrationFit,
    views: &[CalibrationView],
    lens: LensModel,
    width: usize,
    height: usize,
    prior: Option<CameraPrior>,
) -> Result<FitQuality, String> {
    let calibration = &fit.calibration;
    if let Some(reason) = implausible(calibration, width, height) {
        return Err(reason);
    }
    let k = calibration.intrinsics;
    let focal_asymmetry = (k.fx - k.fy).abs() / k.fx.max(k.fy);
    if focal_asymmetry > MAX_FOCAL_ASYMMETRY {
        return Err(format!(
            "fx {:.1} and fy {:.1} differ by {:.1}%",
            k.fx,
            k.fy,
            100.0 * focal_asymmetry
        ));
    }
    // A covariance with a non-positive or non-finite variance is an
    // ill-conditioned fit: its sigmas mean nothing (they clamp to zero).
    let n = (fit.covariance.len() as f64).sqrt().round() as usize;
    if n * n != fit.covariance.len()
        || n < 4
        || (0..n).any(|i| {
            let v = fit.covariance[i * n + i];
            !(v.is_finite() && v > 0.0)
        })
    {
        return Err("the fit's covariance is not positive definite".to_owned());
    }
    let sigma = fit
        .intrinsics_sigma()
        .ok_or_else(|| "the fit has no covariance".to_owned())?;
    let focal_sigma = (sigma.fx / k.fx.abs()).max(sigma.fy / k.fy.abs());
    if !focal_sigma.is_finite() || focal_sigma > MAX_FOCAL_SIGMA {
        return Err(format!(
            "focal length uncertain by {:.1}% (limit {:.0}%)",
            100.0 * focal_sigma,
            100.0 * MAX_FOCAL_SIGMA
        ));
    }
    let held_out_px = held_out_error(views, lens, prior)
        .ok_or_else(|| "the held-out views cannot be posed".to_owned())?;
    if held_out_px > MAX_HELD_OUT_PX {
        return Err(format!(
            "held-out error {held_out_px:.2} px (limit {MAX_HELD_OUT_PX} px)"
        ));
    }
    Ok(FitQuality {
        focal_sigma,
        focal_asymmetry,
        held_out_px,
    })
}

/// The first reason the calibration is not plausible, or `None`.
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
    let coefficients = [
        ("k1", d.k1),
        ("k2", d.k2),
        ("k3", d.k3),
        ("k4", d.k4),
        ("p1", d.p1),
        ("p2", d.p2),
    ];
    coefficients
        .iter()
        .find(|(_, v)| v.abs() >= 0.999 * DISTORTION_BOUND)
        .map(|(name, v)| format!("{name} = {v:.3} is at the distortion bound"))
}

/// RMS reprojection error of the views, each posed under `calibration`.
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

#[cfg(test)]
mod tests {
    use super::*;
    use eidos_calibration::{PixelCoordinate, square_object_corners};

    const W: usize = 640;
    const H: usize = 480;
    const TAG: f64 = 0.2;
    const F: f64 = 500.0;
    const CX: f64 = 320.0;
    const CY: f64 = 240.0;

    fn calibrator() -> TagCalibrator {
        TagCalibrator::new(CalibrationConfig {
            tag_size_m: TAG,
            dictionary: ArucoDictionaryKind::AprilTag36h11,
            lens: Some(LensModel::Pinhole),
            width: W,
            height: H,
            prior: None,
        })
    }

    /// Rotation from pitch (about x), yaw (about y) and roll (about z).
    fn rotation(pitch: f64, yaw: f64, roll: f64) -> [[f64; 3]; 3] {
        let (sx, cx) = pitch.sin_cos();
        let (sy, cy) = yaw.sin_cos();
        let (sz, cz) = roll.sin_cos();
        let rx = [[1.0, 0.0, 0.0], [0.0, cx, -sx], [0.0, sx, cx]];
        let ry = [[cy, 0.0, sy], [0.0, 1.0, 0.0], [-sy, 0.0, cy]];
        let rz = [[cz, -sz, 0.0], [sz, cz, 0.0], [0.0, 0.0, 1.0]];
        let mul = |a: [[f64; 3]; 3], b: [[f64; 3]; 3]| {
            let mut m = [[0.0; 3]; 3];
            for (i, row) in m.iter_mut().enumerate() {
                for (j, v) in row.iter_mut().enumerate() {
                    *v = (0..3).map(|k| a[i][k] * b[k][j]).sum();
                }
            }
            m
        };
        mul(mul(rz, ry), rx)
    }

    /// The corners of a tag at `pose` (rotation and translation, metres) in
    /// the pinhole image, or `None` when a corner leaves the image.
    fn sighting(pose: ([[f64; 3]; 3], [f64; 3]), id: u32) -> Option<Sighting> {
        let (r, t) = pose;
        let object = square_object_corners(TAG);
        let mut corners = [PixelCoordinate { u: 0.0, v: 0.0 }; 4];
        for (corner, p) in corners.iter_mut().zip(object) {
            let x = r[0][0] * p.x + r[0][1] * p.y + t[0];
            let y = r[1][0] * p.x + r[1][1] * p.y + t[1];
            let z = r[2][0] * p.x + r[2][1] * p.y + t[2];
            if z <= 0.0 {
                return None;
            }
            *corner = PixelCoordinate {
                u: F * x / z + CX,
                v: F * y / z + CY,
            };
            if !(0.0..W as f64).contains(&corner.u) || !(0.0..H as f64).contains(&corner.v) {
                return None;
            }
        }
        Some(Sighting { id, corners })
    }

    /// Feeds `frames` frames at `fps`, the tag at `pose_of(view)` for the view
    /// the frame belongs to (`frames_per_view` frames each).
    fn feed(
        c: &mut TagCalibrator,
        frames: usize,
        fps: f64,
        frames_per_view: usize,
        pose_of: impl Fn(usize) -> ([[f64; 3]; 3], [f64; 3]),
    ) {
        for frame in 0..frames {
            let t_ns = (frame as f64 * 1e9 / fps).round() as i64;
            let pose = pose_of(frame / frames_per_view);
            let found: Vec<Sighting> = sighting(pose, 1).into_iter().collect();
            c.record(t_ns, found);
        }
    }

    /// The camera holds one viewpoint for 6 s: the views and the time are
    /// there, but the coverage and the tilt are not, so the window keeps
    /// collecting.
    #[test]
    fn a_hovering_window_is_not_closed() {
        let mut c = calibrator();
        let pose = |_: usize| (rotation(0.02, -0.01, 0.0), [0.01, 0.0, 1.0]);
        feed(&mut c, 720, 120.0, 12, pose);
        let step = c.step(false).expect("step");
        let CalibrationStep::Collecting { status } = step else {
            panic!("a hovering window closed: {step:?}");
        };
        assert!(
            status.contains("image cells") || status.contains("tilt"),
            "{status}"
        );
    }

    /// A short window (1.25 s at 120 fps, the downstream failure) is refused even
    /// with a fine view count: time and coverage are not there.
    #[test]
    fn a_short_window_is_not_closed() {
        let mut c = calibrator();
        let pose = |view: usize| {
            let a = view as f64 * 0.7;
            (
                rotation(0.3 * (a * 0.9).sin(), 0.3 * (a * 1.3).cos(), 0.0),
                [0.05 * a.cos(), 0.05 * a.sin(), 1.0],
            )
        };
        feed(&mut c, 150, 120.0, 6, pose);
        let step = c.step(false).expect("step");
        assert!(
            matches!(step, CalibrationStep::Collecting { .. }),
            "{step:?}"
        );
    }

    /// A diverse window (8 s at 30 fps, 40 views over the image, tilted and
    /// rotated) closes, and its fit recovers the camera.
    #[test]
    fn a_diverse_window_is_accepted() {
        let mut c = calibrator();
        let pose = |view: usize| {
            let k = view as f64;
            let a = k * 0.6;
            (
                rotation(0.6 * (k * 0.9).sin(), 0.5 * (k * 1.3).cos(), k * 0.4),
                [0.5 * a.cos(), 0.35 * a.sin(), 1.0 + 0.3 * (k * 0.37).sin()],
            )
        };
        feed(&mut c, 240, 30.0, 6, pose);
        silence(&mut c, 2.0, 30.0);
        let CalibrationStep::Fitted(fit) = c.step(false).expect("step") else {
            panic!("a diverse window stayed open: {:?}", c.diversity());
        };
        let k = fit.calibration.intrinsics;
        assert!((k.fx - F).abs() < 0.01 * F, "fx {}", k.fx);
        assert!((k.fy - F).abs() < 0.01 * F, "fy {}", k.fy);
        assert!(fit.quality.held_out_px < 0.1, "{:?}", fit.quality);
    }

    /// Feeds `seconds` of frames without tags at `fps`, so the tags are taken
    /// to have stopped.
    fn silence(c: &mut TagCalibrator, seconds: f64, fps: f64) {
        let last = c.last_ns;
        for frame in 1..=(seconds * fps).round() as usize {
            let t_ns = last + (frame as f64 * 1e9 / fps).round() as i64;
            c.record(t_ns, Vec::new());
        }
    }

    /// Feeds a diverse window (as `a_diverse_window_is_accepted`) with each
    /// corner jittered by up to `jitter` pixels (a deterministic sequence).
    fn feed_jittered(c: &mut TagCalibrator, jitter: f64) {
        let mut seed = 12345u64;
        let mut noise = move || {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((seed >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0) * jitter
        };
        for frame in 0..240usize {
            let k = (frame / 6) as f64;
            let a = k * 0.6;
            let pose = (
                rotation(0.6 * (k * 0.9).sin(), 0.5 * (k * 1.3).cos(), k * 0.4),
                [0.5 * a.cos(), 0.35 * a.sin(), 1.0 + 0.3 * (k * 0.37).sin()],
            );
            let t_ns = (frame as f64 * 1e9 / 30.0).round() as i64;
            let found: Vec<Sighting> = sighting(pose, 1)
                .map(|mut s| {
                    for corner in s.corners.iter_mut() {
                        corner.u += noise();
                        corner.v += noise();
                    }
                    s
                })
                .into_iter()
                .collect();
            c.record(t_ns, found);
        }
    }

    /// A refused fit names its check in the window's status, also while the
    /// window waits for more views, so the cause is not lost. The retry after
    /// the tags stop needs new views: the same views fit the same way.
    #[test]
    fn a_refused_fit_keeps_its_cause_after_the_tags_stop() {
        let mut c = calibrator();
        feed_jittered(&mut c, 2.0);
        // The tags are still seen, so the window waits for its view target.
        let CalibrationStep::Collecting { .. } = c.step(false).expect("step") else {
            panic!("a jittered window was fitted while the tags were seen");
        };
        silence(&mut c, 2.0, 30.0);
        let CalibrationStep::Collecting { status } = c.step(false).expect("step") else {
            panic!("a jittered window was fitted");
        };
        assert!(status.contains("focal length uncertain"), "{status}");
        // Two more seconds without tags add no views, so no new fit is tried.
        silence(&mut c, 2.0, 30.0);
        let CalibrationStep::Collecting { status } = c.step(false).expect("step") else {
            panic!("a jittered window was fitted after the tags stopped");
        };
        assert!(
            status.contains("fit refused (calibration: focal length uncertain"),
            "{status}"
        );
    }

    /// A refit that fails keeps its target and is tried again after a
    /// backoff that doubles (250, 500, 1000 ms, capped at 8 s), never given
    /// up; the try after the injected failures runs as usual.
    #[test]
    fn a_failed_refit_is_tried_again_after_its_backoff() {
        let mut c = calibrator();
        let pose = |view: usize| {
            let k = view as f64;
            let a = k * 0.6;
            (
                rotation(0.6 * (k * 0.9).sin(), 0.5 * (k * 1.3).cos(), k * 0.4),
                [0.5 * a.cos(), 0.35 * a.sin(), 1.0 + 0.3 * (k * 0.37).sin()],
            )
        };
        feed(&mut c, 240, 30.0, 6, pose);
        silence(&mut c, 2.0, 30.0);
        let CalibrationStep::Fitted(_) = c.step(false).expect("step") else {
            panic!("the diverse window stayed open");
        };
        // The first refit's target reached (the views it fits are the
        // window's: what is tested is the schedule).
        c.diversity.views = REFIT_VIEWS[0];
        c.inject_refit_faults(3);
        let start = c.last_ns;
        let frame_ns = 1_000_000_000 / 30;
        let mut tries = Vec::new();
        for frame in 1..=600i64 {
            let t_ns = start + frame * frame_ns;
            c.record(t_ns, Vec::new());
            if c.refit_due() {
                tries.push(t_ns);
                c.refit().expect("refit");
            }
        }
        assert_eq!(tries.len(), 4, "tries at {tries:?}");
        for (gap, wait_ms) in tries.windows(2).map(|w| w[1] - w[0]).zip([250, 500, 1000]) {
            assert!(
                gap >= wait_ms * 1_000_000,
                "{gap} ns before a try, {wait_ms} ms due"
            );
            assert!(gap < wait_ms * 1_000_000 + 2 * frame_ns, "{gap} ns late");
        }
        assert_eq!(c.refit_failures(), 0);
        assert_eq!(c.refits, 1, "the target was used up by a failure");
        assert!(c.last_passed);
    }

    /// The refit backoff's wait doubles to its cap (within 5-10 s).
    #[test]
    fn the_refit_backoff_is_capped() {
        let mut c = calibrator();
        c.refits = 1;
        for n in 1..=12u32 {
            c.refits += 1;
            c.refit_failed();
            let wait = (c.refit_retry_ns - c.refit_failed_ns) / 1_000_000;
            assert_eq!(wait, (250i64 << (n - 1).min(16)).min(8000), "failure {n}");
        }
        assert!((5000..=10_000).contains(&REFIT_RETRY_CAP_MS));
    }
}
