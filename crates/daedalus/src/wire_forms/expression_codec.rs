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
//! against them): a keyed type with no opaque part has to be checked here, or
//! be named as having no wire form, and that is checked too. A new keyed type,
//! a form that drifts from its expression, or a form added to a type listed as
//! having none fails at once.

use std::collections::BTreeMap;
use std::fmt::Debug;
use std::marker::PhantomData;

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
    CalibrationStatus, MultiTagPose as InnerMultiTagPose, MultiTagTagPose, PixelCoordinate,
    PoseCandidate, RotationMatrix3, Se3Transform, SquarePoseSolution, Translation3,
};

use crate::aruco::{Dictionary, Lens};
use crate::calibration::{
    CalibrationCoverage, CalibrationFrameView, CalibrationReport, CalibrationTarget,
    CalibrationViewIds, TargetKind, ViewRms,
};
use crate::types::{
    CameraCalibration, CameraExtrinsics, CameraPrior, CameraUncertainty, Detections, KnownTagPoses,
    KnownTagValue, MultiTagPose, Pose3, Quads, RefinedCorners, RejectedMarkers, TagPoseSolutions,
    TagPoses, UncertaintyKind, UnitQuaternion, Vector3,
};

/// Whether a type has a [`WireForm`], asked of a concrete type: a method on
/// the probe itself is found before the one on a reference to it.
struct Probe<T>(PhantomData<T>);

trait HasForm {
    fn has_form(&self) -> bool {
        true
    }
}

impl<T: WireForm> HasForm for Probe<T> {}

trait NoForm {
    fn has_form(&self) -> bool {
        false
    }
}

impl<T> NoForm for &Probe<T> {}

macro_rules! has_form {
    ($ty:ty) => {
        (&Probe::<$ty>(PhantomData)).has_form()
    };
}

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

/// Every type with a form, with samples that set every field, every
/// optional both ways and every list empty and not.
fn checked() -> Checked {
    let mut checked = Checked::default();
    checked.add(&[
        Quads::default(),
        Quads {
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
            detections: ArucoDetections {
                items: vec![detection(17, 2), detection(4_000_000, 3)],
            },
            subpixel: InnerRefinedCorners {
                items: vec![refined(10.5, 20.25, true)],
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
            corners: InnerRefinedCorners {
                items: vec![refined(0.5, 0.25, true), refined(7.0, 9.0, false)],
            },
        },
    ]);
    checked.add(&[
        TagPoses::default(),
        TagPoses {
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
            },
            covariance: Some(covariance(4.0)),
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
                },
                ViewRms {
                    view_id: 9,
                    tag: u32::MAX,
                    rms_px: 0.5,
                },
            ],
            coverage: coverage(),
            tilt_max_deg: 64.05,
            tilt_spread_deg: 41.73,
        },
    ]);
    checked
}

/// Keyed types with no opaque part that have no wire form: a plugin's node
/// can't carry one across its boundary (the planner refuses such a graph),
/// so no host codec ever meets their bytes. Each is probed: a form added to
/// one moves it to [`checked`], with samples.
fn without_form() -> Vec<(String, bool)> {
    macro_rules! none {
        ($($ty:ty),* $(,)?) => {
            vec![$((<$ty as Typed>::KEY.as_str().to_owned(), has_form!($ty))),*]
        };
    }
    none![
        crate::dense::DenseDepth,
        crate::dense::DenseMeshChunks,
        crate::dense::DenseStatus,
        crate::dense::DenseTiming,
        crate::dense::DenseTransforms,
        crate::mapping::MapDelta,
        crate::mapping::MapDeltaLog,
        crate::mapping::MapPose,
        crate::mapping::MapSnapshot,
        crate::mapping::MapTiming,
        crate::mapping::MapTrajectory,
        crate::types::FeatureTracks,
        crate::types::ImagePoints,
        crate::types::ObjectPoints,
        crate::types::PnpPose,
        crate::types::Sim3Graph,
        crate::types::Sim3Solution,
    ]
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
/// is built from is checked above, or named as having no form; and the lists
/// hold only declared types. (Daedalus's own keys, `u32`, `string` and the
/// rest, are its forms and its expressions.)
#[test]
fn every_declared_keyed_type_is_walked() {
    let mut registry = Registry::new();
    crate::register(&mut registry).expect("register eidos nodes");
    let checked = checked();
    let without = without_form();
    let mut problems = Vec::new();
    for (key, has) in &without {
        if *has {
            problems.push(format!(
                "{key} has a wire form now: check it with samples, not as formless"
            ));
        }
    }
    let structured: Vec<&str> = registry
        .types()
        .records()
        .filter(|record| record.key.as_str().starts_with("eidos:") && !has_opaque(&record.expr))
        .map(|record| record.key.as_str())
        .collect();
    for key in &structured {
        let in_checked = checked.results.contains_key(*key);
        let in_without = without.iter().any(|(k, _)| k == key);
        if !in_checked && !in_without {
            problems.push(format!(
                "{key} is declared with a structure a host builds a codec from, and isn't walked"
            ));
        }
    }
    for key in checked
        .results
        .keys()
        .chain(without.iter().map(|(key, _)| key))
    {
        if !structured.contains(&key.as_str()) {
            problems.push(format!("{key} is walked but not declared"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The probe tells a type with a form from one without, so the formless list
/// can't hide a form.
#[test]
fn the_probe_sees_a_form() {
    assert!(has_form!(Detections));
    assert!(has_form!(CalibrationViewIds));
    assert!(!has_form!(crate::mapping::MapPose));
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
