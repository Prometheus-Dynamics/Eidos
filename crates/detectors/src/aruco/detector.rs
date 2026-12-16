use super::*;

impl ArucoDetector {
    pub fn new(config: ArucoDetectorConfig) -> Self {
        Self::new_with_dictionary(dictionary(config.dictionary), config)
    }

    /// Constructs an [`ArucoDetector`] using an explicit `'static` dictionary
    /// reference (for example `&eidos_aruco::dictionaries::DICT_APRILTAG_36H11`).
    ///
    /// Unlike [`Self::new`], this avoids referencing the runtime match table in
    /// `eidos_aruco::dictionary`, so bare-metal linkers can dead-strip unused
    /// dictionary tables from `.rodata`.
    pub fn new_with_dictionary(
        dict: &'static eidos_aruco::ArucoDictionary,
        mut config: ArucoDetectorConfig,
    ) -> Self {
        config.dictionary = dict.kind;
        Self {
            config,
            mask_prep: ArucoMaskPrep::new(config.mask),
            quad_finder: CandidateQuadFinder::new(config.quads),
            decoder: QuadDetectionDecoder::new_with_policy(
                dict,
                config.max_correction_bits,
                config.decode,
            ),
            mask: None,
            report: DetectorPipelineReport::default(),
        }
    }

    /// The stage report of the last call, kept in the detector so
    /// [`ArucoDetector::apply_into`] reuses its storage instead of building
    /// a new report per call.
    pub fn last_report(&self) -> &DetectorPipelineReport {
        &self.report
    }

    pub fn config(&self) -> ArucoDetectorConfig {
        self.config
    }

    /// Detects markers in `frame`, a lease from a pool with any metadata
    /// type (`FrameLease<()>` included): the frame's CPU read window is
    /// open for the call and closed when it returns; nothing is copied.
    /// The detection itself is [`ArucoDetector::apply_ref`].
    pub fn apply<M>(&mut self, frame: &FrameLease<M>) -> EidosResult<ArucoDetections> {
        let read = frame.read().ok_or(EidosError::FrameNotReadable {
            residency: frame.memory_kind(),
        })?;
        self.apply_ref(&FrameRef::new(
            frame.entry(),
            read.bytes(),
            frame.memory_kind(),
        ))
    }

    /// [`ArucoDetector::apply`] over a [`FrameRef`]: a frame read through a
    /// window the caller holds open, or an Eidos lease's view.
    pub fn apply_ref(&mut self, frame: &FrameRef<'_>) -> EidosResult<ArucoDetections> {
        let mut detections = ArucoDetections::default();
        self.apply_into_ref(frame, &mut detections)?;
        Ok(detections)
    }

    /// [`ArucoDetector::apply_ref`] dispatching adaptive thresholding and quad
    /// decoding through `exec`.
    pub fn apply_ref_with_executor(
        &mut self,
        frame: &FrameRef<'_>,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<ArucoDetections> {
        let mut detections = ArucoDetections::default();
        self.apply_inner_into(*frame, None, &mut detections, exec)?;
        Ok(detections)
    }

    /// Runs [`Self::apply`] dispatching adaptive thresholding and quad decoding
    /// through `exec`.
    pub fn apply_with_executor<M>(
        &mut self,
        frame: &FrameLease<M>,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<ArucoDetections> {
        let mut detections = ArucoDetections::default();
        self.apply_into_with_executor(frame, &mut detections, exec)?;
        Ok(detections)
    }

    /// [`ArucoDetector::apply`] with the stage report.
    pub fn apply_with_report<M>(
        &mut self,
        frame: &FrameLease<M>,
    ) -> EidosResult<ArucoDetectorOutput> {
        let read = frame.read().ok_or(EidosError::FrameNotReadable {
            residency: frame.memory_kind(),
        })?;
        self.apply_with_report_ref(&FrameRef::new(
            frame.entry(),
            read.bytes(),
            frame.memory_kind(),
        ))
    }

    /// [`ArucoDetector::apply_with_report`] over a [`FrameRef`].
    pub fn apply_with_report_ref(
        &mut self,
        frame: &FrameRef<'_>,
    ) -> EidosResult<ArucoDetectorOutput> {
        let mut detections = ArucoDetections::default();
        self.apply_inner_into(*frame, None, &mut detections, &eidos_core::InlineExecutor)?;
        Ok(ArucoDetectorOutput {
            detections,
            report: self.report.clone(),
        })
    }

    /// Detects markers in `frame` into `detections`, reusing the mask,
    /// quad, decode and report storage held by the detector: once warmed up
    /// on a frame size it makes no heap allocations. The stage report stays
    /// readable through [`ArucoDetector::last_report`]. `frame` is a lease
    /// from a pool with any metadata type, read in place as for
    /// [`ArucoDetector::apply`].
    pub fn apply_into<M>(
        &mut self,
        frame: &FrameLease<M>,
        detections: &mut ArucoDetections,
    ) -> EidosResult<()> {
        let read = frame.read().ok_or(EidosError::FrameNotReadable {
            residency: frame.memory_kind(),
        })?;
        self.apply_into_ref(
            &FrameRef::new(frame.entry(), read.bytes(), frame.memory_kind()),
            detections,
        )
    }

    /// Runs [`Self::apply_into`] dispatching disjoint row bands of adaptive
    /// thresholding and disjoint candidate quad ranges of decoding through
    /// `exec`, matching [`Self::apply_into`] bit-for-bit regardless of worker
    /// count or heterogeneous band weights.
    pub fn apply_into_with_executor<M>(
        &mut self,
        frame: &FrameLease<M>,
        detections: &mut ArucoDetections,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        let read = frame.read().ok_or(EidosError::FrameNotReadable {
            residency: frame.memory_kind(),
        })?;
        self.apply_inner_into(
            FrameRef::new(frame.entry(), read.bytes(), frame.memory_kind()),
            None,
            detections,
            exec,
        )
    }

    /// [`ArucoDetector::apply_into`] over a [`FrameRef`].
    pub fn apply_into_ref(
        &mut self,
        frame: &FrameRef<'_>,
        detections: &mut ArucoDetections,
    ) -> EidosResult<()> {
        self.apply_inner_into(*frame, None, detections, &eidos_core::InlineExecutor)
    }

    /// [`ArucoDetector::apply_into`] returning a copy of the stage report.
    pub fn apply_into_with_report<M>(
        &mut self,
        frame: &FrameLease<M>,
        detections: &mut ArucoDetections,
    ) -> EidosResult<DetectorPipelineReport> {
        let read = frame.read().ok_or(EidosError::FrameNotReadable {
            residency: frame.memory_kind(),
        })?;
        self.apply_into_with_report_ref(
            &FrameRef::new(frame.entry(), read.bytes(), frame.memory_kind()),
            detections,
        )
    }

    /// [`ArucoDetector::apply_into_with_report`] over a [`FrameRef`].
    pub fn apply_into_with_report_ref(
        &mut self,
        frame: &FrameRef<'_>,
        detections: &mut ArucoDetections,
    ) -> EidosResult<DetectorPipelineReport> {
        self.apply_inner_into(*frame, None, detections, &eidos_core::InlineExecutor)?;
        Ok(self.report.clone())
    }

    pub fn apply_roi(&mut self, args: ArucoDetectorRoiArgs<'_>) -> EidosResult<ArucoDetections> {
        let mut detections = ArucoDetections::default();
        self.apply_roi_into(args, &mut detections)?;
        Ok(detections)
    }

    pub fn apply_roi_with_report(
        &mut self,
        args: ArucoDetectorRoiArgs<'_>,
    ) -> EidosResult<ArucoDetectorOutput> {
        validate_detector_roi(args.frame, args.roi)?;
        let mut detections = ArucoDetections::default();
        self.apply_inner_into(
            args.frame,
            Some(args.roi),
            &mut detections,
            &eidos_core::InlineExecutor,
        )?;
        Ok(ArucoDetectorOutput {
            detections,
            report: self.report.clone(),
        })
    }

    pub fn apply_roi_into(
        &mut self,
        args: ArucoDetectorRoiArgs<'_>,
        detections: &mut ArucoDetections,
    ) -> EidosResult<()> {
        validate_detector_roi(args.frame, args.roi)?;
        self.apply_inner_into(
            args.frame,
            Some(args.roi),
            detections,
            &eidos_core::InlineExecutor,
        )
    }

    pub fn apply_roi_into_with_report(
        &mut self,
        args: ArucoDetectorRoiArgs<'_>,
        detections: &mut ArucoDetections,
    ) -> EidosResult<DetectorPipelineReport> {
        validate_detector_roi(args.frame, args.roi)?;
        self.apply_inner_into(
            args.frame,
            Some(args.roi),
            detections,
            &eidos_core::InlineExecutor,
        )?;
        Ok(self.report.clone())
    }

    fn apply_inner_into(
        &mut self,
        frame: FrameRef<'_>,
        candidate_roi: Option<FrameRoi>,
        detections: &mut ArucoDetections,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        let report = &mut self.report;
        report.clear();
        ensure_mask(&mut self.mask, frame)?;
        let mask = self
            .mask
            .as_mut()
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "ArUco detector mask scratch was not allocated",
            })?;

        let timer = StageTimer::start(DetectorStage::Preprocess);
        self.mask_prep.apply_with_executor(
            ArucoMaskPrepArgs {
                src: frame,
                dst: mask,
            },
            exec,
        )?;
        report.push_timing(timer.finish());
        report.push_breakdown(StageBreakdown {
            stage: DetectorStage::Preprocess,
            substage: DetectorSubstage::AdaptiveMeanThreshold,
            input_count: 1,
            output_count: 1,
            reject_count: 0,
        });
        report.push_diagnostic(StageDiagnostic {
            stage: DetectorStage::Preprocess,
            input_count: 1,
            output_count: 1,
            reject_count: 0,
        });

        let timer = StageTimer::start(DetectorStage::CandidateSource);
        let (quads, quad_report) = if let Some(roi) = candidate_roi {
            self.quad_finder
                .apply_roi(CandidateQuadFinderRoiArgs { mask, roi })?
        } else {
            self.quad_finder.apply(CandidateQuadFinderArgs { mask })?
        };
        let quad_count = quads.items.len();
        report.push_timing(timer.finish());
        report.push_breakdown(StageBreakdown {
            stage: DetectorStage::CandidateSource,
            substage: DetectorSubstage::ContourTrace,
            input_count: 1,
            output_count: quad_report.contour_count,
            reject_count: 0,
        });
        report.push_breakdown(StageBreakdown {
            stage: DetectorStage::CandidateSource,
            substage: DetectorSubstage::CandidateFilter,
            input_count: quad_report.contour_count,
            output_count: quad_report.accepted_count,
            reject_count: quad_report.rejected_count,
        });
        report.push_diagnostic(StageDiagnostic {
            stage: DetectorStage::CandidateSource,
            input_count: 1,
            output_count: quad_count,
            reject_count: 0,
        });

        let timer = StageTimer::start(DetectorStage::Decode);
        self.decoder.apply_into_with_executor(
            DecodeQuadsArgs { frame, quads },
            detections,
            exec,
        )?;
        report.push_timing(timer.finish());
        report.push_breakdown(StageBreakdown {
            stage: DetectorStage::Decode,
            substage: DetectorSubstage::BitGridSampling,
            input_count: quad_count,
            output_count: quad_count,
            reject_count: 0,
        });
        report.push_breakdown(StageBreakdown {
            stage: DetectorStage::Decode,
            substage: DetectorSubstage::DictionaryDecode,
            input_count: quad_count,
            output_count: detections.items.len(),
            reject_count: quad_count.saturating_sub(detections.items.len()),
        });
        report.push_diagnostic(StageDiagnostic {
            stage: DetectorStage::Decode,
            input_count: quad_count,
            output_count: detections.items.len(),
            reject_count: quad_count.saturating_sub(detections.items.len()),
        });
        report.push_diagnostic(StageDiagnostic {
            stage: DetectorStage::Output,
            input_count: detections.items.len(),
            output_count: detections.items.len(),
            reject_count: 0,
        });

        Ok(())
    }
}

fn validate_detector_roi(frame: FrameRef<'_>, roi: FrameRoi) -> EidosResult<()> {
    eidos_frame::roi_view_ref(frame, roi).map(|_| ())
}

fn ensure_mask(mask: &mut Option<MaskFrame>, frame: FrameRef<'_>) -> EidosResult<()> {
    let descriptor = frame.descriptor();
    let needs_alloc = mask.as_ref().is_none_or(|mask| {
        let mask_descriptor = mask.as_frame().descriptor();
        mask_descriptor.width != descriptor.width || mask_descriptor.height != descriptor.height
    });
    if needs_alloc {
        let format = MediaFormat::new(
            FourCc::R8,
            frame.format().resolution,
            ColorSpace::Unknown,
            ColorRange::Unknown,
        );
        *mask = Some(MaskFrame::from_frame_unchecked(allocate_host_frame(
            format,
            frame.timestamp_ns(),
            None,
            None,
        )?));
    }
    Ok(())
}
