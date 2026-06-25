pub(crate) use super::*;
use std::time::Instant;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct GaussianStageTimings {
    enabled: bool,
    pub(crate) horizontal_ns: u128,
    pub(crate) vertical_output_ns: u128,
}

impl GaussianStageTimings {
    pub(crate) fn new(enabled: bool) -> Self {
        Self {
            enabled,
            ..Self::default()
        }
    }

    fn start(&self) -> Option<Instant> {
        self.enabled.then(Instant::now)
    }

    fn add_horizontal(&mut self, started: Option<Instant>) {
        if let Some(started) = started {
            self.horizontal_ns = self
                .horizontal_ns
                .saturating_add(started.elapsed().as_nanos());
        }
    }

    fn add_vertical_output(&mut self, started: Option<Instant>) {
        if let Some(started) = started {
            self.vertical_output_ns = self
                .vertical_output_ns
                .saturating_add(started.elapsed().as_nanos());
        }
    }
}

pub(crate) fn validate_positive_sigma(value: f32, name: &'static str) -> EidosResult<()> {
    if value.is_finite() && value > 0.0 {
        Ok(())
    } else {
        Err(EidosError::InvalidFrameDescriptor { reason: name })
    }
}

pub(crate) fn gaussian_blur_rows(
    config: BlurConfig,
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    vertical_sums: &mut Vec<u32>,
    horizontal_sums: &mut Vec<u32>,
    horizontal_sums_u16: &mut Vec<u16>,
    horizontal_tags: &mut Vec<usize>,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
    kernel: &mut Vec<u32>,
    timings: &mut GaussianStageTimings,
) -> EidosResult<()> {
    if config.radius == 1 && config.border == BorderMode::Clamp {
        horizontal_tags.clear();
        horizontal_tags.resize(3, usize::MAX);
        luma_tags.clear();
        luma_tags.resize(3, usize::MAX);
        kernel.clear();
        kernel.extend_from_slice(&[1, 2, 1]);
        vertical_sums.clear();
        horizontal_sums.clear();
        horizontal_sums_u16.resize(src.width().saturating_mul(3), 0);
        if matches!(src.kind(), LumaSourceKind::PackedColor(_)) {
            luma_ring.resize(src.width().saturating_mul(3), 0);
        }
        return gaussian_blur_rows_3x3_separable_clamp_u16(
            src,
            dst,
            horizontal_sums_u16,
            horizontal_tags,
            luma_ring,
            luma_tags,
            timings,
        );
    }
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    prepare_gaussian_integer_kernel(config.radius as usize, kernel);
    let kernel_sum = kernel.iter().copied().sum::<u32>().max(1);
    let area = kernel_sum.saturating_mul(kernel_sum).max(1);
    vertical_sums.resize(width, 0);
    horizontal_sums.resize(width.saturating_mul(height), 0);
    let stage = timings.start();
    for y in 0..height {
        gaussian_horizontal_sum_row(
            config.border,
            src,
            width,
            height,
            y as i32,
            radius,
            kernel,
            kernel_sum,
            &mut horizontal_sums[y * width..(y + 1) * width],
        )?;
    }
    timings.add_horizontal(stage);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let stage = timings.start();
        vertical_sums.fill(0);
        for yy in y as i32 - radius..=y as i32 + radius {
            let wy = kernel[(yy - (y as i32 - radius)) as usize];
            if yy < 0 || yy >= height as i32 {
                match config.border {
                    BorderMode::Constant(value) => {
                        let horizontal = u32::from(value)
                            .saturating_mul(kernel_sum)
                            .saturating_mul(wy);
                        for sum in vertical_sums.iter_mut().take(width) {
                            *sum = sum.saturating_add(horizontal);
                        }
                        continue;
                    }
                    BorderMode::Transparent => continue,
                    BorderMode::Skip
                    | BorderMode::Clamp
                    | BorderMode::Mirror
                    | BorderMode::Repeat
                    | BorderMode::Reflect101 => {}
                }
            }
            let row = match gaussian_horizontal_row_for_y(
                config.border,
                horizontal_sums,
                width,
                height,
                yy,
            ) {
                Ok(row) => row,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            for (sum, horizontal) in vertical_sums.iter_mut().zip(row.iter()) {
                *sum = sum.saturating_add(horizontal.saturating_mul(wy));
            }
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            *dst = ((vertical_sums[x] + area / 2) / area).min(255) as u8;
        }
        timings.add_vertical_output(stage);
    });
    result
}

pub(crate) fn gaussian_blur_rows_3x3_separable_clamp_u16(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    horizontal_sums: &mut [u16],
    horizontal_tags: &mut [usize],
    luma_ring: &mut [u8],
    luma_tags: &mut [usize],
    timings: &mut GaussianStageTimings,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        let stage = timings.start();
        for yy in [y0, y1, y2] {
            if let Err(err) = ensure_gaussian_3tap_row_u16(
                src,
                width,
                yy,
                horizontal_sums,
                horizontal_tags,
                luma_ring,
                luma_tags,
            ) {
                result = Err(err);
                return;
            }
        }
        timings.add_horizontal(stage);
        let stage = timings.start();
        let row0 = gaussian_3tap_ring_row_u16(horizontal_sums, width, y0, horizontal_tags.len());
        let row1 = gaussian_3tap_ring_row_u16(horizontal_sums, width, y1, horizontal_tags.len());
        let row2 = gaussian_3tap_ring_row_u16(horizontal_sums, width, y2, horizontal_tags.len());
        let dst_data = dst_row.data();
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        if super::neon::gaussian_3tap_vertical_row_u16(row0, row1, row2, dst_data, width) {
            return;
        }
        #[cfg(all(
            not(all(feature = "neon", target_arch = "aarch64")),
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64")
        ))]
        if super::x86::gaussian_3tap_vertical_row_u16(row0, row1, row2, dst_data, width) {
            return;
        }
        for (x, dst) in dst_data.iter_mut().enumerate().take(width) {
            let sum = row0[x] + 2 * row1[x] + row2[x];
            *dst = ((sum + 8) >> 4) as u8;
        }
        timings.add_vertical_output(stage);
    });
    result
}

pub(crate) fn ensure_gaussian_3tap_row_u16(
    src: LumaRows<'_>,
    width: usize,
    y: usize,
    horizontal_sums: &mut [u16],
    horizontal_tags: &mut [usize],
    luma_ring: &mut [u8],
    luma_tags: &mut [usize],
) -> EidosResult<()> {
    let slot = y % horizontal_tags.len();
    if horizontal_tags[slot] == y {
        return Ok(());
    }
    let row = src.row(y)?;
    let out = &mut horizontal_sums[slot * width..(slot + 1) * width];
    match row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            #[cfg(all(feature = "neon", target_arch = "aarch64"))]
            if super::neon::horizontal_3tap_native_row(row.data(), width, out) {
                horizontal_tags[slot] = y;
                return Ok(());
            }
            #[cfg(all(
                not(all(feature = "neon", target_arch = "aarch64")),
                feature = "x86",
                any(target_arch = "x86", target_arch = "x86_64")
            ))]
            if super::x86::horizontal_3tap_native_row(row.data(), width, out) {
                horizontal_tags[slot] = y;
                return Ok(());
            }
            horizontal_3tap_native_row(row.data(), width, out);
        }
        LumaSourceKind::Yuyv => {
            #[cfg(all(feature = "neon", target_arch = "aarch64"))]
            if super::neon::horizontal_3tap_yuyv_row(row.data(), width, out) {
                horizontal_tags[slot] = y;
                return Ok(());
            }
            #[cfg(all(
                not(all(feature = "neon", target_arch = "aarch64")),
                feature = "x86",
                any(target_arch = "x86", target_arch = "x86_64")
            ))]
            if super::x86::horizontal_3tap_yuyv_row(row.data(), width, out) {
                horizontal_tags[slot] = y;
                return Ok(());
            }
            horizontal_3tap_strided_row::<2>(row.data(), width, out);
        }
        LumaSourceKind::PackedColor(channels) => {
            if let Some(luma) = ensure_gaussian_packed_luma_ring_row(
                row.data(),
                width,
                y,
                channels,
                luma_ring,
                luma_tags,
            ) {
                #[cfg(all(feature = "neon", target_arch = "aarch64"))]
                if super::neon::horizontal_3tap_native_row(luma, width, out) {
                    horizontal_tags[slot] = y;
                    return Ok(());
                }
                #[cfg(all(
                    not(all(feature = "neon", target_arch = "aarch64")),
                    feature = "x86",
                    any(target_arch = "x86", target_arch = "x86_64")
                ))]
                if super::x86::horizontal_3tap_native_row(luma, width, out) {
                    horizontal_tags[slot] = y;
                    return Ok(());
                }
                horizontal_3tap_native_row(luma, width, out);
                horizontal_tags[slot] = y;
                return Ok(());
            }
            horizontal_3tap_packed_row(row.data(), width, channels, out);
        }
    }
    horizontal_tags[slot] = y;
    Ok(())
}

pub(crate) fn ensure_gaussian_packed_luma_ring_row<'a>(
    data: &[u8],
    width: usize,
    y: usize,
    channels: eidos_frame::PackedChannels,
    luma_ring: &'a mut [u8],
    luma_tags: &mut [usize],
) -> Option<&'a [u8]> {
    if width == 0 || luma_tags.is_empty() || luma_ring.len() < width.saturating_mul(luma_tags.len())
    {
        return None;
    }
    let slot = y % luma_tags.len();
    let start = slot * width;
    let end = start + width;
    if luma_tags[slot] != y {
        eidos_frame::packed_luma_row(channels, width, data, &mut luma_ring[start..end]);
        luma_tags[slot] = y;
    }
    Some(&luma_ring[start..end])
}

pub(crate) fn gaussian_3tap_ring_row_u16(
    horizontal_sums: &[u16],
    width: usize,
    y: usize,
    ring_rows: usize,
) -> &[u16] {
    let slot = y % ring_rows;
    &horizontal_sums[slot * width..(slot + 1) * width]
}

pub(crate) fn horizontal_3tap_native_row(data: &[u8], width: usize, out: &mut [u16]) {
    if width == 0 {
        return;
    }
    out[0] = 3 * u16::from(data[0]) + u16::from(data[width.min(2) - 1]);
    let interior_end = width.saturating_sub(1);
    let mut x = 1usize;
    while x + 3 < interior_end {
        out[x] = u16::from(data[x - 1]) + 2 * u16::from(data[x]) + u16::from(data[x + 1]);
        out[x + 1] = u16::from(data[x]) + 2 * u16::from(data[x + 1]) + u16::from(data[x + 2]);
        out[x + 2] = u16::from(data[x + 1]) + 2 * u16::from(data[x + 2]) + u16::from(data[x + 3]);
        out[x + 3] = u16::from(data[x + 2]) + 2 * u16::from(data[x + 3]) + u16::from(data[x + 4]);
        x += 4;
    }
    while x < interior_end {
        out[x] = u16::from(data[x - 1]) + 2 * u16::from(data[x]) + u16::from(data[x + 1]);
        x += 1;
    }
    if width > 1 {
        out[width - 1] = u16::from(data[width - 2]) + 3 * u16::from(data[width - 1]);
    }
}

pub(crate) fn horizontal_3tap_strided_row<const STRIDE: usize>(
    data: &[u8],
    width: usize,
    out: &mut [u16],
) {
    if width == 0 {
        return;
    }
    out[0] = 3 * u16::from(data[0]) + u16::from(data[(width.min(2) - 1) * STRIDE]);
    for x in 1..width.saturating_sub(1) {
        out[x] = u16::from(data[(x - 1) * STRIDE])
            + 2 * u16::from(data[x * STRIDE])
            + u16::from(data[(x + 1) * STRIDE]);
    }
    if width > 1 {
        out[width - 1] =
            u16::from(data[(width - 2) * STRIDE]) + 3 * u16::from(data[(width - 1) * STRIDE]);
    }
}

pub(crate) fn horizontal_3tap_packed_row(
    data: &[u8],
    width: usize,
    channels: eidos_frame::PackedChannels,
    out: &mut [u16],
) {
    if width == 0 {
        return;
    }
    match channels {
        eidos_frame::PackedChannels::Rgb => {
            horizontal_3tap_packed_const_row::<0, 1, 2, 3>(data, width, out)
        }
        eidos_frame::PackedChannels::Bgr => {
            horizontal_3tap_packed_const_row::<2, 1, 0, 3>(data, width, out)
        }
        eidos_frame::PackedChannels::Bgra => {
            horizontal_3tap_packed_const_row::<2, 1, 0, 4>(data, width, out)
        }
        eidos_frame::PackedChannels::Rgba => {
            horizontal_3tap_packed_const_row::<0, 1, 2, 4>(data, width, out)
        }
    }
}

pub(crate) fn horizontal_3tap_packed_const_row<
    const R: usize,
    const G: usize,
    const B: usize,
    const BPP: usize,
>(
    data: &[u8],
    width: usize,
    out: &mut [u16],
) {
    if width == 0 {
        return;
    }
    let mut prev = packed_luma_at::<R, G, B, BPP>(data, 0);
    let mut center = if width > 1 {
        packed_luma_at::<R, G, B, BPP>(data, 1)
    } else {
        prev
    };
    out[0] = 3 * u16::from(prev) + u16::from(center);
    for (x, out_cell) in out
        .iter_mut()
        .enumerate()
        .take(width.saturating_sub(1))
        .skip(1)
    {
        let next = packed_luma_at::<R, G, B, BPP>(data, x + 1);
        *out_cell = u16::from(prev) + 2 * u16::from(center) + u16::from(next);
        prev = center;
        center = next;
    }
    if width > 1 {
        out[width - 1] = u16::from(prev) + 3 * u16::from(center);
    }
}

#[inline(always)]
pub(crate) fn packed_luma_at<const R: usize, const G: usize, const B: usize, const BPP: usize>(
    data: &[u8],
    x: usize,
) -> u8 {
    let offset = x * BPP;
    eidos_frame::packed_luma_rgb(data[offset + R], data[offset + G], data[offset + B])
}

pub(crate) fn gaussian_horizontal_sum_row(
    border: BorderMode,
    src: LumaRows<'_>,
    width: usize,
    height: usize,
    y: i32,
    radius: i32,
    kernel: &[u32],
    kernel_sum: u32,
    out: &mut [u32],
) -> EidosResult<()> {
    if y < 0 || y >= height as i32 {
        match border {
            BorderMode::Constant(value) => {
                out.fill(u32::from(value).saturating_mul(kernel_sum));
                return Ok(());
            }
            BorderMode::Transparent => {
                out.fill(0);
                return Ok(());
            }
            BorderMode::Skip => {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "sample skipped by border policy",
                });
            }
            BorderMode::Clamp
            | BorderMode::Mirror
            | BorderMode::Repeat
            | BorderMode::Reflect101 => {}
        }
    }

    for (x, sum) in out.iter_mut().enumerate().take(width) {
        let mut horizontal = 0u32;
        for xx in x as i32 - radius..=x as i32 + radius {
            let wx = kernel[(xx - (x as i32 - radius)) as usize];
            let value = sample_luma(border, src, width, height, xx, y)?;
            horizontal = horizontal.saturating_add((value as u32).saturating_mul(wx));
        }
        *sum = horizontal;
    }
    Ok(())
}

pub(crate) fn gaussian_horizontal_row_for_y(
    border: BorderMode,
    horizontal_sums: &[u32],
    width: usize,
    height: usize,
    y: i32,
) -> EidosResult<&[u32]> {
    let mapped_y = if y >= 0 && y < height as i32 {
        y as usize
    } else {
        match border {
            BorderMode::Constant(_) | BorderMode::Transparent => {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "constant Gaussian border row must be handled before lookup",
                });
            }
            BorderMode::Skip => {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "sample skipped by border policy",
                });
            }
            BorderMode::Clamp
            | BorderMode::Mirror
            | BorderMode::Repeat
            | BorderMode::Reflect101 => {
                let Some((_, mapped_y)) = border_coord(border, 1, height, 0, y) else {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "source frame has no sampleable rows",
                    });
                };
                mapped_y
            }
        }
    };
    let start = mapped_y
        .checked_mul(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian blur scratch row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian blur scratch row end overflowed",
        })?;
    horizontal_sums
        .get(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "Gaussian blur scratch row is outside buffer",
        })
}
