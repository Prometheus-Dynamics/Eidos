pub(crate) use super::*;
pub(crate) fn hysteresis_threshold_rows(
    config: HysteresisThresholdConfig,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut MaskFrame,
    scratch: &mut Scratch,
) -> EidosResult<HysteresisThresholdDiagnostics> {
    let height = src.len();
    let width = src.width();
    let pixels = width.saturating_mul(height);
    if pixels > u32::MAX as usize {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "hysteresis queue exceeds u32 pixel index capacity",
        });
    }
    let low = config.low.min(config.high);
    let high = config.low.max(config.high);
    let packed_classification_len = if matches!(src.kind(), LumaSourceKind::PackedColor(_)) {
        width
    } else {
        0
    };
    if pixels <= u16::MAX as usize {
        let (packed_classification, queue) =
            scratch.named_bytes_and_u16_stack_buffer("hysteresis-state", packed_classification_len);
        return hysteresis_threshold_rows_with_queue(
            src,
            dst,
            width,
            height,
            low,
            high,
            packed_classification,
            queue,
        );
    }
    let (packed_classification, queue) =
        scratch.named_bytes_and_u32_stack_buffer("hysteresis-state", packed_classification_len);
    hysteresis_threshold_rows_with_queue(
        src,
        dst,
        width,
        height,
        low,
        high,
        packed_classification,
        queue,
    )
}

fn hysteresis_threshold_rows_with_queue<Q: HysteresisQueue>(
    src: eidos_frame::LumaRows<'_>,
    dst: &mut MaskFrame,
    width: usize,
    height: usize,
    low: u8,
    high: u8,
    packed_classification: &mut [u8],
    queue: &mut Q,
) -> EidosResult<HysteresisThresholdDiagnostics> {
    const STRONG: u8 = 2;
    const WEAK: u8 = 1;
    let mut diagnostics = HysteresisThresholdDiagnostics {
        classified_pixels: width.saturating_mul(height),
        ..HysteresisThresholdDiagnostics::default()
    };

    let mut planes = dst.as_frame_mut().planes_mut();
    let plane = planes
        .get_mut(0)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "hysteresis threshold output has no writable plane",
        })?;
    let stride = plane.stride();
    let state = plane.data();

    let classify_start = std::time::Instant::now();
    for y in 0..height {
        let row = src.row(y)?;
        let row_start = y * stride;
        classify_hysteresis_row(
            row,
            low,
            high,
            &mut state[row_start..row_start + width],
            packed_classification,
        )?;
        for value in &state[row_start..row_start + width] {
            if *value == STRONG {
                diagnostics.initial_strong_pixels =
                    diagnostics.initial_strong_pixels.saturating_add(1);
            } else if *value == WEAK {
                diagnostics.initial_weak_pixels = diagnostics.initial_weak_pixels.saturating_add(1);
            }
        }
    }
    diagnostics.classify_time_ns = classify_start.elapsed().as_nanos();

    let mut queued_promotions = 0usize;
    let mut queue_high_water = 0usize;
    let propagation_start = std::time::Instant::now();
    if stride == width {
        for y in 0..height {
            let row_start = y * width;
            let mut next_x = 0usize;
            while let Some(offset) =
                next_hysteresis_strong(&state[row_start..row_start + width], next_x)
            {
                let x = next_x + offset;
                let index = row_start + x;
                promote_weak_hysteresis_neighbors_contiguous_scan(
                    state, queue, width, height, x, y, index,
                );
                next_x = x + 1;
            }
            drain_hysteresis_queue_contiguous_scan_if_large(
                state,
                queue,
                width,
                height,
                row_start + width.saturating_sub(1),
                &mut queued_promotions,
                &mut queue_high_water,
            );
        }

        drain_hysteresis_queue_contiguous(
            state,
            queue,
            width,
            height,
            &mut queued_promotions,
            &mut queue_high_water,
        );
    } else {
        for y in 0..height {
            let row_start = y * stride;
            let mut next_x = 0usize;
            while let Some(offset) =
                next_hysteresis_strong(&state[row_start..row_start + width], next_x)
            {
                let x = next_x + offset;
                promote_weak_hysteresis_neighbors_strided_scan(
                    state,
                    queue,
                    width,
                    height,
                    stride,
                    x,
                    y,
                    y * width + x,
                );
                next_x = x + 1;
            }
            drain_hysteresis_queue_strided_scan_if_large(
                state,
                queue,
                width,
                height,
                stride,
                y * width + width.saturating_sub(1),
                &mut queued_promotions,
                &mut queue_high_water,
            );
        }

        drain_hysteresis_queue_strided(
            state,
            queue,
            width,
            height,
            stride,
            &mut queued_promotions,
            &mut queue_high_water,
        );
    }
    diagnostics.propagation_time_ns = propagation_start.elapsed().as_nanos();
    diagnostics.promoted_weak_pixels = queued_promotions;
    diagnostics.queue_high_water = queue_high_water;

    let finalize_start = std::time::Instant::now();
    for y in 0..height {
        let row_start = y * stride;
        let row = &mut state[row_start..row_start + width];
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        let start = super::neon::finalize_hysteresis_state_row(row);
        #[cfg(all(
            not(all(feature = "neon", target_arch = "aarch64")),
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64")
        ))]
        let start = super::x86::finalize_hysteresis_state_row(row);
        #[cfg(not(any(
            all(feature = "neon", target_arch = "aarch64"),
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
        )))]
        let start = 0usize;
        for value in &mut row[start..] {
            *value = if *value == STRONG { 255 } else { 0 };
        }
    }
    diagnostics.finalize_time_ns = finalize_start.elapsed().as_nanos();
    Ok(diagnostics)
}

#[inline]
fn next_hysteresis_strong(row: &[u8], start: usize) -> Option<usize> {
    const STRONG: u8 = 2;
    row.get(start..)?.iter().position(|value| *value == STRONG)
}

pub(crate) trait HysteresisQueue {
    fn queue_len(&self) -> usize;
    fn queue_index(&self, index: usize) -> usize;
    fn push_index(&mut self, index: usize);
    fn clear_queue(&mut self);
}

impl HysteresisQueue for Vec<u16> {
    #[inline(always)]
    fn queue_len(&self) -> usize {
        self.len()
    }

    #[inline(always)]
    fn queue_index(&self, index: usize) -> usize {
        self[index] as usize
    }

    #[inline(always)]
    fn push_index(&mut self, index: usize) {
        self.push(index as u16);
    }

    #[inline(always)]
    fn clear_queue(&mut self) {
        self.clear();
    }
}

impl HysteresisQueue for Vec<u32> {
    #[inline(always)]
    fn queue_len(&self) -> usize {
        self.len()
    }

    #[inline(always)]
    fn queue_index(&self, index: usize) -> usize {
        self[index] as usize
    }

    #[inline(always)]
    fn push_index(&mut self, index: usize) {
        self.push(index as u32);
    }

    #[inline(always)]
    fn clear_queue(&mut self) {
        self.clear();
    }
}

#[inline]
fn drain_hysteresis_queue_contiguous_scan_if_large<Q: HysteresisQueue>(
    state: &mut [u8],
    queue: &mut Q,
    width: usize,
    height: usize,
    scan_index: usize,
    queued_promotions: &mut usize,
    queue_high_water: &mut usize,
) {
    if queue.queue_len() >= 4096 {
        drain_hysteresis_queue_contiguous_scan(
            state,
            queue,
            width,
            height,
            scan_index,
            queued_promotions,
            queue_high_water,
        );
    }
}

fn drain_hysteresis_queue_contiguous<Q: HysteresisQueue>(
    state: &mut [u8],
    queue: &mut Q,
    width: usize,
    height: usize,
    queued_promotions: &mut usize,
    queue_high_water: &mut usize,
) {
    let mut head = 0usize;
    while head < queue.queue_len() {
        *queue_high_water = (*queue_high_water).max(queue.queue_len());
        let index = queue.queue_index(head);
        head += 1;
        let x = index % width;
        let y = index / width;
        promote_weak_hysteresis_neighbors_contiguous(state, queue, width, height, x, y);
    }
    *queue_high_water = (*queue_high_water).max(queue.queue_len());
    *queued_promotions = queued_promotions.saturating_add(queue.queue_len());
    queue.clear_queue();
}

fn drain_hysteresis_queue_contiguous_scan<Q: HysteresisQueue>(
    state: &mut [u8],
    queue: &mut Q,
    width: usize,
    height: usize,
    scan_index: usize,
    queued_promotions: &mut usize,
    queue_high_water: &mut usize,
) {
    let mut head = 0usize;
    while head < queue.queue_len() {
        *queue_high_water = (*queue_high_water).max(queue.queue_len());
        let index = queue.queue_index(head);
        head += 1;
        let x = index % width;
        let y = index / width;
        promote_weak_hysteresis_neighbors_contiguous_scan(
            state,
            queue,
            width,
            height,
            x,
            y,
            index.max(scan_index),
        );
    }
    *queue_high_water = (*queue_high_water).max(queue.queue_len());
    *queued_promotions = queued_promotions.saturating_add(queue.queue_len());
    queue.clear_queue();
}

#[inline]
fn drain_hysteresis_queue_strided_scan_if_large<Q: HysteresisQueue>(
    state: &mut [u8],
    queue: &mut Q,
    width: usize,
    height: usize,
    stride: usize,
    scan_index: usize,
    queued_promotions: &mut usize,
    queue_high_water: &mut usize,
) {
    if queue.queue_len() >= 4096 {
        drain_hysteresis_queue_strided_scan(
            state,
            queue,
            width,
            height,
            stride,
            scan_index,
            queued_promotions,
            queue_high_water,
        );
    }
}

fn drain_hysteresis_queue_strided_scan<Q: HysteresisQueue>(
    state: &mut [u8],
    queue: &mut Q,
    width: usize,
    height: usize,
    stride: usize,
    scan_index: usize,
    queued_promotions: &mut usize,
    queue_high_water: &mut usize,
) {
    let mut head = 0usize;
    while head < queue.queue_len() {
        *queue_high_water = (*queue_high_water).max(queue.queue_len());
        let index = queue.queue_index(head);
        head += 1;
        let x = index % width;
        let y = index / width;
        promote_weak_hysteresis_neighbors_strided_scan(
            state,
            queue,
            width,
            height,
            stride,
            x,
            y,
            index.max(scan_index),
        );
    }
    *queue_high_water = (*queue_high_water).max(queue.queue_len());
    *queued_promotions = queued_promotions.saturating_add(queue.queue_len());
    queue.clear_queue();
}

fn drain_hysteresis_queue_strided<Q: HysteresisQueue>(
    state: &mut [u8],
    queue: &mut Q,
    width: usize,
    height: usize,
    stride: usize,
    queued_promotions: &mut usize,
    queue_high_water: &mut usize,
) {
    let mut head = 0usize;
    while head < queue.queue_len() {
        *queue_high_water = (*queue_high_water).max(queue.queue_len());
        let index = queue.queue_index(head);
        head += 1;
        let x = index % width;
        let y = index / width;
        promote_weak_hysteresis_neighbors_strided(state, queue, width, height, stride, x, y);
    }
    *queue_high_water = (*queue_high_water).max(queue.queue_len());
    *queued_promotions = queued_promotions.saturating_add(queue.queue_len());
    queue.clear_queue();
}

pub(crate) fn classify_hysteresis_row(
    row: eidos_frame::LumaRow<'_>,
    low: u8,
    high: u8,
    state: &mut [u8],
    packed_classification: &mut [u8],
) -> EidosResult<()> {
    match row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            #[cfg(all(feature = "neon", target_arch = "aarch64"))]
            let start = super::neon::classify_hysteresis_native_row(row.data(), low, high, state);
            #[cfg(all(
                not(all(feature = "neon", target_arch = "aarch64")),
                feature = "x86",
                any(target_arch = "x86", target_arch = "x86_64")
            ))]
            let start = super::x86::classify_hysteresis_native_row(row.data(), low, high, state);
            #[cfg(not(any(
                all(feature = "neon", target_arch = "aarch64"),
                all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
            )))]
            let start = 0usize;
            classify_hysteresis_native_row(&row.data()[start..], low, high, &mut state[start..]);
        }
        LumaSourceKind::Yuyv => {
            #[cfg(all(feature = "neon", target_arch = "aarch64"))]
            let start = super::neon::classify_hysteresis_strided2_row(row.data(), low, high, state);
            #[cfg(all(
                not(all(feature = "neon", target_arch = "aarch64")),
                feature = "x86",
                any(target_arch = "x86", target_arch = "x86_64")
            ))]
            let start = super::x86::classify_hysteresis_strided2_row(row.data(), low, high, state);
            #[cfg(not(any(
                all(feature = "neon", target_arch = "aarch64"),
                all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
            )))]
            let start = 0usize;
            classify_hysteresis_strided_row::<2>(
                &row.data()[start.saturating_mul(2)..],
                low,
                high,
                &mut state[start..],
            );
        }
        LumaSourceKind::PackedColor(channels) => {
            classify_hysteresis_packed_row(
                row.data(),
                channels,
                low,
                high,
                state,
                packed_classification,
            );
        }
    }
    Ok(())
}

#[inline]
pub(crate) fn classify_hysteresis_native_row(data: &[u8], low: u8, high: u8, state: &mut [u8]) {
    for x in 0..state.len() {
        state[x] = classify_hysteresis_value(data[x], low, high);
    }
}

#[inline]
pub(crate) fn classify_hysteresis_strided_row<const STRIDE: usize>(
    data: &[u8],
    low: u8,
    high: u8,
    state: &mut [u8],
) {
    for x in 0..state.len() {
        state[x] = classify_hysteresis_value(data[x * STRIDE], low, high);
    }
}

#[inline]
pub(crate) fn classify_hysteresis_packed_row(
    data: &[u8],
    channels: PackedChannels,
    low: u8,
    high: u8,
    state: &mut [u8],
    _packed_classification: &mut [u8],
) {
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Ssse3) {
            classify_hysteresis_packed_row_shared_thresholds(
                data,
                channels,
                low,
                high,
                state,
                _packed_classification,
            );
            return;
        }
    }
    match channels {
        PackedChannels::Rgb => {
            classify_hysteresis_packed_row_offsets::<3, 0, 1, 2>(data, low, high, state)
        }
        PackedChannels::Bgr => {
            classify_hysteresis_packed_row_offsets::<3, 2, 1, 0>(data, low, high, state)
        }
        PackedChannels::Rgba => {
            classify_hysteresis_packed_row_offsets::<4, 0, 1, 2>(data, low, high, state)
        }
        PackedChannels::Bgra => {
            classify_hysteresis_packed_row_offsets::<4, 2, 1, 0>(data, low, high, state)
        }
    }
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
pub(crate) fn classify_hysteresis_packed_row_shared_thresholds(
    data: &[u8],
    channels: PackedChannels,
    low: u8,
    high: u8,
    state: &mut [u8],
    packed_classification: &mut [u8],
) {
    let width = state.len().min(packed_classification.len());
    eidos_frame::threshold_packed_luma_row(
        channels,
        low,
        width,
        data,
        &mut packed_classification[..width],
    );
    eidos_frame::threshold_packed_luma_row(channels, high, width, data, &mut state[..width]);
    for x in 0..width {
        state[x] = if state[x] != 0 {
            2
        } else if packed_classification[x] != 0 {
            1
        } else {
            0
        };
    }
}

#[inline]
pub(crate) fn classify_hysteresis_packed_row_offsets<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    data: &[u8],
    low: u8,
    high: u8,
    state: &mut [u8],
) {
    let low_sum = u16::from(low) << 8;
    let high_sum = u16::from(high) << 8;
    for x in 0..state.len() {
        let start = x * BPP;
        let sum = eidos_frame::packed_luma_sum(data[start + R], data[start + G], data[start + B]);
        state[x] = classify_hysteresis_luma_sum(sum, low_sum, high_sum);
    }
}

#[inline]
pub(crate) fn classify_hysteresis_luma_sum(value: u16, low: u16, high: u16) -> u8 {
    const WEAK: u8 = 1;
    const STRONG: u8 = 2;

    if value >= high {
        STRONG
    } else if value >= low {
        WEAK
    } else {
        0
    }
}

#[inline]
pub(crate) fn classify_hysteresis_value(value: u8, low: u8, high: u8) -> u8 {
    const WEAK: u8 = 1;
    const STRONG: u8 = 2;

    if value >= high {
        STRONG
    } else if value >= low {
        WEAK
    } else {
        0
    }
}

pub(crate) fn promote_weak_hysteresis_neighbors_contiguous<Q: HysteresisQueue>(
    state: &mut [u8],
    queue: &mut Q,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
) {
    if x > 0 && y > 0 && x + 1 < width && y + 1 < height {
        let center = y * width + x;
        promote_hysteresis_neighbor(state, queue, center - width - 1, center - width - 1);
        promote_hysteresis_neighbor(state, queue, center - width, center - width);
        promote_hysteresis_neighbor(state, queue, center - width + 1, center - width + 1);
        promote_hysteresis_neighbor(state, queue, center - 1, center - 1);
        promote_hysteresis_neighbor(state, queue, center + 1, center + 1);
        promote_hysteresis_neighbor(state, queue, center + width - 1, center + width - 1);
        promote_hysteresis_neighbor(state, queue, center + width, center + width);
        promote_hysteresis_neighbor(state, queue, center + width + 1, center + width + 1);
        return;
    }

    let y_min = y.saturating_sub(1);
    let y_max = y.saturating_add(1).min(height.saturating_sub(1));
    let x_min = x.saturating_sub(1);
    let x_max = x.saturating_add(1).min(width.saturating_sub(1));
    for yy in y_min..=y_max {
        for xx in x_min..=x_max {
            let neighbor = yy * width + xx;
            promote_hysteresis_neighbor(state, queue, neighbor, neighbor);
        }
    }
}

pub(crate) fn promote_weak_hysteresis_neighbors_contiguous_scan<Q: HysteresisQueue>(
    state: &mut [u8],
    queue: &mut Q,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    scan_index: usize,
) {
    if x > 0 && y > 0 && x + 1 < width && y + 1 < height {
        let center = y * width + x;
        promote_hysteresis_neighbor_scan(
            state,
            queue,
            center - width - 1,
            center - width - 1,
            scan_index,
        );
        promote_hysteresis_neighbor_scan(state, queue, center - width, center - width, scan_index);
        promote_hysteresis_neighbor_scan(
            state,
            queue,
            center - width + 1,
            center - width + 1,
            scan_index,
        );
        promote_hysteresis_neighbor_scan(state, queue, center - 1, center - 1, scan_index);
        promote_hysteresis_neighbor_scan(state, queue, center + 1, center + 1, scan_index);
        promote_hysteresis_neighbor_scan(
            state,
            queue,
            center + width - 1,
            center + width - 1,
            scan_index,
        );
        promote_hysteresis_neighbor_scan(state, queue, center + width, center + width, scan_index);
        promote_hysteresis_neighbor_scan(
            state,
            queue,
            center + width + 1,
            center + width + 1,
            scan_index,
        );
        return;
    }

    let y_min = y.saturating_sub(1);
    let y_max = y.saturating_add(1).min(height.saturating_sub(1));
    let x_min = x.saturating_sub(1);
    let x_max = x.saturating_add(1).min(width.saturating_sub(1));
    for yy in y_min..=y_max {
        for xx in x_min..=x_max {
            let neighbor = yy * width + xx;
            promote_hysteresis_neighbor_scan(state, queue, neighbor, neighbor, scan_index);
        }
    }
}

pub(crate) fn promote_weak_hysteresis_neighbors_strided<Q: HysteresisQueue>(
    state: &mut [u8],
    queue: &mut Q,
    width: usize,
    height: usize,
    stride: usize,
    x: usize,
    y: usize,
) {
    if x > 0 && y > 0 && x + 1 < width && y + 1 < height {
        let center = y * stride + x;
        let queue_center = y * width + x;
        promote_hysteresis_neighbor(state, queue, center - stride - 1, queue_center - width - 1);
        promote_hysteresis_neighbor(state, queue, center - stride, queue_center - width);
        promote_hysteresis_neighbor(state, queue, center - stride + 1, queue_center - width + 1);
        promote_hysteresis_neighbor(state, queue, center - 1, queue_center - 1);
        promote_hysteresis_neighbor(state, queue, center + 1, queue_center + 1);
        promote_hysteresis_neighbor(state, queue, center + stride - 1, queue_center + width - 1);
        promote_hysteresis_neighbor(state, queue, center + stride, queue_center + width);
        promote_hysteresis_neighbor(state, queue, center + stride + 1, queue_center + width + 1);
        return;
    }

    let y_min = y.saturating_sub(1);
    let y_max = y.saturating_add(1).min(height.saturating_sub(1));
    let x_min = x.saturating_sub(1);
    let x_max = x.saturating_add(1).min(width.saturating_sub(1));
    for yy in y_min..=y_max {
        for xx in x_min..=x_max {
            let state_index = yy * stride + xx;
            let queue_index = yy * width + xx;
            promote_hysteresis_neighbor(state, queue, state_index, queue_index);
        }
    }
}

pub(crate) fn promote_weak_hysteresis_neighbors_strided_scan<Q: HysteresisQueue>(
    state: &mut [u8],
    queue: &mut Q,
    width: usize,
    height: usize,
    stride: usize,
    x: usize,
    y: usize,
    scan_index: usize,
) {
    if x > 0 && y > 0 && x + 1 < width && y + 1 < height {
        let center = y * stride + x;
        let queue_center = y * width + x;
        promote_hysteresis_neighbor_scan(
            state,
            queue,
            center - stride - 1,
            queue_center - width - 1,
            scan_index,
        );
        promote_hysteresis_neighbor_scan(
            state,
            queue,
            center - stride,
            queue_center - width,
            scan_index,
        );
        promote_hysteresis_neighbor_scan(
            state,
            queue,
            center - stride + 1,
            queue_center - width + 1,
            scan_index,
        );
        promote_hysteresis_neighbor_scan(state, queue, center - 1, queue_center - 1, scan_index);
        promote_hysteresis_neighbor_scan(state, queue, center + 1, queue_center + 1, scan_index);
        promote_hysteresis_neighbor_scan(
            state,
            queue,
            center + stride - 1,
            queue_center + width - 1,
            scan_index,
        );
        promote_hysteresis_neighbor_scan(
            state,
            queue,
            center + stride,
            queue_center + width,
            scan_index,
        );
        promote_hysteresis_neighbor_scan(
            state,
            queue,
            center + stride + 1,
            queue_center + width + 1,
            scan_index,
        );
        return;
    }

    let y_min = y.saturating_sub(1);
    let y_max = y.saturating_add(1).min(height.saturating_sub(1));
    let x_min = x.saturating_sub(1);
    let x_max = x.saturating_add(1).min(width.saturating_sub(1));
    for yy in y_min..=y_max {
        for xx in x_min..=x_max {
            let state_index = yy * stride + xx;
            let queue_index = yy * width + xx;
            promote_hysteresis_neighbor_scan(state, queue, state_index, queue_index, scan_index);
        }
    }
}

#[inline]
pub(crate) fn promote_hysteresis_neighbor<Q: HysteresisQueue>(
    state: &mut [u8],
    queue: &mut Q,
    state_index: usize,
    queue_index: usize,
) {
    const WEAK: u8 = 1;
    const STRONG: u8 = 2;

    if state[state_index] == WEAK {
        state[state_index] = STRONG;
        queue.push_index(queue_index);
    }
}

#[inline]
pub(crate) fn promote_hysteresis_neighbor_scan<Q: HysteresisQueue>(
    state: &mut [u8],
    queue: &mut Q,
    state_index: usize,
    queue_index: usize,
    scan_index: usize,
) {
    const WEAK: u8 = 1;
    const STRONG: u8 = 2;

    if state[state_index] == WEAK {
        state[state_index] = STRONG;
        if queue_index <= scan_index {
            queue.push_index(queue_index);
        }
    }
}
