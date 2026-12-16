//! The serde wire types of `daedalus::types` that a downstream application decodes as JSON. Each
//! sample serializes to the JSON pinned here and reads back to the same value,
//! so a rename, a default or a serde attribute change shows up as a failure.

use eidos_daedalus::aruco::Lens;
use eidos_daedalus::types::{
    CameraCalibration, CameraExtrinsics, CameraPrior, KnownTagPoses, KnownTagValue, Pose3,
};

fn sample_camera() -> CameraCalibration {
    CameraCalibration {
        lens: Lens::Fisheye,
        fx: 566.5,
        fy: 565.25,
        cx: 627.25,
        cy: 351.75,
        skew: 0.0,
        k1: 0.028081537411168825,
        k2: -0.01,
        k3: 0.0,
        k4: 0.0,
        k5: 0.0,
        k6: 0.0,
        p1: 0.0,
        p2: 0.0,
        width: 1280,
        height: 800,
        uncertainty: None,
        prior: Some(CameraPrior {
            fx: 566.5,
            fy: 565.25,
            cx: 627.25,
            cy: 351.75,
            k1: 0.028,
            k2: -0.01,
            k3: 0.0,
            k4: 0.0,
            p1: 0.0,
            p2: 0.0,
            width: 1280,
            height: 800,
            sigma: 2.0,
            sigma_principal: 1.0,
            sigma_distortion: 0.01,
        }),
    }
}

fn sample_extrinsics() -> CameraExtrinsics {
    CameraExtrinsics {
        rig_from_camera: Pose3::default(),
    }
}

fn sample_known_tags() -> KnownTagPoses {
    KnownTagPoses {
        tags: vec![KnownTagValue {
            id: 3,
            side: 0.1651,
            reference_from_tag: Pose3::default(),
            placement_covariance: None,
            placement_sigma_m: Some(0.01),
            placement_sigma_rad: None,
        }],
    }
}

const CAMERA_JSON: &str = r#"{"lens":"fisheye","fx":566.5,"fy":565.25,"cx":627.25,"cy":351.75,"skew":0.0,"k1":0.028081537411168825,"k2":-0.01,"k3":0.0,"k4":0.0,"k5":0.0,"k6":0.0,"p1":0.0,"p2":0.0,"width":1280,"height":800,"uncertainty":null,"prior":{"fx":566.5,"fy":565.25,"cx":627.25,"cy":351.75,"k1":0.028,"k2":-0.01,"k3":0.0,"k4":0.0,"p1":0.0,"p2":0.0,"width":1280,"height":800,"sigma":2.0,"sigma_principal":1.0,"sigma_distortion":0.01}}"#;
const EXTRINSICS_JSON: &str = r#"{"rig_from_camera":{"translation":{"x":0.0,"y":0.0,"z":0.0},"rotation":{"w":1.0,"x":0.0,"y":0.0,"z":0.0}}}"#;
const KNOWN_JSON: &str = r#"[{"id":3,"side":0.1651,"reference_from_tag":{"translation":{"x":0.0,"y":0.0,"z":0.0},"rotation":{"w":1.0,"x":0.0,"y":0.0,"z":0.0}},"placement_covariance":null,"placement_sigma_m":0.01,"placement_sigma_rad":null}]"#;

/// Serializes to exactly the pinned JSON, and the pinned JSON reads back to
/// the sample.
fn pin<T>(sample: &T, json: &str)
where
    T: serde::Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug,
{
    assert_eq!(serde_json::to_string(sample).expect("serialize"), json);
    let back: T = serde_json::from_str(json).expect("deserialize");
    assert_eq!(&back, sample);
}

#[test]
fn camera_calibration_wire_json_is_pinned() {
    pin(&sample_camera(), CAMERA_JSON);
}

#[test]
fn camera_extrinsics_wire_json_is_pinned() {
    pin(&sample_extrinsics(), EXTRINSICS_JSON);
}

#[test]
fn known_tag_poses_wire_json_is_pinned() {
    pin(&sample_known_tags(), KNOWN_JSON);
}

#[test]
fn a_partial_camera_reads_with_defaults() {
    // The wire types are `#[serde(default)]`: a host may send a subset.
    let camera: CameraCalibration =
        serde_json::from_str(r#"{"fx":500.0,"width":640}"#).expect("partial");
    assert_eq!(camera.fx, 500.0);
    assert_eq!(camera.width, 640);
    assert_eq!(camera.height, 0);
    assert!(camera.prior.is_none());
}
