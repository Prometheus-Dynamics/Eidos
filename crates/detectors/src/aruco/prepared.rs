use super::*;

impl PreparedArucoDetectorPlan {
    pub fn new(config: ArucoDetectorConfig, width: u32, height: u32) -> EidosResult<Self> {
        if width == 0 || height == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "prepared ArUco detector plan dimensions must be non-zero",
            });
        }
        let dictionary = dictionary(config.dictionary);
        Ok(Self {
            config,
            width,
            height,
            marker_size: dictionary.marker_size,
            max_correction_bits: config.max_correction_bits,
        })
    }

    pub fn config(&self) -> ArucoDetectorConfig {
        self.config
    }

    pub fn marker_size(&self) -> u8 {
        self.marker_size
    }

    pub fn max_correction_bits(&self) -> u8 {
        self.max_correction_bits
    }

    pub fn detector(&self) -> ArucoDetector {
        ArucoDetector::new(self.config)
    }

    /// Checks `frame` (a lease from a pool with any metadata type) has the
    /// planned size.
    pub fn ensure_compatible<M>(&self, frame: &FrameLease<M>) -> EidosResult<()> {
        self.ensure_compatible_ref(&frame.entry().format)
    }

    fn ensure_compatible_ref(&self, format: &MediaFormat) -> EidosResult<()> {
        let resolution = format.resolution;
        if resolution.width.get() != self.width || resolution.height.get() != self.height {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "frame dimensions do not match prepared ArUco detector plan",
            });
        }
        Ok(())
    }

    pub fn apply_with_report<M>(
        &self,
        detector: &mut ArucoDetector,
        frame: &FrameLease<M>,
    ) -> EidosResult<ArucoDetectorOutput> {
        self.ensure_compatible(frame)?;
        if detector.config() != self.config {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "detector config does not match prepared ArUco detector plan",
            });
        }
        detector.apply_with_report(frame)
    }

    pub fn apply_into<M>(
        &self,
        detector: &mut ArucoDetector,
        frame: &FrameLease<M>,
        detections: &mut ArucoDetections,
    ) -> EidosResult<()> {
        self.apply_into_with_report(detector, frame, detections)
            .map(|_| ())
    }

    pub fn apply_into_with_report<M>(
        &self,
        detector: &mut ArucoDetector,
        frame: &FrameLease<M>,
        detections: &mut ArucoDetections,
    ) -> EidosResult<DetectorPipelineReport> {
        self.ensure_compatible(frame)?;
        if detector.config() != self.config {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "detector config does not match prepared ArUco detector plan",
            });
        }
        detector.apply_into_with_report(frame, detections)
    }

    pub fn apply_roi_with_report(
        &self,
        detector: &mut ArucoDetector,
        args: ArucoDetectorRoiArgs<'_>,
    ) -> EidosResult<ArucoDetectorOutput> {
        self.ensure_compatible_ref(args.frame.format())?;
        if detector.config() != self.config {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "detector config does not match prepared ArUco detector plan",
            });
        }
        detector.apply_roi_with_report(args)
    }

    pub fn apply_roi_into(
        &self,
        detector: &mut ArucoDetector,
        args: ArucoDetectorRoiArgs<'_>,
        detections: &mut ArucoDetections,
    ) -> EidosResult<()> {
        self.apply_roi_into_with_report(detector, args, detections)
            .map(|_| ())
    }

    pub fn apply_roi_into_with_report(
        &self,
        detector: &mut ArucoDetector,
        args: ArucoDetectorRoiArgs<'_>,
        detections: &mut ArucoDetections,
    ) -> EidosResult<DetectorPipelineReport> {
        self.ensure_compatible_ref(args.frame.format())?;
        if detector.config() != self.config {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "detector config does not match prepared ArUco detector plan",
            });
        }
        detector.apply_roi_into_with_report(args, detections)
    }
}
