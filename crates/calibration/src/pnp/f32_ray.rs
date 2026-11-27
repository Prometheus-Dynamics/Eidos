//! Pure-`f32`, zero-allocation, `#![no_std]` 2D-to-3D ray unprojection and
//! ground-plane (horizontal plane) metric localization for hardware-FPU 32-bit
//! MCUs (`riscv32imafc`, `xtensa`, `thumbv7em-eabihf`).
//!
//! Turns any detected 2D pixel coordinate (such as a colour-blob centroid or
//! bright-spot pixel) into:
//! 1. An exact unit 3D bearing ray in the camera optical frame
//!    ([`unproject_pixel_ray_f32`] / [`try_unproject_pixel_ray_f32`]),
//!    supporting undistorted pinhole, Brown-Conrady radial/tangential
//!    distortion (pure-`f32` iterative undistortion), and equidistant fisheye
//!    lenses with zero `f64` and zero `libm` trig/sqrt calls.
//! 2. An exact 3D metric field `(x, y, plane_z_m)` intersection on any known
//!    horizontal plane `z = plane_z_m` ([`intersect_ray_plane_f32`] /
//!    [`project_pixel_to_plane_f32`]).

use super::f32_multitag::Se3F32;
use super::f32_square::{PreparedCameraF32, rsqrt_positive_f32};

/// Fallible pure-`f32` 2D pixel to unit 3D camera-frame bearing ray
/// unprojection (`||ray|| == 1`, `ray[2] > 0`).
///
/// Supports undistorted pinhole, Brown-Conrady radial/tangential distortion
/// (via pure-`f32` iterative undistortion), and equidistant fisheye optics
/// with zero heap allocations, zero `unsafe`, zero `f64`, and zero `libm`
/// trig/sqrt calls.
///
/// Returns `None` if `(u, v)` is non-finite or lies outside the lens model's
/// invertible domain.
#[inline]
pub fn try_unproject_pixel_ray_f32(camera: &PreparedCameraF32, u: f32, v: f32) -> Option<[f32; 3]> {
    let [nx, ny] = camera.unproject_pixel([u, v])?;
    let norm_sq = nx * nx + ny * ny + 1.0;
    if !norm_sq.is_finite() {
        return None;
    }
    let inv_norm = rsqrt_positive_f32(norm_sq);
    Some([nx * inv_norm, ny * inv_norm, inv_norm])
}

/// Pure-`f32` 2D pixel `(u, v)` to unit 3D bearing ray `[rx, ry, rz]` in the
/// camera optical frame (`x` right, `y` down, `z` forward, `||ray|| == 1`).
///
/// Supports pinhole, radial-5/rational distortion, and equidistant fisheye
/// models via [`PreparedCameraF32`] with zero `f64` and zero `libm` trig calls.
/// If `(u, v)` is non-finite or outside the lens model's invertible cone,
/// returns the optical axis `[0.0, 0.0, 1.0]`.
#[inline]
pub fn unproject_pixel_ray_f32(camera: &PreparedCameraF32, u: f32, v: f32) -> [f32; 3] {
    try_unproject_pixel_ray_f32(camera, u, v).unwrap_or([0.0, 0.0, 1.0])
}

/// Intersects a camera-frame bearing ray `cam_ray` emitted from a camera at
/// pose `field_from_camera` with the horizontal field plane `z = plane_z_m`,
/// returning the exact metric 3D field point `[x, y, plane_z_m]`.
///
/// Works for any positive-scaled `cam_ray` (unit or unnormalized). Returns
/// `None` if any input is non-finite, the ray is nearly parallel to the plane
/// (`|dir_z| <= 1e-6`), or the intersection lies behind the camera (`t <= 1e-6`).
#[inline]
pub fn intersect_ray_plane_f32(
    field_from_camera: &Se3F32,
    cam_ray: [f32; 3],
    plane_z_m: f32,
) -> Option<[f32; 3]> {
    let r = field_from_camera.rotation;
    let o = field_from_camera.translation;
    let dx = r[0][0] * cam_ray[0] + r[0][1] * cam_ray[1] + r[0][2] * cam_ray[2];
    let dy = r[1][0] * cam_ray[0] + r[1][1] * cam_ray[1] + r[1][2] * cam_ray[2];
    let dz = r[2][0] * cam_ray[0] + r[2][1] * cam_ray[1] + r[2][2] * cam_ray[2];
    if !(dx + dy + dz + o[0] + o[1] + o[2] + plane_z_m).is_finite() || dz.abs() <= 1e-6 {
        return None;
    }
    let t = (plane_z_m - o[2]) / dz;
    if !t.is_finite() || t <= 1e-6 {
        return None;
    }
    let px = o[0] + t * dx;
    let py = o[1] + t * dy;
    if !(px + py).is_finite() {
        return None;
    }
    Some([px, py, plane_z_m])
}

/// Convenience helper combining [`try_unproject_pixel_ray_f32`] and
/// [`intersect_ray_plane_f32`] to map a 2D pixel `(u, v)` directly to its 3D
/// metric field coordinate `[x, y, plane_z_m]` on the plane `z = plane_z_m`.
#[inline]
pub fn project_pixel_to_plane_f32(
    camera: &PreparedCameraF32,
    field_from_camera: &Se3F32,
    u: f32,
    v: f32,
    plane_z_m: f32,
) -> Option<[f32; 3]> {
    let ray = try_unproject_pixel_ray_f32(camera, u, v)?;
    intersect_ray_plane_f32(field_from_camera, ray, plane_z_m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        CameraCalibration, CameraCalibrationF32, CameraIntrinsics, DistortionCoefficients,
        LensModel, Point3, Se3Transform, Translation3, project_camera_point_checked, se3_inverse,
    };

    fn se3_to_f32(t: &Se3Transform) -> Se3F32 {
        Se3F32 {
            rotation: [
                [
                    t.rotation.m[0][0] as f32,
                    t.rotation.m[0][1] as f32,
                    t.rotation.m[0][2] as f32,
                ],
                [
                    t.rotation.m[1][0] as f32,
                    t.rotation.m[1][1] as f32,
                    t.rotation.m[1][2] as f32,
                ],
                [
                    t.rotation.m[2][0] as f32,
                    t.rotation.m[2][1] as f32,
                    t.rotation.m[2][2] as f32,
                ],
            ],
            translation: [
                t.translation.x as f32,
                t.translation.y as f32,
                t.translation.z as f32,
            ],
        }
    }

    #[test]
    fn ray_unprojection_and_ground_plane_intersection_match_f64_across_lenses() {
        let cameras = [
            (
                "pinhole_undist",
                CameraCalibration {
                    intrinsics: CameraIntrinsics::new(910.0, 908.0, 640.0, 360.0),
                    distortion: DistortionCoefficients::default(),
                    undistort_iters: 6,
                    lens_model: LensModel::Pinhole,
                },
            ),
            (
                "pinhole_radial5",
                CameraCalibration {
                    intrinsics: CameraIntrinsics::new(910.0, 908.0, 640.0, 360.0),
                    distortion: DistortionCoefficients {
                        k1: -0.25,
                        k2: 0.09,
                        k3: -0.015,
                        p1: 0.0008,
                        p2: -0.0006,
                        ..DistortionCoefficients::default()
                    },
                    undistort_iters: 6,
                    lens_model: LensModel::Pinhole,
                },
            ),
            (
                "fisheye",
                CameraCalibration {
                    intrinsics: CameraIntrinsics::new(430.0, 431.0, 640.0, 360.0),
                    distortion: DistortionCoefficients {
                        k1: -0.035,
                        k2: 0.006,
                        k3: -0.0021,
                        k4: 0.0003,
                        ..DistortionCoefficients::default()
                    },
                    undistort_iters: 6,
                    lens_model: LensModel::Fisheye,
                },
            ),
        ];

        // Camera mounted at z = 0.65 m looking forward (+X field) and pitched
        // downward onto the floor plane (`z = 0.0`) or elevated target plane
        // (`z = 0.12 m`). Columns of `field_from_cam.rotation` are camera axes
        // in field coords:
        //   cam +X (right)  = [0, -1, 0]
        //   cam +Y (down)   = [-sin(p), 0, -cos(p)]   (pitch p = 25 deg down)
        //   cam +Z (forward)= [ cos(p), 0, -sin(p)]
        let pitch = 25.0_f64.to_radians();
        let (sp, cp) = (pitch.sin(), pitch.cos());
        let base_rot = crate::RotationMatrix3 {
            m: [[0.0, -sp, cp], [-1.0, 0.0, 0.0], [0.0, -cp, -sp]],
        };
        let field_from_cam64 = Se3Transform {
            rotation: base_rot,
            translation: Translation3 {
                x: 0.40,
                y: -0.25,
                z: 0.65,
            },
        };
        let cam_from_field64 = se3_inverse(field_from_cam64);
        let field_from_cam32 = se3_to_f32(&field_from_cam64);

        let rcf = cam_from_field64.rotation.m;
        let tcf = cam_from_field64.translation;

        for (cam_name, cal64) in cameras {
            let cal32 = CameraCalibrationF32::from_calibration(&cal64);
            let prep = PreparedCameraF32::new(&cal32).expect("prep");

            for plane_z in [0.0f64, 0.12] {
                let mut tested = 0usize;
                for &(fx, fy) in &[
                    (1.50f64, -0.45),
                    (1.90, -0.20),
                    (2.35, 0.15),
                    (1.75, -0.05),
                    (2.80, -0.60),
                ] {
                    let pc = Point3 {
                        x: rcf[0][0] * fx + rcf[0][1] * fy + rcf[0][2] * plane_z + tcf.x,
                        y: rcf[1][0] * fx + rcf[1][1] * fy + rcf[1][2] * plane_z + tcf.y,
                        z: rcf[2][0] * fx + rcf[2][1] * fy + rcf[2][2] * plane_z + tcf.z,
                    };
                    assert!(pc.z > 0.5, "{cam_name}: point behind camera");
                    let px = project_camera_point_checked(pc, &cal64).expect("project");
                    assert!(
                        (0.0..=1280.0).contains(&px.u) && (0.0..=720.0).contains(&px.v),
                        "{cam_name}: point ({fx},{fy}) projected out of frame ({}, {})",
                        px.u,
                        px.v
                    );
                    tested += 1;
                    let ray = unproject_pixel_ray_f32(&prep, px.u as f32, px.v as f32);
                    let ray_norm = (ray[0] * ray[0] + ray[1] * ray[1] + ray[2] * ray[2]).sqrt();
                    assert!(
                        (ray_norm - 1.0).abs() < 1e-5,
                        "{cam_name}: non-unit ray norm {ray_norm}"
                    );
                    let true_norm = (pc.x * pc.x + pc.y * pc.y + pc.z * pc.z).sqrt();
                    let tx = pc.x / true_norm;
                    let ty = pc.y / true_norm;
                    let tz = pc.z / true_norm;
                    let chord = ((f64::from(ray[0]) - tx).powi(2)
                        + (f64::from(ray[1]) - ty).powi(2)
                        + (f64::from(ray[2]) - tz).powi(2))
                    .sqrt();
                    let ang_err_deg = (2.0 * (0.5 * chord).min(1.0).asin()).to_degrees();
                    assert!(
                        ang_err_deg < 0.01,
                        "{cam_name}: ray bearing error {ang_err_deg:.5} deg"
                    );

                    let hit = intersect_ray_plane_f32(&field_from_cam32, ray, plane_z as f32)
                        .expect("plane hit");
                    let err_mm = ((f64::from(hit[0]) - fx).powi(2)
                        + (f64::from(hit[1]) - fy).powi(2)
                        + (f64::from(hit[2]) - plane_z).powi(2))
                    .sqrt()
                        * 1000.0;
                    assert!(
                        err_mm < 0.5,
                        "{cam_name} z={plane_z} pt=({fx},{fy}): plane err {err_mm:.4} mm"
                    );
                    let hit2 = project_pixel_to_plane_f32(
                        &prep,
                        &field_from_cam32,
                        px.u as f32,
                        px.v as f32,
                        plane_z as f32,
                    )
                    .expect("convenience hit");
                    assert_eq!(hit, hit2);
                }
                assert_eq!(tested, 5);
            }
        }

        // Reject rays pointing away from the plane (upward sky ray when plane is below).
        let sky_ray = [0.0f32, -1.0, 0.0];
        let upward_cam = Se3F32 {
            rotation: [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]],
            translation: [0.0, 0.0, 0.5],
        };
        assert!(intersect_ray_plane_f32(&upward_cam, sky_ray, 0.0).is_none());
        // Reject parallel ray (`dz == 0`).
        assert!(intersect_ray_plane_f32(&upward_cam, [1.0, 0.0, 0.0], 0.0).is_none());
        // Reject non-finite inputs.
        assert!(intersect_ray_plane_f32(&upward_cam, [f32::NAN, 0.0, 1.0], 0.0).is_none());
    }
}
