//! The census transform and the window sums of census distances.

use alloc::vec::Vec;

use crate::sweep::spans::RowSpans;

/// Largest census radius: a 7x7 window, 48 bits.
pub const MAX_CENSUS_RADIUS: usize = 3;

/// Extra trailing bytes after a padded image so vector kernels can load two
/// adjacent full registers per window row without leaving the buffer.
pub(crate) const PAD_GUARD: usize = 32;

/// `src` (tight, `width x height`) copied into `out` with `radius` replicated
/// rows and columns on every side: `(width + 2 radius)` pixels per row, so
/// window reads need no clamping. `radius` is 1 to [`MAX_CENSUS_RADIUS`].
pub(crate) fn pad_into(src: &[u8], width: usize, height: usize, radius: usize, out: &mut Vec<u8>) {
    let stride = width + 2 * radius;
    out.clear();
    out.resize(stride * (height + 2 * radius) + PAD_GUARD, 0);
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

/// The census of a padded image (see [`pad_into`]) as byte planes: one plane
/// of `width * height` bytes per eight window offsets, in window order
/// ([`census_bytes`] planes). Bit `7 - j` of plane `b`'s byte is 1 where the
/// window's neighbour `8 b + j` is darker than the centre (the first of the
/// eight in the plane's top bit). A window has 8, 24 or 48 neighbours, so the
/// planes are always full (1, 3 or 6 byte planes).
pub(crate) fn census_planes(
    padded: &[u8],
    width: usize,
    height: usize,
    radius: usize,
    out: &mut Vec<u8>,
) {
    out.clear();
    out.resize(census_bytes(radius) * width * height, 0);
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
    for (bit, (dy, dx)) in window_offsets(radius).enumerate() {
        // The byte's first bit starts it; the rest shift it up.
        let first = bit % 8 == 0;
        for y in rows.clone() {
            let centre = &padded[(y + radius) * stride + radius..][..width];
            let at = (y as isize + radius as isize + dy) as usize * stride;
            let neighbour = &padded[(at as isize + radius as isize + dx) as usize..][..width];
            let dst = &mut out[((bit / 8) * height + y) * width..][..width];
            for ((d, &n), &c) in dst.iter_mut().zip(neighbour).zip(centre) {
                let low = u8::from(n < c);
                *d = if first { low } else { (*d << 1) | low };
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
    let mut shifts = [0isize; 48];
    let mut nbits = 0usize;
    for (dy, dx) in window_offsets(radius) {
        shifts[nbits] = (step as isize * dy) * stride as isize + step as isize * dx;
        nbits += 1;
    }
    let shifts = &shifts[..nbits];

    let eval_row = |y: usize, dst: &mut [u64]| {
        let centre_at = (y + pad) * stride + pad;
        let centre = &padded[centre_at..centre_at + width];
        let mut x = 0usize;
        while x + 16 <= width {
            let mut acc = [0u64; 16];
            let c: [u8; 16] = centre[x..x + 16].try_into().unwrap_or([0; 16]);
            for (bit, &shift) in shifts.iter().enumerate() {
                let nb_start = (centre_at as isize + shift) as usize + x;
                let nb = &padded[nb_start..nb_start + 16];
                let mask = 1u64 << bit;
                for k in 0..16 {
                    if nb[k] < c[k] {
                        acc[k] |= mask;
                    }
                }
            }
            dst[x..x + 16].copy_from_slice(&acc);
            x += 16;
        }
        for (k, d) in dst[x..width].iter_mut().enumerate() {
            let px = x + k;
            let c = centre[px];
            let mut word = 0u64;
            for (bit, &shift) in shifts.iter().enumerate() {
                let nb = padded[(centre_at as isize + shift) as usize + px];
                if nb < c {
                    word |= 1u64 << bit;
                }
            }
            *d = word;
        }
    };

    #[cfg(feature = "rayon")]
    if width * height >= 8_000 && rayon::current_num_threads() > 1 {
        use rayon::prelude::*;
        let band_rows = height.div_ceil(rayon::current_num_threads() * 2).max(16);
        out.par_chunks_mut(band_rows * width)
            .enumerate()
            .for_each(|(b, chunk)| {
                let y0 = b * band_rows;
                for (dy, dst) in chunk.chunks_mut(width).enumerate() {
                    eval_row(y0 + dy, dst);
                }
            });
        return;
    }
    for (y, dst) in out.chunks_mut(width).enumerate() {
        eval_row(y, dst);
    }
}

/// Compact 32-bit [`census_words`] for `radius <= 2` (8 or 24 bits): half the
/// memory footprint and 2x higher cache density than `Vec<u64>`, producing the
/// exact low 32 bits of [`census_words`].
pub(crate) fn census_words_u32(
    padded: &[u8],
    width: usize,
    height: usize,
    pad: usize,
    radius: usize,
    step: usize,
    out: &mut Vec<u32>,
) {
    debug_assert!(radius <= 2);
    out.clear();
    out.resize(width * height, 0);
    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
    if step == 1 && (radius == 1 || radius == 2) && pad >= radius && width > 0 && height > 0 {
        #[cfg(feature = "rayon")]
        if width * height >= 8_000 && rayon::current_num_threads() > 1 {
            use rayon::prelude::*;
            let band_rows = height.div_ceil(rayon::current_num_threads()).max(16);
            out.par_chunks_mut(band_rows * width)
                .enumerate()
                .for_each(|(b, chunk)| {
                    crate::vector::census_words_u32_rows(
                        padded,
                        width,
                        height,
                        pad,
                        radius,
                        b * band_rows,
                        chunk,
                    );
                });
            return;
        }
        crate::vector::census_words_u32_rows(padded, width, height, pad, radius, 0, out);
        return;
    }
    census_words_u32_scalar(padded, width, height, pad, radius, step, out);
}

pub(crate) fn census_words_u32_scalar(
    padded: &[u8],
    width: usize,
    height: usize,
    pad: usize,
    radius: usize,
    step: usize,
    out: &mut Vec<u32>,
) {
    debug_assert!(radius <= 2);
    let stride = width + 2 * pad;
    out.clear();
    out.resize(width * height, 0);
    let mut shifts = [0isize; 24];
    let mut nbits = 0usize;
    for (dy, dx) in window_offsets(radius) {
        shifts[nbits] = (step as isize * dy) * stride as isize + step as isize * dx;
        nbits += 1;
    }
    let shifts = &shifts[..nbits];

    let eval_row = |y: usize, dst: &mut [u32]| {
        let centre_at = (y + pad) * stride + pad;
        let centre = &padded[centre_at..centre_at + width];
        let mut x = 0usize;
        while x + 16 <= width {
            let mut acc = [0u32; 16];
            let c: [u8; 16] = centre[x..x + 16].try_into().unwrap_or([0; 16]);
            for (bit, &shift) in shifts.iter().enumerate() {
                let nb_start = (centre_at as isize + shift) as usize + x;
                let nb = &padded[nb_start..nb_start + 16];
                let mask = 1u32 << bit;
                for k in 0..16 {
                    if nb[k] < c[k] {
                        acc[k] |= mask;
                    }
                }
            }
            dst[x..x + 16].copy_from_slice(&acc);
            x += 16;
        }
        for (k, d) in dst[x..width].iter_mut().enumerate() {
            let px = x + k;
            let c = centre[px];
            let mut word = 0u32;
            for (bit, &shift) in shifts.iter().enumerate() {
                let nb = padded[(centre_at as isize + shift) as usize + px];
                if nb < c {
                    word |= 1u32 << bit;
                }
            }
            *d = word;
        }
    };

    #[cfg(feature = "rayon")]
    if width * height >= 8_000 && rayon::current_num_threads() > 1 {
        use rayon::prelude::*;
        let band_rows = height.div_ceil(rayon::current_num_threads() * 2).max(16);
        out.par_chunks_mut(band_rows * width)
            .enumerate()
            .for_each(|(b, chunk)| {
                let y0 = b * band_rows;
                for (dy, dst) in chunk.chunks_mut(width).enumerate() {
                    eval_row(y0 + dy, dst);
                }
            });
        return;
    }
    for (y, dst) in out.chunks_mut(width).enumerate() {
        eval_row(y, dst);
    }
}

/// The pixels a census chunk computes at once (see
/// [`census_distances_scalar`]).
const CHUNK: usize = 16;

/// The census Hamming distance per pixel of a padded warped image against
/// the reference's census byte planes ([`census_planes`]), into `out`: the number
/// of differing bits, `bits` where `seen` is zero. Only the pixels of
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
    seen: &[u8],
    bits: u16,
    spans: &RowSpans,
    rows: core::ops::Range<usize>,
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
    let shifts = &shifts[..count];
    let plane_len = width * height;
    // A span is computed in chunks of CHUNK pixels from its start, the last
    // one ending at the span's end (it may start before the span, inside the
    // row); a row narrower than a chunk goes pixel by pixel. Only the span's
    // own pixels are written.
    for y in rows {
        let centre_row = (y + radius) * stride + radius;
        for &(sx0, sx1) in spans.row(y) {
            if width < CHUNK {
                for x in sx0..sx1 {
                    let sum = census_sums::<1>(
                        reference,
                        padded,
                        shifts,
                        plane_len,
                        centre_row,
                        y * width,
                        x,
                    );
                    let at = y * width + x;
                    write_distances(&mut out[at..at + 1], &seen[at..at + 1], bits, &sum);
                }
                continue;
            }
            let mut x = sx0;
            while x < sx1 {
                let start = if x + CHUNK <= sx1 {
                    x
                } else {
                    sx1.max(CHUNK) - CHUNK
                };
                let args = (reference, padded, stride, plane_len, centre_row);
                let sum = match radius {
                    1 => census_chunk::<1>(args, y * width, start),
                    2 => census_chunk::<2>(args, y * width, start),
                    _ => census_chunk::<3>(args, y * width, start),
                };
                let to = sx1.min(x + CHUNK);
                let at = y * width;
                write_distances(
                    &mut out[at + x..at + to],
                    &seen[at + x..at + to],
                    bits,
                    &sum[x - start..],
                );
                x += CHUNK;
            }
        }
    }
}

/// The census distances of the `N` pixels from `x` of a row (`centre_row`
/// its first pixel in the padded image, `row` in the reference planes). At
/// most 48 bits per census, so a byte per sum is exact.
#[inline(always)]
fn census_sums<const N: usize>(
    reference: &[u8],
    padded: &[u8],
    shifts: &[isize],
    plane_len: usize,
    centre_row: usize,
    row: usize,
    x: usize,
) -> [u8; N] {
    let centre_at = centre_row + x;
    let centre: &[u8; N] = padded[centre_at..][..N].try_into().unwrap();
    let mut sum = [0u8; N];
    let mut byte = [0u8; N];
    for (bit, &shift) in shifts.iter().enumerate() {
        let neighbour: &[u8; N] = padded[(centre_at as isize + shift) as usize..][..N]
            .try_into()
            .unwrap();
        for i in 0..N {
            byte[i] = (byte[i] << 1) | u8::from(neighbour[i] < centre[i]);
        }
        if bit % 8 == 7 {
            let refs: &[u8; N] = reference[(bit / 8) * plane_len + row + x..][..N]
                .try_into()
                .unwrap();
            for i in 0..N {
                sum[i] += (refs[i] ^ byte[i]).count_ones() as u8;
            }
        }
    }
    sum
}

/// [`census_sums`] of a chunk, for the census radius `R`: each window row
/// is read once, and the window's columns are offsets into it.
#[inline(always)]
fn census_chunk<const R: usize>(
    (reference, padded, stride, plane_len, centre_row): (&[u8], &[u8], usize, usize, usize),
    row: usize,
    x: usize,
) -> [u8; CHUNK] {
    let centre_at = centre_row + x;
    let centre: &[u8; CHUNK] = padded[centre_at..][..CHUNK].try_into().unwrap();
    let refs = &reference[row + x..];
    let mut sum = [0u8; CHUNK];
    let mut byte = [0u8; CHUNK];
    let mut bit = 0;
    for dy in 0..=2 * R {
        let line = &padded[centre_at + dy * stride - R * stride - R..][..CHUNK + 2 * R];
        for dx in 0..=2 * R {
            if dy == R && dx == R {
                continue;
            }
            let neighbour: &[u8; CHUNK] = line[dx..dx + CHUNK].try_into().unwrap();
            for i in 0..CHUNK {
                byte[i] = (byte[i] << 1) | u8::from(neighbour[i] < centre[i]);
            }
            if bit % 8 == 7 {
                let refs: &[u8; CHUNK] = refs[(bit / 8) * plane_len..][..CHUNK].try_into().unwrap();
                for i in 0..CHUNK {
                    sum[i] += (refs[i] ^ byte[i]).count_ones() as u8;
                }
            }
            bit += 1;
        }
    }
    sum
}

/// The census sums `sums` into `out`, `bits` where unseen.
#[inline(always)]
fn write_distances(out: &mut [u16], seen: &[u8], bits: u16, sums: &[u8]) {
    for ((d, &a), &s) in out.iter_mut().zip(sums).zip(seen) {
        *d = if s != 0 { u16::from(a) } else { bits };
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

/// The byte planes of a census window of `radius` (see [`census_planes`]):
/// one eighth of its bits, which are always a multiple of 8 (1, 3 or 6).
pub(crate) fn census_bytes(radius: usize) -> usize {
    census_bits(radius) as usize / 8
}

/// Column sums over the `(2 radius + 1)` clamped rows around `y` for the
/// columns `x0 - radius .. x1 + radius` (clamped at `0` and `width - 1`).
/// Splits into clamped left/right borders and a fused interior slice so even
/// full-width spans (`0..width`) vectorize cleanly.
#[inline(always)]
fn box_column_sums(
    src: &[u16],
    width: usize,
    height: usize,
    radius: usize,
    y: usize,
    x0: usize,
    x1: usize,
    cols: &mut Vec<u16>,
) {
    let len = (x1 - x0) + 2 * radius;
    cols.clear();
    cols.resize(len, 0);
    let h = height as isize;
    let pad_l = radius.saturating_sub(x0);
    let pad_r = (x1 + radius).saturating_sub(width);
    let src_x0 = x0.saturating_sub(radius);
    let mid_len = len - pad_l - pad_r;
    let row_base = |dy: isize| (y as isize + dy).clamp(0, h - 1) as usize * width;
    match radius {
        1 => {
            let (b0, b1, b2) = (row_base(-1), row_base(0), row_base(1));
            if pad_l > 0 {
                let lv = src[b0] + src[b1] + src[b2];
                cols[..pad_l].fill(lv);
            }
            let (s0, s1, s2) = (
                &src[b0 + src_x0..][..mid_len],
                &src[b1 + src_x0..][..mid_len],
                &src[b2 + src_x0..][..mid_len],
            );
            let mid = &mut cols[pad_l..pad_l + mid_len];
            for j in 0..mid_len {
                mid[j] = s0[j] + s1[j] + s2[j];
            }
            if pad_r > 0 {
                let last = width - 1;
                let rv = src[b0 + last] + src[b1 + last] + src[b2 + last];
                cols[pad_l + mid_len..].fill(rv);
            }
        }
        2 => {
            let (b0, b1, b2, b3, b4) = (
                row_base(-2),
                row_base(-1),
                row_base(0),
                row_base(1),
                row_base(2),
            );
            if pad_l > 0 {
                let lv = src[b0] + src[b1] + src[b2] + src[b3] + src[b4];
                cols[..pad_l].fill(lv);
            }
            let (s0, s1, s2, s3, s4) = (
                &src[b0 + src_x0..][..mid_len],
                &src[b1 + src_x0..][..mid_len],
                &src[b2 + src_x0..][..mid_len],
                &src[b3 + src_x0..][..mid_len],
                &src[b4 + src_x0..][..mid_len],
            );
            let mid = &mut cols[pad_l..pad_l + mid_len];
            for j in 0..mid_len {
                mid[j] = s0[j] + s1[j] + s2[j] + s3[j] + s4[j];
            }
            if pad_r > 0 {
                let last = width - 1;
                let rv = src[b0 + last]
                    + src[b1 + last]
                    + src[b2 + last]
                    + src[b3 + last]
                    + src[b4 + last];
                cols[pad_l + mid_len..].fill(rv);
            }
        }
        _ => {
            let r = radius as isize;
            for dy in -r..=r {
                let row = row_base(dy);
                if pad_l > 0 {
                    let lv = src[row];
                    for c in &mut cols[..pad_l] {
                        *c += lv;
                    }
                }
                for (c, &v) in cols[pad_l..pad_l + mid_len]
                    .iter_mut()
                    .zip(&src[row + src_x0..][..mid_len])
                {
                    *c += v;
                }
                if pad_r > 0 {
                    let rv = src[row + width - 1];
                    for c in &mut cols[pad_l + mid_len..] {
                        *c += rv;
                    }
                }
            }
        }
    }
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
    cols: &mut Vec<u16>,
    out: &mut Vec<u16>,
) {
    out.resize(width * height, 0);
    for y in 0..height {
        for &(x0, x1) in spans.row(y) {
            let len_out = x1 - x0;
            let dst = &mut out[y * width + x0..][..len_out];
            if radius == 0 {
                dst.copy_from_slice(&src[y * width + x0..y * width + x1]);
                continue;
            }
            box_column_sums(src, width, height, radius, y, x0, x1, cols);
            match radius {
                1 => {
                    let (c0, c1, c2) = (
                        &cols[..len_out],
                        &cols[1..][..len_out],
                        &cols[2..][..len_out],
                    );
                    for j in 0..len_out {
                        dst[j] = c0[j] + c1[j] + c2[j];
                    }
                }
                2 => {
                    let (c0, c1, c2, c3, c4) = (
                        &cols[..len_out],
                        &cols[1..][..len_out],
                        &cols[2..][..len_out],
                        &cols[3..][..len_out],
                        &cols[4..][..len_out],
                    );
                    for j in 0..len_out {
                        dst[j] = c0[j] + c1[j] + c2[j] + c3[j] + c4[j];
                    }
                }
                _ => {
                    dst.fill(0);
                    for k in 0..=2 * radius {
                        for (d, &c) in dst.iter_mut().zip(&cols[k..]) {
                            *d += c;
                        }
                    }
                }
            }
        }
    }
}

/// Exact fixed-point parameters for `((sum * 255 + max_sum / 2) / max_sum)`
/// computed in SIMD without a lookup table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FastScale {
    /// 16-bit unsigned multiply-high:
    /// `(((sum * mul_a + bias_b) as u32 * mul_m) >> 16) >> shift`.
    U16 {
        mul_a: u16,
        bias_b: u16,
        mul_m: u16,
        shift: u8,
    },
    /// 32-bit signed multiply-shift:
    /// `((sum as i32 * mul + bias) >> shift)` for 1/16-bit word-census sums
    /// (`3200..=19200`, all fitting in non-negative `i16`).
    I32 { mul: i32, bias: i32, shift: u8 },
}

impl FastScale {
    /// Returns exact parameters for `max_sum` if they exist, matching
    /// `((s * 255 + max_sum / 2) / max_sum)` for every `s in 0..=max_sum`.
    pub(crate) fn for_max_sum(max_sum: u32) -> Option<Self> {
        let candidate = match max_sum {
            19200 => Self::I32 {
                mul: 111_411,
                bias: 4_198_016,
                shift: 23,
            },
            9600 => Self::I32 {
                mul: 111_411,
                bias: 2_099_008,
                shift: 22,
            },
            6912 => Self::I32 {
                mul: 77_369,
                bias: 1_048_448,
                shift: 21,
            },
            3456 => Self::I32 {
                mul: 77_369,
                bias: 524_224,
                shift: 20,
            },
            3200 => Self::I32 {
                mul: 83_558,
                bias: 525_440,
                shift: 20,
            },
            1200 => Self::U16 {
                mul_a: 17,
                bias_b: 40,
                mul_m: 26215,
                shift: 5,
            },
            1152 => Self::U16 {
                mul_a: 15,
                bias_b: 34,
                mul_m: 61895,
                shift: 6,
            },
            600 => Self::U16 {
                mul_a: 17,
                bias_b: 20,
                mul_m: 3277,
                shift: 1,
            },
            432 => Self::U16 {
                mul_a: 85,
                bias_b: 72,
                mul_m: 3641,
                shift: 3,
            },
            300 => Self::U16 {
                mul_a: 17,
                bias_b: 10,
                mul_m: 3277,
                shift: 0,
            },
            216 => Self::U16 {
                mul_a: 7,
                bias_b: 3,
                mul_m: 11053,
                shift: 0,
            },
            _ => return None,
        };
        Some(candidate)
    }

    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
    #[inline(always)]
    pub(crate) fn apply_scalar(self, sum: i16) -> i16 {
        match self {
            Self::U16 {
                mul_a,
                bias_b,
                mul_m,
                shift,
            } => {
                let num = u32::from(sum as u16) * u32::from(mul_a) + u32::from(bias_b);
                (((num * u32::from(mul_m)) >> 16) >> shift) as i16
            }
            Self::I32 { mul, bias, shift } => ((i32::from(sum) * mul + bias) >> shift) as i16,
        }
    }
}

/// Fused box-sum + scale + `k`-best ascending merge (`!keep_all` path).
/// Returns `true` when handled in SIMD without touching `boxed`/`carry`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn box_merge_best(
    src: &[u16],
    width: usize,
    height: usize,
    radius: usize,
    spans: &RowSpans,
    cols_i16: &mut Vec<i16>,
    seen: &[u8],
    fast_scale: Option<FastScale>,
    unseen_list: i16,
    k: usize,
    counts: &mut [u8],
    best: &mut [i16],
) -> bool {
    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
    if (radius == 1 || radius == 2)
        && k >= 1
        && let Some(fs) = fast_scale
    {
        crate::vector::box_merge_best(
            src,
            width,
            height,
            radius,
            spans,
            cols_i16,
            seen,
            fs,
            unseen_list,
            k,
            counts,
            best,
        );
        return true;
    }
    let _ = (
        src,
        width,
        height,
        radius,
        spans,
        cols_i16,
        seen,
        fast_scale,
        unseen_list,
        k,
        counts,
        best,
    );
    false
}

/// The keep-all merge of the box sums (see [`box_span_sums`]) into the
/// per-pixel mean: over the `spans`, each pixel's box sum `s` is looked up in
/// `scale`, and where `seen` is non-zero the sum joins `mean` and the count
/// goes up by one. The same values as [`box_span_sums`] followed by that
/// merge, without the sums array. `cols` is scratch.
#[allow(clippy::too_many_arguments)]
pub(crate) fn box_merge_seen(
    src: &[u16],
    width: usize,
    height: usize,
    radius: usize,
    spans: &RowSpans,
    cols: &mut Vec<u16>,
    cols_i16: &mut Vec<i16>,
    seen: &[u8],
    scale: &[u16],
    fast_scale: Option<FastScale>,
    counts: &mut [u8],
    mean: &mut [i16],
) {
    #[cfg(any(feature = "simd", feature = "x86", feature = "neon"))]
    if (radius == 1 || radius == 2)
        && let Some(fs) = fast_scale
    {
        crate::vector::box_merge_seen(
            src, width, height, radius, spans, cols_i16, seen, fs, counts, mean,
        );
        return;
    }
    let _ = (fast_scale, cols_i16);
    box_merge_seen_scalar(
        src, width, height, radius, spans, cols, seen, scale, counts, mean,
    );
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn box_merge_seen_scalar(
    src: &[u16],
    width: usize,
    height: usize,
    radius: usize,
    spans: &RowSpans,
    cols: &mut Vec<u16>,
    seen: &[u8],
    scale: &[u16],
    counts: &mut [u8],
    mean: &mut [i16],
) {
    for y in 0..height {
        let base = y * width;
        for &(x0, x1) in spans.row(y) {
            let len_out = x1 - x0;
            let range = base + x0..base + x1;
            let seen_row = &seen[range.clone()];
            let counts_row = &mut counts[range.clone()];
            let mean_row = &mut mean[range.clone()];
            match radius {
                0 => {
                    let src_row = &src[range];
                    for j in 0..len_out {
                        let is_seen = seen_row[j];
                        counts_row[j] += is_seen;
                        if is_seen != 0 {
                            mean_row[j] += scale[usize::from(src_row[j])] as i16;
                        }
                    }
                }
                1 => {
                    box_column_sums(src, width, height, 1, y, x0, x1, cols);
                    let (c0, c1, c2) = (
                        &cols[..len_out],
                        &cols[1..][..len_out],
                        &cols[2..][..len_out],
                    );
                    for j in 0..len_out {
                        let is_seen = seen_row[j];
                        counts_row[j] += is_seen;
                        if is_seen != 0 {
                            let sum = c0[j] + c1[j] + c2[j];
                            mean_row[j] += scale[usize::from(sum)] as i16;
                        }
                    }
                }
                2 => {
                    box_column_sums(src, width, height, 2, y, x0, x1, cols);
                    let (c0, c1, c2, c3, c4) = (
                        &cols[..len_out],
                        &cols[1..][..len_out],
                        &cols[2..][..len_out],
                        &cols[3..][..len_out],
                        &cols[4..][..len_out],
                    );
                    for j in 0..len_out {
                        let is_seen = seen_row[j];
                        counts_row[j] += is_seen;
                        if is_seen != 0 {
                            let sum = c0[j] + c1[j] + c2[j] + c3[j] + c4[j];
                            mean_row[j] += scale[usize::from(sum)] as i16;
                        }
                    }
                }
                _ => {
                    box_column_sums(src, width, height, radius, y, x0, x1, cols);
                    for j in 0..len_out {
                        let is_seen = seen_row[j];
                        counts_row[j] += is_seen;
                        if is_seen != 0 {
                            let mut sum = 0u16;
                            for k in 0..=2 * radius {
                                sum += cols[j + k];
                            }
                            mean_row[j] += scale[usize::from(sum)] as i16;
                        }
                    }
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
        crate::accel::conform_scalar(&["eidos.depth.census_transform"], || {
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
        });
    }
}
