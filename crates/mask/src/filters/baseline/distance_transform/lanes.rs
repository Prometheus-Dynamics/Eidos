//! The L2 column pass over the columns of one strip at once, one column
//! per lane: each lane runs the scalar lower-envelope pass
//! ([`super::squared_distance_transform_strided_u8_to_u8`]) on its own
//! column, with its envelope stack in lane-interleaved memory, the stack top
//! in registers, and the lanes that still pop masked. The results are the
//! scalar pass's, bit for bit.
//!
//! Exactness in 32-bit lanes holds for columns of at most
//! [`MAX_LANE_HEIGHT`] rows: a parabola's numerator `n` (squared distance
//! plus row squared, differences) stays below `2^24`, so it and its
//! denominator `d = 2 (q - source) <= 2 * height` are exact in `f32`; the
//! division-free pop test compares `n < start * d`, whose product stays
//! below `height * (255^2 + height^2) + 2 * height < 2^31`; and the start
//! `floor(n / d) + 1` comes from the rounded `f32` quotient, off by less
//! than one, corrected by one integer step either way.

use super::*;
use eidos_core::CvBackendKind;
use eidos_frame::vector::{F32x, I32Of, I32x};

/// The tallest column the lane pass takes (see the module notes).
pub(crate) const MAX_LANE_HEIGHT: usize = 1200;

/// The row-indexed envelope lists of one lane group (see [`lane_group`]):
/// the candidate of row `q` in lane `i` at `q * lanes + i`; `source` holds
/// the row of the candidate below it.
#[derive(Default)]
pub(crate) struct LaneStacks {
    source: Vec<u32>,
    cost: Vec<u32>,
    start: Vec<u32>,
}

impl LaneStacks {
    pub(crate) fn capacity_bytes(&self) -> usize {
        (self.source.capacity() + self.cost.capacity() + self.start.capacity())
            * core::mem::size_of::<u32>()
    }
}

/// Whether [`dispatch`] selects a backend the lane pass is measured faster
/// on (op-metrics, 1280x800): AArch64 NEON (Cortex-A76 qemu instructions
/// -24% `distance_transform_l2`, -22% signed; llvm-mca cycles -27% A55,
/// -31% A76) and x86 (callgrind -50%, -46%). RVV loses (qemu VLEN 128
/// +141%, +122%: every lane step is a short vector op plus the lane-wise
/// gathers), and 32-bit NEON is unmeasured; they, the portable and the
/// scalar backends keep the per-column pass.
pub(crate) fn lane_pass_available() -> bool {
    struct Probe;
    impl U8Kernel for Probe {
        type Output = ();
        fn run<V: U8x>(self) {}
    }
    matches!(
        dispatch(Probe).1,
        CvBackendKind::Neon
            | CvBackendKind::X86Sse2
            | CvBackendKind::X86Ssse3
            | CvBackendKind::X86Sse41
            | CvBackendKind::X86Avx2
    )
}

/// The squared-distance-to-rounded-distance column pass of the `count`
/// columns of `strip` (rows `stride` apart, `count <= stride`), `cap` the
/// squared cap ([`super::squared_distance_transform_strided_u8_to_u8`]'s).
/// Returns the first column it did not take: the lane groups cover whole
/// groups only, the caller runs the rest one column at a time.
pub(crate) fn l2_lane_columns(
    strip: &mut [u8],
    stride: usize,
    count: usize,
    height: usize,
    stacks: &mut LaneStacks,
    cap: u16,
) -> usize {
    struct Kernel<'a> {
        strip: &'a mut [u8],
        stride: usize,
        count: usize,
        height: usize,
        stacks: &'a mut LaneStacks,
        cap: u16,
    }
    impl U8Kernel for Kernel<'_> {
        type Output = usize;
        #[inline(always)]
        fn run<V: U8x>(self) -> usize {
            let lanes = <I32Of<V> as I32x>::LANES;
            let groups = self.count / lanes;
            let len = self.height * lanes;
            self.stacks.source.resize(len, 0);
            self.stacks.cost.resize(len, 0);
            self.stacks.start.resize(len, 0);
            for group in 0..groups {
                lane_group::<I32Of<V>>(
                    self.strip,
                    self.stride,
                    group * lanes,
                    self.height,
                    self.stacks,
                    self.cap,
                );
            }
            groups * lanes
        }
    }
    if height == 0 || height > MAX_LANE_HEIGHT || count == 0 {
        return 0;
    }
    dispatch(Kernel {
        strip,
        stride,
        count,
        height,
        stacks,
        cap,
    })
    .0
}

/// Whether any lane of `mask` (all-ones or zero lanes) is set.
#[inline(always)]
fn any<I: I32x>(mask: I) -> bool {
    let mut lanes = [0i32; 8];
    mask.store(&mut lanes);
    lanes[..I::LANES].iter().fold(0, |any, &lane| any | lane) != 0
}

/// `floor(n / d)` for `d > 0`, `|n| < 2^24`, `d < 2^13`: the truncated
/// `f32` quotient is within one of it, and one integer step either way on
/// the remainder lands on it.
#[inline(always)]
fn div_floor<I: I32x>(n: I, d: I) -> I {
    let q = n.to_f32().div(d.to_f32()).to_i32_trunc();
    let r = n.wrapping_sub(q.wrapping_mul(d));
    // `r < 0`: one less; `r >= d`: one more (masks are -1 where set).
    let low = I::splat(0).gt_mask(r);
    let high = r.gt_mask(d.wrapping_sub(I::splat(1)));
    q.wrapping_add(low).wrapping_sub(high)
}

/// One lane group: columns `first..first + I::LANES` of `strip`.
///
/// Each lane's envelope is a list linked by row: the candidate of row `q`
/// is stored at `q * lanes + lane` (its cost, its start, and the row of the
/// candidate below it, `-1` for the bottom one), so a push is three
/// contiguous stores and only a pop or an output step reads a lane's own
/// entry. A candidate's source row is its index. The bottom candidate's
/// start is `i32::MIN` (the scalar pass's `i64::MIN`).
#[inline(always)]
fn lane_group<I: I32x>(
    strip: &mut [u8],
    stride: usize,
    first: usize,
    height: usize,
    stacks: &mut LaneStacks,
    cap: u16,
) {
    let lanes = I::LANES;
    let mut lane_index = [0i32; 8];
    for (i, lane) in lane_index.iter_mut().enumerate() {
        *lane = i as i32;
    }
    let lane_index = I::load(&lane_index);
    let lanes_v = I::splat(lanes as i32);
    let zero = I::splat(0);
    let one = I::splat(1);
    let none = I::splat(-1);
    let bottom = I::splat(i32::MIN);
    let cap_v = I::splat(i32::from(cap));
    let at = |row: I| row.max(zero).wrapping_mul(lanes_v).wrapping_add(lane_index);
    // Per lane: the top candidate's row (-1 before the first), cost, start.
    let mut top = none;
    let mut top_cost = zero;
    let mut top_start = bottom;
    let mut bytes = [0i32; 8];
    let mut entry = [0i32; 8];

    for q in 0..height {
        let row = &strip[q * stride + first..q * stride + first + lanes];
        for (lane, &byte) in bytes.iter_mut().zip(row) {
            *lane = i32::from(byte);
        }
        let value = I::load(&bytes);
        let cost = value.wrapping_mul(value);
        let candidate = cap_v.gt_mask(cost);
        if !any(candidate) {
            continue;
        }
        let q_v = I::splat(q as i32);
        let q_value = cost.wrapping_add(I::splat((q * q) as i32));
        let first_candidate = candidate.and(top.eq_mask(none));
        let rest = candidate.and(first_candidate.xor(I::all_ones()));
        // The parabola of row `q` against the top, and the pops: a top
        // above the bottom pops while the new start is at most its start.
        let numerator = |source: I, cost: I| {
            q_value.wrapping_sub(cost.wrapping_add(source.wrapping_mul(source)))
        };
        let mut n = numerator(top, top_cost);
        let mut d = q_v.wrapping_sub(top).shl::<1>();
        let above_bottom = |start: I| start.eq_mask(bottom).xor(I::all_ones());
        let mut pop = rest
            .and(above_bottom(top_start))
            .and(top_start.wrapping_mul(d).gt_mask(n));
        while any(pop) {
            let index = at(top);
            top = I::select(pop, I::gather_u32(&stacks.source, index), top);
            let index = at(top);
            top_cost = I::select(pop, I::gather_u32(&stacks.cost, index), top_cost);
            top_start = I::select(pop, I::gather_u32(&stacks.start, index), top_start);
            n = numerator(top, top_cost);
            d = q_v.wrapping_sub(top).shl::<1>();
            pop = pop
                .and(above_bottom(top_start))
                .and(top_start.wrapping_mul(d).gt_mask(n));
        }
        // Push: the start against the final top. The scalar pass's reset
        // (`s <= starts[k]` after the pops) cannot happen: the pops end at
        // the bottom, whose start is the minimum, or with `s > starts[k]`.
        let s = div_floor(n, I::select(rest, d, one)).wrapping_add(one);
        let start = I::select(rest, s, bottom);
        let below = I::select(rest, top, none);
        let row_at = q * lanes;
        below.store(&mut entry);
        for (slot, &lane) in stacks.source[row_at..row_at + lanes].iter_mut().zip(&entry) {
            *slot = lane as u32;
        }
        cost.store(&mut entry);
        for (slot, &lane) in stacks.cost[row_at..row_at + lanes].iter_mut().zip(&entry) {
            *slot = lane as u32;
        }
        start.store(&mut entry);
        for (slot, &lane) in stacks.start[row_at..row_at + lanes].iter_mut().zip(&entry) {
            *slot = lane as u32;
        }
        top = I::select(candidate, q_v, top);
        top_cost = I::select(candidate, cost, top_cost);
        top_start = I::select(candidate, start, top_start);
    }

    // Output, bottom row first: each lane walks its list down from the top
    // candidate, stepping to the one below while the row lies before the
    // current candidate's start. Starts rise strictly along the
    // envelope, so every row meets the candidate the scalar forward walk
    // does.
    let has = top.gt_mask(none);
    let distance_table = rounded_l2_distance_table();
    let table_last = I::splat(MAX_U8_DISTANCE_SQUARED as i32 - 1);
    let table_end = I::splat(MAX_U8_DISTANCE_SQUARED as i32);
    let mut out = [0i32; 8];
    for q in (0..height).rev() {
        let q_v = I::splat(q as i32);
        loop {
            let step = has.and(top_start.gt_mask(q_v));
            if !any(step) {
                break;
            }
            let index = at(top);
            top = I::select(step, I::gather_u32(&stacks.source, index), top);
            let index = at(top);
            top_cost = I::select(step, I::gather_u32(&stacks.cost, index), top_cost);
            top_start = I::select(step, I::gather_u32(&stacks.start, index), top_start);
        }
        let delta = q_v.wrapping_sub(top);
        let distance = top_cost.wrapping_add(delta.wrapping_mul(delta)).min(cap_v);
        let value = I::gather_u8(distance_table, distance.min(table_last));
        let value = I::select(table_end.gt_mask(distance).and(has), value, I::splat(255));
        value.store(&mut out);
        let row = &mut strip[q * stride + first..q * stride + first + lanes];
        for (byte, &lane) in row.iter_mut().zip(&out) {
            *byte = lane as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lane pass gives the scalar column pass's bytes on random strips:
    /// heights from one row to the lane limit, sparse to dense
    /// candidates (255 is no candidate).
    #[test]
    fn lane_columns_match_the_scalar_column_pass() {
        const CAP: u16 = 255 * 255;
        let mut seed = 0x2545_f491u32;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed
        };
        let mut stacks = LaneStacks::default();
        let heights = [1usize, 2, 3, 5, 17, 64, 255, 256, 799, MAX_LANE_HEIGHT];
        for (case, &height) in heights.iter().cycle().take(60).enumerate() {
            let stride = 16;
            let density = next() % 100;
            let mut strip: Vec<u8> = (0..stride * height)
                .map(|_| {
                    let r = next();
                    if r % 100 < density {
                        255
                    } else {
                        (r >> 8) as u8
                    }
                })
                .collect();
            if case % 7 == 0 {
                strip.fill(255);
            }
            let mut expected = strip.clone();
            let (mut envelope, mut starts, mut costs) =
                (vec![0; height], vec![0; height + 1], vec![0; height]);
            for column in 0..stride {
                squared_distance_transform_strided_u8_to_u8(
                    &mut expected,
                    stride,
                    column,
                    height,
                    SquaredDistanceColumnWork {
                        envelope: &mut envelope,
                        starts: &mut starts,
                        costs: &mut costs,
                    },
                    CAP,
                );
            }
            let done = l2_lane_columns(&mut strip, stride, stride, height, &mut stacks, CAP);
            for column in done..stride {
                squared_distance_transform_strided_u8_to_u8(
                    &mut strip,
                    stride,
                    column,
                    height,
                    SquaredDistanceColumnWork {
                        envelope: &mut envelope,
                        starts: &mut starts,
                        costs: &mut costs,
                    },
                    CAP,
                );
            }
            assert_eq!(
                strip, expected,
                "case {case} height {height} density {density}"
            );
        }
    }
}
