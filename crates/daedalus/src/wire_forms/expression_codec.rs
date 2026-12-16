//! Every keyed type the plugin declares, held to one description of its
//! bytes: what its [`WireForm`] writes is what a host's codec built from its
//! type expression writes for the same value, and each reads the other's.
//!
//! daedalusd builds that codec for every keyed port whose expression holds no
//! opaque part (`WireCodecs::learn`, `WireCodec::structured`): it feeds a value
//! as `encode_bare` writes it and takes one as `decode_placed` reads it. So for
//! each type with a form, and a sample of it, the test
//!
//! 1. writes the sample with its form, and has the codec read those bytes: it
//!    must take every byte, as the expression lays them out;
//! 2. has the codec write the value it read: the bytes must be the form's,
//!    byte for byte;
//! 3. reads the codec's bytes with the form: the value must be the sample.
//!
//! Then it walks every type the registry declares (the plugin exports the
//! same records, and `dylib_load` checks the loaded plugin's declarations
//! against them): every keyed type with no opaque part has to be checked
//! here. A new keyed type, or a form that drifts from its expression, fails at
//! once.

use std::collections::BTreeMap;
use std::fmt::Debug;

use daedalus_registry::Registry;
use daedalus_types::{TypeExpr, Typed, WireForm};
use daedalus_wire::codec::Writer;
use daedalus_wire::{Schema, WireType, decode_placed, encode_bare};
use eidos_aruco::{
    ArucoDetection2d, ArucoDetections, ArucoQuad, ArucoQuads, MarkerRejectReason, PointF, PointI,
    RefinedCorners as InnerRefinedCorners, RefinedQuad, RejectedMarker, TagPose, TagPoseSolution,
    TagPoseSolutions as InnerTagPoseSolutions, TagPoses as InnerTagPoses,
};
use eidos_calibration::{
    CalibrationStatus, CameraIntrinsics, DistortionCoefficients, LensModel, MirrorStatus,
    MultiTagAlternative, MultiTagPose as InnerMultiTagPose, MultiTagTagPose, PixelCoordinate,
    PoseCandidate, RotationMatrix3, Se3Transform, Sim3Transform, SquarePoseSolution, Translation3,
};
use eidos_estimation::PoseSigma;
use eidos_mapping as mapping;

use crate::aruco::{Dictionary, Lens};
use crate::calibration::{
    CalibrationCoverage, CalibrationFrameView, CalibrationReport, CalibrationTarget,
    CalibrationViewIds, TargetKind, ViewRms,
};
use crate::dense::{
    DenseChunk, DenseDepth, DenseMeshChunks, DenseStatus, DenseSubmapTransform, DenseTiming,
    DenseTransforms,
};
use crate::mapping::{
    MapDelta, MapDeltaLog, MapPoints, MapPose, MapSnapshot, MapTiming, MapTrajectory,
};
use crate::types::{
    CameraCalibration, CameraExtrinsics, CameraPrior, CameraUncertainty, CornerSource, Detections,
    FeatureTrack, FeatureTrackStatus, FeatureTrackSummary, FeatureTracks, FrameStamp, ImagePoint,
    ImagePoints, ImageSize, KnownTagPoses, KnownTagValue, MultiTagPose, ObjectPoint, ObjectPoints,
    PnpPose, Pose3, Quads, RefinedCorners, RejectedMarkers, Sigma3, Sim3Anchor, Sim3Edge,
    Sim3Graph, Sim3Pose, Sim3Solution, TagPoseSolutions, TagPoses, UncertaintyKind, UnitQuaternion,
    Vector3,
};

/// One sample through the three steps; the first one that fails, in words.
fn agrees<T: Typed + WireForm + PartialEq + Debug>(sample: &T) -> Result<(), String> {
    let ty = WireType::from_expr(&T::EXPR);
    let schema = Schema::new();
    let mut form = vec![0u8; sample.cell_len()];
    let written = sample.write_cell(&mut form);
    if written != form.len() {
        return Err(format!(
            "the form wrote {written} bytes of the {} it said",
            form.len()
        ));
    }
    let value = decode_placed(&ty, &form, &schema)
        .map_err(|error| format!("the expression's codec refuses the form's bytes: {error:?}"))?;
    let mut codec = Writer::new();
    encode_bare(&ty, &value, &schema, &mut codec)
        .map_err(|error| format!("the codec can't write what it read: {error:?}"))?;
    if codec.buf != form {
        return Err(format!(
            "the codec writes other bytes than the form: {} vs {}",
            codec.buf.len(),
            form.len()
        ));
    }
    match T::read_cell(&codec.buf) {
        Some(read) if &read == sample => Ok(()),
        Some(read) => Err(format!(
            "the form reads the codec's bytes as {read:?}, not {sample:?}"
        )),
        None => Err("the form refuses the codec's bytes".into()),
    }
}

/// The checked types: each key, with what its samples gave.
#[derive(Default)]
struct Checked {
    results: BTreeMap<String, Vec<Result<(), String>>>,
}

impl Checked {
    fn add<T: Typed + WireForm + PartialEq + Debug>(&mut self, samples: &[T]) {
        assert!(!samples.is_empty(), "{}: no sample", T::KEY.as_str());
        let results = self.results.entry(T::KEY.as_str().to_owned()).or_default();
        results.extend(samples.iter().map(agrees));
    }
}

fn quad(x: i32, y: i32) -> ArucoQuad {
    ArucoQuad {
        corners: [
            PointI { x, y },
            PointI { x: x + 40, y },
            PointI {
                x: x + 40,
                y: y + 40,
            },
            PointI { x, y: y + 40 },
        ],
    }
}

fn refined(x: f32, y: f32, was_refined: bool) -> RefinedQuad {
    RefinedQuad {
        corners: [
            PointF { x, y },
            PointF { x: x + 39.5, y },
            PointF {
                x: x + 39.5,
                y: y + 39.25,
            },
            PointF { x, y: y + 39.25 },
        ],
        refined: was_refined,
    }
}

fn detection(id: u32, rotation: u8) -> ArucoDetection2d {
    ArucoDetection2d {
        id,
        rotation,
        hamming_distance: 1,
        quad: quad(10 + id as i32, -20),
    }
}

fn se3(seed: f64) -> Se3Transform {
    Se3Transform {
        rotation: RotationMatrix3 {
            m: [[1.0, seed, 0.25], [-seed, 1.0, 0.5], [0.125, -0.5, 1.0]],
        },
        translation: Translation3 {
            x: seed,
            y: -2.0 * seed,
            z: 1.5,
        },
    }
}

fn square(seed: f64, alternative: bool) -> SquarePoseSolution {
    SquarePoseSolution {
        best: PoseCandidate {
            camera_from_object: se3(seed),
            rms_px: 0.25 + seed,
        },
        alternative: alternative.then(|| PoseCandidate {
            camera_from_object: se3(-seed),
            rms_px: 0.75,
        }),
        ambiguity: 0.125,
    }
}

fn covariance(seed: f64) -> [[f64; 6]; 6] {
    let mut m = [[0.0; 6]; 6];
    for (row, values) in m.iter_mut().enumerate() {
        for (col, v) in values.iter_mut().enumerate() {
            *v = seed + row as f64 * 6.0 + col as f64;
        }
    }
    m
}

fn pose3(seed: f64) -> Pose3 {
    Pose3 {
        translation: Vector3 {
            x: seed,
            y: 0.5,
            z: -1.25,
        },
        rotation: UnitQuaternion {
            w: 0.5,
            x: 0.5,
            y: -0.5,
            z: 0.5,
        },
    }
}

fn known_tags() -> KnownTagPoses {
    KnownTagPoses {
        tags: vec![
            KnownTagValue {
                id: 3,
                side: 0.1651,
                reference_from_tag: pose3(0.25),
                placement_covariance: Some(vec![1e-4, 0.0, 2e-4]),
                placement_sigma_m: Some(0.01),
                placement_sigma_rad: None,
            },
            KnownTagValue {
                id: 4_000_000_000,
                side: 0.08,
                reference_from_tag: pose3(-1.0),
                placement_covariance: None,
                placement_sigma_m: None,
                placement_sigma_rad: Some(0.005),
            },
        ],
    }
}

fn prior() -> CameraPrior {
    CameraPrior {
        fx: 566.5,
        fy: 567.25,
        cx: 640.5,
        cy: 400.25,
        k1: -0.03,
        k2: 0.004,
        width: 1280,
        height: 800,
        sigma: 2.0,
        ..CameraPrior::default()
    }
}

fn coverage() -> CalibrationCoverage {
    CalibrationCoverage {
        grid: 2,
        cells: 3,
        counts: vec![vec![0, 3], vec![5, 70_000]],
    }
}

/// A frame stamp with both numbers past 32 bits.
const STAMP: FrameStamp = FrameStamp {
    timestamp_ns: 1_764_892_800_123_456_789,
    sequence: (1 << 40) + 7,
};

/// Every type with a form, with samples that set every field, every
/// optional both ways and every list empty and not.
fn checked() -> Checked {
    let mut checked = Checked::default();
    checked.add(&[
        Quads::default(),
        Quads {
            stamp: STAMP,
            quads: ArucoQuads {
                items: vec![quad(1, 2), quad(-3, 400)],
            },
            subpixel: InnerRefinedCorners {
                items: vec![refined(1.5, 2.25, true), refined(-3.0, 400.5, false)],
            },
            frame_width: 1280,
            frame_height: 800,
        },
    ]);
    checked.add(&[
        Detections::default(),
        Detections {
            stamp: STAMP,
            detections: ArucoDetections {
                items: vec![detection(17, 2), detection(4_000_000, 3)],
            },
            subpixel: InnerRefinedCorners {
                items: vec![refined(10.5, 20.25, true)],
            },
            refined: InnerRefinedCorners {
                items: vec![refined(10.75, 20.5, false), refined(3.0, 4.0, true)],
            },
            frame_width: 640,
            frame_height: 400,
            marker_cells: 8,
            family: "apriltag_36h11".to_owned(),
            decision_margins: vec![42.5, 17.25],
        },
    ]);
    checked.add(&[
        RejectedMarkers::default(),
        RejectedMarkers {
            stamp: STAMP,
            items: vec![
                RejectedMarker {
                    index: 2,
                    detection: detection(9, 1),
                    reason: MarkerRejectReason::LowContrast,
                },
                RejectedMarker {
                    index: 1 << 40,
                    detection: detection(3, 0),
                    reason: MarkerRejectReason::PayloadMismatch,
                },
            ],
        },
    ]);
    checked.add(&[
        RefinedCorners::default(),
        RefinedCorners {
            stamp: STAMP,
            corners: InnerRefinedCorners {
                items: vec![refined(0.5, 0.25, true), refined(7.0, 9.0, false)],
            },
        },
    ]);
    checked.add(&[
        TagPoses::default(),
        TagPoses {
            stamp: STAMP,
            poses: InnerTagPoses {
                items: vec![
                    TagPose {
                        id: 3,
                        translation: [0.1, -0.2, 1.5],
                        rotation: [0.0, 0.0, 0.0, 1.0],
                    },
                    TagPose {
                        id: 9,
                        translation: [-0.5, 0.25, 2.0],
                        rotation: [0.5, -0.5, 0.5, 0.5],
                    },
                ],
            },
            covariances: vec![Some(covariance(1.0)), None],
            family: "apriltag_36h11".to_owned(),
            corners: vec![
                [[10.0, 20.0], [50.0, 20.0], [50.0, 60.0], [10.0, 60.0]],
                [[1.5, 2.5], [3.5, 2.5], [3.5, 4.5], [1.5, 4.5]],
            ],
            reprojection_errors: vec![0.12, 0.5],
            ambiguities: vec![0.04, 0.75],
            decision_margins: vec![55.0, 12.5],
        },
    ]);
    checked.add(&[
        TagPoseSolutions::default(),
        TagPoseSolutions {
            stamp: STAMP,
            solutions: InnerTagPoseSolutions {
                status: CalibrationStatus::ImageSizeMismatch,
                items: vec![
                    TagPoseSolution {
                        id: 5,
                        corners: [
                            PixelCoordinate { u: 1.0, v: 2.0 },
                            PixelCoordinate { u: 3.0, v: 2.0 },
                            PixelCoordinate { u: 3.0, v: 4.0 },
                            PixelCoordinate { u: 1.0, v: 4.0 },
                        ],
                        solution: square(0.25, true),
                    },
                    TagPoseSolution {
                        id: 6,
                        corners: [PixelCoordinate { u: 0.5, v: -0.5 }; 4],
                        solution: square(-0.5, false),
                    },
                ],
            },
            covariances: vec![Some(covariance(2.0)), None],
            alternative_covariances: vec![None, Some(covariance(-3.0))],
        },
    ]);
    checked.add(&[
        MultiTagPose::default(),
        MultiTagPose {
            stamp: STAMP,
            pose: InnerMultiTagPose {
                status: CalibrationStatus::Calibrated,
                valid: true,
                camera_from_reference: se3(0.5),
                reference_from_camera: se3(-0.5),
                reference_from_rig: Some(se3(0.75)),
                rms_px: 0.31,
                inlier_tags: 2,
                ambiguity: 0.0625,
                unknown_tags: 1,
                unsolved_tags: 3,
                tags: vec![
                    MultiTagTagPose {
                        id: 7,
                        single: square(0.125, true),
                        camera_from_tag: se3(0.375),
                        rms_px: 0.2,
                        inlier: true,
                    },
                    MultiTagTagPose {
                        id: 8,
                        single: square(-0.125, false),
                        camera_from_tag: se3(-0.375),
                        rms_px: 1.5,
                        inlier: false,
                    },
                ],
                mirror: MirrorStatus::Ambiguous,
                mirror_ratio: 0.875,
                alternative: Some(MultiTagAlternative {
                    camera_from_reference: se3(0.625),
                    reference_from_camera: se3(-0.625),
                    reference_from_rig: Some(se3(0.25)),
                    rms_px: 0.35,
                }),
            },
            covariance: Some(covariance(4.0)),
            corners: CornerSource::Subpixel,
        },
    ]);
    let mut uncertainty = CameraUncertainty {
        kind: UncertaintyKind::Solved,
        rms_px: 0.18,
        views: 40,
        sigma_fx: 0.5,
        sigma_fy: 0.75,
        sigma_cx: 1.25,
        sigma_cy: 1.5,
        distortion_count: 4,
        covariance_count: 64,
        ..CameraUncertainty::default()
    };
    for (index, v) in uncertainty.sigma_distortion.iter_mut().enumerate() {
        *v = 0.001 * (index + 1) as f64;
    }
    for (index, v) in uncertainty.covariance.iter_mut().enumerate() {
        *v = index as f64 * 0.5;
    }
    checked.add(&[
        CameraCalibration::default(),
        CameraCalibration {
            lens: Lens::Fisheye,
            fx: 431.2,
            fy: 431.0,
            cx: 641.5,
            cy: 399.75,
            skew: 0.01,
            k1: -0.035,
            k2: 0.004,
            k3: -0.001,
            k4: 0.0002,
            k5: 0.5,
            k6: -0.25,
            p1: 0.001,
            p2: -0.002,
            width: 1280,
            height: 800,
            uncertainty: Some(uncertainty),
            prior: Some(prior()),
        },
        CameraCalibration {
            lens: Lens::Unknown,
            uncertainty: Some(CameraUncertainty::default()),
            ..CameraCalibration::default()
        },
    ]);
    checked.add(&[CameraPrior::default(), prior()]);
    checked.add(&[
        CameraExtrinsics::default(),
        CameraExtrinsics {
            rig_from_camera: pose3(0.125),
        },
    ]);
    checked.add(&[KnownTagPoses::default(), known_tags()]);
    checked.add(&[
        CalibrationTarget::default(),
        CalibrationTarget {
            kind: TargetKind::Chessboard,
            cols: 9,
            rows: 6,
            square_m: 0.025,
            ..CalibrationTarget::default()
        },
        CalibrationTarget {
            kind: TargetKind::Charuco,
            squares_x: 7,
            squares_y: 5,
            square_m: 0.04,
            marker_m: 0.03,
            dictionary: Dictionary::Aruco4x4_50,
            ..CalibrationTarget::default()
        },
        CalibrationTarget {
            kind: TargetKind::Tags,
            tag_size_m: 0.1651,
            layout: Some(known_tags()),
            ..CalibrationTarget::default()
        },
    ]);
    checked.add(&[
        CalibrationViewIds { views: vec![] },
        CalibrationViewIds {
            views: vec![0, 3, 7, u32::MAX],
        },
    ]);
    checked.add(&[
        CalibrationFrameView::default(),
        CalibrationFrameView {
            stamp: STAMP,
            detected: true,
            targets: 1,
            corner_count: 54,
            accepted: true,
            acceptable: true,
            accepted_count: 3,
            view_id: Some(4_000_000_000),
            cells_added: 5,
            sharpness: 0.31,
            reason: Some("duplicate_pose".into()),
        },
    ]);
    checked.add(&[CalibrationCoverage::default(), coverage()]);
    checked.add(&[
        CalibrationReport::default(),
        CalibrationReport {
            pass: false,
            reasons: vec!["the fit gave a non-finite fx".into(), "few views".into()],
            error: Some("solve failed".into()),
            lens: "fisheye".into(),
            lens_source: "chosen".into(),
            width: 1280,
            height: 800,
            fx: Some(431.2),
            fy: Some(431.0),
            cx: Some(641.5),
            cy: None,
            distortion: vec![-0.035, 0.004, -0.001, 0.0002],
            fov_horizontal_deg: Some(172.4),
            fov_vertical_deg: None,
            fov_diagonal_deg: Some(201.3),
            views: 40,
            rms_px: 0.1755,
            mean_px: 0.169,
            held_out_px: Some(0.191),
            focal_sigma: None,
            principal_sigma_px: Some([3.5, 3.25]),
            focal_asymmetry: 0.0005,
            iterations: 35,
            converged: true,
            per_view: vec![
                ViewRms {
                    view_id: 0,
                    tag: 1,
                    rms_px: 0.298,
                    camera_from_target: pose3(0.75),
                },
                ViewRms {
                    view_id: 9,
                    tag: u32::MAX,
                    rms_px: 0.5,
                    camera_from_target: pose3(-2.5),
                },
            ],
            coverage: coverage(),
            tilt_max_deg: 64.05,
            tilt_spread_deg: 41.73,
        },
    ]);
    checked.add(&[
        crate::localization::UpPrior::default(),
        crate::localization::UpPrior {
            timestamp_ns: STAMP.timestamp_ns,
            x: -0.25,
            y: 0.5,
            z: 0.75,
            sigma_rad: 0.0104,
            valid: true,
        },
    ]);
    checked.add(&[
        crate::localization::Heading::default(),
        crate::localization::Heading {
            timestamp_ns: STAMP.timestamp_ns,
            heading_rad: -12.5,
            yaw_rate_rad_s: 0.75,
            sigma_rad: 0.0021,
            ahead_ns: 4_000_000,
            bias_learnt: true,
            valid: true,
            live: true,
            lost: (1 << 33) + 5,
            newest_ns: STAMP.timestamp_ns - 1,
            newest_heading_rad: -12.25,
        },
    ]);
    add_geometry(&mut checked);
    add_mapping(&mut checked);
    add_dense(&mut checked);
    checked
}

fn sim3_pose(seed: f64) -> Sim3Pose {
    Sim3Pose {
        scale: 1.0 + seed,
        rotation: UnitQuaternion {
            w: 0.5,
            x: -0.5,
            y: 0.5,
            z: seed,
        },
        translation: Vector3 {
            x: seed,
            y: -seed,
            z: 2.0,
        },
    }
}

fn sigma3(seed: f64) -> Sigma3 {
    Sigma3 {
        translation: 0.01 * seed,
        rotation: 0.02 * seed,
        scale: 0.03 * seed,
    }
}

/// The geometry types: points, PnP, feature tracks and the Sim(3) graph.
fn add_geometry(checked: &mut Checked) {
    checked.add(&[
        ImagePoints {
            points: vec![],
            image: None,
            stamp: FrameStamp::default(),
        },
        ImagePoints {
            stamp: STAMP,
            points: vec![
                ImagePoint { x: 1.5, y: -2.25 },
                ImagePoint { x: 640.0, y: 400.5 },
            ],
            image: Some(ImageSize {
                width: 1280,
                height: u32::MAX,
            }),
        },
    ]);
    checked.add(&[
        ObjectPoints { points: vec![] },
        ObjectPoints {
            points: vec![
                ObjectPoint {
                    x: 0.0,
                    y: 0.1651,
                    z: -1.0,
                },
                ObjectPoint {
                    x: 2.5,
                    y: -0.5,
                    z: 0.25,
                },
            ],
        },
    ]);
    checked.add(&[
        PnpPose {
            stamp: FrameStamp::default(),
            valid: false,
            pose: pose3(0.0),
            rms_px: 0.0,
            ambiguity: 0.0,
            inliers: vec![],
        },
        PnpPose {
            stamp: STAMP,
            valid: true,
            pose: pose3(0.75),
            rms_px: 0.31,
            ambiguity: 0.0625,
            inliers: vec![0, 2, u32::MAX],
        },
    ]);
    checked.add(&[
        FeatureTracks {
            stamp: FrameStamp::default(),
            tracks: vec![],
            summary: FeatureTrackSummary {
                count: 0,
                tracked: 0,
                new: 0,
                lost: 0,
            },
            image: ImageSize {
                width: 0,
                height: 0,
            },
        },
        FeatureTracks {
            stamp: STAMP,
            tracks: vec![
                FeatureTrack {
                    id: 1 << 40,
                    x: 10.5,
                    y: 20.25,
                    age: 7,
                    status: FeatureTrackStatus::Tracked,
                },
                FeatureTrack {
                    id: 3,
                    x: -1.0,
                    y: 799.75,
                    age: 0,
                    status: FeatureTrackStatus::New,
                },
            ],
            summary: FeatureTrackSummary {
                count: 2,
                tracked: 1,
                new: 1,
                lost: 4,
            },
            image: ImageSize {
                width: 1280,
                height: 800,
            },
        },
    ]);
    checked.add(&[
        Sim3Graph {
            nodes: vec![],
            edges: vec![],
            anchors: vec![],
        },
        Sim3Graph {
            nodes: vec![sim3_pose(0.0), sim3_pose(0.5)],
            edges: vec![Sim3Edge {
                from: 0,
                to: u32::MAX,
                measurement: sim3_pose(0.25),
                sigma: sigma3(1.0),
            }],
            anchors: vec![Sim3Anchor {
                node: 1,
                pose: sim3_pose(-0.5),
                sigma: sigma3(2.0),
            }],
        },
    ]);
    checked.add(&[
        Sim3Solution {
            converged: false,
            iterations: 0,
            accepted_steps: 0,
            initial_cost: 0.0,
            final_cost: 0.0,
            poses: vec![],
        },
        Sim3Solution {
            converged: true,
            iterations: 12,
            accepted_steps: 9,
            initial_cost: 4.5,
            final_cost: 0.125,
            poses: vec![sim3_pose(0.125), sim3_pose(-0.25)],
        },
    ]);
}

fn sigma(seed: f64) -> PoseSigma {
    PoseSigma {
        position_m: [seed, 0.02, 0.03],
        rotation_deg: [0.5, seed, 1.5],
    }
}

fn rig(seed: f64) -> mapping::RigPose {
    mapping::RigPose {
        reference_from_rig: se3(seed),
        covariance: covariance(seed),
    }
}

fn camera() -> eidos_calibration::CameraCalibration {
    eidos_calibration::CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: 431.2,
            fy: 431.0,
            cx: 641.5,
            cy: 399.75,
            skew: 0.01,
        },
        distortion: DistortionCoefficients {
            k1: -0.035,
            k2: 0.004,
            k3: -0.001,
            k4: 0.0002,
            k5: 0.5,
            k6: -0.25,
            p1: 0.001,
            p2: -0.002,
        },
        undistort_iters: 7,
        lens_model: LensModel::Fisheye,
    }
}

fn calibration_info() -> mapping::CalibrationInfo {
    mapping::CalibrationInfo {
        estimated: true,
        rms_px: 0.21,
        views: 40,
        frames: 1 << 33,
        uncertainty: Some(mapping::CalibrationUncertainty {}),
        revision: 3,
        converged: true,
        width: 1280,
        height: 800,
    }
}

fn alignment() -> mapping::AlignmentState {
    mapping::AlignmentState {
        aligned: true,
        matched_tags: 4,
        residual_m: 0.012,
    }
}

fn points() -> mapping::PointBuffer {
    mapping::PointBuffer {
        ids: vec![1, 7, u32::MAX],
        xyz: vec![0.5, -1.0, 2.25, 3.0, 0.0, -0.125, 1.0, 1.0, 1.0],
        observations: vec![2, 9, u16::MAX],
        grey: vec![0, 128, 255],
    }
}

fn posed(frame: usize, keyframe: bool) -> mapping::PosedFrame {
    mapping::PosedFrame {
        frame,
        pose: se3(frame as f64 * 0.125),
        sigma: sigma(0.01 * frame as f64),
        keyframe,
    }
}

fn tag(id: u32) -> mapping::TagRecord {
    mapping::TagRecord {
        id,
        pose: se3(f64::from(id) * 0.25),
        placed: 12,
        covariance: covariance(f64::from(id)),
    }
}

fn delta(seq: u64) -> MapDelta {
    MapDelta {
        run_id: 1 << 50,
        seq,
        points: MapPoints { points: points() },
        removed_point_ids: vec![4, 5],
        keyframes: vec![posed(10, true)],
        poses: vec![posed(10, true), posed(11, false)],
        tags: vec![tag(3), tag(9)],
        loop_corrections: vec![
            mapping::LoopCorrection {
                from: 40,
                to: 2,
                miss_m: 0.31,
                moved: vec![mapping::KeyframeMove {
                    frame: 20,
                    from: se3(0.5),
                    to: se3(0.625),
                    scale: 1.01,
                }],
            },
            mapping::LoopCorrection {
                from: 41,
                to: 3,
                miss_m: 0.0,
                moved: vec![],
            },
        ],
    }
}

/// The mapping node's outputs. A name kept as a `&'static str` reads back as
/// its interned copy, equal to the sample's.
fn add_mapping(checked: &mut Checked) {
    checked.add(&[
        MapPose::default(),
        MapPose {
            frame: 1 << 40,
            t_ns: -5,
            sequence: (1 << 40) + 3,
            state: "tracking",
            reason: "pnp".to_owned(),
            estimate: Some(mapping::PoseEstimate {
                reference_from_camera: se3(0.25),
                covariance: covariance(1.0),
                sigma: sigma(0.01),
                pose_from: mapping::PoseFrom::TagsAndFeatures,
                source: "tags",
                rms_px: 0.4,
                points: 120,
                hypotheses: vec![
                    mapping::Hypothesis {
                        pose: se3(0.25),
                        weight: 0.9,
                        rms_px: 0.4,
                        kept: 3,
                        source: "tags",
                    },
                    mapping::Hypothesis {
                        pose: se3(-0.25),
                        weight: 0.1,
                        rms_px: 2.5,
                        kept: 1,
                        source: "points",
                    },
                ],
                chosen: 0,
                why: "lowest rms".to_owned(),
                rig: Some(rig(0.5)),
            }),
            weak: Some(mapping::WeakPose {
                reference_from_camera: se3(0.75),
                covariance: covariance(2.0),
                sigma: sigma(0.05),
                source: "single_tag",
                tag: 9,
                side_px: 24.5,
                view_deg: 61.0,
                rms_px: 0.8,
                rig: None,
            }),
            calibration: calibration_info(),
            camera: Some(camera()),
            alignment: alignment(),
            features: vec![
                mapping::TrackedFeature {
                    id: 0,
                    u: 12.5,
                    v: 799.25,
                },
                mapping::TrackedFeature {
                    id: u32::MAX,
                    u: 1279.75,
                    v: 0.0,
                },
            ],
            predicted: None,
        },
        MapPose {
            frame: 12,
            state: "coasting",
            reason: "no starting pose".to_owned(),
            predicted: Some(mapping::PredictedPose {
                reference_from_camera: se3(0.5),
                rig: Some(se3(-0.5)),
                frames_since_pose: 3,
            }),
            ..MapPose::default()
        },
    ]);
    checked.add(&[MapDelta::default(), delta(7)]);
    checked.add(&[
        MapDeltaLog::default(),
        MapDeltaLog {
            run_id: 1 << 50,
            from_seq: 3,
            to_seq: 7,
            truncated: true,
            count: 5,
            changes: delta(7),
        },
    ]);
    let snapshot = |keyframes: Vec<usize>| mapping::MapSnapshot {
        seq: 9,
        run_id: 1 << 50,
        calibration: calibration_info(),
        camera: camera(),
        tag_size_m: 0.1651,
        alignment: alignment(),
        keyframe_poses: keyframes.iter().map(|&k| posed(k, true)).collect(),
        keyframes,
        points: points(),
        tags: vec![tag(3)],
    };
    checked.add(&[
        MapSnapshot {
            snapshot: mapping::MapSnapshot {
                tags: vec![],
                points: mapping::PointBuffer::default(),
                ..snapshot(vec![])
            },
        },
        MapSnapshot {
            snapshot: snapshot(vec![0, 10, 1 << 33]),
        },
    ]);
    checked.add(&[
        MapTrajectory::default(),
        MapTrajectory {
            run_id: 1 << 50,
            epoch: 2,
            from_seq: 4,
            to_seq: 9,
            changes: mapping::TrajectoryDelta {
                poses: vec![mapping::TrajectoryPose {
                    frame: 12,
                    pose: se3(0.5),
                    sigma: sigma(0.02),
                    keyframe: true,
                    revision: 1 << 40,
                }],
                corrections: vec![mapping::TrajectoryCorrection {
                    from_seq: 2,
                    to_seq: 8,
                    transform: Sim3Transform {
                        rotation: se3(0.125).rotation,
                        translation: se3(0.125).translation,
                        scale: 0.98,
                    },
                    revision: 6,
                }],
            },
        },
    ]);
    checked.add(&[
        MapTiming::default(),
        MapTiming {
            frame: 4,
            t_ns: 1_000_000,
            frame_ms: 3.5,
            map_ms: 2.25,
            stages: vec![("track", 1.25), ("map", 1.0)],
        },
    ]);
}

fn chunk(submap: u64, kind: &'static str) -> DenseChunk {
    DenseChunk {
        submap,
        revision: 3,
        kind,
        vertices: 4,
        triangles: 2,
        positions: vec![1, 2, 3, 4],
        normals: vec![5, 6],
        grey: vec![255],
        indices: vec![],
    }
}

/// The dense node's outputs.
fn add_dense(checked: &mut Checked) {
    checked.add(&[
        DenseTiming::default(),
        DenseTiming {
            frame: 9,
            t_ns: 1_000,
            state: "running",
            processed: 1,
            keyframes: 2,
            dropped_keyframes: 3,
            dropped_no_neighbour: 4,
            pending: 5,
            keyframe_rate: 0.5,
            sweep_ms: 1.5,
            fill_ms: 2.5,
            integrate_ms: 3.5,
            mesh_ms: 4.5,
            budget_ms: 5.5,
            budget_steps: 6,
            spacing: 7,
            cost_ms: 6.5,
            arrived: 8,
            dropped_blocks: 9,
            submaps: 10,
            blocks: 11,
            volume_bytes: 1 << 40,
            backend: "cpu",
            gpu_ms: 7.5,
            queued_sweeps: 12,
            queued_integrations: 13,
            mesh_pending: 14,
            wait_ms: 8.5,
        },
    ]);
    checked.add(&[
        DenseDepth::default(),
        DenseDepth {
            frame: 3,
            width: 4,
            height: 2,
            depth_mm: vec![0, 1, 2, 3, 2000, 2001, 65535, 1200],
            ..DenseDepth::default()
        },
        DenseDepth {
            frame: 4,
            timestamp_ns: 123_456_789,
            sequence: 7,
            width: 2,
            height: 1,
            depth_mm: vec![1, 65535],
            kind: crate::dense::DEPTH_KIND_RELATIVE_INVERSE,
            scale: 0.25,
            shift: -0.5,
        },
    ]);
    checked.add(&[
        DenseMeshChunks::default(),
        DenseMeshChunks {
            frame: 5,
            t_ns: -1,
            epoch: 2,
            chunks: vec![chunk(1, "mesh"), chunk(2, "removed")],
        },
    ]);
    checked.add(&[
        DenseTransforms {
            frame: 0,
            t_ns: 0,
            epoch: 0,
            entries: vec![],
        },
        DenseTransforms {
            frame: 6,
            t_ns: 7,
            epoch: 1,
            entries: vec![DenseSubmapTransform {
                submap: 1,
                revision: 2,
                pose: se3(0.5),
            }],
        },
    ]);
    checked.add(&[
        DenseStatus::default(),
        DenseStatus {
            frame: 1,
            t_ns: 2,
            epoch: 3,
            keyframes: 4,
            submaps: 5,
            bytes: 1 << 40,
            backend_detail: "cpu (6 threads)".into(),
            lost_volumes: 1,
        },
    ]);
    checked.add(&[
        crate::ml::Detections2d::default(),
        crate::ml::Detections2d {
            timestamp_ns: 123_456,
            sequence: 7,
            frame_width: 640,
            frame_height: 480,
            accelerator: "cpu".into(),
            timing_us: crate::ml::MlStageTimingUs {
                preprocess_us: 120,
                h2d_us: 45,
                invoke_us: 8_400,
                d2h_us: 30,
                postprocess_us: 85,
                total_us: 8_680,
            },
            items: vec![crate::ml::MlDetection2d {
                class_id: 1,
                label: "note".into(),
                confidence: 0.91,
                x1: 10.0,
                y1: 20.0,
                x2: 110.0,
                y2: 140.0,
            }],
        },
    ]);
    checked.add(&[
        crate::ml::Classifications::default(),
        crate::ml::Classifications {
            timestamp_ns: 654_321,
            sequence: 9,
            accelerator: "cpu".into(),
            timing_us: crate::ml::MlStageTimingUs {
                preprocess_us: 90,
                h2d_us: 25,
                invoke_us: 3_200,
                d2h_us: 10,
                postprocess_us: 15,
                total_us: 3_340,
            },
            items: vec![crate::ml::MlClassScore {
                class_id: 2,
                label: "cone".into(),
                confidence: 0.87,
            }],
        },
    ]);
    checked.add(&[
        crate::stereo_export::StereoAlgorithm::Sgbm,
        crate::stereo_export::StereoAlgorithm::Bm,
    ]);
    checked.add(&[
        crate::aruco::Dictionary::Aruco4x4_50,
        crate::aruco::Dictionary::AprilTag36h11,
    ]);
    checked.add(&[
        crate::aruco::Sampler::Point,
        crate::aruco::Sampler::Mean3x3Otsu,
        crate::aruco::Sampler::Mean3x3BestHammingPerspective,
    ]);
    checked.add(&[
        crate::aruco::LossSearch::Off,
        crate::aruco::LossSearch::Recover,
    ]);
    checked.add(&[
        crate::aruco::InputTransferSetting::FromFrame,
        crate::aruco::InputTransferSetting::Bt709,
    ]);
    checked.add(&[
        crate::aruco::CalibrationUncertainty::FromCalibration,
        crate::aruco::CalibrationUncertainty::Custom,
    ]);
    checked.add(&[
        crate::ml::MlAccelerator::Auto,
        crate::ml::MlAccelerator::Cpu,
        crate::ml::MlAccelerator::Npu,
    ]);
    checked.add(&[
        crate::ml_infer::MlTask::Auto,
        crate::ml_infer::MlTask::Detect,
        crate::ml_infer::MlTask::Classify,
        crate::ml_infer::MlTask::Depth,
    ]);
    checked.add(&[
        crate::ml_infer::MlOutput::default(),
        crate::ml_infer::MlOutput {
            task: "detect".to_owned(),
            model: "yolov8n.tflite".to_owned(),
            frame_width: 640,
            frame_height: 480,
            detections: vec![crate::ml_infer::MlInferDetection2d {
                class_id: 0,
                label: "person".to_owned(),
                score: 0.95,
                x: 40.0,
                y: 30.0,
                w: 100.0,
                h: 200.0,
            }],
            classes: vec![crate::ml_infer::MlInferClassScore {
                class_id: 0,
                label: "person".to_owned(),
                score: 0.95,
            }],
            depth_min_m: 0.5,
            depth_max_m: 8.0,
            output_shape: vec![1, 84, 8400],
        },
    ]);
    checked.add(&[
        crate::mapping::LensSetting::Auto,
        crate::mapping::LensSetting::Pinhole,
        crate::mapping::LensSetting::Fisheye,
    ]);
    checked.add(&[
        crate::backend::ComputeBackend::Auto,
        crate::backend::ComputeBackend::Cpu,
        crate::backend::ComputeBackend::Gpu,
    ]);
    checked.add(&[
        crate::calibration::CaptureMode::Auto,
        crate::calibration::CaptureMode::Manual,
    ]);
    checked.add(&[
        crate::atomic_mapping::AtomicFeatureDetector::Fast,
        crate::atomic_mapping::AtomicFeatureDetector::Gftt,
        crate::atomic_mapping::AtomicFeatureDetector::Orb,
    ]);
    checked.add(&[
        crate::atomic_mapping::VoKeyframe::default(),
        crate::atomic_mapping::VoKeyframe {
            id: 7,
            frame: 42,
            stamp: STAMP,
            reference_from_camera: pose3(0.5),
            median_parallax_px: 14.25,
            inlier_count: 32,
            points: vec![crate::atomic_mapping::VoKeyframePoint {
                track_id: 11,
                x: 1.25,
                y: -0.5,
                z: 3.0,
                u: 320.5,
                v: 240.25,
            }],
        },
    ]);
    checked.add(&[
        crate::atomic_mapping::MapState::default(),
        crate::atomic_mapping::MapState {
            revision: 3,
            frame: 42,
            stamp: STAMP,
            tracking_state: "tracking".to_owned(),
            anchored: true,
            world_frame: true,
            pose: pose3(-0.25),
            keyframe_count: 1,
            point_count: 1,
            tag_count: 1,
            keyframes: vec![crate::atomic_mapping::MapKeyframeSummary {
                id: 7,
                frame: 42,
                pose: pose3(0.5),
            }],
            points: vec![crate::atomic_mapping::MapPoint3 {
                id: 11,
                x: 1.25,
                y: -0.5,
                z: 3.0,
                observations: 4,
            }],
            tags: vec![crate::atomic_mapping::MapTagAnchor {
                id: 3,
                side_m: 0.1651,
                pose: pose3(1.0),
            }],
        },
    ]);
    checked.add(&[
        crate::atomic_depth::DepthConfidence::default(),
        crate::atomic_depth::DepthConfidence {
            stamp: STAMP,
            width: 2,
            height: 2,
            scores: vec![0.0, 0.5, 0.75, 1.0],
        },
    ]);
    checked.add(&[
        crate::atomic_depth::DepthPointCloud::default(),
        crate::atomic_depth::DepthPointCloud {
            frame: 9,
            stamp: STAMP,
            world_frame: true,
            width: 160,
            height: 120,
            points: vec![crate::atomic_depth::ColoredPoint3 {
                x: 0.5,
                y: -0.25,
                z: 2.0,
                r: 120,
                g: 180,
                b: 240,
            }],
        },
    ]);
}

fn has_opaque(expr: &TypeExpr) -> bool {
    match expr {
        TypeExpr::Scalar(_) => false,
        TypeExpr::Opaque(_) => true,
        TypeExpr::Optional(inner) | TypeExpr::List(inner) => has_opaque(inner),
        TypeExpr::Map(key, value) => has_opaque(key) || has_opaque(value),
        TypeExpr::Tuple(items) => items.iter().any(has_opaque),
        TypeExpr::Struct(fields) => fields.iter().any(|field| has_opaque(&field.ty)),
        TypeExpr::Enum(variants) => variants
            .iter()
            .any(|variant| variant.payload.as_ref().is_some_and(has_opaque)),
    }
}

/// Each type's form and its expression's codec write the same bytes for the
/// same value, and each reads the other's.
#[test]
fn every_wire_form_is_its_expressions_bytes() {
    let checked = checked();
    let failures: Vec<String> = checked
        .results
        .iter()
        .flat_map(|(key, results)| {
            results.iter().enumerate().filter_map(move |(at, result)| {
                result
                    .as_ref()
                    .err()
                    .map(|error| format!("{key} (sample {at}): {error}"))
            })
        })
        .collect();
    assert!(
        failures.is_empty(),
        "wire forms that disagree with their type expressions:\n{}",
        failures.join("\n")
    );
}

/// Every Eidos keyed type the plugin declares with a structure a host's codec
/// is built from is checked above, and only declared types are. (Daedalus's
/// own keys, `u32`, `string` and the rest, are its forms and its expressions.)
#[test]
fn every_declared_keyed_type_is_walked() {
    let mut registry = Registry::new();
    crate::register(&mut registry).expect("register eidos nodes");
    let checked = checked();
    let mut problems = Vec::new();
    let structured: Vec<&str> = registry
        .types()
        .records()
        .filter(|record| record.key.as_str().starts_with("eidos:") && !has_opaque(&record.expr))
        .map(|record| record.key.as_str())
        .collect();
    for key in &structured {
        if !checked.results.contains_key(*key) {
            problems.push(format!(
                "{key} is declared with a structure a host builds a codec from, and isn't walked"
            ));
        }
    }
    for key in checked.results.keys() {
        if !structured.contains(&key.as_str()) {
            problems.push(format!("{key} is walked but not declared"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// A drifted form is caught: the reject reason written as one byte (as it
/// was) where its expression says a `u32` index.
#[test]
fn a_form_that_drifts_from_its_expression_fails() {
    #[derive(Debug, PartialEq)]
    struct Drifted(u8);
    impl WireForm for Drifted {
        fn wire_len(&self) -> usize {
            1
        }
        fn write_wire(&self, out: &mut [u8]) -> usize {
            out[0] = self.0;
            1
        }
        fn read_wire(bytes: &[u8]) -> Option<(Self, usize)> {
            Some((Self(*bytes.first()?), 1))
        }
    }
    impl Typed for Drifted {
        const KEY: daedalus_types::TypeKey = daedalus_types::TypeKey::new("eidos:test.drifted");
        const EXPR: TypeExpr = TypeExpr::Scalar(daedalus_types::Scalar::U32);
    }
    assert!(agrees(&Drifted(4)).is_err());
}
