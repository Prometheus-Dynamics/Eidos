//! Composed detector pipelines built from lower-level Eidos CV primitives.
//!
//! This crate is the home for multi-stage detectors that combine thresholding,
//! geometry, contours, sampling, decoding, temporal state, or pose estimation.
//! Primitive algorithms should stay in their owning crates.
//!
//! Detector modules should orchestrate operations, manage detector-specific
//! scratch, and report pipeline diagnostics. They should not define reusable CV
//! operations such as threshold variants, mask transforms, polygon
//! approximation, contour filtering, quad extraction, sampling kernels, or
//! decode algorithms. If a detector needs one of those operations, add it to the
//! primitive crate first and call it from here.
//!
//! Without the default `std` feature the crate is `no_std` + `alloc`.
// Unit tests link std (the harness) while the code under test takes the
// `no_std` paths.
#![cfg_attr(not(any(feature = "std", test)), no_std)]

extern crate alloc;

use eidos_core::EidosError;

pub type EidosResult<T> = Result<T, EidosError>;

pub mod aruco;
pub mod calibration_target;
pub mod catalog;
mod pipeline;

pub use pipeline::{
    ArucoDetectorComposition, BlobDetectorComposition, CalibrationTargetBoundary, CandidateSource,
    DetectorClassifier, DetectorCompositionBoundary, DetectorDecoder, DetectorPipelineReport,
    DetectorStage, DetectorSubstage, KeypointDetectorDecision, PatchSampler,
    ShapeDetectorComposition, StageBreakdown, StageDiagnostic, StageTimer, StageTiming,
    TemplateDetectorDecision, aruco_detector_composition, blob_detector_composition,
    calibration_target_boundaries, detector_composition_boundary, keypoint_detector_decisions,
    shape_detector_composition, template_detector_decisions,
};

#[cfg(test)]
mod tests {
    use super::*;

    struct Source;

    impl<'a> CandidateSource<&'a [u8]> for Source {
        type Candidate = u8;

        fn candidates(&mut self, input: &'a [u8]) -> EidosResult<Vec<Self::Candidate>> {
            Ok(input
                .iter()
                .copied()
                .filter(|value| value % 2 == 0)
                .collect())
        }
    }

    struct Sampler;

    impl PatchSampler<u8> for Sampler {
        type Patch = [u8; 2];

        fn sample_patch(&mut self, candidate: &u8) -> EidosResult<Self::Patch> {
            Ok([*candidate, candidate.saturating_add(1)])
        }
    }

    struct Decoder;

    impl DetectorDecoder<[u8; 2]> for Decoder {
        type Output = u16;

        fn decode_patch(&mut self, patch: &[u8; 2]) -> EidosResult<Option<Self::Output>> {
            Ok(Some(u16::from(patch[0]) << 8 | u16::from(patch[1])))
        }
    }

    struct Classifier;

    impl DetectorClassifier<[u8; 2]> for Classifier {
        type Class = &'static str;

        fn classify_patch(&mut self, patch: &[u8; 2]) -> EidosResult<Option<Self::Class>> {
            Ok((patch[0] >= 2).then_some("bright"))
        }
    }

    #[test]
    fn generic_detector_stage_traits_compose_without_owning_primitives() {
        let mut source = Source;
        let mut sampler = Sampler;
        let mut decoder = Decoder;
        let mut classifier = Classifier;

        let candidates = source.candidates(&[1, 2, 3, 4]).expect("candidates");
        let patch = sampler.sample_patch(&candidates[0]).expect("sampled patch");

        assert_eq!(candidates, vec![2, 4]);
        assert_eq!(decoder.decode_patch(&patch).expect("decode"), Some(0x0203));
        assert_eq!(
            classifier.classify_patch(&patch).expect("classify"),
            Some("bright")
        );
    }

    #[test]
    fn detector_composition_boundaries_are_explicit() {
        assert_eq!(
            detector_composition_boundary(),
            DetectorCompositionBoundary::CompositionOnly
        );

        let blob = blob_detector_composition();
        assert!(blob.uses_mask_primitives);
        assert!(blob.uses_contour_primitives);
        assert!(blob.owns_component_scoring);

        let shape = shape_detector_composition();
        assert!(shape.uses_contour_primitives);
        assert!(shape.uses_geometry_primitives);
        assert!(shape.owns_shape_scoring);

        assert_eq!(keypoint_detector_decisions().len(), 4);
        assert_eq!(template_detector_decisions().len(), 3);
        assert_eq!(
            calibration_target_boundaries(),
            [
                CalibrationTargetBoundary::DetectTargetsOnly,
                CalibrationTargetBoundary::CalibrationSolvingStaysInCalibration,
            ]
        );

        let aruco = aruco_detector_composition();
        assert!(aruco.uses_mask);
        assert!(aruco.uses_contour);
        assert!(aruco.uses_sampling);
        assert!(aruco.uses_aruco_decode);
        assert!(aruco.owns_pipeline_diagnostics);
    }
}

/// The kernels this crate was built with ([`eidos_core::SimdPath`]).
pub const SIMD_PATH: eidos_core::SimdPath = eidos_core::simd_path!();

/// The kernels each crate of the tag detector was built with. A consumer's
/// test can hold its build to the fast paths:
/// `assert!(eidos_detectors::tag_simd_complete(), "{:?}", eidos_detectors::TAG_SIMD_PATHS)`.
pub const TAG_SIMD_PATHS: [(&str, eidos_core::SimdPath); 6] = [
    ("eidos-frame", eidos_frame::SIMD_PATH),
    ("eidos-mask", eidos_mask::SIMD_PATH),
    ("eidos-contour", eidos_contour::SIMD_PATH),
    ("eidos-aruco", eidos_aruco::SIMD_PATH),
    ("eidos-calibration", eidos_calibration::SIMD_PATH),
    ("eidos-detectors", SIMD_PATH),
];

/// Whether every crate of the tag detector has the kernels Eidos has for
/// this target ([`eidos_core::SimdPath::target_fast_path`]); true on a
/// target with none. False on aarch64 means a build without `neon`.
pub const fn tag_simd_complete() -> bool {
    let Some(fast) = eidos_core::SimdPath::target_fast_path() else {
        return true;
    };
    let mut i = 0;
    while i < TAG_SIMD_PATHS.len() {
        if TAG_SIMD_PATHS[i].1 as u8 != fast as u8 {
            return false;
        }
        i += 1;
    }
    true
}

#[cfg(test)]
mod simd_path_tests {
    use eidos_core::SimdPath;

    /// The report follows the features this test build has: complete with
    /// the target's kernels on, and naming every crate's path.
    #[test]
    fn tag_simd_paths_follow_the_features() {
        let kernels = cfg!(any(
            all(feature = "neon", target_arch = "aarch64"),
            all(feature = "x86", target_arch = "x86_64")
        ));
        assert_eq!(
            super::tag_simd_complete(),
            kernels || SimdPath::target_fast_path().is_none(),
            "{:?}",
            super::TAG_SIMD_PATHS
        );
        if kernels {
            let fast = SimdPath::target_fast_path();
            assert!(super::TAG_SIMD_PATHS.iter().all(|&(_, p)| Some(p) == fast));
        }
    }
}
