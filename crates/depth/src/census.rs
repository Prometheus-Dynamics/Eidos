//! The census transform and the window sums of census distances.

use alloc::vec::Vec;

/// Largest census radius: a 7x7 window, 48 bits.
pub const MAX_CENSUS_RADIUS: usize = 3;

/// The census transform of a tight `width x height` image into `out`: per
/// pixel, one bit per other pixel of the `(2 radius + 1)^2` window, set
/// where that pixel is darker than the centre, rows and columns clamped at
/// the border. `radius` is 1 to [`MAX_CENSUS_RADIUS`].
///
/// The bits go in window order (rows, then columns, the centre skipped).
/// Each row is built one window offset at a time across its interior
/// columns, a loop the compiler vectorizes; the `radius` columns at each
/// end take the clamped path.
pub(crate) fn census<W: CensusWord>(
    src: &[u8],
    width: usize,
    height: usize,
    radius: usize,
    out: &mut Vec<W>,
) {
    out.clear();
    out.resize(width * height, W::default());
    let r = radius as isize;
    let (w, h) = (width as isize, height as isize);
    let interior = if width > 2 * radius {
        radius..width - radius
    } else {
        0..0
    };
    for y in 0..h {
        let centre = &src[(y * w) as usize..((y + 1) * w) as usize];
        let bits = &mut out[(y * w) as usize..((y + 1) * w) as usize];
        for dy in -r..=r {
            let row = &src[((y + dy).clamp(0, h - 1) * w) as usize..][..width];
            for dx in -r..=r {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let start = (interior.start as isize + dx) as usize;
                let shifted = &row[start..start + interior.len()];
                for ((b, &c), &n) in bits[interior.clone()]
                    .iter_mut()
                    .zip(&centre[interior.clone()])
                    .zip(shifted)
                {
                    *b = (*b << 1) | W::from(n < c);
                }
                for x in (0..interior.start).chain(interior.end..width) {
                    let n = row[(x as isize + dx).clamp(0, w - 1) as usize];
                    bits[x] = (bits[x] << 1) | W::from(n < centre[x]);
                }
            }
        }
    }
}

/// A census bit string: `u32` holds windows up to 5x5, `u64` up to 7x7.
pub(crate) trait CensusWord:
    Copy
    + Default
    + From<bool>
    + core::ops::Shl<u32, Output = Self>
    + core::ops::BitOr<Output = Self>
    + core::ops::BitXor<Output = Self>
{
    fn ones(self) -> u32;
}

impl CensusWord for u32 {
    #[inline]
    fn ones(self) -> u32 {
        self.count_ones()
    }
}

impl CensusWord for u64 {
    #[inline]
    fn ones(self) -> u32 {
        self.count_ones()
    }
}

/// The number of bits of a census window of `radius`.
pub(crate) fn census_bits(radius: usize) -> u32 {
    let side = 2 * radius as u32 + 1;
    side * side - 1
}

/// The kept buffers of [`box_sum`].
#[derive(Clone, Debug, Default)]
pub(crate) struct BoxScratch {
    rows: Vec<u16>,
    sums: Vec<u32>,
}

/// The `(2 radius + 1)^2` box sums of a tight `width x height` map, rows
/// and columns clamped at the border.
pub(crate) fn box_sum(
    src: &[u16],
    width: usize,
    height: usize,
    radius: usize,
    scratch: &mut BoxScratch,
    out: &mut Vec<u16>,
) {
    let BoxScratch { rows, sums } = scratch;
    out.clear();
    out.resize(width * height, 0);
    if radius == 0 {
        out.copy_from_slice(&src[..width * height]);
        return;
    }
    rows.clear();
    rows.resize(width * height, 0);
    let r = radius as isize;
    let (w, h) = (width as isize, height as isize);
    for (src_row, dst_row) in src.chunks_exact(width).zip(rows.chunks_exact_mut(width)) {
        let mut sum: u32 = (-r..=r)
            .map(|dx| u32::from(src_row[dx.clamp(0, w - 1) as usize]))
            .sum();
        dst_row[0] = sum as u16;
        for x in 1..w {
            sum += u32::from(src_row[(x + r).min(w - 1) as usize]);
            sum -= u32::from(src_row[(x - r - 1).max(0) as usize]);
            dst_row[x as usize] = sum as u16;
        }
    }
    sums.clear();
    sums.resize(width, 0);
    for dy in -r..=r {
        let row = &rows[dy.clamp(0, h - 1) as usize * width..][..width];
        for (s, &v) in sums.iter_mut().zip(row) {
            *s += u32::from(v);
        }
    }
    out[..width]
        .iter_mut()
        .zip(sums.iter())
        .for_each(|(o, &s)| *o = s as u16);
    for y in 1..h {
        let add = &rows[(y + r).min(h - 1) as usize * width..][..width];
        let sub = &rows[(y - r - 1).max(0) as usize * width..][..width];
        let dst = &mut out[y as usize * width..][..width];
        for (((s, &a), &b), o) in sums.iter_mut().zip(add).zip(sub).zip(dst) {
            *s = *s + u32::from(a) - u32::from(b);
            *o = *s as u16;
        }
    }
}
