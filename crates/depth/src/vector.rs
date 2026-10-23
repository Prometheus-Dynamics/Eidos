//! The vector kernels of the plane sweep, on eidos-frame's vector layer:
//! AVX2 or SSE2 (runtime detected) on x86, NEON on AArch64, `wide` or
//! portable arrays otherwise. Every kernel is integer arithmetic and returns
//! what its scalar counterpart returns, bit for bit; only the speed differs.
//!
//! Compiled with the `simd`, `x86` or `neon` feature; the default build runs
//! the scalar kernels in `census` and `sweep`.

use alloc::vec::Vec;

use eidos_frame::vector::{I16x, Lane1, U8Kernel, U8x, dispatch};

use crate::census::{BoxScratch, MAX_CENSUS_RADIUS, census_bits};
use crate::sgm::{Directions, PathRows, SgmPaths};

/// The census window's neighbours at the largest radius.
const MAX_OFFSETS: usize = (2 * MAX_CENSUS_RADIUS + 1) * (2 * MAX_CENSUS_RADIUS + 1) - 1;

/// The census distances of the pixels of the searched tiles (`tile_on`),
/// the scalar `census::census_distances` result bit for bit.
pub(crate) fn census_distances(
    reference: &[u8],
    padded: &[u8],
    width: usize,
    height: usize,
    radius: usize,
    seen: &[bool],
    bits: u16,
    tile: usize,
    tile_on: &[bool],
    _acc: &mut Vec<u8>,
    out: &mut Vec<u16>,
) {
    let stride = width + 2 * radius;
    out.resize(width * height, 0);
    // The census window as offsets from the centre pixel of the padded image.
    let mut offsets = [0isize; MAX_OFFSETS];
    let r = radius as isize;
    let mut count = 0;
    for dy in -r..=r {
        for dx in -r..=r {
            if dy != 0 || dx != 0 {
                offsets[count] = dy * stride as isize + dx;
                count += 1;
            }
        }
    }
    debug_assert_eq!(count, census_bits(radius) as usize);
    let mut job = CensusJob {
        reference,
        padded,
        width,
        plane_len: width * height,
        radius,
        stride,
        offsets,
        planes: count,
        seen,
        bits,
        out,
        row: 0,
        span: (0, 0),
    };
    let tiles_x = width.div_ceil(tile);
    for y in 0..height {
        job.row = y;
        let on = &tile_on[(y / tile) * tiles_x..][..tiles_x];
        let mut tx = 0;
        while tx < tiles_x {
            if !on[tx] {
                tx += 1;
                continue;
            }
            let first = tx;
            while tx < tiles_x && on[tx] {
                tx += 1;
            }
            job.span = (first * tile, (tx * tile).min(width));
            dispatch_job(&mut job);
        }
    }
}

/// One call's inputs and output; the row and the span of pixels are set per
/// run.
struct CensusJob<'a> {
    reference: &'a [u8],
    padded: &'a [u8],
    width: usize,
    plane_len: usize,
    radius: usize,
    stride: usize,
    offsets: [isize; MAX_OFFSETS],
    planes: usize,
    seen: &'a [bool],
    bits: u16,
    out: &'a mut Vec<u16>,
    row: usize,
    span: (usize, usize),
}

/// Runs the job's span of its row on the best backend: whole registers, then
/// the scalar lane for the rest.
fn dispatch_job(job: &mut CensusJob<'_>) {
    struct Run<'a, 'b>(&'a mut CensusJob<'b>);
    impl U8Kernel for Run<'_, '_> {
        type Output = ();
        fn run<V: U8x>(self) {
            let job = self.0;
            let (x0, x1) = job.span;
            let mut x = x0;
            while x + V::LANES <= x1 {
                job.chunk::<V>(x);
                x += V::LANES;
            }
            while x < x1 {
                job.chunk::<Lane1>(x);
                x += 1;
            }
        }
    }
    let _ = dispatch(Run(job));
}

impl CensusJob<'_> {
    /// The distances of the `V::LANES` pixels from `x` in the job's row.
    #[inline(always)]
    fn chunk<V: U8x>(&mut self, x: usize) {
        let centre = (self.row + self.radius) * self.stride + self.radius + x;
        let ref_at = self.row * self.width + x;
        let centre_lanes = V::load(&self.padded[centre..]);
        let ones = V::splat(1);
        let mut acc = V::splat(0);
        for (plane, &offset) in self.offsets[..self.planes].iter().enumerate() {
            let n = V::load(&self.padded[(centre as isize + offset) as usize..]);
            let r = V::load(&self.reference[plane * self.plane_len + ref_at..]);
            // 1 where the neighbour is darker than the centre (`n < c`).
            let bit = centre_lanes.saturating_sub(n).min(ones);
            acc = acc.saturating_add(r.xor(bit));
        }
        // At most 48 bits per census, so the byte sums are exact.
        let mut lanes = [0u8; 32];
        acc.store(&mut lanes);
        for lane in 0..V::LANES {
            let at = ref_at + lane;
            self.out[at] = if self.seen[at] {
                u16::from(lanes[lane])
            } else {
                self.bits
            };
        }
    }
}

/// [`crate::sgm::aggregate_scalar`] on the vector lanes (`i16`, see
/// `PathRows::row_lanes`): the same sums, byte for byte.
pub(crate) fn aggregate_rows(
    cost: &[u8],
    width: usize,
    height: usize,
    labels: usize,
    paths: SgmPaths,
    p1: i32,
    p2: i32,
    rows: &mut PathRows,
    sums: &mut Vec<i16>,
    from: usize,
    to: usize,
) {
    struct Job<'a> {
        cost: &'a [u8],
        width: usize,
        height: usize,
        labels: usize,
        directions: Directions,
        p1: i32,
        p2: i32,
        rows: &'a mut PathRows,
        sums: &'a mut Vec<i16>,
        from: usize,
        to: usize,
    }
    impl U8Kernel for Job<'_> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            let Job {
                cost,
                width,
                height,
                labels,
                directions,
                p1,
                p2,
                rows,
                sums,
                from,
                to,
            } = self;
            let row_len = width * labels;
            if from == 0 {
                sums.clear();
                sums.resize(row_len * height, 0);
            }
            for index in from..to {
                let (forward, i) = if index < height {
                    (true, index)
                } else {
                    (false, index - height)
                };
                if i == 0 {
                    rows.begin(width, labels);
                }
                let y = if forward { i } else { height - 1 - i };
                let range = y * row_len..(y + 1) * row_len;
                rows.row_lanes::<V::I16>(
                    &cost[range.clone()],
                    &mut sums[range],
                    forward,
                    directions,
                    p1,
                    p2,
                );
                rows.next_row();
            }
        }
    }
    let job = Job {
        cost,
        width,
        height,
        labels,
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

/// The `(2 radius + 1)^2` box sums of a tight `width x height` map of values
/// at most `i16::MAX / (2 radius + 1)^2` (census distances are at most 48),
/// on the lanes of `V` (see `census::box_sum_scalar`): each row is summed
/// over its window across the padded row, then the rows over the window's
/// height, both in whole registers with the scalar ends.
pub(crate) fn box_sum(
    src: &[u16],
    width: usize,
    height: usize,
    radius: usize,
    scratch: &mut BoxScratch,
    out: &mut Vec<u16>,
) {
    out.clear();
    out.resize(width * height, 0);
    if radius == 0 {
        out.copy_from_slice(&src[..width * height]);
        return;
    }
    let side = 2 * radius + 1;
    debug_assert!(src.iter().all(|&v| usize::from(v) * side * side <= 0x7FFF));
    let _ = dispatch(BoxJob {
        src,
        width,
        height,
        radius,
        scratch,
        out,
    });
}

/// One box sum's inputs and output (see [`box_sum`]).
struct BoxJob<'a> {
    src: &'a [u16],
    width: usize,
    height: usize,
    radius: usize,
    scratch: &'a mut BoxScratch,
    out: &'a mut Vec<u16>,
}

impl U8Kernel for BoxJob<'_> {
    type Output = ();
    #[inline(always)]
    fn run<V: U8x>(self) {
        let BoxJob {
            src,
            width: w,
            height: h,
            radius,
            scratch,
            out,
        } = self;
        let side = 2 * radius + 1;
        let lanes = <V::I16 as I16x>::LANES;
        let BoxScratch {
            wide_rows: rows,
            wide_padded: padded,
            wide_sums: sums,
            ..
        } = scratch;
        // Each row's window sums, from the row padded by `radius` replicated
        // pixels at both ends.
        rows.clear();
        rows.resize(w * h, 0);
        padded.clear();
        padded.resize(w + 2 * radius, 0);
        for (src_row, dst_row) in src.chunks_exact(w).zip(rows.chunks_exact_mut(w)) {
            for (p, &v) in padded[radius..radius + w].iter_mut().zip(src_row) {
                *p = v as i16;
            }
            let (first, last) = (padded[radius], padded[radius + w - 1]);
            padded[..radius].fill(first);
            padded[radius + w..].fill(last);
            let mut x = 0;
            while x + lanes <= w {
                let mut acc = <V::I16 as I16x>::load(&padded[x..]);
                for k in 1..side {
                    acc = acc.wrapping_add(<V::I16 as I16x>::load(&padded[x + k..]));
                }
                acc.store(&mut dst_row[x..]);
                x += lanes;
            }
            for x in x..w {
                dst_row[x] = padded[x..x + side].iter().sum();
            }
        }
        // The rows summed over the window's height, rows clamped at the
        // border.
        sums.clear();
        sums.resize(w * h, 0);
        for y in 0..h {
            let row_at = |dy: usize| (y + dy).saturating_sub(radius).min(h - 1) * w;
            let mut x = 0;
            while x + lanes <= w {
                let mut acc = <V::I16 as I16x>::load(&rows[row_at(0) + x..]);
                for dy in 1..side {
                    acc = acc.wrapping_add(<V::I16 as I16x>::load(&rows[row_at(dy) + x..]));
                }
                acc.store(&mut sums[y * w + x..]);
                x += lanes;
            }
            for x in x..w {
                sums[y * w + x] = (0..side).map(|dy| rows[row_at(dy) + x]).sum();
            }
        }
        for (o, &s) in out.iter_mut().zip(sums.iter()) {
            *o = s as u16;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::census::{census_bits, census_distances_scalar, pad_into};

    /// A pseudo-random byte stream (xorshift).
    fn noise(seed: &mut u64) -> u8 {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        (*seed >> 24) as u8
    }

    #[test]
    fn box_sums_and_merge_match_scalar() {
        use crate::census::{BoxScratch, box_sum_scalar};
        let mut seed = 0x0bad_5eed_1234_5678u64;
        for &(width, height) in &[(37usize, 19usize), (16, 5), (5, 7), (1, 3), (33, 1)] {
            for radius in 0..=2usize {
                let src: Vec<u16> = (0..width * height)
                    .map(|_| u16::from(noise(&mut seed) % 49))
                    .collect();
                let (mut a, mut b) = (Vec::new(), Vec::new());
                box_sum_scalar(
                    &src,
                    width,
                    height,
                    radius,
                    &mut BoxScratch::default(),
                    &mut a,
                );
                box_sum(
                    &src,
                    width,
                    height,
                    radius,
                    &mut BoxScratch::default(),
                    &mut b,
                );
                assert_eq!(a, b, "box {width}x{height} radius {radius}");
            }
        }
        for len in [1usize, 7, 16, 37, 64] {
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
    }

    #[test]
    fn aggregate_matches_scalar() {
        use crate::sgm::{PathRows, SgmPaths, aggregate_rows, aggregate_scalar};
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        for &(width, height, labels) in &[
            (13usize, 9usize, 48usize),
            (7, 4, 17),
            (3, 3, 5),
            (20, 6, 64),
        ] {
            for paths in [SgmPaths::Four, SgmPaths::Eight] {
                for &(p1, p2) in &[(12i32, 96i32), (12, 240), (0, 2048), (255, 1)] {
                    let cost: Vec<u8> = (0..width * height * labels)
                        .map(|_| noise(&mut seed))
                        .collect();
                    let (mut rows_a, mut rows_b) = (PathRows::default(), PathRows::default());
                    let (mut sums_a, mut sums_b) = (Vec::new(), Vec::new());
                    aggregate_scalar(
                        &cost,
                        width,
                        height,
                        labels,
                        paths,
                        p1,
                        p2,
                        &mut rows_a,
                        &mut sums_a,
                    );
                    aggregate_rows(
                        &cost,
                        width,
                        height,
                        labels,
                        paths,
                        p1,
                        p2,
                        &mut rows_b,
                        &mut sums_b,
                        0,
                        2 * height,
                    );
                    // Row by row, as a stepped sweep runs it.
                    let (mut rows_c, mut sums_c) = (PathRows::default(), Vec::new());
                    for row in 0..2 * height {
                        aggregate_rows(
                            &cost,
                            width,
                            height,
                            labels,
                            paths,
                            p1,
                            p2,
                            &mut rows_c,
                            &mut sums_c,
                            row,
                            row + 1,
                        );
                    }
                    assert_eq!(sums_b, sums_c, "stepped rows");
                    assert_eq!(
                        sums_a, sums_b,
                        "{width}x{height}x{labels} {paths:?} p1 {p1} p2 {p2}"
                    );
                }
            }
        }
    }

    #[test]
    fn census_distances_match_scalar() {
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        for &(width, height, tile) in &[
            (37usize, 19usize, 16usize),
            (64, 40, 16),
            (16, 3, 16),
            (5, 7, 16),
        ] {
            for radius in 1..=MAX_CENSUS_RADIUS {
                let image: Vec<u8> = (0..width * height).map(|_| noise(&mut seed)).collect();
                let mut padded = Vec::new();
                pad_into(&image, width, height, radius, &mut padded);
                let mut reference = Vec::new();
                let planes = census_bits(radius) as usize;
                reference.resize(planes * width * height, 0);
                for (plane, (dy, dx)) in (-(radius as isize)..=radius as isize)
                    .flat_map(|dy| (-(radius as isize)..=radius as isize).map(move |dx| (dy, dx)))
                    .filter(|&(dy, dx)| dy != 0 || dx != 0)
                    .enumerate()
                {
                    for y in 0..height {
                        for x in 0..width {
                            let c = image[y * width + x];
                            let n = image[(y as isize + dy).clamp(0, height as isize - 1) as usize
                                * width
                                + (x as isize + dx).clamp(0, width as isize - 1) as usize];
                            reference[(plane * height + y) * width + x] = u8::from(n < c);
                        }
                    }
                }
                let tiles_x = width.div_ceil(tile);
                let tiles_y = height.div_ceil(tile);
                let tile_on: Vec<bool> = (0..tiles_x * tiles_y)
                    .map(|_| noise(&mut seed) & 1 == 1)
                    .collect();
                let seen: Vec<bool> = (0..width * height)
                    .map(|_| noise(&mut seed) & 3 != 0)
                    .collect();
                let bits = planes as u16;
                let mut scalar_out = vec![7u16; width * height];
                let mut vector_out = vec![7u16; width * height];
                let (mut a, mut b) = (Vec::new(), Vec::new());
                census_distances_scalar(
                    &reference,
                    &padded,
                    width,
                    height,
                    radius,
                    &seen,
                    bits,
                    tile,
                    &tile_on,
                    &mut a,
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
                    tile,
                    &tile_on,
                    &mut b,
                    &mut vector_out,
                );
                assert_eq!(scalar_out, vector_out, "{width}x{height} radius {radius}");
            }
        }
    }
}
