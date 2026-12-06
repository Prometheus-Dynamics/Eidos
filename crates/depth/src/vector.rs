//! The vector kernels of the plane sweep, on eidos-frame's vector layer:
//! AVX2 or SSE2 (runtime detected) on x86, NEON on AArch64, `wide` or
//! portable arrays otherwise. Every kernel is integer arithmetic and returns
//! what its scalar counterpart returns, bit for bit; only the speed differs.
//!
//! Compiled with the `simd`, `x86` or `neon` feature; the default build runs
//! the scalar kernels in `census` and `sweep`.

use alloc::vec::Vec;

use eidos_frame::vector::{I16x, Lane1, MAX_LANES, U8Kernel, U8x, dispatch};

use crate::census::FastScale;
use crate::sgm::{BandRows, Bands, Directions, SgmPaths};
use crate::sweep::spans::RowSpans;

/// The census distances of the pixels of `spans`, the scalar
/// `census::census_distances_scalar` result bit for bit.
pub(crate) fn census_distances(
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
    struct Run<'a> {
        reference: &'a [u8],
        padded: &'a [u8],
        width: usize,
        height: usize,
        plane_len: usize,
        radius: usize,
        stride: usize,
        seen: &'a [u8],
        bits: u16,
        spans: &'a RowSpans,
        rows: core::ops::Range<usize>,
        out: &'a mut [u16],
    }
    impl U8Kernel for Run<'_> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            match self.radius {
                1 => census_rows::<V, 1>(
                    self.reference,
                    self.padded,
                    self.width,
                    self.height,
                    self.plane_len,
                    self.stride,
                    self.seen,
                    self.bits,
                    self.spans,
                    self.rows,
                    self.out,
                ),
                2 => census_rows::<V, 2>(
                    self.reference,
                    self.padded,
                    self.width,
                    self.height,
                    self.plane_len,
                    self.stride,
                    self.seen,
                    self.bits,
                    self.spans,
                    self.rows,
                    self.out,
                ),
                _ => census_rows::<V, 3>(
                    self.reference,
                    self.padded,
                    self.width,
                    self.height,
                    self.plane_len,
                    self.stride,
                    self.seen,
                    self.bits,
                    self.spans,
                    self.rows,
                    self.out,
                ),
            }
        }
    }
    let _ = dispatch(Run {
        reference,
        padded,
        width,
        height,
        plane_len: width * height,
        radius,
        stride,
        seen,
        bits,
        spans,
        rows,
        out: out.as_mut_slice(),
    });
}

/// Evaluates `census_distances` for a compile-time census radius `R` over all
/// rows and spans inside a single SIMD dispatch.
#[inline(always)]
fn census_rows<V: U8x, const R: usize>(
    reference: &[u8],
    padded: &[u8],
    width: usize,
    height: usize,
    plane_len: usize,
    stride: usize,
    seen: &[u8],
    bits: u16,
    spans: &RowSpans,
    rows: core::ops::Range<usize>,
    out: &mut [u16],
) {
    let narrow = V::LANES > width;
    let guarded = padded.len() >= stride * (height + 2 * R) + V::LANES;
    for y in rows {
        let centre_row = (y + R) * stride + R;
        let row_base = y * width;
        for &(x0, x1) in spans.row(y) {
            if narrow {
                for x in x0..x1 {
                    let acc = census_chunk_vec::<Lane1, R>(
                        reference,
                        padded,
                        stride,
                        plane_len,
                        centre_row + x,
                        row_base + x,
                        false,
                    );
                    let index = row_base + x;
                    let mut lane = [0u8; 1];
                    acc.store(&mut lane);
                    out[index] = if seen[index] != 0 {
                        u16::from(lane[0])
                    } else {
                        bits
                    };
                }
                continue;
            }
            let zero = V::splat(0);
            let unseen = V::splat(bits as u8);
            let mut x = x0;
            while x + V::LANES <= x1 {
                let ref_at = row_base + x;
                let acc = census_chunk_vec::<V, R>(
                    reference,
                    padded,
                    stride,
                    plane_len,
                    centre_row + x,
                    ref_at,
                    guarded,
                );
                let is_seen = V::load(&seen[ref_at..]).gt_mask(zero);
                V::select(is_seen, acc, unseen).store_u16(&mut out[ref_at..]);
                x += V::LANES;
            }
            if x < x1 {
                let start = x1.max(V::LANES) - V::LANES;
                let acc = census_chunk_vec::<V, R>(
                    reference,
                    padded,
                    stride,
                    plane_len,
                    centre_row + start,
                    row_base + start,
                    guarded,
                );
                let mut lanes = [0u8; MAX_LANES];
                acc.store(&mut lanes);
                for at in x..x1 {
                    let index = row_base + at;
                    out[index] = if seen[index] != 0 {
                        u16::from(lanes[at - start])
                    } else {
                        bits
                    };
                }
            }
        }
    }
}

/// Computes the census Hamming distance of `V::LANES` pixels starting at
/// `centre_at` (padded) / `ref_at` (reference) for radius `R` (1, 2 or 3).
/// Each window row loads two adjacent vectors and extracts the `2 * R + 1`
/// column shifts with `concat_shift`, packs 8 comparison masks into a byte via
/// `pack_mask_bits`, XORs against the reference byte plane, and accumulates
/// `popcount`.
#[inline(always)]
fn census_chunk_vec<V: U8x, const R: usize>(
    reference: &[u8],
    padded: &[u8],
    stride: usize,
    plane_len: usize,
    centre_at: usize,
    ref_at: usize,
    guarded: bool,
) -> V {
    let centre = V::load(&padded[centre_at..]);
    let mut acc = V::splat(0);
    let mut masks = [centre; 8];
    let mut m_idx = 0usize;
    let mut plane = 0usize;
    // Macro (not closure) so AVX2/NEON intrinsics inline inside `dispatch`'s
    // `#[target_feature]` entry instead of emitting out-of-line calls.
    macro_rules! push {
        ($m:expr) => {{
            masks[m_idx] = $m;
            m_idx += 1;
            if m_idx == 8 {
                let byte = V::pack_mask_bits(masks);
                let r = V::load(&reference[plane * plane_len + ref_at..]);
                acc = acc.saturating_add(r.xor(byte).popcount());
                plane += 1;
                m_idx = 0;
            }
        }};
    }
    let use_shift = V::LANES >= 2 * R && guarded;
    for dy in 0..=2 * R {
        let row_at = centre_at + dy * stride - R * stride - R;
        if use_shift {
            let w0 = V::load(&padded[row_at..]);
            let w1 = V::load(&padded[row_at + V::LANES..]);
            match R {
                1 => {
                    push!(centre.gt_mask(w0));
                    if dy != 1 {
                        push!(centre.gt_mask(V::concat_shift::<1>(w0, w1)));
                    }
                    push!(centre.gt_mask(V::concat_shift::<2>(w0, w1)));
                }
                2 => {
                    push!(centre.gt_mask(w0));
                    push!(centre.gt_mask(V::concat_shift::<1>(w0, w1)));
                    if dy != 2 {
                        push!(centre.gt_mask(V::concat_shift::<2>(w0, w1)));
                    }
                    push!(centre.gt_mask(V::concat_shift::<3>(w0, w1)));
                    push!(centre.gt_mask(V::concat_shift::<4>(w0, w1)));
                }
                _ => {
                    push!(centre.gt_mask(w0));
                    push!(centre.gt_mask(V::concat_shift::<1>(w0, w1)));
                    push!(centre.gt_mask(V::concat_shift::<2>(w0, w1)));
                    if dy != 3 {
                        push!(centre.gt_mask(V::concat_shift::<3>(w0, w1)));
                    }
                    push!(centre.gt_mask(V::concat_shift::<4>(w0, w1)));
                    push!(centre.gt_mask(V::concat_shift::<5>(w0, w1)));
                    push!(centre.gt_mask(V::concat_shift::<6>(w0, w1)));
                }
            }
        } else {
            for dx in 0..=2 * R {
                if dy == R && dx == R {
                    continue;
                }
                push!(centre.gt_mask(V::load(&padded[row_at + dx..])));
            }
        }
    }
    acc
}

/// [`crate::sgm::aggregate_band_rows_scalar`] on the vector lanes (see
/// `BandRows::row_lanes`): the same sums, byte for byte.
pub(crate) fn aggregate_band_rows(
    cost: &[u8],
    bands: &Bands<'_>,
    width: usize,
    height: usize,
    paths: SgmPaths,
    p1: i32,
    p2: i32,
    rows: &mut BandRows,
    sums: &mut Vec<i16>,
    from: usize,
    to: usize,
) {
    struct Job<'a, 'b> {
        cost: &'a [u8],
        bands: &'a Bands<'b>,
        width: usize,
        height: usize,
        directions: Directions,
        p1: i32,
        p2: i32,
        rows: &'a mut BandRows,
        sums: &'a mut Vec<i16>,
        from: usize,
        to: usize,
    }
    impl U8Kernel for Job<'_, '_> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            let Job {
                cost,
                bands,
                width,
                height,
                directions,
                p1,
                p2,
                rows,
                sums,
                from,
                to,
            } = self;
            if from == 0 {
                sums.clear();
                sums.resize(bands.total, 0);
            }
            for index in from..to {
                let (forward, i) = if index < height {
                    (true, index)
                } else {
                    (false, index - height)
                };
                if i == 0 {
                    rows.begin(width, bands.stride);
                }
                let y = if forward { i } else { height - 1 - i };
                let prev_y = match (i, forward) {
                    (0, _) => None,
                    (_, true) => Some(y - 1),
                    (_, false) => Some(y + 1),
                };
                rows.row_lanes::<V::I16>(
                    cost, bands, width, y, prev_y, sums, forward, directions, p1, p2, forward,
                );
                rows.finish_row();
            }
        }
    }
    let job = Job {
        cost,
        bands,
        width,
        height,
        directions: paths.directions(),
        p1,
        p2,
        rows,
        sums,
        from,
        to,
    };
    let _ = dispatch(job);
}

/// One list slot of the best-cost merge (see `PlaneSweep::view_cost`) on the
/// lanes of `V`: `best` takes the smaller of itself and `carry`, `carry` the
/// larger. The values are `i16` (the costs are at most 255, the unseen
/// marker `i16::MAX`), so the signed min and max order them as `u16` would.
pub(crate) fn merge_slot(carry: &mut [i16], best: &mut [i16]) {
    struct Job<'a> {
        carry: &'a mut [i16],
        best: &'a mut [i16],
    }
    impl U8Kernel for Job<'_> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            let (carry, best) = (self.carry, self.best);
            let len = carry.len().min(best.len());
            let lanes = <V::I16 as I16x>::LANES;
            let full = len / lanes * lanes;
            for (c, b) in carry[..full]
                .chunks_exact_mut(lanes)
                .zip(best[..full].chunks_exact_mut(lanes))
            {
                let (cv, bv) = (<V::I16 as I16x>::load(c), <V::I16 as I16x>::load(b));
                cv.min(bv).store(b);
                cv.max(bv).store(c);
            }
            for (c, b) in carry[full..len].iter_mut().zip(&mut best[full..len]) {
                let low = (*c).min(*b);
                *c = (*c).max(*b);
                *b = low;
            }
        }
    }
    let _ = dispatch(Job { carry, best });
}

/// Vectorised [`crate::census::box_merge_seen`] for `radius` 1 or 2 with exact
/// fixed-point scaling (`FastScale`): bit-identical to the scalar LUT merge.
#[allow(clippy::too_many_arguments)]
pub(crate) fn box_merge_seen(
    src: &[u16],
    width: usize,
    height: usize,
    radius: usize,
    spans: &RowSpans,
    cols: &mut Vec<i16>,
    seen: &[u8],
    fast_scale: FastScale,
    counts: &mut [u8],
    mean: &mut [i16],
) {
    struct Job<'a> {
        src: &'a [u16],
        width: usize,
        height: usize,
        radius: usize,
        spans: &'a RowSpans,
        cols: &'a mut Vec<i16>,
        seen: &'a [u8],
        fast_scale: FastScale,
        counts: &'a mut [u8],
        mean: &'a mut [i16],
    }
    impl U8Kernel for Job<'_> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            box_merge_seen_lanes::<V::I16>(
                self.src,
                self.width,
                self.height,
                self.radius,
                self.spans,
                self.cols,
                self.seen,
                self.fast_scale,
                self.counts,
                self.mean,
            );
        }
    }
    let _ = dispatch(Job {
        src,
        width,
        height,
        radius,
        spans,
        cols,
        seen,
        fast_scale,
        counts,
        mean,
    });
}

#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn box_merge_seen_lanes<V: I16x>(
    src: &[u16],
    width: usize,
    height: usize,
    radius: usize,
    spans: &RowSpans,
    cols: &mut Vec<i16>,
    seen: &[u8],
    fs: FastScale,
    counts: &mut [u8],
    mean: &mut [i16],
) {
    let lanes = V::LANES;
    let h = height as isize;
    let va = V::splat(fs.mul_a as i16);
    let vb = V::splat(fs.bias_b as i16);
    let vm = V::splat(fs.mul_m as i16);
    let zero = V::splat(0);
    for y in 0..height {
        let base = y * width;
        let row_spans = spans.row(y);
        if row_spans.is_empty() {
            continue;
        }
        for &(x0, x1) in row_spans {
            let len_out = x1 - x0;
            let len = len_out + 2 * radius;
            cols.clear();
            cols.resize(len, 0);
            let pad_l = radius.saturating_sub(x0);
            let pad_r = (x1 + radius).saturating_sub(width);
            let src_x0 = x0.saturating_sub(radius);
            let mid_len = len - pad_l - pad_r;
            let row_base = |dy: isize| (y as isize + dy).clamp(0, h - 1) as usize * width;
            if radius == 2 {
                let (b0, b1, b2, b3, b4) = (
                    row_base(-2),
                    row_base(-1),
                    row_base(0),
                    row_base(1),
                    row_base(2),
                );
                if pad_l > 0 {
                    let lv = (src[b0] + src[b1] + src[b2] + src[b3] + src[b4]) as i16;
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
                let mut j = 0usize;
                while j + lanes <= mid_len {
                    V::load_u16(&s0[j..])
                        .wrapping_add(V::load_u16(&s1[j..]))
                        .wrapping_add(V::load_u16(&s2[j..]))
                        .wrapping_add(V::load_u16(&s3[j..]))
                        .wrapping_add(V::load_u16(&s4[j..]))
                        .store(&mut mid[j..]);
                    j += lanes;
                }
                for j in j..mid_len {
                    mid[j] = (s0[j] + s1[j] + s2[j] + s3[j] + s4[j]) as i16;
                }
                if pad_r > 0 {
                    let last = width - 1;
                    let rv = (src[b0 + last]
                        + src[b1 + last]
                        + src[b2 + last]
                        + src[b3 + last]
                        + src[b4 + last]) as i16;
                    cols[pad_l + mid_len..].fill(rv);
                }
            } else {
                let (b0, b1, b2) = (row_base(-1), row_base(0), row_base(1));
                if pad_l > 0 {
                    let lv = (src[b0] + src[b1] + src[b2]) as i16;
                    cols[..pad_l].fill(lv);
                }
                let (s0, s1, s2) = (
                    &src[b0 + src_x0..][..mid_len],
                    &src[b1 + src_x0..][..mid_len],
                    &src[b2 + src_x0..][..mid_len],
                );
                let mid = &mut cols[pad_l..pad_l + mid_len];
                let mut j = 0usize;
                while j + lanes <= mid_len {
                    V::load_u16(&s0[j..])
                        .wrapping_add(V::load_u16(&s1[j..]))
                        .wrapping_add(V::load_u16(&s2[j..]))
                        .store(&mut mid[j..]);
                    j += lanes;
                }
                for j in j..mid_len {
                    mid[j] = (s0[j] + s1[j] + s2[j]) as i16;
                }
                if pad_r > 0 {
                    let last = width - 1;
                    let rv = (src[b0 + last] + src[b1 + last] + src[b2 + last]) as i16;
                    cols[pad_l + mid_len..].fill(rv);
                }
            }
            let range = base + x0..base + x1;
            let seen_row = &seen[range.clone()];
            let counts_row = &mut counts[range.clone()];
            let mean_row = &mut mean[range];
            let mut j = 0usize;
            while j + lanes <= len_out {
                let sum_v = if radius == 2 {
                    V::load(&cols[j..])
                        .wrapping_add(V::load(&cols[j + 1..]))
                        .wrapping_add(V::load(&cols[j + 2..]))
                        .wrapping_add(V::load(&cols[j + 3..]))
                        .wrapping_add(V::load(&cols[j + 4..]))
                } else {
                    V::load(&cols[j..])
                        .wrapping_add(V::load(&cols[j + 1..]))
                        .wrapping_add(V::load(&cols[j + 2..]))
                };
                let num = sum_v.wrapping_mul(va).wrapping_add(vb);
                let hi = num.mul_high_unsigned(vm);
                let scaled = match fs.shift {
                    0 => hi,
                    1 => hi.shr_logical::<1>(),
                    3 => hi.shr_logical::<3>(),
                    _ => hi.shr_logical::<5>(),
                };
                let seen_v = V::load_u8(&seen_row[j..]);
                let mask = seen_v.gt_mask(zero);
                let masked = scaled.and(mask);
                V::load(&mean_row[j..])
                    .wrapping_add(masked)
                    .store(&mut mean_row[j..]);
                for k in 0..lanes {
                    counts_row[j + k] += seen_row[j + k];
                }
                j += lanes;
            }
            for k in j..len_out {
                let is_seen = seen_row[k];
                counts_row[k] += is_seen;
                if is_seen != 0 {
                    let sum = if radius == 2 {
                        cols[k] + cols[k + 1] + cols[k + 2] + cols[k + 3] + cols[k + 4]
                    } else {
                        cols[k] + cols[k + 1] + cols[k + 2]
                    };
                    let num = u32::from(sum as u16) * u32::from(fs.mul_a) + u32::from(fs.bias_b);
                    let scaled = ((num * u32::from(fs.mul_m)) >> 16) >> fs.shift;
                    mean_row[k] += scaled as i16;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::census::{MAX_CENSUS_RADIUS, census_bits, census_distances_scalar, pad_into};

    /// A pseudo-random byte stream (xorshift).
    fn noise(seed: &mut u64) -> u8 {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        (*seed >> 24) as u8
    }

    #[test]
    fn merge_matches_scalar() {
        crate::accel::conform_all(
            &[
                ("eidos.depth.plane_sweep", daedalus_accel::Backend::Neon32),
                ("eidos.depth.plane_sweep", daedalus_accel::Backend::Rvv),
                ("eidos.depth.plane_sweep", daedalus_accel::Backend::Neon64),
                ("eidos.depth.plane_sweep", daedalus_accel::Backend::X86Avx2),
                ("eidos.depth.plane_sweep", daedalus_accel::Backend::X86Sse2),
            ],
            || {
                let mut seed = 0x0bad_5eed_1234_5678u64;
                for len in (1usize..=70).chain([127, 128, 129, 1001]) {
                    let carry0: Vec<i16> = (0..len)
                        .map(|_| {
                            if noise(&mut seed) & 7 == 0 {
                                i16::MAX
                            } else {
                                i16::from(noise(&mut seed))
                            }
                        })
                        .collect();
                    let best0: Vec<i16> = (0..len)
                        .map(|_| {
                            if noise(&mut seed) & 3 == 0 {
                                i16::MAX
                            } else {
                                i16::from(noise(&mut seed))
                            }
                        })
                        .collect();
                    let (mut ca, mut ba) = (carry0.clone(), best0.clone());
                    for (b, c) in ba.iter_mut().zip(ca.iter_mut()) {
                        let low = (*c).min(*b);
                        *c = (*c).max(*b);
                        *b = low;
                    }
                    let (mut cb, mut bb) = (carry0, best0);
                    merge_slot(&mut cb, &mut bb);
                    assert_eq!((ca, ba), (cb, bb), "merge len {len}");
                }
            },
        );
    }

    #[test]
    fn census_distances_match_scalar() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.depth.census_transform",
                    daedalus_accel::Backend::Neon32,
                ),
                ("eidos.depth.census_transform", daedalus_accel::Backend::Rvv),
                (
                    "eidos.depth.census_transform",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.depth.census_transform",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.depth.census_transform",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                let mut seed = 0x9e37_79b9_7f4a_7c15u64;
                for &(width, height, tile) in &[
                    (37usize, 19usize, 16usize),
                    (64, 40, 16),
                    (16, 3, 16),
                    (5, 7, 16),
                ] {
                    for radius in 1..=MAX_CENSUS_RADIUS {
                        let image: Vec<u8> =
                            (0..width * height).map(|_| noise(&mut seed)).collect();
                        let mut padded = Vec::new();
                        pad_into(&image, width, height, radius, &mut padded);
                        let planes = census_bits(radius) as usize;
                        // The byte planes built bit by bit from the image (the
                        // window's neighbour 8 b + j at bit 7 - j of plane b).
                        let mut reference = vec![0u8; planes / 8 * width * height];
                        for (plane, (dy, dx)) in (-(radius as isize)..=radius as isize)
                            .flat_map(|dy| {
                                (-(radius as isize)..=radius as isize).map(move |dx| (dy, dx))
                            })
                            .filter(|&(dy, dx)| dy != 0 || dx != 0)
                            .enumerate()
                        {
                            for y in 0..height {
                                for x in 0..width {
                                    let c = image[y * width + x];
                                    let n = image[(y as isize + dy).clamp(0, height as isize - 1)
                                        as usize
                                        * width
                                        + (x as isize + dx).clamp(0, width as isize - 1) as usize];
                                    reference[((plane / 8) * height + y) * width + x] |=
                                        u8::from(n < c) << (7 - plane % 8);
                                }
                            }
                        }
                        let mut planar = Vec::new();
                        crate::census::census_planes(&padded, width, height, radius, &mut planar);
                        assert_eq!(planar, reference, "byte planes {width}x{height} r{radius}");
                        let tiles_x = width.div_ceil(tile);
                        let tiles_y = height.div_ceil(tile);
                        let tile_on: Vec<bool> = (0..tiles_x * tiles_y)
                            .map(|_| noise(&mut seed) & 1 == 1)
                            .collect();
                        let mut spans = RowSpans::default();
                        spans.set_tiles(&tile_on, tiles_x, tile, width, height);
                        let seen: Vec<u8> = (0..width * height)
                            .map(|_| u8::from(noise(&mut seed) & 3 != 0))
                            .collect();
                        let bits = planes as u16;
                        let mut scalar_out = vec![7u16; width * height];
                        let mut vector_out = vec![7u16; width * height];
                        census_distances_scalar(
                            &reference,
                            &padded,
                            width,
                            height,
                            radius,
                            &seen,
                            bits,
                            &spans,
                            0..height,
                            &mut scalar_out,
                        );
                        census_distances(
                            &reference,
                            &padded,
                            width,
                            height,
                            radius,
                            &seen,
                            bits,
                            &spans,
                            0..height,
                            &mut vector_out,
                        );
                        assert_eq!(scalar_out, vector_out, "{width}x{height} radius {radius}");
                    }
                }
            },
        );
    }

    #[test]
    fn box_merge_seen_matches_scalar() {
        crate::accel::conform_all(
            &[
                ("eidos.depth.plane_sweep", daedalus_accel::Backend::Neon32),
                ("eidos.depth.plane_sweep", daedalus_accel::Backend::Rvv),
                ("eidos.depth.plane_sweep", daedalus_accel::Backend::Neon64),
                ("eidos.depth.plane_sweep", daedalus_accel::Backend::X86Avx2),
                ("eidos.depth.plane_sweep", daedalus_accel::Backend::X86Sse2),
            ],
            || {
                let mut seed = 0x9e37_79b9_7f4a_7c15u64;
                for &(radius, max_sum) in &[(2usize, 1200u32), (2, 600), (1, 432), (1, 300)] {
                    let fs = FastScale::for_max_sum(max_sum).expect("fast scale");
                    let scale: Vec<u16> = (0..=max_sum)
                        .map(|s| ((s * 255 + max_sum / 2) / max_sum) as u16)
                        .collect();
                    let max_val = max_sum / ((2 * radius as u32 + 1).pow(2));
                    for &(width, height) in &[(64usize, 40usize), (37, 19), (15, 7)] {
                        let src: Vec<u16> = (0..width * height)
                            .map(|_| u16::from(noise(&mut seed)) % (max_val as u16 + 1))
                            .collect();
                        let seen: Vec<u8> = (0..width * height)
                            .map(|_| u8::from(noise(&mut seed) & 3 != 0))
                            .collect();
                        let tiles_x = width.div_ceil(16);
                        let tiles_y = height.div_ceil(16);
                        let tile_on: Vec<bool> = (0..tiles_x * tiles_y)
                            .map(|_| noise(&mut seed) & 1 == 1)
                            .collect();
                        let mut spans = RowSpans::default();
                        spans.set_tiles(&tile_on, tiles_x, 16, width, height);
                        let mut counts_s = vec![1u8; width * height];
                        let mut counts_v = counts_s.clone();
                        let mut mean_s: Vec<i16> = (0..width * height)
                            .map(|_| i16::from(noise(&mut seed)))
                            .collect();
                        let mut mean_v = mean_s.clone();
                        let mut cols_u16 = Vec::new();
                        let mut cols_i16 = Vec::new();
                        crate::census::box_merge_seen_scalar(
                            &src,
                            width,
                            height,
                            radius,
                            &spans,
                            &mut cols_u16,
                            &seen,
                            &scale,
                            &mut counts_s,
                            &mut mean_s,
                        );
                        box_merge_seen(
                            &src,
                            width,
                            height,
                            radius,
                            &spans,
                            &mut cols_i16,
                            &seen,
                            fs,
                            &mut counts_v,
                            &mut mean_v,
                        );
                        assert_eq!(
                            counts_s, counts_v,
                            "counts {width}x{height} r{radius} max{max_sum}"
                        );
                        assert_eq!(
                            mean_s, mean_v,
                            "mean {width}x{height} r{radius} max{max_sum}"
                        );
                    }
                }
            },
        );
    }
}
