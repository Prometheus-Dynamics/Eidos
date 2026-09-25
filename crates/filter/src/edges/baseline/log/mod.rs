pub(crate) use super::*;

pub(crate) fn log_radius1_clamp_rows(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    blurred_ring: &mut Vec<u8>,
    horizontal_ring: &mut Vec<u32>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    if width == 0 || height == 0 {
        return Ok(());
    }
    blurred_ring.resize(width.saturating_mul(3), 0);
    horizontal_ring.resize(width.saturating_mul(3), 0);
    ensure_log_horizontal_radius1(src, width, height, 0, horizontal_ring)?;
    ensure_log_horizontal_radius1(src, width, height, 1, horizontal_ring)?;
    fill_log_blurred_radius1(horizontal_ring, blurred_ring, width, height, 0)?;

    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let bottom_y = y.saturating_add(1).min(height.saturating_sub(1));
        if let Err(err) =
            ensure_log_horizontal_radius1(src, width, height, bottom_y + 1, horizontal_ring)
                .and_then(|()| {
                    fill_log_blurred_radius1(horizontal_ring, blurred_ring, width, height, bottom_y)
                })
        {
            result = Err(err);
            return;
        }
        let top = match log_ring_row(blurred_ring, width, y.saturating_sub(1)) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let center = match log_ring_row(blurred_ring, width, y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let bottom = match log_ring_row(blurred_ring, width, bottom_y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        laplacian_luma_buffer_row(top, center, bottom, dst_row.data());
    });
    result
}

pub(crate) fn laplacian_luma_buffer_row(top: &[u8], center: &[u8], bottom: &[u8], dst: &mut [u8]) {
    let width = top.len().min(center.len()).min(bottom.len()).min(dst.len());
    if width == 0 {
        return;
    }
    dst[0] = laplacian_luma_slices(top, center, bottom, 0, 0, width.min(2) - 1);
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let mut x = super::super::neon::laplacian_clamp_row(
        &top[..width],
        &center[..width],
        &bottom[..width],
        &mut dst[..width],
    );
    #[cfg(all(
        not(all(feature = "neon", target_arch = "aarch64")),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    let mut x = super::super::x86::laplacian_clamp_row(
        &top[..width],
        &center[..width],
        &bottom[..width],
        &mut dst[..width],
    );
    #[cfg(not(any(
        all(feature = "neon", target_arch = "aarch64"),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    )))]
    let mut x = 1usize;
    while x < width.saturating_sub(1) {
        dst[x] = laplacian_luma_slices(top, center, bottom, x - 1, x, x + 1);
        x += 1;
    }
    if width > 1 {
        let x = width - 1;
        dst[x] = laplacian_luma_slices(top, center, bottom, x - 1, x, x);
    }
}

pub(crate) fn ensure_log_horizontal_radius1(
    src: LumaRows<'_>,
    width: usize,
    height: usize,
    y: usize,
    horizontal_ring: &mut [u32],
) -> EidosResult<()> {
    let clamped_y = y.min(height.saturating_sub(1));
    fill_log_horizontal_radius1(
        src,
        width,
        clamped_y,
        log_ring_row_mut(horizontal_ring, width, clamped_y)?,
    );
    Ok(())
}

pub(crate) fn fill_log_horizontal_radius1(
    src: LumaRows<'_>,
    width: usize,
    y: usize,
    out: &mut [u32],
) {
    let Ok(row) = src.row(y) else {
        return;
    };
    match row.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            fill_log_horizontal_radius1_strided(row.data(), width, 1, out);
        }
        LumaSourceKind::Yuyv => {
            fill_log_horizontal_radius1_strided(row.data(), width, 2, out);
        }
        LumaSourceKind::PackedColor(channels) => {
            let stride = channels.bytes_per_pixel();
            match channels {
                PackedChannels::Rgb | PackedChannels::Rgba => {
                    fill_log_horizontal_radius1_packed_rgb(row.data(), width, stride, out);
                }
                PackedChannels::Bgr | PackedChannels::Bgra => {
                    fill_log_horizontal_radius1_packed_bgr(row.data(), width, stride, out);
                }
            }
        }
    }
}

pub(crate) fn fill_log_horizontal_radius1_strided(
    data: &[u8],
    width: usize,
    stride: usize,
    out: &mut [u32],
) {
    for (x, sum) in out.iter_mut().enumerate().take(width) {
        let left = x.saturating_sub(1);
        let right = x.saturating_add(1).min(width.saturating_sub(1));
        *sum = u32::from(data[left * stride])
            + 2 * u32::from(data[x * stride])
            + u32::from(data[right * stride]);
    }
}

pub(crate) fn fill_log_horizontal_radius1_packed_rgb(
    data: &[u8],
    width: usize,
    stride: usize,
    out: &mut [u32],
) {
    for (x, sum) in out.iter_mut().enumerate().take(width) {
        let left = x.saturating_sub(1) * stride;
        let center = x * stride;
        let right = x.saturating_add(1).min(width.saturating_sub(1)) * stride;
        *sum = u32::from(rgb_luma(data[left], data[left + 1], data[left + 2]))
            + 2 * u32::from(rgb_luma(data[center], data[center + 1], data[center + 2]))
            + u32::from(rgb_luma(data[right], data[right + 1], data[right + 2]));
    }
}

pub(crate) fn fill_log_horizontal_radius1_packed_bgr(
    data: &[u8],
    width: usize,
    stride: usize,
    out: &mut [u32],
) {
    for (x, sum) in out.iter_mut().enumerate().take(width) {
        let left = x.saturating_sub(1) * stride;
        let center = x * stride;
        let right = x.saturating_add(1).min(width.saturating_sub(1)) * stride;
        *sum = u32::from(rgb_luma(data[left + 2], data[left + 1], data[left]))
            + 2 * u32::from(rgb_luma(data[center + 2], data[center + 1], data[center]))
            + u32::from(rgb_luma(data[right + 2], data[right + 1], data[right]));
    }
}

pub(crate) fn fill_log_blurred_radius1(
    horizontal_ring: &[u32],
    blurred_ring: &mut [u8],
    width: usize,
    height: usize,
    y: usize,
) -> EidosResult<()> {
    let top = log_ring_row(horizontal_ring, width, y.saturating_sub(1))?;
    let center = log_ring_row(horizontal_ring, width, y)?;
    let bottom = log_ring_row(
        horizontal_ring,
        width,
        y.saturating_add(1).min(height.saturating_sub(1)),
    )?;
    let out = log_ring_row_mut(blurred_ring, width, y)?;
    for x in 0..width {
        out[x] = ((top[x] + 2 * center[x] + bottom[x] + 8) / 16).min(255) as u8;
    }
    Ok(())
}

pub(crate) fn log_ring_row<T>(ring: &[T], width: usize, y: usize) -> EidosResult<&[T]> {
    let slot = y % 3;
    let start = slot
        .checked_mul(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "LoG ring row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "LoG ring row end overflowed",
        })?;
    ring.get(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "LoG ring row is outside scratch buffer",
        })
}

pub(crate) fn log_ring_row_mut<T>(ring: &mut [T], width: usize, y: usize) -> EidosResult<&mut [T]> {
    let slot = y % 3;
    let start = slot
        .checked_mul(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "LoG ring row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "LoG ring row end overflowed",
        })?;
    ring.get_mut(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "LoG ring row is outside scratch buffer",
        })
}
