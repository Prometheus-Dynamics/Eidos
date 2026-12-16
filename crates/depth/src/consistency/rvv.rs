//! `ConsistencyFilter::apply` in batches of RVV lanes: the forward and back
//! rigid transforms and pinhole projections (`crate::points_rvv`); the depth
//! lookups and the final test stay scalar, in the scalar pixel order.
//! Written, untested on board.

use eidos_calibration::CameraCalibration;

use super::{ConsistencyFilter, PosedDepth};
use crate::depth_map::DepthMap;
use crate::points_rvv::{BATCH, pinhole_lanes_ready, project_pinhole_batch, transform_batch};

/// One batch of pixels with a depth.
struct Pending {
    index: [usize; BATCH],
    x: [f64; BATCH],
    y: [f64; BATCH],
    points: [f64; 3 * BATCH],
    len: usize,
}

impl ConsistencyFilter {
    /// `apply`'s loop; `None`, with nothing done, unless V and a pinhole
    /// lens are there.
    pub(super) fn apply_lanes(
        &self,
        calibration: &CameraCalibration,
        map: &mut DepthMap,
        others: &[PosedDepth<'_>],
        agreeing: &mut [u8],
    ) -> Option<usize> {
        if !pinhole_lanes_ready(calibration) {
            return None;
        }
        let (width, height) = (map.width(), map.height());
        let mut pending = Pending {
            index: [0; BATCH],
            x: [0.0; BATCH],
            y: [0.0; BATCH],
            points: [0.0; 3 * BATCH],
            len: 0,
        };
        let mut kept = 0;
        for y in 0..height {
            for x in 0..width {
                let i = y * width + x;
                let z = f64::from(map.depth[i]);
                let ray = self.rays.rays[i];
                if z <= 0.0 || !ray[0].is_finite() {
                    continue;
                }
                let lane = pending.len;
                pending.index[lane] = i;
                pending.x[lane] = x as f64;
                pending.y[lane] = y as f64;
                pending.points[lane] = ray[0] * z;
                pending.points[BATCH + lane] = ray[1] * z;
                pending.points[2 * BATCH + lane] = z;
                pending.len += 1;
                if pending.len == BATCH {
                    kept += self.flush(calibration, map, others, agreeing, &mut pending);
                }
            }
        }
        kept += self.flush(calibration, map, others, agreeing, &mut pending);
        Some(kept)
    }

    fn flush(
        &self,
        calibration: &CameraCalibration,
        map: &mut DepthMap,
        others: &[PosedDepth<'_>],
        agreeing: &mut [u8],
        pending: &mut Pending,
    ) -> usize {
        let n = pending.len;
        let mut counts = [0u8; BATCH];
        let config = self.config;
        let (width, height) = (map.width(), map.height());
        let (max_x, max_y) = ((width - 1) as f64, (height - 1) as f64);
        for (other, (other_from_reference, reference_from_other)) in
            others.iter().zip(&self.relative)
        {
            let mut forward = [0.0; 3 * BATCH];
            transform_batch(other_from_reference, n, &pending.points, &mut forward);
            let mut pixels = [0.0; 2 * BATCH];
            let mut valid = [0u8; BATCH];
            project_pinhole_batch(calibration, n, &forward, &mut pixels, &mut valid);
            // The pixels with a depth to come back from.
            let mut lanes = [0usize; BATCH];
            let mut points = [0.0; 3 * BATCH];
            let mut m = 0;
            for lane in 0..n {
                if valid[lane] == 0 {
                    continue;
                }
                let (u, v) = (pixels[lane].round(), pixels[BATCH + lane].round());
                if !(u >= 0.0 && v >= 0.0 && u <= max_x && v <= max_y) {
                    continue;
                }
                let j = v as usize * width + u as usize;
                let other_z = f64::from(other.map.depth[j]);
                let other_ray = self.rays.rays[j];
                if other_z <= 0.0 || !other_ray[0].is_finite() {
                    continue;
                }
                lanes[m] = lane;
                points[m] = other_ray[0] * other_z;
                points[BATCH + m] = other_ray[1] * other_z;
                points[2 * BATCH + m] = other_z;
                m += 1;
            }
            let mut back = [0.0; 3 * BATCH];
            transform_batch(reference_from_other, m, &points, &mut back);
            project_pinhole_batch(calibration, m, &back, &mut pixels, &mut valid);
            for k in 0..m {
                if valid[k] == 0 {
                    continue;
                }
                let lane = lanes[k];
                let (du, dv) = (
                    pixels[k] - pending.x[lane],
                    pixels[BATCH + k] - pending.y[lane],
                );
                let z = pending.points[2 * BATCH + lane];
                if du * du + dv * dv <= config.max_reprojection_px * config.max_reprojection_px
                    && (back[2 * BATCH + k] - z).abs() <= config.max_relative_depth * z
                {
                    counts[lane] = counts[lane].saturating_add(1);
                }
            }
        }
        let mut kept = 0;
        for lane in 0..n {
            let i = pending.index[lane];
            agreeing[i] = counts[lane];
            if usize::from(counts[lane]) >= config.min_views {
                kept += 1;
            } else {
                map.clear_pixel(i);
            }
        }
        pending.len = 0;
        kept
    }
}

#[cfg(test)]
mod tests {
    use super::super::ConsistencyConfig;
    use super::*;
    use crate::sweep::transform;
    use eidos_calibration::{
        CameraIntrinsics, DistortionCoefficients, LensModel, Point3, RotationMatrix3, Se3Transform,
        Translation3, project_camera_point_checked, se3_compose, se3_identity, se3_inverse,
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
                p2: 0.001,
                ..DistortionCoefficients::default()
            },
            undistort_iters: 8,
            lens_model: LensModel::Pinhole,
        }
    }

    fn depth(w: usize, h: usize, seed: f32) -> DepthMap {
        let mut map = DepthMap::default();
        map.reset(w, h);
        for (i, d) in map.depth.iter_mut().enumerate() {
            *d = if i % 17 == 5 {
                0.0
            } else {
                2.0 + (i as f32 * seed).sin() * 0.01
            };
        }
        map
    }

    /// The scalar loop of `apply`.
    fn scalar(
        c: &CameraCalibration,
        filter: &ConsistencyFilter,
        map: &mut DepthMap,
        others: &[PosedDepth<'_>],
        agreeing: &mut [u8],
    ) -> usize {
        let (width, height) = (map.width(), map.height());
        let config = filter.config;
        let (max_x, max_y) = ((width - 1) as f64, (height - 1) as f64);
        let mut kept = 0;
        for y in 0..height {
            for x in 0..width {
                let i = y * width + x;
                let z = f64::from(map.depth[i]);
                let ray = filter.rays.rays[i];
                if z <= 0.0 || !ray[0].is_finite() {
                    continue;
                }
                let point = Point3 {
                    x: ray[0] * z,
                    y: ray[1] * z,
                    z,
                };
                let mut count = 0u8;
                for (other, (forward, backward)) in others.iter().zip(&filter.relative) {
                    let Some(pixel) = project_camera_point_checked(transform(forward, point), c)
                    else {
                        continue;
                    };
                    let (u, v) = (pixel.u.round(), pixel.v.round());
                    if !(u >= 0.0 && v >= 0.0 && u <= max_x && v <= max_y) {
                        continue;
                    }
                    let j = v as usize * width + u as usize;
                    let other_z = f64::from(other.map.depth[j]);
                    let other_ray = filter.rays.rays[j];
                    if other_z <= 0.0 || !other_ray[0].is_finite() {
                        continue;
                    }
                    let back = transform(
                        backward,
                        Point3 {
                            x: other_ray[0] * other_z,
                            y: other_ray[1] * other_z,
                            z: other_z,
                        },
                    );
                    let Some(reprojected) = project_camera_point_checked(back, c) else {
                        continue;
                    };
                    let (du, dv) = (reprojected.u - x as f64, reprojected.v - y as f64);
                    if du * du + dv * dv <= config.max_reprojection_px * config.max_reprojection_px
                        && (back.z - z).abs() <= config.max_relative_depth * z
                    {
                        count = count.saturating_add(1);
                    }
                }
                agreeing[i] = count;
                if usize::from(count) >= config.min_views {
                    kept += 1;
                } else {
                    map.clear_pixel(i);
                }
            }
        }
        kept
    }

    fn check(w: usize, h: usize) -> usize {
        let c = camera(w, h);
        let mut map = depth(w, h, 0.37);
        let same = depth(w, h, 0.37);
        let other = depth(w, h, 0.91);
        let moved = Se3Transform {
            rotation: RotationMatrix3 {
                m: [
                    [0.9998, -0.0175, 0.0],
                    [0.0175, 0.9998, 0.0],
                    [0.0, 0.0, 1.0],
                ],
            },
            translation: Translation3 {
                x: 0.02,
                y: -0.01,
                z: 0.0,
            },
        };
        let reference = se3_identity();
        let others = [
            PosedDepth {
                map: &same,
                reference_from_camera: reference,
                calibration: None,
            },
            PosedDepth {
                map: &other,
                reference_from_camera: moved,
                calibration: None,
            },
        ];
        let mut filter = ConsistencyFilter::new(ConsistencyConfig {
            max_reprojection_px: 1.0,
            max_relative_depth: 0.02,
            min_views: 2,
            ..ConsistencyConfig::default()
        });
        filter.rays.update(&c, w, h);
        filter.relative.clear();
        filter.relative.extend(others.iter().map(|o| {
            let f = se3_compose(se3_inverse(o.reference_from_camera), reference);
            (f, se3_inverse(f))
        }));
        let mut want_map = map.clone();
        let mut want = std::vec![0u8; w * h];
        let want_kept = scalar(&c, &filter, &mut want_map, &others, &mut want);
        let mut got = std::vec![0u8; w * h];
        let kept = filter
            .apply_lanes(&c, &mut map, &others, &mut got)
            .expect("lanes");
        assert_eq!(kept, want_kept, "{w}x{h}");
        assert_eq!(got, want, "{w}x{h}");
        assert_eq!(map.depth, want_map.depth, "{w}x{h}");
        want_kept
    }

    #[test]
    fn rvv_consistency_matches_scalar() {
        crate::accel::conform(
            "eidos.depth.depth_consistency",
            daedalus_accel::Backend::Rvv,
            || {
                if !eidos_frame::rvv::available() {
                    return;
                }
                for width in 1..70 {
                    check(width, 5);
                }
                let mut kept = 0;
                for (w, h) in [(33, 17), (64, 48), (79, 3), (1, 41)] {
                    kept += check(w, h);
                }
                assert!(kept > 0);
            },
        );
    }
}
