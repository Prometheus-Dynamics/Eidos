pub(crate) use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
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

pub(crate) fn histogram_roi(
    src: &eidos_core::FrameLease,
    channels: PackedChannels,
    roi: FrameRoi,
    histograms: &mut [[u32; 256]; 4],
) -> EidosResult<u64> {
    let bpp = channels.bytes_per_pixel();
    let offsets = eidos_frame::packed_channel_offsets(channels);
    let rows = src.visible_rows(0)?;
    let mut count = 0u64;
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
            let values = [
                pixel[offsets.r],
                pixel[offsets.g],
                pixel[offsets.b],
                offsets.a.map(|offset| pixel[offset]).unwrap_or(255),
            ];
            for channel in 0..offsets.channel_count {
                histograms[channel][values[channel] as usize] =
                    histograms[channel][values[channel] as usize].saturating_add(1);
            }
            count = count.saturating_add(1);
        }
    }
    Ok(count)
}

pub(crate) fn stats_roi(
    src: &eidos_core::FrameLease,
    channels: PackedChannels,
    roi: FrameRoi,
) -> EidosResult<ColorStatsResult> {
    let bpp = channels.bytes_per_pixel();
    let offsets = eidos_frame::packed_channel_offsets(channels);
    let rows = src.visible_rows(0)?;
    let mut stats = ColorStatsAccumulator::new(offsets.channel_count);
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
            stats.add_rgba(read_rgba8(pixel, channels));
        }
    }
    Ok(stats.finish())
}

pub(crate) fn stats_masked(
    src: &eidos_core::FrameLease,
    channels: PackedChannels,
    mask: &eidos_core::MaskFrame,
) -> EidosResult<ColorStatsResult> {
    let bpp = channels.bytes_per_pixel();
    let width = src.plane_shape(0)?.width;
    let src_rows = src.visible_rows(0)?;
    let mask_rows = mask.as_frame().visible_rows(0)?;
    let mut stats = ColorStatsAccumulator::new(channels.bytes_per_pixel());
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
            stats.add_rgba(read_rgba8(
                src_row.data().get(start..start + bpp).ok_or(
                    EidosError::InvalidFrameDescriptor {
                        reason: "masked color pixel is outside frame data",
                    },
                )?,
                channels,
            ));
        }
    }
    Ok(stats.finish())
}

pub(crate) fn stats_from_weighted_samples(
    samples: &[WeightedColorSample],
) -> EidosResult<ColorStatsResult> {
    let mut stats = ColorStatsAccumulator::new(3);
    for sample in samples {
        stats.add_weighted_rgba(
            Rgba8 {
                r: sample.rgb.r,
                g: sample.rgb.g,
                b: sample.rgb.b,
                a: 255,
            },
            sample.weight as u64,
        );
    }
    Ok(stats.finish())
}

struct ColorStatsAccumulator {
    channel_count: usize,
    count: u64,
    sum: [u64; 4],
    sum_sq: [u64; 4],
    min: [u8; 4],
    max: [u8; 4],
}

impl ColorStatsAccumulator {
    fn new(channel_count: usize) -> Self {
        Self {
            channel_count,
            count: 0,
            sum: [0; 4],
            sum_sq: [0; 4],
            min: [u8::MAX; 4],
            max: [u8::MIN; 4],
        }
    }

    fn add_rgba(&mut self, pixel: Rgba8) {
        self.add_weighted_rgba(pixel, 1);
    }

    fn add_weighted_rgba(&mut self, pixel: Rgba8, weight: u64) {
        if weight == 0 {
            return;
        }
        self.count = self.count.saturating_add(weight);
        for (channel, value) in [pixel.r, pixel.g, pixel.b, pixel.a]
            .iter()
            .enumerate()
            .take(self.channel_count)
        {
            let value = *value;
            self.sum[channel] = self.sum[channel].saturating_add((value as u64) * weight);
            self.sum_sq[channel] =
                self.sum_sq[channel].saturating_add((value as u64) * (value as u64) * weight);
            self.min[channel] = self.min[channel].min(value);
            self.max[channel] = self.max[channel].max(value);
        }
    }

    fn finish(mut self) -> ColorStatsResult {
        if self.count == 0 {
            self.min = [0; 4];
        }
        let mut mean = [0.0; 4];
        let mut stddev = [0.0; 4];
        for channel in 0..self.channel_count {
            mean[channel] = self.sum[channel] as f64 / self.count.max(1) as f64;
            let mean_sq = self.sum_sq[channel] as f64 / self.count.max(1) as f64;
            stddev[channel] = (mean_sq - mean[channel] * mean[channel]).max(0.0).sqrt();
        }
        ColorStatsResult {
            channel_count: self.channel_count,
            count: self.count,
            mean,
            stddev,
            min: self.min,
            max: self.max,
        }
    }
}
