//! 5x5 clamp-border min, max and range on the vector layer.
//!
//! The horizontal pass writes 5-tap row extrema into the worker ring; the
//! vertical pass combines five ring rows (six for an output-row pair, which
//! share the middle four) and writes the output, so it sets the backend.
//! Both passes finish a row with one overlapping register rather than
//! single lanes, which made them 1.15x faster on AVX2 (up to 31 scalar
//! columns a row) and 1.02-1.1x on `wide`.

use super::*;
use crate::lanes::{LaneStep, load_at, run_lanes_overlapping};
use eidos_frame::vector::{U8Kernel, U8x, dispatch};

/// Kernel modes: which extrema a pass computes.
pub(super) const MIN: u8 = 0;
pub(super) const MAX: u8 = 1;
pub(super) const RANGE: u8 = 2;

/// Whether the horizontal pass loads two registers and shifts the other
/// taps in with `U8x::concat_shift`, checked once per worker scratch: on
/// AVX2, where it measured 1.15x faster than five unaligned tap loads
/// (1080p 5x5 min, max and range). It measured 0.8x on `wide` and tied on
/// SSE2 in isolation; NEON is not yet measured.
pub(super) fn shift_taps_route() -> bool {
    crate::lanes::dispatched_lanes().1 == eidos_core::CvBackendKind::X86Avx2
}

/// Writes the 5-tap horizontal min (`MODE` `MIN` or `RANGE`) and max (`MAX`
/// or `RANGE`) of `data[..width]`, clamping at both ends. Unused outputs may
/// be empty. `shift` takes [`shift_taps_route`].
pub(super) fn horizontal_5x5_extrema_row<const MODE: u8>(
    data: &[u8],
    width: usize,
    min: &mut [u8],
    max: &mut [u8],
    shift: bool,
) -> EidosResult<()> {
    if data.len() < width
        || (MODE != MAX && min.len() < width)
        || (MODE != MIN && max.len() < width)
    {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "local 5x5 source or horizontal scratch row is shorter than visible width",
        });
    }
    let interior_end = width.saturating_sub(2);
    if interior_end > 2 {
        // Each tap is an exact-length shifted view, so the lane loads need
        // no bounds checks.
        let count = interior_end - 2;
        let taps: [&[u8]; 5] = core::array::from_fn(|tap| &data[tap..tap + count]);
        let row = &data[..width];
        let min = if MODE == MAX {
            &mut []
        } else {
            &mut min[2..interior_end]
        };
        let max = if MODE == MIN {
            &mut []
        } else {
            &mut max[2..interior_end]
        };
        // Separate kernels: the shifts alone in a kernel slowed the loads
        // on the portable arrays 9x.
        if shift {
            dispatch(Horizontal::<MODE, true> {
                row,
                taps,
                min,
                max,
                count,
            });
        } else {
            dispatch(Horizontal::<MODE, false> {
                row,
                taps,
                min,
                max,
                count,
            });
        }
    }
    let left_end = width.min(2);
    for x in (0..left_end).chain(interior_end.max(left_end)..width) {
        let window = &data[x.saturating_sub(2)..=(x + 2).min(width - 1)];
        if MODE != MAX {
            min[x] = window.iter().copied().min().unwrap_or(0);
        }
        if MODE != MIN {
            max[x] = window.iter().copied().max().unwrap_or(0);
        }
    }
    Ok(())
}

struct Horizontal<'a, const MODE: u8, const SHIFT: bool> {
    /// The source row; `taps[k]` is it shifted by `k` columns.
    row: &'a [u8],
    taps: [&'a [u8]; 5],
    min: &'a mut [u8],
    max: &'a mut [u8],
    count: usize,
}

impl<const MODE: u8, const SHIFT: bool> LaneStep for Horizontal<'_, MODE, SHIFT> {
    #[inline(always)]
    fn step<V: U8x>(&mut self, x: usize) {
        let lanes = x..x + V::LANES;
        let taps = if SHIFT && V::LANES >= 4 && x + 2 * V::LANES <= self.row.len() {
            // Two loads, the other taps shifted in.
            let (row, next) = (
                load_at::<V>(self.row, x),
                load_at::<V>(self.row, x + V::LANES),
            );
            [
                row,
                V::concat_shift::<1>(row, next),
                V::concat_shift::<2>(row, next),
                V::concat_shift::<3>(row, next),
                V::concat_shift::<4>(row, next),
            ]
        } else {
            [
                load_at::<V>(self.taps[0], x),
                load_at::<V>(self.taps[1], x),
                load_at::<V>(self.taps[2], x),
                load_at::<V>(self.taps[3], x),
                load_at::<V>(self.taps[4], x),
            ]
        };
        if MODE != MAX {
            fold5(taps, V::min).store(&mut self.min[lanes.clone()]);
        }
        if MODE != MIN {
            fold5(taps, V::max).store(&mut self.max[lanes]);
        }
    }
}

impl<const MODE: u8, const SHIFT: bool> U8Kernel for Horizontal<'_, MODE, SHIFT> {
    type Output = ();

    #[inline(always)]
    fn run<V: U8x>(mut self) {
        let count = self.count;
        run_lanes_overlapping::<V, _>(&mut self, 0, count);
    }
}

#[inline(always)]
fn fold5<V: U8x>(taps: [V; 5], f: impl Fn(V, V) -> V) -> V {
    f(f(f(taps[0], taps[1]), f(taps[2], taps[3])), taps[4])
}

/// Combines ring rows `rows[0..5]` into `first` and, for a pair, rows
/// `rows[1..6]` into `second`. `min_rows` is read for `MIN`/`RANGE` and
/// `max_rows` for `MAX`/`RANGE`; pass the same rows for the unused side.
/// Notes the backend that wrote the output.
pub(super) fn write_local_5x5_rows<const MODE: u8>(
    min_rows: [&[u8]; 6],
    max_rows: [&[u8]; 6],
    width: usize,
    first: &mut [u8],
    second: Option<&mut [u8]>,
) {
    // Exact-length slices let the lane loads drop their bounds checks.
    let min_rows = min_rows.map(|row| &row[..width]);
    let max_rows = max_rows.map(|row| &row[..width]);
    let first = &mut first[..width];
    let (rows_written, (vector, backend)) = match second {
        Some(second) => (
            2,
            dispatch(Vertical::<MODE, true> {
                min_rows,
                max_rows,
                first,
                second: &mut second[..width],
                width,
            }),
        ),
        None => (
            1,
            dispatch(Vertical::<MODE, false> {
                min_rows,
                max_rows,
                first,
                second: &mut [],
                width,
            }),
        ),
    };
    crate::backend::note_vector_row(backend, width * rows_written, vector * rows_written);
}

struct Vertical<'a, const MODE: u8, const PAIR: bool> {
    min_rows: [&'a [u8]; 6],
    max_rows: [&'a [u8]; 6],
    first: &'a mut [u8],
    second: &'a mut [u8],
    width: usize,
}

impl<const MODE: u8, const PAIR: bool> Vertical<'_, MODE, PAIR> {
    /// Folds rows at `x` into the first and (for a pair) second output.
    #[inline(always)]
    fn fold<V: U8x>(rows: [&[u8]; 6], x: usize, f: impl Fn(V, V) -> V) -> (V, V) {
        let shared = f(
            f(load_at::<V>(rows[1], x), load_at::<V>(rows[2], x)),
            f(load_at::<V>(rows[3], x), load_at::<V>(rows[4], x)),
        );
        let first = f(load_at::<V>(rows[0], x), shared);
        let second = if PAIR {
            f(shared, load_at::<V>(rows[5], x))
        } else {
            first
        };
        (first, second)
    }
}

impl<const MODE: u8, const PAIR: bool> LaneStep for Vertical<'_, MODE, PAIR> {
    #[inline(always)]
    fn step<V: U8x>(&mut self, x: usize) {
        let (first, second) = match MODE {
            MIN => Self::fold::<V>(self.min_rows, x, V::min),
            MAX => Self::fold::<V>(self.max_rows, x, V::max),
            _ => {
                let (first_min, second_min) = Self::fold::<V>(self.min_rows, x, V::min);
                let (first_max, second_max) = Self::fold::<V>(self.max_rows, x, V::max);
                (
                    first_max.saturating_sub(first_min),
                    second_max.saturating_sub(second_min),
                )
            }
        };
        first.store(&mut self.first[x..x + V::LANES]);
        if PAIR {
            second.store(&mut self.second[x..x + V::LANES]);
        }
    }
}

impl<const MODE: u8, const PAIR: bool> U8Kernel for Vertical<'_, MODE, PAIR> {
    /// Columns written by full registers.
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(mut self) -> usize {
        let width = self.width;
        run_lanes_overlapping::<V, _>(&mut self, 0, width)
    }
}
