//! Exact 3x3 clamp-border box blur of derived luma on the vector layer.
//!
//! Each output register sums its 3x3 window straight from the decoded luma
//! rows in 16-bit lanes, and an output-row pair shares its two middle rows.
//! The rounded mean is an exact division by nine built from 16-bit
//! multiplies ([`divide_by_9_rounded`]). The first and last columns clamp
//! their taps and run as scalar code.
//!
//! Native luma keeps the retained `u16` horizontal-sum ring of the x86 word
//! rows: summing the window directly from bytes, and an `i16` ring with
//! both passes on the lanes, measured 0.70-0.74x of it on AVX2 (Myra 1080p
//! 3x3 cells). The 5x5 and 7x7 boxes keep a ring of `i16` rows, with both
//! of their passes on the lanes ([`box_ring_rows`]).

use super::*;
use crate::lanes::{LaneStep, run_lanes, shifted_views};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::vector::{I16x, U8Kernel, U8x, dispatch};

/// Output rows `y` and `y + 1` read clamped source rows `y - 1..=y + 2`.
const PAIR_ROWS: usize = 4;

/// Whether this build routes a 3x3 clamp box of `source` here: vector
/// builds, YUYV and packed color.
pub(crate) fn box_3x3_vector_route_applies(source: LumaSourceKind) -> bool {
    cfg!(any(feature = "simd", feature = "x86", feature = "neon"))
        && matches!(
            source,
            LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_)
        )
}

/// Blurs every output row pair, returning the executor report and the
/// backend that wrote most pixels.
pub(crate) fn box_blur_rows_3x3_clamp_vector(
    src: &LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
    rings: &eidos_frame::worker_scratch::WorkerScratchPool<BoxLumaRing>,
) -> EidosResult<(
    eidos_frame::row_execution::RowExecutionReport,
    CvBackendKind,
)> {
    let width = src.width();
    let last = src.len().saturating_sub(1);
    let (report, backend) =
        eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
            eidos_frame::row_execution::for_each_visible_row_pair_mut_with_state(
                dst,
                0,
                crate::scratch_pool::task_scratch(rings, width),
                |ring, y, first, second| {
                    let ys: [usize; PAIR_ROWS] =
                        core::array::from_fn(|k| (y + k).saturating_sub(1).min(last));
                    // A final single row clamps its fourth row onto the
                    // last, so every slot is decoded either way.
                    for yy in ys {
                        ring.ensure(src, yy)?;
                    }
                    let rows = ys.map(|yy| ring.row(yy));
                    box_3x3_clamp_row_pair(rows, width, first, second);
                    Ok(())
                },
            )
        });
    Ok((report?, backend))
}

/// Worker-local decoded luma rows of an output-row pair.
pub(crate) type BoxLumaRing = crate::lanes::LumaRing<PAIR_ROWS>;

/// Writes output row `rows[1]` into `first` and, for a pair, row `rows[2]`
/// into `second`.
fn box_3x3_clamp_row_pair(
    rows: [&[u8]; PAIR_ROWS],
    width: usize,
    first: &mut [u8],
    second: Option<&mut [u8]>,
) {
    let count = width.saturating_sub(2);
    // Exact-length shifted views let the lane loads drop their bounds checks.
    let views: [[&[u8]; 3]; PAIR_ROWS] = [
        shifted_views(rows[0], count),
        shifted_views(rows[1], count),
        shifted_views(rows[2], count),
        shifted_views(rows[3], count),
    ];
    let first = &mut first[..width];
    let interior = 1.min(width)..1.min(width) + count;
    let edges = [0, width.saturating_sub(1)];
    let rows_written;
    let (vector, backend) = match second {
        Some(second) => {
            rows_written = 2;
            let second = &mut second[..width];
            let result = dispatch(Box3x3::<true> {
                views,
                first: &mut first[interior.clone()],
                second: &mut second[interior],
                count,
            });
            for x in edges.into_iter().take(width) {
                second[x] = box_3x3_clamp_pixel([rows[1], rows[2], rows[3]], width, x);
            }
            result
        }
        None => {
            rows_written = 1;
            dispatch(Box3x3::<false> {
                views,
                first: &mut first[interior],
                second: &mut [],
                count,
            })
        }
    };
    for x in edges.into_iter().take(width) {
        first[x] = box_3x3_clamp_pixel([rows[0], rows[1], rows[2]], width, x);
    }
    crate::backend::note_vector_row(backend, width * rows_written, vector * rows_written);
}

/// One output pixel with clamped taps.
fn box_3x3_clamp_pixel(rows: [&[u8]; 3], width: usize, x: usize) -> u8 {
    let left = x.saturating_sub(1);
    let right = (x + 1).min(width - 1);
    let sum: u32 = rows
        .iter()
        .map(|row| u32::from(row[left]) + u32::from(row[x]) + u32::from(row[right]))
        .sum();
    ((sum + 4) / 9) as u8
}

struct Box3x3<'a, const PAIR: bool> {
    views: [[&'a [u8]; 3]; PAIR_ROWS],
    first: &'a mut [u8],
    second: &'a mut [u8],
    count: usize,
}

impl<const PAIR: bool> Box3x3<'_, PAIR> {
    /// The three horizontal taps of source row `k` at column `x`, widened.
    #[inline(always)]
    fn row_sum<V: U8x>(&self, k: usize, x: usize) -> [V::I16; 2] {
        let lanes = x..x + V::LANES;
        let [left, center, right] = self.views[k];
        add2(
            add2(
                V::load(&left[lanes.clone()]).widen(),
                V::load(&center[lanes.clone()]).widen(),
            ),
            V::load(&right[lanes]).widen(),
        )
    }
}

impl<const PAIR: bool> LaneStep for Box3x3<'_, PAIR> {
    #[inline(always)]
    fn step<V: U8x>(&mut self, x: usize) {
        let lanes = x..x + V::LANES;
        let shared = add2(self.row_sum::<V>(1, x), self.row_sum::<V>(2, x));
        let first = add2(shared, self.row_sum::<V>(0, x));
        V::narrow_sat([divide_by_9_rounded(first[0]), divide_by_9_rounded(first[1])])
            .store(&mut self.first[lanes.clone()]);
        if PAIR {
            let second = add2(shared, self.row_sum::<V>(3, x));
            V::narrow_sat([
                divide_by_9_rounded(second[0]),
                divide_by_9_rounded(second[1]),
            ])
            .store(&mut self.second[lanes]);
        }
    }
}

impl<const PAIR: bool> U8Kernel for Box3x3<'_, PAIR> {
    /// Columns written by full registers.
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(mut self) -> usize {
        let count = self.count;
        run_lanes::<V, _>(&mut self, 0, count)
    }
}

#[inline(always)]
fn add2<I: I16x>(a: [I; 2], b: [I; 2]) -> [I; 2] {
    [a[0].wrapping_add(b[0]), a[1].wrapping_add(b[1])]
}

/// `(sum + 4) / 9`, exact for every 3x3 sum of bytes. With `t = sum + 4 <=
/// 2299`, `7t / 64` is at most four short of `t / 9` and stays below `2^15`;
/// the remainder `r < 45` is then divided by `57 / 512`, exact below 512.
#[inline(always)]
fn divide_by_9_rounded<I: I16x>(sum: I) -> I {
    let t = sum.wrapping_add(I::splat(4));
    let q = t.wrapping_mul(I::splat(7)).shr::<6>();
    let r = t.wrapping_sub(q.wrapping_mul(I::splat(9)));
    q.wrapping_add(r.wrapping_mul(I::splat(57)).shr::<9>())
}

/// Whether `TAPS`-wide (5 or 7) clamp boxes take [`box_ring_rows`]. The 5x5
/// rows run on AVX2, where they measured 1.06-1.13x faster than the
/// auto-vectorized `u16` rows on native luma (equal on derived luma); on
/// 16-byte `wide` lanes they measured 0.8x, so SSE2 and NEON keep the `u16`
/// rows too.
pub(crate) fn box_ring_vector_route<const TAPS: usize>() -> bool {
    let _ = TAPS;
    crate::lanes::dispatched_lanes().1 == CvBackendKind::X86Avx2
}

/// Runs the `TAPS`-wide clamp box through `TAPS` retained `i16` rows of
/// horizontal sums with both passes on the lanes.
pub(crate) fn box_ring_rows<const TAPS: usize>(
    src: &LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    horizontal_sums: &mut Vec<i16>,
    horizontal_tags: &mut Vec<usize>,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    separable_clamp_ring_rows::<i16, TAPS>(
        src,
        dst,
        horizontal_sums,
        horizontal_tags,
        luma_ring,
        luma_tags,
        &mut GaussianStageTimings::new(false),
        (box_horizontal_row::<TAPS>, box_vertical_row::<TAPS>),
    )
}

/// The Rayon route of [`box_ring_rows`] (`vector`) or of the scalar `u16`
/// rows, or `None` for other configurations, derived rows, or work the
/// scheduler keeps serial.
pub(crate) fn try_box_ring_parallel(
    radius: u32,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
    pools: &RingPools,
) -> EidosResult<Option<ParallelBlurExecution>> {
    match radius {
        2 if box_ring_vector_route::<5>() => separable_clamp_ring_rows_parallel::<_, 5>(
            src,
            dst,
            &pools.i16,
            (box_horizontal_row::<5>, box_vertical_row::<5>),
        ),
        2 => separable_clamp_ring_rows_parallel::<_, 5>(
            src,
            dst,
            &pools.u16,
            (horizontal_box_5tap_clamp_row, box_5tap_vertical_row),
        ),
        3 if box_ring_vector_route::<7>() => separable_clamp_ring_rows_parallel::<_, 7>(
            src,
            dst,
            &pools.i16,
            (box_horizontal_row::<7>, box_vertical_row::<7>),
        ),
        3 => separable_clamp_ring_rows_parallel::<_, 7>(
            src,
            dst,
            &pools.u16,
            (horizontal_box_7tap_clamp_row, box_7tap_output_row),
        ),
        _ => Ok(None),
    }
}

/// The clamped `TAPS`-wide horizontal sums of `data[..width]`.
fn box_horizontal_row<const TAPS: usize>(
    data: &[u8],
    width: usize,
    out: &mut [i16],
) -> EidosResult<()> {
    if data.len() < width || out.len() < width {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "box source or scratch row is shorter than visible width",
        });
    }
    let radius = TAPS / 2;
    let interior_end = width.saturating_sub(radius).max(radius);
    if interior_end > radius {
        dispatch(BoxHorizontal::<TAPS> {
            data: &data[..width],
            out: &mut out[..width],
            end: interior_end,
        });
    }
    let edges = (0..radius.min(width)).chain(interior_end.min(width)..width);
    for x in edges {
        let mut sum = 0i16;
        for tap in 0..TAPS {
            sum += i16::from(data[(x + tap).saturating_sub(radius).min(width - 1)]);
        }
        out[x] = sum;
    }
    Ok(())
}

struct BoxHorizontal<'a, const TAPS: usize> {
    data: &'a [u8],
    out: &'a mut [i16],
    end: usize,
}

impl<const TAPS: usize> LaneStep for BoxHorizontal<'_, TAPS> {
    #[inline(always)]
    fn step<V: U8x>(&mut self, x: usize) {
        let mut sum = V::load(&self.data[x - TAPS / 2..]).widen();
        for tap in 1..TAPS {
            sum = add2(sum, V::load(&self.data[x - TAPS / 2 + tap..]).widen());
        }
        V::store_i16_wide(sum, &mut self.out[x..]);
    }
}

impl<const TAPS: usize> U8Kernel for BoxHorizontal<'_, TAPS> {
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(mut self) -> usize {
        let end = self.end;
        crate::lanes::run_lanes_overlapping::<V, _>(&mut self, TAPS / 2, end)
    }
}

/// The rounded mean of `TAPS` rows of horizontal sums, noting the backend.
fn box_vertical_row<const TAPS: usize>(rows: [&[i16]; TAPS], dst: &mut [u8]) {
    let width = dst.len();
    let (vector, backend) = dispatch(BoxVertical::<TAPS> {
        rows: rows.map(|row| &row[..width]),
        dst,
    });
    crate::backend::note_vector_row(backend, width, vector);
}

struct BoxVertical<'a, const TAPS: usize> {
    rows: [&'a [i16]; TAPS],
    dst: &'a mut [u8],
}

impl<const TAPS: usize> LaneStep for BoxVertical<'_, TAPS> {
    #[inline(always)]
    fn step<V: U8x>(&mut self, x: usize) {
        let mut sum = V::load_i16_wide(&self.rows[0][x..]);
        for row in &self.rows[1..] {
            sum = add2(sum, V::load_i16_wide(&row[x..]));
        }
        V::narrow_sat([
            divide_by_area_rounded::<_, TAPS>(sum[0]),
            divide_by_area_rounded::<_, TAPS>(sum[1]),
        ])
        .store(&mut self.dst[x..]);
    }
}

impl<const TAPS: usize> U8Kernel for BoxVertical<'_, TAPS> {
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(mut self) -> usize {
        let width = self.dst.len();
        crate::lanes::run_lanes_overlapping::<V, _>(&mut self, 0, width)
    }
}

/// The rounded mean of a `TAPS x TAPS` box sum, as `rounded_divide_by_25`
/// and `rounded_divide_by_49` form it: a high-half multiply and a shift.
#[inline(always)]
fn divide_by_area_rounded<I: I16x, const TAPS: usize>(sum: I) -> I {
    if TAPS == 5 {
        sum.wrapping_add(I::splat(12))
            .mul_high_unsigned(I::splat(10_486))
            .shr_logical::<2>()
    } else {
        sum.wrapping_add(I::splat(24))
            .mul_high_unsigned(I::splat(2_675))
            .shr_logical::<1>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eidos_frame::vector::Lane1;

    #[test]
    fn divide_by_area_rounded_is_exact_for_every_box_sum() {
        for sum in 0..=25 * 255 {
            let mean = divide_by_area_rounded::<<Lane1 as U8x>::I16, 5>(I16x::splat(sum as i16));
            assert_eq!(
                u32::from(Lane1::narrow_sat([mean, mean]).0),
                (sum + 12) / 25
            );
        }
        for sum in 0..=49 * 255 {
            let mean = divide_by_area_rounded::<<Lane1 as U8x>::I16, 7>(I16x::splat(sum as i16));
            assert_eq!(
                u32::from(Lane1::narrow_sat([mean, mean]).0),
                (sum + 24) / 49
            );
        }
    }

    type ScalarHorizontal = fn(&[u8], usize, &mut [u16]) -> EidosResult<()>;

    fn ring_rows_match<const TAPS: usize>(
        scalar_horizontal: ScalarHorizontal,
        scalar_vertical: fn([&[u16]; TAPS], &mut [u8]),
    ) {
        let mut state = 0x51ed_270bu32;
        for width in (0..80).chain([255, 256, 257, 1920]) {
            for fill in [None, Some(0u8), Some(255)] {
                let rows: Vec<Vec<u8>> = (0..TAPS)
                    .map(|_| {
                        (0..width)
                            .map(|_| {
                                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                                fill.unwrap_or((state >> 24) as u8)
                            })
                            .collect()
                    })
                    .collect();
                let mut wide = vec![vec![-1i16; width]; TAPS];
                let mut narrow = vec![vec![0u16; width]; TAPS];
                for ((row, wide), narrow) in rows.iter().zip(&mut wide).zip(&mut narrow) {
                    box_horizontal_row::<TAPS>(row, width, wide).expect("vector row");
                    scalar_horizontal(row, width, narrow).expect("scalar row");
                    let expected: Vec<i16> = narrow.iter().map(|&value| value as i16).collect();
                    assert_eq!(*wide, expected, "taps {TAPS} width {width} fill {fill:?}");
                }
                let mut actual = vec![0xa5u8; width];
                box_vertical_row::<TAPS>(core::array::from_fn(|k| wide[k].as_slice()), &mut actual);
                let mut expected = vec![0u8; width];
                scalar_vertical(
                    core::array::from_fn(|k| narrow[k].as_slice()),
                    &mut expected,
                );
                assert_eq!(actual, expected, "taps {TAPS} width {width} fill {fill:?}");
            }
        }
    }

    #[test]
    fn ring_rows_match_the_scalar_rows_at_every_width_and_extreme() {
        crate::accel::conform_all(
            &[
                ("eidos.filter.blur_box", daedalus_accel::Backend::Neon32),
                ("eidos.filter.blur_box", daedalus_accel::Backend::Rvv),
                ("eidos.filter.blur_box", daedalus_accel::Backend::Neon64),
                ("eidos.filter.blur_box", daedalus_accel::Backend::X86Avx2),
                ("eidos.filter.blur_box", daedalus_accel::Backend::X86Sse2),
            ],
            || {
                ring_rows_match::<5>(
                    super::super::horizontal_box_5tap_clamp_row,
                    super::super::box_5tap_vertical_row,
                );
                ring_rows_match::<7>(
                    super::super::horizontal_box_7tap_clamp_row,
                    super::super::box_7tap_output_row,
                );
            },
        );
    }
    #[test]
    fn divide_by_9_rounded_is_exact_for_every_box_sum() {
        for sum in 0..=9 * 255 {
            let q = divide_by_9_rounded::<<Lane1 as U8x>::I16>(I16x::splat(sum as i16));
            assert_eq!(u32::from(Lane1::narrow_sat([q, q]).0), (sum + 4) / 9);
        }
    }
}
