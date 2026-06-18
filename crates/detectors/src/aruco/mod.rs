use crate::{
    DetectorPipelineReport, DetectorStage, DetectorSubstage, EidosResult, StageBreakdown,
    StageDiagnostic, StageTimer,
};
use eidos_aruco::{
    ArucoDetections, ArucoDictionaryKind, ArucoQuad, ArucoQuads, DecodeQuadsArgs,
    QuadDetectionDecoder, dictionary,
};
use eidos_contour::{
    ContourApproximationMode, ContourFinder, ContourFinderArgs, ContourFinderConfig,
    ContourFinderRoiArgs, ContourOutputFilterConfig, ContourQuadExtractionConfig,
    ContourQuadExtractor, ContourTraceAlgorithm, DouglasPeuckerConfig, DouglasPeuckerEpsilonPolicy,
    PointF, PointI,
};
use eidos_core::{
    ColorSpace, CvInstrumentedOp, CvMetricsLevel, CvOperationMetrics, EidosError, FourCc,
    FrameLease, MaskFrame, MediaFormat,
};
use eidos_frame::FrameRoi;
use eidos_mask::{
    AdaptiveMeanThreshold, AdaptiveMeanThresholdDiagnostics, AdaptiveThresholdConfig,
    CompactRunImage, ThresholdArgs, ThresholdPolarity,
};
use std::time::Duration;

pub mod fastedge;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArucoDetectorConfig {
    pub dictionary: ArucoDictionaryKind,
    pub max_correction_bits: u8,
    pub mask: ArucoMaskPrepConfig,
    pub quads: CandidateQuadFinderConfig,
}

impl Default for ArucoDetectorConfig {
    fn default() -> Self {
        Self {
            dictionary: ArucoDictionaryKind::Aruco4x4_50,
            max_correction_bits: dictionary(ArucoDictionaryKind::Aruco4x4_50).max_correction_bits,
            mask: ArucoMaskPrepConfig::default(),
            quads: CandidateQuadFinderConfig::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArucoMaskPrepConfig {
    pub adaptive: AdaptiveThresholdConfig,
    pub invert: bool,
}

impl Default for ArucoMaskPrepConfig {
    fn default() -> Self {
        Self {
            adaptive: AdaptiveThresholdConfig {
                radius: 3,
                offset: 7,
            },
            invert: true,
        }
    }
}

pub struct ArucoMaskPrepArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut MaskFrame,
}

pub struct ArucoMaskPrep {
    threshold: AdaptiveMeanThreshold,
    invert: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CandidateQuadFinderConfig {
    pub min_width: u32,
    pub min_height: u32,
    pub min_points: usize,
    pub contour_algorithm: ContourTraceAlgorithm,
    pub douglas_peucker_fraction_x1000: u32,
    pub douglas_peucker_min_x100: u32,
    pub preserve_contour_points: bool,
}

impl Default for CandidateQuadFinderConfig {
    fn default() -> Self {
        Self {
            min_width: 4,
            min_height: 4,
            min_points: 4,
            contour_algorithm: ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing,
            douglas_peucker_fraction_x1000: 50,
            douglas_peucker_min_x100: 100,
            preserve_contour_points: false,
        }
    }
}

pub struct CandidateQuadFinder {
    contours: ContourFinder,
    extractor: ContourQuadExtractor,
    quads: ArucoQuads,
    last_report: CandidateQuadFinderReport,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CandidateQuadTiming {
    pub quads_added: usize,
    pub contours: usize,
    pub borders_followed: u64,
    pub border_pixels_visited: u64,
    pub points_emitted: u64,
    pub contour_ns: u128,
    pub label_setup_ns: u128,
    pub raster_follow_ns: u128,
    pub extract_ns: u128,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CandidateQuadFinderReport {
    pub contour_count: usize,
    pub contour_point_count: usize,
    pub accepted_count: usize,
    pub rejected_count: usize,
    pub below_min_points_count: usize,
    pub below_min_bounds_count: usize,
    pub approximation_not_four_count: usize,
    pub non_convex_count: usize,
    pub degenerate_area_count: usize,
    pub contour_elapsed: Duration,
    pub contour_background_elapsed: Duration,
    pub contour_background_clear_elapsed: Duration,
    pub contour_background_scan_elapsed: Duration,
    pub contour_label_setup_elapsed: Duration,
    pub contour_raster_follow_elapsed: Duration,
    pub filter_elapsed: Duration,
}

pub struct CandidateQuadFinderArgs<'a> {
    pub mask: &'a MaskFrame,
}

pub struct CandidateQuadFinderRoiArgs<'a> {
    pub mask: &'a MaskFrame,
    pub roi: FrameRoi,
}

pub struct CandidateQuadFinderCompactRunBandsRoiArgs<'a, I>
where
    I: IntoIterator<Item = (usize, &'a CompactRunImage)>,
{
    pub frame_width: usize,
    pub frame_height: usize,
    pub bands: I,
    pub roi: FrameRoi,
}

pub struct ArucoDetector {
    config: ArucoDetectorConfig,
    mask_prep: ArucoMaskPrep,
    quad_finder: CandidateQuadFinder,
    decoder: QuadDetectionDecoder,
    mask: Option<MaskFrame>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PreparedArucoDetectorPlan {
    config: ArucoDetectorConfig,
    width: u32,
    height: u32,
    marker_size: u8,
    max_correction_bits: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ArucoDetectorOutput {
    pub detections: ArucoDetections,
    pub report: DetectorPipelineReport,
}

pub struct ArucoDetectorRoiArgs<'a> {
    pub frame: &'a FrameLease,
    pub roi: FrameRoi,
}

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

    pub fn ensure_compatible(&self, frame: &FrameLease) -> EidosResult<()> {
        let descriptor = frame.descriptor();
        if descriptor.width != self.width || descriptor.height != self.height {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "frame dimensions do not match prepared ArUco detector plan",
            });
        }
        Ok(())
    }

    pub fn apply_with_report(
        &self,
        detector: &mut ArucoDetector,
        frame: &FrameLease,
    ) -> EidosResult<ArucoDetectorOutput> {
        self.ensure_compatible(frame)?;
        if detector.config() != self.config {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "detector config does not match prepared ArUco detector plan",
            });
        }
        detector.apply_with_report(frame)
    }

    pub fn apply_into(
        &self,
        detector: &mut ArucoDetector,
        frame: &FrameLease,
        detections: &mut ArucoDetections,
    ) -> EidosResult<()> {
        self.apply_into_with_report(detector, frame, detections)
            .map(|_| ())
    }

    pub fn apply_into_with_report(
        &self,
        detector: &mut ArucoDetector,
        frame: &FrameLease,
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
        self.ensure_compatible(args.frame)?;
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
        self.ensure_compatible(args.frame)?;
        if detector.config() != self.config {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "detector config does not match prepared ArUco detector plan",
            });
        }
        detector.apply_roi_into_with_report(args, detections)
    }
}

impl ArucoDetector {
    pub fn new(config: ArucoDetectorConfig) -> Self {
        let dictionary = dictionary(config.dictionary);
        Self {
            config,
            mask_prep: ArucoMaskPrep::new(config.mask),
            quad_finder: CandidateQuadFinder::new(config.quads),
            decoder: QuadDetectionDecoder::new(dictionary, config.max_correction_bits),
            mask: None,
        }
    }

    pub fn config(&self) -> ArucoDetectorConfig {
        self.config
    }

    pub fn apply(&mut self, frame: &FrameLease) -> EidosResult<ArucoDetections> {
        let mut detections = ArucoDetections::default();
        self.apply_into(frame, &mut detections)?;
        Ok(detections)
    }

    pub fn apply_with_report(&mut self, frame: &FrameLease) -> EidosResult<ArucoDetectorOutput> {
        let mut detections = ArucoDetections::default();
        let report = self.apply_inner_into(frame, None, &mut detections)?;
        Ok(ArucoDetectorOutput { detections, report })
    }

    pub fn apply_into(
        &mut self,
        frame: &FrameLease,
        detections: &mut ArucoDetections,
    ) -> EidosResult<()> {
        self.apply_inner_into(frame, None, detections).map(|_| ())
    }

    pub fn apply_into_with_report(
        &mut self,
        frame: &FrameLease,
        detections: &mut ArucoDetections,
    ) -> EidosResult<DetectorPipelineReport> {
        self.apply_inner_into(frame, None, detections)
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
        let report = self.apply_inner_into(args.frame, Some(args.roi), &mut detections)?;
        Ok(ArucoDetectorOutput { detections, report })
    }

    pub fn apply_roi_into(
        &mut self,
        args: ArucoDetectorRoiArgs<'_>,
        detections: &mut ArucoDetections,
    ) -> EidosResult<()> {
        validate_detector_roi(args.frame, args.roi)?;
        self.apply_inner_into(args.frame, Some(args.roi), detections)
            .map(|_| ())
    }

    pub fn apply_roi_into_with_report(
        &mut self,
        args: ArucoDetectorRoiArgs<'_>,
        detections: &mut ArucoDetections,
    ) -> EidosResult<DetectorPipelineReport> {
        validate_detector_roi(args.frame, args.roi)?;
        self.apply_inner_into(args.frame, Some(args.roi), detections)
    }

    fn apply_inner_into(
        &mut self,
        frame: &FrameLease,
        candidate_roi: Option<FrameRoi>,
        detections: &mut ArucoDetections,
    ) -> EidosResult<DetectorPipelineReport> {
        let mut report = DetectorPipelineReport::default();
        ensure_mask(&mut self.mask, frame)?;
        let mask = self
            .mask
            .as_mut()
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "ArUco detector mask scratch was not allocated",
            })?;

        let timer = StageTimer::start(DetectorStage::Preprocess);
        self.mask_prep.apply(ArucoMaskPrepArgs {
            src: frame,
            dst: mask,
        })?;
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
        self.decoder.apply_into(
            DecodeQuadsArgs {
                frame,
                quads: &quads,
            },
            detections,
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

        Ok(report)
    }
}

fn validate_detector_roi(frame: &FrameLease, roi: FrameRoi) -> EidosResult<()> {
    eidos_frame::roi_view(frame, roi).map(|_| ())
}

fn ensure_mask(mask: &mut Option<MaskFrame>, frame: &FrameLease) -> EidosResult<()> {
    let descriptor = frame.descriptor();
    let needs_alloc = mask.as_ref().is_none_or(|mask| {
        let mask_descriptor = mask.as_frame().descriptor();
        mask_descriptor.width != descriptor.width || mask_descriptor.height != descriptor.height
    });
    if needs_alloc {
        let format = MediaFormat::new(
            FourCc::R8,
            frame.meta().format.resolution,
            ColorSpace::Unknown,
        );
        *mask = Some(MaskFrame::from_frame_unchecked(
            FrameLease::allocate_host_owned(format, frame.meta().timestamp)?,
        ));
    }
    Ok(())
}

impl ArucoMaskPrep {
    pub fn new(config: ArucoMaskPrepConfig) -> Self {
        Self {
            threshold: AdaptiveMeanThreshold::new(config.adaptive),
            invert: config.invert,
        }
    }

    pub fn apply(&mut self, args: ArucoMaskPrepArgs<'_>) -> EidosResult<()> {
        if self.invert {
            self.threshold.apply_with_polarity(
                ThresholdArgs {
                    src: args.src,
                    dst: args.dst,
                },
                ThresholdPolarity::BinaryInv,
            )?;
        } else {
            self.threshold.apply(ThresholdArgs {
                src: args.src,
                dst: args.dst,
            })?;
        }
        Ok(())
    }

    pub fn apply_row_range(
        &mut self,
        args: ArucoMaskPrepArgs<'_>,
        row_start: usize,
        row_end: usize,
    ) -> EidosResult<()> {
        let polarity = if self.invert {
            ThresholdPolarity::BinaryInv
        } else {
            ThresholdPolarity::Binary
        };
        self.threshold.apply_row_range_with_polarity(
            ThresholdArgs {
                src: args.src,
                dst: args.dst,
            },
            row_start,
            row_end,
            polarity,
        )
    }

    pub fn diagnostics(&self) -> AdaptiveMeanThresholdDiagnostics {
        self.threshold.diagnostics()
    }
}

impl CandidateQuadFinder {
    pub fn new(config: CandidateQuadFinderConfig) -> Self {
        Self::new_with_external_only(config, true)
    }

    pub fn new_with_external_only(config: CandidateQuadFinderConfig, external_only: bool) -> Self {
        Self {
            contours: ContourFinder::new(ContourFinderConfig {
                external_only,
                algorithm: config.contour_algorithm,
                approximation: contour_approximation_for_candidate_source(
                    config.contour_algorithm,
                    config.preserve_contour_points,
                ),
                output_filter: Some(ContourOutputFilterConfig {
                    min_width: config.min_width,
                    min_height: config.min_height,
                    min_points: config.min_points,
                }),
                ..ContourFinderConfig::default()
            }),
            extractor: ContourQuadExtractor::new(ContourQuadExtractionConfig {
                min_width: config.min_width,
                min_height: config.min_height,
                min_points: config.min_points,
                douglas_peucker: (config.douglas_peucker_fraction_x1000 > 0).then_some(
                    DouglasPeuckerConfig {
                        epsilon: 0.0,
                        closed: true,
                        epsilon_policy: DouglasPeuckerEpsilonPolicy::PerimeterFraction {
                            fraction: config.douglas_peucker_fraction_x1000 as f32 / 1000.0,
                            min: config.douglas_peucker_min_x100 as f32 / 100.0,
                        },
                    },
                ),
            }),
            quads: ArucoQuads::default(),
            last_report: CandidateQuadFinderReport::default(),
        }
    }

    pub fn apply(
        &mut self,
        args: CandidateQuadFinderArgs<'_>,
    ) -> EidosResult<(&ArucoQuads, CandidateQuadFinderReport)> {
        let contour_start = std::time::Instant::now();
        let contour_output = self
            .contours
            .apply_with_metrics(ContourFinderArgs { mask: args.mask })?;
        let contour_elapsed = contour_start.elapsed();
        let contour_stage_timings = contour_stage_timings(&contour_output.metrics);
        apply_candidate_contours(
            &mut self.extractor,
            &mut self.quads,
            &mut self.last_report,
            contour_output.contours,
            contour_output.measurements,
            contour_elapsed,
            contour_stage_timings,
        )
    }

    pub fn apply_roi(
        &mut self,
        args: CandidateQuadFinderRoiArgs<'_>,
    ) -> EidosResult<(&ArucoQuads, CandidateQuadFinderReport)> {
        let contour_start = std::time::Instant::now();
        let contour_output = self.contours.apply_roi_with_metrics(ContourFinderRoiArgs {
            mask: args.mask,
            roi: args.roi,
        })?;
        let contour_elapsed = contour_start.elapsed();
        let contour_stage_timings = contour_stage_timings(&contour_output.metrics);
        apply_candidate_contours(
            &mut self.extractor,
            &mut self.quads,
            &mut self.last_report,
            contour_output.contours,
            contour_output.measurements,
            contour_elapsed,
            contour_stage_timings,
        )
    }

    pub fn apply_roi_quads_only(
        &mut self,
        args: CandidateQuadFinderRoiArgs<'_>,
    ) -> EidosResult<&ArucoQuads> {
        let (contours, measurements) =
            self.contours
                .apply_roi_with_measurements(ContourFinderRoiArgs {
                    mask: args.mask,
                    roi: args.roi,
                })?;
        let (candidates, _) = self
            .extractor
            .apply_with_measurements(contours, measurements)?;
        self.quads.items.clear();
        for candidate in &candidates.items {
            self.quads
                .items
                .push(aruco_quad_from_points(candidate.quad.corners));
        }
        Ok(&self.quads)
    }

    pub fn apply_roi_quads_into(
        &mut self,
        args: CandidateQuadFinderRoiArgs<'_>,
        dst: &mut ArucoQuads,
    ) -> EidosResult<usize> {
        let (contours, measurements) =
            self.contours
                .apply_roi_with_measurements(ContourFinderRoiArgs {
                    mask: args.mask,
                    roi: args.roi,
                })?;
        let (candidates, _) = self
            .extractor
            .apply_with_measurements(contours, measurements)?;
        let start_len = dst.items.len();
        dst.items.reserve(candidates.items.len());
        for candidate in &candidates.items {
            dst.items
                .push(aruco_quad_from_points(candidate.quad.corners));
        }
        Ok(dst.items.len().saturating_sub(start_len))
    }

    pub fn apply_contiguous_roi_quads_into(
        &mut self,
        rows_data: &[u8],
        stride: usize,
        width: usize,
        height: usize,
        roi_offset: PointI,
        dst: &mut ArucoQuads,
    ) -> EidosResult<usize> {
        let (contours, measurements) = self
            .contours
            .apply_contiguous_rows_with_offset(rows_data, stride, width, height, roi_offset)?;
        let (candidates, _) = self
            .extractor
            .apply_with_measurements(contours, measurements)?;
        let start_len = dst.items.len();
        dst.items.reserve(candidates.items.len());
        for candidate in &candidates.items {
            dst.items
                .push(aruco_quad_from_points(candidate.quad.corners));
        }
        Ok(dst.items.len().saturating_sub(start_len))
    }

    pub fn apply_contiguous_roi_quads_into_no_metrics(
        &mut self,
        rows_data: &[u8],
        stride: usize,
        width: usize,
        height: usize,
        roi_offset: PointI,
        dst: &mut ArucoQuads,
    ) -> EidosResult<usize> {
        let (contours, measurements) = self.contours.apply_contiguous_rows_with_offset_no_metrics(
            rows_data, stride, width, height, roi_offset,
        )?;
        let start_len = dst.items.len();
        dst.items.reserve(contours.items.len());
        self.extractor.for_each_with_measurements_no_report(
            contours,
            measurements,
            |candidate| {
                dst.items
                    .push(aruco_quad_from_points(candidate.quad.corners));
            },
        )?;
        Ok(dst.items.len().saturating_sub(start_len))
    }

    pub fn apply_contiguous_roi_quads_into_no_metrics_timed(
        &mut self,
        rows_data: &[u8],
        stride: usize,
        width: usize,
        height: usize,
        roi_offset: PointI,
        dst: &mut ArucoQuads,
    ) -> EidosResult<CandidateQuadTiming> {
        let contour_start = std::time::Instant::now();
        let contour_output = self
            .contours
            .apply_contiguous_rows_with_offset_metrics_output(
                rows_data, stride, width, height, roi_offset,
            )?;
        let contour_ns = contour_start.elapsed().as_nanos();
        let contour_stage_timings = contour_stage_timings(&contour_output.metrics);
        let contour_count = contour_output.contours.items.len();
        let extract_start = std::time::Instant::now();
        let candidates = self.extractor.apply_with_measurements_no_report(
            contour_output.contours,
            contour_output.measurements,
        )?;
        let extract_ns = extract_start.elapsed().as_nanos();
        let start_len = dst.items.len();
        dst.items.reserve(candidates.items.len());
        for candidate in &candidates.items {
            dst.items
                .push(aruco_quad_from_points(candidate.quad.corners));
        }
        Ok(CandidateQuadTiming {
            quads_added: dst.items.len().saturating_sub(start_len),
            contours: contour_count,
            borders_followed: contour_output.metrics.counters.borders_followed,
            border_pixels_visited: contour_output.metrics.counters.border_pixels_visited,
            points_emitted: contour_output.metrics.counters.points_emitted,
            contour_ns,
            label_setup_ns: contour_stage_timings.label_setup_elapsed.as_nanos(),
            raster_follow_ns: contour_stage_timings.raster_follow_elapsed.as_nanos(),
            extract_ns,
        })
    }

    pub fn apply_compact_run_bands_roi_quads_into_no_metrics<'a, I>(
        &mut self,
        args: CandidateQuadFinderCompactRunBandsRoiArgs<'a, I>,
        dst: &mut ArucoQuads,
    ) -> EidosResult<usize>
    where
        I: Clone + IntoIterator<Item = (usize, &'a CompactRunImage)>,
    {
        let (contours, measurements) = self
            .contours
            .apply_compact_run_bands_roi_with_offset_no_metrics(
                args.frame_width,
                args.frame_height,
                args.bands,
                args.roi,
            )?;
        let start_len = dst.items.len();
        dst.items.reserve(contours.items.len());
        self.extractor.for_each_with_measurements_no_report(
            contours,
            measurements,
            |candidate| {
                dst.items
                    .push(aruco_quad_from_points(candidate.quad.corners));
            },
        )?;
        Ok(dst.items.len().saturating_sub(start_len))
    }

    pub fn apply_compact_run_bands_roi_indexed_quads_into_no_metrics<'a, I>(
        &mut self,
        args: CandidateQuadFinderCompactRunBandsRoiArgs<'a, I>,
        roi_index: usize,
        dst: &mut Vec<(usize, ArucoQuad)>,
    ) -> EidosResult<usize>
    where
        I: Clone + IntoIterator<Item = (usize, &'a CompactRunImage)>,
    {
        let (contours, measurements) = self
            .contours
            .apply_compact_run_bands_roi_with_offset_no_metrics(
                args.frame_width,
                args.frame_height,
                args.bands,
                args.roi,
            )?;
        let start_len = dst.len();
        dst.reserve(contours.items.len());
        self.extractor.for_each_with_measurements_no_report(
            contours,
            measurements,
            |candidate| {
                dst.push((roi_index, aruco_quad_from_points(candidate.quad.corners)));
            },
        )?;
        Ok(dst.len().saturating_sub(start_len))
    }

    pub fn apply_compact_run_bands_roi_indexed_quads_i16_into_no_metrics<'a, I>(
        &mut self,
        args: CandidateQuadFinderCompactRunBandsRoiArgs<'a, I>,
        roi_index: usize,
        dst: &mut Vec<(usize, ArucoQuad)>,
    ) -> EidosResult<usize>
    where
        I: IntoIterator<Item = (usize, &'a CompactRunImage)>,
    {
        let (contours, measurements) = self
            .contours
            .apply_compact_run_bands_roi_with_offset_i16_no_metrics(
                args.frame_width,
                args.frame_height,
                args.bands,
                args.roi,
            )?;
        let start_len = dst.len();
        dst.reserve(contours.items.len());
        self.extractor.for_each_with_measurements_no_report(
            contours,
            measurements,
            |candidate| {
                dst.push((roi_index, aruco_quad_from_points(candidate.quad.corners)));
            },
        )?;
        Ok(dst.len().saturating_sub(start_len))
    }

    pub fn apply_compact_run_bands_roi_indexed_quads_into_no_metrics_timed<'a, I>(
        &mut self,
        args: CandidateQuadFinderCompactRunBandsRoiArgs<'a, I>,
        roi_index: usize,
        dst: &mut Vec<(usize, ArucoQuad)>,
    ) -> EidosResult<CandidateQuadTiming>
    where
        I: Clone + IntoIterator<Item = (usize, &'a CompactRunImage)>,
    {
        let contour_start = std::time::Instant::now();
        let (contour_count, points_emitted, extract_ns, quads_added) = {
            let (contours, measurements) = self
                .contours
                .apply_compact_run_bands_roi_with_offset_no_metrics(
                    args.frame_width,
                    args.frame_height,
                    args.bands,
                    args.roi,
                )?;
            let contour_count = contours.items.len();
            let points_emitted = contours
                .items
                .iter()
                .map(|contour| contour.points.len() as u64)
                .sum();
            let extract_start = std::time::Instant::now();
            let start_len = dst.len();
            dst.reserve(contours.items.len());
            self.extractor.for_each_with_measurements_no_report(
                contours,
                measurements,
                |candidate| {
                    dst.push((roi_index, aruco_quad_from_points(candidate.quad.corners)));
                },
            )?;
            (
                contour_count,
                points_emitted,
                extract_start.elapsed().as_nanos(),
                dst.len().saturating_sub(start_len),
            )
        };
        let contour_ns = contour_start
            .elapsed()
            .as_nanos()
            .saturating_sub(extract_ns);
        let border_pixels_visited = self.contours.border_pixels_visited();
        let borders_followed = self.contours.borders_followed();
        Ok(CandidateQuadTiming {
            quads_added,
            contours: contour_count,
            borders_followed,
            border_pixels_visited,
            points_emitted,
            contour_ns,
            label_setup_ns: 0,
            raster_follow_ns: 0,
            extract_ns,
        })
    }

    pub fn apply_compact_run_bands_roi_quads_i16_into_no_metrics<'a, I>(
        &mut self,
        args: CandidateQuadFinderCompactRunBandsRoiArgs<'a, I>,
        dst: &mut ArucoQuads,
    ) -> EidosResult<usize>
    where
        I: IntoIterator<Item = (usize, &'a CompactRunImage)>,
    {
        let (contours, measurements) = self
            .contours
            .apply_compact_run_bands_roi_with_offset_i16_no_metrics(
                args.frame_width,
                args.frame_height,
                args.bands,
                args.roi,
            )?;
        let start_len = dst.items.len();
        dst.items.reserve(contours.items.len());
        self.extractor.for_each_with_measurements_no_report(
            contours,
            measurements,
            |candidate| {
                dst.items
                    .push(aruco_quad_from_points(candidate.quad.corners));
            },
        )?;
        Ok(dst.items.len().saturating_sub(start_len))
    }

    pub fn apply_roi_quads_into_with_report(
        &mut self,
        args: CandidateQuadFinderRoiArgs<'_>,
        dst: &mut ArucoQuads,
    ) -> EidosResult<(usize, CandidateQuadFinderReport)> {
        let contour_start = std::time::Instant::now();
        let contour_output = self.contours.apply_roi_with_metrics(ContourFinderRoiArgs {
            mask: args.mask,
            roi: args.roi,
        })?;
        let contour_elapsed = contour_start.elapsed();
        let contour_stage_timings = contour_stage_timings(&contour_output.metrics);
        let filter_start = std::time::Instant::now();
        let (candidates, extraction_report) = self
            .extractor
            .apply_with_measurements(contour_output.contours, contour_output.measurements)?;
        let start_len = dst.items.len();
        dst.items.reserve(candidates.items.len());
        for candidate in &candidates.items {
            dst.items
                .push(aruco_quad_from_points(candidate.quad.corners));
        }
        let filter_elapsed = filter_start.elapsed();
        self.last_report = CandidateQuadFinderReport {
            contour_count: extraction_report.contour_count,
            contour_point_count: extraction_report.contour_point_count,
            accepted_count: extraction_report.accepted_count,
            rejected_count: extraction_report.rejected_count,
            below_min_points_count: extraction_report.below_min_points_count,
            below_min_bounds_count: extraction_report.below_min_bounds_count,
            approximation_not_four_count: extraction_report.approximation_not_four_count,
            non_convex_count: extraction_report.non_convex_count,
            degenerate_area_count: extraction_report.degenerate_area_count,
            contour_elapsed,
            contour_background_elapsed: contour_stage_timings.background_elapsed,
            contour_background_clear_elapsed: contour_stage_timings.background_clear_elapsed,
            contour_background_scan_elapsed: contour_stage_timings.background_scan_elapsed,
            contour_label_setup_elapsed: contour_stage_timings.label_setup_elapsed,
            contour_raster_follow_elapsed: contour_stage_timings.raster_follow_elapsed,
            filter_elapsed,
        };
        Ok((dst.items.len().saturating_sub(start_len), self.last_report))
    }

    pub fn set_contour_metrics_level(&mut self, level: CvMetricsLevel) {
        self.contours.set_metrics_level(level);
    }
}

fn contour_approximation_for_candidate_source(
    _algorithm: ContourTraceAlgorithm,
    preserve_contour_points: bool,
) -> ContourApproximationMode {
    if preserve_contour_points {
        return ContourApproximationMode::None;
    }
    ContourApproximationMode::ChainApproxSimple
}

fn apply_candidate_contours<'a>(
    extractor: &mut ContourQuadExtractor,
    quads: &'a mut ArucoQuads,
    last_report: &mut CandidateQuadFinderReport,
    contours: &eidos_contour::Contours,
    measurements: &eidos_contour::ContourMeasurements,
    contour_elapsed: Duration,
    contour_stage_timings: ContourStageTimings,
) -> EidosResult<(&'a ArucoQuads, CandidateQuadFinderReport)> {
    let filter_start = std::time::Instant::now();
    let (candidates, extraction_report) =
        extractor.apply_with_measurements(contours, measurements)?;
    quads.items.clear();
    *last_report = CandidateQuadFinderReport {
        contour_count: extraction_report.contour_count,
        contour_point_count: extraction_report.contour_point_count,
        accepted_count: extraction_report.accepted_count,
        rejected_count: extraction_report.rejected_count,
        below_min_points_count: extraction_report.below_min_points_count,
        below_min_bounds_count: extraction_report.below_min_bounds_count,
        approximation_not_four_count: extraction_report.approximation_not_four_count,
        non_convex_count: extraction_report.non_convex_count,
        degenerate_area_count: extraction_report.degenerate_area_count,
        contour_elapsed,
        contour_background_elapsed: contour_stage_timings.background_elapsed,
        contour_background_clear_elapsed: contour_stage_timings.background_clear_elapsed,
        contour_background_scan_elapsed: contour_stage_timings.background_scan_elapsed,
        contour_label_setup_elapsed: contour_stage_timings.label_setup_elapsed,
        contour_raster_follow_elapsed: contour_stage_timings.raster_follow_elapsed,
        filter_elapsed: Duration::ZERO,
    };
    for candidate in &candidates.items {
        quads
            .items
            .push(aruco_quad_from_points(candidate.quad.corners));
    }
    last_report.filter_elapsed = filter_start.elapsed();
    Ok((quads, *last_report))
}

#[derive(Clone, Copy, Debug, Default)]
struct ContourStageTimings {
    background_elapsed: Duration,
    background_clear_elapsed: Duration,
    background_scan_elapsed: Duration,
    label_setup_elapsed: Duration,
    raster_follow_elapsed: Duration,
}

fn contour_stage_timings(metrics: &CvOperationMetrics) -> ContourStageTimings {
    let mut timings = ContourStageTimings::default();
    for timing in &metrics.stage_timings {
        let elapsed = Duration::from_nanos(timing.elapsed_ns.min(u64::MAX as u128) as u64);
        match timing.stage_id {
            1 => {
                timings.background_elapsed = timings.background_elapsed.saturating_add(elapsed);
            }
            2 => {
                timings.label_setup_elapsed = timings.label_setup_elapsed.saturating_add(elapsed);
            }
            3 => {
                timings.raster_follow_elapsed =
                    timings.raster_follow_elapsed.saturating_add(elapsed);
            }
            4 => {
                timings.background_clear_elapsed =
                    timings.background_clear_elapsed.saturating_add(elapsed);
            }
            5 => {
                timings.background_scan_elapsed =
                    timings.background_scan_elapsed.saturating_add(elapsed);
            }
            _ => {}
        }
    }
    timings
}

fn aruco_quad_from_points(points: [PointF; 4]) -> ArucoQuad {
    ArucoQuad {
        corners: points.map(|point| PointI {
            x: point.x.round() as i32,
            y: point.y.round() as i32,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eidos_aruco::ArucoDetection2d;
    use eidos_test_fixtures::{FixturePattern, FixtureSize, FrameFixture};

    #[test]
    fn mask_prep_writes_to_caller_provided_mask() {
        let frame = FrameFixture::new(FixtureSize {
            width: 3,
            height: 3,
        })
        .pattern(FixturePattern::Checkerboard {
            tile: 1,
            low: 0,
            high: 255,
        })
        .build()
        .expect("frame");
        let mut mask = FrameFixture::new(FixtureSize {
            width: 3,
            height: 3,
        })
        .stride_padding(1)
        .build_mask()
        .expect("mask");

        ArucoMaskPrep::new(ArucoMaskPrepConfig {
            adaptive: AdaptiveThresholdConfig {
                radius: 0,
                offset: 0,
            },
            invert: false,
        })
        .apply(ArucoMaskPrepArgs {
            src: &frame,
            dst: &mut mask,
        })
        .expect("prep");

        let plane = mask.as_frame().planes().pop().expect("mask plane");
        assert_eq!(&plane.data()[0..3], &[255, 255, 255]);
        assert_eq!(&plane.data()[3..4], &[0xA5]);
    }

    #[test]
    fn candidate_quad_finder_uses_contour_quad_or_bounds() {
        let mut mask = FrameFixture::new(FixtureSize {
            width: 8,
            height: 6,
        })
        .stride_padding(2)
        .build_mask()
        .expect("mask");
        mask.as_frame_mut()
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|y, mut row| {
                if (1..=4).contains(&y) {
                    row.data()[2..=5].fill(255);
                }
            });

        let mut finder = CandidateQuadFinder::new(CandidateQuadFinderConfig {
            min_width: 4,
            min_height: 4,
            min_points: 4,
            contour_algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
        });
        let (quads, report) = finder
            .apply(CandidateQuadFinderArgs { mask: &mask })
            .expect("quads");
        let quads = quads.clone();

        assert_eq!(report.contour_count, 1);
        assert_eq!(report.accepted_count, 1);
        assert_eq!(report.rejected_count, 0);
        assert_eq!(
            quads.items,
            vec![ArucoQuad {
                corners: [
                    PointI { x: 2, y: 1 },
                    PointI { x: 5, y: 1 },
                    PointI { x: 5, y: 4 },
                    PointI { x: 2, y: 4 },
                ],
            }]
        );
    }

    #[test]
    fn candidate_quad_finder_limits_scan_to_roi_and_offsets_quads() {
        let mut mask = FrameFixture::new(FixtureSize {
            width: 10,
            height: 8,
        })
        .stride_padding(2)
        .build_mask()
        .expect("mask");
        mask.as_frame_mut()
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|y, mut row| {
                if (2..=5).contains(&y) {
                    row.data()[3..=6].fill(255);
                }
                if (1..=4).contains(&y) {
                    row.data()[0..=3].fill(255);
                }
            });

        let mut finder = CandidateQuadFinder::new(CandidateQuadFinderConfig {
            min_width: 4,
            min_height: 4,
            min_points: 4,
            contour_algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
        });
        let (quads, report) = finder
            .apply_roi(CandidateQuadFinderRoiArgs {
                mask: &mask,
                roi: FrameRoi {
                    x: 3,
                    y: 2,
                    width: 4,
                    height: 4,
                },
            })
            .expect("roi quads");
        let quads = quads.clone();

        assert_eq!(report.contour_count, 1);
        assert_eq!(report.accepted_count, 1);
        assert_eq!(report.rejected_count, 0);
        assert_eq!(
            quads.items,
            vec![ArucoQuad {
                corners: [
                    PointI { x: 3, y: 2 },
                    PointI { x: 6, y: 2 },
                    PointI { x: 6, y: 5 },
                    PointI { x: 3, y: 5 },
                ],
            }]
        );
    }

    #[test]
    fn full_detector_runs_pipeline() {
        let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
        let frame = bordered_marker_frame(22, 0);

        let output = ArucoDetector::new(ArucoDetectorConfig {
            dictionary: ArucoDictionaryKind::Aruco4x4_50,
            max_correction_bits: dict.max_correction_bits,
            mask: ArucoMaskPrepConfig {
                adaptive: AdaptiveThresholdConfig {
                    radius: 1,
                    offset: 0,
                },
                invert: true,
            },
            quads: CandidateQuadFinderConfig {
                min_width: 6,
                min_height: 6,
                min_points: 4,
                contour_algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
            },
        })
        .apply_with_report(&frame)
        .expect("detect");

        let detections = output.detections;
        assert_eq!(detections.items.len(), 1);
        assert_eq!(detections.items[0].id, 22);
        assert_eq!(
            output
                .report
                .stage(DetectorStage::CandidateSource)
                .expect("candidate diagnostic")
                .output_count,
            1
        );
        assert_eq!(
            output
                .report
                .stage(DetectorStage::Decode)
                .expect("decode diagnostic")
                .output_count,
            1
        );
        assert_eq!(
            output
                .report
                .stage(DetectorStage::Output)
                .expect("output diagnostic")
                .output_count,
            1
        );
        assert_eq!(output.report.timings.len(), 3);
        assert_eq!(
            output
                .report
                .substage(DetectorSubstage::AdaptiveMeanThreshold)
                .expect("threshold breakdown")
                .output_count,
            1
        );
        assert_eq!(
            output
                .report
                .substage(DetectorSubstage::ContourTrace)
                .expect("contour breakdown")
                .output_count,
            1
        );
        assert_eq!(
            output
                .report
                .substage(DetectorSubstage::CandidateFilter)
                .expect("candidate filter breakdown")
                .output_count,
            1
        );
        assert_eq!(
            output
                .report
                .substage(DetectorSubstage::BitGridSampling)
                .expect("bit sampling breakdown")
                .input_count,
            1
        );
        assert_eq!(
            output
                .report
                .substage(DetectorSubstage::DictionaryDecode)
                .expect("dictionary decode breakdown")
                .output_count,
            1
        );
        assert!(
            output
                .report
                .timings
                .iter()
                .any(|timing| timing.stage == DetectorStage::Preprocess)
        );
    }

    #[test]
    fn full_detector_can_reuse_detection_output() {
        let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
        let frame = bordered_marker_frame(22, 0);
        let config = ArucoDetectorConfig {
            dictionary: ArucoDictionaryKind::Aruco4x4_50,
            max_correction_bits: dict.max_correction_bits,
            mask: ArucoMaskPrepConfig {
                adaptive: AdaptiveThresholdConfig {
                    radius: 1,
                    offset: 0,
                },
                invert: true,
            },
            quads: CandidateQuadFinderConfig {
                min_width: 6,
                min_height: 6,
                min_points: 4,
                contour_algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
            },
        };
        let mut detector = ArucoDetector::new(config);
        let mut detections = ArucoDetections {
            items: Vec::with_capacity(4),
        };
        let capacity = detections.items.capacity();

        let report = detector
            .apply_into_with_report(&frame, &mut detections)
            .expect("detect into");
        detector
            .apply_into(&frame, &mut detections)
            .expect("detect into again");

        assert_eq!(detections.items.len(), 1);
        assert_eq!(detections.items[0].id, 22);
        assert_eq!(detections.items.capacity(), capacity);
        assert_eq!(
            report
                .substage(DetectorSubstage::DictionaryDecode)
                .expect("dictionary decode")
                .output_count,
            1
        );
    }

    #[test]
    fn full_detector_accepts_candidate_roi() {
        let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
        let frame = bordered_marker_frame(22, 0);

        let output = ArucoDetector::new(ArucoDetectorConfig {
            dictionary: ArucoDictionaryKind::Aruco4x4_50,
            max_correction_bits: dict.max_correction_bits,
            mask: ArucoMaskPrepConfig {
                adaptive: AdaptiveThresholdConfig {
                    radius: 1,
                    offset: 0,
                },
                invert: true,
            },
            quads: CandidateQuadFinderConfig {
                min_width: 6,
                min_height: 6,
                min_points: 4,
                contour_algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
            },
        })
        .apply_roi_with_report(ArucoDetectorRoiArgs {
            frame: &frame,
            roi: FrameRoi {
                x: 0,
                y: 0,
                width: 8,
                height: 8,
            },
        })
        .expect("detect");

        assert_eq!(output.detections.items.len(), 1);
        assert_eq!(output.detections.items[0].id, 22);
        assert_eq!(
            output
                .report
                .substage(DetectorSubstage::ContourTrace)
                .expect("contour breakdown")
                .output_count,
            1
        );
    }

    #[test]
    fn full_detector_rejects_candidate_roi_outside_frame() {
        let frame = FrameFixture::new(FixtureSize {
            width: 4,
            height: 4,
        })
        .build()
        .expect("frame");

        let mut detector = ArucoDetector::new(ArucoDetectorConfig::default());
        let err = detector
            .apply_roi_with_report(ArucoDetectorRoiArgs {
                frame: &frame,
                roi: FrameRoi {
                    x: 3,
                    y: 0,
                    width: 2,
                    height: 4,
                },
            })
            .expect_err("roi should be rejected");

        assert!(matches!(err, EidosError::IncompatibleFrames { .. }));
    }

    #[test]
    fn full_detector_reports_expected_rejected_candidate() {
        let frame = FrameFixture::new(FixtureSize {
            width: 4,
            height: 4,
        })
        .pattern(FixturePattern::Solid(255))
        .build()
        .expect("frame");

        let output = ArucoDetector::new(ArucoDetectorConfig {
            dictionary: ArucoDictionaryKind::Aruco4x4_50,
            max_correction_bits: 0,
            mask: ArucoMaskPrepConfig {
                adaptive: AdaptiveThresholdConfig {
                    radius: 0,
                    offset: 0,
                },
                invert: false,
            },
            quads: CandidateQuadFinderConfig {
                min_width: 4,
                min_height: 4,
                min_points: 4,
                contour_algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
            },
        })
        .apply_with_report(&frame)
        .expect("detect");

        assert!(output.detections.items.is_empty());
        let decode = output
            .report
            .stage(DetectorStage::Decode)
            .expect("decode diagnostic");
        assert_eq!(decode.input_count, 1);
        assert_eq!(decode.output_count, 0);
        assert_eq!(decode.reject_count, 1);
        let dictionary = output
            .report
            .substage(DetectorSubstage::DictionaryDecode)
            .expect("dictionary breakdown");
        assert_eq!(dictionary.input_count, 1);
        assert_eq!(dictionary.output_count, 0);
        assert_eq!(dictionary.reject_count, 1);
    }

    #[test]
    fn full_detector_clears_reused_detection_output_when_candidate_rejects() {
        let frame = FrameFixture::new(FixtureSize {
            width: 4,
            height: 4,
        })
        .pattern(FixturePattern::Solid(255))
        .build()
        .expect("frame");
        let mut detector = ArucoDetector::new(ArucoDetectorConfig {
            dictionary: ArucoDictionaryKind::Aruco4x4_50,
            max_correction_bits: 0,
            mask: ArucoMaskPrepConfig {
                adaptive: AdaptiveThresholdConfig {
                    radius: 0,
                    offset: 0,
                },
                invert: false,
            },
            quads: CandidateQuadFinderConfig {
                min_width: 4,
                min_height: 4,
                min_points: 4,
                contour_algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
            },
        });
        let mut detections = ArucoDetections {
            items: vec![ArucoDetection2d {
                id: 99,
                rotation: 0,
                hamming_distance: 0,
                quad: ArucoQuad {
                    corners: [
                        PointI { x: 0, y: 0 },
                        PointI { x: 3, y: 0 },
                        PointI { x: 3, y: 3 },
                        PointI { x: 0, y: 3 },
                    ],
                },
            }],
        };
        let capacity = detections.items.capacity();

        let report = detector
            .apply_into_with_report(&frame, &mut detections)
            .expect("detect into reused output");

        assert!(detections.items.is_empty());
        assert_eq!(detections.items.capacity(), capacity);
        let output = report
            .stage(DetectorStage::Output)
            .expect("output diagnostic");
        assert_eq!(output.output_count, 0);
        let dictionary = report
            .substage(DetectorSubstage::DictionaryDecode)
            .expect("dictionary diagnostic");
        assert_eq!(dictionary.reject_count, 1);
    }

    #[test]
    fn prepared_aruco_detector_plan_reuses_detector_for_same_shape_frames() {
        let config = ArucoDetectorConfig {
            dictionary: ArucoDictionaryKind::Aruco4x4_50,
            max_correction_bits: dictionary(ArucoDictionaryKind::Aruco4x4_50).max_correction_bits,
            mask: ArucoMaskPrepConfig {
                adaptive: AdaptiveThresholdConfig {
                    radius: 1,
                    offset: 0,
                },
                invert: true,
            },
            quads: CandidateQuadFinderConfig {
                min_width: 6,
                min_height: 6,
                min_points: 4,
                contour_algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
            },
        };
        let plan = PreparedArucoDetectorPlan::new(config, 8, 8).expect("plan");
        let mut detector = plan.detector();
        let first = bordered_marker_frame(22, 0);
        let second = bordered_marker_frame(22, 0);

        let first_output = plan
            .apply_with_report(&mut detector, &first)
            .expect("first detect");
        let second_output = plan
            .apply_with_report(&mut detector, &second)
            .expect("second detect");

        assert_eq!(plan.marker_size(), 4);
        assert_eq!(first_output.detections.items[0].id, 22);
        assert_eq!(second_output.detections.items[0].id, 22);
    }

    #[test]
    fn prepared_aruco_detector_plan_can_reuse_detection_output() {
        let config = ArucoDetectorConfig {
            dictionary: ArucoDictionaryKind::Aruco4x4_50,
            max_correction_bits: dictionary(ArucoDictionaryKind::Aruco4x4_50).max_correction_bits,
            mask: ArucoMaskPrepConfig {
                adaptive: AdaptiveThresholdConfig {
                    radius: 1,
                    offset: 0,
                },
                invert: true,
            },
            quads: CandidateQuadFinderConfig {
                min_width: 6,
                min_height: 6,
                min_points: 4,
                contour_algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
            },
        };
        let plan = PreparedArucoDetectorPlan::new(config, 8, 8).expect("plan");
        let mut detector = plan.detector();
        let frame = bordered_marker_frame(22, 0);
        let mut detections = ArucoDetections {
            items: Vec::with_capacity(4),
        };
        let capacity = detections.items.capacity();

        let report = plan
            .apply_into_with_report(&mut detector, &frame, &mut detections)
            .expect("detect into");

        assert_eq!(detections.items.len(), 1);
        assert_eq!(detections.items[0].id, 22);
        assert_eq!(detections.items.capacity(), capacity);
        assert_eq!(
            report
                .stage(DetectorStage::Output)
                .expect("output diagnostic")
                .output_count,
            1
        );
    }

    #[test]
    fn prepared_aruco_detector_plan_rejects_shape_or_config_mismatch() {
        let config = ArucoDetectorConfig::default();
        let plan = PreparedArucoDetectorPlan::new(config, 4, 4).expect("plan");
        let wrong_shape = FrameFixture::new(FixtureSize {
            width: 5,
            height: 4,
        })
        .build()
        .expect("wrong shape");
        let mut wrong_detector = ArucoDetector::new(ArucoDetectorConfig {
            max_correction_bits: 0,
            ..config
        });

        assert!(plan.ensure_compatible(&wrong_shape).is_err());
        let frame = FrameFixture::new(FixtureSize {
            width: 4,
            height: 4,
        })
        .build()
        .expect("frame");
        assert!(plan.apply_with_report(&mut wrong_detector, &frame).is_err());
    }

    fn bordered_marker_frame(id: u32, rotation: u8) -> FrameLease {
        let dict = dictionary(ArucoDictionaryKind::Aruco4x4_50);
        let grid = eidos_aruco::BitGrid::from_marker(dict, id, rotation).expect("marker grid");
        let mut frame = FrameFixture::new(FixtureSize {
            width: 8,
            height: 8,
        })
        .pattern(FixturePattern::Solid(255))
        .build()
        .expect("frame");
        frame
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|y, mut row| {
                if y == 1 || y == 6 {
                    row.data()[1..=6].fill(0);
                    return;
                }
                if !(2..=5).contains(&y) {
                    return;
                }
                row.data()[1] = 0;
                row.data()[6] = 0;
                for x in 0..4 {
                    row.data()[x + 2] = if grid.bit(x, y - 2) { 255 } else { 0 };
                }
            });
        frame
    }
}
