//! The census transform and the window sums of census distances.

use alloc::vec::Vec;

/// Largest census radius: a 7x7 window, 48 bits.
pub const MAX_CENSUS_RADIUS: usize = 3;

/// `src` (tight, `width x height`) copied into `out` with `radius` replicated
/// rows and columns on every side: `(width + 2 radius)` pixels per row, so
/// window reads need no clamping. `radius` is 1 to [`MAX_CENSUS_RADIUS`].
pub(crate) fn pad_into(src: &[u8], width: usize, height: usize, radius: usize, out: &mut Vec<u8>) {
    let stride = width + 2 * radius;
    out.clear();
    out.resize(stride * (height + 2 * radius), 0);
    for (py, dst) in out
        .chunks_exact_mut(stride)
        .skip(radius)
        .take(height)
        .enumerate()
    {
        dst[radius..radius + width].copy_from_slice(&src[py * width..(py + 1) * width]);
    }
    replicate_border(out, width, height, radius);
}

/// Fills the `radius` border rows and columns of a padded image (see
/// [`pad_into`]) from its interior, which is `width x height` at offset
/// `(radius, radius)`.
pub(crate) fn replicate_border(padded: &mut [u8], width: usize, height: usize, radius: usize) {
    let stride = width + 2 * radius;
    for row in padded.chunks_exact_mut(stride).skip(radius).take(height) {
        let (left, right) = (row[radius], row[radius + width - 1]);
        row[..radius].fill(left);
        row[radius + width..].fill(right);
    }
    let first = radius * stride;
    let last = (radius + height - 1) * stride;
    for py in 0..radius {
        padded.copy_within(first..first + stride, py * stride);
        padded.copy_within(last..last + stride, (radius + height + py) * stride);
    }
}

/// The census window offsets of `radius` in window order (rows, then
/// columns, the centre skipped): `(2 radius + 1)^2 - 1` of them.
fn window_offsets(radius: usize) -> impl Iterator<Item = (isize, isize)> {
    let r = radius as isize;
    (-r..=r)
        .flat_map(move |dy| (-r..=r).map(move |dx| (dy, dx)))
        .filter(|&(dy, dx)| dy != 0 || dx != 0)
}

/// The census bit planes of a padded image (see [`pad_into`]): one plane of
/// `width * height` bytes per window offset, in window order, each byte 1
/// where that neighbour is darker than the centre and 0 otherwise.
pub(crate) fn census_planes(
    padded: &[u8],
    width: usize,
    height: usize,
    radius: usize,
    out: &mut Vec<u8>,
) {
    let stride = width + 2 * radius;
    out.clear();
    out.resize(census_bits(radius) as usize * width * height, 0);
    for (plane, (dy, dx)) in window_offsets(radius).enumerate() {
        for y in 0..height {
            let centre = &padded[(y + radius) * stride + radius..][..width];
            let at = (y as isize + radius as isize + dy) as usize * stride;
            let neighbour = &padded[(at as isize + radius as isize + dx) as usize..][..width];
            let dst = &mut out[(plane * height + y) * width..][..width];
            for ((d, &n), &c) in dst.iter_mut().zip(neighbour).zip(centre) {
                *d = u8::from(n < c);
            }
        }
    }
}

/// The census Hamming distance per pixel of a padded warped image against
/// the reference's census planes ([`census_planes`]), into `out`: the number
/// of differing bits, `bits` where `seen` is false. Only the pixels of the
/// `tile`-pixel tiles marked in `tile_on` (`tiles_x` across) are computed;
/// the rest of `out` is left as it was.
#[cfg_attr(
    any(feature = "simd", feature = "x86", feature = "neon"),
    allow(dead_code)
)]
pub(crate) fn census_distances_scalar(
    reference: &[u8],
    padded: &[u8],
    width: usize,
    height: usize,
    radius: usize,
    seen: &[bool],
    bits: u16,
    tile: usize,
    tile_on: &[bool],
    acc: &mut Vec<u8>,
    out: &mut Vec<u16>,
) {
    let stride = width + 2 * radius;
    out.resize(width * height, 0);
    // The census has at most 48 bits, so a byte per row sum is exact.
    acc.resize(width, 0);
    let tiles_x = width.div_ceil(tile);
    for y in 0..height {
        for tx in 0..tiles_x {
            if !tile_on[(y / tile) * tiles_x + tx] {
                continue;
            }
            let (x0, x1) = (tx * tile, ((tx + 1) * tile).min(width));
            let len = x1 - x0;
            let acc = &mut acc[..len];
            acc.fill(0);
            let centre = &padded[(y + radius) * stride + radius + x0..][..len];
            for (plane, (dy, dx)) in window_offsets(radius).enumerate() {
                let at = (y as isize + radius as isize + dy) as usize * stride;
                let from = (at as isize + radius as isize + dx) as usize + x0;
                let neighbour = &padded[from..][..len];
                let refs = &reference[(plane * height + y) * width + x0..][..len];
                for (((d, &r), &n), &c) in acc.iter_mut().zip(refs).zip(neighbour).zip(centre) {
                    *d += r ^ u8::from(n < c);
                }
            }
            let dst = &mut out[y * width + x0..][..len];
            for ((d, &a), &s) in dst
                .iter_mut()
                .zip(acc.iter())
                .zip(&seen[y * width + x0..][..len])
            {
                *d = if s { u16::from(a) } else { bits };
            }
        }
    }
}

/// The census distances (see [`census_distances_scalar`]) on the vector
/// kernels when the build has them.
#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
pub(crate) use crate::vector::census_distances;
/// The census distances (see [`census_distances_scalar`]).
#[cfg(not(any(feature = "simd", feature = "x86", feature = "neon")))]
pub(crate) use census_distances_scalar as census_distances;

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
    /// The vector kernel's rows, padded row and sums (`i16` lanes).
    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
    pub(crate) wide_rows: Vec<i16>,
    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
    pub(crate) wide_padded: Vec<i16>,
    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
    pub(crate) wide_sums: Vec<i16>,
}

/// The `(2 radius + 1)^2` box sums (see [`box_sum_scalar`]), on the vector
/// kernels when the build has them.
#[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
pub(crate) use crate::vector::box_sum;
/// The `(2 radius + 1)^2` box sums (see [`box_sum_scalar`]).
#[cfg(not(any(feature = "simd", feature = "x86", feature = "neon")))]
pub(crate) use box_sum_scalar as box_sum;

/// The `(2 radius + 1)^2` box sums of a tight `width x height` map, rows
/// and columns clamped at the border.
#[cfg_attr(
    any(feature = "simd", feature = "x86", feature = "neon"),
    allow(dead_code)
)]
pub(crate) fn box_sum_scalar(
    src: &[u16],
    width: usize,
    height: usize,
    radius: usize,
    scratch: &mut BoxScratch,
    out: &mut Vec<u16>,
) {
    let BoxScratch { rows, sums, .. } = scratch;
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
