pub(crate) use super::*;
pub(crate) fn sum_scene_slices(
    prev: impl Iterator<Item = u8>,
    current: impl Iterator<Item = u8>,
) -> EidosResult<u64> {
    let mut sum = 0u64;
    for (prev, current) in prev.zip(current) {
        sum += u64::from(current.abs_diff(prev));
    }
    Ok(sum)
}

pub(crate) fn sum_scene_packed_same_layout(
    prev: &[u8],
    current: &[u8],
    channels: PackedChannels,
) -> u64 {
    match channels {
        PackedChannels::Rgb => {
            return sum_scene_packed_same_layout_offsets::<3, 0, 1, 2>(prev, current);
        }
        PackedChannels::Bgr => {
            return sum_scene_packed_same_layout_offsets::<3, 2, 1, 0>(prev, current);
        }
        PackedChannels::Rgba => {
            return sum_scene_packed_same_layout_offsets::<4, 0, 1, 2>(prev, current);
        }
        PackedChannels::Bgra => {
            return sum_scene_packed_same_layout_offsets::<4, 2, 1, 0>(prev, current);
        }
    }
}

pub(crate) fn sum_scene_packed_same_layout_offsets<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    prev: &[u8],
    current: &[u8],
) -> u64 {
    let mut sum = 0u64;
    for (prev, current) in prev.chunks_exact(BPP).zip(current.chunks_exact(BPP)) {
        let prev_luma = packed_luma_rgb(prev[R], prev[G], prev[B]);
        let current_luma = packed_luma_rgb(current[R], current[G], current[B]);
        sum += u64::from(current_luma.abs_diff(prev_luma));
    }
    sum
}

pub(crate) fn accumulate_scene_score_row(
    prev_row: LumaRow<'_>,
    current_row: LumaRow<'_>,
    threshold: u8,
    changed_pixels: &mut usize,
    high_delta_pixels: &mut usize,
    delta_sum: &mut u64,
    max_delta: &mut u8,
) -> EidosResult<()> {
    match (prev_row.kind(), current_row.kind()) {
        (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Native | LumaSourceKind::Nv12,
        ) => {
            let prev = &prev_row.data()[..prev_row.width()];
            let current = &current_row.data()[..current_row.width()];
            for x in 0..prev.len() {
                accumulate_score_delta(
                    current[x].abs_diff(prev[x]),
                    threshold,
                    changed_pixels,
                    high_delta_pixels,
                    delta_sum,
                    max_delta,
                );
            }
            Ok(())
        }
        (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv) => accumulate_scene_score_slices(
            prev_row.data()[..prev_row.width() * 2]
                .chunks_exact(2)
                .map(|pixel| pixel[0]),
            current_row.data()[..current_row.width() * 2]
                .chunks_exact(2)
                .map(|pixel| pixel[0]),
            threshold,
            changed_pixels,
            high_delta_pixels,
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
                accumulate_scene_score_packed_same_layout(
                    prev,
                    current,
                    prev_channels,
                    threshold,
                    changed_pixels,
                    high_delta_pixels,
                    delta_sum,
                    max_delta,
                );
                return Ok(());
            }
            let prev_bpp = prev_channels.bytes_per_pixel();
            let current_bpp = current_channels.bytes_per_pixel();
            let prev_offsets = packed_rgb_offsets(prev_channels);
            let current_offsets = packed_rgb_offsets(current_channels);
            accumulate_scene_score_slices(
                prev_row.data()[..prev_row.width() * prev_bpp]
                    .chunks_exact(prev_bpp)
                    .map(|pixel| packed_luma_fast(pixel, prev_offsets)),
                current_row.data()[..current_row.width() * current_bpp]
                    .chunks_exact(current_bpp)
                    .map(|pixel| packed_luma_fast(pixel, current_offsets)),
                threshold,
                changed_pixels,
                high_delta_pixels,
                delta_sum,
                max_delta,
            )
        }
        _ => {
            for x in 0..prev_row.width() {
                accumulate_score_delta(
                    current_row.value(x)?.abs_diff(prev_row.value(x)?),
                    threshold,
                    changed_pixels,
                    high_delta_pixels,
                    delta_sum,
                    max_delta,
                );
            }
            Ok(())
        }
    }
}

pub(crate) fn accumulate_scene_score_slices(
    prev: impl Iterator<Item = u8>,
    current: impl Iterator<Item = u8>,
    threshold: u8,
    changed_pixels: &mut usize,
    high_delta_pixels: &mut usize,
    delta_sum: &mut u64,
    max_delta: &mut u8,
) -> EidosResult<()> {
    for (prev, current) in prev.zip(current) {
        accumulate_score_delta(
            current.abs_diff(prev),
            threshold,
            changed_pixels,
            high_delta_pixels,
            delta_sum,
            max_delta,
        );
    }
    Ok(())
}

pub(crate) fn accumulate_scene_score_packed_same_layout(
    prev: &[u8],
    current: &[u8],
    channels: PackedChannels,
    threshold: u8,
    changed_pixels: &mut usize,
    high_delta_pixels: &mut usize,
    delta_sum: &mut u64,
    max_delta: &mut u8,
) {
    match channels {
        PackedChannels::Rgb => accumulate_scene_score_packed_same_layout_offsets::<3, 0, 1, 2>(
            prev,
            current,
            threshold,
            changed_pixels,
            high_delta_pixels,
            delta_sum,
            max_delta,
        ),
        PackedChannels::Bgr => accumulate_scene_score_packed_same_layout_offsets::<3, 2, 1, 0>(
            prev,
            current,
            threshold,
            changed_pixels,
            high_delta_pixels,
            delta_sum,
            max_delta,
        ),
        PackedChannels::Rgba => accumulate_scene_score_packed_same_layout_offsets::<4, 0, 1, 2>(
            prev,
            current,
            threshold,
            changed_pixels,
            high_delta_pixels,
            delta_sum,
            max_delta,
        ),
        PackedChannels::Bgra => accumulate_scene_score_packed_same_layout_offsets::<4, 2, 1, 0>(
            prev,
            current,
            threshold,
            changed_pixels,
            high_delta_pixels,
            delta_sum,
            max_delta,
        ),
    }
}

pub(crate) fn accumulate_scene_score_packed_same_layout_offsets<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    prev: &[u8],
    current: &[u8],
    threshold: u8,
    changed_pixels: &mut usize,
    high_delta_pixels: &mut usize,
    delta_sum: &mut u64,
    max_delta: &mut u8,
) {
    for (prev, current) in prev.chunks_exact(BPP).zip(current.chunks_exact(BPP)) {
        let prev_luma = packed_luma_rgb(prev[R], prev[G], prev[B]);
        let current_luma = packed_luma_rgb(current[R], current[G], current[B]);
        accumulate_score_delta(
            current_luma.abs_diff(prev_luma),
            threshold,
            changed_pixels,
            high_delta_pixels,
            delta_sum,
            max_delta,
        );
    }
}

#[inline]
pub(crate) fn accumulate_score_delta(
    delta: u8,
    threshold: u8,
    changed_pixels: &mut usize,
    high_delta_pixels: &mut usize,
    delta_sum: &mut u64,
    max_delta: &mut u8,
) {
    if delta > threshold {
        *changed_pixels += 1;
    }
    if delta >= 128 {
        *high_delta_pixels += 1;
    }
    *delta_sum += u64::from(delta);
    *max_delta = (*max_delta).max(delta);
}

pub(crate) fn accumulate_scene_slices(
    prev: impl Iterator<Item = u8>,
    current: impl Iterator<Item = u8>,
    threshold: u8,
    changed_pixels: &mut usize,
    high_delta_pixels: &mut usize,
    histogram: &mut [usize; 16],
    delta_sum: &mut u64,
    max_delta: &mut u8,
) -> EidosResult<()> {
    for (prev, current) in prev.zip(current) {
        accumulate_delta(
            current.abs_diff(prev),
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

pub(crate) fn accumulate_scene_packed_same_layout(
    prev: &[u8],
    current: &[u8],
    channels: PackedChannels,
    threshold: u8,
    changed_pixels: &mut usize,
    high_delta_pixels: &mut usize,
    histogram: &mut [usize; 16],
    delta_sum: &mut u64,
    max_delta: &mut u8,
) {
    match channels {
        PackedChannels::Rgb => accumulate_scene_packed_same_layout_offsets::<3, 0, 1, 2>(
            prev,
            current,
            threshold,
            changed_pixels,
            high_delta_pixels,
            histogram,
            delta_sum,
            max_delta,
        ),
        PackedChannels::Bgr => accumulate_scene_packed_same_layout_offsets::<3, 2, 1, 0>(
            prev,
            current,
            threshold,
            changed_pixels,
            high_delta_pixels,
            histogram,
            delta_sum,
            max_delta,
        ),
        PackedChannels::Rgba => accumulate_scene_packed_same_layout_offsets::<4, 0, 1, 2>(
            prev,
            current,
            threshold,
            changed_pixels,
            high_delta_pixels,
            histogram,
            delta_sum,
            max_delta,
        ),
        PackedChannels::Bgra => accumulate_scene_packed_same_layout_offsets::<4, 2, 1, 0>(
            prev,
            current,
            threshold,
            changed_pixels,
            high_delta_pixels,
            histogram,
            delta_sum,
            max_delta,
        ),
    }
}

pub(crate) fn accumulate_scene_packed_same_layout_offsets<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    prev: &[u8],
    current: &[u8],
    threshold: u8,
    changed_pixels: &mut usize,
    high_delta_pixels: &mut usize,
    histogram: &mut [usize; 16],
    delta_sum: &mut u64,
    max_delta: &mut u8,
) {
    for (prev, current) in prev.chunks_exact(BPP).zip(current.chunks_exact(BPP)) {
        let prev_luma = packed_luma_rgb(prev[R], prev[G], prev[B]);
        let current_luma = packed_luma_rgb(current[R], current[G], current[B]);
        accumulate_delta(
            current_luma.abs_diff(prev_luma),
            threshold,
            changed_pixels,
            high_delta_pixels,
            histogram,
            delta_sum,
            max_delta,
        );
    }
}

pub(crate) fn accumulate_delta(
    delta: u8,
    threshold: u8,
    changed_pixels: &mut usize,
    high_delta_pixels: &mut usize,
    histogram: &mut [usize; 16],
    delta_sum: &mut u64,
    max_delta: &mut u8,
) {
    if delta > threshold {
        *changed_pixels += 1;
    }
    if delta >= 128 {
        *high_delta_pixels += 1;
    }
    histogram[(delta / 16) as usize] += 1;
    *delta_sum += u64::from(delta);
    *max_delta = (*max_delta).max(delta);
}
