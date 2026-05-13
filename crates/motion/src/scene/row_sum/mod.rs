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
            Ok(eidos_frame::sum_abs_diff_native_row(prev, current))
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
