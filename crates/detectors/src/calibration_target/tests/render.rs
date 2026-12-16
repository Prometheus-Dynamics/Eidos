//! Synthetic board renders for the calibration target tests.
//!
//! Every pixel's ray is undistorted through the camera's own lens model
//! (Brown-Conrady or equidistant), then intersected with the board plane, so
//! the lens distortion of the render is exact. Supersampled 2x2, blurred
//! lightly, with deterministic uniform noise.

use eidos_aruco::{BitGrid, dictionary};
use eidos_calibration::{
    CameraCalibration, DistortionCoefficients, LensModel, RodriguesVector, distort_norm,
    rodrigues_to_matrix, undistort_iter,
};

use std::cell::RefCell;
use std::rc::Rc;

use crate::calibration_target::{CharucoBoard, ChessboardBoard};

/// Camera and image size, with the undistorted ray of every supersample.
pub(crate) struct Sim {
    pub calibration: CameraCalibration,
    pub width: usize,
    pub height: usize,
    /// Undistorted normalised rays, `SUBSAMPLES^2` per pixel.
    rays: Vec<(f64, f64)>,
}

impl Sim {
    /// The camera's [`Sim`], shared with the calling thread's last two
    /// requests of the same camera and size. A `Sim` is a pure function of
    /// them (bit for bit), and building one undistorts every supersample's ray
    /// (about 4.9 M at 640 x 480), which was most of each board test: tests
    /// that render several boards through one camera build it once. Two
    /// entries per thread bound the memory (about 80 MB each) when the test
    /// harness runs tests on parallel threads.
    pub(crate) fn shared(calibration: CameraCalibration, width: usize, height: usize) -> Rc<Self> {
        thread_local! {
            static SIMS: RefCell<Vec<(String, Rc<Sim>)>> = const { RefCell::new(Vec::new()) };
        }
        // Debug prints every f64 in its shortest round-trip form: equal keys, equal cameras.
        let key = format!("{calibration:?} {width}x{height}");
        SIMS.with(|sims| {
            let mut sims = sims.borrow_mut();
            if let Some(i) = sims.iter().position(|(k, _)| *k == key) {
                let hit = sims.remove(i);
                let sim = Rc::clone(&hit.1);
                sims.push(hit);
                return sim;
            }
            let sim = Rc::new(Self::new(calibration, width, height));
            if sims.len() == 2 {
                sims.remove(0);
            }
            sims.push((key, Rc::clone(&sim)));
            sim
        })
    }

    pub(crate) fn new(calibration: CameraCalibration, width: usize, height: usize) -> Self {
        let k = calibration.intrinsics;
        let mut rays = Vec::with_capacity(width * height * SUBSAMPLES * SUBSAMPLES);
        for y in 0..height {
            for x in 0..width {
                for (sy, sx) in subsample_offsets() {
                    // Pixel centres sit at integer coordinates (the ArUco and
                    // calibration convention); the subsamples are inside the pixel.
                    let u = x as f64 + sx - 0.5;
                    let v = y as f64 + sy - 0.5;
                    let distorted = eidos_calibration::Point2 {
                        x: (u - k.cx) / k.fx,
                        y: (v - k.cy) / k.fy,
                    };
                    let ray = undistort_iter(
                        distorted,
                        calibration.distortion,
                        calibration.lens_model,
                        20,
                    );
                    rays.push((ray.x, ray.y));
                }
            }
        }
        Self {
            calibration,
            width,
            height,
            rays,
        }
    }

    /// Pixel of board point `(x, y, 0)` under the pose, if in front.
    pub(crate) fn project(&self, pose: &Pose, x: f64, y: f64) -> Option<(f64, f64)> {
        let r = pose.matrix;
        let cam = [
            r[0][0] * x + r[0][1] * y + pose.t[0],
            r[1][0] * x + r[1][1] * y + pose.t[1],
            r[2][0] * x + r[2][1] * y + pose.t[2],
        ];
        if cam[2] <= 1e-9 {
            return None;
        }
        let normalized = eidos_calibration::Point2 {
            x: cam[0] / cam[2],
            y: cam[1] / cam[2],
        };
        let d = distort_norm(
            normalized,
            self.calibration.distortion,
            self.calibration.lens_model,
        );
        let k = self.calibration.intrinsics;
        Some((k.fx * d.x + k.cx, k.fy * d.y + k.cy))
    }
}

/// Supersamples per pixel side.
pub(crate) const SUBSAMPLES: usize = 4;

fn subsample_offsets() -> Vec<(f64, f64)> {
    let mut out = Vec::with_capacity(SUBSAMPLES * SUBSAMPLES);
    for j in 0..SUBSAMPLES {
        for i in 0..SUBSAMPLES {
            let o = (j as f64 + 0.5) / SUBSAMPLES as f64;
            let p = (i as f64 + 0.5) / SUBSAMPLES as f64;
            out.push((o, p));
        }
    }
    out
}

/// Board-to-camera pose.
pub(crate) struct Pose {
    pub matrix: [[f64; 3]; 3],
    pub t: [f64; 3],
}

pub(crate) fn pose(rvec: [f64; 3], t: [f64; 3]) -> Pose {
    let rv = RodriguesVector {
        x: rvec[0],
        y: rvec[1],
        z: rvec[2],
    };
    Pose {
        matrix: rodrigues_to_matrix(rv).m,
        t,
    }
}

/// The inverse of a 3x3 matrix given by its columns.
fn solve3(cols: [[f64; 3]; 3], rhs: [f64; 3]) -> Option<[f64; 3]> {
    let [a, b, c] = cols;
    let det = a[0] * (b[1] * c[2] - b[2] * c[1]) - b[0] * (a[1] * c[2] - a[2] * c[1])
        + c[0] * (a[1] * b[2] - a[2] * b[1]);
    if det.abs() < 1e-12 {
        return None;
    }
    let cross = |u: [f64; 3], v: [f64; 3]| {
        [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ]
    };
    let dot = |u: [f64; 3], v: [f64; 3]| u[0] * v[0] + u[1] * v[1] + u[2] * v[2];
    let x = dot(cross(rhs, b), c) / det;
    let y = dot(cross(a, rhs), c) / det;
    let z = dot(cross(a, b), rhs) / det;
    Some([x, y, z])
}

/// Shading of a board point in metres, 0..=255.
pub(crate) type Shade<'a> = dyn Fn(f64, f64) -> u8 + 'a;

/// Renders `shade` through `sim` under `pose`, then the optional blur and
/// noise. Outside the board the paper is `background`.
pub(crate) fn render(
    sim: &Sim,
    pose: &Pose,
    shade: &Shade<'_>,
    blur: bool,
    noise_amplitude: f64,
    seed: u64,
) -> Vec<u8> {
    let (w, h) = (sim.width, sim.height);
    let r = pose.matrix;
    let t = pose.t;
    let mut out = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut acc = 0.0f64;
            let per_pixel = SUBSAMPLES * SUBSAMPLES;
            for s in 0..per_pixel {
                let (dx, dy) = sim.rays[(y * w + x) * per_pixel + s];
                // Solve lambda * (dx, dy, 1) = X r1 + Y r2 + t for (X, Y, lambda).
                let cols = [
                    [r[0][0], r[1][0], r[2][0]],
                    [r[0][1], r[1][1], r[2][1]],
                    [-dx, -dy, -1.0],
                ];
                let rhs = [-t[0], -t[1], -t[2]];
                let value = match solve3(cols, rhs) {
                    Some([bx, by, lambda]) if lambda > 0.0 => {
                        // The rays point at the board from the camera; lambda > 0.
                        f64::from(shade(bx, by))
                    }
                    _ => 200.0,
                };
                acc += value;
            }
            out[y * w + x] = (acc / per_pixel as f64).round().clamp(0.0, 255.0) as u8;
        }
    }
    if blur {
        out = blur_3(&out, w, h);
    }
    if noise_amplitude > 0.0 {
        let mut state = seed | 1;
        for value in out.iter_mut() {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let unit = (state % 10_000) as f64 / 10_000.0 * 2.0 - 1.0;
            *value = (f64::from(*value) + unit * noise_amplitude)
                .round()
                .clamp(0.0, 255.0) as u8;
        }
    }
    out
}

fn blur_3(src: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut tmp = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            let l = src[y * w + x.saturating_sub(1)] as u32;
            let c = src[y * w + x] as u32;
            let r = src[y * w + (x + 1).min(w - 1)] as u32;
            tmp[y * w + x] = ((l + 2 * c + r + 2) / 4) as u8;
        }
    }
    let mut out = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            let u = tmp[y.saturating_sub(1) * w + x] as u32;
            let c = tmp[y * w + x] as u32;
            let d = tmp[(y + 1).min(h - 1) * w + x] as u32;
            out[y * w + x] = ((u + 2 * c + d + 2) / 4) as u8;
        }
    }
    out
}

/// Shading of a chessboard whose squares are `squares_x x squares_y`, origin
/// at the first inner corner, square `(r, c)` spanning
/// `[(c - 1) s, c s] x [(r - 1) s, r s]`, black where `(r + c)` is even.
pub(crate) fn chessboard_shade(squares_x: i64, squares_y: i64, s: f64) -> impl Fn(f64, f64) -> u8 {
    move |x: f64, y: f64| {
        let c = (x / s).floor() as i64 + 1;
        let r = (y / s).floor() as i64 + 1;
        if c < 0 || r < 0 || c >= squares_x || r >= squares_y {
            return 200;
        }
        if (r + c) % 2 == 0 { 35 } else { 225 }
    }
}

/// Shading of a ChArUco board as the board describes it: black squares where
/// the layout says so, and in each marker square the marker of the board's
/// dictionary id for that layout index (bit set is white; black border).
pub(crate) fn charuco_shade(board: &CharucoBoard) -> impl Fn(f64, f64) -> u8 + use<> {
    charuco_shade_with_rotation(board, 0)
}

/// Renders a ChArUco board with every marker rotated by `marker_rotation`
/// quarter turns (`2` matches OpenCV `cv2.aruco.CharucoBoard` printed
/// AprilTag ChArUco boards where markers are rotated 180°).
pub(crate) fn charuco_shade_with_rotation(
    board: &CharucoBoard,
    marker_rotation: u8,
) -> impl Fn(f64, f64) -> u8 + use<> {
    let s = board.square_size();
    let m = board.marker_size();
    let dict = dictionary(board.dictionary());
    let grid_size = usize::from(dict.marker_size);
    // Payload bits of every marker, by layout index.
    let bits: Vec<Option<BitGrid>> = (0..board.marker_count())
        .map(|index| {
            let id = board.marker_id(index)?;
            BitGrid::from_marker(dict, id, marker_rotation)
        })
        .collect();
    // Layout index of every marker square, row-major over the squares; None
    // for the black squares.
    let (sx, sy) = (i64::from(board.squares_x()), i64::from(board.squares_y()));
    let mut index_of: Vec<Option<usize>> = vec![None; (sx * sy) as usize];
    let mut is_marker = vec![false; (sx * sy) as usize];
    let mut next = 0usize;
    for r in 0..sy {
        for c in 0..sx {
            let slot = (r * sx + c) as usize;
            if board.is_marker_square(r as u32, c as u32) {
                is_marker[slot] = true;
                index_of[slot] = Some(next);
                next += 1;
            }
        }
    }
    move |x: f64, y: f64| {
        let c = (x / s).floor() as i64 + 1;
        let r = (y / s).floor() as i64 + 1;
        if c < 0 || r < 0 || c >= sx || r >= sy {
            return 200;
        }
        let slot = (r * sx + c) as usize;
        if !is_marker[slot] {
            return 35;
        }
        let index = index_of[slot].unwrap_or(usize::MAX);
        let cx = (c as f64 - 0.5) * s;
        let cy = (r as f64 - 0.5) * s;
        let u = (x - (cx - m * 0.5)) / m;
        let v = (y - (cy - m * 0.5)) / m;
        if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
            return 225;
        }
        let cells = grid_size + 2;
        let ci = (u * cells as f64) as usize;
        let cj = (v * cells as f64) as usize;
        if ci == 0 || cj == 0 || ci == cells - 1 || cj == cells - 1 {
            return 35;
        }
        match bits.get(index).and_then(|g| g.as_ref()) {
            Some(grid) => {
                if grid.bit(ci - 1, cj - 1) {
                    240
                } else {
                    25
                }
            }
            None => 225,
        }
    }
}

pub(crate) fn chessboard_squares(board: ChessboardBoard) -> (i64, i64) {
    (
        i64::from(board.inner_cols()) + 1,
        i64::from(board.inner_rows()) + 1,
    )
}

/// Distortion of a pinhole camera with radial, tangential and `k3` terms.
pub(crate) fn brown_conrady() -> DistortionCoefficients {
    DistortionCoefficients {
        k1: -0.22,
        k2: 0.06,
        p1: 0.0009,
        p2: -0.0006,
        k3: -0.01,
        ..DistortionCoefficients::default()
    }
}

/// Equidistant fisheye distortion.
pub(crate) fn equidistant() -> DistortionCoefficients {
    DistortionCoefficients {
        k1: 0.04,
        k2: -0.01,
        k3: 0.002,
        k4: -0.0005,
        ..DistortionCoefficients::default()
    }
}

pub(crate) fn camera(lens_model: LensModel) -> CameraCalibration {
    use eidos_calibration::CameraIntrinsics;
    let distortion = match lens_model {
        LensModel::Pinhole => brown_conrady(),
        LensModel::Fisheye => equidistant(),
    };
    CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: 640.0,
            fy: 642.0,
            cx: 322.0,
            cy: 238.0,
            skew: 0.0,
        },
        distortion,
        undistort_iters: 5,
        lens_model,
    }
}
