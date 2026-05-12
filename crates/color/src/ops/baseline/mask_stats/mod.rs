pub(crate) use super::*;
pub(crate) fn validate_roi(frame: &eidos_core::FrameLease, roi: FrameRoi) -> EidosResult<()> {
    if roi.width == 0
        || roi.height == 0
        || roi.x.saturating_add(roi.width) > frame.descriptor().width
        || roi.y.saturating_add(roi.height) > frame.descriptor().height
    {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "color ROI must be non-empty and inside frame bounds",
        });
    }
    Ok(())
}

pub(crate) fn mask_packed_roi(
    config: &ColorMaskConfig,
    channels: PackedChannels,
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::MaskFrame,
    roi: FrameRoi,
) -> EidosResult<()> {
    let bpp = channels.bytes_per_pixel();
    let src_rows = src.visible_rows(0)?;
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() || y < roi.y as usize || y >= (roi.y + roi.height) as usize {
            return;
        }
        let Some(src_row) = src_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "color ROI source row is outside frame data",
            });
            return;
        };
        for x in roi.x as usize..(roi.x + roi.width) as usize {
            let start = x * bpp;
            let Some(pixel) = src_row.data().get(start..start + bpp) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "color ROI pixel is outside frame data",
                });
                return;
            };
            dst_row.data()[x] = if color_matches(config, read_rgba8(pixel, channels)) {
                255
            } else {
                0
            };
        }
    });
    result
}

pub(crate) fn collect_roi_pixels(
    src: &eidos_core::FrameLease,
    channels: PackedChannels,
    roi: FrameRoi,
) -> EidosResult<Vec<Rgba8>> {
    let bpp = channels.bytes_per_pixel();
    let rows = src.visible_rows(0)?;
    let mut pixels = Vec::with_capacity((roi.width as usize) * (roi.height as usize));
    for y in roi.y as usize..(roi.y + roi.height) as usize {
        let row = rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "color ROI row is outside frame data",
        })?;
        for x in roi.x as usize..(roi.x + roi.width) as usize {
            let start = x * bpp;
            let pixel =
                row.data()
                    .get(start..start + bpp)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "color ROI pixel is outside frame data",
                    })?;
            pixels.push(read_rgba8(pixel, channels));
        }
    }
    Ok(pixels)
}

pub(crate) fn collect_masked_pixels(
    src: &eidos_core::FrameLease,
    channels: PackedChannels,
    mask: &eidos_core::MaskFrame,
) -> EidosResult<Vec<Rgba8>> {
    let bpp = channels.bytes_per_pixel();
    let width = src.plane_shape(0)?.width;
    let src_rows = src.visible_rows(0)?;
    let mask_rows = mask.as_frame().visible_rows(0)?;
    let mut pixels = Vec::new();
    for y in 0..src_rows.len() {
        let src_row = src_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "masked color row is outside frame data",
        })?;
        let mask_row = mask_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "masked color mask row is outside mask data",
        })?;
        for x in 0..width {
            if mask_row.data()[x] == 0 {
                continue;
            }
            let start = x * bpp;
            pixels.push(read_rgba8(
                src_row.data().get(start..start + bpp).ok_or(
                    EidosError::InvalidFrameDescriptor {
                        reason: "masked color pixel is outside frame data",
                    },
                )?,
                channels,
            ));
        }
    }
    Ok(pixels)
}

pub(crate) fn stats_from_rgba(
    channel_count: usize,
    pixels: &[Rgba8],
) -> EidosResult<ColorStatsResult> {
    let mut count = 0u64;
    let mut sum = [0u64; 4];
    let mut sum_sq = [0u64; 4];
    let mut min = [u8::MAX; 4];
    let mut max = [u8::MIN; 4];
    for pixel in pixels {
        count += 1;
        for (channel, value) in [pixel.r, pixel.g, pixel.b, pixel.a]
            .iter()
            .enumerate()
            .take(channel_count)
        {
            sum[channel] += *value as u64;
            sum_sq[channel] += (*value as u64) * (*value as u64);
            min[channel] = min[channel].min(*value);
            max[channel] = max[channel].max(*value);
        }
    }
    if count == 0 {
        min = [0; 4];
    }
    let mut mean = [0.0; 4];
    let mut stddev = [0.0; 4];
    for channel in 0..channel_count {
        mean[channel] = sum[channel] as f64 / count.max(1) as f64;
        let mean_sq = sum_sq[channel] as f64 / count.max(1) as f64;
        stddev[channel] = (mean_sq - mean[channel] * mean[channel]).max(0.0).sqrt();
    }
    Ok(ColorStatsResult {
        channel_count,
        count,
        mean,
        stddev,
        min,
        max,
    })
}
