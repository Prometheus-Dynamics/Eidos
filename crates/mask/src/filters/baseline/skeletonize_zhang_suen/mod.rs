pub(crate) use super::*;
use crate::luma_vector::{block_starts, nonzero};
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

pub(crate) fn skeleton_erode_rect3x3_full_has_any(
    src: &MaskFrame,
    dst: &mut MaskFrame,
) -> EidosResult<bool> {
    validate_same_dimensions(src.as_frame(), dst.as_frame())?;
    let src_rows = src.as_frame().visible_rows(0)?;
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    if src_rows.len() != dst_rows.len() || src_rows.row_bytes() != dst_rows.row_bytes() {
        return Err(EidosError::IncompatibleFrames {
            reason: "skeleton erosion source and destination shapes differ",
        });
    }

    let height = src_rows.len();
    let width = src_rows.row_bytes();
    if width < 3 || height < 3 {
        dst_rows.for_each_row_mut(|_, mut row| row.data()[..width].fill(0));
        return Ok(false);
    }

    let mut result = Ok(());
    let mut any = false;
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let dst = dst_row.data();
        if y == 0 || y + 1 == height {
            dst[..width].fill(0);
            return;
        }

        let Some(prev) = src_rows.row(y - 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton erosion source row is outside mask data",
            });
            return;
        };
        let Some(curr) = src_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton erosion source row is outside mask data",
            });
            return;
        };
        let Some(next) = src_rows.row(y + 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton erosion source row is outside mask data",
            });
            return;
        };
        let prev = prev.data();
        let curr = curr.data();
        let next = next.data();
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
            any = true;
        }
    });
    result.map(|()| any)
}

pub(crate) fn skeleton_erode_rect3x3_bounded(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    bounds: MaskBounds,
    clear_bounds: Option<MaskBounds>,
) -> EidosResult<Option<MaskBounds>> {
    validate_same_dimensions(src.as_frame(), dst.as_frame())?;
    if let Some(clear_bounds) = clear_bounds {
        clear_mask_bounds(dst, clear_bounds)?;
    }

    let src_rows = src.as_frame().visible_rows(0)?;
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    if src_rows.len() != dst_rows.len() || src_rows.row_bytes() != dst_rows.row_bytes() {
        return Err(EidosError::IncompatibleFrames {
            reason: "skeleton erosion source and destination shapes differ",
        });
    }
    let height = src_rows.len();
    let width = src_rows.row_bytes();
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

    let mut next_bounds = MaskBounds::empty();
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() || y < min_y || y > max_y {
            return;
        }
        let Some(prev) = src_rows.row(y - 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton erosion source row is outside mask data",
            });
            return;
        };
        let Some(curr) = src_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton erosion source row is outside mask data",
            });
            return;
        };
        let Some(next) = src_rows.row(y + 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton erosion source row is outside mask data",
            });
            return;
        };
        let prev = prev.data();
        let curr = curr.data();
        let next = next.data();
        let dst = dst_row.data();
        if min_x == 1 && max_x == width - 2 {
            dst[0] = 0;
            dst[width - 1] = 0;
            eidos_frame::binary_morphology_3x3_inner_row(
                eidos_frame::BinaryMorphology3x3Mode::Erode,
                prev,
                curr,
                next,
                dst,
            );
            if let Some(first) = eidos_frame::first_nonzero_u8(&dst[1..width - 1]) {
                let first = first + 1;
                let last = eidos_frame::last_nonzero_u8(&dst[1..width - 1])
                    .expect("bounded skeleton erosion row has a first foreground pixel")
                    + 1;
                next_bounds.include(first, y);
                next_bounds.include(last, y);
            }
        } else {
            for x in min_x..=max_x {
                let eroded = prev[x - 1] != 0
                    && prev[x] != 0
                    && prev[x + 1] != 0
                    && curr[x - 1] != 0
                    && curr[x] != 0
                    && curr[x + 1] != 0
                    && next[x - 1] != 0
                    && next[x] != 0
                    && next[x + 1] != 0;
                if eroded {
                    dst[x] = 255;
                    next_bounds.include(x, y);
                }
            }
        }
    });
    result.map(|()| next_bounds.into_option())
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

pub(crate) fn skeleton_accumulate_eroded_minus_dilated_full(
    dst: &mut MaskFrame,
    eroded: &MaskFrame,
    dilate_src: &MaskFrame,
) -> EidosResult<()> {
    let width = dst.as_frame().plane_shape(0)?.width;
    let eroded_rows = eroded.as_frame().visible_rows(0)?;
    let dilate_rows = dilate_src.as_frame().visible_rows(0)?;
    let height = eroded_rows.len();
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    if width < 3 || height < 3 {
        return skeleton_accumulate_eroded_minus_dilated_generic(
            &mut dst_rows,
            eroded_rows,
            dilate_rows,
            width,
            height,
        );
    }

    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(eroded_row) = eroded_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton eroded row is outside mask data",
            });
            return;
        };
        let dst = dst_row.data();
        let eroded = eroded_row.data();
        if y == 0 || y + 1 == height {
            for x in 0..width {
                let opened = match skeleton_dilate3x3_value(dilate_rows, width, height, x, y) {
                    Ok(value) => value,
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                };
                if eroded[x] != 0 && !opened {
                    dst[x] = 255;
                }
            }
            return;
        }

        let Some(prev) = dilate_rows.row(y - 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton dilation row is outside mask data",
            });
            return;
        };
        let Some(curr) = dilate_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton dilation row is outside mask data",
            });
            return;
        };
        let Some(next) = dilate_rows.row(y + 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton dilation row is outside mask data",
            });
            return;
        };
        let prev = prev.data();
        let curr = curr.data();
        let next = next.data();

        for &x in &[0, width - 1] {
            let opened = match skeleton_dilate3x3_value(dilate_rows, width, height, x, y) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            if eroded[x] != 0 && !opened {
                dst[x] = 255;
            }
        }
        accumulate_eroded_minus_dilated_interior([prev, curr, next], eroded, dst, 1..width - 1);
    });
    result
}

/// Sets `dst[x] = 255` for `x` in `columns` where `eroded[x]` is on and the
/// 3x3 window of `rows` around `x` is all background, and notes the
/// backend. `columns` must stay one column inside every row.
fn accumulate_eroded_minus_dilated_interior(
    rows: [&[u8]; 3],
    eroded: &[u8],
    dst: &mut [u8],
    columns: std::ops::Range<usize>,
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

pub(crate) fn skeleton_accumulate_eroded_minus_dilated_generic(
    dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
    eroded_rows: eidos_core::VisibleRows<'_>,
    dilate_rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(eroded_row) = eroded_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton eroded row is outside mask data",
            });
            return;
        };
        for x in 0..width {
            let opened = match skeleton_dilate3x3_value(dilate_rows, width, height, x, y) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            if eroded_row.data()[x] != 0 && !opened {
                dst_row.data()[x] = 255;
            }
        }
    });
    result
}

pub(crate) fn skeleton_accumulate_eroded_minus_dilated_bounded(
    dst: &mut MaskFrame,
    eroded: &MaskFrame,
    dilate_src: &MaskFrame,
    bounds: MaskBounds,
) -> EidosResult<()> {
    let width = dst.as_frame().plane_shape(0)?.width;
    let eroded_rows = eroded.as_frame().visible_rows(0)?;
    let dilate_rows = dilate_src.as_frame().visible_rows(0)?;
    let height = eroded_rows.len();
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    if eroded_rows.row_bytes() != width || dilate_rows.row_bytes() != width || height == 0 {
        return Err(EidosError::IncompatibleFrames {
            reason: "skeleton accumulation source and destination shapes differ",
        });
    }

    let min_x = bounds.min_x.min(width.saturating_sub(1));
    let max_x = bounds.max_x.min(width.saturating_sub(1));
    let min_y = bounds.min_y.min(height.saturating_sub(1));
    let max_y = bounds.max_y.min(height.saturating_sub(1));
    if min_x > max_x || min_y > max_y {
        return Ok(());
    }

    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() || y < min_y || y > max_y {
            return;
        }
        let Some(eroded_row) = eroded_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton eroded row is outside mask data",
            });
            return;
        };
        let dst = dst_row.data();
        let eroded = eroded_row.data();
        if y == 0 || y + 1 == height {
            for x in min_x..=max_x {
                let opened = match skeleton_dilate3x3_value(dilate_rows, width, height, x, y) {
                    Ok(value) => value,
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                };
                if eroded[x] != 0 && !opened {
                    dst[x] = 255;
                }
            }
            return;
        }

        let Some(prev) = dilate_rows.row(y - 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton dilation row is outside mask data",
            });
            return;
        };
        let Some(curr) = dilate_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton dilation row is outside mask data",
            });
            return;
        };
        let Some(next) = dilate_rows.row(y + 1) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "skeleton dilation row is outside mask data",
            });
            return;
        };
        let prev = prev.data();
        let curr = curr.data();
        let next = next.data();

        if min_x == 0 {
            let opened = match skeleton_dilate3x3_value(dilate_rows, width, height, 0, y) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            if eroded[0] != 0 && !opened {
                dst[0] = 255;
            }
        }

        let interior_start = min_x.max(1);
        let interior_end = max_x.min(width.saturating_sub(2));
        if interior_start <= interior_end {
            accumulate_eroded_minus_dilated_interior(
                [prev, curr, next],
                eroded,
                dst,
                interior_start..interior_end + 1,
            );
        }

        if max_x + 1 == width && width > 1 {
            let x = width - 1;
            let opened = match skeleton_dilate3x3_value(dilate_rows, width, height, x, y) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            if eroded[x] != 0 && !opened {
                dst[x] = 255;
            }
        }
    });
    result
}

pub(crate) fn skeleton_dilate3x3_value(
    rows: eidos_core::VisibleRows<'_>,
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
        let row = rows.row(yy).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "skeleton dilation row is outside mask data",
        })?;
        if row.data()[x_min..=x_max].iter().any(|value| *value != 0) {
            return Ok(true);
        }
    }
    Ok(false)
}
