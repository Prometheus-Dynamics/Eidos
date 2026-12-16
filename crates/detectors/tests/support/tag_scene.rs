//! Synthetic tag scenes, shared by the corner-truth test
//! (`tests/corner_truth.rs`) and the detection digest
//! (`examples/detect_digest.rs`): a marker's cells, a pinhole view of its
//! black square, the tag painted with 4x4 area samples, motion blur as a line
//! integral, and seeded normal noise. Plain `f64`/`f32` arithmetic with no
//! fused or library-dependent steps but `ln`, `sqrt` and `cos` of the noise,
//! so the same arguments give the same pixels in every build of one target.

use eidos_aruco::{ArucoDictionaryKind, dictionary};

/// A marker's cells, rows top-down, `side` x `side` with the black border and
/// a one-cell white ring around it: `true` is white.
pub struct TagCells {
    pub side: usize,
    pub white: Vec<bool>,
}

impl TagCells {
    /// Cells of `id` of `kind` at rotation 0; `None` when the dictionary has
    /// no such id.
    pub fn new(kind: ArucoDictionaryKind, id: u32) -> Option<Self> {
        let dict = dictionary(kind);
        let n = usize::from(dict.marker_size);
        let table = dict.compact_lookup_table();
        let entry = table
            .entries
            .iter()
            .find(|e| e.id == id && e.rotation == 0)?;
        let side = n + 4;
        let mut white = vec![true; side * side];
        for j in 1..side - 1 {
            for i in 1..side - 1 {
                let (x, y) = (i - 1, j - 1);
                if x == 0 || x == n + 1 || y == 0 || y == n + 1 {
                    white[j * side + i] = false;
                    continue;
                }
                let idx = (y - 1) * n + (x - 1);
                white[j * side + i] = (entry.bytes[idx / 8] >> (7 - idx % 8)) & 1 == 1;
            }
        }
        Some(Self { side, white })
    }
}

pub type H = [f64; 9];

/// Homography from the unit square (corner 0 at (0, 0), then (1, 0),
/// (1, 1), (0, 1)) onto `q`.
pub fn square_to_quad(q: [(f64, f64); 4]) -> H {
    let [(x0, y0), (x1, y1), (x2, y2), (x3, y3)] = q;
    let (sx, sy) = (x0 - x1 + x2 - x3, y0 - y1 + y2 - y3);
    let (dx1, dx2, dy1, dy2) = (x1 - x2, x3 - x2, y1 - y2, y3 - y2);
    let den = dx1 * dy2 - dx2 * dy1;
    let g = (sx * dy2 - dx2 * sy) / den;
    let h = (dx1 * sy - sx * dy1) / den;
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

pub fn invert(m: &H) -> H {
    let det = m[0] * (m[4] * m[8] - m[5] * m[7]) - m[1] * (m[3] * m[8] - m[5] * m[6])
        + m[2] * (m[3] * m[7] - m[4] * m[6]);
    let inv = [
        m[4] * m[8] - m[5] * m[7],
        m[2] * m[7] - m[1] * m[8],
        m[1] * m[5] - m[2] * m[4],
        m[5] * m[6] - m[3] * m[8],
        m[0] * m[8] - m[2] * m[6],
        m[2] * m[3] - m[0] * m[5],
        m[3] * m[7] - m[4] * m[6],
        m[1] * m[6] - m[0] * m[7],
        m[0] * m[4] - m[1] * m[3],
    ];
    inv.map(|v| v / det)
}

pub fn apply(m: &H, x: f64, y: f64) -> (f64, f64) {
    let w = m[6] * x + m[7] * y + m[8];
    (
        (m[0] * x + m[1] * y + m[2]) / w,
        (m[3] * x + m[4] * y + m[5]) / w,
    )
}

pub fn mul(a: &H, b: &H) -> H {
    let mut m = [0.0; 9];
    for r in 0..3 {
        for c in 0..3 {
            m[r * 3 + c] = (0..3).map(|k| a[r * 3 + k] * b[k * 3 + c]).sum();
        }
    }
    m
}

/// A pinhole view of a tag's black square.
#[derive(Clone, Copy, Debug)]
pub struct View {
    /// Image point the square's centre projects to, px.
    pub centre: (f64, f64),
    /// Focal length, px.
    pub focal: f64,
    /// Side of the black square seen face-on, px.
    pub side: f64,
    /// Roll in the image, then tilt about an in-plane axis at `axis`, degrees.
    pub roll: f64,
    pub tilt: f64,
    pub axis: f64,
}

/// The black square's corners in the image: a square of `side` px at
/// `centre`, rolled, tilted about an in-plane axis and seen through a pinhole
/// of `focal` px from the distance that shows it face-on at that size.
/// Corner 0 is the printed top-left.
pub fn black_square(view: &View) -> [(f64, f64); 4] {
    let deg = core::f64::consts::PI / 180.0;
    let half = view.side / view.focal * 0.5; // at unit distance
    let (sr, cr) = (view.roll * deg).sin_cos();
    let (sa, ca) = (view.axis * deg).sin_cos();
    let (st, ct) = (view.tilt * deg).sin_cos();
    let local = [(-half, -half), (half, -half), (half, half), (-half, half)];
    local.map(|(u, v)| {
        let (x, y) = (cr * u - sr * v, sr * u + cr * v);
        // Tilt about the axis (ca, sa, 0): the component across it leaves the plane.
        let along = x * ca + y * sa;
        let across = -x * sa + y * ca;
        let (across, z) = (across * ct, across * st);
        let (x, y) = (along * ca - across * sa, along * sa + across * ca);
        let depth = 1.0 + z;
        (
            view.focal * x / depth + view.centre.0,
            view.focal * y / depth + view.centre.1,
        )
    })
}

/// Luma of a tag's black and white cells and of what lies around it.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub black: f32,
    pub white: f32,
    pub background: f32,
}

/// Pixels `x0..x1` x `y0..y1` of a frame.
#[derive(Clone, Copy, Debug)]
pub struct Region {
    pub x0: usize,
    pub x1: usize,
    pub y0: usize,
    pub y1: usize,
}

impl Region {
    /// The pixels within `reach` of `centre`, clipped to a `w` x `h` frame.
    pub fn around(centre: (f64, f64), reach: f64, w: usize, h: usize) -> Self {
        let (cx, cy) = centre;
        Self {
            x0: ((cx - reach).max(0.0)) as usize,
            x1: ((cx + reach) as usize).min(w),
            y0: ((cy - reach).max(0.0)) as usize,
            y1: ((cy + reach) as usize).min(h),
        }
    }
}

/// Paints the tag whose black square has image corners `square` into
/// `sharp` (`w` wide): each pixel of `region` that one of its 4x4 area
/// samples puts on the tag (white ring included) becomes the samples' mean,
/// a sample off the tag reading `look.background`. Pixels no sample puts on
/// the tag are left as they are.
pub fn paint(
    sharp: &mut [f32],
    w: usize,
    cells: &TagCells,
    square: [(f64, f64); 4],
    look: Look,
    region: Region,
) {
    let n = cells.side;
    // Unit square over the whole tag (white ring included) onto the image:
    // the black square spans cells 1..n-1.
    let from_image = {
        let m = invert(&square_to_quad(square));
        let (offset, scale) = (1.0 / n as f64, (n - 2) as f64 / n as f64);
        let s = [scale, 0.0, offset, 0.0, scale, offset, 0.0, 0.0, 1.0];
        mul(&s, &m)
    };
    let luma_at = |x: f64, y: f64| -> Option<f32> {
        let (u, v) = apply(&from_image, x, y);
        if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
            return None;
        }
        let (i, j) = ((u * n as f64) as usize, (v * n as f64) as usize);
        Some(if cells.white[j.min(n - 1) * n + i.min(n - 1)] {
            look.white
        } else {
            look.black
        })
    };
    for y in region.y0..region.y1 {
        for x in region.x0..region.x1 {
            let mut sum = 0.0f32;
            let mut on = false;
            for sy in 0..4 {
                for sx in 0..4 {
                    let luma = luma_at(
                        x as f64 + (f64::from(sx) + 0.5) / 4.0 - 0.5,
                        y as f64 + (f64::from(sy) + 0.5) / 4.0 - 0.5,
                    );
                    on |= luma.is_some();
                    sum += luma.unwrap_or(look.background);
                }
            }
            if on {
                sharp[y * w + x] = sum / 16.0;
            }
        }
    }
}

/// Motion blur of `length` px in direction `angle` (degrees) over `region`:
/// each pixel of `image` becomes the mean of `4 * length + 1` bilinear
/// samples of `sharp` (`w` x `h`, clamped at its edges) along the motion.
pub fn motion_blur(
    sharp: &[f32],
    image: &mut [f32],
    (w, h): (usize, usize),
    length: f64,
    angle: f64,
    region: Region,
) {
    if length <= 0.0 {
        return;
    }
    let (s, c) = angle.to_radians().sin_cos();
    let taps = (length * 4.0) as usize + 1;
    let sample = |x: f64, y: f64| -> f32 {
        let (xi, yi) = (x.floor(), y.floor());
        let (fx, fy) = ((x - xi) as f32, (y - yi) as f32);
        let at = |xx: f64, yy: f64| {
            let (xx, yy) = (xx.clamp(0.0, (w - 1) as f64), yy.clamp(0.0, (h - 1) as f64));
            sharp[yy as usize * w + xx as usize]
        };
        let top = at(xi, yi) * (1.0 - fx) + at(xi + 1.0, yi) * fx;
        let bottom = at(xi, yi + 1.0) * (1.0 - fx) + at(xi + 1.0, yi + 1.0) * fx;
        top * (1.0 - fy) + bottom * fy
    };
    for y in region.y0..region.y1 {
        for x in region.x0..region.x1 {
            let mut sum = 0.0f32;
            for t in 0..taps {
                let d = (t as f64 / (taps - 1) as f64 - 0.5) * length;
                sum += sample(x as f64 + c * d, y as f64 + s * d);
            }
            image[y * w + x] = sum / taps as f32;
        }
    }
}

/// Deterministic normal noise.
pub struct Noise(pub u64);

impl Noise {
    pub fn uniform(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 11) as f64 + 0.5) / (1u64 << 53) as f64
    }

    pub fn normal(&mut self) -> f64 {
        let (a, b) = (self.uniform(), self.uniform());
        (-2.0 * a.ln()).sqrt() * (core::f64::consts::TAU * b).cos()
    }
}

/// `image` with normal noise of `sigma` levels, rounded to 8-bit grey.
pub fn quantise(image: &[f32], noise: &mut Noise, sigma: f64) -> Vec<u8> {
    image
        .iter()
        .map(|&v| {
            (f64::from(v) + sigma * noise.normal())
                .round()
                .clamp(0.0, 255.0) as u8
        })
        .collect()
}
