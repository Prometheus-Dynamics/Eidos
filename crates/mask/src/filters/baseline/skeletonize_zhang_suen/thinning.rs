pub(crate) use super::*;

pub(crate) struct ZhangSuenThinningWork<'a> {
    pub(crate) current: &'a mut Vec<u8>,
    pub(crate) marks_u16: &'a mut Vec<u16>,
    pub(crate) marks_u32: &'a mut Vec<u32>,
    pub(crate) scans: ZhangSuenScanWork<'a>,
}

pub(crate) struct ZhangSuenScanWork<'a> {
    pub(crate) scan_a: &'a mut Vec<ZhangSuenRowRange>,
    pub(crate) scan_b: &'a mut Vec<ZhangSuenRowRange>,
    pub(crate) active_a: &'a mut Vec<u32>,
    pub(crate) active_b: &'a mut Vec<u32>,
}

pub(crate) fn zhang_suen_thinning(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    mut work: ZhangSuenThinningWork<'_>,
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
        work.current.clear();
        work.current.shrink_to_fit();
        if pixels <= u16::MAX as usize {
            return zhang_suen_thinning_contiguous(
                rows,
                width,
                height,
                dst_state,
                &mut *work.marks_u16,
                &mut work.scans,
            );
        }
        return zhang_suen_thinning_contiguous(
            rows,
            width,
            height,
            dst_state,
            &mut *work.marks_u32,
            &mut work.scans,
        );
    }

    if work.current.len() != pixels {
        work.current.resize(pixels, 0);
    }
    let mut active = ScanBounds::empty();
    for y in 0..height {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Zhang-Suen source row is outside mask data",
        })?;
        for x in 0..width {
            let foreground = row.data()[x] != 0;
            work.current[y * width + x] = u8::from(foreground);
            if foreground {
                active.include(x, y);
            }
        }
    }

    if pixels <= u16::MAX as usize {
        let stats = zhang_suen_thin_current(
            work.current,
            &mut *work.marks_u16,
            width,
            height,
            active,
            &mut work.scans,
        );
        write_zhang_suen_output(dst, work.current, width)?;
        Ok(stats)
    } else {
        let stats = zhang_suen_thin_current(
            work.current,
            &mut *work.marks_u32,
            width,
            height,
            active,
            &mut work.scans,
        );
        write_zhang_suen_output(dst, work.current, width)?;
        Ok(stats)
    }
}

pub(crate) fn zhang_suen_thinning_contiguous(
    rows: eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    current: &mut [u8],
    marks: &mut impl ZhangSuenMarkBuffer,
    scans: &mut ZhangSuenScanWork<'_>,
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
        for (x, (dst, &value)) in dst_row
            .iter_mut()
            .zip(row.data().iter())
            .take(width)
            .enumerate()
        {
            let foreground = value != 0;
            *dst = u8::from(foreground);
            if foreground {
                active.include(x, y);
            }
        }
    }

    let stats = zhang_suen_thin_current(current, marks, width, height, active, scans);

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
    scans: &mut ZhangSuenScanWork<'_>,
) -> SkeletonizeStats {
    let mut stats = SkeletonizeStats::default();
    if width >= 3 && height >= 3 && !active.is_empty() {
        let mut first_rows =
            ZhangSuenScanRows::new(&mut *scans.scan_a, &mut *scans.active_a, height);
        let mut second_rows =
            ZhangSuenScanRows::new(&mut *scans.scan_b, &mut *scans.active_b, height);
        first_rows.set_from_bounds(active.expanded(width, height));
        loop {
            let skipped_before = height.saturating_sub(first_rows.active_len()) as u64;
            stats.active_pixels = stats.active_pixels.saturating_add(first_rows.area() as u64);
            let first_changed = zhang_suen_subiteration_rows(
                current,
                marks,
                width,
                &first_rows,
                false,
                &mut second_rows,
            );
            if first_changed.is_none() {
                second_rows.copy_from(&first_rows);
            }
            let skipped_between = height.saturating_sub(second_rows.active_len()) as u64;
            stats.active_pixels = stats
                .active_pixels
                .saturating_add(second_rows.area() as u64);
            let second_changed = zhang_suen_subiteration_rows(
                current,
                marks,
                width,
                &second_rows,
                true,
                &mut first_rows,
            );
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
            if first_changed.is_none() && second_changed.is_none() {
                break;
            }
            if second_changed.is_some() {
                first_rows.merge_from(&second_rows);
            } else if first_changed.is_some() {
                first_rows.copy_from(&second_rows);
            }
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
}

pub(crate) struct ZhangSuenScanRows<'a> {
    ranges: &'a mut Vec<ZhangSuenRowRange>,
    active_rows: &'a mut Vec<u32>,
}

impl<'a> ZhangSuenScanRows<'a> {
    fn new(
        ranges: &'a mut Vec<ZhangSuenRowRange>,
        active_rows: &'a mut Vec<u32>,
        height: usize,
    ) -> Self {
        if ranges.len() < height {
            ranges.resize(height, ZhangSuenRowRange::empty());
        }
        let mut rows = Self {
            ranges,
            active_rows,
        };
        rows.clear();
        rows
    }

    fn clear(&mut self) {
        for row in self.active_rows.drain(..) {
            self.ranges[row as usize] = ZhangSuenRowRange::empty();
        }
    }

    fn active_len(&self) -> usize {
        self.active_rows.len()
    }

    fn area(&self) -> usize {
        self.active_rows
            .iter()
            .map(|row| self.ranges[*row as usize].width())
            .sum()
    }

    fn set_from_bounds(&mut self, bounds: ScanBounds) {
        self.clear();
        if bounds.is_empty() || bounds.min_x > bounds.max_x || bounds.min_y > bounds.max_y {
            return;
        }
        for y in bounds.min_y..=bounds.max_y {
            self.ranges[y] = ZhangSuenRowRange {
                min_x: bounds.min_x as u32,
                max_x: bounds.max_x as u32,
            };
            self.active_rows.push(y as u32);
        }
    }

    fn copy_from(&mut self, other: &ZhangSuenScanRows<'_>) {
        self.clear();
        self.active_rows.reserve(other.active_rows.len());
        for row in other.active_rows.iter().copied() {
            let row_index = row as usize;
            self.ranges[row_index] = other.ranges[row_index];
            self.active_rows.push(row);
        }
    }

    fn merge_from(&mut self, other: &ZhangSuenScanRows<'_>) {
        self.active_rows.reserve(other.active_rows.len());
        for row in other.active_rows.iter().copied() {
            let row_index = row as usize;
            let other_range = other.ranges[row_index];
            if self.ranges[row_index].is_empty() {
                self.ranges[row_index] = other_range;
                self.active_rows.push(row);
            } else {
                self.ranges[row_index].include(other_range.min_x(), other_range.max_x());
            }
        }
    }

    fn include_expanded_pixel(&mut self, x: usize, y: usize, width: usize, height: usize) {
        if width < 3 || height < 3 {
            return;
        }
        let min_y = y.saturating_sub(1).max(1);
        let max_y = y.saturating_add(1).min(height.saturating_sub(2));
        let min_x = x.saturating_sub(1).max(1);
        let max_x = x.saturating_add(1).min(width.saturating_sub(2));
        if min_x > max_x || min_y > max_y {
            return;
        }
        for yy in min_y..=max_y {
            if self.ranges[yy].is_empty() {
                self.active_rows.push(yy as u32);
            }
            self.ranges[yy].include(min_x, max_x);
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct ZhangSuenChanged {
    changed_pixels: usize,
}

pub(crate) fn zhang_suen_subiteration_rows(
    current: &mut [u8],
    marks: &mut impl ZhangSuenMarkBuffer,
    width: usize,
    rows: &ZhangSuenScanRows<'_>,
    second: bool,
    changed_rows: &mut ZhangSuenScanRows<'_>,
) -> Option<ZhangSuenChanged> {
    marks.clear();
    changed_rows.clear();
    if rows.active_rows.is_empty() {
        return None;
    }
    let height = rows.ranges.len();
    for y in rows.active_rows.iter().copied().map(|row| row as usize) {
        let range = rows.ranges[y];
        if range.is_empty() || range.min_x() > range.max_x() {
            continue;
        }
        let row_start = y * width;
        let scan_start = row_start + range.min_x();
        let scan_end = row_start + range.max_x() + 1;
        let scan = &current[scan_start..scan_end];
        let Some(first_foreground) = eidos_frame::first_nonzero_u8(scan) else {
            continue;
        };
        let Some(last_foreground) = eidos_frame::last_nonzero_u8(scan) else {
            continue;
        };
        let x_start = range.min_x() + first_foreground;
        let x_end = range.min_x() + last_foreground;
        for x in x_start..=x_end {
            let index = row_start + x;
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
            }
        }
    }
    let changed_pixels = marks.len();
    for mark_index in 0..changed_pixels {
        let index = marks.mark_at(mark_index);
        current[index] = 0;
        changed_rows.include_expanded_pixel(index % width, index / width, width, height);
    }
    marks.clear();
    (changed_pixels != 0).then_some(ZhangSuenChanged { changed_pixels })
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
