pub(crate) use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// Scanline fill of the 4-connected region around `(seed_x, seed_y)` into a
/// zeroed output mask.
///
/// Each run is marked in full when first discovered and queued once; its
/// neighbor rows are then scanned, skipping the parent run's already-marked
/// extent. Every pixel is marked exactly once and the fill stays linear in
/// the region size. See [`span_fill_marks`].
pub(crate) fn flood_mask_spans_to_output(
    rows: &eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    dst_data: &mut [u8],
    dst_stride: usize,
    queue: &mut Vec<u32>,
    seed: (usize, usize),
    target_on: bool,
) -> EidosResult<u32> {
    span_fill_marks(
        rows,
        width,
        height,
        dst_data,
        dst_stride,
        queue,
        [seed],
        target_on,
    )
}

/// Marks with 255, in a zeroed `marks` plane, every pixel 4-connected to any
/// seed through source pixels whose nonzero state equals `target_on`.
///
/// Seeds that do not match, or are already marked, are ignored. Returns the
/// number of marked pixels.
// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
pub(crate) fn span_fill_marks(
    rows: &eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    dst_data: &mut [u8],
    dst_stride: usize,
    queue: &mut Vec<u32>,
    seeds: impl IntoIterator<Item = (usize, usize)>,
    target_on: bool,
) -> EidosResult<u32> {
    let source_row = |y: usize| {
        rows.row(y)
            .map(|row| row.data())
            .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                reason: "flood fill row is outside mask data",
            })
    };
    let matches = |src: &[u8], x: usize| (src[x] != 0) == target_on;

    // Queue entries are `(y, x0, x1, parent_y, parent_x0, parent_x1)`. Every
    // queued span is a complete run: it is marked to its full extent when
    // discovered, so a run is queued once no matter how many parents touch it.
    queue.clear();
    let mut filled = 0u32;
    for (seed_x, seed_y) in seeds {
        let src = &source_row(seed_y)?[..width];
        let dst = &mut dst_data[seed_y * dst_stride..seed_y * dst_stride + width];
        if dst[seed_x] == 0 && matches(src, seed_x) {
            let (start, end) = mark_run_around(src, dst, seed_x, target_on);
            filled = filled.saturating_add((end - start) as u32);
            queue.extend([
                seed_y as u32,
                start as u32,
                (end - 1) as u32,
                u32::MAX,
                0,
                0,
            ]);
        }
    }
    let mut head = 0usize;
    while head < queue.len() {
        let y = queue[head] as usize;
        let (x0, x1) = (queue[head + 1] as usize, queue[head + 2] as usize);
        let parent = queue[head + 3];
        let (parent_x0, parent_x1) = (queue[head + 4] as usize, queue[head + 5] as usize);
        head += 6;

        for neighbor in [y.checked_sub(1), (y + 1 < height).then_some(y + 1)]
            .into_iter()
            .flatten()
        {
            let src = &source_row(neighbor)?[..width];
            let dst = &mut dst_data[neighbor * dst_stride..neighbor * dst_stride + width];
            // Half-open column ranges. The parent run is fully marked, so the
            // parent row only needs the columns outside its extent.
            let ranges = if neighbor as u32 == parent {
                [
                    (x0, (x1 + 1).min(parent_x0)),
                    (x0.max(parent_x1 + 1), x1 + 1),
                ]
            } else {
                [(x0, x1 + 1), (0, 0)]
            };
            for (start, end) in ranges {
                let mut x = start;
                while x < end {
                    // Skip whole words with no fillable pixel.
                    if x + 8 <= end && fillable_high_bits(src, dst, x, target_on) == 0 {
                        x += 8;
                        continue;
                    }
                    if dst[x] != 0 || !matches(src, x) {
                        x += 1;
                        continue;
                    }
                    let (run_start, run_end) = mark_run_around(src, dst, x, target_on);
                    filled = filled.saturating_add((run_end - run_start) as u32);
                    queue.extend([
                        neighbor as u32,
                        run_start as u32,
                        (run_end - 1) as u32,
                        y as u32,
                        x0 as u32,
                        x1 as u32,
                    ]);
                    x = run_end;
                }
            }
        }

        if head >= 6 << 14 && head.saturating_mul(2) >= queue.len() {
            queue.drain(..head);
            head = 0;
        }
    }
    Ok(filled)
}

/// In-place counterpart of [`span_fill_marks`]: replaces with `fill_value`
/// every pixel 4-connected to a seed through pixels whose nonzero state equals
/// `target_on`, using no scratch beyond `stack`.
///
/// `fill_value` must have the opposite nonzero state, so a filled pixel stops
/// matching and doubles as the "visited" mark. Runs are filled in full when
/// discovered and pushed once as compact `(y, x0, x1)` entries. Each seed's
/// component is flooded depth-first to completion before the next seed, which
/// keeps the pending stack small for in-place, low-scratch callers.
pub(crate) fn span_fill_in_place(
    data: &mut [u8],
    stride: usize,
    width: usize,
    height: usize,
    stack: &mut Vec<u32>,
    seeds: impl IntoIterator<Item = (usize, usize)>,
    target_on: bool,
    fill_value: u8,
) -> u32 {
    debug_assert_ne!(fill_value != 0, target_on);
    let fillable = |value: u8| (value != 0) == target_on;
    stack.clear();
    let mut filled = 0u32;
    for (seed_x, seed_y) in seeds {
        let row = &mut data[seed_y * stride..seed_y * stride + width];
        if !fillable(row[seed_x]) {
            continue;
        }
        let (start, end) = fill_run_in_place(row, seed_x, target_on, fill_value);
        filled = filled.saturating_add((end - start) as u32);
        stack.extend([seed_y as u32, start as u32, (end - 1) as u32]);
        while let (Some(x1), Some(x0), Some(y)) = (stack.pop(), stack.pop(), stack.pop()) {
            let (y, x0, x1) = (y as usize, x0 as usize, x1 as usize);
            // Row -1 wraps past the last row.
            for neighbor in [y.wrapping_sub(1), y + 1] {
                if neighbor >= height {
                    continue;
                }
                let row = &mut data[neighbor * stride..neighbor * stride + width];
                let mut x = x0;
                while x <= x1 {
                    if !fillable(row[x]) {
                        x += 1;
                        continue;
                    }
                    let (run_start, run_end) = fill_run_in_place(row, x, target_on, fill_value);
                    filled = filled.saturating_add((run_end - run_start) as u32);
                    stack.extend([neighbor as u32, run_start as u32, (run_end - 1) as u32]);
                    x = run_end;
                }
            }
        }
    }
    filled
}

/// Fills the whole matching run containing the fillable pixel `x` and returns
/// its half-open extent; long runs are filled eight bytes at a time.
#[inline]
fn fill_run_in_place(row: &mut [u8], x: usize, target_on: bool, fill_value: u8) -> (usize, usize) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if let Some(span) = crate::filters::neon::fill_run(row, x, target_on, fill_value) {
        return span;
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if let Some(span) = crate::filters::rvv::fill_run(row, x, target_on, fill_value) {
        return span;
    }
    let fillable = |value: u8| (value != 0) == target_on;
    let mut start = x;
    while start > 0 && fillable(row[start - 1]) {
        start -= 1;
        row[start] = fill_value;
    }
    let all_matching = if target_on { 0x8080_8080_8080_8080 } else { 0 };
    let mut end = x;
    while end + 8 <= row.len() {
        let word = u64::from_ne_bytes(row[end..end + 8].try_into().expect("eight bytes"));
        if high_if_nonzero(word) != all_matching {
            break;
        }
        row[end..end + 8].fill(fill_value);
        end += 8;
    }
    while end < row.len() && fillable(row[end]) {
        row[end] = fill_value;
        end += 1;
    }
    (start, end)
}

/// Byte-wise high bit set when the byte is nonzero.
#[inline(always)]
fn high_if_nonzero(word: u64) -> u64 {
    const LOW7: u64 = 0x7f7f_7f7f_7f7f_7f7f;
    ((word & LOW7).wrapping_add(LOW7) | word) & 0x8080_8080_8080_8080
}

/// High bit set for each byte that is unmarked in `dst` and matches in `src`.
#[inline(always)]
fn fillable_high_bits(src: &[u8], dst: &[u8], x: usize, target_on: bool) -> u64 {
    const HIGH: u64 = 0x8080_8080_8080_8080;
    let src_on = high_if_nonzero(u64::from_ne_bytes(src[x..x + 8].try_into().expect("eight")));
    let matching = if target_on { src_on } else { !src_on & HIGH };
    let dst_on = high_if_nonzero(u64::from_ne_bytes(dst[x..x + 8].try_into().expect("eight")));
    matching & !dst_on & HIGH
}

/// Marks the whole unmarked matching run containing the fillable pixel `x`
/// and returns its half-open extent.
#[inline]
fn mark_run_around(src: &[u8], dst: &mut [u8], x: usize, target_on: bool) -> (usize, usize) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if let Some(span) = crate::filters::neon::mark_run_around(src, dst, x, target_on) {
        return span;
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if let Some(span) = crate::filters::rvv::mark_run_around(src, dst, x, target_on) {
        return span;
    }
    const HIGH: u64 = 0x8080_8080_8080_8080;
    let mut start = x;
    // Whole fillable words first, as in `mark_matching_forward`.
    while start >= 8 && fillable_high_bits(src, dst, start - 8, target_on) == HIGH {
        start -= 8;
        dst[start..start + 8].fill(255);
    }
    while start > 0 && dst[start - 1] == 0 && (src[start - 1] != 0) == target_on {
        start -= 1;
        dst[start] = 255;
    }
    let end = mark_matching_forward(src, dst, x, src.len(), target_on);
    (start, end)
}

/// Marks unmarked pixels matching `target_on` from `x` up to `end`, stopping
/// at the first pixel that is marked or does not match; returns that column.
///
/// Whole eight-byte words are tested and filled at once, so long runs cost one
/// word operation per eight pixels instead of a branchy byte loop.
#[inline]
fn mark_matching_forward(
    src: &[u8],
    dst: &mut [u8],
    mut x: usize,
    end: usize,
    target_on: bool,
) -> usize {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if let Some(stop) = crate::filters::neon::mark_forward(src, dst, x, end, target_on) {
        return stop;
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if let Some(stop) = crate::filters::rvv::mark_forward(src, dst, x, end, target_on) {
        return stop;
    }
    const HIGH: u64 = 0x8080_8080_8080_8080;
    while x + 8 <= end {
        if fillable_high_bits(src, dst, x, target_on) != HIGH {
            break;
        }
        dst[x..x + 8].fill(255);
        x += 8;
    }
    while x < end && dst[x] == 0 && (src[x] != 0) == target_on {
        dst[x] = 255;
        x += 1;
    }
    x
}

pub(crate) fn flood_luma_region_to_output(
    rows: &eidos_frame::LumaRows<'_>,
    width: usize,
    height: usize,
    dst_data: &mut [u8],
    dst_stride: usize,
    queue: &mut Vec<u32>,
    matcher: LumaFloodMatch,
) -> EidosResult<u32> {
    let mut filled = 0u32;
    let mut head = 0usize;
    while head < queue.len() {
        let index = queue[head] as usize;
        head += 1;
        let mut left = index % width;
        let mut right = left;
        let y = index / width;

        {
            let src_row = rows.row(y)?;
            let dst_row_start = y * dst_stride;
            let dst_row = &mut dst_data[dst_row_start..dst_row_start + dst_stride];

            // Native luma rows grow by vector compares; the byte loops below
            // then stop at their first pixel.
            #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
            if matches!(
                src_row.kind(),
                eidos_frame::LumaSourceKind::Native | eidos_frame::LumaSourceKind::Nv12
            ) && let Some((l, r, n)) = crate::filters::rvv::luma_span(
                src_row.data(),
                dst_row,
                left,
                right,
                width,
                matcher.seed_value,
                matcher.tolerance,
            ) {
                (left, right) = (l, r);
                filled = filled.saturating_add(n);
            }
            #[cfg(all(feature = "neon", target_arch = "aarch64"))]
            if matches!(
                src_row.kind(),
                eidos_frame::LumaSourceKind::Native | eidos_frame::LumaSourceKind::Nv12
            ) && let Some((l, r, n)) = crate::filters::neon::luma_span(
                src_row.data(),
                dst_row,
                left,
                right,
                width,
                matcher.seed_value,
                matcher.tolerance,
            ) {
                (left, right) = (l, r);
                filled = filled.saturating_add(n);
            }
            while left > 0 {
                let next = left - 1;
                if output_marked_row(dst_row, next) {
                    left = next;
                } else if mark_matching_luma_output_row(
                    src_row,
                    dst_row,
                    next,
                    matcher.seed_value,
                    matcher.tolerance,
                ) {
                    filled = filled.saturating_add(1);
                    left = next;
                } else {
                    break;
                }
            }

            while right + 1 < width {
                let next = right + 1;
                if output_marked_row(dst_row, next) {
                    right = next;
                } else if mark_matching_luma_output_row(
                    src_row,
                    dst_row,
                    next,
                    matcher.seed_value,
                    matcher.tolerance,
                ) {
                    filled = filled.saturating_add(1);
                    right = next;
                } else {
                    break;
                }
            }
        }

        if y > 0 {
            filled = filled.saturating_add(enqueue_luma_neighbor_runs(
                rows,
                width,
                dst_data,
                dst_stride,
                queue,
                y - 1,
                left,
                right,
                matcher.seed_value,
                matcher.tolerance,
            )?);
        }
        if y + 1 < height {
            filled = filled.saturating_add(enqueue_luma_neighbor_runs(
                rows,
                width,
                dst_data,
                dst_stride,
                queue,
                y + 1,
                left,
                right,
                matcher.seed_value,
                matcher.tolerance,
            )?);
        }
    }
    Ok(filled)
}

pub(crate) fn write_flood_output_from_mask_bitset(
    src: &eidos_core::VisibleRows<'_>,
    dst: &mut MaskFrame,
    width: usize,
    visited: &[u8],
    bitset_stride: usize,
    mode: FloodFillOutputMode,
) -> EidosResult<()> {
    if matches!(mode, FloodFillOutputMode::Fill { value: 0 }) {
        return zero_mask(dst);
    }
    let mut rows = dst.as_frame_mut().visible_rows_mut(0)?;
    rows.for_each_row_mut(|y, mut row| {
        for x in 0..width {
            row.data()[x] = if !row_get(visited, bitset_stride, x, y) {
                0
            } else {
                match mode {
                    FloodFillOutputMode::Copy => {
                        src.row(y).map(|src_row| src_row.data()[x]).unwrap_or(0)
                    }
                    FloodFillOutputMode::Mask => 255,
                    FloodFillOutputMode::Fill { value } => {
                        if value == 0 {
                            0
                        } else {
                            255
                        }
                    }
                }
            };
        }
    });
    Ok(())
}

pub(crate) fn write_flood_output_from_luma_bitset(
    src: &eidos_frame::LumaRows<'_>,
    dst: &mut MaskFrame,
    width: usize,
    visited: &[u8],
    bitset_stride: usize,
    mode: FloodFillOutputMode,
) -> EidosResult<()> {
    if matches!(mode, FloodFillOutputMode::Fill { value: 0 }) {
        return zero_mask(dst);
    }
    let mut rows = dst.as_frame_mut().visible_rows_mut(0)?;
    let mut result = Ok(());
    rows.for_each_row_mut(|y, mut row| {
        if result.is_err() {
            return;
        }
        let src_row = match src.row(y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        for x in 0..width {
            row.data()[x] = if !row_get(visited, bitset_stride, x, y) {
                0
            } else {
                match mode {
                    FloodFillOutputMode::Copy => src_row.value(x).unwrap_or(0),
                    FloodFillOutputMode::Mask => 255,
                    FloodFillOutputMode::Fill { value } => {
                        if value == 0 {
                            0
                        } else {
                            255
                        }
                    }
                }
            };
        }
    });
    result
}
