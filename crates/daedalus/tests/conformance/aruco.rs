//! The `aruco.decode` case: `eidos_aruco::QuadDetectionDecoder`'s decode
//! (`apply_into` on integer quads, `apply_subpixel_into` on sub-pixel ones)
//! against `eidos_daedalus::gpu::GpuArucoDecode`, detection for detection
//! in order with the sub-pixel corners and the report's counters, and the
//! kernels' libm against this machine's.
//!
//! The frames: rendered scenes of markers from six dictionaries (turned,
//! mirrored, on steep views, a few pixels wide, blurred, cut by the frame
//! edge and near it), real crops from `testing/` (AprilTag 16h5 on a wall
//! and in a webcam frame, a close steep 36h11 tag, a 36h11 positive and a
//! screen negative), scenes painted cell by cell onto the decoder's gates,
//! ties, cross reads and stage order, and blank, noise and one-pixel-thin
//! frames. The quads:
//! each rendered tag's true corners, rounded, nudged a pixel or two (the
//! weak-decode retry), shrunk, wound the other way and started at another
//! corner; the CPU candidate finder's quads on the real crops with their
//! refined corners; random, off-frame, degenerate and non-convex quads.
//! The decoders: every sample mode, with and without validation, the
//! dark-border gate and the weak retry, the dictionaries' own correction
//! limits and 0 and 1 (the exact and one-bit 4x4 sweeps), a two-cell
//! border. No job is one the CPU or the GPU refuses.

use eidos_aruco::{
    ArucoDetections, ArucoDictionaryKind, ArucoQuad, ArucoQuads, BitGrid, BitGridSampleMode,
    BitGridSamplerConfig, CornerRefineArgs, CornerRefineCornersArgs, CornerRefineQuadsArgs,
    CornerRefineReport, CornerRefiner, CornerRefinerConfig, DecodeQuadsArgs,
    DecodeSubpixelQuadsArgs, MarkerValidationConfig, PointF, PointI, QuadDecodePolicy,
    QuadDetectionDecoder, QuadDetectionDecoderConfig, RefinedCorners, RefinedQuad, dictionary,
};
use eidos_detectors::aruco::{TrackRoi, TrackWindowSearch};
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};

use super::{Input, Output, texture};

#[cfg(feature = "gpu")]
type Device = eidos_daedalus::gpu::GpuDevice;

fn xorshift(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

/// A tight grey frame holding `luma` (the decoder reads a tight plane's
/// payloads as the GPU does).
fn tight_frame(luma: &[u8], width: usize, height: usize) -> eidos_core::FrameLease {
    let mut frame = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .format(FixtureFormat::Grey)
    .build()
    .expect("grey frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[..width].copy_from_slice(&luma[y * width..(y + 1) * width]);
        });
    frame
}

// ------------------------------------------------------------ scenes

/// One rendered marker: its dictionary, id, rotation, the image corners of
/// its black square (top-left, top-right, bottom-right, bottom-left of the
/// code), whether its cells are mirrored and the payload cells it flips
/// (bit `y * size + x`).
#[derive(Clone, Copy)]
struct Tag {
    kind: ArucoDictionaryKind,
    id: u32,
    rotation: u8,
    corners: [(f64, f64); 4],
    mirror: bool,
    flip: u64,
}

/// The homography taking the unit square's corners to `q`.
fn square_to_quad(q: [(f64, f64); 4]) -> [f64; 9] {
    let (x0, y0) = q[0];
    let (x1, y1) = q[1];
    let (x2, y2) = q[2];
    let (x3, y3) = q[3];
    let (sx, sy) = (x0 - x1 + x2 - x3, y0 - y1 + y2 - y3);
    let (dx1, dy1) = (x1 - x2, y1 - y2);
    let (dx2, dy2) = (x3 - x2, y3 - y2);
    let det = dx1 * dy2 - dx2 * dy1;
    let g = (sx * dy2 - dx2 * sy) / det;
    let h = (dx1 * sy - sx * dy1) / det;
    [
        x1 - x0 + g * x1,
        x3 - x0 + h * x3,
        x0,
        y1 - y0 + g * y1,
        y3 - y0 + h * y3,
        y0,
        g,
        h,
        1.0,
    ]
}

fn invert3(m: [f64; 9]) -> [f64; 9] {
    let [a, b, c, d, e, f, g, h, i] = m;
    let det = a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g);
    [
        (e * i - f * h) / det,
        (c * h - b * i) / det,
        (b * f - c * e) / det,
        (f * g - d * i) / det,
        (a * i - c * g) / det,
        (c * d - a * f) / det,
        (d * h - e * g) / det,
        (b * g - a * h) / det,
        (a * e - b * d) / det,
    ]
}

/// `tags` over a textured ground, 2x2 supersampled, each with a one-cell
/// light quiet zone; `blur` box blurs of radius 1 afterwards.
fn render(w: usize, h: usize, tags: &[Tag], blur: usize) -> Vec<u8> {
    let maps: Vec<([f64; 9], BitGrid, usize)> = tags
        .iter()
        .map(|t| {
            let d = dictionary(t.kind);
            let bits = BitGrid::from_marker(d, t.id, t.rotation).expect("marker");
            (
                invert3(square_to_quad(t.corners)),
                bits,
                usize::from(d.marker_size),
            )
        })
        .collect();
    let mut img = vec![0f64; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut sum = 0.0;
            for s in 0..4 {
                let px = x as f64 + (s % 2) as f64 * 0.5 - 0.25;
                let py = y as f64 + (s / 2) as f64 * 0.5 - 0.25;
                let mut value = 150.0 + 60.0 * (texture(px * 2.0, py * 2.0) / 255.0 - 0.5);
                for ((m, bits, size), tag) in maps.iter().zip(tags) {
                    let z = m[6] * px + m[7] * py + m[8];
                    let u = (m[0] * px + m[1] * py + m[2]) / z;
                    let v = (m[3] * px + m[4] * py + m[5]) / z;
                    let n = (size + 2) as f64;
                    if !(-1.0 / n..1.0 + 1.0 / n).contains(&u)
                        || !(-1.0 / n..1.0 + 1.0 / n).contains(&v)
                    {
                        continue;
                    }
                    let (cx, cy) = ((u * n).floor(), (v * n).floor());
                    value = if cx < 0.0 || cy < 0.0 || cx >= n || cy >= n {
                        215.0
                    } else if cx == 0.0 || cy == 0.0 || cx == n - 1.0 || cy == n - 1.0 {
                        35.0
                    } else {
                        let (mut bx, by) = (cx as usize - 1, cy as usize - 1);
                        if tag.mirror {
                            bx = size - 1 - bx;
                        }
                        if bits.bit(bx, by) ^ (tag.flip >> (by * size + bx) & 1 == 1) {
                            215.0
                        } else {
                            35.0
                        }
                    };
                }
                sum += value;
            }
            img[y * w + x] = sum / 4.0;
        }
    }
    for _ in 0..blur {
        let src = img.clone();
        for y in 0..h {
            for x in 0..w {
                let mut s = 0.0;
                for (dx, dy) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1), (0, 0)] {
                    let xx = (x as i64 + dx).clamp(0, w as i64 - 1) as usize;
                    let yy = (y as i64 + dy).clamp(0, h as i64 - 1) as usize;
                    s += src[yy * w + xx];
                }
                img[y * w + x] = s / 5.0;
            }
        }
    }
    img.iter()
        .map(|&v| v.round().clamp(0.0, 255.0) as u8)
        .collect()
}

/// A square of side `side` centred at `(cx, cy)`, turned by `angle`, with
/// its far edge pulled in by `persp` of the side (a steep view).
fn tag_quad(cx: f64, cy: f64, side: f64, angle: f64, persp: f64) -> [(f64, f64); 4] {
    let r = side / 2.0;
    let pts = [(-r, -r), (r, -r), (r, r), (-r, r)];
    let (s, c) = angle.sin_cos();
    pts.map(|(x, y)| {
        let x = if y < 0.0 { x * (1.0 - persp) } else { x };
        (cx + x * c - y * s, cy + x * s + y * c)
    })
}

fn tag(kind: ArucoDictionaryKind, id: u32, rotation: u8, corners: [(f64, f64); 4]) -> Tag {
    Tag {
        kind,
        id,
        rotation,
        corners,
        mirror: false,
        flip: 0,
    }
}

/// The payload of `kind`'s code `id` (rotation 0) as a cell mask.
fn code_mask(kind: ArucoDictionaryKind, id: u32, rotation: u8) -> Option<u64> {
    let d = dictionary(kind);
    let size = usize::from(d.marker_size);
    let bits = BitGrid::from_marker(d, id, rotation)?;
    let mut mask = 0u64;
    for y in 0..size {
        for x in 0..size {
            if bits.bit(x, y) {
                mask |= 1 << (y * size + x);
            }
        }
    }
    Some(mask)
}

/// A tag of `kind` whose payload is halfway between a code and another
/// (any rotation) within `limit` bits of both, with no code nearer: the
/// decoders' ties at their best distance. The first such code, its
/// nearest partner and the partner's lowest differing cells.
fn tie_tag(kind: ArucoDictionaryKind, limit: u32, corners: [(f64, f64); 4]) -> Tag {
    let mut codes = Vec::new();
    for id in 0.. {
        let Some(m) = code_mask(kind, id, 0) else {
            break;
        };
        codes.push((id, m));
        for r in 1..4 {
            codes.push((id, code_mask(kind, id, r).expect("rotation")));
        }
    }
    for &(a, ka) in codes.iter().step_by(4) {
        for distance in (2..=2 * limit).step_by(2) {
            for &(b, kb) in &codes {
                if b == a || (ka ^ kb).count_ones() != distance {
                    continue;
                }
                let mut flip = 0u64;
                let mut diff = ka ^ kb;
                for _ in 0..distance / 2 {
                    flip |= diff.isolate_lowest_one();
                    diff &= diff - 1;
                }
                let key = ka ^ flip;
                let best = codes
                    .iter()
                    .map(|c| (key ^ c.1).count_ones())
                    .min()
                    .expect("codes");
                if best == distance / 2 {
                    let mut t = tag(kind, a, 0, corners);
                    t.flip = flip;
                    return t;
                }
            }
        }
    }
    panic!("no tie within {limit} bits");
}

use ArucoDictionaryKind as K;

/// The rendered scenes and their tags.
fn scenes() -> Vec<(String, usize, usize, Vec<Tag>, usize)> {
    let mut mirrored = tag(K::Aruco4x4_50, 3, 0, tag_quad(170.0, 30.0, 26.0, 0.1, 0.0));
    mirrored.mirror = true;
    vec![
        (
            "ties 210x90".into(),
            210,
            90,
            vec![
                tie_tag(K::Aruco5x5_50, 4, tag_quad(40.0, 45.0, 50.0, 0.0, 0.0)),
                tie_tag(K::Aruco6x6_50, 7, tag_quad(105.0, 45.0, 50.0, 0.0, 0.0)),
                tie_tag(K::Aruco5x5_100, 4, tag_quad(170.0, 45.0, 50.0, 0.0, 0.0)),
            ],
            0,
        ),
        (
            "six dictionaries 200x150".into(),
            200,
            150,
            vec![
                tag(K::Aruco4x4_50, 7, 0, tag_quad(30.0, 30.0, 34.0, 0.0, 0.0)),
                tag(K::Aruco5x5_100, 33, 1, tag_quad(85.0, 35.0, 40.0, 0.5, 0.0)),
                tag(
                    K::Aruco6x6_250,
                    101,
                    2,
                    tag_quad(140.0, 95.0, 52.0, -0.3, 0.35),
                ),
                tag(
                    K::AprilTag36h11,
                    16,
                    3,
                    tag_quad(60.0, 105.0, 50.0, 2.0, 0.15),
                ),
                tag(K::AprilTag16h5, 5, 0, tag_quad(110.0, 70.0, 18.0, 0.8, 0.0)),
                mirrored,
                // Cut by the left edge, and a corner two pixels from the bottom.
                tag(K::Aruco4x4_50, 12, 2, tag_quad(5.0, 75.0, 30.0, 0.2, 0.0)),
                tag(
                    K::Aruco4x4_50,
                    21,
                    1,
                    tag_quad(185.0, 132.0, 26.0, 0.0, 0.0),
                ),
            ],
            0,
        ),
        (
            // Two of a 6x6 tag's eight cell columns off the frame: a
            // quarter of its cells, the masked decode's limit.
            "quarter off 100x90".into(),
            100,
            90,
            vec![tag(
                K::Aruco6x6_250,
                77,
                0,
                tag_quad(16.0, 45.0, 64.0, 0.0, 0.0),
            )],
            0,
        ),
        (
            "blurred small 120x90".into(),
            120,
            90,
            vec![
                tag(K::Aruco4x4_50, 30, 3, tag_quad(25.0, 25.0, 24.0, 0.3, 0.0)),
                tag(K::AprilTag16h5, 9, 1, tag_quad(70.0, 30.0, 22.0, -0.6, 0.2)),
                tag(
                    K::Aruco7x7_100,
                    44,
                    0,
                    tag_quad(70.0, 65.0, 40.0, 0.05, 0.45),
                ),
                tag(
                    K::AprilTag36h11,
                    200,
                    2,
                    tag_quad(105.0, 70.0, 30.0, 1.2, 0.0),
                ),
            ],
            1,
        ),
        (
            "large sharp 320x240".into(),
            320,
            240,
            vec![
                tag(
                    K::Aruco4x4_50,
                    9,
                    0,
                    tag_quad(95.0, 110.0, 150.0, 0.15, 0.0),
                ),
                tag(
                    K::AprilTag36h11,
                    77,
                    1,
                    tag_quad(240.0, 70.0, 90.0, -0.4, 0.3),
                ),
                tag(
                    K::Aruco5x5_100,
                    60,
                    2,
                    tag_quad(240.0, 180.0, 45.0, 0.7, 0.0),
                ),
                tag(K::Aruco4x4_50, 2, 3, tag_quad(190.0, 222.0, 20.0, 0.0, 0.0)),
            ],
            0,
        ),
        (
            "large blurred 320x240".into(),
            320,
            240,
            vec![
                tag(K::Aruco4x4_50, 40, 1, tag_quad(70.0, 70.0, 60.0, 0.3, 0.0)),
                tag(
                    K::Aruco6x6_250,
                    150,
                    0,
                    tag_quad(200.0, 130.0, 100.0, -0.2, 0.2),
                ),
                tag(
                    K::AprilTag36h11,
                    300,
                    2,
                    tag_quad(70.0, 180.0, 56.0, 0.0, 0.0),
                ),
            ],
            6,
        ),
        (
            "clipped 240x180".into(),
            240,
            180,
            vec![
                tag(K::Aruco4x4_50, 19, 0, tag_quad(55.0, 55.0, 70.0, 0.1, 0.0)),
                tag(
                    K::Aruco4x4_50,
                    44,
                    2,
                    tag_quad(170.0, 95.0, 90.0, -0.25, 0.0),
                ),
                tag(
                    K::AprilTag36h11,
                    5,
                    1,
                    tag_quad(55.0, 135.0, 60.0, 0.05, 0.0),
                ),
            ],
            0,
        ),
    ]
}

/// The 4x4_50 cell levels of a flat tag (6 x 6 cells, border included),
/// each a pair of levels laid as a pixel checkerboard.
type FlatCells = Vec<(u8, u8)>;

/// `id`'s payload cells at `one` and `zero`, its border at `zero`.
fn flat_cells(id: u32, one: (u8, u8), zero: (u8, u8)) -> FlatCells {
    let mask = code_mask(K::Aruco4x4_50, id, 0).expect("code");
    (0..36)
        .map(|i| {
            let (x, y) = (i % 6, i / 6);
            let payload = (1..5).contains(&x) && (1..5).contains(&y);
            if payload && mask >> ((y - 1) * 4 + x - 1) & 1 == 1 {
                one
            } else {
                zero
            }
        })
        .collect()
}

/// Flat-level tags, 7 px cells on a 200 ground, whose reads sit on the
/// decoders' ties and rounding edges:
/// - an Otsu tie: 4x4 code 19 (11 ones) with 8 ones at 89, 3 at 204 and
///   the rest at 20, whose two splits have the same between-class
///   variance in f32 (the first split wins);
/// - a threshold sweep tie: cells reading a code within one bit at 96 and
///   another code within one bit at 112 (the first threshold wins);
/// - the fixed thresholds' rounding: ones as a 99 / 100 checkerboard (a
///   cross mean of 499 / 5 rounds to the 100 threshold) and as a
///   127 / 128 one (a 3 x 3 mean of 1148 / 9 rounds to 128).
fn flat_tags() -> Vec<FlatCells> {
    let mut tags = Vec::new();
    let mut otsu = flat_cells(19, (204, 204), (20, 20));
    let mut low = 0;
    for cell in &mut otsu {
        if cell.0 == 204 && low < 8 {
            *cell = (89, 89);
            low += 1;
        }
    }
    tags.push(otsu);
    // Codes a (one bit added) and b (one bit off) whose reads nest.
    let codes: Vec<(u32, u64)> = (0..50)
        .flat_map(|id| (0..4).map(move |r| (id, code_mask(K::Aruco4x4_50, id, r).expect("code"))))
        .collect();
    let mut sweep = None;
    'search: for &(a, ka) in codes.iter().step_by(4) {
        for bit in 0..16 {
            let k1 = ka | 1 << bit;
            if k1 == ka {
                continue;
            }
            for &(b, kb) in &codes {
                for off in 0..16 {
                    let k2 = kb ^ 1 << off;
                    let nearest = |k: u64| codes.iter().map(|c| (k ^ c.1).count_ones()).min();
                    if b != a
                        && k2 & !k1 == 0
                        && k2 != k1
                        && nearest(k1) == Some(1)
                        && nearest(k2) == Some(1)
                    {
                        sweep = Some((k1, k2));
                        break 'search;
                    }
                }
            }
        }
    }
    let (k1, k2) = sweep.expect("nested reads");
    tags.push(
        (0..36)
            .map(|i| {
                let (x, y) = (i % 6, i / 6);
                if !((1..5).contains(&x) && (1..5).contains(&y)) {
                    return (30, 30);
                }
                let bit = 1u64 << ((y - 1) * 4 + x - 1);
                if k2 & bit != 0 {
                    (200, 200)
                } else if k1 & bit != 0 {
                    (100, 100)
                } else {
                    (30, 30)
                }
            })
            .collect(),
    );
    tags.push(flat_cells(0, (100, 99), (30, 30)));
    tags.push(flat_cells(0, (128, 127), (30, 30)));
    tags
}

/// The flat tags' image: tag `k`'s cells from x = 10 + 50 k, y = 10.
fn flat_image() -> (usize, usize, Vec<u8>) {
    let (w, h) = (210, 62);
    let mut grey = vec![200u8; w * h];
    for (k, cells) in flat_tags().iter().enumerate() {
        for (i, &(a, b)) in cells.iter().enumerate() {
            let (cx, cy) = (10 + 50 * k + 7 * (i % 6), 10 + 7 * (i / 6));
            for y in cy..cy + 7 {
                for x in cx..cx + 7 {
                    grey[y * w + x] = if (x + y) % 2 == 0 { a } else { b };
                }
            }
        }
    }
    (w, h, grey)
}

/// The flat tags' corners: their cells' outer edges (a cell centre on a
/// pixel centre).
fn flat_corners() -> Vec<[(f64, f64); 4]> {
    (0..flat_tags().len())
        .map(|k| {
            let (x0, y0) = (9.5 + 50.0 * k as f64, 9.5);
            [
                (x0, y0),
                (x0 + 42.0, y0),
                (x0 + 42.0, y0 + 42.0),
                (x0, y0 + 42.0),
            ]
        })
        .collect()
}

/// The levels of an `n` x `n` grid (`size` payload cells in a one-cell
/// border): payload bits of `mask` at `one`, the rest at `zero`.
fn grid_levels(mask: u64, size: usize, one: u8, zero: u8) -> Vec<u8> {
    let n = size + 2;
    (0..n * n)
        .map(|i| {
            let (x, y) = (i % n, i / n);
            let payload = (1..=size).contains(&x) && (1..=size).contains(&y);
            if payload && mask >> ((y - 1) * size + x - 1) & 1 == 1 {
                one
            } else {
                zero
            }
        })
        .collect()
}

/// Paints `levels` as axis-aligned `cell` px cells from `(x0, y0)`,
/// clipped to the frame.
fn paint_cells(
    grey: &mut [u8],
    w: usize,
    h: usize,
    x0: usize,
    y0: usize,
    cell: usize,
    levels: &[u8],
) {
    let n = levels.len().isqrt();
    for (i, &level) in levels.iter().enumerate() {
        let (cx, cy) = (x0 + cell * (i % n), y0 + cell * (i / n));
        for y in cy..(cy + cell).min(h) {
            for x in cx..(cx + cell).min(w) {
                grey[y * w + x] = level;
            }
        }
    }
}

/// The cell centres of an `n` x `n` grid on the quad `q` (row major): the
/// bilinear placement, or through the homography.
fn cell_centres(q: [(f64, f64); 4], n: usize, perspective: bool) -> Vec<(f64, f64)> {
    let m = square_to_quad(q);
    (0..n * n)
        .map(|i| {
            let u = ((i % n) as f64 + 0.5) / n as f64;
            let v = ((i / n) as f64 + 0.5) / n as f64;
            if perspective {
                let z = m[6] * u + m[7] * v + m[8];
                (
                    (m[0] * u + m[1] * v + m[2]) / z,
                    (m[3] * u + m[4] * v + m[5]) / z,
                )
            } else {
                let top = (
                    q[0].0 + (q[1].0 - q[0].0) * u,
                    q[0].1 + (q[1].1 - q[0].1) * u,
                );
                let bottom = (
                    q[3].0 + (q[2].0 - q[3].0) * u,
                    q[3].1 + (q[2].1 - q[3].1) * u,
                );
                (
                    top.0 + (bottom.0 - top.0) * v,
                    top.1 + (bottom.1 - top.1) * v,
                )
            }
        })
        .collect()
}

/// Paints the `(2 r + 1)`-pixel square around each rounded centre with its
/// level (the samplers' 3 x 3 means then read the level even a pixel off).
fn paint_centres(grey: &mut [u8], w: usize, centres: &[(f64, f64)], levels: &[u8], r: i64) {
    for (&(x, y), &level) in centres.iter().zip(levels) {
        let (x, y) = (x.round() as i64, y.round() as i64);
        for py in y - r..=y + r {
            for px in x - r..=x + r {
                grey[py as usize * w + px as usize] = level;
            }
        }
    }
}

/// `mask` with its lowest `bits` bits of `among` flipped.
fn flip_lowest(mask: u64, among: u64, bits: u32) -> u64 {
    let (mut out, mut rest) = (mask, among);
    for _ in 0..bits {
        out ^= rest.isolate_lowest_one();
        rest &= rest - 1;
    }
    out
}

/// The gate scene's quads: the flat 4x4 tags (7 px cells), the masked 6x6
/// tie, the collinear-corner tag, the small-pitch tag and the 36h11 tag.
const GATE_QUADS: [[(f64, f64); 4]; 7] = [
    [(1.0, 4.0), (43.0, 4.0), (43.0, 46.0), (1.0, 46.0)],
    [(52.0, 4.0), (94.0, 4.0), (94.0, 46.0), (52.0, 46.0)],
    [(102.0, 4.0), (144.0, 4.0), (144.0, 46.0), (102.0, 46.0)],
    [(166.0, 4.0), (222.0, 4.0), (222.0, 60.0), (166.0, 60.0)],
    [(101.0, 65.0), (47.0, 119.0), (17.0, 149.0), (9.0, 69.0)],
    [(116.0, 80.0), (137.0, 80.0), (137.0, 101.0), (116.0, 101.0)],
    [(148.0, 70.0), (204.0, 70.0), (204.0, 126.0), (148.0, 126.0)],
];

/// The gates' validation: a 210 px frame makes a 42 px square's perimeter
/// exactly the 800 per mille limit; one bright cell of a 4x4 tag's 20
/// border cells is exactly the 5 % limit.
const GATES: MarkerValidationConfig = MarkerValidationConfig {
    min_perimeter_permille: 800,
    error_correction_percent: 100,
    max_border_error_percent: 5,
    min_contrast: 100,
    ..MarkerValidationConfig::DEFAULT
};

/// Tags on the validation gates' limits (decoded by the [`GATES`]
/// decoders, a 4x4_50 and a 6x6_50 one, and the defaults), 210 x 160:
/// - 4x4 code 0 against the left edge (a border candidate) with one bright
///   border cell: the border ring and border error gates at the limit;
/// - code 0 with ones 100 above the rest: the contrast gate at the limit;
/// - code 0 with one bright border cell and another exactly at the
///   midpoint of the class means (202 ones, 20 rest, 204, 116);
/// - 6x6_50 code 0 with its two right columns off the frame (a quarter of
///   the cells), its known bits read halfway to code 5 (rotation 1): a
///   masked tie at the corrections' limit;
/// - code 0 on a quad whose first three corners are collinear;
/// - code 0 at a 3.5 px cell pitch whose 3 x 3 means are a 4-level
///   contrast and whose centre pixels a 200 one: the validation's point
///   retry;
/// - 36h11 code 0 with ones at 128 and zeros at 127: only the best-hamming
///   sweep's closing 128 threshold reads it.
fn gate_image() -> (usize, usize, Vec<u8>) {
    let (w, h) = (210, 160);
    let mut grey = vec![120u8; w * h];
    let code = |kind, id, rotation| code_mask(kind, id, rotation).expect("code");
    let four = code(K::Aruco4x4_50, 0, 0);
    let mut edge = grid_levels(four, 4, 204, 20);
    edge[2] = 204;
    paint_cells(&mut grey, w, h, 1, 4, 7, &edge);
    paint_cells(&mut grey, w, h, 52, 4, 7, &grid_levels(four, 4, 140, 40));
    let mut midpoint = grid_levels(four, 4, 202, 20);
    midpoint[2] = 204;
    midpoint[3] = 116;
    paint_cells(&mut grey, w, h, 102, 4, 7, &midpoint);
    let (a, b) = (code(K::Aruco6x6_50, 0, 0), code(K::Aruco6x6_50, 5, 1));
    let known = (0..6).fold(0u64, |m, y| m | 0b1_1111 << (6 * y));
    let tie = flip_lowest(a, (a ^ b) & known, 6);
    paint_cells(&mut grey, w, h, 166, 4, 7, &grid_levels(tie, 6, 204, 20));
    let collinear = cell_centres(GATE_QUADS[4], 6, false);
    paint_centres(&mut grey, w, &collinear, &grid_levels(four, 4, 204, 20), 2);
    for (&(x, y), level) in cell_centres(GATE_QUADS[5], 6, false)
        .iter()
        .zip(grid_levels(four, 4, 1, 0))
    {
        let (x, y) = (x.round() as usize, y.round() as usize);
        let (centre, ring) = if level == 1 { (220, 40) } else { (20, 60) };
        for py in y - 1..=y + 1 {
            for px in x - 1..=x + 1 {
                grey[py * w + px] = ring;
            }
        }
        grey[y * w + x] = centre;
    }
    let april = code(K::AprilTag36h11, 0, 0);
    let mut levels = grid_levels(april, 6, 128, 127);
    let n = 8;
    for (i, level) in levels.iter_mut().enumerate() {
        let (x, y) = (i % n, i / n);
        if x == 0 || y == 0 || x == n - 1 || y == n - 1 {
            *level = 20;
        }
    }
    paint_cells(&mut grey, w, h, 148, 70, 7, &levels);
    (w, h, grey)
}

/// The cross placement scene's quads: one steep quad, three times.
const CROSS_QUADS: [[(f64, f64); 4]; 3] = [
    [(58.0, 10.0), (182.0, 10.0), (205.0, 163.0), (35.0, 163.0)],
    [(288.0, 10.0), (412.0, 10.0), (435.0, 163.0), (265.0, 163.0)],
    [(518.0, 10.0), (642.0, 10.0), (665.0, 163.0), (495.0, 163.0)],
];

/// Steep 6x6_50 quads whose bilinear and projective cell centres lie 7 px
/// or more apart, each placement painted with its own read, 460 x 175:
/// - code 0 six bits off in the bilinear placement, code 1 in the
///   projective one: the cross read at its reach (the validation's 3 bits
///   plus 3);
/// - code 0 three bits off against code 1 two bits off: the cross read's
///   margin of two bits;
/// - code 0 six bits off against code 1 two bits off: a cross read that
///   rejects the quad (two bits past half the validation's 3).
fn cross_image() -> (usize, usize, Vec<u8>) {
    let (w, h) = (690, 175);
    let mut grey = vec![120u8; w * h];
    let code = |id| code_mask(K::Aruco6x6_50, id, 0).expect("code");
    let (a, b) = (code(0), code(1));
    for (q, (first, second)) in CROSS_QUADS.iter().zip([
        (flip_lowest(a, u64::MAX, 6), b),
        (flip_lowest(a, u64::MAX, 3), flip_lowest(b, u64::MAX, 2)),
        (flip_lowest(a, u64::MAX, 6), flip_lowest(b, u64::MAX, 2)),
    ]) {
        paint_centres(
            &mut grey,
            w,
            &cell_centres(*q, 8, false),
            &grid_levels(first, 6, 210, 20),
            2,
        );
        paint_centres(
            &mut grey,
            w,
            &cell_centres(*q, 8, true),
            &grid_levels(second, 6, 210, 20),
            2,
        );
    }
    (w, h, grey)
}

/// The stage scene's quads: a 17 px square (a 2.83 px cell pitch) and a
/// steep quad whose two placements' 3 x 3 windows are apart.
const STAGE_QUADS: [[(f64, f64); 4]; 2] = [
    [(10.0, 10.0), (27.0, 10.0), (27.0, 27.0), (10.0, 27.0)],
    [(60.0, 10.0), (82.0, 10.0), (94.0, 62.0), (64.0, 62.0)],
];

/// The decoder's cell centres of an `n` x `n` grid on `q` (row major), in
/// its f32 steps: the bilinear placement, or the perspective one (the
/// plane projection's corner weights shrunk towards 1 by `d^2 / (d^2 + 1)`).
fn decoder_centres(q: [(f64, f64); 4], n: usize, perspective: bool) -> Vec<(f64, f64)> {
    let c = q.map(|(x, y)| (x as f32, y as f32));
    let lerp = |a: f32, b: f32, t: f32| a.mul_add(1.0 - t, b * t);
    let weights = perspective.then(|| {
        let (p00, p10, p11, p01) = (c[0], c[1], c[2], c[3]);
        let (ax, ay) = (p10.0 - p11.0, p10.1 - p11.1);
        let (bx, by) = (p01.0 - p11.0, p01.1 - p11.1);
        let (cx, cy) = (p00.0 - p11.0, p00.1 - p11.1);
        let det = ax.mul_add(by, -bx * ay);
        let w1 = cx.mul_add(by, -bx * cy) / det;
        let w3 = ax.mul_add(cy, -cx * ay) / det;
        let w2 = w1 + w3 - 1.0;
        let sum = 1.0 + w1 + w2 + w3;
        let dx = (p00.0 + w1 * p10.0 + w2 * p11.0 + w3 * p01.0) / sum
            - 0.25 * (p00.0 + p10.0 + p11.0 + p01.0);
        let dy = (p00.1 + w1 * p10.1 + w2 * p11.1 + w3 * p01.1) / sum
            - 0.25 * (p00.1 + p10.1 + p11.1 + p01.1);
        let d2 = dx.mul_add(dx, dy * dy);
        let k = d2 / 1.0f32.mul_add(1.0, d2);
        [w1, w2, w3].map(|w| k.mul_add(w - 1.0, 1.0))
    });
    (0..n * n)
        .map(|i| {
            let u = ((i % n) as f32 + 0.5) / n as f32;
            let v = ((i / n) as f32 + 0.5) / n as f32;
            let (x, y) = match weights {
                Some([w1, w2, w3]) => {
                    let (k00, k10) = ((1.0 - u) * (1.0 - v), u * (1.0 - v) * w1);
                    let (k11, k01) = (u * v * w2, (1.0 - u) * v * w3);
                    let inv = 1.0 / (k00 + k10 + k11 + k01);
                    (
                        (k00 * c[0].0 + k10 * c[1].0 + k11 * c[2].0 + k01 * c[3].0) * inv,
                        (k00 * c[0].1 + k10 * c[1].1 + k11 * c[2].1 + k01 * c[3].1) * inv,
                    )
                }
                None => {
                    let top = (lerp(c[0].0, c[1].0, u), lerp(c[0].1, c[1].1, u));
                    let bottom = (lerp(c[3].0, c[2].0, u), lerp(c[3].1, c[2].1, u));
                    (lerp(top.0, bottom.0, v), lerp(top.1, bottom.1, v))
                }
            };
            (f64::from(x), f64::from(y))
        })
        .collect()
}

/// Paints each cell's 3 x 3 window around its rounded centre: `ring` on
/// the eight outer pixels, `centre` in the middle.
fn paint_windows(grey: &mut [u8], w: usize, centres: &[(f64, f64)], ring: &[u8], centre: &[u8]) {
    for ((&(x, y), &r), &c) in centres.iter().zip(ring).zip(centre) {
        let (x, y) = (x.round() as usize, y.round() as usize);
        for py in y - 1..=y + 1 {
            for px in x - 1..=x + 1 {
                grey[py * w + px] = r;
            }
        }
        grey[y * w + x] = c;
    }
}

/// Reads that only the decode's stage order tells apart (the 4x4_50 Otsu
/// decoders with validation), 110 x 75:
/// - code 0 on the square, its centre pixels 35 / 20 and its 3 x 3 means
///   231 / 2 except two one cells at 105, which the first placement's Otsu
///   level reads dark and the class midpoint bright: the perspective
///   placement reads points (a pitch under 3), whose grid validation keeps
///   rather than the 3 x 3 means;
/// - on the steep quad, the bilinear placement's means read code 0 two bits
///   off (away from code 1) and its point reads (the four bilinear taps)
///   code 1, the projective placement's means and point reads code 1 at a
///   32 / 20 contrast: the cross read replaces the decode with code 1, which
///   then fails validation on the projective reads (its points included)
///   and would pass on the bilinear placement's point reads.
fn stage_image() -> (usize, usize, Vec<u8>) {
    let (w, h) = (110, 75);
    let mut grey = vec![120u8; w * h];
    let code = |id| code_mask(K::Aruco4x4_50, id, 0).expect("code");
    let (a, b) = (code(0), code(1));
    let ones = grid_levels(a, 4, 1, 0);
    let mut low = 2;
    let ring: Vec<u8> = ones
        .iter()
        .map(|&one| match one {
            0 => 0,
            _ if low > 0 => {
                low -= 1;
                114
            }
            _ => 255,
        })
        .collect();
    let centre = grid_levels(a, 4, 35, 20);
    paint_windows(
        &mut grey,
        w,
        &cell_centres(STAGE_QUADS[0], 6, false),
        &ring,
        &centre,
    );
    let near = flip_lowest(a, !(a ^ b) & 0xffff, 2);
    let q = STAGE_QUADS[1];
    let flat = grid_levels(b, 4, 32, 20);
    paint_windows(&mut grey, w, &decoder_centres(q, 6, true), &flat, &flat);
    let ring = grid_levels(near, 4, 255, 20);
    let taps: Vec<u8> = grid_levels(b, 4, 1, 0)
        .iter()
        .zip(&grid_levels(near, 4, 1, 0))
        .map(|(&one, &near_one)| match (one, near_one) {
            (0, _) => 20,
            (_, 0) => 120,
            _ => 220,
        })
        .collect();
    let centres = decoder_centres(q, 6, false);
    paint_windows(&mut grey, w, &centres, &ring, &ring);
    // The bilinear point read's four taps carry code 1.
    for (&(x, y), &level) in centres.iter().zip(&taps) {
        let (x, y) = (x.floor() as usize, y.floor() as usize);
        for (px, py) in [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)] {
            grey[py * w + px] = level;
        }
    }
    (w, h, grey)
}

fn read_pgm(bytes: &[u8]) -> (usize, usize, Vec<u8>) {
    let mut tokens = Vec::new();
    let mut at = 0;
    while tokens.len() < 4 {
        while bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        let start = at;
        while !bytes[at].is_ascii_whitespace() {
            at += 1;
        }
        tokens.push(
            std::str::from_utf8(&bytes[start..at])
                .expect("header")
                .to_owned(),
        );
    }
    let (w, h): (usize, usize) = (tokens[1].parse().expect("w"), tokens[2].parse().expect("h"));
    let data = bytes[at + 1..at + 1 + w * h].to_vec();
    (w, h, data)
}

const WALL: &[u8] = include_bytes!("../../../../testing/apriltag16h5_wall/wall.pgm");
const STEEP: &[u8] = include_bytes!("../../../../testing/apriltag36h11_steep/close_steep_id16.pgm");
const WEBCAM: &[u8] = include_bytes!("../../../../testing/aruco16h5_webcam_cases/c1.pgm");
const POSITIVE: &[u8] = include_bytes!("../../../../testing/fastedge_36h11/pos_f569_id16_160.pgm");
const NEGATIVE: &[u8] =
    include_bytes!("../../../../testing/aruco_negatives/ov9782-monitor-ui-negative.pgm");

pub(super) fn aruco_inputs() -> Vec<Input> {
    let mut out: Vec<Input> = scenes()
        .into_iter()
        .map(|(name, w, h, tags, blur)| {
            let mut grey = render(w, h, &tags, blur);
            // Levels stretched past the byte range: a clipped white quiet
            // zone and black border (the refiner's clipping correction).
            if name.starts_with("clipped") {
                for v in &mut grey {
                    *v = ((f64::from(*v) - 35.0) * 255.0 / 180.0)
                        .round()
                        .clamp(0.0, 255.0) as u8;
                }
            }
            Input::grey(name, w, h, grey)
        })
        .collect();
    let (w, h, grey) = flat_image();
    out.push(Input::grey("flat levels 210x62".into(), w, h, grey));
    let (w, h, grey) = gate_image();
    out.push(Input::grey("gates 210x160".into(), w, h, grey));
    let (w, h, grey) = cross_image();
    out.push(Input::grey("cross reads 690x175".into(), w, h, grey));
    let (w, h, grey) = stage_image();
    out.push(Input::grey("stage reads 110x75".into(), w, h, grey));
    let (w, h, grey) = clip_probe_image();
    out.push(Input::grey("clip probes 400x200".into(), w, h, grey));
    let (w, h, grey) = acute_image();
    out.push(Input::grey("acute 180x56".into(), w, h, grey));
    for (name, bytes) in [
        ("wall 16h5", WALL),
        ("steep 36h11", STEEP),
        ("webcam 16h5", WEBCAM),
        ("positive 36h11", POSITIVE),
        ("screen negative", NEGATIVE),
    ] {
        let (w, h, grey) = read_pgm(bytes);
        out.push(Input::grey(format!("{name} {w}x{h}"), w, h, grey));
    }
    out.push(Input::grey(
        "blank 64x48".into(),
        64,
        48,
        vec![128; 64 * 48],
    ));
    let mut seed = 0x51ed_270b_a3c4_9f17u64;
    let noise = (0..64 * 48)
        .map(|_| (xorshift(&mut seed) >> 24) as u8)
        .collect();
    out.push(Input::grey("noise 64x48".into(), 64, 48, noise));
    for (w, h) in [(1, 1), (3, 1), (1, 5)] {
        let grey = (0..w * h).map(|i| (i * 97 % 256) as u8).collect();
        out.push(Input::grey(format!("thin {w}x{h}"), w, h, grey));
    }
    out
}

// ------------------------------------------------------------ quads

fn point(p: (f64, f64)) -> PointF {
    PointF {
        x: p.0 as f32,
        y: p.1 as f32,
    }
}

/// The sub-pixel quads of `input`: its tags' corners and their variants,
/// the finder's refined candidates on real crops, random quads.
fn subpixel_quads(input: &Input) -> Vec<RefinedQuad> {
    let mut out = Vec::new();
    let mut seed = 0x9e37_79b9_7f4a_7c15u64 ^ (input.width as u64) << 16 ^ input.height as u64;
    let mut unit = move || (xorshift(&mut seed) % 100_000) as f64 / 100_000.0;
    if input.name.starts_with("clip probes") {
        return clip_probe_quads();
    }
    let corners: Option<Vec<[(f64, f64); 4]>> = if input.name.starts_with("acute") {
        Some(vec![ACUTE_QUAD])
    } else if input.name.starts_with("flat levels") {
        Some(flat_corners())
    } else if input.name.starts_with("gates") {
        Some(GATE_QUADS.to_vec())
    } else if input.name.starts_with("cross reads") {
        Some(CROSS_QUADS.to_vec())
    } else if input.name.starts_with("stage reads") {
        Some(STAGE_QUADS.to_vec())
    } else {
        scenes()
            .into_iter()
            .find(|s| s.0 == input.name)
            .map(|(.., tags, _)| tags.iter().map(|t| t.corners).collect())
    };
    if let Some(corners) = corners {
        for t in &corners {
            let c = t.map(point);
            out.push(RefinedQuad {
                corners: c,
                refined: true,
            });
            // Off by a pixel or two at one corner: the weak-decode retry.
            let mut nudged = c;
            nudged[1].x += 1.75;
            nudged[2].y -= 1.25;
            out.push(RefinedQuad {
                corners: nudged,
                refined: false,
            });
            let centre = c
                .iter()
                .fold((0.0f32, 0.0f32), |a, p| (a.0 + p.x / 4.0, a.1 + p.y / 4.0));
            let shrunk = c.map(|p| PointF {
                x: p.x + (centre.0 - p.x) * 0.06,
                y: p.y + (centre.1 - p.y) * 0.06,
            });
            out.push(RefinedQuad {
                corners: shrunk,
                refined: false,
            });
            out.push(RefinedQuad {
                corners: [c[0], c[3], c[2], c[1]],
                refined: true,
            });
            out.push(RefinedQuad {
                corners: [c[2], c[3], c[0], c[1]],
                refined: true,
            });
        }
    } else if input.width >= 64 && input.height >= 64 {
        let frame = tight_frame(&input.grey, input.width, input.height);
        let mut quads = ArucoQuads::default();
        let (w, h) = (input.width as u32, input.height as u32);
        TrackWindowSearch::new(
            eidos_aruco::ArucoMaskPrepConfig::default(),
            eidos_aruco::ArucoMaskPrepConfig::default(),
            eidos_aruco::CandidateQuadFinderConfig::default(),
            16,
        )
        .apply_windows_mask_into(
            &frame,
            &[TrackRoi {
                x0: 0.0,
                y0: 0.0,
                x1: w as f32,
                y1: h as f32,
                track: 0,
            }],
            (w, h),
            true,
            &mut quads,
        )
        .expect("candidates");
        quads.items.truncate(48);
        let mut refined = RefinedCorners::default();
        CornerRefiner::default()
            .apply_quads_into(
                CornerRefineQuadsArgs {
                    frame: &frame,
                    quads: &quads,
                },
                &mut refined,
            )
            .expect("refine");
        out.extend(refined.items);
    }
    // Random quads, some past the frame, a degenerate and a bow tie.
    let (w, h) = (input.width as f64, input.height as f64);
    for k in 0..10 {
        let reach = if k < 7 { 1.0 } else { 1.4 };
        let corners = [0; 4].map(|_| {
            point((
                (unit() * reach - (reach - 1.0) / 2.0) * w,
                (unit() * reach - (reach - 1.0) / 2.0) * h,
            ))
        });
        // On frames a few pixels across, a non-convex random quad can send
        // the perspective sampler's centres to i32::MIN, whose neighbour
        // overflows on the CPU (a debug-build panic): such quads are kept
        // to the larger frames.
        let small = input.width < 8 || input.height < 8;
        if small && !(convex(corners) && convex(corners.map(round))) {
            continue;
        }
        out.push(RefinedQuad {
            corners,
            refined: k % 2 == 0,
        });
    }
    let p = |x: f64, y: f64| point((x * w, y * h));
    out.push(RefinedQuad {
        corners: [p(0.1, 0.1), p(0.5, 0.5), p(0.9, 0.9), p(0.3, 0.3)],
        refined: false,
    });
    out.push(RefinedQuad {
        corners: [p(0.1, 0.1), p(0.9, 0.9), p(0.9, 0.1), p(0.1, 0.9)],
        refined: false,
    });
    out
}

fn round(p: PointF) -> PointF {
    PointF {
        x: p.x.round(),
        y: p.y.round(),
    }
}

/// Whether the four corners turn the same strict way at every corner.
fn convex(c: [PointF; 4]) -> bool {
    let turns = [0, 1, 2, 3].map(|k| {
        let (a, b, d) = (c[k], c[(k + 1) % 4], c[(k + 2) % 4]);
        (f64::from(b.x) - f64::from(a.x)) * (f64::from(d.y) - f64::from(b.y))
            - (f64::from(b.y) - f64::from(a.y)) * (f64::from(d.x) - f64::from(b.x))
    });
    turns.iter().all(|&t| t > 0.0) || turns.iter().all(|&t| t < 0.0)
}

fn integer_quads(quads: &[RefinedQuad]) -> Vec<ArucoQuad> {
    quads
        .iter()
        .map(|q| ArucoQuad {
            corners: q.corners.map(|p| PointI {
                x: p.x.round() as i32,
                y: p.y.round() as i32,
            }),
        })
        .collect()
}

// ------------------------------------------------------------ decoders

fn policy(
    mode: BitGridSampleMode,
    threshold: u8,
    validation: bool,
    refine_weak: bool,
    dark: bool,
) -> QuadDecodePolicy {
    QuadDecodePolicy {
        sample_mode: mode,
        threshold,
        validation: validation.then_some(MarkerValidationConfig::DEFAULT),
        refine_weak,
        require_dark_border: dark,
    }
}

/// The decoders every input runs: the adaptive default and its variants on
/// several dictionaries, every sample mode on 4x4_50, other correction
/// limits and a two-cell border.
fn decoders() -> Vec<QuadDetectionDecoder> {
    use BitGridSampleMode as M;
    let mut out = Vec::new();
    for kind in [
        K::Aruco4x4_50,
        K::AprilTag16h5,
        K::AprilTag36h11,
        K::Aruco6x6_250,
        K::Aruco5x5_100,
        K::Aruco7x7_100,
        K::Aruco5x5_50,
        K::Aruco6x6_50,
    ] {
        let d = dictionary(kind);
        out.push(QuadDetectionDecoder::new(d, d.max_correction_bits));
        out.push(QuadDetectionDecoder::new_with_policy(
            d,
            d.max_correction_bits,
            policy(M::Mean3x3Otsu, 128, false, true, false),
        ));
    }
    let d = dictionary(K::Aruco4x4_50);
    for (mode, threshold, validation) in [
        (M::Point, 128, false),
        (M::Cross5Mean, 100, true),
        (M::Mean3x3, 128, false),
        (M::Mean3x3Otsu, 90, true),
        (M::Mean3x3BorderAdaptive, 128, false),
        (M::Mean3x3BorderSweep3, 128, true),
        (M::Mean3x3MinMax, 128, false),
        (M::Mean3x3ThresholdSweep5, 128, false),
        (M::Mean3x3ThresholdSweep7, 128, true),
        (M::Mean3x3BestHamming, 128, false),
        (M::Mean3x3BestHammingPerspective, 128, false),
    ] {
        out.push(QuadDetectionDecoder::new_with_policy(
            d,
            d.max_correction_bits,
            policy(mode, threshold, validation, false, true),
        ));
    }
    // The exact and one-bit 4x4 sweeps, and a correcting 36h11 sweep.
    for bits in [0, 1] {
        out.push(QuadDetectionDecoder::new_with_policy(
            d,
            bits,
            policy(M::Mean3x3BestHamming, 128, false, false, false),
        ));
    }
    let april = dictionary(K::AprilTag36h11);
    for mode in [M::Mean3x3BestHammingPerspective, M::Mean3x3ThresholdSweep5] {
        out.push(QuadDetectionDecoder::new_with_policy(
            april,
            april.max_correction_bits,
            policy(mode, 128, true, false, false),
        ));
    }
    out.push(QuadDetectionDecoder::new_with_policy(
        dictionary(K::AprilTag16h5),
        0,
        policy(M::Mean3x3BestHamming, 128, false, false, false),
    ));
    // Past the dictionaries' own limits, where their codes' halfway reads
    // tie: the linear scans (5x5_50, 6x6_50) and a correction index
    // (5x5_100).
    for (kind, bits) in [
        (K::Aruco5x5_50, 4),
        (K::Aruco6x6_50, 7),
        (K::Aruco5x5_100, 4),
    ] {
        out.push(QuadDetectionDecoder::new_with_policy(
            dictionary(kind),
            bits,
            policy(M::Mean3x3Otsu, 128, false, false, false),
        ));
    }
    // The gates at their limits (the gates scene), a 4x4_50 decoder past
    // its limit with the default validation (the stage reads) and a 6x6_50
    // decoder with 3 of its 6 corrections allowed (the cross reads).
    for (kind, bits, validation) in [
        (K::Aruco4x4_50, 1, GATES),
        (K::Aruco4x4_50, 3, MarkerValidationConfig::DEFAULT),
        (K::Aruco6x6_50, 6, GATES),
        (
            K::Aruco6x6_50,
            6,
            MarkerValidationConfig {
                error_correction_percent: 50,
                ..MarkerValidationConfig::DEFAULT
            },
        ),
    ] {
        out.push(QuadDetectionDecoder::new_with_policy(
            dictionary(kind),
            bits,
            QuadDecodePolicy {
                validation: Some(validation),
                ..policy(M::Mean3x3Otsu, 128, false, false, false)
            },
        ));
    }
    // A two-cell border (an 8x8 grid), with validation.
    out.push(
        QuadDetectionDecoder::new_with_config(
            d,
            QuadDetectionDecoderConfig {
                max_correction_bits: d.max_correction_bits,
                sampler: BitGridSamplerConfig {
                    marker_size: 4,
                    threshold: 128,
                    border_bits: 2,
                    sample_mode: M::Mean3x3Otsu,
                },
            },
        )
        .with_validation(Some(MarkerValidationConfig::DEFAULT))
        .with_dark_border_required(true),
    );
    out
}

// ------------------------------------------------------------ outputs

fn push_decode(
    out: &mut Vec<u8>,
    detections: &[eidos_aruco::ArucoDetection2d],
    corners: &[RefinedQuad],
    report: eidos_aruco::DecodeQuadsReport,
) {
    for v in [
        report.input_count,
        report.decoded_count,
        report.rejected_count,
        report.sampler_out_of_bounds_count,
        report.correction_reject_count,
        report.empty_dictionary_reject_count,
        report.wrong_size_reject_count,
        report.validation_reject_count,
        report.weak_refine_count,
        report.weak_refine_improved_count,
        report.border_reject_count,
    ] {
        out.extend((v as u32).to_le_bytes());
    }
    out.extend((detections.len() as u32).to_le_bytes());
    for d in detections {
        out.extend(d.id.to_le_bytes());
        out.push(d.rotation);
        out.push(d.hamming_distance);
        for c in &d.quad.corners {
            out.extend(c.x.to_le_bytes());
            out.extend(c.y.to_le_bytes());
        }
    }
    out.extend((corners.len() as u32).to_le_bytes());
    for q in corners {
        out.push(u8::from(q.refined));
        for c in &q.corners {
            out.extend(c.x.to_bits().to_le_bytes());
            out.extend(c.y.to_bits().to_le_bytes());
        }
    }
}

pub(super) fn aruco_cpu(input: &Input) -> Output {
    let frame = tight_frame(&input.grey, input.width, input.height);
    let subpixel = RefinedCorners {
        items: subpixel_quads(input),
    };
    let integer = ArucoQuads {
        items: integer_quads(&subpixel.items),
    };
    let mut out = Vec::new();
    let mut detections = ArucoDetections::default();
    let mut corners = RefinedCorners::default();
    for mut decoder in decoders() {
        decoder
            .apply_into(
                DecodeQuadsArgs {
                    frame: &frame,
                    quads: &integer,
                },
                &mut detections,
            )
            .expect("decode");
        push_decode(&mut out, &detections.items, &[], decoder.last_report());
        decoder
            .apply_subpixel_into(
                DecodeSubpixelQuadsArgs {
                    frame: &frame,
                    quads: &subpixel,
                },
                &mut detections,
                &mut corners,
            )
            .expect("decode");
        push_decode(
            &mut out,
            &detections.items,
            &corners.items,
            decoder.last_report(),
        );
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn aruco_gpu(device: &Device, input: &Input) -> Output {
    use eidos_daedalus::gpu::GpuDecodeQuads;
    with_kernel(device, |kernel| {
        let subpixel = subpixel_quads(input);
        let integer = integer_quads(&subpixel);
        let mut out = Vec::new();
        for decoder in decoders() {
            for quads in [
                GpuDecodeQuads::Integer(&integer),
                GpuDecodeQuads::Subpixel(&subpixel),
            ] {
                let d = kernel
                    .decode(
                        device,
                        &decoder,
                        &input.grey,
                        input.width,
                        input.height,
                        quads,
                    )
                    .expect("decode");
                push_decode(&mut out, &d.detections, &d.corners, d.report);
            }
        }
        Output::Bytes(out)
    })
}

// ------------------------------------------------------------ libm probe

/// The probe's pairs: the fit angles' arguments (sums of products of pixel
/// offsets), tiny and huge ratios, zeros of both signs, near-equal values,
/// and the sine arguments the line fit passes (at most pi / 2) and up to 4.
fn libm_pairs() -> Vec<(f32, f32, f32)> {
    let mut seed = 0x3c6e_f372_fe94_f82bu64;
    let mut out = Vec::new();
    for k in 0..20_000u32 {
        let a = xorshift(&mut seed);
        let b = xorshift(&mut seed);
        let bits = |v: u64, e: u32| {
            f32::from_bits(((v as u32) & 0x807f_ffff) | ((e + (v >> 40) as u32 % 60) << 23))
        };
        let pair = match k % 5 {
            0 => (bits(a, 100), bits(b, 100)),
            1 => (bits(a, 70), bits(b, 140)),
            2 => {
                let x = bits(a, 110);
                (x, f32::from_bits(x.to_bits() ^ (b as u32 & 0xff)))
            }
            3 => (
                (a % 8001) as f32 * 0.25 - 1000.0,
                (b % 8001) as f32 * 0.25 - 1000.0,
            ),
            _ => {
                let x = (a % 1_000_001) as f32 / 1_000_000.0 * 8.0 - 4.0;
                (x, (b % 1001) as f32 - 500.0)
            }
        };
        let c = xorshift(&mut seed);
        let s = if k % 2 == 0 {
            (c % 8_000_001) as f32 / 1_000_000.0 - 4.0
        } else {
            bits(c, 68).clamp(-1.5707964, 1.5707964)
        };
        out.push((pair.0, pair.1, s));
    }
    out.extend(
        [
            (0.0, 0.0),
            (-0.0, 0.0),
            (0.0, -0.0),
            (-0.0, -0.0),
            (1.0, 0.0),
            (0.0, -1.0),
            (-0.0, -1.0),
            (2.8319609e-9, -5.8787236e-6),
            (1.5707964, 1.0),
            (-1.5707964, 1.0),
            (0.022677496, 3.0),
            (1e-30, -1.0),
            (3e38, 1e-38),
        ]
        .map(|(x, y): (f32, f32)| (x, y, x.clamp(-4.0, 4.0))),
    );
    // Subnormal angles whose quotients sit on and beside half units of
    // the last place.
    for bits in [1u32, 3, 5, 7, 0x2b, 0x1001, 0x7f_fffd, 0x7f_ffff] {
        for y in [2.0f32, -2.0, 4.0, 1.5, 3.0, 1.0] {
            let x = f32::from_bits(bits);
            out.push((x, y, y));
            out.push((-x, y, -y));
        }
    }
    out
}

pub(super) fn libm_inputs() -> Vec<Input> {
    vec![Input::grey("libm pairs".into(), 1, 1, vec![0])]
}

fn push_libm(out: &mut Vec<u8>, values: [f32; 4]) {
    for v in values {
        out.extend(v.to_bits().to_le_bytes());
    }
}

pub(super) fn libm_cpu(_: &Input) -> Output {
    let mut out = Vec::new();
    for (x, y, s) in libm_pairs() {
        push_libm(&mut out, [x.atan2(y), x.hypot(y), s.sin(), s.cos()]);
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn libm_gpu(device: &Device, _: &Input) -> Output {
    with_kernel(device, |kernel| {
        let mut out = Vec::new();
        for values in kernel.libm(device, &libm_pairs()).expect("libm") {
            push_libm(&mut out, values);
        }
        Output::Bytes(out)
    })
}

/// `f` with this thread's decode kernel, built once (its shader is large,
/// and a driver compiles it slowly).
#[cfg(feature = "gpu")]
fn with_kernel(
    device: &Device,
    f: impl FnOnce(&mut eidos_daedalus::gpu::GpuArucoDecode) -> Output,
) -> Output {
    use std::cell::RefCell;
    thread_local! {
        static KERNEL: core::mem::ManuallyDrop<RefCell<Option<eidos_daedalus::gpu::GpuArucoDecode>>> =
            const { core::mem::ManuallyDrop::new(RefCell::new(None)) };
    }
    KERNEL.with(|slot| {
        let mut slot = slot.borrow_mut();
        f(slot.get_or_insert_with(|| {
            eidos_daedalus::gpu::GpuArucoDecode::new(device).expect("the decode kernel")
        }))
    })
}

// ------------------------------------------------------------ corner retry

/// The retry probe's frame, 160 x 110: a dark square whose right side
/// sits at the widest radius from x = 0 (a profile starting inside the
/// interior margin), one 7 px across (a side under the 8 px floor), one
/// ringed by a 2 px linear ramp (gradient plateaus of three samples) and
/// one 40 px across that a quad turned by 0.35 rad around it frames (its
/// corners about 2.5 radii off).
fn retry_probe_image() -> (usize, usize, Vec<u8>) {
    let (w, h) = (160, 110);
    let mut grey = vec![220u8; w * h];
    for (x0, x1, y0, y1, level) in [
        (4, 16, 6, 38, 30),
        (50, 57, 6, 13, 30),
        (69, 102, 9, 42, 130),
        (70, 101, 10, 41, 40),
        (20, 60, 50, 90, 30),
    ] {
        for y in y0..y1 {
            for x in x0..x1 {
                grey[y * w + x] = level;
            }
        }
    }
    (w, h, grey)
}

/// The probe frame's quads, one per square.
fn retry_probe_quads() -> Vec<[PointF; 4]> {
    let square = |x0: f32, y0: f32, x1: f32, y1: f32| {
        [
            PointF { x: x0, y: y0 },
            PointF { x: x1, y: y0 },
            PointF { x: x1, y: y1 },
            PointF { x: x0, y: y1 },
        ]
    };
    let (s, c) = 0.35f64.sin_cos();
    let turned = [(-20.0, -20.0), (20.0, -20.0), (20.0, 20.0), (-20.0, 20.0)]
        .map(|(x, y): (f64, f64)| point((39.5 + x * c - y * s, 69.5 + x * s + y * c)));
    vec![
        square(4.0, 6.0, 15.755, 38.0),
        square(49.5, 5.5, 56.75, 12.75),
        square(69.0, 9.0, 101.0, 41.0),
        turned,
    ]
}

pub(super) fn retry_inputs() -> Vec<Input> {
    let mut out = aruco_inputs();
    let (w, h, grey) = retry_probe_image();
    out.push(Input::grey("retry probes 160x110".into(), w, h, grey));
    out
}

/// The retry's quads on `input`: the decode's sub-pixel quads, and the
/// probe frame's.
fn retry_quads(input: &Input) -> Vec<[PointF; 4]> {
    let mut out: Vec<[PointF; 4]> = subpixel_quads(input).iter().map(|q| q.corners).collect();
    if input.name.starts_with("retry probes") {
        out.extend(retry_probe_quads());
    }
    out
}

/// The retry's settings: the default; no polish; the widest search with
/// every side sample; the fewest side samples with no step floor; a step
/// floor that loses most edges; a fixed 3 px radius (profiles on whole
/// and half pixels); a tenth and a half of the side.
fn retry_configs() -> Vec<CornerRefinerConfig> {
    let base = CornerRefinerConfig::DEFAULT;
    vec![
        base,
        CornerRefinerConfig {
            polish_radius: 0.0,
            ..base
        },
        CornerRefinerConfig {
            search_rate: 0.2,
            min_radius: 0.5,
            max_radius: 15.75,
            max_side_samples: 64,
            ..base
        },
        CornerRefinerConfig {
            max_side_samples: 4,
            min_step: 0.0,
            ..base
        },
        CornerRefinerConfig {
            min_step: 40.0,
            ..base
        },
        CornerRefinerConfig {
            search_rate: 0.0,
            min_radius: 3.0,
            max_radius: 3.0,
            ..base
        },
        CornerRefinerConfig {
            search_rate: 0.1,
            min_radius: 0.5,
            max_radius: 15.75,
            ..base
        },
        CornerRefinerConfig {
            search_rate: 0.5,
            min_radius: 0.5,
            max_radius: 15.75,
            ..base
        },
    ]
}

fn push_retry(out: &mut Vec<u8>, refined: Option<[PointF; 4]>) {
    out.push(u8::from(refined.is_some()));
    for c in refined.iter().flatten() {
        out.extend(c.x.to_bits().to_le_bytes());
        out.extend(c.y.to_bits().to_le_bytes());
    }
}

pub(super) fn retry_cpu(input: &Input) -> Output {
    let quads = retry_quads(input);
    let mut out = Vec::new();
    for config in retry_configs() {
        for &q in &quads {
            let refined =
                eidos_aruco::weak_decode_retry(&input.grey, input.width, input.height, q, config)
                    .expect("a tight plane");
            push_retry(&mut out, refined);
        }
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn retry_gpu(device: &Device, input: &Input) -> Output {
    with_kernel(device, |kernel| {
        let quads = retry_quads(input);
        let mut out = Vec::new();
        for config in retry_configs() {
            for refined in kernel
                .retry(
                    device,
                    config,
                    &input.grey,
                    input.width,
                    input.height,
                    &quads,
                )
                .expect("retry")
            {
                push_retry(&mut out, refined);
            }
        }
        Output::Bytes(out)
    })
}

// ------------------------------------------------------------ refine probes

/// The clip probes' squares: 60 px, at (20, 20) in each 100 px tile of a
/// 4 x 2 grid.
const CLIP_PROBE_SIDE: i32 = 60;

/// Probe `probe`'s level `dx`, `dy` pixels from its square's first corner,
/// from the side nearest (the outline at whole pixels, `s` pixels inward,
/// negative outside). With the clipping correction's 6 cells (10 px, the
/// edge profiles of radius 3 on whole pixels), and the input corners kept
/// (the wide pass failing):
/// 0. a border of 9 px between clipped whites: a 0.6 px shift, applied
///    (also from an unrefined copy, which the CPU leaves);
/// 1. a border from -2 to 11 px: a shift past 1.5 px, refused;
/// 2. and 3. a 10 px border, the left side's inner edge at 200 or 100 (a
///    shift of 0.48 or 0.23 px there, none elsewhere): refused by the
///    sides' agreement, the second within 0.1 px of its slack;
/// 4. a border from 1 px in, its first pixel 10, the quiet zone 200: the
///    gradient below the peak at exactly the lobe's floor (5% of it);
/// 5. an outer profile 0, 110, 40, 125, 120, 200, 200 from 3 px in, 240
///    beyond: a lobe across the whole profile, the mid level 120 hit by a
///    sample (the crossing nearest the centroid starts below the level);
/// 6. an outer profile 5, 11, 31, 69, 54, 111, 166 from 3 px in, 133
///    beyond: two crossings of the level at the same distance from the
///    centroid (the first is kept);
/// 7. a 9 px border and data cells all dark but one by the top side: three
///    border width reads, one short of the correction's four.
fn clip_probe_level(probe: usize, dx: i32, dy: i32) -> u8 {
    let n = CLIP_PROBE_SIDE;
    let (side, s) = [dy, n - dx, n - dy, dx]
        .into_iter()
        .enumerate()
        .min_by_key(|&(_, s)| s)
        .expect("four sides");
    let ring = |quiet: u8, end: i32| match s {
        s if s < 0 => quiet,
        s if s < end => 0,
        _ => 255,
    };
    match probe {
        0 => ring(255, 9),
        1 => match s {
            s if s < -2 => 255,
            s if s <= 11 => 0,
            _ => 255,
        },
        2 | 3 if side == 3 && s == 9 => [200, 100][probe - 2],
        2 | 3 => ring(255, 10),
        4 => match s {
            1 => 10,
            s if s <= 0 => 200,
            _ => ring(255, 9),
        },
        5 => match s {
            3 => 0,
            2 => 110,
            1 => 40,
            0 => 125,
            -1 => 120,
            -2 | -3 => 200,
            s if s < -3 => 240,
            _ => ring(255, 10),
        },
        6 => match s {
            3 | 4 => 5,
            2 => 11,
            1 => 31,
            0 => 69,
            -1 => 54,
            -2 => 111,
            -3 => 166,
            s if s < -3 => 133,
            _ => ring(255, 10),
        },
        _ if s >= 9 => {
            if (20..30).contains(&dx) && (9..20).contains(&dy) {
                255
            } else {
                0
            }
        }
        _ => ring(255, 9),
    }
}

fn clip_probe_image() -> (usize, usize, Vec<u8>) {
    let (w, h) = (400, 200);
    let mut grey = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            let probe = x / 100 + 4 * (y / 100);
            let (dx, dy) = ((x % 100) as i32 - 20, (y % 100) as i32 - 20);
            grey[y * w + x] = clip_probe_level(probe, dx, dy);
        }
    }
    (w, h, grey)
}

/// Each probe square's corners, refined, and the first one's unrefined.
fn clip_probe_quads() -> Vec<RefinedQuad> {
    let mut out = Vec::new();
    for probe in 0..8 {
        let (x0, y0) = ((probe % 4 * 100 + 20) as f32, (probe / 4 * 100 + 20) as f32);
        let n = CLIP_PROBE_SIDE as f32;
        let corners =
            [(x0, y0), (x0 + n, y0), (x0 + n, y0 + n), (x0, y0 + n)].map(|(x, y)| PointF { x, y });
        out.push(RefinedQuad {
            corners,
            refined: true,
        });
        if probe == 0 {
            out.push(RefinedQuad {
                corners,
                refined: false,
            });
        }
    }
    out
}

/// A dark dart with a 15 degree corner, sides of 38 px and up: the
/// centroid polish's acute-corner trim past its 0.3 cap (the widest
/// polish radius).
const ACUTE_QUAD: [(f64, f64); 4] = [(10.0, 40.0), (130.0, 8.0), (165.0, 24.0), (130.0, 40.0)];

fn acute_image() -> (usize, usize, Vec<u8>) {
    let (w, h) = (180, 56);
    let q = ACUTE_QUAD;
    let inside = |x: f64, y: f64| {
        (0..4).all(|k| {
            let (a, b) = (q[k], q[(k + 1) % 4]);
            (b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0) >= 0.0
        })
    };
    let mut grey = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut sum = 0.0f64;
            for s in 0..16 {
                let px = x as f64 + (s % 4) as f64 * 0.25 - 0.375;
                let py = y as f64 + (s / 4) as f64 * 0.25 - 0.375;
                sum += if inside(px, py) { 35.0 } else { 215.0 };
            }
            grey[y * w + x] = (sum / 16.0).round() as u8;
        }
    }
    (w, h, grey)
}

// ------------------------------------------------------------ corner refine

/// The refiners every input runs: the default; no polish; the widest
/// search with the largest polish and every side sample; the fewest side
/// samples with no step floor; a step floor that loses most edges; a step
/// floor no edge reaches (the wide pass fails, so the clipping correction
/// reads the input corners). Each with the clipping correction off and for
/// 6 and 8 cell markers.
fn refiners() -> Vec<CornerRefiner> {
    let base = CornerRefinerConfig::DEFAULT;
    let configs = [
        base,
        CornerRefinerConfig {
            polish_radius: 0.0,
            ..base
        },
        CornerRefinerConfig {
            search_rate: 0.2,
            min_radius: 0.5,
            max_radius: 15.75,
            polish_radius: 15.75,
            max_side_samples: 64,
            ..base
        },
        CornerRefinerConfig {
            max_side_samples: 4,
            min_step: 0.0,
            ..base
        },
        CornerRefinerConfig {
            min_step: 40.0,
            ..base
        },
        CornerRefinerConfig {
            min_step: 1000.0,
            ..base
        },
    ];
    let mut out = Vec::new();
    for config in configs {
        for cells in [0, 6, 8] {
            out.push(CornerRefiner::new(config).with_marker_cells(cells));
        }
    }
    out
}

/// The detections the refiner's `apply_into` takes: the default 4x4 and
/// 36h11 decodes of the integer quads.
fn refine_detections(input: &Input, integer: &ArucoQuads) -> ArucoDetections {
    let frame = tight_frame(&input.grey, input.width, input.height);
    let mut all = ArucoDetections::default();
    for kind in [K::Aruco4x4_50, K::AprilTag36h11] {
        let d = dictionary(kind);
        let mut found = ArucoDetections::default();
        QuadDetectionDecoder::new(d, d.max_correction_bits)
            .apply_into(
                DecodeQuadsArgs {
                    frame: &frame,
                    quads: integer,
                },
                &mut found,
            )
            .expect("decode");
        all.items.extend(found.items);
    }
    all
}

fn push_refine(out: &mut Vec<u8>, corners: &[RefinedQuad], report: CornerRefineReport) {
    for v in [
        report.input_count,
        report.refined_count,
        report.unrefined_count,
        report.polish_fallback_count,
    ] {
        out.extend((v as u32).to_le_bytes());
    }
    out.extend((corners.len() as u32).to_le_bytes());
    for q in corners {
        out.push(u8::from(q.refined));
        for c in &q.corners {
            out.extend(c.x.to_bits().to_le_bytes());
            out.extend(c.y.to_bits().to_le_bytes());
        }
    }
}

pub(super) fn refine_cpu(input: &Input) -> Output {
    let frame = tight_frame(&input.grey, input.width, input.height);
    let subpixel = RefinedCorners {
        items: subpixel_quads(input),
    };
    let integer = ArucoQuads {
        items: integer_quads(&subpixel.items),
    };
    let detections = refine_detections(input, &integer);
    let mut out = Vec::new();
    let mut refined = RefinedCorners::default();
    for mut refiner in refiners() {
        refiner
            .apply_into(
                CornerRefineArgs {
                    frame: &frame,
                    detections: &detections,
                },
                &mut refined,
            )
            .expect("refine");
        push_refine(&mut out, &refined.items, refiner.last_report());
        refiner
            .apply_quads_into(
                CornerRefineQuadsArgs {
                    frame: &frame,
                    quads: &integer,
                },
                &mut refined,
            )
            .expect("refine");
        push_refine(&mut out, &refined.items, refiner.last_report());
        refiner
            .apply_corners_into(
                CornerRefineCornersArgs {
                    frame: &frame,
                    corners: &subpixel,
                },
                &mut refined,
            )
            .expect("refine");
        push_refine(&mut out, &refined.items, refiner.last_report());
    }
    Output::Bytes(out)
}

#[cfg(feature = "gpu")]
pub(super) fn refine_gpu(device: &Device, input: &Input) -> Output {
    use eidos_daedalus::gpu::{GpuCornerRefine, GpuRefineQuads};
    use std::cell::RefCell;
    thread_local! {
        static KERNEL: core::mem::ManuallyDrop<RefCell<Option<GpuCornerRefine>>> =
            const { core::mem::ManuallyDrop::new(RefCell::new(None)) };
    }
    KERNEL.with(|slot| {
        let mut slot = slot.borrow_mut();
        let kernel =
            slot.get_or_insert_with(|| GpuCornerRefine::new(device).expect("the refine kernel"));
        let subpixel = subpixel_quads(input);
        let integer = integer_quads(&subpixel);
        let detections = refine_detections(
            input,
            &ArucoQuads {
                items: integer.clone(),
            },
        );
        let detected: Vec<ArucoQuad> = detections.items.iter().map(|d| d.quad).collect();
        let mut out = Vec::new();
        for refiner in refiners() {
            for quads in [
                GpuRefineQuads::Integer(&detected),
                GpuRefineQuads::Integer(&integer),
                GpuRefineQuads::Corners(&subpixel),
            ] {
                let r = kernel
                    .refine(
                        device,
                        &refiner,
                        &input.grey,
                        input.width,
                        input.height,
                        quads,
                    )
                    .expect("refine");
                push_refine(&mut out, &r.corners, r.report);
            }
        }
        Output::Bytes(out)
    })
}
