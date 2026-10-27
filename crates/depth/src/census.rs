//! The census transform and the window sums of census distances.

use alloc::vec::Vec;

use crate::sweep::spans::RowSpans;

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
    out.clear();
    out.resize(census_bits(radius) as usize * width * height, 0);
    census_planes_rows(padded, width, height, radius, 0..height, out);
}

/// The census planes of the rows `rows` of an image, into `out` (sized by
/// the first band: [`census_planes`]).
pub(crate) fn census_planes_rows(
    padded: &[u8],
    width: usize,
    height: usize,
    radius: usize,
    rows: core::ops::Range<usize>,
    out: &mut [u8],
) {
    let stride = width + 2 * radius;
    for (plane, (dy, dx)) in window_offsets(radius).enumerate() {
        for y in rows.clone() {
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

/// The census words of a padded image (see [`pad_into`]): one `u64` per
/// pixel, bit `p` 1 where the `p`-th window neighbour is darker than the
/// centre (window order, as [`census_planes`]). The window is taken at
/// `step` times the image's own offsets, so a `step` 2 word of an
/// upsampled image covers the same window of the original. `pad` is the
/// padded image's border, at least `step * radius`.
pub(crate) fn census_words(
    padded: &[u8],
    width: usize,
    height: usize,
    pad: usize,
    radius: usize,
    step: usize,
    out: &mut Vec<u64>,
) {
    let stride = width + 2 * pad;
    out.clear();
    out.resize(width * height, 0);
    for (plane, (dy, dx)) in window_offsets(radius).enumerate() {
        let shift = (step as isize * dy) * stride as isize + step as isize * dx;
        for y in 0..height {
            let centre_at = (y + pad) * stride + pad;
            let centre = &padded[centre_at..][..width];
            let neighbour = &padded[(centre_at as isize + shift) as usize..][..width];
            let dst = &mut out[y * width..][..width];
            for ((d, &n), &c) in dst.iter_mut().zip(neighbour).zip(centre) {
                *d |= u64::from(n < c) << plane;
            }
        }
    }
}

/// The pixels per chunk a census span is computed in (see
/// [`census_distances_scalar`]).
const CHUNK: usize = 32;

/// The census Hamming distance per pixel of a padded warped image against
/// the reference's census planes ([`census_planes`]), into `out`: the number
/// of differing bits, `bits` where `seen` is false. Only the pixels of
/// `spans` are computed; the rest of `out` is left as it was.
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
    spans: &RowSpans,
    rows: core::ops::Range<usize>,
    acc: &mut Vec<u8>,
    out: &mut Vec<u16>,
) {
    let stride = width + 2 * radius;
    out.resize(width * height, 0);
    // Each window offset as a shift of the padded index, in window order.
    let mut shifts = [0isize; (2 * MAX_CENSUS_RADIUS + 1) * (2 * MAX_CENSUS_RADIUS + 1)];
    let mut count = 0;
    for (dy, dx) in window_offsets(radius) {
        shifts[count] = dy * stride as isize + dx;
        count += 1;
    }
    // The census has at most 48 bits, so a byte per row sum is exact. Each
    // span is computed in whole chunks of CHUNK pixels: the planes' loops
    // then run without a scalar tail, and the pixels past a span's end are
    // computed too (the box sums never read them).
    for y in rows {
        for &(sx0, sx1) in spans.row(y) {
            let x0 = sx0 & !(CHUNK - 1);
            let x1 = sx1.next_multiple_of(CHUNK).min(width);
            let len = x1 - x0;
            acc.clear();
            acc.resize(len, 0);
            let centre_at = (y + radius) * stride + radius + x0;
            let centre = &padded[centre_at..][..len];
            for (plane, &shift) in shifts[..count].iter().enumerate() {
                let from = (centre_at as isize + shift) as usize;
                let neighbour = &padded[from..][..len];
                let refs = &reference[(plane * height + y) * width + x0..][..len];
                for (((d, &r), &n), &c) in acc.iter_mut().zip(refs).zip(neighbour).zip(centre) {
                    *d += r ^ u8::from(n < c);
                }
            }
            // Only the span's own pixels are written (the chunk's others are
            // computed and dropped, as the contract of the kernel says).
            let dst = &mut out[y * width + sx0..y * width + sx1];
            let sums = &acc[sx0 - x0..sx1 - x0];
            for ((d, &a), &s) in dst
                .iter_mut()
                .zip(sums)
                .zip(&seen[y * width + sx0..y * width + sx1])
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

/// The `(2 radius + 1)^2` box sums of `src` (a `width x height` map, rows and
/// columns clamped at the border) at the pixels of `spans`, into `out`; the
/// rest of `out` is left as it was. `cols` is scratch.
pub(crate) fn box_span_sums(
    src: &[u16],
    width: usize,
    height: usize,
    radius: usize,
    spans: &RowSpans,
    cols: &mut Vec<u32>,
    out: &mut Vec<u16>,
) {
    out.resize(width * height, 0);
    let (w, h) = (width as isize, height as isize);
    let r = radius as isize;
    for y in 0..height {
        for &(x0, x1) in spans.row(y) {
            if radius == 0 {
                out[y * width + x0..y * width + x1]
                    .copy_from_slice(&src[y * width + x0..y * width + x1]);
                continue;
            }
            // Column sums over the window's rows, for the columns the window
            // of the span reads (`x0 - r` to `x1 + r`, clamped).
            let len = (x1 - x0) + 2 * radius;
            cols.clear();
            cols.resize(len, 0);
            let inside = x0 >= radius && x1 + radius <= width;
            for dy in -r..=r {
                let row = (y as isize + dy).clamp(0, h - 1) as usize * width;
                if inside {
                    let window = &src[row + x0 - radius..row + x1 + radius];
                    for (c, &v) in cols.iter_mut().zip(window) {
                        *c += u32::from(v);
                    }
                } else {
                    for (j, c) in cols.iter_mut().enumerate() {
                        let x = (x0 as isize - r + j as isize).clamp(0, w - 1) as usize;
                        *c += u32::from(src[row + x]);
                    }
                }
            }
            // The window's sum: each of its columns added in turn, as lanes
            // along the span (no chain through a sliding sum).
            let dst = &mut out[y * width + x0..][..x1 - x0];
            dst.fill(0);
            for k in 0..=2 * radius {
                for (d, &c) in dst.iter_mut().zip(&cols[k..]) {
                    *d += c as u16;
                }
            }
        }
    }
}

/// The keep-all merge of the box sums (see [`box_span_sums`]) into the
/// per-pixel mean: over the `spans`, each pixel's box sum `s` is looked up in
/// `scale`, and where `seen` the sum joins `mean` and the count goes up by
/// one. The same values as [`box_span_sums`] followed by that merge, without
/// the sums array. `cols` and `acc` are scratch.
pub(crate) fn box_merge_seen(
    src: &[u16],
    width: usize,
    height: usize,
    radius: usize,
    spans: &RowSpans,
    cols: &mut Vec<u32>,
    acc: &mut Vec<u32>,
    seen: &[bool],
    scale: &[u16],
    counts: &mut [u8],
    mean: &mut [u32],
) {
    let (w, h) = (width as isize, height as isize);
    let r = radius as isize;
    for y in 0..height {
        for &(x0, x1) in spans.row(y) {
            let base = y * width;
            let len_out = x1 - x0;
            acc.clear();
            acc.resize(len_out, 0);
            if radius == 0 {
                for (a, &v) in acc.iter_mut().zip(&src[base + x0..base + x1]) {
                    *a = u32::from(v);
                }
            } else {
                let len = len_out + 2 * radius;
                cols.clear();
                cols.resize(len, 0);
                let inside = x0 >= radius && x1 + radius <= width;
                for dy in -r..=r {
                    let row = (y as isize + dy).clamp(0, h - 1) as usize * width;
                    if inside {
                        let window = &src[row + x0 - radius..row + x1 + radius];
                        for (c, &v) in cols.iter_mut().zip(window) {
                            *c += u32::from(v);
                        }
                    } else {
                        for (j, c) in cols.iter_mut().enumerate() {
                            let x = (x0 as isize - r + j as isize).clamp(0, w - 1) as usize;
                            *c += u32::from(src[row + x]);
                        }
                    }
                }
                for k in 0..=2 * radius {
                    for (a, &c) in acc.iter_mut().zip(&cols[k..]) {
                        *a += c;
                    }
                }
            }
            let range = base + x0..base + x1;
            for ((&sum, &is_seen), (count, total)) in acc
                .iter()
                .zip(&seen[range.clone()])
                .zip(counts[range.clone()].iter_mut().zip(&mut mean[range]))
            {
                *count += u8::from(is_seen);
                if is_seen {
                    *total += u32::from(scale[sum as usize]);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The box sums of `src` by direct summation over the clamped window.
    fn naive(src: &[u16], width: usize, height: usize, radius: usize) -> Vec<u16> {
        let r = radius as isize;
        let mut out = vec![0u16; width * height];
        for y in 0..height {
            for x in 0..width {
                let mut sum = 0u32;
                for dy in -r..=r {
                    for dx in -r..=r {
                        let yy = (y as isize + dy).clamp(0, height as isize - 1) as usize;
                        let xx = (x as isize + dx).clamp(0, width as isize - 1) as usize;
                        sum += u32::from(src[yy * width + xx]);
                    }
                }
                out[y * width + x] = sum as u16;
            }
        }
        out
    }

    #[test]
    fn span_box_sums_match_the_clamped_window() {
        let mut seed = 0x1357_9bdf_2468_ace0u64;
        for &(width, height) in &[(37usize, 19usize), (16, 5), (5, 7), (1, 3), (33, 1)] {
            let src: Vec<u16> = (0..width * height)
                .map(|_| {
                    seed ^= seed << 13;
                    seed ^= seed >> 7;
                    seed ^= seed << 17;
                    ((seed >> 24) % 49) as u16
                })
                .collect();
            let expected_full = |radius| naive(&src, width, height, radius);
            for radius in 0..=2usize {
                // Every span of a row pattern: whole rows, and two pieces per row.
                let mut spans = RowSpans::default();
                spans.clear();
                for _ in 0..height {
                    if width >= 2 {
                        spans.push((0, width / 2));
                        spans.push((width / 2 + 1, width));
                    } else {
                        spans.push((0, width));
                    }
                    spans.end_row();
                }
                let mut out = vec![7u16; width * height];
                let mut cols = Vec::new();
                box_span_sums(&src, width, height, radius, &spans, &mut cols, &mut out);
                let expected = expected_full(radius);
                for y in 0..height {
                    for &(x0, x1) in spans.row(y) {
                        for x in x0..x1 {
                            assert_eq!(
                                out[y * width + x],
                                expected[y * width + x],
                                "{width}x{height} radius {radius} at ({x}, {y})"
                            );
                        }
                    }
                }
            }
        }
    }
}
