use super::*;

use eidos_calibration::{
    CameraIntrinsics, DistortionCoefficients, LensModel, PixelCoordinate, RotationMatrix3,
    Translation3, unproject_pixel,
};

const WIDTH: usize = 160;
const HEIGHT: usize = 120;

/// A 160 x 120 camera with no distortion, or a fisheye with `k1` distortion.
fn camera(fisheye: bool) -> CameraCalibration {
    CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: 160.0,
            fy: 160.0,
            cx: 79.5,
            cy: 59.5,
            skew: 0.0,
        },
        distortion: if fisheye {
            DistortionCoefficients {
                k1: 0.08,
                k2: -0.01,
                ..Default::default()
            }
        } else {
            DistortionCoefficients::default()
        },
        undistort_iters: 20,
        lens_model: if fisheye {
            LensModel::Fisheye
        } else {
            LensModel::Pinhole
        },
    }
}

/// A camera pose at `(x, y, z)` looking along +z (no rotation).
fn pose(x: f64, y: f64, z: f64) -> Se3Transform {
    Se3Transform {
        rotation: RotationMatrix3 {
            m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        },
        translation: Translation3 { x, y, z },
    }
}

/// The grey level of the world's texture at `(x, y)`: smooth, with
/// structure at a few centimetres.
fn texture(x: f64, y: f64) -> u8 {
    let v = 128.0 + 80.0 * (31.0 * x).sin() * (23.0 * y).cos() + 40.0 * (57.0 * x + 41.0 * y).sin();
    v.clamp(0.0, 255.0) as u8
}

/// The image of the fronto-parallel plane `z = plane` seen from `pose`.
fn render(calibration: &CameraCalibration, pose: &Se3Transform, plane: f64) -> Vec<u8> {
    let m = &pose.rotation.m;
    let t = [pose.translation.x, pose.translation.y, pose.translation.z];
    let mut out = vec![0u8; WIDTH * HEIGHT];
    for v in 0..HEIGHT {
        for u in 0..WIDTH {
            let ray = unproject_pixel(
                PixelCoordinate {
                    u: u as f64,
                    v: v as f64,
                },
                calibration,
            )
            .expect("the image lies inside the lens");
            let dir = [ray.x, ray.y, 1.0];
            let rz = m[2][0] * dir[0] + m[2][1] * dir[1] + m[2][2] * dir[2];
            let d = (plane - t[2]) / rz;
            let p = [
                m[0][0] * d * dir[0] + m[0][1] * d * dir[1] + m[0][2] * d * dir[2] + t[0],
                m[1][0] * d * dir[0] + m[1][1] * d * dir[1] + m[1][2] * d * dir[2] + t[1],
                plane,
            ];
            out[v * WIDTH + u] = texture(p[0], p[1]);
        }
    }
    out
}

fn image(pixels: &[u8]) -> BorrowedLuma<'_> {
    BorrowedLuma::tight_grey(pixels, WIDTH, HEIGHT).expect("tight image")
}

/// The converged depths against the plane at `truth`: (converged, share of
/// them within 3% of `truth`, median relative error).
fn depth_errors(filter: &SemiDenseFilter, truth: f64) -> (usize, f64, f64) {
    let mut out = DepthMap::new();
    let mut deviation = Vec::new();
    filter.converged(&mut out, &mut deviation);
    let mut errors: Vec<f64> = out
        .depth
        .iter()
        .filter(|&&d| d > 0.0)
        .map(|&d| (f64::from(d) - truth).abs() / truth)
        .collect();
    errors.sort_by(f64::total_cmp);
    let within = errors.iter().filter(|&&e| e <= 0.03).count();
    let share = within as f64 / errors.len().max(1) as f64;
    let median = errors.get(errors.len() / 2).copied().unwrap_or(f64::NAN);
    (errors.len(), share, median)
}

fn config() -> SemiDenseConfig {
    SemiDenseConfig {
        max_pixels: 1_000_000,
        ..SemiDenseConfig::default()
    }
}

/// Runs the filter over frames moving sideways by `step` metres each,
/// starting from the reference at the origin, and returns it.
fn track(calibration: &CameraCalibration, plane: f64, step: f64, frames: usize) -> SemiDenseFilter {
    let mut filter = SemiDenseFilter::new(config());
    let reference = render(calibration, &pose(0.0, 0.0, 0.0), plane);
    filter
        .set_reference(calibration, image(&reference), pose(0.0, 0.0, 0.0))
        .expect("reference");
    for k in 1..=frames {
        let x = step * k as f64;
        let frame = render(calibration, &pose(x, 0.0, 0.0), plane);
        filter
            .update(calibration, image(&frame), pose(x, 0.0, 0.0))
            .expect("update");
    }
    filter
}

#[test]
fn converges_to_the_depth_of_a_textured_plane() {
    crate::accel::conform_scalar(&["eidos.depth.semidense_depth"], || {
        let calibration = camera(false);
        let filter = track(&calibration, 2.0, 0.02, 12);
        let (converged, share, median) = depth_errors(&filter, 2.0);
        assert!(
            converged > filter.active_count() / 2,
            "converged {converged} of {} active",
            filter.active_count()
        );
        assert!(share > 0.97, "share within 3% {share}");
        assert!(median < 0.01, "median relative error {median}");
    });
}

#[test]
fn converges_through_a_fisheye_lens() {
    let calibration = camera(true);
    let filter = track(&calibration, 2.0, 0.02, 12);
    let (converged, share, median) = depth_errors(&filter, 2.0);
    assert!(
        converged > filter.active_count() / 2,
        "converged {converged}"
    );
    assert!(share > 0.97, "share within 3% {share}");
    assert!(median < 0.01, "median relative error {median}");
}

#[test]
fn a_wild_frame_does_not_break_the_estimate() {
    let calibration = camera(false);
    let mut filter = SemiDenseFilter::new(config());
    let reference = render(&calibration, &pose(0.0, 0.0, 0.0), 2.0);
    filter
        .set_reference(&calibration, image(&reference), pose(0.0, 0.0, 0.0))
        .expect("reference");
    for k in 1..=12 {
        let x = 0.02 * k as f64;
        let frame = if k == 6 {
            // A frame of unrelated texture (a different plane).
            render(&calibration, &pose(x, 0.0, 0.0), 3.5)
        } else {
            render(&calibration, &pose(x, 0.0, 0.0), 2.0)
        };
        filter
            .update(&calibration, image(&frame), pose(x, 0.0, 0.0))
            .expect("update");
    }
    let (converged, share, median) = depth_errors(&filter, 2.0);
    assert!(converged > 0);
    assert!(share > 0.95, "share within 3% {share}");
    assert!(median < 0.01, "median relative error {median}");
}

#[test]
fn seeds_survive_a_keyframe_change() {
    let calibration = camera(false);
    let mut filter = track(&calibration, 2.0, 0.02, 12);
    let (before, _, _) = depth_errors(&filter, 2.0);
    // The new keyframe is the camera at 0.24 m; the plane is still at z = 2.
    let next = pose(0.24, 0.0, 0.0);
    let keyframe = render(&calibration, &next, 2.0);
    filter
        .set_reference(&calibration, image(&keyframe), next)
        .expect("keyframe");
    let (after, share, median) = depth_errors(&filter, 2.0);
    assert!(after > 0, "converged seeds carry over");
    assert!(after * 2 >= before, "{after} carried of {before}");
    assert!(share > 0.95, "share within 3% {share}");
    assert!(median < 0.01, "median relative error {median}");
}

#[test]
fn a_flat_reference_has_no_seeds() {
    let calibration = camera(false);
    let mut filter = SemiDenseFilter::new(config());
    let flat = vec![100u8; WIDTH * HEIGHT];
    filter
        .set_reference(&calibration, image(&flat), pose(0.0, 0.0, 0.0))
        .expect("reference");
    assert_eq!(filter.active_count(), 0);
}

#[test]
fn the_match_score_ignores_brightness_offset_and_gain() {
    // The same view with a gain of 3 and an offset of 40: the zero-mean NCC
    // of every pattern is 1 at the true depth, under any inverse depth (the
    // motion is the identity).
    let calibration = camera(false);
    let plane = render(&calibration, &pose(0.0, 0.0, 0.0), 2.0);
    let base: Vec<u8> = plane.iter().map(|&p| p / 4).collect();
    let bright: Vec<u8> = base.iter().map(|&p| 3 * p + 40).collect();
    for patch in [0, 1] {
        let mut filter = SemiDenseFilter::new(SemiDenseConfig { patch, ..config() });
        filter
            .set_reference(&calibration, image(&base), pose(0.0, 0.0, 0.0))
            .expect("reference");
        let motion = Motion::new(pose(0.0, 0.0, 0.0));
        let mut scored = 0;
        for v in (8..HEIGHT - 8).step_by(7) {
            for u in (8..WIDTH - 8).step_by(7) {
                let direction = motion.direction(filter.rays.rays[v * WIDTH + u]);
                let reference = filter.reference_pattern(u, v);
                let Some(ncc) = filter.score(
                    &calibration,
                    image(&bright),
                    &direction,
                    &motion.t,
                    0.5,
                    &reference,
                ) else {
                    continue;
                };
                assert!(
                    (ncc - 1.0).abs() < 1e-4,
                    "patch {patch} at ({u}, {v}): {ncc}"
                );
                scored += 1;
            }
        }
        assert!(scored > 200, "patch {patch}: {scored} scored");
    }
}
