//! Non-maximum suppression on the vector layer.
//!
//! Each interior register picks both neighbours of its gradient sector with
//! byte masks, so the whole row is branch-free: sectors come from range
//! compares on the orientation byte, `value >= neighbour` from `max == value`.

use super::*;
use crate::lanes::{LaneStep, load_at, run_lanes};
use eidos_frame::vector::{U8Kernel, U8x, dispatch};

/// Suppresses every row, returning the executor report and the backend that
/// wrote most pixels. Frames narrower or shorter than three pixels, and the
/// border rows and columns, run the scalar pixel rule.
// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
pub(crate) fn non_max_suppression_rows_vector(
    magnitude: &crate::EdgeFrame,
    orientation: &crate::LumaFrame,
    dst: &mut crate::EdgeFrame,
    threshold: u8,
) -> EidosResult<(row_execution::RowExecutionReport, CvBackendKind)> {
    let mag_rows = magnitude.as_frame().visible_rows(0)?;
    let ori_rows = orientation.as_frame().visible_rows(0)?;
    let width = mag_rows.row_bytes();
    let height = mag_rows.len();
    let (report, backend) =
        eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
            row_execution::for_each_visible_row_mut(dst.as_frame_mut(), 0, |y, dst| {
                let ori = ori_rows
                    .row(y)
                    .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                        reason: "NMS orientation row is outside luma data",
                    })?
                    .data();
                let pixel = |x: usize| {
                    non_max_suppression_pixel(&mag_rows, ori, width, height, threshold, x, y)
                };
                if y == 0 || y + 1 == height || width < 3 {
                    for x in 0..width {
                        dst[x] = pixel(x)?;
                    }
                    crate::backend::note_vector_row(CvBackendKind::ScalarSpecialized, width, 0);
                    return Ok(());
                }
                let row = |yy: usize| {
                    mag_rows
                        .row(yy)
                        .map(|row| &row.data()[..width])
                        .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                            reason: "NMS magnitude row is outside edge data",
                        })
                };
                let (prev, curr, next) = (row(y - 1)?, row(y)?, row(y + 1)?);
                let count = width - 2;
                let (vector, backend) = dispatch(Suppress {
                    prev: shifted_views(prev, count),
                    curr: shifted_views(curr, count),
                    next: shifted_views(next, count),
                    orientation: &ori[1..1 + count],
                    dst: &mut dst[1..1 + count],
                    threshold,
                    count,
                });
                dst[0] = pixel(0)?;
                dst[width - 1] = pixel(width - 1)?;
                crate::backend::note_vector_row(backend, width, vector);
                Ok(())
            })
        });
    Ok((report?, backend))
}

fn shifted_views(row: &[u8], count: usize) -> [&[u8]; 3] {
    [&row[..count], &row[1..1 + count], &row[2..2 + count]]
}

struct Suppress<'a> {
    /// `[left, center, right]` views of each magnitude row.
    prev: [&'a [u8]; 3],
    curr: [&'a [u8]; 3],
    next: [&'a [u8]; 3],
    orientation: &'a [u8],
    dst: &'a mut [u8],
    threshold: u8,
    count: usize,
}

impl LaneStep for Suppress<'_> {
    #[inline(always)]
    fn step<V: U8x>(&mut self, x: usize) {
        let value = load_at::<V>(self.curr[1], x);
        let orientation = load_at::<V>(self.orientation, x);
        // Sector `((o + 16) / 32) & 3`: 1 on [16, 48) and [144, 176), 2 on
        // [48, 80) and [176, 208), 3 on [80, 112) and [208, 240), else 0.
        let diagonal_up = in_range(orientation, 16, 48).or(in_range(orientation, 144, 176));
        let vertical = in_range(orientation, 48, 80).or(in_range(orientation, 176, 208));
        let diagonal_down = in_range(orientation, 80, 112).or(in_range(orientation, 208, 240));
        // Sector 0 compares left and right on the same row.
        let mut first = load_at::<V>(self.curr[0], x);
        let mut second = load_at::<V>(self.curr[2], x);
        first = V::select(diagonal_up, load_at(self.prev[2], x), first);
        second = V::select(diagonal_up, load_at(self.next[0], x), second);
        first = V::select(vertical, load_at(self.prev[1], x), first);
        second = V::select(vertical, load_at(self.next[1], x), second);
        first = V::select(diagonal_down, load_at(self.prev[0], x), first);
        second = V::select(diagonal_down, load_at(self.next[2], x), second);
        let keep = not_below(value, V::splat(self.threshold))
            .and(not_below(value, first))
            .and(not_below(value, second));
        value.and(keep).store(&mut self.dst[x..x + V::LANES]);
    }
}

/// All-ones lanes where `low <= value < high`.
#[inline(always)]
fn in_range<V: U8x>(value: V, low: u8, high: u8) -> V {
    value
        .gt_mask(V::splat(low - 1))
        .and(value.gt_mask(V::splat(high - 1)).not())
}

/// All-ones lanes where `value >= other`.
#[inline(always)]
fn not_below<V: U8x>(value: V, other: V) -> V {
    value.max(other).eq_mask(value)
}

impl U8Kernel for Suppress<'_> {
    /// Columns written by full registers.
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(mut self) -> usize {
        let count = self.count;
        run_lanes::<V, _>(&mut self, 0, count)
    }
}
