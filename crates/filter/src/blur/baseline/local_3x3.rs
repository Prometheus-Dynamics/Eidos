pub(crate) use super::*;

#[inline]
pub(crate) fn speckle_value(window: [u8; 9], threshold: u8) -> u8 {
    let center = window[4];
    let median = median9(window);
    if center.abs_diff(median) >= threshold {
        median
    } else {
        center
    }
}

pub(crate) fn luma_3x3(
    row0: eidos_frame::LumaRow<'_>,
    row1: eidos_frame::LumaRow<'_>,
    row2: eidos_frame::LumaRow<'_>,
    x0: usize,
    x1: usize,
    x2: usize,
) -> EidosResult<[u8; 9]> {
    match row0.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            let a = row0.data();
            let b = row1.data();
            let c = row2.data();
            Ok([
                a[x0], a[x1], a[x2], b[x0], b[x1], b[x2], c[x0], c[x1], c[x2],
            ])
        }
        LumaSourceKind::Yuyv | LumaSourceKind::Uyvy => {
            let a = row0.data();
            let b = row1.data();
            let c = row2.data();
            let odd = usize::from(row0.kind() == LumaSourceKind::Uyvy);
            let x0 = x0 * 2 + odd;
            let x1 = x1 * 2 + odd;
            let x2 = x2 * 2 + odd;
            Ok([
                a[x0], a[x1], a[x2], b[x0], b[x1], b[x2], c[x0], c[x1], c[x2],
            ])
        }
        LumaSourceKind::PackedColor(channels) => {
            let bpp = channels.bytes_per_pixel();
            let offsets = packed_rgb_offsets(channels);
            let a = row0.data();
            let b = row1.data();
            let c = row2.data();
            let x0 = x0 * bpp;
            let x1 = x1 * bpp;
            let x2 = x2 * bpp;
            Ok([
                packed_luma_fast(&a[x0..x0 + bpp], offsets),
                packed_luma_fast(&a[x1..x1 + bpp], offsets),
                packed_luma_fast(&a[x2..x2 + bpp], offsets),
                packed_luma_fast(&b[x0..x0 + bpp], offsets),
                packed_luma_fast(&b[x1..x1 + bpp], offsets),
                packed_luma_fast(&b[x2..x2 + bpp], offsets),
                packed_luma_fast(&c[x0..x0 + bpp], offsets),
                packed_luma_fast(&c[x1..x1 + bpp], offsets),
                packed_luma_fast(&c[x2..x2 + bpp], offsets),
            ])
        }
    }
}

#[inline]
pub(crate) fn packed_rgb_offsets(channels: eidos_frame::PackedChannels) -> (usize, usize, usize) {
    match channels {
        eidos_frame::PackedChannels::Rgb | eidos_frame::PackedChannels::Rgba => (0, 1, 2),
        eidos_frame::PackedChannels::Bgr | eidos_frame::PackedChannels::Bgra => (2, 1, 0),
    }
}

#[inline]
pub(crate) fn packed_luma_fast(pixel: &[u8], offsets: (usize, usize, usize)) -> u8 {
    eidos_frame::packed_luma_rgb(pixel[offsets.0], pixel[offsets.1], pixel[offsets.2])
}

pub(crate) fn local_filter_value_3x3(mode: LocalFilterMode, window: [u8; 9]) -> u8 {
    match mode {
        LocalFilterMode::Min => window.into_iter().min().unwrap_or(0),
        LocalFilterMode::Max => window.into_iter().max().unwrap_or(0),
        LocalFilterMode::Mean => {
            let sum: u32 = window.into_iter().map(u32::from).sum();
            ((sum + 4) / 9) as u8
        }
        LocalFilterMode::Range => {
            let min = window.into_iter().min().unwrap_or(0);
            let max = window.into_iter().max().unwrap_or(0);
            max.saturating_sub(min)
        }
        LocalFilterMode::Median => median9(window),
        LocalFilterMode::Rank { rank } => {
            let mut sorted = window;
            sorted.sort_unstable();
            let index = ((rank as usize * 8) + 50) / 100;
            sorted[index]
        }
    }
}

pub(crate) fn median9(mut values: [u8; 9]) -> u8 {
    macro_rules! sort_pair {
        ($a:expr, $b:expr) => {
            if values[$a] > values[$b] {
                values.swap($a, $b);
            }
        };
    }
    sort_pair!(1, 2);
    sort_pair!(4, 5);
    sort_pair!(7, 8);
    sort_pair!(0, 1);
    sort_pair!(3, 4);
    sort_pair!(6, 7);
    sort_pair!(1, 2);
    sort_pair!(4, 5);
    sort_pair!(7, 8);
    sort_pair!(0, 3);
    sort_pair!(5, 8);
    sort_pair!(4, 7);
    sort_pair!(3, 6);
    sort_pair!(1, 4);
    sort_pair!(2, 5);
    sort_pair!(4, 7);
    sort_pair!(4, 2);
    sort_pair!(6, 4);
    sort_pair!(4, 2);
    values[4]
}
