//! Renders the detector gate's still corpus: 36h11 tags on a plane under a
//! pinhole camera with optional radial distortion, area-sampled, with exact
//! corner truth. Each scenario stresses one weakness of a corner fit or a
//! quad search: small, steep, blurred, smeared, overexposed, underexposed,
//! noisy and distorted tags.
//!
//! ```text
//! tag_still_corpus --out DIR [--size 1280x720] [--frames 50] [--seed 1]
//!     [--supersample 8] [--scenarios clean,steep,...|all|small]
//! ```
//!
//! Writes `DIR/frames.raw` (8-bit grey, frames back to back) and
//! `DIR/truth.jsonl`, one line per frame in the format of
//! `benches/napa-compare/export_napa_corpus.py`: `frame`, `name`,
//! `scenario`, `width`, `height`, `details` and `tags` (`id`, `corners`,
//! `side_px`), so `benches/napa-compare/score.py` scores a dump of it as it
//! scores NAPA's corpus. Corners are the black square's, corner 0 at the
//! pattern's top-left then clockwise, in pixel-centre coordinates (pixel
//! `(x, y)` covers `[x - 0.5, x + 0.5] x [y - 0.5, y + 0.5]`).
//!
//! The truth is exact: each pixel averages `N x N` rays (default 8 x 8)
//! traced through the lens to the tag plane, and the corners are the plane's
//! corner points pushed through the same projection. Blur kernels are
//! symmetric, so they leave the corners in place; exposure clips after the
//! blur, as a sensor does.
//!
//! `small` holds 8 tags a frame at one nominal side each, 10 to 30 px in
//! 2 px steps (`details.side_px`), `frames` frames per side: its "all found
//! from" is the range sweep's. Every other scenario has `frames` frames.

use std::f64::consts::{PI, TAU};
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::PathBuf;

use eidos_aruco::{ArucoDictionaryKind, dictionary};

type BoxError = Box<dyn std::error::Error>;
type V3 = [f64; 3];

const SCENARIOS: [&str; 10] = [
    "clean",
    "steep",
    "steep-small",
    "blur",
    "motion-blur",
    "overexposed",
    "underexposed",
    "noise",
    "distortion",
    "small",
];
const SMALL_SIDES: [f64; 11] = [
    10.0, 12.0, 14.0, 16.0, 18.0, 20.0, 22.0, 24.0, 26.0, 28.0, 30.0,
];
const SMALL_PER_FRAME: usize = 8;

fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

struct Rng(u64);

impl Rng {
    fn new(parts: &[u64]) -> Self {
        let mut s = 0x7A6_0000_0000_0001u64;
        for &p in parts {
            s = mix(s ^ p.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        }
        Self(s)
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        mix(self.0)
    }

    fn uniform(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.uniform()
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }

    fn gauss(&mut self) -> f64 {
        let u1 = self.uniform().max(1e-12);
        let u2 = self.uniform();
        (-2.0 * u1.ln()).sqrt() * (TAU * u2).cos()
    }
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// Rotation of `v` about the unit axis `k` by `angle` (Rodrigues).
fn rotate(v: V3, k: V3, angle: f64) -> V3 {
    let (s, c) = angle.sin_cos();
    let kxv = [
        k[1] * v[2] - k[2] * v[1],
        k[2] * v[0] - k[0] * v[2],
        k[0] * v[1] - k[1] * v[0],
    ];
    let kv = dot(k, v);
    [
        v[0] * c + kxv[0] * s + k[0] * kv * (1.0 - c),
        v[1] * c + kxv[1] * s + k[1] * kv * (1.0 - c),
        v[2] * c + kxv[2] * s + k[2] * kv * (1.0 - c),
    ]
}

/// Pinhole camera with two-term radial distortion about the image centre.
struct Lens {
    f: f64,
    cx: f64,
    cy: f64,
    k1: f64,
    k2: f64,
}

impl Lens {
    fn distort(&self, xn: f64, yn: f64) -> (f64, f64) {
        let r2 = xn * xn + yn * yn;
        let g = 1.0 + self.k1 * r2 + self.k2 * r2 * r2;
        (self.cx + self.f * xn * g, self.cy + self.f * yn * g)
    }

    /// Normalised undistorted coordinates of pixel `(u, v)`.
    fn undistort(&self, u: f64, v: f64) -> (f64, f64) {
        let (xd, yd) = ((u - self.cx) / self.f, (v - self.cy) / self.f);
        if self.k1 == 0.0 && self.k2 == 0.0 {
            return (xd, yd);
        }
        let (mut x, mut y) = (xd, yd);
        for _ in 0..20 {
            let r2 = x * x + y * y;
            let g = 1.0 + self.k1 * r2 + self.k2 * r2 * r2;
            x = xd / g;
            y = yd / g;
        }
        (x, y)
    }

    fn project(&self, p: V3) -> (f64, f64) {
        self.distort(p[0] / p[2], p[1] / p[2])
    }
}

/// A tag on a plane: centre, pattern axes (one cell long) and its cells.
struct PlacedTag {
    id: u32,
    c: V3,
    ex: V3,
    ey: V3,
    n: V3,
    /// 10x10 patch, `true` where white: quiet zone, border, payload.
    cells: [[bool; 10]; 10],
    black: f64,
    white: f64,
    /// Pixel bounding box of the patch, inclusive.
    bbox: (i64, i64, i64, i64),
    corners: [(f64, f64); 4],
}

impl PlacedTag {
    fn point(&self, a: f64, b: f64) -> V3 {
        [
            self.c[0] + a * self.ex[0] + b * self.ey[0],
            self.c[1] + a * self.ex[1] + b * self.ey[1],
            self.c[2] + a * self.ex[2] + b * self.ey[2],
        ]
    }

    /// Pattern value along the ray `(x, y, 1)`, or `None` off the patch.
    fn sample(&self, x: f64, y: f64) -> Option<f64> {
        let d = [x, y, 1.0];
        let dn = dot(d, self.n);
        if dn.abs() < 1e-12 {
            return None;
        }
        let t = dot(self.c, self.n) / dn;
        if t <= 0.0 {
            return None;
        }
        let q = sub([d[0] * t, d[1] * t, t], self.c);
        let (a, b) = (dot(q, self.ex), dot(q, self.ey));
        if !(-5.0..5.0).contains(&a) || !(-5.0..5.0).contains(&b) {
            return None;
        }
        let white = self.cells[(b + 5.0) as usize][(a + 5.0) as usize];
        Some(if white { self.white } else { self.black })
    }
}

fn tag_cells(
    table: &eidos_aruco::DictionaryLookupTable,
    id: u32,
) -> Result<[[bool; 10]; 10], BoxError> {
    let entry = table
        .entries
        .iter()
        .find(|e| e.id == id && e.rotation == 0)
        .ok_or("tag id not in 36h11")?;
    let mut cells = [[true; 10]; 10];
    for (j, row) in cells.iter_mut().enumerate() {
        for (i, cell) in row.iter_mut().enumerate() {
            if i == 0 || i == 9 || j == 0 || j == 9 {
                continue;
            }
            let (x, y) = (i - 1, j - 1);
            if x == 0 || x == 7 || y == 0 || y == 7 {
                *cell = false;
                continue;
            }
            let idx = (y - 1) * 6 + (x - 1);
            *cell = (entry.bytes[idx / 8] >> (7 - idx % 8)) & 1 == 1;
        }
    }
    Ok(cells)
}

/// One frame's recipe, drawn from the scenario's ranges.
struct Recipe {
    count: usize,
    side: (f64, f64),
    tilt_deg: (f64, f64),
    lens_sigma: f64,
    motion: Option<(f64, f64)>,
    gain: f64,
    offset: f64,
    noise: f64,
    k1: f64,
    k2: f64,
}

fn recipe(scenario: &str, index: usize, frames: usize, rng: &mut Rng) -> Recipe {
    let mut r = Recipe {
        count: 2 + rng.below(3),
        side: (40.0, 160.0),
        tilt_deg: (0.0, 30.0),
        lens_sigma: 0.5,
        motion: None,
        gain: 1.0,
        offset: 0.0,
        noise: 1.5,
        k1: 0.0,
        k2: 0.0,
    };
    match scenario {
        "steep" => {
            r.count = 1 + rng.below(3);
            r.side = (60.0, 220.0);
            r.tilt_deg = (55.0, 78.0);
        }
        "steep-small" => {
            r.count = 3 + rng.below(3);
            r.side = (24.0, 48.0);
            r.tilt_deg = (45.0, 70.0);
        }
        "blur" => r.lens_sigma = rng.range(1.0, 2.5),
        "motion-blur" => r.motion = Some((rng.range(3.0, 14.0), rng.range(0.0, PI))),
        "overexposed" => {
            r.gain = rng.range(1.5, 2.6);
            r.offset = rng.range(10.0, 40.0);
        }
        "underexposed" => {
            r.gain = rng.range(0.12, 0.3);
            r.offset = rng.range(2.0, 8.0);
            r.noise = rng.range(1.0, 2.0);
        }
        "noise" => r.noise = rng.range(5.0, 14.0),
        "distortion" => {
            r.side = (50.0, 160.0);
            r.tilt_deg = (0.0, 35.0);
            r.k1 = rng.range(-0.32, -0.15);
            r.k2 = rng.range(0.0, 0.05);
        }
        "small" => {
            let side = SMALL_SIDES[index / frames.max(1)];
            r.count = SMALL_PER_FRAME;
            r.side = (side, side);
            r.tilt_deg = (0.0, 15.0);
        }
        _ => {}
    }
    r
}

/// Places a tag whose black square spans `side` px when it faces the
/// camera, tilted by `tilt` about a random in-plane axis, centred near
/// pixel `(u, v)` (undistorted).
#[allow(clippy::too_many_arguments)]
fn place(
    lens: &Lens,
    id: u32,
    cells: [[bool; 10]; 10],
    side: f64,
    tilt: f64,
    u: f64,
    v: f64,
    rng: &mut Rng,
) -> PlacedTag {
    let z = lens.f * 8.0 / side;
    let c = [(u - lens.cx) / lens.f * z, (v - lens.cy) / lens.f * z, z];
    let roll = rng.range(0.0, TAU);
    let phi = rng.range(0.0, TAU);
    let axis = [phi.cos(), phi.sin(), 0.0];
    let z_axis = [0.0, 0.0, 1.0];
    let ex = rotate(rotate([1.0, 0.0, 0.0], z_axis, roll), axis, tilt);
    let ey = rotate(rotate([0.0, 1.0, 0.0], z_axis, roll), axis, tilt);
    let n = [
        ex[1] * ey[2] - ex[2] * ey[1],
        ex[2] * ey[0] - ex[0] * ey[2],
        ex[0] * ey[1] - ex[1] * ey[0],
    ];
    let black = rng.range(15.0, 60.0);
    let white = rng.range(190.0, 240.0);
    let mut tag = PlacedTag {
        id,
        c,
        ex,
        ey,
        n,
        cells,
        black,
        white,
        bbox: (0, 0, 0, 0),
        corners: [(0.0, 0.0); 4],
    };
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    // The patch outline, densely, since a distorted edge bows outward.
    for k in 0..=40 {
        let s = -5.0 + 10.0 * k as f64 / 40.0;
        for (a, b) in [(s, -5.0), (s, 5.0), (-5.0, s), (5.0, s)] {
            let (px, py) = lens.project(tag.point(a, b));
            x0 = x0.min(px);
            y0 = y0.min(py);
            x1 = x1.max(px);
            y1 = y1.max(py);
        }
    }
    tag.bbox = (
        x0.floor() as i64 - 1,
        y0.floor() as i64 - 1,
        x1.ceil() as i64 + 1,
        y1.ceil() as i64 + 1,
    );
    for (k, (a, b)) in [(-4.0, -4.0), (4.0, -4.0), (4.0, 4.0), (-4.0, 4.0)]
        .into_iter()
        .enumerate()
    {
        tag.corners[k] = lens.project(tag.point(a, b));
    }
    tag
}

fn gaussian_blur(img: &mut [f64], w: usize, h: usize, sigma: f64) {
    if sigma <= 0.0 {
        return;
    }
    let radius = (3.0 * sigma).ceil() as i64;
    let kernel: Vec<f64> = (-radius..=radius)
        .map(|k| (-(k * k) as f64 / (2.0 * sigma * sigma)).exp())
        .collect();
    let total: f64 = kernel.iter().sum();
    let kernel: Vec<f64> = kernel.iter().map(|k| k / total).collect();
    let mut tmp = vec![0.0; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut acc = 0.0;
            for (k, wk) in kernel.iter().enumerate() {
                let xx = (x as i64 + k as i64 - radius).clamp(0, w as i64 - 1) as usize;
                acc += wk * img[y * w + xx];
            }
            tmp[y * w + x] = acc;
        }
    }
    for y in 0..h {
        for x in 0..w {
            let mut acc = 0.0;
            for (k, wk) in kernel.iter().enumerate() {
                let yy = (y as i64 + k as i64 - radius).clamp(0, h as i64 - 1) as usize;
                acc += wk * tmp[yy * w + x];
            }
            img[y * w + x] = acc;
        }
    }
}

/// Averages along a centred line of `len` px at `angle`, bilinear samples.
fn line_blur(img: &mut [f64], w: usize, h: usize, len: f64, angle: f64) {
    let steps = len.ceil() as usize;
    let (dx, dy) = (angle.cos(), angle.sin());
    let src = img.to_vec();
    let sample = |x: f64, y: f64| -> f64 {
        let x = x.clamp(0.0, (w - 1) as f64);
        let y = y.clamp(0.0, (h - 1) as f64);
        let (x0, y0) = (x.floor() as usize, y.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
        let (fx, fy) = (x - x0 as f64, y - y0 as f64);
        let top = src[y0 * w + x0] * (1.0 - fx) + src[y0 * w + x1] * fx;
        let bottom = src[y1 * w + x0] * (1.0 - fx) + src[y1 * w + x1] * fx;
        top * (1.0 - fy) + bottom * fy
    };
    for y in 0..h {
        for x in 0..w {
            let mut acc = 0.0;
            for k in 0..=steps {
                let s = len * (k as f64 / steps as f64 - 0.5);
                acc += sample(x as f64 + s * dx, y as f64 + s * dy);
            }
            img[y * w + x] = acc / (steps + 1) as f64;
        }
    }
}

/// Smooth background: a level, a gradient and value noise on a 48 px lattice.
fn background(w: usize, h: usize, rng: &mut Rng) -> Vec<f64> {
    let level = rng.range(70.0, 170.0);
    let (gx, gy) = (rng.range(-30.0, 30.0), rng.range(-30.0, 30.0));
    let cell = 48.0;
    let (lw, lh) = (w / 48 + 2, h / 48 + 2);
    let lattice: Vec<f64> = (0..lw * lh).map(|_| rng.range(-18.0, 18.0)).collect();
    let mut img = vec![0.0; w * h];
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (x as f64 / cell, y as f64 / cell);
            let (ix, iy) = (fx as usize, fy as usize);
            let (tx, ty) = (fx - ix as f64, fy - iy as f64);
            let at = |i: usize, j: usize| lattice[j * lw + i];
            let top = at(ix, iy) * (1.0 - tx) + at(ix + 1, iy) * tx;
            let bottom = at(ix, iy + 1) * (1.0 - tx) + at(ix + 1, iy + 1) * tx;
            img[y * w + x] = level
                + gx * (x as f64 / w as f64 - 0.5)
                + gy * (y as f64 / h as f64 - 0.5)
                + top * (1.0 - ty)
                + bottom * ty;
        }
    }
    img
}

struct Args {
    out: PathBuf,
    size: (usize, usize),
    frames: usize,
    seed: u64,
    ss: usize,
    scenarios: Vec<String>,
}

fn parse() -> Result<Args, BoxError> {
    let mut args = Args {
        out: PathBuf::new(),
        size: (1280, 720),
        frames: 50,
        seed: 1,
        ss: 8,
        scenarios: SCENARIOS.iter().map(|s| s.to_string()).collect(),
    };
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        let value = it.next().ok_or("flag value")?;
        match flag.as_str() {
            "--out" => args.out = PathBuf::from(value),
            "--size" => {
                let (w, h) = value.split_once('x').ok_or("--size WxH")?;
                args.size = (w.parse()?, h.parse()?);
            }
            "--frames" => args.frames = value.parse()?,
            "--seed" => args.seed = value.parse()?,
            "--supersample" => args.ss = value.parse::<usize>()?.max(1),
            "--scenarios" => {
                args.scenarios = match value.as_str() {
                    "all" => SCENARIOS.iter().map(|s| s.to_string()).collect(),
                    list => list.split(',').map(str::to_string).collect(),
                };
                if let Some(bad) = args
                    .scenarios
                    .iter()
                    .find(|s| !SCENARIOS.contains(&s.as_str()))
                {
                    return Err(format!("unknown scenario {bad}; one of {SCENARIOS:?}").into());
                }
            }
            other => return Err(format!("unknown flag {other}").into()),
        }
    }
    if args.out.as_os_str().is_empty() {
        return Err("--out DIR".into());
    }
    Ok(args)
}

fn main() -> Result<(), BoxError> {
    let args = parse()?;
    let (w, h) = args.size;
    let table = dictionary(ArucoDictionaryKind::AprilTag36h11).compact_lookup_table();
    let mut ids: Vec<u32> = table
        .entries
        .iter()
        .filter(|e| e.rotation == 0)
        .map(|e| e.id)
        .collect();
    ids.sort_unstable();
    fs::create_dir_all(&args.out)?;
    let mut raw = BufWriter::new(File::create(args.out.join("frames.raw"))?);
    let mut truth = BufWriter::new(File::create(args.out.join("truth.jsonl"))?);
    let ss = args.ss;
    let mut frame_index = 0usize;
    let mut tags_total = 0usize;
    for scenario in &args.scenarios {
        let sc = SCENARIOS.iter().position(|s| s == scenario).unwrap_or(0) as u64;
        let count = if scenario == "small" {
            args.frames * SMALL_SIDES.len()
        } else {
            args.frames
        };
        for index in 0..count {
            let mut rng = Rng::new(&[args.seed, sc, w as u64, h as u64, index as u64]);
            let r = recipe(scenario, index, args.frames, &mut rng);
            let f = w as f64;
            let lens = Lens {
                f,
                cx: (w as f64 - 1.0) / 2.0,
                cy: (h as f64 - 1.0) / 2.0,
                k1: r.k1,
                k2: r.k2,
            };
            let mut img = background(w, h, &mut rng);
            let mut placed: Vec<PlacedTag> = Vec::new();
            for _ in 0..r.count {
                for _attempt in 0..200 {
                    let id = ids[rng.below(ids.len())];
                    if placed.iter().any(|t| t.id == id) {
                        continue;
                    }
                    let side = rng.range(r.side.0, r.side.1);
                    let tilt = rng.range(r.tilt_deg.0, r.tilt_deg.1).to_radians();
                    let margin = 0.7 * side;
                    let u = rng.range(margin, w as f64 - margin);
                    let v = rng.range(margin, h as f64 - margin);
                    let tag = place(
                        &lens,
                        id,
                        tag_cells(&table, id)?,
                        side,
                        tilt,
                        u,
                        v,
                        &mut rng,
                    );
                    let (x0, y0, x1, y1) = tag.bbox;
                    let gap = 4;
                    let inside = x0 >= 2 && y0 >= 2 && x1 < w as i64 - 2 && y1 < h as i64 - 2;
                    let clear = placed.iter().all(|o| {
                        x1 + gap < o.bbox.0
                            || o.bbox.2 + gap < x0
                            || y1 + gap < o.bbox.1
                            || o.bbox.3 + gap < y0
                    });
                    if inside && clear {
                        placed.push(tag);
                        break;
                    }
                }
            }
            for tag in &placed {
                let (x0, y0, x1, y1) = tag.bbox;
                for y in y0.max(0)..=y1.min(h as i64 - 1) {
                    for x in x0.max(0)..=x1.min(w as i64 - 1) {
                        let base = img[y as usize * w + x as usize];
                        let mut sum = 0.0;
                        for j in 0..ss {
                            for i in 0..ss {
                                let u = x as f64 + (i as f64 + 0.5) / ss as f64 - 0.5;
                                let v = y as f64 + (j as f64 + 0.5) / ss as f64 - 0.5;
                                let (xn, yn) = lens.undistort(u, v);
                                sum += tag.sample(xn, yn).unwrap_or(base);
                            }
                        }
                        img[y as usize * w + x as usize] = sum / (ss * ss) as f64;
                    }
                }
            }
            gaussian_blur(&mut img, w, h, r.lens_sigma);
            if let Some((len, angle)) = r.motion {
                line_blur(&mut img, w, h, len, angle);
            }
            let bytes: Vec<u8> = img
                .iter()
                .map(|&v| {
                    (r.gain * v + r.offset + r.noise * rng.gauss())
                        .round()
                        .clamp(0.0, 255.0) as u8
                })
                .collect();
            raw.write_all(&bytes)?;

            let tags: Vec<_> = placed
                .iter()
                .map(|t| {
                    let side = (0..4)
                        .map(|k| {
                            let (a, b) = (t.corners[k], t.corners[(k + 1) % 4]);
                            (a.0 - b.0).hypot(a.1 - b.1)
                        })
                        .sum::<f64>()
                        / 4.0;
                    serde_json::json!({
                        "id": t.id,
                        "corners": t.corners.iter().map(|c| [c.0, c.1]).collect::<Vec<_>>(),
                        "side_px": side,
                    })
                })
                .collect();
            tags_total += tags.len();
            let mut details = serde_json::json!({
                "lens_sigma_px": r.lens_sigma,
                "gain": r.gain,
                "offset": r.offset,
                "noise_sigma": r.noise,
                "k1": r.k1,
                "k2": r.k2,
                "tilt_deg": [r.tilt_deg.0, r.tilt_deg.1],
            });
            if let Some((len, angle)) = r.motion {
                details["motion_px"] = serde_json::json!(len);
                details["motion_angle_rad"] = serde_json::json!(angle);
            }
            if scenario == "small" {
                details["side_px"] = serde_json::json!(r.side.0);
            }
            writeln!(
                truth,
                "{}",
                serde_json::json!({
                    "frame": frame_index,
                    "name": format!("{scenario}-{w}x{h}-{index:03}"),
                    "scenario": scenario,
                    "width": w,
                    "height": h,
                    "details": details,
                    "tags": tags,
                })
            )?;
            frame_index += 1;
        }
        eprintln!("{scenario}: {count} frames");
    }
    raw.flush()?;
    truth.flush()?;
    eprintln!(
        "wrote {frame_index} frames, {tags_total} tags to {}",
        args.out.display()
    );
    Ok(())
}
