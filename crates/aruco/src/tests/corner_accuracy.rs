//! Corner accuracy on synthetic renders with exact corners: a 36h11 tag
//! warped by a pinhole camera (tilt, in-plane rotation, offset), 4x4
//! supersampled, blurred and given Gaussian noise, with its quad perturbed
//! by up to 2 px per coordinate as a detector's would be. Compares the
//! refiner's sub-pixel corners with the truth.
//!
//! `#[ignore]`: run with `EIDOS_CORNER_REPORT=<file> cargo test -p eidos-aruco
//! corner_accuracy -- --ignored --nocapture`; the report goes to the file.

use crate::decode::corner_refine::{refine_quad_band, refine_quad_plane};
use crate::decode::luma_plane::StridedLuma;
use crate::{
    ArucoDictionaryKind, ArucoQuad, CornerRefinerConfig, PointF, PointI, dictionary, marker_bit,
};
use std::fmt::Write as _;
use std::time::Instant;

const SIDE_PX: usize = 480;
const FOCAL: f64 = 600.0;
const CENTRE: f64 = 240.0;
const TRIALS: usize = 300;

struct Rng(u64);

impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    fn normal(&mut self) -> f64 {
        let u1 = self.uniform().max(1e-12);
        let u2 = self.uniform();
        (-2.0 * u1.ln()).sqrt() * (2.0 * core::f64::consts::PI * u2).cos()
    }
}

/// Plane-to-image homography `H = K [r1 r2 t]` for a unit square tag.
#[derive(Clone, Copy)]
struct Homography([[f64; 3]; 3]);

impl Homography {
    fn apply(&self, x: f64, y: f64) -> (f64, f64) {
        let m = &self.0;
        let w = m[2][0] * x + m[2][1] * y + m[2][2];
        (
            (m[0][0] * x + m[0][1] * y + m[0][2]) / w,
            (m[1][0] * x + m[1][1] * y + m[1][2]) / w,
        )
    }

    fn inverse(&self) -> Homography {
        let m = &self.0;
        let c = [
            [
                m[1][1] * m[2][2] - m[1][2] * m[2][1],
                m[0][2] * m[2][1] - m[0][1] * m[2][2],
                m[0][1] * m[1][2] - m[0][2] * m[1][1],
            ],
            [
                m[1][2] * m[2][0] - m[1][0] * m[2][2],
                m[0][0] * m[2][2] - m[0][2] * m[2][0],
                m[0][2] * m[1][0] - m[0][0] * m[1][2],
            ],
            [
                m[1][0] * m[2][1] - m[1][1] * m[2][0],
                m[0][1] * m[2][0] - m[0][0] * m[2][1],
                m[0][0] * m[1][1] - m[0][1] * m[1][0],
            ],
        ];
        Homography(c)
    }
}

/// One synthetic tag: its image corners (marker order) and the render.
struct Scene {
    truth: [PointF; 4],
    image: Vec<u8>,
}

struct Look {
    name: &'static str,
    side_px: f64,
    tilt: (f64, f64),
    blur: f64,
    noise: f64,
}

const LOOKS: [Look; 5] = [
    Look {
        name: "near_160px",
        side_px: 160.0,
        tilt: (5.0, 8.0),
        blur: 0.6,
        noise: 2.0,
    },
    Look {
        name: "far_28px",
        side_px: 28.0,
        tilt: (15.0, 10.0),
        blur: 0.8,
        noise: 3.0,
    },
    Look {
        name: "small_16px",
        side_px: 16.0,
        tilt: (10.0, 5.0),
        blur: 0.8,
        noise: 3.0,
    },
    Look {
        name: "oblique_90px_55deg",
        side_px: 90.0,
        tilt: (55.0, -30.0),
        blur: 1.0,
        noise: 3.0,
    },
    Look {
        name: "blurred_60px",
        side_px: 60.0,
        tilt: (10.0, 10.0),
        blur: 2.0,
        noise: 2.0,
    },
];

fn rotation(tilt: (f64, f64), spin: f64) -> [[f64; 3]; 3] {
    let (ax, ay) = (tilt.0.to_radians(), tilt.1.to_radians());
    let (sx, cx) = ax.sin_cos();
    let (sy, cy) = ay.sin_cos();
    let (sz, cz) = spin.sin_cos();
    let rx = [[1.0, 0.0, 0.0], [0.0, cx, -sx], [0.0, sx, cx]];
    let ry = [[cy, 0.0, sy], [0.0, 1.0, 0.0], [-sy, 0.0, cy]];
    let rz = [[cz, -sz, 0.0], [sz, cz, 0.0], [0.0, 0.0, 1.0]];
    let mul = |a: [[f64; 3]; 3], b: [[f64; 3]; 3]| {
        let mut out = [[0.0; 3]; 3];
        for (i, row) in out.iter_mut().enumerate() {
            for (j, value) in row.iter_mut().enumerate() {
                *value = (0..3).map(|k| a[i][k] * b[k][j]).sum();
            }
        }
        out
    };
    mul(rz, mul(rx, ry))
}

fn render(look: &Look, bytes: [u8; 7], rng: &mut Rng) -> Scene {
    let spin = rng.uniform() * core::f64::consts::TAU;
    let r = rotation(look.tilt, spin);
    let depth = FOCAL / look.side_px;
    let ox = (rng.uniform() - 0.5) * 160.0;
    let oy = (rng.uniform() - 0.5) * 160.0;
    let t = [ox / FOCAL * depth, oy / FOCAL * depth, depth];
    let h = Homography([
        [
            FOCAL * r[0][0] + CENTRE * r[2][0],
            FOCAL * r[0][1] + CENTRE * r[2][1],
            FOCAL * t[0] + CENTRE * t[2],
        ],
        [
            FOCAL * r[1][0] + CENTRE * r[2][0],
            FOCAL * r[1][1] + CENTRE * r[2][1],
            FOCAL * t[1] + CENTRE * t[2],
        ],
        [r[2][0], r[2][1], t[2]],
    ]);
    let inverse = h.inverse();
    let corners = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)];
    let truth = corners.map(|(x, y)| {
        let (u, v) = h.apply(x, y);
        PointF {
            x: u as f32,
            y: v as f32,
        }
    });
    let mut image = vec![200f64; SIDE_PX * SIDE_PX];
    const SS: usize = 4;
    for y in 0..SIDE_PX {
        for x in 0..SIDE_PX {
            let mut sum = 0.0;
            for sy in 0..SS {
                for sx in 0..SS {
                    let px = x as f64 - 0.5 + (sx as f64 + 0.5) / SS as f64;
                    let py = y as f64 - 0.5 + (sy as f64 + 0.5) / SS as f64;
                    let (u, v) = inverse.apply(px, py);
                    let value = if u.abs() <= 0.5 && v.abs() <= 0.5 {
                        let gx = (((u + 0.5) * 8.0) as usize).min(7);
                        let gy = (((v + 0.5) * 8.0) as usize).min(7);
                        if gx == 0 || gy == 0 || gx == 7 || gy == 7 {
                            30.0
                        } else if marker_bit(bytes, (gy - 1) * 6 + (gx - 1)) {
                            230.0
                        } else {
                            30.0
                        }
                    } else {
                        200.0
                    };
                    sum += value;
                }
            }
            image[y * SIDE_PX + x] = sum / (SS * SS) as f64;
        }
    }
    let image = blur(&image, look.blur);
    let bytes_out = image
        .iter()
        .map(|&value| {
            (value + look.noise * rng.normal())
                .round()
                .clamp(0.0, 255.0) as u8
        })
        .collect();
    Scene {
        truth,
        image: bytes_out,
    }
}

fn blur(image: &[f64], sigma: f64) -> Vec<f64> {
    if sigma <= 0.0 {
        return image.to_vec();
    }
    let radius = (3.0 * sigma).ceil() as i32;
    let kernel: Vec<f64> = (-radius..=radius)
        .map(|k| (-(k * k) as f64 / (2.0 * sigma * sigma)).exp())
        .collect();
    let norm: f64 = kernel.iter().sum();
    let clamp = |v: i32| v.clamp(0, SIDE_PX as i32 - 1) as usize;
    let mut horizontal = vec![0.0; image.len()];
    for y in 0..SIDE_PX {
        for x in 0..SIDE_PX {
            let mut acc = 0.0;
            for (i, weight) in kernel.iter().enumerate() {
                let sx = clamp(x as i32 + i as i32 - radius);
                acc += weight * image[y * SIDE_PX + sx];
            }
            horizontal[y * SIDE_PX + x] = acc / norm;
        }
    }
    let mut out = vec![0.0; image.len()];
    for y in 0..SIDE_PX {
        for x in 0..SIDE_PX {
            let mut acc = 0.0;
            for (i, weight) in kernel.iter().enumerate() {
                let sy = clamp(y as i32 + i as i32 - radius);
                acc += weight * horizontal[sy * SIDE_PX + x];
            }
            out[y * SIDE_PX + x] = acc / norm;
        }
    }
    out
}

fn rms(corners: &[PointF; 4], truth: &[PointF; 4]) -> f64 {
    let sum: f64 = corners
        .iter()
        .zip(truth)
        .map(|(c, t)| {
            let (dx, dy) = (f64::from(c.x - t.x), f64::from(c.y - t.y));
            dx * dx + dy * dy
        })
        .sum();
    (sum / 4.0).sqrt()
}

fn percentile(sorted: &[f64], q: f64) -> f64 {
    sorted[((sorted.len() - 1) as f64 * q).round() as usize]
}

#[test]
#[ignore = "synthetic corner accuracy report; set EIDOS_CORNER_REPORT"]
fn corner_accuracy_report() {
    let Ok(path) = std::env::var("EIDOS_CORNER_REPORT") else {
        return;
    };
    let dict = dictionary(ArucoDictionaryKind::AprilTag36h11);
    let markers: Vec<_> = dict.marker_iter().collect();
    let config = CornerRefinerConfig::DEFAULT;
    let mut report = String::new();
    writeln!(report, "look,input_rms,current_rms,band_rms,current_p90,band_p90,current_fail,band_fail,current_ns,band_ns").unwrap();
    for look in &LOOKS {
        let mut rng = Rng(0x9e37_79b9_7f4a_7c15 ^ look.side_px.to_bits());
        let (mut input, mut current, mut band) = (Vec::new(), Vec::new(), Vec::new());
        let (mut current_fail, mut band_fail) = (0usize, 0usize);
        let (mut current_ns, mut band_ns) = (0u128, 0u128);
        let mut scenes = Vec::new();
        for _ in 0..TRIALS {
            let marker = markers[(rng.uniform() * markers.len() as f64) as usize % markers.len()];
            let scene = render(look, marker.rotations[0], &mut rng);
            scenes.push(scene);
        }
        for scene in &scenes {
            let quad = ArucoQuad {
                corners: scene.truth.map(|c| PointI {
                    x: (c.x + (rng.uniform() as f32 - 0.5) * 4.0).round() as i32,
                    y: (c.y + (rng.uniform() as f32 - 0.5) * 4.0).round() as i32,
                }),
            };
            let quad_f = quad.corners.map(|p| PointF {
                x: p.x as f32,
                y: p.y as f32,
            });
            input.push(rms(&quad_f, &scene.truth));
            let plane = StridedLuma::new(&scene.image, SIDE_PX, SIDE_PX, SIDE_PX).expect("plane");
            let start = Instant::now();
            let got = refine_quad_plane(plane, &quad, config);
            current_ns += start.elapsed().as_nanos();
            if got.refined {
                current.push(rms(&got.corners, &scene.truth));
            } else {
                current_fail += 1;
                current.push(rms(&quad_f, &scene.truth));
            }
            let start = Instant::now();
            let got = refine_quad_band(plane, &quad, config);
            band_ns += start.elapsed().as_nanos();
            if got.refined {
                band.push(rms(&got.corners, &scene.truth));
            } else {
                band_fail += 1;
                band.push(rms(&quad_f, &scene.truth));
            }
        }
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        let sorted = |v: &[f64]| {
            let mut s = v.to_vec();
            s.sort_by(|a, b| a.partial_cmp(b).unwrap());
            s
        };
        let (si, sc, sb) = (sorted(&input), sorted(&current), sorted(&band));
        writeln!(
            report,
            "{},{:.3},{:.3},{:.3},{:.3},{:.3},{},{},{},{}",
            look.name,
            mean(&input),
            mean(&current),
            mean(&band),
            percentile(&sc, 0.9),
            percentile(&sb, 0.9),
            current_fail,
            band_fail,
            current_ns / TRIALS as u128,
            band_ns / TRIALS as u128,
        )
        .unwrap();
        let _ = percentile(&si, 0.5);
    }
    std::fs::write(path, report).expect("write report");
}

/// CPU timing of the two refiners on the same renders, run as separate
/// processes (`EIDOS_CORNER_TIMING=current|band`) under `/usr/bin/time`, so
/// the verdict is the process user CPU time, back to back, not wall clock.
#[test]
#[ignore = "timing; set EIDOS_CORNER_TIMING=current|band"]
fn corner_timing_cpu() {
    let Ok(which) = std::env::var("EIDOS_CORNER_TIMING") else {
        return;
    };
    let dict = dictionary(ArucoDictionaryKind::AprilTag36h11);
    let markers: Vec<_> = dict.marker_iter().collect();
    let config = CornerRefinerConfig::DEFAULT;
    let mut rng = Rng(0x2545_f491_4f6c_dd1d);
    let mut cases = Vec::new();
    for look in &LOOKS {
        for _ in 0..50 {
            let marker = markers[(rng.uniform() * markers.len() as f64) as usize % markers.len()];
            let scene = render(look, marker.rotations[0], &mut rng);
            let quad = ArucoQuad {
                corners: scene.truth.map(|c| PointI {
                    x: c.x.round() as i32,
                    y: c.y.round() as i32,
                }),
            };
            cases.push((scene.image, quad));
        }
    }
    let mut sink = 0.0f32;
    let reps = if which == "none" { 0 } else { 40 };
    for _ in 0..reps {
        for (image, quad) in &cases {
            let plane = StridedLuma::new(image, SIDE_PX, SIDE_PX, SIDE_PX).expect("plane");
            let got = if which == "band" {
                refine_quad_band(plane, quad, config)
            } else {
                refine_quad_plane(plane, quad, config)
            };
            sink += got.corners[0].x;
        }
    }
    assert!(sink.is_finite());
}

/// Accuracy against tag size: the crossover where the band fit starts to
/// beat the current refiner (`EIDOS_CORNER_REPORT`, same trials and noise
/// as the looks above).
#[test]
#[ignore = "size sweep; set EIDOS_CORNER_REPORT"]
fn corner_size_sweep() {
    let Ok(path) = std::env::var("EIDOS_CORNER_REPORT") else {
        return;
    };
    let dict = dictionary(ArucoDictionaryKind::AprilTag36h11);
    let markers: Vec<_> = dict.marker_iter().collect();
    let config = CornerRefinerConfig::DEFAULT;
    let mut report =
        String::from("side_px,input_rms,current_rms,band_rms,current_fail,band_fail\n");
    for side_px in [12.0, 14.0, 16.0, 18.0, 20.0, 24.0, 28.0, 32.0, 40.0, 48.0] {
        let look = Look {
            name: "sweep",
            side_px,
            tilt: (12.0, 8.0),
            blur: 0.8,
            noise: 3.0,
        };
        let mut rng = Rng(0x51_7cc1_b727_220a ^ side_px.to_bits());
        let (mut input, mut current, mut band) = (Vec::new(), Vec::new(), Vec::new());
        let (mut current_fail, mut band_fail) = (0usize, 0usize);
        for _ in 0..TRIALS {
            let marker = markers[(rng.uniform() * markers.len() as f64) as usize % markers.len()];
            let scene = render(&look, marker.rotations[0], &mut rng);
            let quad = ArucoQuad {
                corners: scene.truth.map(|c| PointI {
                    x: (c.x + (rng.uniform() as f32 - 0.5) * 4.0).round() as i32,
                    y: (c.y + (rng.uniform() as f32 - 0.5) * 4.0).round() as i32,
                }),
            };
            let quad_f = quad.corners.map(|p| PointF {
                x: p.x as f32,
                y: p.y as f32,
            });
            input.push(rms(&quad_f, &scene.truth));
            let plane = StridedLuma::new(&scene.image, SIDE_PX, SIDE_PX, SIDE_PX).expect("plane");
            let got = refine_quad_plane(plane, &quad, config);
            if got.refined {
                current.push(rms(&got.corners, &scene.truth));
            } else {
                current_fail += 1;
                current.push(rms(&quad_f, &scene.truth));
            }
            let got = refine_quad_band(plane, &quad, config);
            if got.refined {
                band.push(rms(&got.corners, &scene.truth));
            } else {
                band_fail += 1;
                band.push(rms(&quad_f, &scene.truth));
            }
        }
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        writeln!(
            report,
            "{side_px},{:.3},{:.3},{:.3},{current_fail},{band_fail}",
            mean(&input),
            mean(&current),
            mean(&band)
        )
        .unwrap();
    }
    std::fs::write(path, report).expect("write report");
}
