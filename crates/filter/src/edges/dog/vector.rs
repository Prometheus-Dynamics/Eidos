//! The DoG radius 1/2 passes on the vector layer, for `wide` builds (x86 and
//! NEON keep their hand-written kernels): both horizontal binomial sums from
//! the luma bytes, and the vertical passes and absolute difference over the
//! `i16` sum rows, which the layer reads and writes in widened lane order.
//! Both passes measured 4x faster than the scalar passes on `wide`.

use crate::lanes::{LaneStep, run_lanes};
use eidos_frame::vector::{I16x, U8Kernel, U8x, dispatch};

/// Writes `|small - large|` for every column of `dst` and notes its backend;
/// returns the columns written.
pub(super) fn combine_row(small: [&[i16]; 3], large: [&[i16]; 5], dst: &mut [u8]) -> usize {
    let width = dst.len();
    let (vector, backend) = dispatch(DogCombine {
        small: small.map(|row| &row[..width]),
        large: large.map(|row| &row[..width]),
        dst,
    });
    crate::backend::note_vector_row(backend, width, vector);
    width
}

/// The vertical DoG pass on the vector layer, over `i16` horizontal sums.
struct DogCombine<'a> {
    small: [&'a [i16]; 3],
    large: [&'a [i16]; 5],
    dst: &'a mut [u8],
}

impl LaneStep for DogCombine<'_> {
    #[inline(always)]
    fn step<V: U8x>(&mut self, x: usize) {
        let lanes = x..x + V::LANES;
        let [s0, s1, s2] = self.small;
        let [l0, l1, l2, l3, l4] = self.large;
        let [s0, s1, s2] = [
            V::load_i16_wide(&s0[lanes.clone()]),
            V::load_i16_wide(&s1[lanes.clone()]),
            V::load_i16_wide(&s2[lanes.clone()]),
        ];
        let [l0, l1, l2, l3, l4] = [
            V::load_i16_wide(&l0[lanes.clone()]),
            V::load_i16_wide(&l1[lanes.clone()]),
            V::load_i16_wide(&l2[lanes.clone()]),
            V::load_i16_wide(&l3[lanes.clone()]),
            V::load_i16_wide(&l4[lanes.clone()]),
        ];
        V::narrow_sat([
            dog_combine_half([s0[0], s1[0], s2[0]], [l0[0], l1[0], l2[0], l3[0], l4[0]]),
            dog_combine_half([s0[1], s1[1], s2[1]], [l0[1], l1[1], l2[1], l3[1], l4[1]]),
        ])
        .store(&mut self.dst[lanes]);
    }
}

impl U8Kernel for DogCombine<'_> {
    /// Columns written by full registers.
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(mut self) -> usize {
        let width = self.dst.len();
        // Equal lengths let the lane loads drop their bounds checks.
        for row in self.small.iter().chain(&self.large) {
            assert_eq!(row.len(), width);
        }
        run_lanes::<V, _>(&mut self, 0, width)
    }
}

/// `|small - large|` in 16-bit lanes. The large sum reaches `65408`, which
/// wraps as `i16` but keeps its `u16` bits; its shifted value is at most 255,
/// so masking turns the arithmetic shift into the logical one.
#[inline(always)]
fn dog_combine_half<I: I16x>(s: [I; 3], l: [I; 5]) -> I {
    let small = s[0]
        .wrapping_add(s[2])
        .wrapping_add(s[1].shl::<1>())
        .wrapping_add(I::splat(8))
        .shr::<4>();
    let large = l[0]
        .wrapping_add(l[4])
        .wrapping_add(l[1].wrapping_add(l[3]).shl::<2>())
        .wrapping_add(l[2].wrapping_mul(I::splat(6)))
        .wrapping_add(I::splat(128))
        .shr::<8>()
        .and(I::splat(0xFF));
    let diff = small.wrapping_sub(large);
    diff.max(I::splat(0).wrapping_sub(diff))
}

/// Columns `2..width - 2` of the radius-1 (when given) and radius-2
/// horizontal sums, whose taps need no clamping.
pub(super) fn horizontal_interior(
    row: &[u8],
    width: usize,
    radius1: Option<&mut [i16]>,
    radius2: &mut [i16],
) {
    let Some(count) = width.checked_sub(4) else {
        return;
    };
    let taps = [0, 1, 2, 3, 4].map(|dx| &row[dx..dx + count]);
    let radius2 = &mut radius2[2..2 + count];
    match radius1 {
        Some(radius1) => {
            dispatch(DogHorizontal::<true> {
                taps,
                radius1: &mut radius1[2..2 + count],
                radius2,
            });
        }
        None => {
            dispatch(DogHorizontal::<false> {
                taps,
                radius1: &mut [],
                radius2,
            });
        }
    }
}

/// Radius-1 (when `BOTH`) and radius-2 binomial sums of `taps`, the source
/// row shifted by zero to four columns.
struct DogHorizontal<'a, const BOTH: bool> {
    taps: [&'a [u8]; 5],
    radius1: &'a mut [i16],
    radius2: &'a mut [i16],
}

impl<const BOTH: bool> LaneStep for DogHorizontal<'_, BOTH> {
    #[inline(always)]
    fn step<V: U8x>(&mut self, x: usize) {
        let lanes = x..x + V::LANES;
        let [t0, t1, t2, t3, t4] = self.taps;
        let [t0, t1, t2, t3, t4] = [
            V::load(&t0[lanes.clone()]).widen(),
            V::load(&t1[lanes.clone()]).widen(),
            V::load(&t2[lanes.clone()]).widen(),
            V::load(&t3[lanes.clone()]).widen(),
            V::load(&t4[lanes.clone()]).widen(),
        ];
        let outer = [t1[0].wrapping_add(t3[0]), t1[1].wrapping_add(t3[1])];
        if BOTH {
            V::store_i16_wide(
                [
                    outer[0].wrapping_add(t2[0].shl::<1>()),
                    outer[1].wrapping_add(t2[1].shl::<1>()),
                ],
                &mut self.radius1[lanes.clone()],
            );
        }
        V::store_i16_wide(
            [
                radius2_half(t0[0], outer[0], t2[0], t4[0]),
                radius2_half(t0[1], outer[1], t2[1], t4[1]),
            ],
            &mut self.radius2[lanes],
        );
    }
}

impl<const BOTH: bool> U8Kernel for DogHorizontal<'_, BOTH> {
    type Output = ();

    #[inline(always)]
    fn run<V: U8x>(mut self) {
        let count = self.radius2.len();
        // Equal lengths let the lane loads and stores drop their bounds checks.
        for tap in self.taps {
            assert_eq!(tap.len(), count);
        }
        if BOTH {
            assert_eq!(self.radius1.len(), count);
        }
        run_lanes::<V, _>(&mut self, 0, count);
    }
}

/// `far_left + 4 * (left + right) + 6 * center + far_right`, given
/// `outer = left + right`.
#[inline(always)]
fn radius2_half<I: I16x>(far_left: I, outer: I, center: I, far_right: I) -> I {
    far_left
        .wrapping_add(far_right)
        .wrapping_add(outer.shl::<2>())
        .wrapping_add(center.wrapping_mul(I::splat(6)))
}
