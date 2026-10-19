//! Synthetic scenes for the reconstruction tests: analytic shapes, the
//! two lens models, cameras looking at a target, and exact depth images
//! rendered by intersecting each pixel's ray with the shapes.
#![allow(dead_code)]

use std::collections::HashMap;

use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, PixelCoordinate,
    RotationMatrix3, Se3Transform, Translation3, unproject_pixel,
};
use eidos_reconstruction::TriangleMesh;

pub type V3 = [f64; 3];

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn scale(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}

pub fn unit(a: V3) -> V3 {
    scale(a, 1.0 / norm(a))
}

pub fn f64x3(p: [f32; 3]) -> V3 {
    p.map(f64::from)
}

/// An analytic surface.
#[derive(Clone, Copy, Debug)]
pub enum Shape {
    /// The plane through `point` with unit `normal` (both sides visible).
    Plane {
        point: V3,
        normal: V3,
    },
    Sphere {
        centre: V3,
        radius: f64,
    },
    /// An axis-aligned box seen from outside.
    Box {
        min: V3,
        max: V3,
    },
    /// An axis-aligned box seen from inside (a room).
    Room {
        min: V3,
        max: V3,
    },
}

impl Shape {
    /// The smallest ray parameter `s > 0` with `origin + s dir` on the shape.
    pub fn intersect(&self, origin: V3, dir: V3) -> Option<f64> {
        match *self {
            Shape::Plane { point, normal } => {
                let denom = dot(dir, normal);
                if denom.abs() < 1e-12 {
                    return None;
                }
                let s = dot(sub(point, origin), normal) / denom;
                (s > 0.0).then_some(s)
            }
            Shape::Sphere { centre, radius } => {
                let oc = sub(origin, centre);
                let a = dot(dir, dir);
                let b = 2.0 * dot(oc, dir);
                let c = dot(oc, oc) - radius * radius;
                let disc = b * b - 4.0 * a * c;
                if disc < 0.0 {
                    return None;
                }
                let root = disc.sqrt();
                let s0 = (-b - root) / (2.0 * a);
                let s1 = (-b + root) / (2.0 * a);
                if s0 > 0.0 {
                    Some(s0)
                } else if s1 > 0.0 {
                    Some(s1)
                } else {
                    None
                }
            }
            Shape::Box { min, max } | Shape::Room { min, max } => {
                let mut t_near = f64::NEG_INFINITY;
                let mut t_far = f64::INFINITY;
                for axis in 0..3 {
                    if dir[axis].abs() < 1e-15 {
                        if origin[axis] < min[axis] || origin[axis] > max[axis] {
                            return None;
                        }
                        continue;
                    }
                    let t0 = (min[axis] - origin[axis]) / dir[axis];
                    let t1 = (max[axis] - origin[axis]) / dir[axis];
                    t_near = t_near.max(t0.min(t1));
                    t_far = t_far.min(t0.max(t1));
                }
                if t_near > t_far {
                    return None;
                }
                match self {
                    Shape::Box { .. } => (t_near > 0.0).then_some(t_near),
                    _ => (t_near <= 0.0 && t_far > 0.0).then_some(t_far),
                }
            }
        }
    }

    /// Unsigned distance from `p` to the surface.
    pub fn distance(&self, p: V3) -> f64 {
        match *self {
            Shape::Plane { point, normal } => dot(sub(p, point), normal).abs(),
            Shape::Sphere { centre, radius } => (norm(sub(p, centre)) - radius).abs(),
            Shape::Box { min, max } | Shape::Room { min, max } => {
                let centre = scale(add(min, max), 0.5);
                let half = scale(sub(max, min), 0.5);
                let q = [0, 1, 2].map(|i| (p[i] - centre[i]).abs() - half[i]);
                let outside = norm(q.map(|v| v.max(0.0)));
                let inside = q[0].max(q[1]).max(q[2]).min(0.0);
                (outside + inside).abs()
            }
        }
    }

    /// The outward unit normal (towards where the camera sees from) at a
    /// surface point.
    pub fn normal(&self, p: V3) -> V3 {
        match *self {
            Shape::Plane { normal, .. } => normal,
            Shape::Sphere { centre, .. } => unit(sub(p, centre)),
            Shape::Box { min, max } | Shape::Room { min, max } => {
                let mut best = (f64::INFINITY, [0.0; 3]);
                for axis in 0..3 {
                    for (bound, sign) in [(min[axis], -1.0), (max[axis], 1.0)] {
                        let d = (p[axis] - bound).abs();
                        if d < best.0 {
                            let mut n = [0.0; 3];
                            n[axis] = sign;
                            best = (d, n);
                        }
                    }
                }
                match self {
                    Shape::Room { .. } => scale(best.1, -1.0),
                    _ => best.1,
                }
            }
        }
    }
}

/// A scene of shapes; the nearest hit wins.
pub struct Scene {
    pub shapes: Vec<Shape>,
}

impl Scene {
    pub fn hit(&self, origin: V3, dir: V3) -> Option<(f64, usize)> {
        let mut best: Option<(f64, usize)> = None;
        for (i, shape) in self.shapes.iter().enumerate() {
            if let Some(s) = shape.intersect(origin, dir)
                && best.is_none_or(|(b, _)| s < b)
            {
                best = Some((s, i));
            }
        }
        best
    }

    pub fn distance(&self, p: V3) -> f64 {
        self.shapes
            .iter()
            .map(|s| s.distance(p))
            .fold(f64::INFINITY, f64::min)
    }
}

/// A 320x240 pinhole camera with Brown-Conrady distortion.
pub fn pinhole(width: usize, height: usize) -> CameraCalibration {
    let f = 0.8 * width as f64;
    CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: f,
            fy: f * 1.01,
            cx: width as f64 * 0.5 - 0.3,
            cy: height as f64 * 0.5 + 0.4,
            skew: 0.0,
        },
        distortion: DistortionCoefficients {
            k1: -0.08,
            k2: 0.02,
            p1: 0.0005,
            p2: -0.0003,
            ..Default::default()
        },
        undistort_iters: 20,
        lens_model: LensModel::Pinhole,
    }
}

/// An equidistant fisheye camera (about 140 degrees across the diagonal;
/// pixels beyond 90 degrees off axis have no ray).
pub fn fisheye(width: usize, height: usize) -> CameraCalibration {
    let f = 0.32 * width as f64;
    CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: f,
            fy: f,
            cx: width as f64 * 0.5 + 0.2,
            cy: height as f64 * 0.5 - 0.3,
            skew: 0.0,
        },
        distortion: DistortionCoefficients {
            k1: 0.02,
            k2: -0.005,
            k3: 0.001,
            k4: 0.0,
            ..Default::default()
        },
        undistort_iters: 20,
        lens_model: LensModel::Fisheye,
    }
}

/// `reference_from_camera` for a camera at `eye` looking at `target`
/// (optical frame: z forward, x right, y down), with `up` roughly up.
pub fn look_at(eye: V3, target: V3, up: V3) -> Se3Transform {
    let z = unit(sub(target, eye));
    let x = unit(cross(z, up));
    let x = if x.iter().any(|v| v.is_nan()) {
        unit(cross(z, [1.0, 0.0, 0.0]))
    } else {
        x
    };
    let y = cross(z, x);
    Se3Transform {
        rotation: RotationMatrix3 {
            m: [[x[0], y[0], z[0]], [x[1], y[1], z[1]], [x[2], y[2], z[2]]],
        },
        translation: Translation3 {
            x: eye[0],
            y: eye[1],
            z: eye[2],
        },
    }
}

pub fn camera_point(pose: &Se3Transform, p: V3) -> V3 {
    let m = pose.rotation.m;
    let t = [pose.translation.x, pose.translation.y, pose.translation.z];
    let d = sub(p, t);
    [
        m[0][0] * d[0] + m[1][0] * d[1] + m[2][0] * d[2],
        m[0][1] * d[0] + m[1][1] * d[1] + m[2][1] * d[2],
        m[0][2] * d[0] + m[1][2] * d[1] + m[2][2] * d[2],
    ]
}

/// The range of the synthetic sensor, in metres along the ray.
pub const MAX_RANGE: f64 = 6.0;

/// The exact depth image (z in the camera frame; 0 for no hit or a hit
/// beyond [`MAX_RANGE`]) and, per pixel, the grey value `grey(point)` of
/// the hit.
pub fn render(
    scene: &Scene,
    calibration: &CameraCalibration,
    pose: &Se3Transform,
    width: usize,
    height: usize,
    grey: impl Fn(V3) -> u8,
) -> (Vec<f32>, Vec<u8>) {
    let m = pose.rotation.m;
    let origin = [pose.translation.x, pose.translation.y, pose.translation.z];
    let mut depth = vec![0.0f32; width * height];
    let mut greys = vec![0u8; width * height];
    for y in 0..height {
        for x in 0..width {
            let Some(n) = unproject_pixel(
                PixelCoordinate {
                    u: x as f64,
                    v: y as f64,
                },
                calibration,
            ) else {
                continue;
            };
            let local = [n.x, n.y, 1.0];
            let dir =
                [0, 1, 2].map(|i| m[i][0] * local[0] + m[i][1] * local[1] + m[i][2] * local[2]);
            // A sensor's range: 6 m along the ray (a fisheye's rays near
            // 90 degrees off axis would otherwise see a plane edge-on, tens
            // of metres away).
            let range_per_depth = norm(local);
            if let Some((s, _)) = scene
                .hit(origin, dir)
                .filter(|&(s, _)| s * range_per_depth <= MAX_RANGE)
            {
                // With dir = R (x/z, y/z, 1), the parameter is the depth.
                depth[y * width + x] = s as f32;
                greys[y * width + x] = grey(add(origin, scale(dir, s)));
            }
        }
    }
    (depth, greys)
}

/// Viewpoints on a sphere of `radius` around `target`: `rings` elevations
/// (poles included) with `per_ring` azimuths each.
pub fn orbit(target: V3, radius: f64, rings: usize, per_ring: usize) -> Vec<Se3Transform> {
    let mut poses = Vec::new();
    for ring in 0..rings {
        let elevation = -80.0 + 160.0 * ring as f64 / (rings - 1) as f64;
        let e = elevation.to_radians();
        for k in 0..per_ring {
            let a = (k as f64 + 0.5 * ring as f64) / per_ring as f64 * std::f64::consts::TAU;
            let eye = add(
                target,
                [
                    radius * e.cos() * a.cos(),
                    radius * e.cos() * a.sin(),
                    radius * e.sin(),
                ],
            );
            poses.push(look_at(eye, target, [0.0, 0.0, 1.0]));
        }
    }
    poses.push(look_at(
        add(target, [0.0, 0.01, radius]),
        target,
        [0.0, 0.0, 1.0],
    ));
    poses.push(look_at(
        add(target, [0.0, 0.01, -radius]),
        target,
        [0.0, 0.0, 1.0],
    ));
    poses
}

/// Closed and consistently wound: every directed edge once, with its twin.
pub fn assert_closed(mesh: &TriangleMesh) {
    let mut directed: HashMap<(u32, u32), u32> = HashMap::new();
    for t in &mesh.triangles {
        for k in 0..3 {
            *directed.entry((t[k], t[(k + 1) % 3])).or_insert(0) += 1;
        }
    }
    for (&(a, b), &n) in &directed {
        assert_eq!(n, 1, "directed edge {a}->{b} used {n} times");
        assert!(directed.contains_key(&(b, a)), "edge {a}->{b} is on a hole");
    }
}

/// `V - E + F` of the mesh, and its number of connected components.
pub fn euler_and_components(mesh: &TriangleMesh) -> (i64, usize) {
    let mut edges = std::collections::HashSet::new();
    for t in &mesh.triangles {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            edges.insert((a.min(b), a.max(b)));
        }
    }
    let mut parent: Vec<u32> = (0..mesh.positions.len() as u32).collect();
    fn find(parent: &mut [u32], mut x: u32) -> u32 {
        while parent[x as usize] != x {
            parent[x as usize] = parent[parent[x as usize] as usize];
            x = parent[x as usize];
        }
        x
    }
    for &(a, b) in &edges {
        let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
        if ra != rb {
            parent[ra as usize] = rb;
        }
    }
    let used: std::collections::HashSet<u32> = mesh.triangles.iter().flatten().copied().collect();
    let roots: std::collections::HashSet<u32> =
        used.iter().map(|&v| find(&mut parent, v)).collect();
    let euler = used.len() as i64 - edges.len() as i64 + mesh.triangles.len() as i64;
    (euler, roots.len())
}

/// Nearest-point queries over a fixed point set, through a uniform grid.
pub struct PointGrid {
    cell: f64,
    cells: HashMap<[i64; 3], Vec<V3>>,
}

impl PointGrid {
    pub fn new(points: impl Iterator<Item = V3>, cell: f64) -> Self {
        let mut cells: HashMap<[i64; 3], Vec<V3>> = HashMap::new();
        for p in points {
            cells
                .entry(p.map(|v| (v / cell).floor() as i64))
                .or_default()
                .push(p);
        }
        Self { cell, cells }
    }

    /// The distance to the nearest point, if one is within one cell.
    pub fn nearest_within_cell(&self, p: V3) -> Option<f64> {
        let c = p.map(|v| (v / self.cell).floor() as i64);
        let mut best = f64::INFINITY;
        for dz in -1..=1 {
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if let Some(points) = self.cells.get(&[c[0] + dx, c[1] + dy, c[2] + dz]) {
                        for &q in points {
                            best = best.min(norm(sub(p, q)));
                        }
                    }
                }
            }
        }
        (best <= self.cell).then_some(best)
    }
}

/// Evenly spread points on a unit sphere (Fibonacci lattice).
pub fn fibonacci_sphere(n: usize) -> Vec<V3> {
    let golden = std::f64::consts::PI * (3.0 - 5f64.sqrt());
    (0..n)
        .map(|i| {
            let z = 1.0 - 2.0 * (i as f64 + 0.5) / n as f64;
            let r = (1.0 - z * z).sqrt();
            let a = golden * i as f64;
            [r * a.cos(), r * a.sin(), z]
        })
        .collect()
}

/// The `q`-quantile (0..1) of `values`.
pub fn quantile(values: &mut [f64], q: f64) -> f64 {
    values.sort_by(|a, b| a.total_cmp(b));
    values[((values.len() - 1) as f64 * q).round() as usize]
}
