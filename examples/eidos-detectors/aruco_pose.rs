#![allow(clippy::print_stdout)]

use eidos::{aruco, core::EidosResult, detectors};
use eidos_test_fixtures::{FixtureSize, FrameFixture, KnownMarkerDictionary};

fn main() -> EidosResult<()> {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .known_marker(KnownMarkerDictionary::Aruco4x4_50, 22, 0)
    .build()?;

    let mut detector =
        detectors::aruco::ArucoDetector::new(detectors::aruco::ArucoDetectorConfig {
            dictionary: aruco::ArucoDictionaryKind::Aruco4x4_50,
            max_correction_bits: 1,
            mask: detectors::aruco::ArucoMaskPrepConfig {
                adaptive: eidos::mask::AdaptiveThresholdConfig {
                    radius: 0,
                    offset: 0,
                },
                invert: true,
            },
            quads: detectors::aruco::CandidateQuadFinderConfig {
                min_width: 4,
                min_height: 4,
                min_points: 4,
                contour_algorithm:
                    eidos::contour::ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
                ..detectors::aruco::CandidateQuadFinderConfig::default()
            },
            // One pixel per bit cell: sample single pixels against 128.
            decode: detectors::aruco::QuadDecodePolicy::POINT_128,
        });
    let detections = detector.apply(&frame)?;

    let calibration = aruco::CameraCalibration {
        intrinsics: aruco::CameraIntrinsics::new(100.0, 100.0, 0.0, 0.0),
        distortion: aruco::DistortionCoefficients::default(),
        undistort_iters: 5,
        lens_model: aruco::LensModel::Pinhole,
    };
    let mut poses = aruco::TagPoseEstimator::new(1.0);
    let poses = poses.apply(aruco::PoseArgs {
        detections: &detections,
        calibration: &calibration,
    })?;

    println!(
        "detections: {}, poses: {}",
        detections.items.len(),
        poses.items.len()
    );
    Ok(())
}
