//! The composed detectors as catalog entries (`eidos_core::catalog`).

use eidos_aruco::catalog::DecodeParams;
use eidos_aruco::{ArucoDetections, ArucoDictionaryKind, BitGridSampleMode, dictionary};
use eidos_core::catalog::{
    CatalogOp, IoKind, OpDescriptor, OpInputs, OpOutputs, OpParams, OpPort, boxed, no_paths,
};
use eidos_core::{CvOperationId, FrameLease};

use crate::EidosResult;
use crate::aruco::{
    ArucoDetector, ArucoDetectorConfig, ArucoMaskPrepConfig, CandidateQuadFinderConfig,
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

/// Every composed detector.
pub fn operations() -> &'static [OpDescriptor] {
    OPERATIONS
}

const OPERATIONS: &[OpDescriptor] = &[OpDescriptor {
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
}];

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
