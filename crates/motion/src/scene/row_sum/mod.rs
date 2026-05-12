pub(crate) use super::*;
pub(crate) fn accumulate_scene_row(
    prev_row: LumaRow<'_>,
    current_row: LumaRow<'_>,
    threshold: u8,
    changed_pixels: &mut usize,
    high_delta_pixels: &mut usize,
    histogram: &mut [usize; 16],
    delta_sum: &mut u64,
    max_delta: &mut u8,
) -> EidosResult<()> {
    match (prev_row.kind(), current_row.kind()) {
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12,
        ) => accumulate_scene_slices(
            prev_row.data()[..prev_row.width()].iter().copied(),
            current_row.data()[..current_row.width()].iter().copied(),
            threshold,
            changed_pixels,
            high_delta_pixels,
            histogram,
            delta_sum,
            max_delta,
        ),
        (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv) => accumulate_scene_slices(
            prev_row.data()[..prev_row.width() * 2]
                .chunks_exact(2)
                .map(|pixel| pixel[0]),
            current_row.data()[..current_row.width() * 2]
                .chunks_exact(2)
                .map(|pixel| pixel[0]),
            threshold,
            changed_pixels,
            high_delta_pixels,
            histogram,
            delta_sum,
            max_delta,
        ),
        (
            LumaSourceKind::PackedColor(prev_channels),
            LumaSourceKind::PackedColor(current_channels),
        ) => {
            if prev_channels == current_channels {
                let bpp = prev_channels.bytes_per_pixel();
                let prev = &prev_row.data()[..prev_row.width() * bpp];
                let current = &current_row.data()[..current_row.width() * bpp];
                accumulate_scene_packed_same_layout(
                    prev,
                    current,
                    prev_channels,
                    threshold,
                    changed_pixels,
                    high_delta_pixels,
                    histogram,
                    delta_sum,
                    max_delta,
                );
                return Ok(());
            }
            let prev_bpp = prev_channels.bytes_per_pixel();
            let current_bpp = current_channels.bytes_per_pixel();
            let prev_offsets = packed_rgb_offsets(prev_channels);
            let current_offsets = packed_rgb_offsets(current_channels);
            accumulate_scene_slices(
                prev_row.data()[..prev_row.width() * prev_bpp]
                    .chunks_exact(prev_bpp)
                    .map(|pixel| packed_luma_fast(pixel, prev_offsets)),
                current_row.data()[..current_row.width() * current_bpp]
                    .chunks_exact(current_bpp)
                    .map(|pixel| packed_luma_fast(pixel, current_offsets)),
                threshold,
                changed_pixels,
                high_delta_pixels,
                histogram,
                delta_sum,
                max_delta,
            )
        }
        _ => {
            for x in 0..prev_row.width() {
                let delta = current_row.value(x)?.abs_diff(prev_row.value(x)?);
                accumulate_delta(
                    delta,
                    threshold,
                    changed_pixels,
                    high_delta_pixels,
                    histogram,
                    delta_sum,
                    max_delta,
                );
            }
            Ok(())
        }
    }
}

pub(crate) fn sum_scene_row(prev_row: LumaRow<'_>, current_row: LumaRow<'_>) -> EidosResult<u64> {
    match (prev_row.kind(), current_row.kind()) {
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12,
        ) => {
            let prev = &prev_row.data()[..prev_row.width()];
            let current = &current_row.data()[..current_row.width()];
            Ok(sum_abs_diff_slices(prev, current))
        }
        (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv) => sum_scene_slices(
            prev_row.data()[..prev_row.width() * 2]
                .chunks_exact(2)
                .map(|pixel| pixel[0]),
            current_row.data()[..current_row.width() * 2]
                .chunks_exact(2)
                .map(|pixel| pixel[0]),
        ),
        (
            LumaSourceKind::PackedColor(prev_channels),
            LumaSourceKind::PackedColor(current_channels),
        ) => {
            if prev_channels == current_channels {
                let bpp = prev_channels.bytes_per_pixel();
                let prev = &prev_row.data()[..prev_row.width() * bpp];
                let current = &current_row.data()[..current_row.width() * bpp];
                return Ok(sum_scene_packed_same_layout(prev, current, prev_channels));
            }
            let prev_bpp = prev_channels.bytes_per_pixel();
            let current_bpp = current_channels.bytes_per_pixel();
            let prev_offsets = packed_rgb_offsets(prev_channels);
            let current_offsets = packed_rgb_offsets(current_channels);
            sum_scene_slices(
                prev_row.data()[..prev_row.width() * prev_bpp]
                    .chunks_exact(prev_bpp)
                    .map(|pixel| packed_luma_fast(pixel, prev_offsets)),
                current_row.data()[..current_row.width() * current_bpp]
                    .chunks_exact(current_bpp)
                    .map(|pixel| packed_luma_fast(pixel, current_offsets)),
            )
        }
        _ => {
            let mut sum = 0u64;
            for x in 0..prev_row.width() {
                sum += u64::from(current_row.value(x)?.abs_diff(prev_row.value(x)?));
            }
            Ok(sum)
        }
    }
}

pub(crate) fn sum_abs_diff_slices(prev: &[u8], current: &[u8]) -> u64 {
    const BLOCK_LEN: usize = 32 * 1024;
    let len = prev.len().min(current.len());
    let prev = &prev[..len];
    let current = &current[..len];
    let block_len = BLOCK_LEN - (BLOCK_LEN % 16);
    let mut sum = 0u64;
    let mut block_start = 0usize;

    while block_start + block_len <= len {
        sum += sum_abs_diff_block_u32(
            &prev[block_start..block_start + block_len],
            &current[block_start..block_start + block_len],
        );
        block_start += block_len;
    }

    let remainder_len = len - block_start;
    let vector_len = remainder_len - (remainder_len % 16);
    if vector_len > 0 {
        sum += sum_abs_diff_block_u32(
            &prev[block_start..block_start + vector_len],
            &current[block_start..block_start + vector_len],
        );
        block_start += vector_len;
    }
    for x in block_start..len {
        sum += u64::from(current[x].abs_diff(prev[x]));
    }
    sum
}

#[inline(always)]
pub(crate) fn sum_abs_diff_block_u32(prev: &[u8], current: &[u8]) -> u64 {
    let mut sum0 = 0u32;
    let mut sum1 = 0u32;
    let mut sum2 = 0u32;
    let mut sum3 = 0u32;
    let mut sum4 = 0u32;
    let mut sum5 = 0u32;
    let mut sum6 = 0u32;
    let mut sum7 = 0u32;
    let mut sum8 = 0u32;
    let mut sum9 = 0u32;
    let mut sum10 = 0u32;
    let mut sum11 = 0u32;
    let mut sum12 = 0u32;
    let mut sum13 = 0u32;
    let mut sum14 = 0u32;
    let mut sum15 = 0u32;

    for (prev, current) in prev.chunks_exact(16).zip(current.chunks_exact(16)) {
        sum0 += u32::from(current[0].abs_diff(prev[0]));
        sum1 += u32::from(current[1].abs_diff(prev[1]));
        sum2 += u32::from(current[2].abs_diff(prev[2]));
        sum3 += u32::from(current[3].abs_diff(prev[3]));
        sum4 += u32::from(current[4].abs_diff(prev[4]));
        sum5 += u32::from(current[5].abs_diff(prev[5]));
        sum6 += u32::from(current[6].abs_diff(prev[6]));
        sum7 += u32::from(current[7].abs_diff(prev[7]));
        sum8 += u32::from(current[8].abs_diff(prev[8]));
        sum9 += u32::from(current[9].abs_diff(prev[9]));
        sum10 += u32::from(current[10].abs_diff(prev[10]));
        sum11 += u32::from(current[11].abs_diff(prev[11]));
        sum12 += u32::from(current[12].abs_diff(prev[12]));
        sum13 += u32::from(current[13].abs_diff(prev[13]));
        sum14 += u32::from(current[14].abs_diff(prev[14]));
        sum15 += u32::from(current[15].abs_diff(prev[15]));
    }

    u64::from(sum0)
        + u64::from(sum1)
        + u64::from(sum2)
        + u64::from(sum3)
        + u64::from(sum4)
        + u64::from(sum5)
        + u64::from(sum6)
        + u64::from(sum7)
        + u64::from(sum8)
        + u64::from(sum9)
        + u64::from(sum10)
        + u64::from(sum11)
        + u64::from(sum12)
        + u64::from(sum13)
        + u64::from(sum14)
        + u64::from(sum15)
}
