//! Exact 3x3 clamp-border box blur of derived luma on the vector layer.
//!
//! Each output register sums its 3x3 window straight from the decoded luma
//! rows in 16-bit lanes, and an output-row pair shares its two middle rows.
//! The rounded mean is an exact division by nine built from 16-bit
//! multiplies ([`divide_by_9_rounded`]). The first and last columns clamp
//! their taps and run as scalar code.
//!
//! Native luma keeps the retained `u16` horizontal-sum ring: its vertical
//! pass reads `u16` rows, which the vector layer cannot load, and summing the
//! window directly from bytes measured slower than that ring. Radius 2 and 3
//! keep their rings for the same reason.

use super::*;
use crate::lanes::{LaneStep, run_lanes};
use eidos_frame::vector::{I16x, U8Kernel, U8x, dispatch};

/// Output rows `y` and `y + 1` read clamped source rows `y - 1..=y + 2`.
const PAIR_ROWS: usize = 4;

/// Whether this build routes a 3x3 clamp box of `source` here: vector
/// builds, YUYV and packed color.
pub(crate) fn box_3x3_vector_route_applies(source: LumaSourceKind) -> bool {
    cfg!(any(feature = "simd", feature = "x86", feature = "neon"))
        && matches!(
            source,
            LumaSourceKind::Yuyv | LumaSourceKind::PackedColor(_)
        )
}

/// Blurs every output row pair, returning the executor report and the
/// backend that wrote most pixels.
pub(crate) fn box_blur_rows_3x3_clamp_vector(
    src: LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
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
                || BoxLumaRing {
                    rows: vec![0; width.saturating_mul(PAIR_ROWS)],
                    tags: [usize::MAX; PAIR_ROWS],
                },
                |ring, y, first, second| {
                    let ys: [usize; PAIR_ROWS] =
                        std::array::from_fn(|k| (y + k).saturating_sub(1).min(last));
                    let used = PAIR_ROWS - usize::from(second.is_none());
                    for &yy in &ys[..used] {
                        ensure_packed_luma_cache_row(
                            src,
                            width,
                            yy,
                            &mut ring.rows,
                            &mut ring.tags,
                        )?;
                    }
                    let rows = ys.map(|yy| &ring.rows[yy % PAIR_ROWS * width..][..width]);
                    box_3x3_clamp_row_pair(rows, width, first, second);
                    Ok(())
                },
            )
        });
    Ok((report?, backend))
}

/// Worker-local decoded luma rows.
struct BoxLumaRing {
    rows: Vec<u8>,
    tags: [usize; PAIR_ROWS],
}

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

fn shifted_views(row: &[u8], count: usize) -> [&[u8]; 3] {
    let start = |dx: usize| dx.min(row.len());
    [
        &row[start(0)..][..count],
        &row[start(1)..][..count],
        &row[start(2)..][..count],
    ]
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

#[cfg(test)]
mod tests {
    use super::*;
    use eidos_frame::vector::Lane1;

    #[test]
    fn divide_by_9_rounded_is_exact_for_every_box_sum() {
        for sum in 0..=9 * 255 {
            let q = divide_by_9_rounded::<<Lane1 as U8x>::I16>(I16x::splat(sum as i16));
            assert_eq!(u32::from(Lane1::narrow_sat([q, q]).0), (sum + 4) / 9);
        }
    }
}
