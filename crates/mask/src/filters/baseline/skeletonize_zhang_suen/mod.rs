pub(crate) use super::*;
use crate::luma_vector::{block_starts, nonzero};
use eidos_core::sync::{AtomicBool, Ordering};
use eidos_frame::row_execution::{self, ExecutionSummary};
use eidos_frame::vector::{Lane1, U8Kernel, U8x, dispatch};
mod thinning;
pub(crate) use thinning::*;

#[derive(Clone, Copy)]
pub(crate) struct MaskBounds {
    min_x: usize,
    min_y: usize,
    max_x: usize,
    max_y: usize,
}

impl MaskBounds {
    fn empty() -> Self {
        Self {
            min_x: usize::MAX,
            min_y: usize::MAX,
            max_x: 0,
            max_y: 0,
        }
    }

    fn include(&mut self, x: usize, y: usize) {
        self.min_x = self.min_x.min(x);
        self.min_y = self.min_y.min(y);
        self.max_x = self.max_x.max(x);
        self.max_y = self.max_y.max(y);
    }

    fn into_option(self) -> Option<Self> {
        (self.min_x != usize::MAX).then_some(self)
    }

    pub(crate) fn area(self) -> usize {
        if self.min_x == usize::MAX {
            return 0;
        }
        self.max_x
            .saturating_sub(self.min_x)
            .saturating_add(1)
            .saturating_mul(self.max_y.saturating_sub(self.min_y).saturating_add(1))
    }

    pub(crate) fn height(self) -> usize {
        if self.min_y == usize::MAX {
            return 0;
        }
        self.max_y.saturating_sub(self.min_y).saturating_add(1)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct SkeletonizeStats {
    pub(crate) iterations: u64,
    pub(crate) active_pixels: u64,
    pub(crate) skipped_rows: u64,
    pub(crate) changed_pixels: u64,
    /// The executors the passes ran on.
    pub(crate) executor: ExecutionSummary,
}

pub(crate) fn mask_foreground_bounds(mask: &MaskFrame) -> EidosResult<Option<MaskBounds>> {
    let width = mask.as_frame().plane_shape(0)?.width;
    let rows = mask.as_frame().visible_rows(0)?;
    let mut bounds = MaskBounds::empty();
    for y in 0..rows.len() {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "mask row is outside data",
        })?;
        let data = &row.data()[..width];
        let Some(first) = eidos_frame::first_nonzero_u8(data) else {
            continue;
        };
        let last =
            eidos_frame::last_nonzero_u8(data).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "mask foreground row scan is inconsistent",
            })?;
        if first <= last {
            bounds.include(first, y);
            bounds.include(last, y);
        }
    }
    Ok(bounds.into_option())
}

/// A source row, or the shared out-of-data error.
// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
fn mask_row<'a>(
    rows: &'a eidos_core::VisibleRows<'_>,
    y: usize,
    reason: &'static str,
) -> EidosResult<&'a [u8]> {
    rows.row(y)
        .map(|row| row.data())
        .ok_or_else(|| EidosError::InvalidFrameDescriptor { reason })
}

/// A task's bounds of the eroded pixels, merged into the call's on drop.
struct BoundsShard<'a> {
    bounds: MaskBounds,
    sink: &'a eidos_core::sync::Mutex<MaskBounds>,
}

impl Drop for BoundsShard<'_> {
    fn drop(&mut self) {
        if let Some(bounds) = self.bounds.into_option() {
            let mut sink = self
                .sink
                .lock()
                .unwrap_or_else(eidos_core::sync::PoisonError::into_inner);
            sink.include(bounds.min_x, bounds.min_y);
            sink.include(bounds.max_x, bounds.max_y);
        }
    }
}

/// Erodes `src` into `dst` with a 3x3 rectangle on the row executor and
/// returns whether any pixel survived; rows only read `src`, so they run
/// independently.
pub(crate) fn skeleton_erode_rect3x3_full_has_any(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    executor: &mut ExecutionSummary,
) -> EidosResult<bool> {
    validate_same_dimensions(src.as_frame(), dst.as_frame())?;
    let src_rows = src.as_frame().visible_rows(0)?;
    let shape = dst.as_frame().plane_shape(0)?;
    if src_rows.len() != shape.height || src_rows.row_bytes() != shape.row_bytes {
        return Err(EidosError::IncompatibleFrames {
            reason: "skeleton erosion source and destination shapes differ",
        });
    }
    let (width, height) = (shape.row_bytes, shape.height);
    let any = AtomicBool::new(false);
    const REASON: &str = "skeleton erosion source row is outside mask data";
    executor.merge(row_execution::for_each_visible_row_mut(
        dst.as_frame_mut(),
        0,
        |y, dst| {
            let dst = &mut dst[..width];
            if width < 3 || height < 3 || y == 0 || y + 1 == height {
                dst.fill(0);
                return Ok(());
            }
            let prev = mask_row(&src_rows, y - 1, REASON)?;
            let curr = mask_row(&src_rows, y, REASON)?;
            let next = mask_row(&src_rows, y + 1, REASON)?;
            dst[0] = 0;
            dst[width - 1] = 0;
            eidos_frame::binary_morphology_3x3_inner_row(
                eidos_frame::BinaryMorphology3x3Mode::Erode,
                prev,
                curr,
                next,
                dst,
            );
            if eidos_frame::slice_has_nonzero_u8(&dst[1..width - 1]) {
                any.store(true, Ordering::Relaxed);
            }
            Ok(())
        },
    )?);
    Ok(any.into_inner())
}

/// [`skeleton_erode_rect3x3_full_has_any`] inside `bounds`, first clearing
/// `clear_bounds` of `dst`; returns the bounds of the surviving pixels.
pub(crate) fn skeleton_erode_rect3x3_bounded(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    bounds: MaskBounds,
    clear_bounds: Option<MaskBounds>,
    executor: &mut ExecutionSummary,
) -> EidosResult<Option<MaskBounds>> {
    validate_same_dimensions(src.as_frame(), dst.as_frame())?;
    if let Some(clear_bounds) = clear_bounds {
        clear_mask_bounds(dst, clear_bounds)?;
    }
    let src_rows = src.as_frame().visible_rows(0)?;
    let shape = dst.as_frame().plane_shape(0)?;
    if src_rows.len() != shape.height || src_rows.row_bytes() != shape.row_bytes {
        return Err(EidosError::IncompatibleFrames {
            reason: "skeleton erosion source and destination shapes differ",
        });
    }
    let (width, height) = (shape.row_bytes, shape.height);
    if width < 3 || height < 3 {
        return Ok(None);
    }
    let min_x = bounds.min_x.saturating_add(1).max(1);
    let min_y = bounds.min_y.saturating_add(1).max(1);
    let max_x = bounds.max_x.saturating_sub(1).min(width - 2);
    let max_y = bounds.max_y.saturating_sub(1).min(height - 2);
    if min_x > max_x || min_y > max_y {
        return Ok(None);
    }
    let sink = eidos_core::sync::Mutex::new(MaskBounds::empty());
    const REASON: &str = "skeleton erosion source row is outside mask data";
    executor.merge(row_execution::for_each_visible_row_mut_with_state(
        dst.as_frame_mut(),
        0,
        || BoundsShard {
            bounds: MaskBounds::empty(),
            sink: &sink,
        },
        |shard, y, dst| {
            if y < min_y || y > max_y {
                return Ok(());
            }
            let prev = mask_row(&src_rows, y - 1, REASON)?;
            let curr = mask_row(&src_rows, y, REASON)?;
            let next = mask_row(&src_rows, y + 1, REASON)?;
            if min_x == 1 && max_x == width - 2 {
                dst[0] = 0;
                dst[width - 1] = 0;
                eidos_frame::binary_morphology_3x3_inner_row(
                    eidos_frame::BinaryMorphology3x3Mode::Erode,
                    prev,
                    curr,
                    next,
                    &mut dst[..width],
                );
                if let Some(first) = eidos_frame::first_nonzero_u8(&dst[1..width - 1]) {
                    let last = eidos_frame::last_nonzero_u8(&dst[1..width - 1])
                        .expect("bounded skeleton erosion row has a first foreground pixel");
                    shard.bounds.include(first + 1, y);
                    shard.bounds.include(last + 1, y);
                }
            } else {
                // The span with its one-column margins: the 3x3 erosion
                // kernel writes the span (0 or 255) and leaves the margins.
                // The span is clear (`clear_bounds`), so writing its zeros
                // changes nothing; its first and last survivors give the
                // bounds.
                let margins = min_x - 1..max_x + 2;
                eidos_frame::binary_morphology_3x3_inner_row(
                    eidos_frame::BinaryMorphology3x3Mode::Erode,
                    &prev[margins.clone()],
                    &curr[margins.clone()],
                    &next[margins.clone()],
                    &mut dst[margins],
                );
                let span = &dst[min_x..=max_x];
                if let Some(first) = eidos_frame::first_nonzero_u8(span) {
                    let last = eidos_frame::last_nonzero_u8(span)
                        .expect("bounded skeleton erosion span has a first foreground pixel");
                    shard.bounds.include(min_x + first, y);
                    shard.bounds.include(min_x + last, y);
                }
            }
            Ok(())
        },
    )?);
    Ok(sink
        .into_inner()
        .unwrap_or_else(eidos_core::sync::PoisonError::into_inner)
        .into_option())
}

pub(crate) fn clear_mask_bounds(mask: &mut MaskFrame, bounds: MaskBounds) -> EidosResult<()> {
    let width = mask.as_frame().plane_shape(0)?.width;
    let mut rows = mask.as_frame_mut().visible_rows_mut(0)?;
    let height = rows.len();
    if width == 0 || height == 0 {
        return Ok(());
    }
    let min_x = bounds.min_x.min(width - 1);
    let max_x = bounds.max_x.min(width - 1);
    let min_y = bounds.min_y.min(height - 1);
    let max_y = bounds.max_y.min(height - 1);
    if min_x > max_x || min_y > max_y {
        return Ok(());
    }
    rows.for_each_row_mut(|y, mut row| {
        if y >= min_y && y <= max_y {
            row.data()[min_x..=max_x].fill(0);
        }
    });
    Ok(())
}

/// Sets `dst` where `eroded` is on and the 3x3 window of `dilate_src` is
/// background, over every row on the row executor (rows only read the
/// sources).
pub(crate) fn skeleton_accumulate_eroded_minus_dilated_full(
    dst: &mut MaskFrame,
    eroded: &MaskFrame,
    dilate_src: &MaskFrame,
    executor: &mut ExecutionSummary,
) -> EidosResult<()> {
    let shape = dst.as_frame().plane_shape(0)?;
    accumulate_eroded_minus_dilated_rows(
        dst,
        eroded,
        dilate_src,
        MaskBounds {
            min_x: 0,
            min_y: 0,
            max_x: shape.width.saturating_sub(1),
            max_y: shape.height.saturating_sub(1),
        },
        executor,
    )
}

/// [`skeleton_accumulate_eroded_minus_dilated_full`] inside `bounds`.
pub(crate) fn skeleton_accumulate_eroded_minus_dilated_bounded(
    dst: &mut MaskFrame,
    eroded: &MaskFrame,
    dilate_src: &MaskFrame,
    bounds: MaskBounds,
    executor: &mut ExecutionSummary,
) -> EidosResult<()> {
    accumulate_eroded_minus_dilated_rows(dst, eroded, dilate_src, bounds, executor)
}

fn accumulate_eroded_minus_dilated_rows(
    dst: &mut MaskFrame,
    eroded: &MaskFrame,
    dilate_src: &MaskFrame,
    bounds: MaskBounds,
    executor: &mut ExecutionSummary,
) -> EidosResult<()> {
    let width = dst.as_frame().plane_shape(0)?.width;
    let eroded_rows = eroded.as_frame().visible_rows(0)?;
    let dilate_rows = dilate_src.as_frame().visible_rows(0)?;
    let height = eroded_rows.len();
    if eroded_rows.row_bytes() != width || dilate_rows.row_bytes() != width || height == 0 {
        return Err(EidosError::IncompatibleFrames {
            reason: "skeleton accumulation source and destination shapes differ",
        });
    }
    let min_x = bounds.min_x.min(width.saturating_sub(1));
    let max_x = bounds.max_x.min(width.saturating_sub(1));
    let min_y = bounds.min_y.min(height.saturating_sub(1));
    let max_y = bounds.max_y.min(height.saturating_sub(1));
    if width == 0 || min_x > max_x || min_y > max_y {
        return Ok(());
    }
    const ERODED: &str = "skeleton eroded row is outside mask data";
    const DILATED: &str = "skeleton dilation row is outside mask data";
    // Scalar windows for the clipped edge pixels.
    let edge = |dst: &mut [u8], eroded: &[u8], x: usize, y: usize| -> EidosResult<()> {
        if eroded[x] != 0 && !skeleton_dilate3x3_value(&dilate_rows, width, height, x, y)? {
            dst[x] = 255;
        }
        Ok(())
    };
    executor.merge(row_execution::for_each_visible_row_mut(
        dst.as_frame_mut(),
        0,
        |y, dst| {
            if y < min_y || y > max_y {
                return Ok(());
            }
            let eroded = mask_row(&eroded_rows, y, ERODED)?;
            if width < 3 || height < 3 || y == 0 || y + 1 == height {
                for x in min_x..=max_x {
                    edge(dst, eroded, x, y)?;
                }
                return Ok(());
            }
            let prev = mask_row(&dilate_rows, y - 1, DILATED)?;
            let curr = mask_row(&dilate_rows, y, DILATED)?;
            let next = mask_row(&dilate_rows, y + 1, DILATED)?;
            if min_x == 0 {
                edge(dst, eroded, 0, y)?;
            }
            let interior_start = min_x.max(1);
            let interior_end = max_x.min(width - 2);
            if interior_start <= interior_end {
                accumulate_eroded_minus_dilated_interior(
                    [prev, curr, next],
                    eroded,
                    dst,
                    interior_start..interior_end + 1,
                );
            }
            if max_x + 1 == width {
                edge(dst, eroded, width - 1, y)?;
            }
            Ok(())
        },
    )?);
    Ok(())
}

/// Sets `dst[x] = 255` for `x` in `columns` where `eroded[x]` is on and the
/// 3x3 window of `rows` around `x` is all background, and notes the
/// backend. `columns` must stay one column inside every row.
fn accumulate_eroded_minus_dilated_interior(
    rows: [&[u8]; 3],
    eroded: &[u8],
    dst: &mut [u8],
    columns: core::ops::Range<usize>,
) {
    struct Row<'a> {
        /// Window rows starting one column left of the first output.
        rows: [&'a [u8]; 3],
        eroded: &'a [u8],
        dst: &'a mut [u8],
    }
    impl Row<'_> {
        #[inline(always)]
        fn block<V: U8x>(&mut self, x: usize) {
            let mut opened = V::splat(0);
            for row in self.rows {
                for dx in 0..3 {
                    opened = opened.or(V::load(&row[x + dx..]));
                }
            }
            let set = nonzero(V::load(&self.eroded[x..])).and(opened.eq_mask(V::splat(0)));
            // OR is idempotent, so overlapping blocks are exact.
            V::load(&self.dst[x..]).or(set).store(&mut self.dst[x..]);
        }
    }
    impl U8Kernel for Row<'_> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(mut self) {
            let (blocks, tail) = block_starts(self.dst.len(), V::LANES);
            for x in blocks {
                self.block::<V>(x);
            }
            for x in tail {
                self.block::<Lane1>(x);
            }
        }
    }
    if columns.is_empty() {
        return;
    }
    let (start, end) = (columns.start, columns.end);
    let pixels = end - start;
    let ((), backend) = dispatch(Row {
        rows: rows.map(|row| &row[start - 1..end + 1]),
        eroded: &eroded[start..end],
        dst: &mut dst[start..end],
    });
    eidos_frame::backend_tally::note(backend, pixels);
}

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
pub(crate) fn skeleton_dilate3x3_value(
    rows: &eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
) -> EidosResult<bool> {
    let y_min = y.saturating_sub(1);
    let y_max = y.saturating_add(1).min(height.saturating_sub(1));
    let x_min = x.saturating_sub(1);
    let x_max = x.saturating_add(1).min(width.saturating_sub(1));
    for yy in y_min..=y_max {
        let row = rows
            .row(yy)
            .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                reason: "skeleton dilation row is outside mask data",
            })?;
        if row.data()[x_min..=x_max].iter().any(|value| *value != 0) {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(test)]
mod vector_tests {
    use super::accumulate_eroded_minus_dilated_interior;

    /// The eroded-minus-opened accumulation on the dispatched lanes against
    /// its rule, per pixel, at every column-span tail.
    #[test]
    fn eroded_minus_opened_rows_match_the_pixel_rule_at_every_tail() {
        crate::accel::conform_all(
            &[
                ("eidos.mask.skeletonize", daedalus_accel::Backend::Neon32),
                ("eidos.mask.skeletonize", daedalus_accel::Backend::Rvv),
                ("eidos.mask.skeletonize", daedalus_accel::Backend::Neon64),
                ("eidos.mask.skeletonize", daedalus_accel::Backend::X86Avx2),
                ("eidos.mask.skeletonize", daedalus_accel::Backend::X86Sse2),
            ],
            || {
                for width in (3usize..=72).chain([97, 129, 259, 1003]) {
                    for seed in 0..3 {
                        let row = |s: usize| -> Vec<u8> {
                            (0..width)
                                .map(|x| {
                                    if (x * 13 + s * 7 + x / 3).is_multiple_of(5) {
                                        255
                                    } else {
                                        0
                                    }
                                })
                                .collect()
                        };
                        let (top, mid, bottom) = (row(seed), row(seed + 1), row(seed + 2));
                        let eroded: Vec<u8> =
                            (0..width).map(|x| [0, 255, 1][(x + seed) % 3]).collect();
                        let dst0: Vec<u8> =
                            (0..width).map(|x| [0, 255][(x / 2 + seed) % 2]).collect();
                        let columns = 1..width - 1;
                        let mut dst = dst0.clone();
                        accumulate_eroded_minus_dilated_interior(
                            [&top, &mid, &bottom],
                            &eroded,
                            &mut dst,
                            columns.clone(),
                        );
                        let mut expected = dst0.clone();
                        for x in columns {
                            let clear = [&top, &mid, &bottom]
                                .iter()
                                .all(|r| r[x - 1] == 0 && r[x] == 0 && r[x + 1] == 0);
                            if eroded[x] != 0 && clear {
                                expected[x] = 255;
                            }
                        }
                        assert_eq!(dst, expected, "width {width} seed {seed}");
                    }
                }
            },
        );
    }
}
