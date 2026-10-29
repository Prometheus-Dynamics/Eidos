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

/// What a plane is, from the up direction (see [`fit_planes`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaneKind {
    /// The lowest horizontal plane with support.
    Floor,
    /// A horizontal plane above the floor.
    Other,
    /// A vertical plane.
    Wall,
}

/// A plane `normal . x = offset` in the reference frame (unit normal).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plane {
    pub normal: [f64; 3],
    pub offset: f64,
    pub inliers: usize,
    pub kind: PlaneKind,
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
    /// Fewest inliers, as a share of the points, a plane needs to be kept.
    pub min_support: f64,
    /// Planes whose normals agree within this angle (degrees) and whose
    /// offsets within `merge_offset` metres are one plane.
    pub merge_angle_deg: f64,
    pub merge_offset: f64,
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
            min_inliers: 30,
            min_support: 0.02,
            merge_angle_deg: 3.0,
            merge_offset: 0.03,
            max_planes: 6,
            seed: 0x9e37_79b9,
        }
    }
}

/// Sequential RANSAC: the plane with the most inliers among random triples,
/// its inliers removed, again, until no plane has enough support. Planes
/// that nearly coincide are merged, and each is labelled from `up` (the
/// map's up direction).
pub fn fit_planes(points: &[[f64; 3]], up: [f64; 3], config: &RansacConfig) -> Vec<Plane> {
    let mut left: Vec<[f64; 3]> = points
        .iter()
        .copied()
        .filter(|p| p.iter().all(|v| v.is_finite()))
        .collect();
    let total = left.len();
    let min_inliers = config
        .min_inliers
        .max((config.min_support * total as f64).ceil() as usize);
    let mut planes = Vec::new();
    let mut state = config.seed | 1;
    let mut next = move |n: usize| -> usize {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % n as u64) as usize
    };
    while planes.len() < 4 * config.max_planes && left.len() >= 3 {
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
        if count < min_inliers {
            break;
        }
        planes.push(Plane {
            normal,
            offset,
            inliers: count,
            kind: PlaneKind::Other,
        });
        left.retain(|p| (dot(normal, *p) - offset).abs() > config.threshold);
    }
    merge_planes(&mut planes, config);
    label_planes(&mut planes, up);
    planes.retain(|p| p.inliers >= min_inliers);
    planes.sort_by_key(|p| core::cmp::Reverse(p.inliers));
    planes.truncate(config.max_planes);
    planes
}

/// Joins planes whose normals agree within `merge_angle_deg` and whose
/// offsets within `merge_offset` (either normal sign), keeping the larger
/// plane's fit with both inlier counts summed.
fn merge_planes(planes: &mut Vec<Plane>, config: &RansacConfig) {
    let cos = config.merge_angle_deg.to_radians().cos();
    let mut merged: Vec<Plane> = Vec::new();
    for p in planes.drain(..) {
        let twin = merged.iter_mut().find(|q| {
            let n = dot(q.normal, p.normal);
            let same = n >= cos && (q.offset - p.offset).abs() <= config.merge_offset;
            let flipped = n <= -cos && (q.offset + p.offset).abs() <= config.merge_offset;
            same || flipped
        });
        match twin {
            Some(q) => {
                let sum = q.inliers + p.inliers;
                if p.inliers > q.inliers {
                    let flip = dot(q.normal, p.normal) < 0.0;
                    *q = Plane {
                        normal: if flip { p.normal.map(|v| -v) } else { p.normal },
                        offset: if flip { -p.offset } else { p.offset },
                        ..p
                    };
                }
                q.inliers = sum;
            }
            None => merged.push(p),
        }
    }
    *planes = merged;
}

/// Labels each plane from `up`: a plane whose normal is within 20 degrees
/// of up or down is horizontal (its normal is turned to point up); the
/// lowest horizontal plane is the floor, other horizontal ones are
/// `Other`; the rest are walls.
fn label_planes(planes: &mut [Plane], up: [f64; 3]) {
    let cos = 20f64.to_radians().cos();
    for p in planes.iter_mut() {
        let c = dot(p.normal, up);
        if c.abs() >= cos {
            if c < 0.0 {
                p.normal = p.normal.map(|v| -v);
                p.offset = -p.offset;
            }
            p.kind = PlaneKind::Other;
        } else {
            p.kind = PlaneKind::Wall;
        }
    }
    let floor = planes
        .iter()
        .enumerate()
        .filter(|(_, p)| p.kind == PlaneKind::Other)
        .min_by(|a, b| a.1.offset.total_cmp(&b.1.offset))
        .map(|(i, _)| i);
    if let Some(i) = floor {
        planes[i].kind = PlaneKind::Floor;
    }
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

    /// Fills empty pixels of `out` from `planes` (in order: the first plane
    /// that fills a pixel wins). A plane fills only the pixels it reaches
    /// from existing confident depth on that plane: a seed is an empty pixel
    /// next to a depth that the plane explains (within 5 %), and the fill
    /// spreads through empty pixels whose plane depth is in range and
    /// photo-consistent with every neighbour view that sees it. Returns the
    /// pixels filled.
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
        let key = reference.reference_from_camera;
        let neighbour_from_key: Vec<Se3Transform> = neighbours
            .iter()
            .map(|n| se3_compose(se3_inverse(n.reference_from_camera), key))
            .collect();
        let pixels = width * height;
        let mut filled = 0;
        let mut plane_depth = vec![0f64; pixels];
        let mut candidate = vec![false; pixels];
        let mut queue: Vec<usize> = Vec::new();
        for plane in planes {
            // The plane in the reference camera's frame: n . X = offset.
            let r = key.rotation.m;
            let t = key.translation;
            let n = [
                r[0][0] * plane.normal[0] + r[1][0] * plane.normal[1] + r[2][0] * plane.normal[2],
                r[0][1] * plane.normal[0] + r[1][1] * plane.normal[1] + r[2][1] * plane.normal[2],
                r[0][2] * plane.normal[0] + r[1][2] * plane.normal[1] + r[2][2] * plane.normal[2],
            ];
            let d = plane.offset
                - (plane.normal[0] * t.x + plane.normal[1] * t.y + plane.normal[2] * t.z);
            for i in 0..pixels {
                let ray = self.rays.rays[i];
                plane_depth[i] = 0.0;
                if !ray[0].is_finite() {
                    continue;
                }
                let denom = n[0] * ray[0] + n[1] * ray[1] + n[2];
                if denom.abs() < 1e-9 {
                    continue;
                }
                let z = d / denom;
                if z >= config.min_depth && z <= config.max_depth {
                    plane_depth[i] = z;
                }
            }
            // Seeds: empty pixels beside depth the plane explains.
            queue.clear();
            candidate.iter_mut().for_each(|c| *c = false);
            for i in 0..pixels {
                if out.depth[i] > 0.0 || plane_depth[i] <= 0.0 {
                    continue;
                }
                let (x, y) = (i % width, i / width);
                let near = [
                    (x > 0).then(|| i - 1),
                    (x + 1 < width).then(|| i + 1),
                    (y > 0).then(|| i - width),
                    (y + 1 < height).then(|| i + width),
                ];
                let seed = near.iter().flatten().any(|&j| {
                    let z = plane_depth[j];
                    out.depth[j] > 0.0 && z > 0.0 && (f64::from(out.depth[j]) - z).abs() <= 0.05 * z
                });
                if seed
                    && photo_consistent(
                        calibration,
                        &image,
                        x,
                        y,
                        point_on_ray(self.rays.rays[i], plane_depth[i]),
                        neighbours,
                        &neighbour_from_key,
                        config.photo_tolerance,
                    )
                {
                    candidate[i] = true;
                    queue.push(i);
                }
            }
            // Spread through the candidates, 4-connected.
            let mut head = 0;
            while head < queue.len() {
                let i = queue[head];
                head += 1;
                let (x, y) = (i % width, i / width);
                let mut visit = |j: usize, queue: &mut Vec<usize>| {
                    if candidate[j] || out.depth[j] > 0.0 || plane_depth[j] <= 0.0 {
                        return;
                    }
                    if photo_consistent(
                        calibration,
                        &image,
                        j % width,
                        j / width,
                        point_on_ray(self.rays.rays[j], plane_depth[j]),
                        neighbours,
                        &neighbour_from_key,
                        config.photo_tolerance,
                    ) {
                        candidate[j] = true;
                        queue.push(j);
                    }
                };
                if x > 0 {
                    visit(i - 1, &mut queue);
                }
                if x + 1 < width {
                    visit(i + 1, &mut queue);
                }
                if y > 0 {
                    visit(i - width, &mut queue);
                }
                if y + 1 < height {
                    visit(i + width, &mut queue);
                }
            }
            for &i in &queue {
                out.depth[i] = plane_depth[i] as f32;
                out.confidence[i] = 0.5;
                out.views[i] = neighbours.len() as u8;
                filled += 1;
            }
        }
        Ok(filled)
    }
}

/// The camera-frame point at ray `ray` and depth `z`.
fn point_on_ray(ray: [f64; 2], z: f64) -> Point3 {
    Point3 {
        x: ray[0] * z,
        y: ray[1] * z,
        z,
    }
}

/// Whether the 3x3 patch at `(x, y)` of the reference matches its
/// reprojection of `point` in every neighbour that sees the point, and at
/// least one neighbour sees it.
#[allow(clippy::too_many_arguments)]
fn photo_consistent(
    calibration: &CameraCalibration,
    image: &eidos_frame::BorrowedLuma<'_>,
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
