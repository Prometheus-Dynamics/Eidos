//! Self-calibration of the camera from tag views in the opening frames.
//!
//! The live mapper runs from the first frame again after calibration, so the
//! caller replays the opening frames through a [`TagCalibrator`] first and
//! then starts the mapper with [`crate::CameraSetup::Estimated`].

use eidos_aruco::ArucoDictionaryKind;
use eidos_calibration::LensModel;
use eidos_core::BufferPool;
use eidos_core::catalog::OpParams;
use eidos_detectors::aruco::TrackedTagOutput;
use eidos_detectors::catalog::TrackedDetectorParams;

use crate::api::{GreyView, MapError, SelfCalibration};
use crate::mapper::{Sighting, calibrate_views, detect_tags, lease, sightings_of};

/// What a calibration needs: the tags, the lens model and the image size.
#[derive(Clone, Debug, PartialEq)]
pub struct CalibrationConfig {
    pub tag_size_m: f64,
    pub dictionary: ArucoDictionaryKind,
    pub lens: LensModel,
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
        let (calibration, rms_px, views) =
            calibrate_views(self.config.tag_size_m, self.config.lens, &self.sightings)
                .map_err(|e| MapError::Calibration(e.to_string()))?;
        Ok(SelfCalibration {
            calibration,
            rms_px,
            views,
            frames: self.observed,
        })
    }
}
