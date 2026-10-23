//! Self-calibration of the camera from tag views in the opening frames.
//!
//! The live mapper runs from the first frame again after calibration, so the
//! caller replays the opening frames through a [`TagCalibrator`] first and
//! then starts the mapper with [`crate::CameraSetup::Estimated`].

use eidos_aruco::ArucoDictionaryKind;
use eidos_calibration::{
    CalibrationView, CameraCalibration, CameraCalibrationConfig, CameraCalibrationFit, LensModel,
    calibrate_camera, fit_view_pose,
};
use eidos_core::BufferPool;
use eidos_core::catalog::OpParams;
use eidos_detectors::aruco::TrackedTagOutput;
use eidos_detectors::catalog::TrackedDetectorParams;

use crate::api::{GreyView, MapError, SelfCalibration};
use crate::mapper::{Sighting, calibration_views, detect_tags, lease, sightings_of};

/// Every this-th view is held out of the fit to choose the lens model.
const HELD_OUT_EVERY: usize = 4;

/// Fewest views the lens model is chosen from by held-out error; with fewer
/// the models are compared on the views they were fitted to.
const MIN_VIEWS_HELD_OUT: usize = 12;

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
}

/// Collects tag views from the frames it observes, then fits the camera.
pub struct TagCalibrator {
    config: CalibrationConfig,
    detector: eidos_detectors::aruco::TrackedTagDetector,
    out: TrackedTagOutput,
    sightings: Vec<(usize, Sighting)>,
    observed: usize,
    pool: BufferPool,
}

impl TagCalibrator {
    /// A calibrator for `config`.
    pub fn new(config: CalibrationConfig) -> Self {
        let mut params = TrackedDetectorParams::from_params(&[]);
        params.dictionary = config.dictionary;
        let size = config.width * config.height;
        Self {
            detector: params.detector(),
            out: TrackedTagOutput::default(),
            sightings: Vec::new(),
            observed: 0,
            pool: BufferPool::with_limits(6, size, 6),
            config,
        }
    }

    /// Observes the next opening frame. `tags` are the caller's detector
    /// output for it; `None` runs the internal detector.
    pub fn observe(
        &mut self,
        grey: GreyView<'_>,
        tags: Option<&TrackedTagOutput>,
    ) -> Result<(), MapError> {
        grey.validate()?;
        if grey.width != self.config.width || grey.height != self.config.height {
            return Err(MapError::InvalidInput(format!(
                "frame is {}x{}, the calibration runs at {}x{}",
                grey.width, grey.height, self.config.width, self.config.height
            )));
        }
        let frame = self.observed;
        let image = lease(grey, &self.pool, frame, None).map_err(MapError::internal)?;
        let found: Vec<Sighting> = match tags {
            Some(out) => sightings_of(out),
            None => detect_tags(&mut self.detector, &mut self.out, &image)
                .map_err(MapError::internal)?,
        };
        self.sightings.extend(found.into_iter().map(|s| (frame, s)));
        self.observed += 1;
        Ok(())
    }

    /// Fits the camera from the views observed so far.
    pub fn finish(self) -> Result<SelfCalibration, MapError> {
        let views = calibration_views(self.config.tag_size_m, &self.sightings);
        let fit = fit_camera(
            &views,
            self.config.lens,
            self.config.width,
            self.config.height,
        )
        .map_err(MapError::Calibration)?;
        Ok(SelfCalibration {
            calibration: fit.calibration,
            rms_px: fit.rms,
            views: views.len(),
            frames: self.observed,
        })
    }
}

/// The camera fitted to `views`. With `lens` given, that model. Otherwise
/// the model whose fit predicts the held-out views best: every fourth view is
/// held out, each model is fitted to the rest, and each held-out view is
/// posed under the fit and scored by its reprojection error. A fit whose
/// focal lengths leave the range of the image size is not a candidate. The
/// chosen model is then fitted to every view.
pub(crate) fn fit_camera(
    views: &[CalibrationView],
    lens: Option<LensModel>,
    width: usize,
    height: usize,
) -> Result<CameraCalibrationFit, String> {
    let lens = match lens {
        Some(lens) => lens,
        None => choose_lens(views, width, height)?,
    };
    calibrate_camera(views, camera_config(lens))
        .map_err(|error| format!("calibration failed: {error:?}"))
}

/// Largest lens coefficient the self-calibration fits (see
/// [`CameraCalibrationConfig::distortion_bound`]).
const DISTORTION_BOUND: f64 = 1.0;

fn camera_config(lens: LensModel) -> CameraCalibrationConfig {
    CameraCalibrationConfig {
        lens_model: lens,
        min_points_per_view: 4,
        distortion_bound: DISTORTION_BOUND,
        ..CameraCalibrationConfig::default()
    }
}

fn choose_lens(
    views: &[CalibrationView],
    width: usize,
    height: usize,
) -> Result<LensModel, String> {
    let held_out = views.len() >= MIN_VIEWS_HELD_OUT;
    let (training, held): (Vec<CalibrationView>, Vec<&CalibrationView>) = if held_out {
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
    } else {
        (views.to_vec(), views.iter().collect())
    };
    let mut best: Option<(f64, LensModel)> = None;
    for lens in [LensModel::Pinhole, LensModel::Fisheye] {
        let Ok(fit) = calibrate_camera(&training, camera_config(lens)) else {
            continue;
        };
        if !plausible(&fit.calibration, width, height) {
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

/// Focal lengths within a factor of three of the image's larger side, a
/// principal point inside the image, and no lens coefficient pinned at the
/// distortion bound (a fit that needs the bound is bending to the views).
fn plausible(calibration: &CameraCalibration, width: usize, height: usize) -> bool {
    let size = width.max(height) as f64;
    let k = calibration.intrinsics;
    let focal = |f: f64| f.is_finite() && (0.3 * size..=3.0 * size).contains(&f);
    let d = calibration.distortion;
    let pinned = |v: f64| v.abs() >= 0.999 * DISTORTION_BOUND;
    focal(k.fx)
        && focal(k.fy)
        && (0.0..=width as f64).contains(&k.cx)
        && (0.0..=height as f64).contains(&k.cy)
        && ![d.k1, d.k2, d.k3, d.k4, d.p1, d.p2].into_iter().any(pinned)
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
