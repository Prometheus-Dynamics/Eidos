use crate::EidosResult;
use eidos_frame::{
    PackedChannels, packed_channel_histogram_rows, packed_channel_joint_histogram_rows,
    packed_channel_offsets, packed_channel_stats_rows,
};

pub(crate) fn histogram_rows(
    channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    histogram: &mut [[u32; 256]; 4],
) -> EidosResult<()> {
    let _ = packed_channel_histogram_rows(channels, width, src, histogram)?;
    Ok(())
}

pub(crate) fn joint_histogram_rows(
    channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    bins: &mut [u32],
) -> EidosResult<()> {
    packed_channel_joint_histogram_rows(channels, width, src, bins)
}

pub(crate) fn joint_histogram_quantized_rows(
    channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    bins_per_channel: usize,
    bins: &mut [u32],
) -> EidosResult<()> {
    let bpp = channels.bytes_per_pixel();
    let offsets = packed_channel_offsets(channels);
    for y in 0..src.len() {
        let Some(row) = src.row(y) else {
            return Err(eidos_core::EidosError::InvalidFrameDescriptor {
                reason: "packed channel quantized joint histogram source row is outside frame data",
            });
        };
        for pixel in row.data().chunks_exact(bpp).take(width) {
            let first = pixel[offsets.r] as usize * bins_per_channel / 256;
            let second = pixel[offsets.g] as usize * bins_per_channel / 256;
            let index = first * bins_per_channel + second;
            bins[index] = bins[index].saturating_add(1);
        }
    }
    Ok(())
}

pub(crate) fn stats_rows(
    channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
) -> EidosResult<crate::ColorStatsResult> {
    let stats = packed_channel_stats_rows(channels, width, src)?;
    let mut mean = [0.0f64; 4];
    let mut stddev = [0.0f64; 4];
    if stats.count > 0 {
        for channel in 0..stats.channel_count {
            mean[channel] = stats.sum[channel] as f64 / stats.count as f64;
            let mean_sq = stats.sum_sq[channel] as f64 / stats.count as f64;
            stddev[channel] = (mean_sq - mean[channel] * mean[channel]).max(0.0).sqrt();
        }
    }
    Ok(crate::ColorStatsResult {
        channel_count: stats.channel_count,
        count: stats.count,
        mean,
        stddev,
        min: stats.min,
        max: stats.max,
    })
}

pub(crate) fn percentile_rows(
    channels: PackedChannels,
    width: usize,
    src: eidos_core::VisibleRows<'_>,
    histograms: &mut [[u32; 256]; 4],
) -> EidosResult<crate::ColorPercentiles> {
    let offsets = packed_channel_offsets(channels);
    histograms.fill([0; 256]);
    let count = packed_channel_histogram_rows(channels, width, src, histograms)?;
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
