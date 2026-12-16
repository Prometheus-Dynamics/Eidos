use super::*;
use eidos_core::FrameLeaseCompat as _;

pub(in crate::components) fn component_roi_rows<'a>(
    mask: &'a eidos_core::MaskFrame,
    roi: eidos_frame::FrameRoi,
) -> EidosResult<(ComponentRoiRows<'a>, usize, usize, u32, u32)> {
    validate_mask_dst(mask)?;
    if roi.width == 0 || roi.height == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "component ROI must be non-empty",
        });
    }

    let frame = mask.as_frame();
    let descriptor = frame.descriptor();
    let right = roi
        .x
        .checked_add(roi.width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "component ROI x range overflowed",
        })?;
    let bottom = roi
        .y
        .checked_add(roi.height)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "component ROI y range overflowed",
        })?;
    if right > descriptor.width || bottom > descriptor.height {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "component ROI is outside mask bounds",
        });
    }

    let rows = frame.visible_rows(0)?;
    let start_x = roi.x as usize;
    let end_x = right as usize;
    for y in roi.y as usize..bottom as usize {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "component ROI row is outside frame data",
        })?;
        row.data()
            .get(start_x..end_x)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "component ROI row slice is outside frame data",
            })?;
    }

    Ok((
        ComponentRoiRows {
            rows,
            y_start: roi.y as usize,
            start_x,
            end_x,
        },
        roi.width as usize,
        roi.height as usize,
        roi.x,
        roi.y,
    ))
}

pub(in crate::components) trait ComponentRowSource {
    fn row(&self, y: usize, reason: &'static str) -> EidosResult<&[u8]>;
}

pub(in crate::components) struct ComponentRoiRows<'a> {
    rows: eidos_core::VisibleRows<'a>,
    y_start: usize,
    start_x: usize,
    end_x: usize,
}

impl ComponentRowSource for ComponentRoiRows<'_> {
    fn row(&self, y: usize, reason: &'static str) -> EidosResult<&[u8]> {
        let row = self
            .rows
            .row(self.y_start.saturating_add(y))
            .ok_or(EidosError::InvalidFrameDescriptor { reason })?;
        row.data()
            .get(self.start_x..self.end_x)
            .ok_or(EidosError::InvalidFrameDescriptor { reason })
    }
}

impl ComponentRowSource for eidos_core::VisibleRows<'_> {
    // Clippy's lazy-evaluation lint assumes building the error is free, but
    // EidosError has drop glue: built eagerly, every call drops it again.
    #[allow(clippy::unnecessary_lazy_evaluations)]
    fn row(&self, y: usize, reason: &'static str) -> EidosResult<&[u8]> {
        self.row(y)
            .map(|row| row.data())
            .ok_or_else(|| EidosError::InvalidFrameDescriptor { reason })
    }
}

impl ComponentRowSource for eidos_core::RowSlice<'_> {
    // Clippy's lazy-evaluation lint assumes building the error is free, but
    // EidosError has drop glue: built eagerly, every call drops it again.
    #[allow(clippy::unnecessary_lazy_evaluations)]
    fn row(&self, y: usize, reason: &'static str) -> EidosResult<&[u8]> {
        eidos_core::RowSlice::row(self, y)
            .map(|row| row.data())
            .ok_or_else(|| EidosError::InvalidFrameDescriptor { reason })
    }
}

impl ComponentRowSource for [&[u8]] {
    fn row(&self, y: usize, reason: &'static str) -> EidosResult<&[u8]> {
        self.get(y)
            .copied()
            .ok_or(EidosError::InvalidFrameDescriptor { reason })
    }
}

/// Validates `mask` and returns its visible rows with their width and height.
pub(in crate::components) fn full_mask_rows(
    mask: &eidos_core::MaskFrame,
) -> EidosResult<(eidos_core::VisibleRows<'_>, usize, usize)> {
    validate_mask_dst(mask)?;
    let rows = mask.as_frame().visible_rows(0)?;
    let (width, height) = (rows.row_bytes(), rows.len());
    Ok((rows, width, height))
}
