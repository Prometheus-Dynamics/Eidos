//! Plane priors: planes fitted to a map's sparse points (RANSAC), and the
//! textureless or unmatched pixels of a keyframe's depth filled from them.
//!
//! A plane fill keeps a pixel only where the plane's depth at the pixel
//! reprojects into every neighbour view that sees it with the same grey, so
//! a plane through an occluder or an unrelated surface is not taken. Pixels
//! that already have depth are never changed.

use alloc::vec::Vec;

use eidos_calibration::{
    CameraCalibration, Point3, Se3Transform, project_camera_point_checked, se3_compose, se3_inverse,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

use crate::EidosResult;
use crate::depth_map::{DepthMap, Rays};
use crate::sweep::{SweepView, transform};

/// A plane `normal . x = offset` in the reference frame (unit normal).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plane {
    pub normal: [f64; 3],
    pub offset: f64,
    pub inliers: usize,
}

/// Settings of [`fit_planes`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RansacConfig {
    /// Largest distance of an inlier from its plane.
    pub threshold: f64,
    /// Random triples tried per plane.
    pub iterations: usize,
    /// Fewest inliers a plane needs to be kept.
    pub min_inliers: usize,
    /// Most planes kept.
    pub max_planes: usize,
    /// Seed of the triple sampler (the fit is deterministic).
    pub seed: u64,
}

impl Default for RansacConfig {
    fn default() -> Self {
        Self {
            threshold: 0.02,
            iterations: 400,
            min_inliers: 60,
            max_planes: 6,
            seed: 0x9e37_79b9,
        }
    }
}

/// Sequential RANSAC: the plane with the most inliers among random triples,
/// its inliers removed, again, until no plane has `min_inliers`.
pub fn fit_planes(points: &[[f64; 3]], config: &RansacConfig) -> Vec<Plane> {
    let mut left: Vec<[f64; 3]> = points
        .iter()
        .copied()
        .filter(|p| p.iter().all(|v| v.is_finite()))
        .collect();
    let mut planes = Vec::new();
    let mut state = config.seed | 1;
    let mut next = move |n: usize| -> usize {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % n as u64) as usize
    };
    while planes.len() < config.max_planes && left.len() >= 3 {
        let mut best: Option<([f64; 3], f64, usize)> = None;
        for _ in 0..config.iterations {
            let (a, b, c) = (
                left[next(left.len())],
                left[next(left.len())],
                left[next(left.len())],
            );
            let Some((n, d)) = plane_through(a, b, c) else {
                continue;
            };
            let count = left
                .iter()
                .filter(|p| (dot(n, **p) - d).abs() <= config.threshold)
                .count();
            if best.is_none_or(|(_, _, c)| count > c) {
                best = Some((n, d, count));
            }
        }
        let Some((normal, offset, count)) = best else {
            break;
        };
        if count < config.min_inliers {
            break;
        }
        planes.push(Plane {
            normal,
            offset,
            inliers: count,
        });
        left.retain(|p| (dot(normal, *p) - offset).abs() > config.threshold);
    }
    planes
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The unit normal and offset of the plane through three points (`None`
/// when they are nearly collinear).
fn plane_through(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> Option<([f64; 3], f64)> {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let len = dot(n, n).sqrt();
    if len < 1e-9 {
        return None;
    }
    let n = [n[0] / len, n[1] / len, n[2] / len];
    Some((n, dot(n, a)))
}

/// Settings of [`PlanePrior`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanePriorConfig {
    /// Nearest and farthest depth a filled pixel may have.
    pub min_depth: f64,
    pub max_depth: f64,
    /// Largest mean grey difference (0-255) between a 3x3 patch and its
    /// reprojection in every neighbour view that sees it.
    pub photo_tolerance: f64,
}

impl Default for PlanePriorConfig {
    fn default() -> Self {
        Self {
            min_depth: 0.3,
            max_depth: 8.0,
            photo_tolerance: 12.0,
        }
    }
}

/// Fills empty depth pixels of a keyframe from fitted planes.
#[derive(Clone, Debug, Default)]
pub struct PlanePrior {
    config: PlanePriorConfig,
    rays: Rays,
}

impl PlanePrior {
    pub fn new(config: PlanePriorConfig) -> Self {
        Self {
            config,
            ..Self::default()
        }
    }

    /// Fills every pixel of `out` without depth where a plane (tried in
    /// order of inliers) gives a depth in range that every neighbour view
    /// which sees the point agrees with. Returns the pixels filled.
    pub fn fill(
        &mut self,
        calibration: &CameraCalibration,
        reference: SweepView<'_>,
        neighbours: &[SweepView<'_>],
        planes: &[Plane],
        out: &mut DepthMap,
    ) -> EidosResult<usize> {
        let image = reference.image;
        let (width, height) = (image.width(), image.height());
        if out.width() != width || out.height() != height {
            return Err(eidos_core::EidosError::InvalidFrameDescriptor {
                reason: "plane prior depth map differs in size",
            });
        }
        self.rays.update(calibration, width, height);
        let config = self.config;
        // Each plane in the reference camera's frame: n . X = offset.
        let key = reference.reference_from_camera;
        let camera_planes: Vec<([f64; 3], f64)> = planes
            .iter()
            .map(|p| {
                let r = key.rotation.m;
                let n = [
                    r[0][0] * p.normal[0] + r[1][0] * p.normal[1] + r[2][0] * p.normal[2],
                    r[0][1] * p.normal[0] + r[1][1] * p.normal[1] + r[2][1] * p.normal[2],
                    r[0][2] * p.normal[0] + r[1][2] * p.normal[1] + r[2][2] * p.normal[2],
                ];
                let t = key.translation;
                let shift = p.normal[0] * t.x + p.normal[1] * t.y + p.normal[2] * t.z;
                (n, p.offset - shift)
            })
            .collect();
        let neighbour_from_key: Vec<Se3Transform> = neighbours
            .iter()
            .map(|n| se3_compose(se3_inverse(n.reference_from_camera), key))
            .collect();
        let mut filled = 0;
        for y in 0..height {
            for x in 0..width {
                let i = y * width + x;
                if out.depth[i] > 0.0 {
                    continue;
                }
                let ray = self.rays.rays[i];
                if !ray[0].is_finite() {
                    continue;
                }
                for &(n, d) in &camera_planes {
                    let denom = n[0] * ray[0] + n[1] * ray[1] + n[2];
                    if denom.abs() < 1e-9 {
                        continue;
                    }
                    let z = d / denom;
                    if !(z >= config.min_depth && z <= config.max_depth) {
                        continue;
                    }
                    let point = Point3 {
                        x: ray[0] * z,
                        y: ray[1] * z,
                        z,
                    };
                    if photo_consistent(
                        calibration,
                        &image,
                        x,
                        y,
                        point,
                        neighbours,
                        &neighbour_from_key,
                        config.photo_tolerance,
                    ) {
                        out.depth[i] = z as f32;
                        out.confidence[i] = 0.5;
                        out.views[i] = neighbours.len() as u8;
                        filled += 1;
                        break;
                    }
                }
            }
        }
        Ok(filled)
    }
}

/// Whether the 3x3 patch at `(x, y)` of the reference matches its
/// reprojection of `point` in every neighbour that sees the point, and at
/// least one neighbour sees it.
#[allow(clippy::too_many_arguments)]
fn photo_consistent(
    calibration: &CameraCalibration,
    image: &crate::GreyImage<'_>,
    x: usize,
    y: usize,
    point: Point3,
    neighbours: &[SweepView<'_>],
    neighbour_from_key: &[Se3Transform],
    tolerance: f64,
) -> bool {
    let (w, h) = (image.width(), image.height());
    if x == 0 || y == 0 || x + 1 >= w || y + 1 >= h {
        return false;
    }
    let mut seen = 0;
    for (view, from_key) in neighbours.iter().zip(neighbour_from_key) {
        let p = transform(from_key, point);
        if p.z <= 0.0 {
            continue;
        }
        let Some(pixel) = project_camera_point_checked(p, calibration) else {
            continue;
        };
        let (u, v) = (pixel.u.round(), pixel.v.round());
        let (nw, nh) = (view.image.width(), view.image.height());
        if !(u >= 1.0 && v >= 1.0 && u + 1.0 < nw as f64 && v + 1.0 < nh as f64) {
            continue;
        }
        let (u, v) = (u as usize, v as usize);
        let mut diff = 0.0;
        for dy in 0..3 {
            for dx in 0..3 {
                let a = f64::from(image.at(x + dx - 1, y + dy - 1));
                let b = f64::from(view.image.at(u + dx - 1, v + dy - 1));
                diff += (a - b).abs();
            }
        }
        if diff / 9.0 > tolerance {
            return false;
        }
        seen += 1;
    }
    seen > 0
}
