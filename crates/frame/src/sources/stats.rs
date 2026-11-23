use crate::{
    EidosError, EidosResult, LumaRow, LumaRows, LumaSourceKind, PackedChannels,
    min_max_strided_u8_row, min_max_u8_row, packed_luma_fast, packed_luma_rgb, packed_rgb_offsets,
    sum_abs_diff_luma_strided_row, sum_abs_diff_native_row, sum_abs_diff_packed_luma_pair_row,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LumaRowPairDeltaStats {
    pub changed_pixels: usize,
    pub high_delta_pixels: usize,
    pub delta_sum: u64,
    pub max_delta: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LumaRowPairDeltaHistogramStats {
    pub stats: LumaRowPairDeltaStats,
    pub histogram: [usize; 16],
}

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
pub fn sum_abs_diff_luma_rows(prev: LumaRow<'_>, current: LumaRow<'_>) -> EidosResult<u64> {
    if prev.width() != current.width() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "luma row pair widths differ",
        });
    }
    let width = prev.width();
    match (prev.kind(), current.kind()) {
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12,
        ) => {
            let prev =
                prev.data()
                    .get(..width)
                    .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                        reason: "previous native luma row is shorter than visible width",
                    })?;
            let current =
                current
                    .data()
                    .get(..width)
                    .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                        reason: "current native luma row is shorter than visible width",
                    })?;
            Ok(sum_abs_diff_native_row(prev, current))
        }
        (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv) => {
            let required = width
                .checked_mul(2)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "YUYV luma row pair byte count overflowed",
                })?;
            let prev = prev
                .data()
                .get(..required)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "previous YUYV row is shorter than visible width",
                })?;
            let current =
                current
                    .data()
                    .get(..required)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "current YUYV row is shorter than visible width",
                    })?;
            Ok(sum_abs_diff_luma_strided_row(2, width, prev, current))
        }
        (
            LumaSourceKind::PackedColor(prev_channels),
            LumaSourceKind::PackedColor(current_channels),
        ) => {
            let prev_bpp = prev_channels.bytes_per_pixel();
            let current_bpp = current_channels.bytes_per_pixel();
            let prev_required =
                width
                    .checked_mul(prev_bpp)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "previous packed luma row byte count overflowed",
                    })?;
            let current_required =
                width
                    .checked_mul(current_bpp)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "current packed luma row byte count overflowed",
                    })?;
            let prev =
                prev.data()
                    .get(..prev_required)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "previous packed row is shorter than visible width",
                    })?;
            let current = current.data().get(..current_required).ok_or(
                EidosError::InvalidFrameDescriptor {
                    reason: "current packed row is shorter than visible width",
                },
            )?;
            Ok(sum_abs_diff_packed_luma_pair_row(
                prev_channels,
                current_channels,
                width,
                prev,
                current,
            ))
        }
        _ => {
            let mut sum = 0u64;
            for x in 0..width {
                sum += u64::from(current.value(x)?.abs_diff(prev.value(x)?));
            }
            Ok(sum)
        }
    }
}

/// Kernel backend [`sum_abs_diff_luma_rows`] runs for a row pair of these
/// source kinds on this build and CPU.
///
/// Mirrors that function's dispatch: same-class native/NV12, YUYV, and
/// same-layout packed pairs reach the x86 or NEON leaves when available and
/// their specialized scalar leaves otherwise. Mixed packed layouts use a
/// specialized scalar leaf; mixed source classes read pixel by pixel.
pub fn sum_abs_diff_luma_rows_backend(
    prev: LumaSourceKind,
    current: LumaSourceKind,
) -> eidos_core::CvBackendKind {
    use eidos_core::CvBackendKind;
    if !luma_row_pair_is_specialized(prev, current) {
        return CvBackendKind::Scalar;
    }
    if let (LumaSourceKind::PackedColor(prev), LumaSourceKind::PackedColor(current)) =
        (prev, current)
        && prev != current
    {
        return CvBackendKind::ScalarSpecialized;
    }
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    {
        if crate::neon_ready() {
            crate::NEON_BACKEND
        } else {
            CvBackendKind::ScalarSpecialized
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        use eidos_core::X86Feature;
        let features = eidos_core::detected_x86_features();
        match prev {
            LumaSourceKind::Native | LumaSourceKind::Nv12
                if features.supports(X86Feature::Sse2) =>
            {
                CvBackendKind::X86Sse2
            }
            LumaSourceKind::PackedColor(channels)
                if channels.bytes_per_pixel() == 4
                    && features.supports(X86Feature::Ssse3)
                    && features.supports(X86Feature::Avx2) =>
            {
                CvBackendKind::X86Avx2
            }
            LumaSourceKind::Yuyv | LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_)
                if features.supports(X86Feature::Ssse3) =>
            {
                CvBackendKind::X86Ssse3
            }
            _ => CvBackendKind::ScalarSpecialized,
        }
    }
    #[cfg(not(any(
        all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ),
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
    )))]
    {
        CvBackendKind::ScalarSpecialized
    }
}

/// Kernel backend [`luma_row_pair_delta_stats`] and
/// [`luma_row_pair_delta_histogram_stats`] run for a row pair of these source
/// kinds. Both are scalar: same-class pairs use specialized slice leaves and
/// mixed classes read pixel by pixel.
pub fn luma_row_pair_delta_stats_backend(
    prev: LumaSourceKind,
    current: LumaSourceKind,
) -> eidos_core::CvBackendKind {
    if luma_row_pair_is_specialized(prev, current) {
        eidos_core::CvBackendKind::ScalarSpecialized
    } else {
        eidos_core::CvBackendKind::Scalar
    }
}

/// Whether a row pair shares one source class, which is what the row-pair
/// statistics kernels specialize on.
fn luma_row_pair_is_specialized(prev: LumaSourceKind, current: LumaSourceKind) -> bool {
    matches!(
        (prev, current),
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12
        ) | (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv)
            | (
                LumaSourceKind::PackedColor(_),
                LumaSourceKind::PackedColor(_)
            )
    )
}

pub fn luma_row_pair_delta_stats(
    prev: LumaRow<'_>,
    current: LumaRow<'_>,
    threshold: u8,
) -> EidosResult<LumaRowPairDeltaStats> {
    let mut stats = LumaRowPairDeltaStats::default();
    let mut histogram = None;
    accumulate_luma_row_pair_delta_stats(prev, current, threshold, &mut stats, &mut histogram)?;
    Ok(stats)
}

pub fn luma_row_pair_delta_histogram_stats(
    prev: LumaRow<'_>,
    current: LumaRow<'_>,
    threshold: u8,
) -> EidosResult<LumaRowPairDeltaHistogramStats> {
    let mut stats = LumaRowPairDeltaStats::default();
    let mut histogram_storage = [0usize; 16];
    let mut histogram = Some(&mut histogram_storage);
    accumulate_luma_row_pair_delta_stats(prev, current, threshold, &mut stats, &mut histogram)?;
    Ok(LumaRowPairDeltaHistogramStats {
        stats,
        histogram: histogram_storage,
    })
}

pub fn build_luma_histogram_rows(
    rows: &LumaRows<'_>,
    histogram: &mut [u32; 256],
) -> EidosResult<()> {
    histogram.fill(0);
    let width = rows.width();
    match rows.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            for y in 0..rows.len() {
                let row = rows.row(y)?;
                let data = row
                    .data()
                    .get(..width)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "native luma histogram row is shorter than visible width",
                    })?;
                accumulate_luma_histogram_slice(data.iter().copied(), histogram);
            }
        }
        LumaSourceKind::Yuyv => {
            let required = width
                .checked_mul(2)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "YUYV luma histogram row byte count overflowed",
                })?;
            for y in 0..rows.len() {
                let row = rows.row(y)?;
                let data =
                    row.data()
                        .get(..required)
                        .ok_or(EidosError::InvalidFrameDescriptor {
                            reason: "YUYV luma histogram row is shorter than visible width",
                        })?;
                accumulate_luma_histogram_slice(
                    data.chunks_exact(2).map(|pixel| pixel[0]),
                    histogram,
                );
            }
        }
        LumaSourceKind::Uyvy => {
            let required = width
                .checked_mul(2)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "UYVY luma histogram row byte count overflowed",
                })?;
            for y in 0..rows.len() {
                let row = rows.row(y)?;
                let data =
                    row.data()
                        .get(..required)
                        .ok_or(EidosError::InvalidFrameDescriptor {
                            reason: "UYVY luma histogram row is shorter than visible width",
                        })?;
                accumulate_luma_histogram_slice(
                    data.chunks_exact(2).map(|pixel| pixel[1]),
                    histogram,
                );
            }
        }
        LumaSourceKind::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let required = width
                .checked_mul(bpp)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "packed luma histogram row byte count overflowed",
                })?;
            for y in 0..rows.len() {
                let row = rows.row(y)?;
                let data =
                    row.data()
                        .get(..required)
                        .ok_or(EidosError::InvalidFrameDescriptor {
                            reason: "packed luma histogram row is shorter than visible width",
                        })?;
                accumulate_packed_luma_histogram_row(channels, width, data, histogram);
            }
        }
    }
    Ok(())
}

pub fn min_max_luma_rows(rows: &LumaRows<'_>) -> EidosResult<(u8, u8)> {
    let width = rows.width();
    let mut min_value = u8::MAX;
    let mut max_value = u8::MIN;
    match rows.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            for y in 0..rows.len() {
                let row = rows.row(y)?;
                if let Some((row_min, row_max)) = min_max_u8_row(width, row.data())? {
                    min_value = min_value.min(row_min);
                    max_value = max_value.max(row_max);
                }
                if min_value == u8::MIN && max_value == u8::MAX {
                    return Ok((min_value, max_value));
                }
            }
        }
        LumaSourceKind::Yuyv => {
            for y in 0..rows.len() {
                let row = rows.row(y)?;
                if let Some((row_min, row_max)) = min_max_strided_u8_row(2, width, row.data())? {
                    min_value = min_value.min(row_min);
                    max_value = max_value.max(row_max);
                }
                if min_value == u8::MIN && max_value == u8::MAX {
                    return Ok((min_value, max_value));
                }
            }
        }
        LumaSourceKind::Uyvy => {
            for y in 0..rows.len() {
                let row = rows.row(y)?;
                for x in 0..width {
                    let value = row.value(x)?;
                    min_value = min_value.min(value);
                    max_value = max_value.max(value);
                }
                if min_value == u8::MIN && max_value == u8::MAX {
                    return Ok((min_value, max_value));
                }
            }
        }
        LumaSourceKind::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let required = width
                .checked_mul(bpp)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "packed luma min/max row byte count overflowed",
                })?;
            let offsets = packed_rgb_offsets(channels);
            for y in 0..rows.len() {
                let row = rows.row(y)?;
                let data =
                    row.data()
                        .get(..required)
                        .ok_or(EidosError::InvalidFrameDescriptor {
                            reason: "packed luma min/max row is shorter than visible width",
                        })?;
                for pixel in data.chunks_exact(bpp).take(width) {
                    let value = packed_luma_fast(pixel, offsets);
                    min_value = min_value.min(value);
                    max_value = max_value.max(value);
                }
                if min_value == u8::MIN && max_value == u8::MAX {
                    return Ok((min_value, max_value));
                }
            }
        }
    }
    Ok((min_value, max_value))
}

pub fn ensure_luma_row_ring_row<'a>(
    rows: &LumaRows<'_>,
    y: usize,
    ring: &'a mut [u8],
    tags: &mut [usize],
) -> EidosResult<&'a [u8]> {
    let width = rows.width();
    if tags.is_empty() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "luma row ring requires at least one tag slot",
        });
    }
    let required = width
        .checked_mul(tags.len())
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "luma row ring byte count overflowed",
        })?;
    if ring.len() < required {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "luma row ring storage is shorter than width times tag count",
        });
    }
    let slot = y % tags.len();
    let start = slot * width;
    let end = start + width;
    if tags[slot] != y {
        rows.row(y)?.copy_luma_to(&mut ring[start..end])?;
        tags[slot] = y;
    }
    Ok(&ring[start..end])
}

fn accumulate_luma_histogram_slice(values: impl Iterator<Item = u8>, histogram: &mut [u32; 256]) {
    for value in values {
        histogram[value as usize] = histogram[value as usize].saturating_add(1);
    }
}

fn accumulate_packed_luma_histogram_row(
    channels: PackedChannels,
    width: usize,
    row: &[u8],
    histogram: &mut [u32; 256],
) {
    match channels {
        PackedChannels::Rgb => {
            accumulate_packed_luma_histogram_row_layout::<3, 0, 1, 2>(width, row, histogram)
        }
        PackedChannels::Bgr => {
            accumulate_packed_luma_histogram_row_layout::<3, 2, 1, 0>(width, row, histogram)
        }
        PackedChannels::Rgba => {
            accumulate_packed_luma_histogram_row_layout::<4, 0, 1, 2>(width, row, histogram)
        }
        PackedChannels::Bgra => {
            accumulate_packed_luma_histogram_row_layout::<4, 2, 1, 0>(width, row, histogram)
        }
    }
}

fn accumulate_packed_luma_histogram_row_layout<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    width: usize,
    row: &[u8],
    histogram: &mut [u32; 256],
) {
    for pixel in row.chunks_exact(BPP).take(width) {
        let value = packed_luma_rgb(pixel[R], pixel[G], pixel[B]);
        histogram[value as usize] = histogram[value as usize].saturating_add(1);
    }
}

fn accumulate_luma_row_pair_delta_stats(
    prev: LumaRow<'_>,
    current: LumaRow<'_>,
    threshold: u8,
    stats: &mut LumaRowPairDeltaStats,
    histogram: &mut Option<&mut [usize; 16]>,
) -> EidosResult<()> {
    if prev.width() != current.width() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "luma row pair widths differ",
        });
    }
    let width = prev.width();
    match (prev.kind(), current.kind()) {
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12,
        ) => {
            let prev = prev
                .data()
                .get(..width)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "previous native luma row is shorter than visible width",
                })?;
            let current =
                current
                    .data()
                    .get(..width)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "current native luma row is shorter than visible width",
                    })?;
            for (prev, current) in prev.iter().zip(current) {
                record_luma_pair_delta((*current).abs_diff(*prev), threshold, stats, histogram);
            }
            Ok(())
        }
        (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv) => {
            let required = width
                .checked_mul(2)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "YUYV luma row pair byte count overflowed",
                })?;
            let prev = prev
                .data()
                .get(..required)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "previous YUYV row is shorter than visible width",
                })?;
            let current =
                current
                    .data()
                    .get(..required)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "current YUYV row is shorter than visible width",
                    })?;
            for (prev, current) in prev.chunks_exact(2).zip(current.chunks_exact(2)) {
                record_luma_pair_delta(current[0].abs_diff(prev[0]), threshold, stats, histogram);
            }
            Ok(())
        }
        (
            LumaSourceKind::PackedColor(prev_channels),
            LumaSourceKind::PackedColor(current_channels),
        ) => {
            let prev_bpp = prev_channels.bytes_per_pixel();
            let current_bpp = current_channels.bytes_per_pixel();
            let prev_required =
                width
                    .checked_mul(prev_bpp)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "previous packed luma row byte count overflowed",
                    })?;
            let current_required =
                width
                    .checked_mul(current_bpp)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "current packed luma row byte count overflowed",
                    })?;
            let prev =
                prev.data()
                    .get(..prev_required)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "previous packed row is shorter than visible width",
                    })?;
            let current = current.data().get(..current_required).ok_or(
                EidosError::InvalidFrameDescriptor {
                    reason: "current packed row is shorter than visible width",
                },
            )?;
            accumulate_packed_luma_pair_delta_stats(
                prev_channels,
                current_channels,
                prev,
                current,
                threshold,
                stats,
                histogram,
            );
            Ok(())
        }
        _ => {
            for x in 0..width {
                record_luma_pair_delta(
                    current.value(x)?.abs_diff(prev.value(x)?),
                    threshold,
                    stats,
                    histogram,
                );
            }
            Ok(())
        }
    }
}

fn accumulate_packed_luma_pair_delta_stats(
    prev_channels: PackedChannels,
    current_channels: PackedChannels,
    prev: &[u8],
    current: &[u8],
    threshold: u8,
    stats: &mut LumaRowPairDeltaStats,
    histogram: &mut Option<&mut [usize; 16]>,
) {
    match (prev_channels, current_channels) {
        (PackedChannels::Rgb, PackedChannels::Rgb) => {
            accumulate_packed_luma_pair_delta_stats_layout::<3, 0, 1, 2, 3, 0, 1, 2>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Rgb, PackedChannels::Bgr) => {
            accumulate_packed_luma_pair_delta_stats_layout::<3, 0, 1, 2, 3, 2, 1, 0>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Rgb, PackedChannels::Rgba) => {
            accumulate_packed_luma_pair_delta_stats_layout::<3, 0, 1, 2, 4, 0, 1, 2>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Rgb, PackedChannels::Bgra) => {
            accumulate_packed_luma_pair_delta_stats_layout::<3, 0, 1, 2, 4, 2, 1, 0>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Bgr, PackedChannels::Rgb) => {
            accumulate_packed_luma_pair_delta_stats_layout::<3, 2, 1, 0, 3, 0, 1, 2>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Bgr, PackedChannels::Bgr) => {
            accumulate_packed_luma_pair_delta_stats_layout::<3, 2, 1, 0, 3, 2, 1, 0>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Bgr, PackedChannels::Rgba) => {
            accumulate_packed_luma_pair_delta_stats_layout::<3, 2, 1, 0, 4, 0, 1, 2>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Bgr, PackedChannels::Bgra) => {
            accumulate_packed_luma_pair_delta_stats_layout::<3, 2, 1, 0, 4, 2, 1, 0>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Rgba, PackedChannels::Rgb) => {
            accumulate_packed_luma_pair_delta_stats_layout::<4, 0, 1, 2, 3, 0, 1, 2>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Rgba, PackedChannels::Bgr) => {
            accumulate_packed_luma_pair_delta_stats_layout::<4, 0, 1, 2, 3, 2, 1, 0>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Rgba, PackedChannels::Rgba) => {
            accumulate_packed_luma_pair_delta_stats_layout::<4, 0, 1, 2, 4, 0, 1, 2>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Rgba, PackedChannels::Bgra) => {
            accumulate_packed_luma_pair_delta_stats_layout::<4, 0, 1, 2, 4, 2, 1, 0>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Bgra, PackedChannels::Rgb) => {
            accumulate_packed_luma_pair_delta_stats_layout::<4, 2, 1, 0, 3, 0, 1, 2>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Bgra, PackedChannels::Bgr) => {
            accumulate_packed_luma_pair_delta_stats_layout::<4, 2, 1, 0, 3, 2, 1, 0>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Bgra, PackedChannels::Rgba) => {
            accumulate_packed_luma_pair_delta_stats_layout::<4, 2, 1, 0, 4, 0, 1, 2>(
                prev, current, threshold, stats, histogram,
            )
        }
        (PackedChannels::Bgra, PackedChannels::Bgra) => {
            accumulate_packed_luma_pair_delta_stats_layout::<4, 2, 1, 0, 4, 2, 1, 0>(
                prev, current, threshold, stats, histogram,
            )
        }
    }
}

fn accumulate_packed_luma_pair_delta_stats_layout<
    const PREV_BPP: usize,
    const PREV_R: usize,
    const PREV_G: usize,
    const PREV_B: usize,
    const CURRENT_BPP: usize,
    const CURRENT_R: usize,
    const CURRENT_G: usize,
    const CURRENT_B: usize,
>(
    prev: &[u8],
    current: &[u8],
    threshold: u8,
    stats: &mut LumaRowPairDeltaStats,
    histogram: &mut Option<&mut [usize; 16]>,
) {
    for (prev, current) in prev
        .chunks_exact(PREV_BPP)
        .zip(current.chunks_exact(CURRENT_BPP))
    {
        let prev_luma = packed_luma_rgb(prev[PREV_R], prev[PREV_G], prev[PREV_B]);
        let current_luma =
            packed_luma_rgb(current[CURRENT_R], current[CURRENT_G], current[CURRENT_B]);
        record_luma_pair_delta(
            current_luma.abs_diff(prev_luma),
            threshold,
            stats,
            histogram,
        );
    }
}

#[inline]
fn record_luma_pair_delta(
    delta: u8,
    threshold: u8,
    stats: &mut LumaRowPairDeltaStats,
    histogram: &mut Option<&mut [usize; 16]>,
) {
    if delta > threshold {
        stats.changed_pixels += 1;
    }
    if delta >= 128 {
        stats.high_delta_pixels += 1;
    }
    stats.delta_sum += u64::from(delta);
    stats.max_delta = stats.max_delta.max(delta);
    if let Some(histogram) = histogram.as_deref_mut() {
        histogram[(delta / 16) as usize] += 1;
    }
}
