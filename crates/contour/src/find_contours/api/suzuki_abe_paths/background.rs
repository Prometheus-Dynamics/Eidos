use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

impl ContourFinder {
    pub(crate) fn mark_frame_connected_background(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        pixels: usize,
    ) {
        let stage = self.metrics.level().records_detailed().then(Instant::now);
        self.background_marks.ensure_clear(pixels);
        if let Some(stage) = stage {
            self.metrics
                .record_stage_timing(CONTOUR_STAGE_BACKGROUND_CLEAR, stage.elapsed().as_nanos());
        }
        if width == 0 || height == 0 {
            return;
        }
        let stage = self.metrics.level().records_detailed().then(Instant::now);
        if width <= u16::MAX as usize && height <= u16::MAX as usize {
            mark_frame_connected_background_with_queue(
                mask_rows,
                width,
                height,
                &mut self.background_marks,
                &mut self.suzuki_background_runs_u16,
            );
        } else {
            mark_frame_connected_background_with_queue(
                mask_rows,
                width,
                height,
                &mut self.background_marks,
                &mut self.suzuki_background_runs_u32,
            );
        }
        if let Some(stage) = stage {
            self.metrics
                .record_stage_timing(CONTOUR_STAGE_BACKGROUND_SCAN, stage.elapsed().as_nanos());
        }
    }

    pub(crate) fn suzuki_abe_external_scratch_bytes(&self) -> usize {
        self.boundary_marks.capacity_bytes()
            + self.background_marks.capacity_bytes()
            + self.suzuki_background_runs_u16.capacity() * size_of::<u16>()
            + self.suzuki_background_runs_u32.capacity() * size_of::<u32>()
            + self.hierarchy.capacity() * size_of::<ContourHierarchyEntry>()
    }

    #[inline]
    pub(crate) fn is_suzuki_abe_external_start(
        &self,
        row_base: usize,
        row: &[u8],
        x: usize,
    ) -> bool {
        x == 0 || (row[x - 1] == 0 && self.background_marks.is_set(row_base + x - 1))
    }
}

#[inline(always)]
pub(crate) fn advance_zero_u8_row(row: &[u8], mut x: usize, end_exclusive: usize) -> usize {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if let Some(next) = crate::find_contours::rvv::skip_zero(row, x, end_exclusive) {
        return next;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if let Some(next) = crate::find_contours::neon::skip_zero(row, x, end_exclusive) {
        return next;
    }
    while x + 8 <= end_exclusive {
        let chunk = u64::from_ne_bytes(row[x..x + 8].try_into().expect("8-byte row chunk"));
        if chunk != 0 {
            return x + (chunk.trailing_zeros() as usize / 8);
        }
        x += 8;
    }
    while x < end_exclusive && row[x] == 0 {
        x += 1;
    }
    x
}

#[inline(always)]
pub(crate) fn copy_mask_row_to_suzuki_u8_labels(src: &[u8], dst: &mut [u8], width: usize) -> usize {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if let Some(count) = crate::find_contours::rvv::labels_from_mask(src, dst, width) {
        return count;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if let Some(count) = crate::find_contours::neon::labels_from_mask(src, dst, width) {
        return count;
    }
    const LOW_SEVEN_BITS: u64 = 0x7f7f_7f7f_7f7f_7f7f;
    const HIGH_BITS: u64 = 0x8080_8080_8080_8080;

    let mut count = 0usize;
    let mut x = 0usize;
    while x + 8 <= width {
        let chunk = u64::from_ne_bytes(src[x..x + 8].try_into().expect("8-byte mask row chunk"));
        // Exact per-byte nonzero test: the low seven bits of a byte carry into
        // its high bit only when one of them is set, and no carry crosses a
        // byte. (The `x - 0x01.. & !x` zero test flags a 0x01 byte above a
        // zero byte as zero too, which dropped such pixels.)
        let nonzero_bytes = (((chunk & LOW_SEVEN_BITS) + LOW_SEVEN_BITS) | chunk) & HIGH_BITS;
        let labels = nonzero_bytes >> 7;
        dst[x..x + 8].copy_from_slice(&labels.to_ne_bytes());
        count += labels.count_ones() as usize;
        x += 8;
    }
    while x < width {
        let value = u8::from(src[x] != 0);
        count += value as usize;
        dst[x] = value;
        x += 1;
    }
    count
}

#[inline(always)]
pub(crate) fn advance_foreground_u8_row(row: &[u8], mut x: usize, end_exclusive: usize) -> usize {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if let Some(next) = crate::find_contours::rvv::skip_nonzero(row, x, end_exclusive) {
        return next;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if let Some(next) = crate::find_contours::neon::skip_nonzero(row, x, end_exclusive) {
        return next;
    }
    const LOW_BITS: u64 = 0x0101_0101_0101_0101;
    const HIGH_BITS: u64 = 0x8080_8080_8080_8080;
    while x + 8 <= end_exclusive {
        let chunk = u64::from_ne_bytes(row[x..x + 8].try_into().expect("8-byte row chunk"));
        let zero_bytes = chunk.wrapping_sub(LOW_BITS) & !chunk & HIGH_BITS;
        if zero_bytes != 0 {
            return x + (zero_bytes.trailing_zeros() as usize / 8);
        }
        x += 8;
    }
    while x < end_exclusive && row[x] != 0 {
        x += 1;
    }
    x
}

#[inline(always)]
pub(crate) fn advance_suzuki_foreground_u8_row(
    row: &[u8],
    mut x: usize,
    end_exclusive: usize,
    lnbd: &mut i32,
) -> usize {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if let Some(next) = crate::find_contours::rvv::advance_suzuki(row, x, end_exclusive, lnbd) {
        return next;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if let Some(next) = crate::find_contours::neon::advance_suzuki(row, x, end_exclusive, lnbd) {
        return next;
    }
    const PLAIN_FOREGROUND_8: u64 = u64::from_ne_bytes([1; 8]);
    while x + 8 <= end_exclusive {
        let chunk = u64::from_ne_bytes(row[x..x + 8].try_into().expect("8-byte row chunk"));
        if chunk == PLAIN_FOREGROUND_8 {
            x += 8;
            continue;
        }
        for offset in 0..8 {
            let value = suzuki_low_u8(row[x + offset]);
            if value == 0 {
                return x + offset;
            }
            if value > 1 {
                *lnbd = i32::from(value);
            }
        }
        x += 8;
    }
    while x < end_exclusive {
        let value = suzuki_low_u8(row[x]);
        if value == 0 {
            break;
        }
        if value > 1 {
            *lnbd = i32::from(value);
        }
        x += 1;
    }
    x
}

trait BackgroundRunCoord: Copy {
    fn from_usize(value: usize) -> Self;
    fn to_usize(self) -> usize;
}

impl BackgroundRunCoord for u16 {
    #[inline(always)]
    fn from_usize(value: usize) -> Self {
        value as u16
    }

    #[inline(always)]
    fn to_usize(self) -> usize {
        self as usize
    }
}

impl BackgroundRunCoord for u32 {
    #[inline(always)]
    fn from_usize(value: usize) -> Self {
        value as u32
    }

    #[inline(always)]
    fn to_usize(self) -> usize {
        self as usize
    }
}

fn mark_frame_connected_background_with_queue<T>(
    mask_rows: &[&[u8]],
    width: usize,
    height: usize,
    background_marks: &mut MarkPlane,
    queue: &mut Vec<T>,
) where
    T: BackgroundRunCoord,
{
    queue.clear();
    if width == 0 || height == 0 {
        return;
    }
    for x in 0..width {
        try_enqueue_external_background(mask_rows, width, x, 0, background_marks, queue);
        if height > 1 {
            try_enqueue_external_background(
                mask_rows,
                width,
                x,
                height - 1,
                background_marks,
                queue,
            );
        }
    }
    for y in 1..height.saturating_sub(1) {
        try_enqueue_external_background(mask_rows, width, 0, y, background_marks, queue);
        if width > 1 {
            try_enqueue_external_background(
                mask_rows,
                width,
                width - 1,
                y,
                background_marks,
                queue,
            );
        }
    }
    while let (Some(end_x), Some(start_x), Some(y)) = (queue.pop(), queue.pop(), queue.pop()) {
        let y = y.to_usize();
        let start_x = start_x.to_usize();
        let end_x = end_x.to_usize();
        if y > 0 {
            try_enqueue_external_background_runs_in_span(
                mask_rows,
                width,
                y - 1,
                start_x,
                end_x,
                background_marks,
                queue,
            );
        }
        if y + 1 < height {
            try_enqueue_external_background_runs_in_span(
                mask_rows,
                width,
                y + 1,
                start_x,
                end_x,
                background_marks,
                queue,
            );
        }
    }
}

fn try_enqueue_external_background_runs_in_span<T>(
    mask_rows: &[&[u8]],
    width: usize,
    y: usize,
    start_x: usize,
    end_x: usize,
    background_marks: &mut MarkPlane,
    queue: &mut Vec<T>,
) where
    T: BackgroundRunCoord,
{
    let row = mask_rows[y];
    let row_base = y * width;
    let mut x = start_x;
    while x <= end_x {
        let index = row_base + x;
        if !background_marks.is_set(index) && row[x] == 0 {
            try_enqueue_external_background(mask_rows, width, x, y, background_marks, queue);
        }
        x += 1;
    }
}

fn try_enqueue_external_background<T>(
    mask_rows: &[&[u8]],
    width: usize,
    x: usize,
    y: usize,
    background_marks: &mut MarkPlane,
    queue: &mut Vec<T>,
) where
    T: BackgroundRunCoord,
{
    let index = y * width + x;
    if background_marks.is_set(index) || mask_rows[y][x] != 0 {
        return;
    }
    let row = mask_rows[y];
    let row_base = y * width;
    let mut start_x = x;
    while start_x > 0 {
        let next = start_x - 1;
        let next_index = row_base + next;
        if background_marks.is_set(next_index) || row[next] != 0 {
            break;
        }
        start_x = next;
    }
    let mut end_x = x;
    while end_x + 1 < width {
        let next = end_x + 1;
        let next_index = row_base + next;
        if background_marks.is_set(next_index) || row[next] != 0 {
            break;
        }
        end_x = next;
    }
    background_marks.set_range(row_base + start_x, row_base + end_x + 1);
    queue.push(T::from_usize(y));
    queue.push(T::from_usize(start_x));
    queue.push(T::from_usize(end_x));
}
