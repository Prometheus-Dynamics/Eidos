pub(crate) use super::*;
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
        for x in 1..width - 1 {
            let opened = prev[x - 1] != 0
                || prev[x] != 0
                || prev[x + 1] != 0
                || curr[x - 1] != 0
                || curr[x] != 0
                || curr[x + 1] != 0
                || next[x - 1] != 0
                || next[x] != 0
                || next[x + 1] != 0;
            if eroded[x] != 0 && !opened {
                dst[x] = 255;
            }
        }
    });
    result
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
            for x in interior_start..=interior_end {
                let opened = prev[x - 1] != 0
                    || prev[x] != 0
                    || prev[x + 1] != 0
                    || curr[x - 1] != 0
                    || curr[x] != 0
                    || curr[x + 1] != 0
                    || next[x - 1] != 0
                    || next[x] != 0
                    || next[x + 1] != 0;
                if eroded[x] != 0 && !opened {
                    dst[x] = 255;
                }
            }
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

pub(crate) fn zhang_suen_thinning(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    current: &mut Vec<u8>,
    marks_u16: &mut Vec<u16>,
    marks_u32: &mut Vec<u32>,
) -> EidosResult<SkeletonizeStats> {
    let rows = src.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    let pixels = width.saturating_mul(height);
    if pixels > u32::MAX as usize {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "Zhang-Suen mark indices exceed u32 pixel index capacity",
        });
    }
    if let Some(dst_state) = dst.as_frame_mut().try_as_contiguous_visible_plane_mut(0)? {
        current.clear();
        current.shrink_to_fit();
        if pixels <= u16::MAX as usize {
            return zhang_suen_thinning_contiguous(rows, width, height, dst_state, marks_u16);
        }
        return zhang_suen_thinning_contiguous(rows, width, height, dst_state, marks_u32);
    }

    if current.len() != pixels {
        current.resize(pixels, 0);
    }
    let mut active = ScanBounds::empty();
    for y in 0..height {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Zhang-Suen source row is outside mask data",
        })?;
        for x in 0..width {
            let foreground = row.data()[x] != 0;
            current[y * width + x] = u8::from(foreground);
            if foreground {
                active.include(x, y);
            }
        }
    }

    if pixels <= u16::MAX as usize {
        let stats = zhang_suen_thin_current(current, marks_u16, width, height, active);
        write_zhang_suen_output(dst, current, width)?;
        return Ok(stats);
    } else {
        let stats = zhang_suen_thin_current(current, marks_u32, width, height, active);
        write_zhang_suen_output(dst, current, width)?;
        return Ok(stats);
    }
}

pub(crate) fn zhang_suen_thinning_contiguous(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    current: &mut [u8],
    marks: &mut impl ZhangSuenMarkBuffer,
) -> EidosResult<SkeletonizeStats> {
    if current.len() < width.saturating_mul(height) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "Zhang-Suen destination plane is smaller than visible mask",
        });
    }
    let mut active = ScanBounds::empty();
    for y in 0..height {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Zhang-Suen source row is outside mask data",
        })?;
        let dst_row = &mut current[y * width..(y + 1) * width];
        for x in 0..width {
            let foreground = row.data()[x] != 0;
            dst_row[x] = u8::from(foreground);
            if foreground {
                active.include(x, y);
            }
        }
    }

    let stats = zhang_suen_thin_current(current, marks, width, height, active);

    for value in &mut current[..width.saturating_mul(height)] {
        *value = if *value != 0 { 255 } else { 0 };
    }
    Ok(stats)
}

fn write_zhang_suen_output(dst: &mut MaskFrame, current: &[u8], width: usize) -> EidosResult<()> {
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    dst_rows.for_each_row_mut(|y, mut row| {
        for x in 0..width {
            row.data()[x] = if current[y * width + x] != 0 { 255 } else { 0 };
        }
    });
    Ok(())
}

pub(crate) fn zhang_suen_thin_current(
    current: &mut [u8],
    marks: &mut impl ZhangSuenMarkBuffer,
    width: usize,
    height: usize,
    active: ScanBounds,
) -> SkeletonizeStats {
    let mut stats = SkeletonizeStats::default();
    if width >= 3 && height >= 3 && !active.is_empty() {
        let mut first_bounds = active.expanded(width, height);
        loop {
            let skipped_before = height.saturating_sub(first_bounds.height()) as u64;
            stats.active_pixels = stats
                .active_pixels
                .saturating_add(first_bounds.area() as u64);
            let first_changed = zhang_suen_subiteration(current, marks, width, first_bounds, false);
            let second_scan_bounds = first_changed
                .map(|changed| changed.bounds)
                .unwrap_or(first_bounds);
            let skipped_between = height.saturating_sub(second_scan_bounds.height()) as u64;
            stats.active_pixels = stats
                .active_pixels
                .saturating_add(second_scan_bounds.area() as u64);
            let second_changed =
                zhang_suen_subiteration(current, marks, width, second_scan_bounds, true);
            stats.iterations = stats.iterations.saturating_add(1);
            stats.skipped_rows = stats
                .skipped_rows
                .saturating_add(skipped_before.saturating_add(skipped_between));
            stats.changed_pixels = stats.changed_pixels.saturating_add(
                first_changed
                    .map(|changed| changed.changed_pixels as u64)
                    .unwrap_or(0)
                    .saturating_add(
                        second_changed
                            .map(|changed| changed.changed_pixels as u64)
                            .unwrap_or(0),
                    ),
            );
            let next_bounds = match (first_changed, second_changed) {
                (Some(first), Some(second)) => {
                    Some(first.bounds.union(second.bounds).expanded(width, height))
                }
                (Some(first), None) => Some(first.bounds.expanded(width, height)),
                (None, Some(second)) => Some(second.bounds.expanded(width, height)),
                (None, None) => None,
            };
            let Some(next_bounds) = next_bounds else {
                break;
            };
            first_bounds = next_bounds;
        }
    }
    stats
}

#[derive(Clone, Copy)]
pub(crate) struct ScanBounds {
    min_x: usize,
    min_y: usize,
    max_x: usize,
    max_y: usize,
}

impl ScanBounds {
    fn empty() -> Self {
        Self {
            min_x: usize::MAX,
            min_y: usize::MAX,
            max_x: 0,
            max_y: 0,
        }
    }

    fn is_empty(self) -> bool {
        self.min_x == usize::MAX
    }

    fn include(&mut self, x: usize, y: usize) {
        self.min_x = self.min_x.min(x);
        self.min_y = self.min_y.min(y);
        self.max_x = self.max_x.max(x);
        self.max_y = self.max_y.max(y);
    }

    fn expanded(self, width: usize, height: usize) -> Self {
        if self.is_empty() {
            return self;
        }
        Self {
            min_x: self.min_x.saturating_sub(1).max(1),
            min_y: self.min_y.saturating_sub(1).max(1),
            max_x: self.max_x.saturating_add(1).min(width.saturating_sub(2)),
            max_y: self.max_y.saturating_add(1).min(height.saturating_sub(2)),
        }
    }

    fn height(self) -> usize {
        if self.is_empty() {
            return 0;
        }
        self.max_y.saturating_sub(self.min_y).saturating_add(1)
    }

    fn area(self) -> usize {
        if self.is_empty() {
            return 0;
        }
        self.max_x
            .saturating_sub(self.min_x)
            .saturating_add(1)
            .saturating_mul(self.height())
    }

    fn union(self, other: Self) -> Self {
        if self.is_empty() {
            return other;
        }
        if other.is_empty() {
            return self;
        }
        Self {
            min_x: self.min_x.min(other.min_x),
            min_y: self.min_y.min(other.min_y),
            max_x: self.max_x.max(other.max_x),
            max_y: self.max_y.max(other.max_y),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct ZhangSuenChanged {
    bounds: ScanBounds,
    changed_pixels: usize,
}

pub(crate) fn zhang_suen_subiteration(
    current: &mut [u8],
    marks: &mut impl ZhangSuenMarkBuffer,
    width: usize,
    bounds: ScanBounds,
    second: bool,
) -> Option<ZhangSuenChanged> {
    marks.clear();
    if bounds.is_empty() || bounds.min_x > bounds.max_x || bounds.min_y > bounds.max_y {
        return None;
    }
    let mut changed_bounds = ScanBounds::empty();
    for y in bounds.min_y..=bounds.max_y {
        let row_start = y * width;
        let scan_start = row_start + bounds.min_x;
        let scan_end = row_start + bounds.max_x + 1;
        let scan = &current[scan_start..scan_end];
        let Some(first_foreground) = eidos_frame::first_nonzero_u8(scan) else {
            continue;
        };
        let Some(last_foreground) = eidos_frame::last_nonzero_u8(scan) else {
            continue;
        };
        let x_start = bounds.min_x + first_foreground;
        let x_end = bounds.min_x + last_foreground;
        for x in x_start..=x_end {
            let index = y * width + x;
            if current[index] == 0 {
                continue;
            }
            let p2 = current[index - width];
            let p3 = current[index - width + 1];
            let p4 = current[index + 1];
            let p5 = current[index + width + 1];
            let p6 = current[index + width];
            let p7 = current[index + width - 1];
            let p8 = current[index - 1];
            let p9 = current[index - width - 1];
            let neighbors = p2 + p3 + p4 + p5 + p6 + p7 + p8 + p9;
            if !(2..=6).contains(&neighbors) {
                continue;
            }
            let transitions = u8::from(p2 == 0 && p3 != 0)
                + u8::from(p3 == 0 && p4 != 0)
                + u8::from(p4 == 0 && p5 != 0)
                + u8::from(p5 == 0 && p6 != 0)
                + u8::from(p6 == 0 && p7 != 0)
                + u8::from(p7 == 0 && p8 != 0)
                + u8::from(p8 == 0 && p9 != 0)
                + u8::from(p9 == 0 && p2 != 0);
            if transitions != 1 {
                continue;
            }
            let should_delete = if second {
                p2 * p4 * p8 == 0 && p2 * p6 * p8 == 0
            } else {
                p2 * p4 * p6 == 0 && p4 * p6 * p8 == 0
            };
            if should_delete {
                marks.push_mark(index);
                changed_bounds.include(x, y);
            }
        }
    }
    let changed_pixels = marks.len();
    for mark_index in 0..changed_pixels {
        current[marks.mark_at(mark_index)] = 0;
    }
    marks.clear();
    (changed_pixels != 0).then_some(ZhangSuenChanged {
        bounds: changed_bounds,
        changed_pixels,
    })
}

pub(crate) trait ZhangSuenMarkBuffer {
    fn clear(&mut self);
    fn len(&self) -> usize;
    fn push_mark(&mut self, index: usize);
    fn mark_at(&self, index: usize) -> usize;
}

impl ZhangSuenMarkBuffer for Vec<u16> {
    #[inline(always)]
    fn clear(&mut self) {
        Vec::clear(self);
    }

    #[inline(always)]
    fn len(&self) -> usize {
        Vec::len(self)
    }

    #[inline(always)]
    fn push_mark(&mut self, index: usize) {
        self.push(index as u16);
    }

    #[inline(always)]
    fn mark_at(&self, index: usize) -> usize {
        self[index] as usize
    }
}

impl ZhangSuenMarkBuffer for Vec<u32> {
    #[inline(always)]
    fn clear(&mut self) {
        Vec::clear(self);
    }

    #[inline(always)]
    fn len(&self) -> usize {
        Vec::len(self)
    }

    #[inline(always)]
    fn push_mark(&mut self, index: usize) {
        self.push(index as u32);
    }

    #[inline(always)]
    fn mark_at(&self, index: usize) -> usize {
        self[index] as usize
    }
}
