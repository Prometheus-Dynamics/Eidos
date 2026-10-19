//! Uncertainty of a pose: its covariance in the pose's own frame, and the
//! standard deviations a viewer shows.
//!
//! The covariance is the one [`refine_pose_covariance`] returns for the
//! camera from the object (`sigma^2 (J^T W J)^-1`, rotation increment first,
//! then translation). A pose is the camera's pose in the reference frame,
//! the inverse of that, so its covariance follows from the first-order
//! perturbation of the inverse: with `R`, `t` the camera-from-object pose,
//! a perturbation `(w, u)` of it moves the reference-frame pose by
//! `(-R^T w, -R^T u - R^T [t]x w)`.
//!
//! [`refine_pose_covariance`]: eidos_calibration::refine_pose_covariance

use crate::Se3Transform;
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// A pose's standard deviations: metres for the position, degrees for each
/// of the rotation's three axes (roll, pitch, yaw order of the rotation
/// increment's axes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PoseSigma {
    pub position_m: [f64; 3],
    pub rotation_deg: [f64; 3],
}

/// The covariance of the reference-frame pose `reference_from_camera`, given
/// the covariance of its camera-from-object inverse (`[rotation; translation]`
/// increments, 6x6).
pub fn reference_pose_covariance(
    camera_from_object: &[[f64; 6]; 6],
    reference_from_camera: &Se3Transform,
) -> [[f64; 6]; 6] {
    // The camera-from-object pose is the inverse of the given one.
    let p = reference_from_camera.rotation.m;
    let t = reference_from_camera.translation;
    // Camera translation: -P_R^T P_t, with P_R the reference pose's rotation.
    let rc = [
        [p[0][0], p[1][0], p[2][0]],
        [p[0][1], p[1][1], p[2][1]],
        [p[0][2], p[1][2], p[2][2]],
    ];
    let tc = [
        -(rc[0][0] * t.x + rc[0][1] * t.y + rc[0][2] * t.z),
        -(rc[1][0] * t.x + rc[1][1] * t.y + rc[1][2] * t.z),
        -(rc[2][0] * t.x + rc[2][1] * t.y + rc[2][2] * t.z),
    ];
    // The reference-frame pose's rotation is R^T = p; the map's blocks are
    // -p (rotation), -p [t]x (rotation into translation) and -p (translation).
    let skew = [
        [0.0, -tc[2], tc[1]],
        [tc[2], 0.0, -tc[0]],
        [-tc[1], tc[0], 0.0],
    ];
    let mut j = [[0.0f64; 6]; 6];
    for r in 0..3 {
        for c in 0..3 {
            let mut ps = 0.0;
            for k in 0..3 {
                ps += p[r][k] * skew[k][c];
            }
            j[r][c] = -p[r][c];
            j[3 + r][c] = -ps;
            j[3 + r][3 + c] = -p[r][c];
        }
    }
    // J C J^T.
    let mut jc = [[0.0f64; 6]; 6];
    for r in 0..6 {
        for c in 0..6 {
            jc[r][c] = (0..6).map(|k| j[r][k] * camera_from_object[k][c]).sum();
        }
    }
    let mut out = [[0.0f64; 6]; 6];
    for r in 0..6 {
        for c in 0..6 {
            out[r][c] = (0..6).map(|k| jc[r][k] * j[c][k]).sum();
        }
    }
    out
}

/// The standard deviations of a 6x6 `[rotation; translation]` covariance.
pub fn pose_sigma(covariance: &[[f64; 6]; 6]) -> PoseSigma {
    let sd = |i: usize| covariance[i][i].max(0.0).sqrt();
    PoseSigma {
        position_m: [sd(3), sd(4), sd(5)],
        rotation_deg: [sd(0), sd(1), sd(2)].map(f64::to_degrees),
    }
}
