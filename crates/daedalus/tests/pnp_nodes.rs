//! The calibration PnP nodes, called directly on synthetic scenes whose pose
//! is known, and their catalog declarations.

mod common;

use daedalus::data::model::TypeExpr;
use daedalus::registry::capability::NodeDecl;
use daedalus::registry::ids::NodeId;
use eidos_calibration::{
    CameraCalibration as SolverCalibration, PnpMethod, PnpRefineConfig, RobustLoss, Se3Transform,
    project_camera_point, solve_pnp, square_object_corners, transform_point,
};
use eidos_daedalus::pnp::{
    PnpAlgorithm, PnpConfig, PnpState, PoseRefineConfig, RansacPnpConfig, RansacSample,
    SquarePnpConfig, pnp_impl, pnp_ransac_impl, pnp_refine_impl, pnp_square_impl,
};
use eidos_daedalus::types::{
    CameraCalibration, ImagePoint, ImagePoints, ObjectPoint, ObjectPoints, PnpPose, Pose3,
    UnitQuaternion, Vector3,
};

fn decl(id: &str) -> NodeDecl {
    common::registry()
        .combined_transport_capabilities()
        .expect("capabilities")
        .nodes()
        .get(&NodeId::new(id))
        .unwrap_or_else(|| panic!("node {id} is registered"))
        .clone()
}

fn port_key(ports: &[daedalus::registry::capability::PortDecl], name: &str) -> String {
    ports
        .iter()
        .find(|port| port.name == name)
        .unwrap_or_else(|| panic!("port {name}"))
        .type_key
        .to_string()
}

/// A 640x480 pinhole camera with some radial distortion.
fn camera() -> CameraCalibration {
    CameraCalibration {
        fx: 520.0,
        fy: 515.0,
        cx: 320.0,
        cy: 240.0,
        k1: -0.05,
        k2: 0.01,
        width: 640,
        height: 480,
        ..CameraCalibration::default()
    }
}

/// A pose with a rotation of about 0.5 rad and a translation of 2 m in front.
fn truth() -> Se3Transform {
    let (w, x, y, z): (f64, f64, f64, f64) = (0.9, 0.2, 0.3, 0.1);
    let n = (w * w + x * x + y * y + z * z).sqrt();
    let pose = Pose3 {
        translation: Vector3 {
            x: 0.1,
            y: -0.05,
            z: 2.0,
        },
        rotation: UnitQuaternion {
            w: w / n,
            x: x / n,
            y: y / n,
            z: z / n,
        },
    };
    pose.to_se3()
}

/// Object points, not coplanar: a 3D grid of spacing 0.1 m.
fn object_grid() -> Vec<eidos_calibration::Point3> {
    let mut points = Vec::new();
    for i in 0..3 {
        for j in 0..3 {
            for k in 0..2 {
                points.push(eidos_calibration::Point3 {
                    x: -0.1 + 0.1 * f64::from(i),
                    y: -0.1 + 0.1 * f64::from(j),
                    z: 0.05 * f64::from(k) + 0.02 * f64::from(i * j),
                });
            }
        }
    }
    points
}

/// Projects `object` through `pose` and the camera.
fn project(
    object: &[eidos_calibration::Point3],
    pose: &Se3Transform,
    calibration: &SolverCalibration,
) -> Vec<eidos_calibration::PixelCoordinate> {
    object
        .iter()
        .map(|&p| project_camera_point(transform_point(pose, p), *calibration).expect("in front"))
        .collect()
}

fn to_points(object: &[eidos_calibration::Point3]) -> ObjectPoints {
    ObjectPoints {
        points: object
            .iter()
            .map(|p| ObjectPoint {
                x: p.x,
                y: p.y,
                z: p.z,
            })
            .collect(),
    }
}

fn to_pixels(pixels: &[eidos_calibration::PixelCoordinate]) -> ImagePoints {
    ImagePoints {
        points: pixels
            .iter()
            .map(|p| ImagePoint { x: p.u, y: p.v })
            .collect(),
        image: None,
    }
}

fn assert_pose_near(actual: &Pose3, expected: &Se3Transform, tolerance: f64) {
    let got = actual.to_se3();
    for (a, b) in got
        .rotation
        .m
        .iter()
        .flatten()
        .zip(expected.rotation.m.iter().flatten())
    {
        assert!((a - b).abs() < tolerance, "rotation {a} vs {b}");
    }
    let (t, e) = (got.translation, expected.translation);
    assert!((t.x - e.x).abs() < tolerance, "tx {} vs {}", t.x, e.x);
    assert!((t.y - e.y).abs() < tolerance, "ty {} vs {}", t.y, e.y);
    assert!((t.z - e.z).abs() < tolerance, "tz {} vs {}", t.z, e.z);
}

fn calibration() -> SolverCalibration {
    camera().calibration()
}

#[test]
fn square_pnp_recovers_the_pose_of_a_tag() {
    let pose = truth();
    let object = square_object_corners(0.2);
    let pixels = project(&object, &pose, &calibration());
    let corners = to_pixels(&pixels);
    let mut state = PnpState::default();
    let out = pnp_square_impl(
        &corners,
        Some(camera()),
        SquarePnpConfig {
            side: 0.2,
            refine_iterations: 20,
        },
        &mut state,
    )
    .expect("square pnp");
    assert!(out.valid);
    assert_pose_near(&out.pose, &pose, 1e-6);
    assert!(out.rms_px < 1e-6, "rms {}", out.rms_px);
    assert_eq!(out.inliers, vec![0, 1, 2, 3]);
    assert!(out.ambiguity < 0.01, "ambiguity {}", out.ambiguity);
}

#[test]
fn every_solver_recovers_the_pose_of_noise_free_points() {
    let pose = truth();
    let object = object_grid();
    let pixels = project(&object, &pose, &calibration());
    let (objects, images) = (to_points(&object), to_pixels(&pixels));
    for algorithm in [PnpAlgorithm::Sqpnp, PnpAlgorithm::Epnp, PnpAlgorithm::P3p] {
        let mut state = PnpState::default();
        let out = pnp_impl(
            &objects,
            &images,
            Some(camera()),
            PnpConfig {
                algorithm,
                refine_iterations: 20,
            },
            &mut state,
        )
        .expect("pnp");
        assert!(out.valid, "{algorithm:?}");
        assert_pose_near(&out.pose, &pose, 1e-6);
        assert_eq!(out.inliers.len(), object.len());

        // The node is the solver, not a copy of it.
        let direct = solve_pnp(
            &object,
            &pixels,
            &calibration(),
            match algorithm {
                PnpAlgorithm::Sqpnp => PnpMethod::Sqpnp,
                PnpAlgorithm::Epnp => PnpMethod::Epnp,
                PnpAlgorithm::P3p => PnpMethod::P3p,
            },
            PnpRefineConfig {
                max_iterations: 20,
                loss: RobustLoss::L2,
            },
        )
        .expect("direct solve");
        assert_pose_near(&out.pose, &direct.camera_from_object, 1e-12);
    }
}

#[test]
fn ransac_finds_the_inliers_of_a_corrupted_set() {
    let pose = truth();
    let object = object_grid();
    let mut pixels = project(&object, &pose, &calibration());
    let outliers = [1usize, 5, 9, 12, 16];
    for &i in &outliers {
        pixels[i].u += 60.0;
        pixels[i].v -= 45.0;
    }
    let mut state = PnpState::default();
    let out = pnp_ransac_impl(
        &to_points(&object),
        &to_pixels(&pixels),
        Some(camera()),
        RansacPnpConfig {
            max_iterations: 500,
            seed: 7,
            sample: RansacSample::P3p,
            ..RansacPnpConfig::default()
        },
        &mut state,
    )
    .expect("ransac pnp");
    assert!(out.valid);
    assert_pose_near(&out.pose, &pose, 1e-6);
    let expected: Vec<u32> = (0..object.len() as u32)
        .filter(|i| !outliers.contains(&(*i as usize)))
        .collect();
    assert_eq!(out.inliers, expected);
}

#[test]
fn refinement_pulls_a_perturbed_pose_back() {
    let pose = truth();
    let object = object_grid();
    let pixels = project(&object, &pose, &calibration());
    let mut perturbed = pose;
    perturbed.translation.x += 0.03;
    perturbed.translation.z -= 0.05;
    let start = PnpPose {
        valid: true,
        pose: Pose3::from_se3(&perturbed),
        rms_px: 0.0,
        ambiguity: 0.0,
        inliers: (0..object.len() as u32).collect(),
    };
    let mut state = PnpState::default();
    let out = pnp_refine_impl(
        &start,
        &to_points(&object),
        &to_pixels(&pixels),
        Some(camera()),
        PoseRefineConfig {
            refine_iterations: 50,
        },
        &mut state,
    )
    .expect("refine");
    assert!(out.valid);
    assert_pose_near(&out.pose, &pose, 1e-6);
    assert_eq!(out.inliers.len(), object.len());
}

#[test]
fn no_camera_or_an_invalid_pose_is_no_pose() {
    let pose = truth();
    let object = object_grid();
    let pixels = project(&object, &pose, &calibration());
    let mut state = PnpState::default();
    let out = pnp_impl(
        &to_points(&object),
        &to_pixels(&pixels),
        None,
        PnpConfig::default(),
        &mut state,
    )
    .expect("pnp without a camera");
    assert!(!out.valid);
    assert!(out.inliers.is_empty());

    let refined = pnp_refine_impl(
        &PnpPose::default(),
        &to_points(&object),
        &to_pixels(&pixels),
        Some(camera()),
        PoseRefineConfig::default(),
        &mut state,
    )
    .expect("refine of no pose");
    assert!(!refined.valid);

    // A valid pose that refinement cannot improve (no camera: nothing is
    // solved) comes out unchanged.
    let start = PnpPose {
        valid: true,
        pose: Pose3::from_se3(&pose),
        rms_px: 0.5,
        ambiguity: 0.25,
        inliers: vec![0, 2, 4],
    };
    let passed = pnp_refine_impl(
        &start,
        &to_points(&object),
        &to_pixels(&pixels),
        None,
        PoseRefineConfig::default(),
        &mut state,
    )
    .expect("refine without a camera");
    assert_eq!(*passed, start);
}

#[test]
fn mismatched_point_lists_are_graph_errors() {
    let object = object_grid();
    let pixels = project(&object, &truth(), &calibration());
    let mut state = PnpState::default();
    let short = to_pixels(&pixels[..5]);
    assert!(
        pnp_impl(
            &to_points(&object),
            &short,
            Some(camera()),
            PnpConfig::default(),
            &mut state
        )
        .is_err()
    );
    let corners = to_pixels(&pixels[..3]);
    assert!(
        pnp_square_impl(
            &corners,
            Some(camera()),
            SquarePnpConfig::default(),
            &mut state
        )
        .is_err()
    );
}

#[test]
fn pnp_nodes_declare_their_typed_ports() {
    let square = decl("eidos:calibration.pnp_square");
    assert_eq!(port_key(&square.inputs, "corners"), "eidos:image_points");
    assert_eq!(
        port_key(&square.inputs, "camera"),
        "eidos:camera_calibration"
    );
    assert_eq!(port_key(&square.outputs, "pose"), "eidos:pnp_pose");

    let general = decl("eidos:calibration.pnp");
    assert_eq!(
        port_key(&general.inputs, "object_points"),
        "eidos:object_points"
    );
    assert_eq!(
        port_key(&general.inputs, "image_points"),
        "eidos:image_points"
    );
    let algorithm = general
        .inputs
        .iter()
        .find(|port| port.name == "algorithm")
        .expect("algorithm port");
    assert_eq!(
        algorithm.schema,
        Some(TypeExpr::Opaque("eidos:pnp_algorithm".into()))
    );

    let ransac = decl("eidos:calibration.pnp_ransac");
    assert_eq!(port_key(&ransac.outputs, "pose"), "eidos:pnp_pose");
    let refine = decl("eidos:calibration.pnp_refine");
    assert_eq!(port_key(&refine.inputs, "pose"), "eidos:pnp_pose");
    assert_eq!(port_key(&refine.outputs, "pose"), "eidos:pnp_pose");
}
