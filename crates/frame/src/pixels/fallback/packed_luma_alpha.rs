#[allow(clippy::too_many_arguments)]
pub fn packed_luma_difference_mask_row(
    prev_channels: PackedChannels,
    current_channels: PackedChannels,
    width: usize,
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        if neon::packed_luma_difference_mask_row(
            prev_channels,
            current_channels,
            width,
            mode,
            threshold,
            prev,
            current,
            dst,
        ) {
            return;
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        if x86::packed_luma_difference_mask_row(
            prev_channels,
            current_channels,
            width,
            mode,
            threshold,
            prev,
            current,
            dst,
        ) {
            return;
        }
    }
    match (prev_channels, current_channels) {
        (PackedChannels::Rgb, PackedChannels::Rgb) => {
            packed_luma_difference_mask_row_layout::<3, 0, 1, 2, 3, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Rgb, PackedChannels::Bgr) => {
            packed_luma_difference_mask_row_layout::<3, 0, 1, 2, 3, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Rgb, PackedChannels::Rgba) => {
            packed_luma_difference_mask_row_layout::<3, 0, 1, 2, 4, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Rgb, PackedChannels::Bgra) => {
            packed_luma_difference_mask_row_layout::<3, 0, 1, 2, 4, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Bgr, PackedChannels::Rgb) => {
            packed_luma_difference_mask_row_layout::<3, 2, 1, 0, 3, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Bgr, PackedChannels::Bgr) => {
            packed_luma_difference_mask_row_layout::<3, 2, 1, 0, 3, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Bgr, PackedChannels::Rgba) => {
            packed_luma_difference_mask_row_layout::<3, 2, 1, 0, 4, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Bgr, PackedChannels::Bgra) => {
            packed_luma_difference_mask_row_layout::<3, 2, 1, 0, 4, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Rgba, PackedChannels::Rgb) => {
            packed_luma_difference_mask_row_layout::<4, 0, 1, 2, 3, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Rgba, PackedChannels::Bgr) => {
            packed_luma_difference_mask_row_layout::<4, 0, 1, 2, 3, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Rgba, PackedChannels::Rgba) => {
            packed_luma_difference_mask_row_layout::<4, 0, 1, 2, 4, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Rgba, PackedChannels::Bgra) => {
            packed_luma_difference_mask_row_layout::<4, 0, 1, 2, 4, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Bgra, PackedChannels::Rgb) => {
            packed_luma_difference_mask_row_layout::<4, 2, 1, 0, 3, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Bgra, PackedChannels::Bgr) => {
            packed_luma_difference_mask_row_layout::<4, 2, 1, 0, 3, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Bgra, PackedChannels::Rgba) => {
            packed_luma_difference_mask_row_layout::<4, 2, 1, 0, 4, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            )
        }
        (PackedChannels::Bgra, PackedChannels::Bgra) => {
            packed_luma_difference_mask_row_layout::<4, 2, 1, 0, 4, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            )
        }
    }
}

#[inline]
fn alpha_premultiply_packed_row_scalar(width: usize, row: &mut [u8]) {
    let len = width.min(row.len() / 4);
    for pixel in row.chunks_exact_mut(4).take(len) {
        let alpha = u16::from(pixel[3]);
        pixel[0] = ((u16::from(pixel[0]) * alpha + 127) / 255) as u8;
        pixel[1] = ((u16::from(pixel[1]) * alpha + 127) / 255) as u8;
        pixel[2] = ((u16::from(pixel[2]) * alpha + 127) / 255) as u8;
    }
}

#[inline]
fn alpha_unpremultiply_packed_row_scalar(width: usize, row: &mut [u8], table: &[u8; 256 * 256]) {
    let len = width.min(row.len() / 4);
    for pixel in row.chunks_exact_mut(4).take(len) {
        let offset = pixel[3] as usize * 256;
        pixel[0] = table[offset + pixel[0] as usize];
        pixel[1] = table[offset + pixel[1] as usize];
        pixel[2] = table[offset + pixel[2] as usize];
    }
}

fn alpha_unpremultiply_table() -> &'static [u8; 256 * 256] {
    static TABLE: OnceLock<Box<[u8; 256 * 256]>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = Box::new([0; 256 * 256]);
        for value in 0..256 {
            table[value] = value as u8;
        }
        for alpha in 1..256 {
            for value in 0..256 {
                table[alpha * 256 + value] =
                    ((value as u16 * 255 + alpha as u16 / 2) / alpha as u16).min(255) as u8;
            }
        }
        table
    })
}

#[inline]
fn horizontal_3tap_luma_row_u16_scalar(data: &[u8], out: &mut [u16]) {
    let len = data.len().min(out.len());
    if len == 0 {
        return;
    }
    out[0] = 3 * u16::from(data[0]) + u16::from(data[len.min(2) - 1]);
    for x in 1..len.saturating_sub(1) {
        out[x] = u16::from(data[x - 1]) + 2 * u16::from(data[x]) + u16::from(data[x + 1]);
    }
    if len > 1 {
        out[len - 1] = u16::from(data[len - 2]) + 3 * u16::from(data[len - 1]);
    }
}

#[inline]
fn horizontal_3tap_luma_row_u32_scalar(data: &[u8], out: &mut [u32]) {
    let len = data.len().min(out.len());
    if len == 0 {
        return;
    }
    out[0] = 3 * u32::from(data[0]) + u32::from(data[len.min(2) - 1]);
    for x in 1..len.saturating_sub(1) {
        out[x] = u32::from(data[x - 1]) + 2 * u32::from(data[x]) + u32::from(data[x + 1]);
    }
    if len > 1 {
        out[len - 1] = u32::from(data[len - 2]) + 3 * u32::from(data[len - 1]);
    }
}

#[inline]
fn rgb_to_ycbcr_packed_row_scalar(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    let (sr, sg, sb) = packed_rgb_offsets(src_channels);
    let (dy, dcb, dcr) = packed_rgb_offsets(dst_channels);
    for x in 0..len {
        let offset = x * 4;
        let r = i32::from(src[offset + sr]);
        let g = i32::from(src[offset + sg]);
        let b = i32::from(src[offset + sb]);
        dst[offset + dy] = bt601_i32_to_u8(19_595 * r + 38_470 * g + 7_471 * b);
        dst[offset + dcb] = bt601_i32_to_u8(8_388_608 - 11_059 * r - 21_709 * g + 32_768 * b);
        dst[offset + dcr] = bt601_i32_to_u8(8_388_608 + 32_768 * r - 27_439 * g - 5_329 * b);
        dst[offset + 3] = src[offset + 3];
    }
}

#[inline]
fn ycbcr_to_rgb_packed_row_scalar(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    let (sy, scb, scr) = packed_rgb_offsets(src_channels);
    let (dr, dg, db) = packed_rgb_offsets(dst_channels);
    for x in 0..len {
        let offset = x * 4;
        let y = i32::from(src[offset + sy]) << 16;
        let cb = i32::from(src[offset + scb]) - 128;
        let cr = i32::from(src[offset + scr]) - 128;
        dst[offset + dr] = bt601_i32_to_u8(y + 91_881 * cr);
        dst[offset + dg] = bt601_i32_to_u8(y - 22_553 * cb - 46_802 * cr);
        dst[offset + db] = bt601_i32_to_u8(y + 116_130 * cb);
        dst[offset + 3] = src[offset + 3];
    }
}

#[inline]
fn bt601_i32_to_u8(value: i32) -> u8 {
    ((value + 32_768) >> 16).clamp(0, 255) as u8
}

#[inline]
fn downscale_2x2_u8_row_scalar(row0: &[u8], row1: &[u8], dst: &mut [u8]) {
    let len = dst.len().min(row0.len() / 2).min(row1.len() / 2);
    for (x, out) in dst.iter_mut().enumerate().take(len) {
        let offset = x * 2;
        let sum = u16::from(row0[offset])
            + u16::from(row0[offset + 1])
            + u16::from(row1[offset])
            + u16::from(row1[offset + 1]);
        *out = (sum >> 2) as u8;
    }
}

#[inline]
fn mask_highlight_replace_packed_row_scalar<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) {
    let len = width.min(mask.len()).min(row.len() / BPP);
    for (x, mask) in mask.iter().copied().enumerate().take(len) {
        if mask != 0 {
            let offset = x * BPP;
            row[offset + R] = r;
            row[offset + G] = g;
            row[offset + B] = b;
        }
    }
}

#[inline]
fn mask_highlight_average_packed_row_scalar<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) {
    let len = width.min(mask.len()).min(row.len() / BPP);
    for (x, mask) in mask.iter().copied().enumerate().take(len) {
        if mask != 0 {
            let offset = x * BPP;
            row[offset + R] = ((u16::from(row[offset + R]) + u16::from(r)) / 2) as u8;
            row[offset + G] = ((u16::from(row[offset + G]) + u16::from(g)) / 2) as u8;
            row[offset + B] = ((u16::from(row[offset + B]) + u16::from(b)) / 2) as u8;
        }
    }
}

#[inline]
fn mask_highlight_additive_packed_row_scalar<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) {
    let len = width.min(mask.len()).min(row.len() / BPP);
    for (x, mask) in mask.iter().copied().enumerate().take(len) {
        if mask != 0 {
            let offset = x * BPP;
            row[offset + R] = row[offset + R].saturating_add(r);
            row[offset + G] = row[offset + G].saturating_add(g);
            row[offset + B] = row[offset + B].saturating_add(b);
        }
    }
}

#[inline]
fn mask_apply_rgba_replace_packed_row_scalar<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
    const A: usize,
>(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    color: Rgba8,
) {
    let len = width.min(mask.len()).min(row.len() / BPP);
    for (x, mask) in mask.iter().copied().enumerate().take(len) {
        if mask != 0 {
            let offset = x * BPP;
            row[offset + R] = color.r;
            row[offset + G] = color.g;
            row[offset + B] = color.b;
            if A < BPP {
                row[offset + A] = color.a;
            }
        }
    }
}

#[inline]
fn source_over_rgba_packed_row_scalar<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
    const A: usize,
>(
    width: usize,
    row: &mut [u8],
    color: Rgba8,
) {
    let len = width.min(row.len() / BPP);
    let alpha = u16::from(color.a);
    let inv = 255u16.saturating_sub(alpha);
    for x in 0..len {
        let offset = x * BPP;
        row[offset + R] =
            (((u16::from(color.r) * alpha) + (u16::from(row[offset + R]) * inv) + 127) / 255) as u8;
        row[offset + G] =
            (((u16::from(color.g) * alpha) + (u16::from(row[offset + G]) * inv) + 127) / 255) as u8;
        row[offset + B] =
            (((u16::from(color.b) * alpha) + (u16::from(row[offset + B]) * inv) + 127) / 255) as u8;
        if A < BPP {
            row[offset + A] = 255;
        }
    }
}

#[inline]
fn additive_rgba_packed_row_scalar<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
    const A: usize,
>(
    width: usize,
    row: &mut [u8],
    color: Rgba8,
) {
    let len = width.min(row.len() / BPP);
    let alpha = u16::from(color.a);
    let add_r = ((u16::from(color.r) * alpha + 127) / 255) as u8;
    let add_g = ((u16::from(color.g) * alpha + 127) / 255) as u8;
    let add_b = ((u16::from(color.b) * alpha + 127) / 255) as u8;
    for x in 0..len {
        let offset = x * BPP;
        row[offset + R] = row[offset + R].saturating_add(add_r);
        row[offset + G] = row[offset + G].saturating_add(add_g);
        row[offset + B] = row[offset + B].saturating_add(add_b);
        if A < BPP {
            row[offset + A] = 255;
        }
    }
}

#[inline]
fn mask_apply_rgba_source_over_packed_row_scalar<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
    const A: usize,
>(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    color: Rgba8,
) {
    if color.a == 255 {
        mask_apply_rgba_replace_packed_row_scalar::<BPP, R, G, B, A>(width, mask, row, color);
        return;
    }
    let len = width.min(mask.len()).min(row.len() / BPP);
    let alpha = u16::from(color.a);
    let inv = 255u16.saturating_sub(alpha);
    for (x, mask) in mask.iter().copied().enumerate().take(len) {
        if mask != 0 {
            let offset = x * BPP;
            row[offset + R] =
                (((u16::from(color.r) * alpha) + (u16::from(row[offset + R]) * inv) + 127) / 255)
                    as u8;
            row[offset + G] =
                (((u16::from(color.g) * alpha) + (u16::from(row[offset + G]) * inv) + 127) / 255)
                    as u8;
            row[offset + B] =
                (((u16::from(color.b) * alpha) + (u16::from(row[offset + B]) * inv) + 127) / 255)
                    as u8;
            if A < BPP {
                row[offset + A] = 255;
            }
        }
    }
}

#[inline]
fn mask_apply_rgba_additive_packed_row_scalar<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
    const A: usize,
>(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    color: Rgba8,
) {
    let len = width.min(mask.len()).min(row.len() / BPP);
    let alpha = u16::from(color.a);
    let add_r = ((u16::from(color.r) * alpha + 127) / 255) as u8;
    let add_g = ((u16::from(color.g) * alpha + 127) / 255) as u8;
    let add_b = ((u16::from(color.b) * alpha + 127) / 255) as u8;
    for (x, mask) in mask.iter().copied().enumerate().take(len) {
        if mask != 0 {
            let offset = x * BPP;
            row[offset + R] = row[offset + R].saturating_add(add_r);
            row[offset + G] = row[offset + G].saturating_add(add_g);
            row[offset + B] = row[offset + B].saturating_add(add_b);
            if A < BPP {
                row[offset + A] = 255;
            }
        }
    }
}

#[cfg_attr(all(feature = "neon", target_arch = "aarch64"), allow(dead_code))]
pub(super) fn first_nonzero_u8_scalar(values: &[u8]) -> Option<usize> {
    values.iter().position(|&value| value != 0)
}

#[cfg_attr(all(feature = "neon", target_arch = "aarch64"), allow(dead_code))]
pub(super) fn last_nonzero_u8_scalar(values: &[u8]) -> Option<usize> {
    values.iter().rposition(|&value| value != 0)
}

#[cfg_attr(all(feature = "neon", target_arch = "aarch64"), allow(dead_code))]
pub(super) fn slice_has_nonzero_u8_scalar(values: &[u8]) -> bool {
    let mut chunks = values.chunks_exact(size_of::<u64>());
    for chunk in &mut chunks {
        if u64::from_ne_bytes(chunk.try_into().unwrap()) != 0 {
            return true;
        }
    }
    chunks.remainder().iter().any(|&value| value != 0)
}

#[cfg_attr(all(feature = "neon", target_arch = "aarch64"), allow(dead_code))]
pub(super) fn slice_has_zero_u8_scalar(values: &[u8]) -> bool {
    const LO_BITS: u64 = 0x0101_0101_0101_0101;
    const HI_BITS: u64 = 0x8080_8080_8080_8080;

    let mut chunks = values.chunks_exact(size_of::<u64>());
    for chunk in &mut chunks {
        let word = u64::from_ne_bytes(chunk.try_into().unwrap());
        if ((word.wrapping_sub(LO_BITS)) & !word & HI_BITS) != 0 {
            return true;
        }
    }
    chunks.remainder().contains(&0)
}

#[inline(always)]
fn median_3x3_u8_clamp_pixel(row0: &[u8], row1: &[u8], row2: &[u8], x: usize, len: usize) -> u8 {
    median9_u8(
        neighborhood_3x3_u8_clamp(row0, row1, row2, x, len)
            .expect("median 3x3 clamp caller validates row width")
            .values,
    )
}

fn median9_u8(mut values: [u8; 9]) -> u8 {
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

#[inline(always)]
fn gradient_3x3_magnitude_u8_clamp_pixel(
    mode: Gradient3x3MagnitudeMode,
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    x: usize,
    len: usize,
) -> u8 {
    let n = neighborhood_3x3_u8_clamp(row0, row1, row2, x, len)
        .expect("gradient 3x3 clamp caller validates row width");
    let tl = i16::from(n.top_left());
    let tc = i16::from(n.top());
    let tr = i16::from(n.top_right());
    let ml = i16::from(n.middle_left());
    let mr = i16::from(n.middle_right());
    let bl = i16::from(n.bottom_left());
    let bc = i16::from(n.bottom());
    let br = i16::from(n.bottom_right());
    let (gx, gy, divisor) = match mode {
        Gradient3x3MagnitudeMode::Sobel => (
            (tr + 2 * mr + br) - (tl + 2 * ml + bl),
            (bl + 2 * bc + br) - (tl + 2 * tc + tr),
            4u16,
        ),
        Gradient3x3MagnitudeMode::Prewitt => (
            (tr + mr + br) - (tl + ml + bl),
            (bl + bc + br) - (tl + tc + tr),
            3u16,
        ),
        Gradient3x3MagnitudeMode::Scharr => (
            (3 * tr + 10 * mr + 3 * br) - (3 * tl + 10 * ml + 3 * bl),
            (3 * bl + 10 * bc + 3 * br) - (3 * tl + 10 * tc + 3 * tr),
            16u16,
        ),
    };
    ((gx.unsigned_abs() + gy.unsigned_abs()) / divisor).min(255) as u8
}

#[inline]
fn swap_rgb_bgr_packed_row_layout<const BPP: usize>(width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(src.len() / BPP).min(dst.len() / BPP);
    for (src, dst) in src
        .chunks_exact(BPP)
        .zip(dst.chunks_exact_mut(BPP))
        .take(len)
    {
        dst[0] = src[2];
        dst[1] = src[1];
        dst[2] = src[0];
        if BPP == 4 {
            dst[3] = src[3];
        }
    }
}

#[inline]
fn sum_abs_diff_native_row_scalar(prev: &[u8], current: &[u8]) -> u64 {
    prev.iter()
        .zip(current.iter())
        .map(|(prev, current)| u64::from(current.abs_diff(*prev)))
        .sum()
}

#[inline]
fn sum_abs_diff_luma_strided_row_scalar(
    stride: usize,
    len: usize,
    prev: &[u8],
    current: &[u8],
) -> u64 {
    let mut sum = 0u64;
    for x in 0..len {
        let offset = x * stride;
        sum += u64::from(current[offset].abs_diff(prev[offset]));
    }
    sum
}

#[inline]
fn sum_abs_diff_packed_luma_row_layout<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> u64 {
    let len = width.min(prev.len() / BPP).min(current.len() / BPP);
    let mut sum = 0u64;
    for (prev, current) in prev
        .chunks_exact(BPP)
        .zip(current.chunks_exact(BPP))
        .take(len)
    {
        let prev_luma = packed_luma_rgb(prev[R], prev[G], prev[B]);
        let current_luma = packed_luma_rgb(current[R], current[G], current[B]);
        sum += u64::from(current_luma.abs_diff(prev_luma));
    }
    sum
}

#[inline]
fn sum_abs_diff_packed_luma_pair_row_layout<
    const PREV_BPP: usize,
    const PREV_R: usize,
    const PREV_G: usize,
    const PREV_B: usize,
    const CURRENT_BPP: usize,
    const CURRENT_R: usize,
    const CURRENT_G: usize,
    const CURRENT_B: usize,
>(
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> u64 {
    let len = width
        .min(prev.len() / PREV_BPP)
        .min(current.len() / CURRENT_BPP);
    let mut sum = 0u64;
    for x in 0..len {
        let prev_base = x * PREV_BPP;
        let current_base = x * CURRENT_BPP;
        let prev_luma = packed_luma_rgb(
            prev[prev_base + PREV_R],
            prev[prev_base + PREV_G],
            prev[prev_base + PREV_B],
        );
        let current_luma = packed_luma_rgb(
            current[current_base + CURRENT_R],
            current[current_base + CURRENT_G],
            current[current_base + CURRENT_B],
        );
        sum += u64::from(current_luma.abs_diff(prev_luma));
    }
    sum
}

#[inline]
fn abs_diff_packed_luma_row_layout<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    width: usize,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(prev.len() / BPP)
        .min(current.len() / BPP);
    for (x, value) in dst.iter_mut().enumerate().take(len) {
        let base = x * BPP;
        let prev_luma = packed_luma_rgb(prev[base + R], prev[base + G], prev[base + B]);
        let current_luma = packed_luma_rgb(current[base + R], current[base + G], current[base + B]);
        *value = current_luma.abs_diff(prev_luma);
    }
}
