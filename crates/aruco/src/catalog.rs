//! The ArUco/AprilTag stages as catalog entries (`eidos_core::catalog`).
//!
//! Every stage works at the resolution of its input: quads are in the
//! pixels of the mask or runs they were found in. Decode, validation and
//! refinement read the frame the quads and detections are in.

use eidos_calibration::catalog::CameraParams;
use eidos_core::catalog::{
    CatalogOp, IoKind, OpDescriptor, OpInputs, OpOutputs, OpParams, OpPort, boxed, no_paths,
};
use eidos_core::{CvOperationId, EidosError, FrameLease, MaskFrame};
use eidos_frame::catalog::frame_to_mask;

use crate::{
    ArucoDetections, ArucoDictionaryKind, ArucoMaskPrep, ArucoMaskPrepArgs, ArucoMaskPrepConfig,
    ArucoQuads, BitGridSampleMode, BitGridSampler, BitGridSamplerArgs, BitGridSamplerConfig,
    CandidateQuadFinder, CandidateQuadFinderArgs, CandidateQuadFinderConfig, CompactRunImage,
    CornerRefineArgs, CornerRefiner, CornerRefinerConfig, DecodeQuadsArgs, EidosResult,
    MarkerValidateArgs, MarkerValidationConfig, MarkerValidator, PoseArgs, QuadDecodePolicy,
    QuadDecoder, QuadDetectionDecoder, RefinedCorners, RefinedPoseArgs, RejectedMarker,
    TagPoseEstimator, TagPoses, ValidatedDetections, dictionary,
};

/// Bit grids sampled per quad (`aruco.sample_bit_grids`), packed as
/// [`BitGridSampler::sample_packed_bytes`] writes them, parallel to the
/// quads.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PackedBitGrids {
    pub items: Vec<[u8; 7]>,
}

/// Parameters of `aruco.decode` (a [`QuadDetectionDecoder`] with a
/// [`QuadDecodePolicy`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct DecodeParams {
    /// Marker dictionary, ArUco or AprilTag.
    #[param(default = ArucoDictionaryKind::Aruco4x4_50)]
    pub dictionary: ArucoDictionaryKind,
    /// How each bit cell is read and thresholded.
    #[param(default = BitGridSampleMode::Mean3x3Otsu)]
    pub sampler: BitGridSampleMode,
    /// Fixed threshold of the fixed-threshold samplers, and the fallback of the adaptive ones.
    #[param(default = 128)]
    pub threshold: u8,
    /// Most bits the decoder corrects; -1 uses the dictionary's own maximum.
    #[param(default = -1, range(-1, 64))]
    pub max_correction_bits: i16,
    /// Run the decoder's built-in marker validation (default gates).
    #[param(default = true)]
    pub validate: bool,
    /// Refine the corners of weak decodes (failed by one bit more than the decoder corrects, or with more corrections than validation allows) and decode them again.
    #[param(default = true)]
    pub refine_weak: bool,
    /// Reject quads whose sampled border is mostly bright before the dictionary lookup.
    #[param(default = true)]
    pub require_dark_border: bool,
}

impl DecodeParams {
    pub fn policy(self) -> QuadDecodePolicy {
        QuadDecodePolicy {
            sample_mode: self.sampler,
            threshold: self.threshold,
            validation: self.validate.then_some(MarkerValidationConfig::DEFAULT),
            refine_weak: self.refine_weak,
            require_dark_border: self.require_dark_border,
        }
    }

    pub fn decoder(self) -> QuadDetectionDecoder {
        let dictionary = dictionary(self.dictionary);
        let max_correction_bits =
            u8::try_from(self.max_correction_bits).unwrap_or(dictionary.max_correction_bits);
        QuadDetectionDecoder::new_with_policy(dictionary, max_correction_bits, self.policy())
    }
}

/// Parameters of `aruco.validate`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct ValidateParams {
    /// Marker dictionary the detections were decoded with.
    #[param(default = ArucoDictionaryKind::Aruco4x4_50)]
    pub dictionary: ArucoDictionaryKind,
    #[param(flatten)]
    pub gates: MarkerValidationConfig,
}

/// Parameters of `aruco.pose`: the tag's edge length and the camera.
#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
pub struct PoseParams {
    /// Edge length of the marker's black square, in metres.
    #[param(default = 0.1, range(0.000001, 1000.0))]
    pub tag_size_m: f64,
    #[param(flatten)]
    pub camera: CameraParams,
}

/// Parameters of `aruco.sample_bit_grids`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct SampleParams {
    /// Marker dictionary: its marker size is the grid's.
    #[param(default = ArucoDictionaryKind::Aruco4x4_50)]
    pub dictionary: ArucoDictionaryKind,
    /// How each bit cell is read and thresholded.
    #[param(default = BitGridSampleMode::Mean3x3Otsu)]
    pub sampler: BitGridSampleMode,
    /// Fixed threshold of the fixed-threshold samplers.
    #[param(default = 128)]
    pub threshold: u8,
}

/// Parameters of `aruco.decode_bit_grids`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct DictionaryParams {
    /// Marker dictionary.
    #[param(default = ArucoDictionaryKind::Aruco4x4_50)]
    pub dictionary: ArucoDictionaryKind,
    /// Most bits corrected; -1 uses the dictionary's own maximum.
    #[param(default = -1, range(-1, 64))]
    pub max_correction_bits: i16,
}

struct MaskPrepRunsOp {
    op: ArucoMaskPrep,
}

impl CatalogOp for MaskPrepRunsOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let src = inputs.get::<FrameLease>(0)?;
        self.op
            .apply_runs_into(src.into(), outputs.get::<CompactRunImage>(0)?)
    }
}

struct QuadsOp {
    op: CandidateQuadFinder,
}

impl CatalogOp for QuadsOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let mask = inputs.get::<MaskFrame>(0)?;
        let (quads, _) = self.op.apply(CandidateQuadFinderArgs { mask })?;
        let out = outputs.get::<ArucoQuads>(0)?;
        out.items.clear();
        out.items.extend_from_slice(&quads.items);
        Ok(())
    }
}

struct QuadsFromRunsOp {
    op: CandidateQuadFinder,
}

impl CatalogOp for QuadsFromRunsOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let runs = inputs.get::<CompactRunImage>(0)?;
        self.op
            .apply_runs_into(runs, outputs.get::<ArucoQuads>(0)?)
            .map(|_| ())
    }
}

struct DecodeOp {
    op: QuadDetectionDecoder,
}

impl CatalogOp for DecodeOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let frame = inputs.get::<FrameLease>(0)?;
        let quads = inputs.get::<ArucoQuads>(1)?;
        self.op.apply_into(
            DecodeQuadsArgs {
                frame: frame.into(),
                quads,
            },
            outputs.get::<ArucoDetections>(0)?,
        )
    }
}

struct ValidateOp {
    op: MarkerValidator,
    validated: ValidatedDetections,
}

impl CatalogOp for ValidateOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let frame = inputs.get::<FrameLease>(0)?;
        let detections = inputs.get::<ArucoDetections>(1)?;
        self.op.apply_into(
            MarkerValidateArgs {
                frame: frame.into(),
                detections,
            },
            &mut self.validated,
        )?;
        let (kept, rejected) = outputs.pair::<ArucoDetections, Vec<RejectedMarker>>()?;
        kept.items.clear();
        kept.items.extend_from_slice(&self.validated.kept.items);
        rejected.clear();
        rejected.extend_from_slice(&self.validated.rejected);
        Ok(())
    }
}

struct RefineOp {
    op: CornerRefiner,
}

impl CatalogOp for RefineOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let frame = inputs.get::<FrameLease>(0)?;
        let detections = inputs.get::<ArucoDetections>(1)?;
        self.op.apply_into(
            CornerRefineArgs {
                frame: frame.into(),
                detections,
            },
            outputs.get::<RefinedCorners>(0)?,
        )
    }
}

struct PoseOp {
    op: TagPoseEstimator,
    params: PoseParams,
}

impl CatalogOp for PoseOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let detections = inputs.get::<ArucoDetections>(0)?;
        let refined = inputs.optional::<RefinedCorners>(1)?;
        let calibration = self.params.camera.calibration();
        let out = outputs.get::<TagPoses>(0)?;
        match refined {
            Some(corners) => self.op.apply_refined_into(
                RefinedPoseArgs {
                    detections,
                    corners,
                    calibration: &calibration,
                },
                out,
            ),
            None => {
                let poses = self.op.apply(PoseArgs {
                    detections,
                    calibration: &calibration,
                })?;
                out.items.clear();
                out.items.extend_from_slice(&poses.items);
                Ok(())
            }
        }
    }
}

struct SampleOp {
    op: BitGridSampler,
}

impl CatalogOp for SampleOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let frame = inputs.get::<FrameLease>(0)?;
        let quads = inputs.get::<ArucoQuads>(1)?;
        let out = outputs.get::<PackedBitGrids>(0)?;
        sample_bit_grids(&mut self.op, frame, quads, out)
    }
}

/// `aruco.sample_bit_grids`: one packed grid per quad, sampled along the
/// quad made clockwise, as the decoder samples (`crate::corner_order`).
pub(crate) fn sample_bit_grids(
    sampler: &mut BitGridSampler,
    frame: &FrameLease,
    quads: &ArucoQuads,
    out: &mut PackedBitGrids,
) -> EidosResult<()> {
    out.items.clear();
    for quad in &quads.items {
        let quad = &crate::clockwise_quad(*quad);
        out.items
            .push(sampler.sample_packed_bytes(BitGridSamplerArgs {
                frame: frame.into(),
                quad,
            })?);
    }
    Ok(())
}

struct DecodeBitGridsOp {
    op: QuadDecoder,
}

impl CatalogOp for DecodeBitGridsOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let grids = inputs.get::<PackedBitGrids>(0)?;
        let quads = inputs.get::<ArucoQuads>(1)?;
        let out = outputs.get::<ArucoDetections>(0)?;
        decode_bit_grids(&self.op, grids, quads, out)
    }
}

/// `aruco.decode_bit_grids`: a detection for each quad whose grid decodes.
/// The grids were sampled along the clockwise quads, so each detection is
/// that quad in marker order with rotation 0, as the decoder reports.
pub(crate) fn decode_bit_grids(
    decoder: &QuadDecoder,
    grids: &PackedBitGrids,
    quads: &ArucoQuads,
    out: &mut ArucoDetections,
) -> EidosResult<()> {
    if grids.items.len() != quads.items.len() {
        return Err(EidosError::InvalidOperationPort {
            reason: "bit grids must hold one entry per quad",
        });
    }
    out.items.clear();
    for (packed, quad) in grids.items.iter().zip(&quads.items) {
        if let Ok(decoded) = decoder.decode_packed_bytes(*packed) {
            out.items.push(crate::corner_order::marker_detection(
                decoded,
                crate::clockwise_quad(*quad),
            ));
        }
    }
    Ok(())
}

/// Every ArUco/AprilTag stage.
pub fn operations() -> &'static [OpDescriptor] {
    OPERATIONS
}

const OPERATIONS: &[OpDescriptor] = &[
    OpDescriptor {
        id: CvOperationId::DetectorArucoMaskPrep,
        name: "aruco.mask_prep",
        summary: "ArUco mask prep: adaptive-mean threshold into a byte mask.",
        inputs: &[OpPort::new("frame", IoKind::Frame)],
        outputs: &[OpPort::new("mask", IoKind::Mask)],
        params: ArucoMaskPrepConfig::PARAMS,
        paths: no_paths,
        instantiate: |params| {
            frame_to_mask(
                ArucoMaskPrep::new(ArucoMaskPrepConfig::from_params(params)),
                |op, src, dst| {
                    op.apply(ArucoMaskPrepArgs {
                        src: src.into(),
                        dst,
                    })
                },
            )
        },
    },
    OpDescriptor {
        id: CvOperationId::DetectorArucoMaskPrep,
        name: "aruco.mask_prep_runs",
        summary: "ArUco mask prep: adaptive-mean threshold straight into foreground runs.",
        inputs: &[OpPort::new("frame", IoKind::Frame)],
        outputs: &[OpPort::new("runs", IoKind::Runs)],
        params: ArucoMaskPrepConfig::PARAMS,
        paths: no_paths,
        instantiate: |params| {
            boxed(MaskPrepRunsOp {
                op: ArucoMaskPrep::new(ArucoMaskPrepConfig::from_params(params)),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::DetectorCandidateQuadFinder,
        name: "aruco.quads",
        summary: "Candidate marker quads: outer contours of a mask reduced to convex quads.",
        inputs: &[OpPort::new("mask", IoKind::Mask)],
        outputs: &[OpPort::new("quads", IoKind::Quads)],
        params: CandidateQuadFinderConfig::PARAMS,
        paths: no_paths,
        instantiate: |params| {
            boxed(QuadsOp {
                op: CandidateQuadFinder::new(CandidateQuadFinderConfig::from_params(params)),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::DetectorCandidateQuadFinder,
        name: "aruco.quads_from_runs",
        summary: "Candidate marker quads from foreground runs, without a mask.",
        inputs: &[OpPort::new("runs", IoKind::Runs)],
        outputs: &[OpPort::new("quads", IoKind::Quads)],
        params: CandidateQuadFinderConfig::PARAMS,
        paths: no_paths,
        instantiate: |params| {
            boxed(QuadsFromRunsOp {
                op: CandidateQuadFinder::new(CandidateQuadFinderConfig::from_params(params)),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::ArucoQuadDetectionDecoder,
        name: "aruco.decode",
        summary: "ArUco/AprilTag decode: bit-grid sampling and dictionary lookup for each quad.",
        inputs: &[
            OpPort::new("frame", IoKind::Frame),
            OpPort::new("quads", IoKind::Quads),
        ],
        outputs: &[OpPort::new("detections", IoKind::Detections)],
        params: DecodeParams::PARAMS,
        paths: no_paths,
        instantiate: |params| {
            boxed(DecodeOp {
                op: DecodeParams::from_params(params).decoder(),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::ArucoMarkerValidator,
        name: "aruco.validate",
        summary: "ArUco/AprilTag marker validation gates: the kept detections and the rejected ones.",
        inputs: &[
            OpPort::new("frame", IoKind::Frame),
            OpPort::new("detections", IoKind::Detections),
        ],
        outputs: &[
            OpPort::new("detections", IoKind::Detections),
            OpPort::new("rejected", IoKind::RejectedMarkers),
        ],
        params: ValidateParams::PARAMS,
        paths: no_paths,
        instantiate: |params| {
            let params = ValidateParams::from_params(params);
            boxed(ValidateOp {
                op: MarkerValidator::new(dictionary(params.dictionary), params.gates),
                validated: ValidatedDetections::default(),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::ArucoCornerRefiner,
        name: "aruco.refine",
        summary: "ArUco/AprilTag sub-pixel corner refinement, parallel to the detections.",
        inputs: &[
            OpPort::new("frame", IoKind::Frame),
            OpPort::new("detections", IoKind::Detections),
        ],
        outputs: &[OpPort::new("refined_corners", IoKind::RefinedCorners)],
        params: CornerRefinerConfig::PARAMS,
        paths: no_paths,
        instantiate: |params| {
            boxed(RefineOp {
                op: CornerRefiner::new(CornerRefinerConfig::from_params(params)),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::ArucoTagPoseEstimator,
        name: "aruco.pose",
        summary: "ArUco/AprilTag tag pose from refined corners, or from the decoded corners without them.",
        inputs: &[
            OpPort::new("detections", IoKind::Detections),
            OpPort::new("refined_corners", IoKind::RefinedCorners).optional(),
        ],
        outputs: &[OpPort::new("poses", IoKind::TagPoses)],
        params: PoseParams::PARAMS,
        paths: no_paths,
        instantiate: |params| {
            let params = PoseParams::from_params(params);
            boxed(PoseOp {
                op: TagPoseEstimator::new(params.tag_size_m as f32),
                params,
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::ArucoBitGridSampler,
        name: "aruco.sample_bit_grids",
        summary: "Samples each quad's marker bit grid, packed, parallel to the quads.",
        inputs: &[
            OpPort::new("frame", IoKind::Frame),
            OpPort::new("quads", IoKind::Quads),
        ],
        outputs: &[OpPort::new("bit_grids", IoKind::BitGrids)],
        params: SampleParams::PARAMS,
        paths: no_paths,
        instantiate: |params| {
            let params = SampleParams::from_params(params);
            boxed(SampleOp {
                op: BitGridSampler::new(BitGridSamplerConfig {
                    marker_size: dictionary(params.dictionary).marker_size,
                    threshold: params.threshold,
                    border_bits: 1,
                    sample_mode: params.sampler,
                }),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::ArucoQuadDecoder,
        name: "aruco.decode_bit_grids",
        summary: "Looks up packed bit grids in a dictionary: a detection for each quad whose grid decodes, corners in marker order.",
        inputs: &[
            OpPort::new("bit_grids", IoKind::BitGrids),
            OpPort::new("quads", IoKind::Quads),
        ],
        outputs: &[OpPort::new("detections", IoKind::Detections)],
        params: DictionaryParams::PARAMS,
        paths: no_paths,
        instantiate: |params| {
            let params = DictionaryParams::from_params(params);
            let dictionary = dictionary(params.dictionary);
            let max_correction_bits =
                u8::try_from(params.max_correction_bits).unwrap_or(dictionary.max_correction_bits);
            boxed(DecodeBitGridsOp {
                op: QuadDecoder::new(dictionary).max_correction_bits(max_correction_bits),
            })
        },
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derived_defaults_match_the_config_defaults() {
        assert_eq!(
            ArucoMaskPrepConfig::from_defaults(),
            ArucoMaskPrepConfig::default()
        );
        assert_eq!(
            CandidateQuadFinderConfig::from_defaults(),
            CandidateQuadFinderConfig::default()
        );
        assert_eq!(
            CornerRefinerConfig::from_defaults(),
            CornerRefinerConfig::DEFAULT
        );
        assert_eq!(
            MarkerValidationConfig::from_defaults(),
            MarkerValidationConfig::DEFAULT
        );
    }
}
