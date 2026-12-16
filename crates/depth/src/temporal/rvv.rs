//! `DepthFilter::carry` in batches of RVV lanes: the seeds' rigid transform
//! and pinhole projection (`crate::points_rvv`); the rounding, the frame
//! test and the per-pixel slot rule stay scalar, in the scalar seed order.
//! Written, untested on board.

use eidos_calibration::{CameraCalibration, Se3Transform};

use super::{DepthFilter, Seed};
use crate::points_rvv::{BATCH, pinhole_lanes_ready, project_pinhole_batch, transform_batch};

/// One batch of carried seeds.
struct Pending {
    index: [usize; BATCH],
    points: [f64; 3 * BATCH],
    len: usize,
}

impl DepthFilter {
    /// `carry`'s loop; `false`, with nothing done, unless V and a pinhole
    /// lens are there.
    pub(super) fn carry_lanes(
        &mut self,
        calibration: &CameraCalibration,
        next_from_previous: &Se3Transform,
    ) -> bool {
        if !pinhole_lanes_ready(calibration) {
            return false;
        }
        let (width, height) = (self.width, self.height);
        let (max_x, max_y) = ((width - 1) as f64, (height - 1) as f64);
        let seeds = &self.seeds;
        let rays = &self.rays.rays;
        let scratch = &mut self.scratch;
        let mut flush = |pending: &mut Pending| {
            let n = pending.len;
            let mut moved = [0.0; 3 * BATCH];
            transform_batch(next_from_previous, n, &pending.points, &mut moved);
            let mut pixels = [0.0; 2 * BATCH];
            let mut valid = [0u8; BATCH];
            project_pinhole_batch(calibration, n, &moved, &mut pixels, &mut valid);
            for i in 0..n {
                let z = moved[2 * BATCH + i];
                if z <= 0.0 || valid[i] == 0 {
                    continue;
                }
                let (u, v) = (pixels[i].round(), pixels[BATCH + i].round());
                if !(u >= 0.0 && v >= 0.0 && u <= max_x && v <= max_y) {
                    continue;
                }
                let seed = &seeds[pending.index[i]];
                let j = v as usize * width + u as usize;
                let scale = (z / pending.points[2 * BATCH + i]) as f32;
                let candidate = Seed {
                    mu: z as f32,
                    s2: seed.s2 * scale * scale,
                    ..*seed
                };
                let slot = &mut scratch[j];
                if slot.mu <= 0.0 || candidate.s2 < slot.s2 {
                    *slot = candidate;
                }
            }
            pending.len = 0;
        };
        let mut pending = Pending {
            index: [0; BATCH],
            points: [0.0; 3 * BATCH],
            len: 0,
        };
        for (i, seed) in seeds.iter().enumerate() {
            if seed.mu <= 0.0 {
                continue;
            }
            let ray = rays[i];
            if !ray[0].is_finite() {
                continue;
            }
            let mu = f64::from(seed.mu);
            let lane = pending.len;
            pending.index[lane] = i;
            pending.points[lane] = ray[0] * mu;
            pending.points[BATCH + lane] = ray[1] * mu;
            pending.points[2 * BATCH + lane] = mu;
            pending.len += 1;
            if pending.len == BATCH {
                flush(&mut pending);
            }
        }
        flush(&mut pending);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::depth_map::DepthMap;
    use crate::sweep::transform;
    use eidos_calibration::{
        CameraIntrinsics, DistortionCoefficients, LensModel, Point3, RotationMatrix3, Translation3,
        project_camera_point_checked, se3_identity,
    };

    fn camera(width: usize, height: usize) -> CameraCalibration {
        CameraCalibration {
            intrinsics: CameraIntrinsics {
                fx: 90.0,
                fy: 88.0,
                cx: (width as f64 - 1.0) / 2.0,
                cy: (height as f64 - 1.0) / 2.0,
                skew: 0.0,
            },
            distortion: DistortionCoefficients {
                k1: -0.05,
                k2: 0.01,
                p1: 0.001,
                ..DistortionCoefficients::default()
            },
            undistort_iters: 8,
            lens_model: LensModel::Pinhole,
        }
    }

    fn check(w: usize, h: usize) {
        let c = camera(w, h);
        let mut filter = DepthFilter::new(Default::default());
        let mut map = DepthMap::default();
        map.reset(w, h);
        for (i, d) in map.depth.iter_mut().enumerate() {
            *d = if i % 13 == 3 {
                0.0
            } else {
                1.5 + (i as f32 * 0.37).sin()
            };
        }
        filter.update(&c, se3_identity(), &map).expect("first");
        let pose = Se3Transform {
            rotation: RotationMatrix3 {
                m: [
                    [0.9998, -0.0175, 0.0],
                    [0.0175, 0.9998, 0.0],
                    [0.0, 0.0, 1.0],
                ],
            },
            translation: Translation3 {
                x: 0.03,
                y: -0.02,
                z: 0.05,
            },
        };
        // The scalar loop on the same seeds.
        let mut want = std::vec![Seed::default(); w * h];
        let (max_x, max_y) = ((w - 1) as f64, (h - 1) as f64);
        for (i, seed) in filter.seeds.iter().enumerate() {
            if seed.mu <= 0.0 {
                continue;
            }
            let ray = filter.rays.rays[i];
            if !ray[0].is_finite() {
                continue;
            }
            let mu = f64::from(seed.mu);
            let moved = transform(
                &pose,
                Point3 {
                    x: ray[0] * mu,
                    y: ray[1] * mu,
                    z: mu,
                },
            );
            if moved.z <= 0.0 {
                continue;
            }
            let Some(pixel) = project_camera_point_checked(moved, &c) else {
                continue;
            };
            let (u, v) = (pixel.u.round(), pixel.v.round());
            if !(u >= 0.0 && v >= 0.0 && u <= max_x && v <= max_y) {
                continue;
            }
            let j = v as usize * w + u as usize;
            let scale = (moved.z / mu) as f32;
            let candidate = Seed {
                mu: moved.z as f32,
                s2: seed.s2 * scale * scale,
                ..*seed
            };
            let slot = &mut want[j];
            if slot.mu <= 0.0 || candidate.s2 < slot.s2 {
                *slot = candidate;
            }
        }
        filter.scratch.clear();
        filter.scratch.resize(w * h, Seed::default());
        assert!(filter.carry_lanes(&c, &pose), "{w}x{h}");
        assert_eq!(filter.scratch, want, "{w}x{h}");
        if w * h > 200 {
            assert!(want.iter().any(|seed| seed.mu > 0.0), "{w}x{h}");
        }
    }

    #[test]
    fn rvv_carried_seeds_match_scalar() {
        crate::accel::conform(
            "eidos.depth.depth_temporal_filter",
            daedalus_accel::Backend::Rvv,
            || {
                if !eidos_frame::rvv::available() {
                    return;
                }
                for width in 1..70 {
                    check(width, 5);
                }
                for (w, h) in [(33, 17), (64, 48), (79, 3), (1, 41)] {
                    check(w, h);
                }
            },
        );
    }
}
