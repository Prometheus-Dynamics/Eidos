use crate::{
    DetectorPipelineReport, DetectorStage, DetectorSubstage, EidosResult, StageBreakdown,
    StageDiagnostic, StageTimer,
};
use eidos_aruco::{
    ArucoDetections, ArucoDictionaryKind, ArucoQuad, ArucoQuads, DecodeQuadsArgs,
    QuadDetectionDecoder, dictionary,
};
use eidos_contour::{
    ContourFinder, ContourFinderArgs, ContourFinderConfig, ContourFinderRoiArgs, ContourMeasurer,
    ContourTraceAlgorithm, PointF, PointI, RectI, quad_candidate,
};
use eidos_core::{ColorSpace, EidosError, FourCc, FrameLease, MaskFrame, MediaFormat};
use eidos_frame::FrameRoi;
use eidos_mask::{AdaptiveMeanThreshold, AdaptiveThresholdConfig, ThresholdArgs};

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
}

impl Default for ArucoMaskPrepConfig {
    fn default() -> Self {
        Self {
            adaptive: AdaptiveThresholdConfig {
                radius: 3,
                offset: 7,
            },
        }
    }
}

pub struct ArucoMaskPrepArgs<'a> {
    pub src: &'a FrameLease,
    pub dst: &'a mut MaskFrame,
}

pub struct ArucoMaskPrep {
    threshold: AdaptiveMeanThreshold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CandidateQuadFinderConfig {
    pub min_width: u32,
    pub min_height: u32,
    pub min_points: usize,
    pub contour_algorithm: ContourTraceAlgorithm,
}

impl Default for CandidateQuadFinderConfig {
    fn default() -> Self {
        Self {
            min_width: 4,
            min_height: 4,
            min_points: 4,
            contour_algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
        }
    }
}

pub struct CandidateQuadFinder {
    config: CandidateQuadFinderConfig,
    contours: ContourFinder,
    measurer: ContourMeasurer,
    quads: ArucoQuads,
    last_report: CandidateQuadFinderReport,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CandidateQuadFinderReport {
    pub contour_count: usize,
    pub accepted_count: usize,
    pub rejected_count: usize,
}

pub struct CandidateQuadFinderArgs<'a> {
    pub mask: &'a MaskFrame,
}

pub struct CandidateQuadFinderRoiArgs<'a> {
    pub mask: &'a MaskFrame,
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
        }
    }

    pub fn apply(&mut self, args: ArucoMaskPrepArgs<'_>) -> EidosResult<()> {
        self.threshold.apply(ThresholdArgs {
            src: args.src,
            dst: args.dst,
        })
    }
}

impl CandidateQuadFinder {
    pub fn new(config: CandidateQuadFinderConfig) -> Self {
        Self {
            config,
            contours: ContourFinder::new(ContourFinderConfig {
                external_only: true,
                algorithm: config.contour_algorithm,
                ..ContourFinderConfig::default()
            }),
            measurer: ContourMeasurer::new(),
            quads: ArucoQuads::default(),
            last_report: CandidateQuadFinderReport::default(),
        }
    }

    pub fn apply(
        &mut self,
        args: CandidateQuadFinderArgs<'_>,
    ) -> EidosResult<(&ArucoQuads, CandidateQuadFinderReport)> {
        let contours = self.contours.apply(ContourFinderArgs { mask: args.mask })?;
        apply_candidate_contours(
            self.config,
            &mut self.measurer,
            &mut self.quads,
            &mut self.last_report,
            contours,
        )
    }

    pub fn apply_roi(
        &mut self,
        args: CandidateQuadFinderRoiArgs<'_>,
    ) -> EidosResult<(&ArucoQuads, CandidateQuadFinderReport)> {
        let contours = self.contours.apply_roi(ContourFinderRoiArgs {
            mask: args.mask,
            roi: args.roi,
        })?;
        apply_candidate_contours(
            self.config,
            &mut self.measurer,
            &mut self.quads,
            &mut self.last_report,
            contours,
        )
    }
}

fn apply_candidate_contours<'a>(
    config: CandidateQuadFinderConfig,
    measurer: &mut ContourMeasurer,
    quads: &'a mut ArucoQuads,
    last_report: &mut CandidateQuadFinderReport,
    contours: &eidos_contour::Contours,
) -> EidosResult<(&'a ArucoQuads, CandidateQuadFinderReport)> {
    let measurements = measurer.apply(contours);
    quads.items.clear();
    *last_report = CandidateQuadFinderReport {
        contour_count: contours.items.len(),
        accepted_count: 0,
        rejected_count: 0,
    };
    for (contour, measurement) in contours
        .items
        .iter()
        .zip(measurements.items.iter().copied())
    {
        if measurement.point_count < config.min_points
            || measurement.bounds.width < config.min_width
            || measurement.bounds.height < config.min_height
        {
            last_report.rejected_count = last_report.rejected_count.saturating_add(1);
            continue;
        }
        let quad = quad_candidate(contour)
            .map(|candidate| aruco_quad_from_points(candidate.quad.corners))
            .unwrap_or_else(|| bounds_quad(measurement.bounds));
        quads.items.push(quad);
        last_report.accepted_count = last_report.accepted_count.saturating_add(1);
    }
    Ok((quads, *last_report))
}

fn aruco_quad_from_points(points: [PointF; 4]) -> ArucoQuad {
    ArucoQuad {
        corners: points.map(|point| PointI {
            x: point.x.round() as i32,
            y: point.y.round() as i32,
        }),
    }
}

fn bounds_quad(bounds: RectI) -> ArucoQuad {
    let x0 = bounds.x;
    let y0 = bounds.y;
    let x1 = bounds.right().saturating_sub(1);
    let y1 = bounds.bottom().saturating_sub(1);
    ArucoQuad {
        corners: [
            PointI { x: x0, y: y0 },
            PointI { x: x1, y: y0 },
            PointI { x: x1, y: y1 },
            PointI { x: x0, y: y1 },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eidos_aruco::ArucoDetection2d;
    use eidos_test_fixtures::{FixturePattern, FixtureSize, FrameFixture, KnownMarkerDictionary};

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
        let frame = FrameFixture::new(FixtureSize {
            width: 4,
            height: 4,
        })
        .known_marker(KnownMarkerDictionary::Aruco4x4_50, 22, 0)
        .build()
        .expect("frame");

        let output = ArucoDetector::new(ArucoDetectorConfig {
            dictionary: ArucoDictionaryKind::Aruco4x4_50,
            max_correction_bits: dict.max_correction_bits,
            mask: ArucoMaskPrepConfig {
                adaptive: AdaptiveThresholdConfig {
                    radius: 0,
                    offset: 0,
                },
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
        let frame = FrameFixture::new(FixtureSize {
            width: 4,
            height: 4,
        })
        .known_marker(KnownMarkerDictionary::Aruco4x4_50, 22, 0)
        .build()
        .expect("frame");
        let config = ArucoDetectorConfig {
            dictionary: ArucoDictionaryKind::Aruco4x4_50,
            max_correction_bits: dict.max_correction_bits,
            mask: ArucoMaskPrepConfig {
                adaptive: AdaptiveThresholdConfig {
                    radius: 0,
                    offset: 0,
                },
            },
            quads: CandidateQuadFinderConfig {
                min_width: 4,
                min_height: 4,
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
        let frame = FrameFixture::new(FixtureSize {
            width: 4,
            height: 4,
        })
        .known_marker(KnownMarkerDictionary::Aruco4x4_50, 22, 0)
        .build()
        .expect("frame");

        let output = ArucoDetector::new(ArucoDetectorConfig {
            dictionary: ArucoDictionaryKind::Aruco4x4_50,
            max_correction_bits: dict.max_correction_bits,
            mask: ArucoMaskPrepConfig {
                adaptive: AdaptiveThresholdConfig {
                    radius: 0,
                    offset: 0,
                },
            },
            quads: CandidateQuadFinderConfig {
                min_width: 4,
                min_height: 4,
                min_points: 4,
                contour_algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
            },
        })
        .apply_roi_with_report(ArucoDetectorRoiArgs {
            frame: &frame,
            roi: FrameRoi {
                x: 0,
                y: 0,
                width: 4,
                height: 4,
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
                    radius: 0,
                    offset: 0,
                },
            },
            quads: CandidateQuadFinderConfig {
                min_width: 4,
                min_height: 4,
                min_points: 4,
                contour_algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
            },
        };
        let plan = PreparedArucoDetectorPlan::new(config, 4, 4).expect("plan");
        let mut detector = plan.detector();
        let first = FrameFixture::new(FixtureSize {
            width: 4,
            height: 4,
        })
        .known_marker(KnownMarkerDictionary::Aruco4x4_50, 22, 0)
        .build()
        .expect("first frame");
        let second = FrameFixture::new(FixtureSize {
            width: 4,
            height: 4,
        })
        .known_marker(KnownMarkerDictionary::Aruco4x4_50, 22, 0)
        .build()
        .expect("second frame");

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
                    radius: 0,
                    offset: 0,
                },
            },
            quads: CandidateQuadFinderConfig {
                min_width: 4,
                min_height: 4,
                min_points: 4,
                contour_algorithm: ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
            },
        };
        let plan = PreparedArucoDetectorPlan::new(config, 4, 4).expect("plan");
        let mut detector = plan.detector();
        let frame = FrameFixture::new(FixtureSize {
            width: 4,
            height: 4,
        })
        .known_marker(KnownMarkerDictionary::Aruco4x4_50, 22, 0)
        .build()
        .expect("frame");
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
}
