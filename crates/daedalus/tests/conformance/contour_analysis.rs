//! The `contour.analysis` cases: `eidos_contour`'s `polygon_perimeter`,
//! `polygon_area`, `convex_hull_into` and
//! `approximate_contour_douglas_peucker_into` against
//! `eidos_daedalus::gpu::GpuContourAnalysis`, over a batch of contours at
//! once, point for point and bit for bit.
//!
//! Each input is a batch of contours (`others`, one contour each as i32
//! pairs): degenerate ones (empty, one point, a point twice, a closing
//! duplicate, collinear and repeated points), random walks, coarse grids
//! (many repeated points and distance ties), a spiral, and walks far out
//! where `x + y` and `x - y` saturate, and contours across the whole i32
//! range (differences, products and sums past i32 and i64, which the CPU
//! takes exactly). The Douglas-Peucker jobs run open and closed with
//! absolute epsilons (zero and negative, which copy; small; huge; infinite)
//! and perimeter fractions. No job is one the CPU refuses: no epsilon is
//! NaN.

use eidos_contour::{
    Contour, ConvexHullScratch, DouglasPeuckerConfig, DouglasPeuckerEpsilonPolicy, PointI,
    approximate_contour_douglas_peucker_into, convex_hull_into, polygon_area, polygon_perimeter,
};

use super::{Input, Output};

#[cfg(feature = "gpu")]
type Device = eidos_daedalus::gpu::GpuDevice;

fn xorshift(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

fn input(name: &str, contours: Vec<Vec<PointI>>) -> Input {
    let mut out = Input::grey(name.into(), 1, 1, vec![0]);
    out.others = contours
        .iter()
        .map(|c| {
            c.iter()
                .flat_map(|p| [p.x, p.y])
                .flat_map(i32::to_le_bytes)
                .collect()
        })
        .collect();
    out
}

fn contours_of(input: &Input) -> Vec<Vec<PointI>> {
    input
        .others
        .iter()
        .map(|bytes| {
            bytes
                .as_chunks::<8>()
                .0
                .iter()
                .map(|b| PointI {
                    x: i32::from_le_bytes([b[0], b[1], b[2], b[3]]),
                    y: i32::from_le_bytes([b[4], b[5], b[6], b[7]]),
                })
                .collect()
        })
        .collect()
}

fn walk(seed: &mut u64, len: usize, start: PointI, step: i32) -> Vec<PointI> {
    let mut p = start;
    (0..len)
        .map(|_| {
            let r = xorshift(seed);
            p.x += (r % (2 * step as u64 + 1)) as i32 - step;
            p.y += ((r >> 20) % (2 * step as u64 + 1)) as i32 - step;
            p
        })
        .collect()
}

pub(super) fn analysis_inputs() -> Vec<Input> {
    let p = |x, y| PointI { x, y };
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut out = vec![input(
        "degenerate",
        vec![
            vec![],
            vec![p(3, 4)],
            vec![p(3, 4), p(3, 4)],
            vec![p(3, 4), p(-7, 9)],
            vec![p(3, 4), p(-7, 9), p(3, 4)],
            vec![p(1, 1); 5],
            vec![p(0, 0), p(1, 1), p(2, 2), p(3, 3), p(4, 4)],
            vec![p(0, 0), p(4, 0), p(4, 4), p(0, 4), p(0, 0)],
            vec![
                p(0, 0),
                p(4, 0),
                p(4, 0),
                p(4, 4),
                p(0, 4),
                p(0, 4),
                p(0, 0),
            ],
            vec![p(5, 5), p(0, 0), p(5, 5), p(9, 1), p(5, 5)],
            vec![p(0, 0), p(10, 0), p(10, 0), p(0, 0), p(5, 5), p(0, 0)],
            vec![p(2, 2), p(3, 2), p(2, 2)],
            vec![p(2, 2), p(3, 2), p(2, 3), p(2, 2), p(9, 9)],
        ],
    )];
    let walks = (0..14)
        .map(|k| walk(&mut seed, 3 + k * 5, p(k as i32 * 3, -(k as i32)), 3))
        .collect();
    out.push(input("walks", walks));
    let coarse = (0..10)
        .map(|k| {
            (0..5 + k * 3)
                .map(|_| {
                    let r = xorshift(&mut seed);
                    p((r % 4) as i32, ((r >> 8) % 4) as i32)
                })
                .collect()
        })
        .collect();
    out.push(input("coarse", coarse));
    let spiral = (0..240)
        .map(|i| {
            let t = i as f64 * 0.11;
            let r = 4.0 + t * 7.0;
            p((r * t.cos()).round() as i32, (r * t.sin()).round() as i32)
        })
        .collect();
    let mut circle: Vec<PointI> = (0..96)
        .map(|i| {
            let t = i as f64 * std::f64::consts::TAU / 96.0;
            p(
                (50.0 * t.cos()).round() as i32,
                (50.0 * t.sin()).round() as i32,
            )
        })
        .collect();
    circle.push(circle[0]);
    out.push(input("spiral and circle", vec![spiral, circle]));
    let far = vec![
        walk(&mut seed, 40, p(1_500_000_000, 1_500_000_000), 900),
        walk(&mut seed, 33, p(-2_000_000_000, 1_900_000_000), 5000),
        walk(&mut seed, 25, p(-1_000_000, 16_777_217), 1),
        walk(&mut seed, 30, p(123_456_789, -98_765_432), 70_000),
    ];
    // Around x - y = i32::MIN, where the CPU's saturating difference makes
    // some extremes tie.
    let edge = (0..6).map(|_| walk(&mut seed, 40, p(-1_073_700_000, 1_073_700_000), 30_000));
    // Two points past x - y = i32::MIN, the first not the lowest: the CPU
    // takes the first of the tied (saturated) minimum, and the farthest of
    // its pairs leaves the x and y extremes for the largest x - y.
    let o = |dx: i32, dy: i32| p(-1_073_741_000 + dx, 1_073_741_000 + dy);
    let tied = vec![
        o(-1000, 1000),
        o(-1500, 1500),
        o(0, 1600),
        o(3500, -1000),
        o(3000, -3000),
        o(0, -3200),
        o(-1600, 0),
    ];
    let mirrored: Vec<PointI> = tied.iter().map(|q| p(-q.x, -q.y)).collect();
    let low = far[0].iter().map(|q| p(-q.x, -q.y)).collect();
    let far = far
        .into_iter()
        .chain(edge)
        .chain([tied, mirrored, low])
        .collect();
    out.push(input("far", far));
    // Across the whole i32 range: differences, cross products, squared
    // distances and shoelace sums past i32 and i64 (the CPU takes them
    // exactly).
    let (lo, hi) = (i32::MIN, i32::MAX);
    let wide = (0..6)
        .map(|k| {
            let mut c: Vec<PointI> = (0..9 + k * 7)
                .map(|_| {
                    let r = xorshift(&mut seed);
                    p(r as i32, (r >> 32) as i32)
                })
                .collect();
            if k % 2 == 1 {
                c.push(c[0]);
            }
            c
        })
        .chain([
            vec![p(lo, lo), p(hi, lo), p(hi, hi), p(lo, hi)],
            vec![p(lo, lo), p(hi, lo), p(hi, hi), p(lo, hi), p(lo, lo)],
            vec![
                p(lo, lo),
                p(0, lo + 1),
                p(hi, lo),
                p(hi, hi),
                p(0, 0),
                p(lo, hi),
            ],
            vec![
                p(lo, hi),
                p(hi, lo),
                p(0, 0),
                p(-5, 7),
                p(hi, hi),
                p(lo, lo),
                p(1, -1),
            ],
        ])
        .collect();
    out.push(input("i32 range", wide));
    out
}

fn push_points(out: &mut Vec<u8>, points: &[PointI]) {
    out.extend((points.len() as u32).to_le_bytes());
    for q in points {
        out.extend(q.x.to_le_bytes());
        out.extend(q.y.to_le_bytes());
    }
}

pub(super) fn measures_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    for contour in contours_of(input) {
        for closed in [false, true] {
            out.extend(polygon_perimeter(&contour, closed).to_bits().to_le_bytes());
        }
        out.extend(polygon_area(&contour).to_bits().to_le_bytes());
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn measures_gpu(device: &Device, input: &Input) -> Output {
    let mut kernel = eidos_daedalus::gpu::GpuContourAnalysis::new(device).expect("kernel");
    let contours = contours_of(input);
    let refs: Vec<&[PointI]> = contours.iter().map(Vec::as_slice).collect();
    let open = kernel.perimeters(device, &refs, false).expect("perimeters");
    let closed = kernel.perimeters(device, &refs, true).expect("perimeters");
    let areas = kernel.areas(device, &refs).expect("areas");
    let mut out = Vec::new();
    for i in 0..contours.len() {
        for v in [open[i], closed[i], areas[i]] {
            out.extend(v.to_bits().to_le_bytes());
        }
    }
    Output::Bytes(out)
}

pub(super) fn hull_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    let mut scratch = ConvexHullScratch::default();
    let mut hull = Vec::new();
    for points in contours_of(input) {
        convex_hull_into(&Contour { points }, &mut scratch, &mut hull);
        push_points(&mut out, &hull);
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn hull_gpu(device: &Device, input: &Input) -> Output {
    let mut kernel = eidos_daedalus::gpu::GpuContourAnalysis::new(device).expect("kernel");
    let contours = contours_of(input);
    let refs: Vec<&[PointI]> = contours.iter().map(Vec::as_slice).collect();
    let mut out = Vec::new();
    for hull in kernel.convex_hulls(device, &refs).expect("hulls") {
        push_points(&mut out, &hull);
    }
    Output::Bytes(out)
}

fn dp_configs() -> Vec<DouglasPeuckerConfig> {
    let mut out = Vec::new();
    for closed in [false, true] {
        for epsilon in [0.0, -1.0, 0.5, 1.0, 2.5, 1e9, f32::INFINITY] {
            out.push(DouglasPeuckerConfig {
                epsilon,
                closed,
                epsilon_policy: DouglasPeuckerEpsilonPolicy::Absolute,
            });
        }
        for (fraction, min) in [(0.02, 0.0), (0.1, 3.0), (0.0, 1.5)] {
            out.push(DouglasPeuckerConfig {
                epsilon: 0.0,
                closed,
                epsilon_policy: DouglasPeuckerEpsilonPolicy::PerimeterFraction { fraction, min },
            });
        }
    }
    out
}

pub(super) fn dp_cpu(input: &Input) -> Output {
    let mut out = Vec::new();
    let mut approx = Vec::new();
    let contours = contours_of(input);
    for config in dp_configs() {
        for contour in &contours {
            approximate_contour_douglas_peucker_into(contour, config, &mut approx);
            push_points(&mut out, &approx);
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn dp_gpu(device: &Device, input: &Input) -> Output {
    let mut kernel = eidos_daedalus::gpu::GpuContourAnalysis::new(device).expect("kernel");
    let contours = contours_of(input);
    let refs: Vec<&[PointI]> = contours.iter().map(Vec::as_slice).collect();
    let mut out = Vec::new();
    for config in dp_configs() {
        for approx in kernel.douglas_peucker(device, &refs, config).expect("dp") {
            push_points(&mut out, &approx);
        }
    }
    Output::Bytes(out)
}
