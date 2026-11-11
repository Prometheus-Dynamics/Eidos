//! The `contour.runs` case: `eidos_contour::ContourCandidateQuadFinder::apply_runs_quads_into`
//! (the run quad tracer) against `eidos_daedalus::gpu::GpuRunQuads`,
//! candidate for candidate and bit for bit, under several finder settings
//! per input.
//!
//! The inputs are the contour cases' masks (noise, rings, a spiral, holes
//! touching the outer border, a checkerboard, all set, all clear, blobs, dot grids) and marker scenes:
//! markers of six by six cells (a dark border and random cells) at sizes
//! from 7 to 70 px, turned, at the image edges, touching each other and
//! touching clutter (a line through a marker's corner: the hull fallback,
//! at sizes below and past 16 px), with solid blobs past and below the
//! solid gate and specks below the size gate; and shapes at the gates'
//! edges (squares and rings at the size, side and solid limits, notched
//! squares around the hull fallback's sides and fill, eight-vertex
//! squares, triangles, trapezoids, rings on the left edge). The settings: the default
//! finder, every contour point kept, no solid gate (with and without the
//! hull fallback), Douglas-Peucker off (the hull route) with a minimum
//! side, and a loose finder (1 px sides, no Douglas-Peucker floor, a coarse
//! fraction). No job is one the GPU refuses: every run image comes from a
//! mask.

use eidos_contour::{ContourCandidateQuadFinder, ContourCandidateQuadFinderConfig, QuadCandidate};
use eidos_mask::CompactRunImage;

use super::contour::{contour_inputs, drawn};
use super::mask::mask_frame;
use super::motion::xorshift;
use super::{Input, Output, texture};

#[cfg(feature = "gpu")]
type Device = eidos_daedalus::gpu::GpuDevice;

/// The finder settings every input runs.
fn configs() -> [ContourCandidateQuadFinderConfig; 6] {
    let base = ContourCandidateQuadFinderConfig::default();
    [
        base,
        ContourCandidateQuadFinderConfig {
            preserve_contour_points: true,
            ..base
        },
        ContourCandidateQuadFinderConfig {
            solid_max_side: 0,
            ..base
        },
        ContourCandidateQuadFinderConfig {
            solid_max_side: 0,
            dp_hull_fallback_min_side: 0,
            ..base
        },
        ContourCandidateQuadFinderConfig {
            douglas_peucker_fraction_x1000: 0,
            min_side: 10,
            ..base
        },
        ContourCandidateQuadFinderConfig {
            min_width: 1,
            min_height: 1,
            douglas_peucker_fraction_x1000: 120,
            douglas_peucker_min_x100: 0,
            dp_hull_fallback_min_side: 6,
            solid_max_side: 30,
            ..base
        },
    ]
}

/// A marker: centre, side, turn (radians) and the seed of its cells.
struct Marker {
    cx: f64,
    cy: f64,
    side: f64,
    turn: f64,
    seed: u64,
}

/// Whether pixel (`x`, `y`) is dark in a scene of `markers`: a marker's
/// border cells and its dark inner cells.
fn marker_dark(markers: &[Marker], x: i32, y: i32) -> bool {
    let (px, py) = (f64::from(x) + 0.5, f64::from(y) + 0.5);
    markers.iter().any(|m| {
        let (s, c) = m.turn.sin_cos();
        let (dx, dy) = (px - m.cx, py - m.cy);
        let u = (c * dx + s * dy) / m.side + 0.5;
        let v = (-s * dx + c * dy) / m.side + 0.5;
        if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
            return false;
        }
        let (i, j) = ((u * 6.0) as u64, (v * 6.0) as u64);
        if i == 0 || j == 0 || i == 5 || j == 5 {
            return true;
        }
        let mut bits = m.seed;
        (xorshift(&mut bits) >> (i * 4 + j)) & 1 == 1
    })
}

fn scene(
    name: &str,
    w: usize,
    h: usize,
    markers: &[Marker],
    extra: impl Fn(i32, i32) -> bool,
) -> Input {
    drawn(name, w, h, |x, y| marker_dark(markers, x, y) || extra(x, y))
}

fn marker(cx: f64, cy: f64, side: f64, turn: f64, seed: u64) -> Marker {
    Marker {
        cx,
        cy,
        side,
        turn,
        seed,
    }
}

pub(super) fn run_quad_inputs() -> Vec<Input> {
    let mut out = contour_inputs();
    // Markers of every size, turned, a few at the edges.
    let mut seed = 0x51ed_270b_9b2c_4d1fu64;
    let mut markers = Vec::new();
    for (k, side) in [7.0, 9.0, 11.0, 13.0, 15.0, 17.0, 22.0, 30.0, 45.0, 70.0]
        .iter()
        .enumerate()
    {
        let col = (k % 5) as f64;
        let row = (k / 5) as f64;
        markers.push(marker(
            40.0 + col * 85.0,
            45.0 + row * 95.0,
            *side,
            0.13 * k as f64,
            xorshift(&mut seed),
        ));
    }
    markers.push(marker(3.0, 60.0, 24.0, 0.3, xorshift(&mut seed)));
    markers.push(marker(420.0, 187.0, 26.0, -0.2, xorshift(&mut seed)));
    out.push(scene("markers 430x190", 430, 190, &markers, |_, _| false));
    // Touching markers, and clutter through corners (the hull fallback):
    // a line from a 13 px and from a 40 px marker, and a blob beside one.
    let touching = [
        marker(30.0, 30.0, 24.0, 0.0, xorshift(&mut seed)),
        marker(54.0, 30.0, 24.0, 0.0, xorshift(&mut seed)),
        marker(42.0, 54.0, 24.0, 0.4, xorshift(&mut seed)),
        marker(110.0, 40.0, 13.0, 0.1, xorshift(&mut seed)),
        marker(160.0, 50.0, 40.0, -0.25, xorshift(&mut seed)),
        marker(60.0, 110.0, 15.0, 0.6, xorshift(&mut seed)),
    ];
    out.push(scene("touching 220x140", 220, 140, &touching, |x, y| {
        // Lines through two markers' corners, a solid blob past the solid
        // gate, one below it, and specks.
        (y == x - 13 && (100..=125).contains(&x))
            || (x + y == 230 && (140..=190).contains(&x))
            || ((x - 150).pow(2) + (y - 115).pow(2) <= 100)
            || ((x - 190).pow(2) + (y - 110).pow(2) <= 16)
            || (x % 37 == 5 && y % 29 == 3)
            || ((54..=57).contains(&x) && (100..=103).contains(&y))
    }));
    // Markers over texture, as a thresholded camera frame shows them.
    let textured_markers = [
        marker(70.0, 60.0, 36.0, 0.2, xorshift(&mut seed)),
        marker(180.0, 90.0, 20.0, -0.5, xorshift(&mut seed)),
        marker(250.0, 40.0, 14.0, 0.9, xorshift(&mut seed)),
    ];
    out.push(scene(
        "textured 300x150",
        300,
        150,
        &textured_markers,
        |x, y| texture(f64::from(x) * 0.07, f64::from(y) * 0.07) > 0.62,
    ));
    out.extend(shape_inputs());
    // Rings on the left edge whose bottom band starts one column in: every
    // ring row above it starts at column 0.
    out.push(drawn("edge rings 40x40", 40, 40, |x, y| {
        let ring = |x0: i32, y0: i32, side: i32| {
            let (u, v) = (x - x0, y - y0);
            (0..side).contains(&u)
                && (0..side).contains(&v)
                && (u < 2 || u >= side - 2 || v < 2 || v >= side - 2)
                && !(u == 0 && v >= side - 2)
        };
        ring(0, 2, 14) || ring(0, 20, 18) || ring(20, 0, 13)
    }));
    out
}

/// Whether pixel (`x`, `y`)'s centre lies in the polygon `poly` (even-odd).
fn in_polygon(poly: &[(f64, f64)], x: i32, y: i32) -> bool {
    let (px, py) = (f64::from(x) + 0.5, f64::from(y) + 0.5);
    let mut inside = false;
    for i in 0..poly.len() {
        let (ax, ay) = poly[i];
        let (bx, by) = poly[(i + 1) % poly.len()];
        if (ay > py) != (by > py) && px < ax + (py - ay) * (bx - ax) / (by - ay) {
            inside = !inside;
        }
    }
    inside
}

/// Shapes at the gates' edges, laid out in rows: solid and ringed squares
/// at sides around the size, side and solid gates; squares notched to a
/// fill around the hull fallback's 88% at sides around its 12 and 16 px;
/// squares with cut corners (eight vertices); triangles and trapezoids.
fn shape_inputs() -> Vec<Input> {
    let mut polys: Vec<Vec<(f64, f64)>> = Vec::new();
    let mut rings: Vec<(f64, f64, f64)> = Vec::new();
    let (mut x, mut y, mut row) = (2.0, 2.0, 0.0f64);
    let mut place = |w: f64, h: f64| {
        if x + w > 396.0 {
            x = 2.0;
            y += row + 3.0;
            row = 0.0;
        }
        let at = (x, y);
        x += w + 3.0;
        row = row.max(h);
        (at, y + row)
    };
    let rect =
        |(x, y): (f64, f64), w: f64, h: f64| vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)];
    let mut bottom = 0.0f64;
    for side in [
        3.0, 4.0, 5.0, 6.0, 9.0, 10.0, 11.0, 12.0, 13.0, 29.0, 30.0, 31.0,
    ] {
        let (at, _) = place(side, side);
        polys.push(rect(at, side, side));
        let (at, b) = place(side, side);
        rings.push((at.0, at.1, side));
        bottom = bottom.max(b);
    }
    for (w, h) in [(4.0, 7.0), (7.0, 4.0), (4.0, 13.0), (13.0, 4.0), (6.0, 9.0)] {
        let (at, b) = place(w, h);
        polys.push(rect(at, w, h));
        bottom = bottom.max(b);
    }
    for side in [6.0f64, 7.0, 11.0, 12.0, 13.0, 15.0, 16.0, 17.0, 20.0] {
        for depth in [0.3, 0.4, 0.5, 0.6] {
            let ((x, y), b) = place(side, side);
            let d = (side * depth).round();
            polys.push(vec![
                (x, y),
                (x + side * 0.2, y),
                (x + side * 0.5, y + d),
                (x + side * 0.8, y),
                (x + side, y),
                (x + side, y + side),
                (x, y + side),
            ]);
            bottom = bottom.max(b);
        }
    }
    for side in [14.0, 24.0, 40.0] {
        for cut in [1.0, 2.0, 3.0, 5.0] {
            let ((x, y), b) = place(side, side);
            polys.push(vec![
                (x + cut, y),
                (x + side - cut, y),
                (x + side, y + cut),
                (x + side, y + side - cut),
                (x + side - cut, y + side),
                (x + cut, y + side),
                (x, y + side - cut),
                (x, y + cut),
            ]);
            bottom = bottom.max(b);
        }
    }
    for (w, h, skew) in [
        (20.0, 14.0, 0.0),
        (14.0, 20.0, 1.0),
        (25.0, 9.0, 0.5),
        (9.0, 9.0, 0.3),
    ] {
        let ((x, y), _) = place(w, h);
        polys.push(vec![(x + w * skew, y), (x + w, y + h), (x, y + h)]);
        let ((x, y), b) = place(w, h);
        polys.push(vec![
            (x + w * 0.3, y),
            (x + w * 0.7 + skew, y),
            (x + w, y + h),
            (x, y + h),
        ]);
        bottom = bottom.max(b);
    }
    // Squares notched on all four sides: eight Douglas-Peucker vertices
    // whose hull is the square.
    for side in [16.0f64, 20.0, 24.0, 30.0] {
        for depth in [0.25, 0.35] {
            let ((x, y), b) = place(side, side);
            let d = (side * depth).round();
            let (a, m, e) = (side * 0.25, side * 0.5, side * 0.75);
            polys.push(vec![
                (x, y),
                (x + a, y),
                (x + m, y + d),
                (x + e, y),
                (x + side, y),
                (x + side, y + a),
                (x + side - d, y + m),
                (x + side, y + e),
                (x + side, y + side),
                (x + e, y + side),
                (x + m, y + side - d),
                (x + a, y + side),
                (x, y + side),
                (x, y + e),
                (x + d, y + m),
                (x, y + a),
            ]);
            bottom = bottom.max(b);
        }
    }
    // Triangles in every direction.
    let mut seed = 0x7a3c_91e5_02b4_d6f8u64;
    for _ in 0..40 {
        let mut r =
            |lo: f64, hi: f64| lo + (hi - lo) * (xorshift(&mut seed) % 1000) as f64 / 1000.0;
        let size = r(8.0, 36.0);
        let ((x, y), b) = place(size, size);
        polys.push(vec![
            (x + r(0.0, size), y),
            (x + size, y + r(0.0, size)),
            (x + r(0.0, size * 0.5), y + size),
        ]);
        bottom = bottom.max(b);
    }
    // Small random polygons: approximations at pixel scale.
    for k in 0..160 {
        let mut r =
            |lo: f64, hi: f64| lo + (hi - lo) * (xorshift(&mut seed) % 1000) as f64 / 1000.0;
        let size = r(4.0, 14.0);
        let ((x, y), b) = place(size, size);
        let corners = 4 + k % 3;
        let poly: Vec<(f64, f64)> = (0..corners)
            .map(|i| {
                let t = (i as f64 + r(0.0, 0.6)) / corners as f64 * core::f64::consts::TAU;
                let reach = r(0.3, 0.5) * size;
                (
                    (x + size * 0.5 + reach * t.cos()).round(),
                    (y + size * 0.5 + reach * t.sin()).round(),
                )
            })
            .collect();
        polys.push(poly);
        bottom = bottom.max(b);
    }
    let height = bottom as usize + 3;
    vec![drawn(
        &format!("shapes 400x{height}"),
        400,
        height,
        |px, py| {
            polys.iter().any(|p| in_polygon(p, px, py))
                || rings.iter().any(|&(rx, ry, side)| {
                    let (u, v) = (f64::from(px) - rx, f64::from(py) - ry);
                    (0.0..side).contains(&u)
                        && (0.0..side).contains(&v)
                        && !((2.0..side - 2.0).contains(&u) && (2.0..side - 2.0).contains(&v))
                })
        },
    )]
}

/// The runs of `input`'s mask (nonzero bytes set).
fn runs_of(input: &Input) -> CompactRunImage {
    let mut runs = CompactRunImage::default();
    runs.rebuild_from_mask(&mask_frame(&input.grey, input.width, input.height))
        .expect("runs");
    runs
}

fn push_candidates(out: &mut Vec<u8>, candidates: &[QuadCandidate]) {
    out.extend((candidates.len() as u32).to_le_bytes());
    for c in candidates {
        for v in
            c.quad
                .corners
                .iter()
                .flat_map(|p| [p.x, p.y])
                .chain([c.area, c.perimeter, c.score])
        {
            out.extend(v.to_bits().to_le_bytes());
        }
    }
}

pub(super) fn run_quads_cpu(input: &Input) -> Output {
    let runs = runs_of(input);
    let mut out = Vec::new();
    for config in configs() {
        let mut finder = ContourCandidateQuadFinder::new(config);
        let mut candidates = Vec::new();
        finder
            .apply_runs_quads_into(&runs, &mut candidates)
            .expect("run quads");
        push_candidates(&mut out, &candidates);
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn run_quads_gpu(device: &Device, input: &Input) -> Output {
    let mut kernel = eidos_daedalus::gpu::GpuRunQuads::new(device).expect("kernel");
    let runs = runs_of(input);
    let mut out = Vec::new();
    for config in configs() {
        let route = ContourCandidateQuadFinder::new(config)
            .run_quad_route()
            .expect("the run route");
        let candidates = kernel.apply(device, route, &runs).expect("run quads");
        push_candidates(&mut out, &candidates);
    }
    Output::Bytes(out)
}
