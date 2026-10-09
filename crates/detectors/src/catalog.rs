//! The composed detectors as catalog entries (`eidos_core::catalog`).

use eidos_aruco::catalog::DecodeParams;
use eidos_aruco::{
    ArucoDetections, ArucoDictionaryKind, BitGridSampleMode, CornerRefiner, MarkerValidationConfig,
    MarkerValidator, QuadDecodePolicy, QuadDetectionDecoder, SUBPIXEL_QUAD_EDGE_OFFSET, dictionary,
};
use eidos_core::catalog::{
    CatalogOp, IoKind, OpDescriptor, OpInputs, OpOutputs, OpParams, OpPort, boxed, no_paths,
};
use eidos_core::{CvOperationId, FrameLease};

use crate::EidosResult;
use crate::aruco::{
    ArucoDetector, ArucoDetectorConfig, ArucoMaskPrepConfig, CandidateQuadFinderConfig,
    TagTrackerConfig, TrackedTagArgs, TrackedTagConfig, TrackedTagDetector, TrackedTagOutput,
    TrackedTagStages,
};

/// Parameters of `detectors.aruco` ([`ArucoDetectorConfig`]: the mask prep,
/// quad search and decode settings of one full-frame detector).
#[derive(Clone, Copy, Debug, PartialEq, Eq, eidos_core::OpParams)]
pub struct DetectorParams {
    /// Marker dictionary, ArUco or AprilTag.
    #[param(default = ArucoDictionaryKind::Aruco4x4_50)]
    pub dictionary: ArucoDictionaryKind,
    #[param(flatten)]
    pub mask: ArucoMaskPrepConfig,
    #[param(flatten)]
    pub quads: CandidateQuadFinderConfig,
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
    /// Refine the corners of weak decodes and decode them again.
    #[param(default = true)]
    pub refine_weak: bool,
    /// Reject quads whose sampled border is mostly bright before the dictionary lookup.
    #[param(default = true)]
    pub require_dark_border: bool,
}

impl DetectorParams {
    pub fn config(self) -> ArucoDetectorConfig {
        let decode = DecodeParams {
            dictionary: self.dictionary,
            sampler: self.sampler,
            threshold: self.threshold,
            max_correction_bits: self.max_correction_bits,
            validate: self.validate,
            refine_weak: self.refine_weak,
            require_dark_border: self.require_dark_border,
        };
        ArucoDetectorConfig {
            dictionary: self.dictionary,
            max_correction_bits: u8::try_from(self.max_correction_bits)
                .unwrap_or(dictionary(self.dictionary).max_correction_bits),
            mask: self.mask,
            quads: self.quads,
            decode: decode.policy(),
        }
    }
}

struct DetectorOp {
    op: ArucoDetector,
}

impl CatalogOp for DetectorOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let frame = inputs.get::<FrameLease>(0)?;
        self.op
            .apply_into(frame, outputs.get::<ArucoDetections>(0)?)
    }
}

/// Parameters of `detectors.tracked_detect` and `detectors.aruco_tracked`
/// ([`TrackedTagDetector`]: the staged chain with its separate validation
/// at the default gates and default refinement, and the tracking schedule).
#[derive(Clone, Copy, Debug, PartialEq, eidos_core::OpParams)]
pub struct TrackedDetectorParams {
    /// Marker dictionary, ArUco or AprilTag.
    #[param(default = ArucoDictionaryKind::Aruco4x4_50)]
    pub dictionary: ArucoDictionaryKind,
    #[param(flatten)]
    pub mask: ArucoMaskPrepConfig,
    #[param(flatten)]
    pub quads: CandidateQuadFinderConfig,
    /// How each bit cell is read and thresholded.
    #[param(default = BitGridSampleMode::Mean3x3Otsu)]
    pub sampler: BitGridSampleMode,
    /// Fixed threshold of the fixed-threshold samplers, and the fallback of the adaptive ones.
    #[param(default = 128)]
    pub threshold: u8,
    /// Most bits the decoder corrects; -1 uses the dictionary's own maximum.
    #[param(default = -1, range(-1, 64))]
    pub max_correction_bits: i16,
    /// Refine the corners of weak decodes and decode them again.
    #[param(default = true)]
    pub refine_weak: bool,
    /// Reject quads whose sampled border is mostly bright before the dictionary lookup.
    #[param(default = true)]
    pub require_dark_border: bool,
    /// Search the whole frame at least every this many frames.
    #[param(default = 8, range(1, 100000))]
    pub full_search_every: u32,
    /// Window margin around a track's predicted corners, full-frame pixels.
    #[param(default = 16.0, range(0.0, 4096.0))]
    pub roi_margin: f32,
    /// Window margin as a fraction of the tag's mean side.
    #[param(default = 0.5, range(0.0, 16.0))]
    pub roi_margin_side: f32,
    /// Window margin as a fraction of the predicted corner travel.
    #[param(default = 0.75, range(0.0, 16.0))]
    pub roi_margin_velocity: f32,
    /// Most tracks held.
    #[param(default = 32, range(1, 4096))]
    pub max_tracks: usize,
    /// A track missed on more consecutive frames is dropped.
    #[param(default = 12, range(0, 1000))]
    pub max_missed_frames: u32,
    /// Grey change of sampled pixels that makes a frame a full search; 0 turns the cue off.
    #[param(default = 24.0, range(0.0, 255.0))]
    pub change_threshold: f32,
}

impl TrackedDetectorParams {
    /// The detector these parameters describe.
    pub fn detector(self) -> TrackedTagDetector {
        let dict = dictionary(self.dictionary);
        let policy = QuadDecodePolicy {
            validation: None,
            ..DecodeParams {
                dictionary: self.dictionary,
                sampler: self.sampler,
                threshold: self.threshold,
                max_correction_bits: self.max_correction_bits,
                validate: false,
                refine_weak: self.refine_weak,
                require_dark_border: self.require_dark_border,
            }
            .policy()
        };
        TrackedTagDetector::new(
            TrackedTagStages {
                mask: self.mask,
                quads: self.quads,
                decoder: QuadDetectionDecoder::new_with_policy(
                    dict,
                    u8::try_from(self.max_correction_bits).unwrap_or(dict.max_correction_bits),
                    policy,
                ),
                validator: MarkerValidator::new(dict, MarkerValidationConfig::DEFAULT),
                refiner: CornerRefiner::default(),
                edge_offset: SUBPIXEL_QUAD_EDGE_OFFSET,
            },
            TrackedTagConfig {
                tracking: TagTrackerConfig {
                    full_search_every: self.full_search_every,
                    roi_margin: self.roi_margin,
                    roi_margin_side: self.roi_margin_side,
                    roi_margin_velocity: self.roi_margin_velocity,
                    max_tracks: self.max_tracks,
                    max_missed_frames: self.max_missed_frames,
                    change_threshold: self.change_threshold,
                    ..TagTrackerConfig::DEFAULT
                },
                ..TrackedTagConfig::DEFAULT
            },
        )
    }
}

struct TrackedDetectorOp {
    op: TrackedTagDetector,
    out: TrackedTagOutput,
}

impl CatalogOp for TrackedDetectorOp {
    fn apply(&mut self, inputs: &OpInputs<'_>, outputs: &mut OpOutputs<'_, '_>) -> EidosResult<()> {
        let frame = inputs.get::<FrameLease>(0)?;
        // The half-size companion when the frame carries one.
        let level = frame.pyramid_level(1).unwrap_or(frame);
        self.op
            .apply_into(TrackedTagArgs { frame, level }, &mut self.out)?;
        let detections = outputs.get::<ArucoDetections>(0)?;
        detections.items.clear();
        detections
            .items
            .extend_from_slice(&self.out.validated.kept.items);
        Ok(())
    }
}

fn tracked_detector(params: &[eidos_core::catalog::ParamValue]) -> EidosResult<Box<dyn CatalogOp>> {
    boxed(TrackedDetectorOp {
        op: TrackedDetectorParams::from_params(params).detector(),
        out: TrackedTagOutput::default(),
    })
}

/// Every composed detector.
pub fn operations() -> &'static [OpDescriptor] {
    OPERATIONS
}

const OPERATIONS: &[OpDescriptor] = &[
    OpDescriptor {
        id: CvOperationId::DetectorAruco,
        name: "detectors.aruco",
        summary: "ArUco/AprilTag detector on the full frame: mask prep, quad search and decode.",
        inputs: &[OpPort::new("frame", IoKind::Frame)],
        outputs: &[OpPort::new("detections", IoKind::Detections)],
        params: DetectorParams::PARAMS,
        paths: no_paths,
        instantiate: |params| {
            boxed(DetectorOp {
                op: ArucoDetector::new(DetectorParams::from_params(params).config()),
            })
        },
    },
    OpDescriptor {
        id: CvOperationId::DetectorTrackedTags,
        name: "detectors.tracked_detect",
        summary: "ArUco/AprilTag detection with tag tracking: full search on a schedule, windows around predicted tags in between.",
        inputs: &[OpPort::new("frame", IoKind::Frame)],
        outputs: &[OpPort::new("detections", IoKind::Detections)],
        params: TrackedDetectorParams::PARAMS,
        paths: no_paths,
        instantiate: tracked_detector,
    },
    OpDescriptor {
        id: CvOperationId::DetectorTrackedTags,
        name: "detectors.aruco_tracked",
        summary: "ArUco/AprilTag detector with tag tracking, as one node group.",
        inputs: &[OpPort::new("frame", IoKind::Frame)],
        outputs: &[OpPort::new("detections", IoKind::Detections)],
        params: TrackedDetectorParams::PARAMS,
        paths: no_paths,
        instantiate: tracked_detector,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_params_are_the_default_detector() {
        assert_eq!(
            DetectorParams::from_defaults().config(),
            ArucoDetectorConfig {
                decode: DecodeParams::from_defaults().policy(),
                ..ArucoDetectorConfig::default()
            }
        );
    }
}
