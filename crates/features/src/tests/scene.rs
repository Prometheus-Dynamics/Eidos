//! A deterministic synthetic scene: a striped background, filled
//! rectangles, triangles at arbitrary angles and disks, plus a little noise.
//! The OpenCV reference script outside the repository builds the same image
//! with the same integer steps, so reference values computed there apply to
//! it bit for bit.

use alloc::vec::Vec;

pub(crate) struct Lcg(u32);

impl Lcg {
    pub(crate) fn new(seed: u32) -> Self {
        Self(seed)
    }

    /// 24 bits of a Numerical Recipes LCG.
    pub(crate) fn next(&mut self) -> i64 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        i64::from(self.0 >> 8)
    }
}

pub(crate) fn scene(width: usize, height: usize, seed: u32) -> Vec<u8> {
    let (w, h) = (width as i64, height as i64);
    let mut rng = Lcg::new(seed);
    let mut img: Vec<i64> = (0..h)
        .flat_map(|y| (0..w).map(move |x| 90 + (x * 3 + y * 2) % 40))
        .collect();
    let count = 12 + (w * h) / 4000;
    for _ in 0..count {
        let kind = rng.next() % 3;
        let cx = rng.next() % w;
        let cy = rng.next() % h;
        let r = 4 + rng.next() % 28;
        let val = rng.next() % 256;
        match kind {
            0 => fill(&mut img, w, h, val, |x, y| {
                (x - cx).abs() <= r && (y - cy).abs() <= (r * 2) / 3
            }),
            1 => {
                let mut pts = [(0i64, 0i64); 3];
                for p in &mut pts {
                    let px = cx + (rng.next() % (2 * r + 1)) - r;
                    let py = cy + (rng.next() % (2 * r + 1)) - r;
                    *p = (px, py);
                }
                let [(x0, y0), (x1, y1), (x2, y2)] = pts;
                let area = (x1 - x0) * (y2 - y0) - (y1 - y0) * (x2 - x0);
                let sign = if area >= 0 { 1 } else { -1 };
                fill(&mut img, w, h, val, |x, y| {
                    let e0 = ((x1 - x0) * (y - y0) - (y1 - y0) * (x - x0)) * sign;
                    let e1 = ((x2 - x1) * (y - y1) - (y2 - y1) * (x - x1)) * sign;
                    let e2 = ((x0 - x2) * (y - y2) - (y0 - y2) * (x - x2)) * sign;
                    e0 >= 0 && e1 >= 0 && e2 >= 0
                });
            }
            _ => fill(&mut img, w, h, val, |x, y| {
                (x - cx) * (x - cx) + (y - cy) * (y - cy) <= r * r
            }),
        }
    }
    img.iter()
        .map(|&v| {
            let n = rng.next() % 7;
            (v + n - 3).clamp(0, 255) as u8
        })
        .collect()
}

fn fill(img: &mut [i64], w: i64, h: i64, val: i64, inside: impl Fn(i64, i64) -> bool) {
    for y in 0..h {
        for x in 0..w {
            if inside(x, y) {
                img[(y * w + x) as usize] = val;
            }
        }
    }
}

/// FNV-1a over 64-bit values, the reference script's digest.
pub(crate) fn fnv(values: impl IntoIterator<Item = i64>) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for value in values {
        hash ^= value as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

#[test]
fn scene_matches_the_reference_script() {
    let img = scene(320, 240, 1);
    assert_eq!(&img[..8], &[93, 95, 94, 102, 105, 103, 107, 114]);
    assert_eq!(&img[320..328], &[93, 96, 97, 101, 106, 110, 111, 116]);
    let mean = img.iter().map(|&v| u64::from(v)).sum::<u64>() as f64 / img.len() as f64;
    assert!((mean - 110.839_843_75).abs() < 1e-9);
}
