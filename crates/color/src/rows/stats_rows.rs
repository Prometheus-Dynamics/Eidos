use crate::EidosResult;
use eidos_core::EidosError;
use eidos_frame::PackedChannels;

pub(crate) fn histogram_rows(
    channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    histogram: &mut [[u32; 256]; 4],
) -> EidosResult<()> {
    let bpp = channels.bytes_per_pixel();
    let offsets = channel_offsets(channels);
    for y in 0..src.len() {
        let Some(row) = src.row(y) else {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "color histogram source row is outside frame data",
            });
        };
        for pixel in row.data().chunks_exact(bpp).take(width) {
            histogram[0][pixel[offsets.r] as usize] =
                histogram[0][pixel[offsets.r] as usize].saturating_add(1);
            histogram[1][pixel[offsets.g] as usize] =
                histogram[1][pixel[offsets.g] as usize].saturating_add(1);
            histogram[2][pixel[offsets.b] as usize] =
                histogram[2][pixel[offsets.b] as usize].saturating_add(1);
            if let Some(a) = offsets.a {
                histogram[3][pixel[a] as usize] = histogram[3][pixel[a] as usize].saturating_add(1);
            }
        }
    }
    Ok(())
}

pub(crate) fn joint_histogram_rows(
    channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    bins: &mut [u32],
) -> EidosResult<()> {
    if bins.len() != 256 * 256 {
        return Err(EidosError::OperationFailed {
            context: "eidos-color::joint_histogram".to_owned(),
            reason: "joint histogram requires 256x256 bins".to_owned(),
        });
    }
    let bpp = channels.bytes_per_pixel();
    let offsets = channel_offsets(channels);
    for y in 0..src.len() {
        let Some(row) = src.row(y) else {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "joint histogram source row is outside frame data",
            });
        };
        for pixel in row.data().chunks_exact(bpp).take(width) {
            let bin = pixel[offsets.r] as usize * 256 + pixel[offsets.g] as usize;
            bins[bin] = bins[bin].saturating_add(1);
        }
    }
    Ok(())
}

pub(crate) fn stats_rows(
    channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
) -> EidosResult<crate::ColorStatsResult> {
    let bpp = channels.bytes_per_pixel();
    let offsets = channel_offsets(channels);
    let mut count = 0u64;
    let mut sum = [0u64; 4];
    let mut sum_sq = [0u64; 4];
    let mut min = [u8::MAX; 4];
    let mut max = [u8::MIN; 4];
    for y in 0..src.len() {
        let Some(row) = src.row(y) else {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "color stats source row is outside frame data",
            });
        };
        for pixel in row.data().chunks_exact(bpp).take(width) {
            count = count.saturating_add(1);
            update_channel(
                0,
                pixel[offsets.r],
                &mut sum,
                &mut sum_sq,
                &mut min,
                &mut max,
            );
            update_channel(
                1,
                pixel[offsets.g],
                &mut sum,
                &mut sum_sq,
                &mut min,
                &mut max,
            );
            update_channel(
                2,
                pixel[offsets.b],
                &mut sum,
                &mut sum_sq,
                &mut min,
                &mut max,
            );
            if let Some(a) = offsets.a {
                update_channel(3, pixel[a], &mut sum, &mut sum_sq, &mut min, &mut max);
            }
        }
    }
    if count == 0 {
        min = [0; 4];
    }
    let mut mean = [0.0f64; 4];
    let mut stddev = [0.0f64; 4];
    if count > 0 {
        for channel in 0..offsets.channel_count {
            mean[channel] = sum[channel] as f64 / count as f64;
            let mean_sq = sum_sq[channel] as f64 / count as f64;
            stddev[channel] = (mean_sq - mean[channel] * mean[channel]).max(0.0).sqrt();
        }
    }
    Ok(crate::ColorStatsResult {
        channel_count: offsets.channel_count,
        count,
        mean,
        stddev,
        min,
        max,
    })
}

pub(crate) fn percentile_rows(
    channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
) -> EidosResult<crate::ColorPercentiles> {
    let bpp = channels.bytes_per_pixel();
    let offsets = channel_offsets(channels);
    let mut count = 0u64;
    let mut histograms = [[0u32; 256]; 4];
    for y in 0..src.len() {
        let Some(row) = src.row(y) else {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "color percentile source row is outside frame data",
            });
        };
        for pixel in row.data().chunks_exact(bpp).take(width) {
            count = count.saturating_add(1);
            histograms[0][pixel[offsets.r] as usize] =
                histograms[0][pixel[offsets.r] as usize].saturating_add(1);
            histograms[1][pixel[offsets.g] as usize] =
                histograms[1][pixel[offsets.g] as usize].saturating_add(1);
            histograms[2][pixel[offsets.b] as usize] =
                histograms[2][pixel[offsets.b] as usize].saturating_add(1);
            if let Some(a) = offsets.a {
                histograms[3][pixel[a] as usize] =
                    histograms[3][pixel[a] as usize].saturating_add(1);
            }
        }
    }
    let mut p50 = [0; 4];
    let mut p90 = [0; 4];
    for channel in 0..offsets.channel_count {
        p50[channel] = percentile_from_histogram(&histograms[channel], count, 50);
        p90[channel] = percentile_from_histogram(&histograms[channel], count, 90);
    }
    Ok(crate::ColorPercentiles {
        channel_count: offsets.channel_count,
        p50,
        p90,
    })
}

fn percentile_from_histogram(histogram: &[u32; 256], count: u64, percentile: u64) -> u8 {
    if count == 0 {
        return 0;
    }
    let target = ((count.saturating_sub(1).saturating_mul(percentile)) + 50) / 100;
    let mut seen = 0u64;
    for (value, frequency) in histogram.iter().enumerate() {
        seen = seen.saturating_add(*frequency as u64);
        if seen > target {
            return value as u8;
        }
    }
    255
}
fn update_channel(
    channel: usize,
    value: u8,
    sum: &mut [u64; 4],
    sum_sq: &mut [u64; 4],
    min: &mut [u8; 4],
    max: &mut [u8; 4],
) {
    let value_u64 = value as u64;
    sum[channel] = sum[channel].saturating_add(value_u64);
    sum_sq[channel] = sum_sq[channel].saturating_add(value_u64 * value_u64);
    min[channel] = min[channel].min(value);
    max[channel] = max[channel].max(value);
}

#[derive(Clone, Copy)]
struct ChannelOffsets {
    r: usize,
    g: usize,
    b: usize,
    a: Option<usize>,
    channel_count: usize,
}

fn channel_offsets(channels: PackedChannels) -> ChannelOffsets {
    match channels {
        PackedChannels::Rgb => ChannelOffsets {
            r: 0,
            g: 1,
            b: 2,
            a: None,
            channel_count: 3,
        },
        PackedChannels::Bgr => ChannelOffsets {
            r: 2,
            g: 1,
            b: 0,
            a: None,
            channel_count: 3,
        },
        PackedChannels::Rgba => ChannelOffsets {
            r: 0,
            g: 1,
            b: 2,
            a: Some(3),
            channel_count: 4,
        },
        PackedChannels::Bgra => ChannelOffsets {
            r: 2,
            g: 1,
            b: 0,
            a: Some(3),
            channel_count: 4,
        },
    }
}
