//! Synthetic scenes with known geometry, ray-traced through a calibrated
//! camera: textured rectangles (planes, the faces of boxes), the image and
//! the true depth of every pixel.

use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, PixelCoordinate,
    RotationMatrix3, Se3Transform, Translation3, unproject_pixel,
};

/// A textured rectangle: `origin + a * u + b * v` for `a` in `[0, width]`,
/// `b` in `[0, height]` (`u`, `v` unit and orthogonal).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rect {
    pub origin: [f64; 3],
    pub u: [f64; 3],
    pub v: [f64; 3],
    pub width: f64,
    pub height: f64,
    pub seed: u32,
}

impl Rect {
    fn normal(&self) -> [f64; 3] {
        cross(self.u, self.v)
    }
}

pub(crate) struct Scene {
    pub rects: Vec<Rect>,
}

impl Scene {
    /// A large wall facing the camera at `distance` along `z`.
    pub fn wall(distance: f64, seed: u32) -> Rect {
        Rect {
            origin: [-20.0, -20.0, distance],
            u: [1.0, 0.0, 0.0],
            v: [0.0, 1.0, 0.0],
            width: 40.0,
            height: 40.0,
            seed,
        }
    }

    /// The five visible faces of an axis-aligned box from `min` to `max`
    /// (all but the face towards +z).
    pub fn boxed(min: [f64; 3], max: [f64; 3], seed: u32) -> Vec<Rect> {
        let size = [max[0] - min[0], max[1] - min[1], max[2] - min[2]];
        vec![
            // Front (towards the camera, -z).
            Rect {
                origin: min,
                u: [1.0, 0.0, 0.0],
                v: [0.0, 1.0, 0.0],
                width: size[0],
                height: size[1],
                seed,
            },
            // Left and right.
            Rect {
                origin: min,
                u: [0.0, 0.0, 1.0],
                v: [0.0, 1.0, 0.0],
                width: size[2],
                height: size[1],
                seed: seed + 1,
            },
            Rect {
                origin: [max[0], min[1], min[2]],
                u: [0.0, 0.0, 1.0],
                v: [0.0, 1.0, 0.0],
                width: size[2],
                height: size[1],
                seed: seed + 2,
            },
            // Top and bottom.
            Rect {
                origin: min,
                u: [1.0, 0.0, 0.0],
                v: [0.0, 0.0, 1.0],
                width: size[0],
                height: size[2],
                seed: seed + 3,
            },
            Rect {
                origin: [min[0], max[1], min[2]],
                u: [1.0, 0.0, 0.0],
                v: [0.0, 0.0, 1.0],
                width: size[0],
                height: size[2],
                seed: seed + 4,
            },
        ]
    }

    /// The nearest hit along `origin + s * direction`: the distance `s`
    /// (in units of `direction`) and the brightness there.
    pub fn trace(&self, origin: [f64; 3], direction: [f64; 3]) -> Option<(f64, f64)> {
        let mut best: Option<(f64, f64)> = None;
        for rect in &self.rects {
            let n = rect.normal();
            let denom = dot(n, direction);
            if denom.abs() < 1e-12 {
                continue;
            }
            let s = dot(n, sub(rect.origin, origin)) / denom;
            if s <= 1e-6 || best.is_some_and(|(b, _)| s >= b) {
                continue;
            }
            let hit = add(origin, scale(direction, s));
            let local = sub(hit, rect.origin);
            let (a, b) = (dot(local, rect.u), dot(local, rect.v));
            if a < 0.0 || b < 0.0 || a > rect.width || b > rect.height {
                continue;
            }
            best = Some((s, texture(a, b, rect.seed)));
        }
        best
    }

    /// The image and true depth (camera `z`, 0 where nothing is hit) seen
    /// by `calibration` at `world_from_camera`, each pixel the mean of 4
    /// samples.
    pub fn render(
        &self,
        calibration: &CameraCalibration,
        world_from_camera: &Se3Transform,
        width: usize,
        height: usize,
    ) -> (Vec<u8>, Vec<f32>) {
        let r = world_from_camera.rotation.m;
        let t = world_from_camera.translation;
        let origin = [t.x, t.y, t.z];
        let mut image = vec![0u8; width * height];
        let mut depth = vec![0f32; width * height];
        let ray = |u: f64, v: f64| -> Option<[f64; 3]> {
            let n = unproject_pixel(PixelCoordinate { u, v }, calibration)?;
            let c = [n.x, n.y, 1.0];
            Some([
                r[0][0] * c[0] + r[0][1] * c[1] + r[0][2] * c[2],
                r[1][0] * c[0] + r[1][1] * c[1] + r[1][2] * c[2],
                r[2][0] * c[0] + r[2][1] * c[1] + r[2][2] * c[2],
            ])
        };
        for y in 0..height {
            for x in 0..width {
                let (u, v) = (x as f64, y as f64);
                if let Some(direction) = ray(u, v) {
                    // Camera-frame directions have z = 1, so s is the depth.
                    if let Some((s, _)) = self.trace(origin, direction) {
                        depth[y * width + x] = s as f32;
                    }
                }
                let mut sum = 0.0;
                for (dx, dy) in [(-0.25, -0.25), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25)] {
                    sum += ray(u + dx, v + dy)
                        .and_then(|d| self.trace(origin, d))
                        .map_or(0.0, |(_, value)| value);
                }
                image[y * width + x] = (sum / 4.0).round().clamp(0.0, 255.0) as u8;
            }
        }
        (image, depth)
    }
}

/// Smooth value noise in texture coordinates (metres): four octaves of
/// bilinearly interpolated lattice values, periods 16 cm down to 2 cm,
/// mapped to 30..230.
fn texture(a: f64, b: f64, seed: u32) -> f64 {
    let mut value = 0.0;
    let mut weight = 0.0;
    for (octave, period) in [0.16, 0.08, 0.04, 0.02].into_iter().enumerate() {
        let (sa, sb) = (a / period, b / period);
        let (ia, ib) = (sa.floor(), sb.floor());
        let (fa, fb) = (sa - ia, sb - ib);
        let (fa, fb) = (fa * fa * (3.0 - 2.0 * fa), fb * fb * (3.0 - 2.0 * fb));
        let lattice =
            |i: f64, j: f64| hash(i as i64, j as i64, seed.wrapping_add(octave as u32 * 7919));
        let top = lattice(ia, ib) + (lattice(ia + 1.0, ib) - lattice(ia, ib)) * fa;
        let bottom =
            lattice(ia, ib + 1.0) + (lattice(ia + 1.0, ib + 1.0) - lattice(ia, ib + 1.0)) * fa;
        let w = 1.0 / (octave as f64 + 1.0);
        value += w * (top + (bottom - top) * fb);
        weight += w;
    }
    30.0 + 200.0 * value / weight
}

/// A value in `[0, 1)` per lattice point.
fn hash(i: i64, j: i64, seed: u32) -> f64 {
    let mut h = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (j as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F)
        ^ u64::from(seed).wrapping_mul(0x1656_67B1_9E37_79F9);
    h ^= h >> 33;
    h = h.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    h ^= h >> 33;
    (h >> 11) as f64 / (1u64 << 53) as f64
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

/// A camera pose: rotation by `yaw` about y then `pitch` about x, at
/// `position`.
pub(crate) fn pose(position: [f64; 3], yaw: f64, pitch: f64) -> Se3Transform {
    let (cy, sy) = (yaw.cos(), yaw.sin());
    let (cp, sp) = (pitch.cos(), pitch.sin());
    let ry = [[cy, 0.0, sy], [0.0, 1.0, 0.0], [-sy, 0.0, cy]];
    let rx = [[1.0, 0.0, 0.0], [0.0, cp, -sp], [0.0, sp, cp]];
    let mut m = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            m[i][j] = (0..3).map(|k| ry[i][k] * rx[k][j]).sum();
        }
    }
    Se3Transform {
        rotation: RotationMatrix3 { m },
        translation: Translation3 {
            x: position[0],
            y: position[1],
            z: position[2],
        },
    }
}

/// A 320x240 pinhole camera with mild radial distortion.
pub(crate) fn pinhole() -> (CameraCalibration, usize, usize) {
    (
        CameraCalibration {
            intrinsics: CameraIntrinsics {
                fx: 300.0,
                fy: 300.0,
                cx: 159.5,
                cy: 119.5,
                skew: 0.0,
            },
            distortion: DistortionCoefficients {
                k1: -0.08,
                k2: 0.02,
                ..DistortionCoefficients::default()
            },
            undistort_iters: 10,
            lens_model: LensModel::Pinhole,
        },
        320,
        240,
    )
}

/// A 640x400 equidistant fisheye: the recorded test camera at half
/// resolution (about 130 degrees across).
pub(crate) fn fisheye() -> (CameraCalibration, usize, usize) {
    (
        CameraCalibration {
            intrinsics: CameraIntrinsics {
                fx: 283.25,
                fy: 282.69,
                cx: 313.4,
                cy: 175.65,
                skew: 0.0,
            },
            distortion: DistortionCoefficients {
                k1: -0.0156,
                k2: 0.0281,
                k3: -0.0134,
                k4: 0.0015,
                ..DistortionCoefficients::default()
            },
            undistort_iters: 10,
            lens_model: LensModel::Fisheye,
        },
        640,
        400,
    )
}
