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
#[cfg(not(feature = "simd"))]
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

const fn highlight_active_word_table<const BPP: usize>() -> [[u64; 4]; 256] {
    let mut table = [[0u64; 4]; 256];
    let mut active_bits = 0usize;
    while active_bits < 256 {
        let mut pixel = 0usize;
        while pixel < 8 {
            if active_bits & (1usize << pixel) != 0 {
                let mut channel = 0usize;
                while channel < 3 {
                    let byte = pixel * BPP + channel;
                    table[active_bits][byte / 8] |= (u8::MAX as u64) << ((byte % 8) * 8);
                    channel += 1;
                }
            }
            pixel += 1;
        }
        active_bits += 1;
    }
    table
}

const HIGHLIGHT_ACTIVE_WORDS_3: [[u64; 4]; 256] = highlight_active_word_table::<3>();
const HIGHLIGHT_ACTIVE_WORDS_4: [[u64; 4]; 256] = highlight_active_word_table::<4>();

#[inline]
fn highlight_packed_color_words<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    r: u8,
    g: u8,
    b: u8,
) -> [u64; 4] {
    let mut colors = [0u8; 32];
    for pixel in 0..8 {
        let offset = pixel * BPP;
        colors[offset + R] = r;
        colors[offset + G] = g;
        colors[offset + B] = b;
    }
    [
        u64::from_le_bytes(colors[0..8].try_into().expect("highlight color word")),
        u64::from_le_bytes(colors[8..16].try_into().expect("highlight color word")),
        u64::from_le_bytes(colors[16..24].try_into().expect("highlight color word")),
        u64::from_le_bytes(colors[24..32].try_into().expect("highlight color word")),
    ]
}

#[inline(always)]
fn for_each_masked_packed_word<const BPP: usize, Apply>(
    mask: &[u8],
    row: &mut [u8],
    color_words: &[u64; 4],
    mut apply: Apply,
) where
    Apply: FnMut(u64, u64, u64) -> u64,
{
    let prefix = mask.len();
    debug_assert_eq!(prefix & 7, 0);
    debug_assert_eq!(row.len(), prefix * BPP);
    if prefix == 0 {
        return;
    }

    let (mask_blocks, mask_remainder) = mask.as_chunks::<8>();
    debug_assert!(mask_remainder.is_empty());
    if BPP == 3 {
        let (row_blocks, row_remainder) = row.as_chunks_mut::<24>();
        debug_assert!(row_remainder.is_empty());
        for_each_masked_packed_word3(mask_blocks, row_blocks, color_words, &mut apply);
    } else {
        debug_assert_eq!(BPP, 4);
        let (row_blocks, row_remainder) = row.as_chunks_mut::<32>();
        debug_assert!(row_remainder.is_empty());
        for_each_masked_packed_word4(mask_blocks, row_blocks, color_words, &mut apply);
    }
}

#[inline(always)]
fn for_each_masked_packed_word3<Apply>(
    mask_blocks: &[[u8; 8]],
    row_blocks: &mut [[u8; 24]],
    color_words: &[u64; 4],
    apply: &mut Apply,
) where
    Apply: FnMut(u64, u64, u64) -> u64,
{
    for (mask_block, row_block) in mask_blocks.iter().zip(row_blocks) {
        let active_index = highlight_active_index(u64::from_le_bytes(*mask_block));
        if active_index == 0 {
            continue;
        }
        let active_words = &HIGHLIGHT_ACTIVE_WORDS_3[usize::from(active_index)];
        let (words, remainder) = row_block.as_mut_slice().as_chunks_mut::<8>();
        debug_assert!(remainder.is_empty());
        let [word0, word1, word2] = words else {
            unreachable!("24-byte highlight block has exactly three words");
        };

        let value0 = u64::from_le_bytes(*word0);
        *word0 = apply(value0, color_words[0], active_words[0]).to_le_bytes();
        let value1 = u64::from_le_bytes(*word1);
        *word1 = apply(value1, color_words[1], active_words[1]).to_le_bytes();
        let value2 = u64::from_le_bytes(*word2);
        *word2 = apply(value2, color_words[2], active_words[2]).to_le_bytes();
    }
}

#[inline(always)]
fn for_each_masked_packed_replace_word3(
    mask_blocks: &[[u8; 8]],
    row_blocks: &mut [[u8; 24]],
    color_words: &[u64; 4],
) {
    const COMPRESS_HIGH_BITS: u64 = 0x0002_0408_1020_4081;

    macro_rules! apply_block {
        ($mask_block:expr, $row_block:expr) => {{
            let mask_block: &[u8; 8] = $mask_block;
            let row_block: &mut [u8; 24] = $row_block;
            let mask_word = u64::from_le_bytes(*mask_block);
            if mask_word == 0 {
                core::hint::cold_path();
            } else {
                let active_high_bits = nonzero_byte_high_bits_u64(mask_word);
                let active_index = (active_high_bits.wrapping_mul(COMPRESS_HIGH_BITS) >> 56) as u8;
                let active_words = &HIGHLIGHT_ACTIVE_WORDS_3[usize::from(active_index)];
                let (words, remainder) = row_block.as_mut_slice().as_chunks_mut::<8>();
                debug_assert!(remainder.is_empty());
                let [word0, word1, word2] = words else {
                    unreachable!("24-byte highlight block has exactly three words");
                };

                let value0 = u64::from_le_bytes(*word0);
                *word0 = (value0 ^ ((value0 ^ color_words[0]) & active_words[0])).to_le_bytes();
                let value1 = u64::from_le_bytes(*word1);
                *word1 = (value1 ^ ((value1 ^ color_words[1]) & active_words[1])).to_le_bytes();
                let value2 = u64::from_le_bytes(*word2);
                *word2 = (value2 ^ ((value2 ^ color_words[2]) & active_words[2])).to_le_bytes();
            }
        }};
    }

    let (mask_pairs, mask_tail) = mask_blocks.as_chunks::<2>();
    let (row_pairs, row_tail) = row_blocks.as_chunks_mut::<2>();
    for (mask_pair, row_pair) in mask_pairs.iter().zip(row_pairs) {
        apply_block!(&mask_pair[0], &mut row_pair[0]);
        apply_block!(&mask_pair[1], &mut row_pair[1]);
    }

    if let (Some(mask_block), Some(row_block)) = (mask_tail.first(), row_tail.first_mut()) {
        core::hint::cold_path();
        apply_block!(mask_block, row_block);
    }
}

#[inline(always)]
fn for_each_masked_packed_word4<Apply>(
    mask_blocks: &[[u8; 8]],
    row_blocks: &mut [[u8; 32]],
    color_words: &[u64; 4],
    apply: &mut Apply,
) where
    Apply: FnMut(u64, u64, u64) -> u64,
{
    for (mask_block, row_block) in mask_blocks.iter().zip(row_blocks) {
        let active_index = highlight_active_index(u64::from_le_bytes(*mask_block));
        if active_index == 0 {
            continue;
        }
        let active_words = &HIGHLIGHT_ACTIVE_WORDS_4[usize::from(active_index)];
        let (words, remainder) = row_block.as_mut_slice().as_chunks_mut::<8>();
        debug_assert!(remainder.is_empty());
        let [word0, word1, word2, word3] = words else {
            unreachable!("32-byte highlight block has exactly four words");
        };

        let value0 = u64::from_le_bytes(*word0);
        *word0 = apply(value0, color_words[0], active_words[0]).to_le_bytes();
        let value1 = u64::from_le_bytes(*word1);
        *word1 = apply(value1, color_words[1], active_words[1]).to_le_bytes();
        let value2 = u64::from_le_bytes(*word2);
        *word2 = apply(value2, color_words[2], active_words[2]).to_le_bytes();
        let value3 = u64::from_le_bytes(*word3);
        *word3 = apply(value3, color_words[3], active_words[3]).to_le_bytes();
    }
}

#[inline(always)]
fn highlight_active_index(mask_word: u64) -> u8 {
    const COMPRESS_HIGH_BITS: u64 = 0x0002_0408_1020_4081;

    if mask_word == 0 {
        0
    } else if mask_word == u64::MAX {
        u8::MAX
    } else {
        let active_high_bits = nonzero_byte_high_bits_u64(mask_word);
        (active_high_bits.wrapping_mul(COMPRESS_HIGH_BITS) >> 56) as u8
    }
}

#[inline(always)]
fn highlight_average_floor_u8x8(value: u64, color: u64) -> u64 {
    (value & color).wrapping_add(((value ^ color) >> 1) & 0x7f7f_7f7f_7f7f_7f7f)
}

#[inline(always)]
fn highlight_saturating_add_u8x8(value: u64, color: u64) -> u64 {
    const LOW_BITS: u64 = 0x7f7f_7f7f_7f7f_7f7f;
    const HIGH_BITS: u64 = 0x8080_8080_8080_8080;

    let low_sum = (value & LOW_BITS).wrapping_add(color & LOW_BITS);
    let overflow = (value & color & HIGH_BITS) | ((value ^ color) & low_sum & HIGH_BITS);
    let wrapped = low_sum ^ ((value ^ color) & HIGH_BITS);
    let saturation = (overflow >> 7).wrapping_mul(u64::from(u8::MAX));
    wrapped | saturation
}

#[cfg(test)]
mod highlight_packed_word_tests {
    use super::{
        HIGHLIGHT_ACTIVE_WORDS_3, HIGHLIGHT_ACTIVE_WORDS_4, highlight_average_floor_u8x8,
        highlight_saturating_add_u8x8, nonzero_byte_high_bits_u64,
    };

    #[test]
    fn highlight_nonzero_movemask_preserves_physical_lane_order() {
        const COMPRESS_HIGH_BITS: u64 = 0x0002_0408_1020_4081;
        const NONZERO_VALUES: [u8; 8] = [1, 2, 17, 127, 128, 200, 254, 255];

        for expected in 0u16..=u8::MAX as u16 {
            let bytes = core::array::from_fn(|lane| {
                if expected & (1 << lane) == 0 {
                    0
                } else {
                    NONZERO_VALUES[lane]
                }
            });
            let high_bits = nonzero_byte_high_bits_u64(u64::from_le_bytes(bytes));
            let actual = (high_bits.wrapping_mul(COMPRESS_HIGH_BITS) >> 56) as u8;
            assert_eq!(actual, expected as u8);
        }
    }

    #[test]
    fn highlight_word_arithmetic_matches_every_byte_pair() {
        for value in u8::MIN..=u8::MAX {
            for color in u8::MIN..=u8::MAX {
                let values = u64::from_le_bytes([value; 8]);
                let colors = u64::from_le_bytes([color; 8]);
                assert_eq!(
                    highlight_average_floor_u8x8(values, colors).to_le_bytes(),
                    [((u16::from(value) + u16::from(color)) / 2) as u8; 8]
                );
                assert_eq!(
                    highlight_saturating_add_u8x8(values, colors).to_le_bytes(),
                    [value.saturating_add(color); 8]
                );
            }
        }
    }

    #[test]
    fn highlight_active_word_tables_match_logical_byte_layouts() {
        for (bytes_per_pixel, table) in [
            (3usize, &HIGHLIGHT_ACTIVE_WORDS_3),
            (4usize, &HIGHLIGHT_ACTIVE_WORDS_4),
        ] {
            for active in 0usize..256 {
                let mut actual = [0u8; 32];
                for (word, bytes) in table[active].iter().zip(actual.chunks_exact_mut(8)) {
                    bytes.copy_from_slice(&word.to_le_bytes());
                }
                for pixel in 0..8 {
                    for channel in 0..bytes_per_pixel {
                        let expected = if active & (1usize << pixel) != 0 && channel < 3 {
                            u8::MAX
                        } else {
                            0
                        };
                        assert_eq!(
                            actual[pixel * bytes_per_pixel + channel],
                            expected,
                            "bpp={bytes_per_pixel}, active={active:#04x}, pixel={pixel}, channel={channel}"
                        );
                    }
                }
                assert!(
                    actual[8 * bytes_per_pixel..]
                        .iter()
                        .all(|value| *value == 0)
                );
            }
        }
    }
}

#[inline(always)]
fn for_each_masked_packed_tail<const BPP: usize, Apply>(
    mask: &[u8],
    row: &mut [u8],
    mut apply: Apply,
) where
    Apply: FnMut(&mut [u8; BPP]),
{
    debug_assert!(mask.len() < 8);
    debug_assert_eq!(row.len(), mask.len() * BPP);
    for (active, pixel) in mask.iter().copied().zip(row.chunks_exact_mut(BPP)) {
        if active != 0 {
            apply(
                pixel
                    .try_into()
                    .expect("highlight tail pixel has an exact channel count"),
            );
        }
    }
}

#[inline(always)]
fn split_masked_packed_row<'mask, 'row, const BPP: usize>(
    width: usize,
    mask: &'mask [u8],
    row: &'row mut [u8],
) -> (&'mask [u8], &'mask [u8], &'row mut [u8], &'row mut [u8]) {
    let len = width.min(mask.len()).min(row.len() / BPP);
    let tail_len = len & 7;
    let bulk_len = len - tail_len;
    let (mask_bulk, mask_tail) = mask[..len].split_at(bulk_len);
    let (row_bulk, row_tail) = row[..len * BPP].split_at_mut(bulk_len * BPP);
    (mask_bulk, mask_tail, row_bulk, row_tail)
}

type MaskHighlightScalarRowKernel = fn(&MaskHighlightPackedRowPlan, &[u8], &mut [u8]);
#[cfg(any(
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
    all(feature = "neon", target_arch = "aarch64")
))]
type MaskHighlightVectorRowKernel = unsafe fn(usize, &[u8], &mut [u8], u8, u8, u8);

#[derive(Clone, Copy)]
enum MaskHighlightPackedRowKernel {
    Scalar(MaskHighlightScalarRowKernel),
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    X86Ssse3(MaskHighlightVectorRowKernel),
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    Neon(MaskHighlightVectorRowKernel),
}

/// Prepared highlight state shared by every row of one packed frame.
///
/// This is an internal cross-crate row-kernel boundary. Construction expands
/// the packed color and selects the blend, layout, backend, and feature-safe
/// leaf once. [`Self::apply`] performs no feature probe or layout dispatch.
#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct MaskHighlightPackedRowPlan {
    width: usize,
    color_words: [u64; 4],
    r: u8,
    g: u8,
    b: u8,
    backend: eidos_core::CvBackendKind,
    kernel: MaskHighlightPackedRowKernel,
}

impl MaskHighlightPackedRowPlan {
    #[must_use]
    pub fn replace(channels: PackedChannels, width: usize, r: u8, g: u8, b: u8) -> Self {
        match channels {
            PackedChannels::Rgb => Self::replace_layout::<3, 0, 1, 2>(width, r, g, b),
            PackedChannels::Bgr => Self::replace_layout::<3, 2, 1, 0>(width, r, g, b),
            PackedChannels::Rgba => Self::replace_layout::<4, 0, 1, 2>(width, r, g, b),
            PackedChannels::Bgra => Self::replace_layout::<4, 2, 1, 0>(width, r, g, b),
        }
    }

    #[must_use]
    pub fn average(channels: PackedChannels, width: usize, r: u8, g: u8, b: u8) -> Self {
        match channels {
            PackedChannels::Rgb => Self::average_layout::<3, 0, 1, 2>(width, r, g, b),
            PackedChannels::Bgr => Self::average_layout::<3, 2, 1, 0>(width, r, g, b),
            PackedChannels::Rgba => Self::average_layout::<4, 0, 1, 2>(width, r, g, b),
            PackedChannels::Bgra => Self::average_layout::<4, 2, 1, 0>(width, r, g, b),
        }
    }

    #[must_use]
    pub fn additive(channels: PackedChannels, width: usize, r: u8, g: u8, b: u8) -> Self {
        match channels {
            PackedChannels::Rgb => Self::additive_layout::<3, 0, 1, 2>(width, r, g, b),
            PackedChannels::Bgr => Self::additive_layout::<3, 2, 1, 0>(width, r, g, b),
            PackedChannels::Rgba => Self::additive_layout::<4, 0, 1, 2>(width, r, g, b),
            PackedChannels::Bgra => Self::additive_layout::<4, 2, 1, 0>(width, r, g, b),
        }
    }

    fn replace_layout<const BPP: usize, const R: usize, const G: usize, const B: usize>(
        width: usize,
        r: u8,
        g: u8,
        b: u8,
    ) -> Self {
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        if BPP == 4
            && width >= 4
            && eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Ssse3)
        {
            return Self::new_layout::<BPP, R, G, B>(
                width,
                r,
                g,
                b,
                eidos_core::CvBackendKind::X86Ssse3,
                MaskHighlightPackedRowKernel::X86Ssse3(
                    x86::mask_highlight_replace_bpp4_ssse3::<R, G, B>,
                ),
            );
        }
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        if BPP == 4
            && width >= 16
            && eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon)
        {
            return Self::new_layout::<BPP, R, G, B>(
                width,
                r,
                g,
                b,
                eidos_core::CvBackendKind::Neon,
                MaskHighlightPackedRowKernel::Neon(
                    neon::mask_highlight_replace_bpp4_neon::<R, G, B>,
                ),
            );
        }
        Self::new_layout::<BPP, R, G, B>(
            width,
            r,
            g,
            b,
            eidos_core::CvBackendKind::ScalarSpecialized,
            MaskHighlightPackedRowKernel::Scalar(
                mask_highlight_replace_packed_row_scalar_planned::<BPP, R, G, B>,
            ),
        )
    }

    fn average_layout<const BPP: usize, const R: usize, const G: usize, const B: usize>(
        width: usize,
        r: u8,
        g: u8,
        b: u8,
    ) -> Self {
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        if BPP == 4
            && width >= 4
            && eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Ssse3)
        {
            return Self::new_layout::<BPP, R, G, B>(
                width,
                r,
                g,
                b,
                eidos_core::CvBackendKind::X86Ssse3,
                MaskHighlightPackedRowKernel::X86Ssse3(
                    x86::mask_highlight_average_bpp4_ssse3::<R, G, B>,
                ),
            );
        }
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        if BPP == 4
            && width >= 16
            && eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon)
        {
            return Self::new_layout::<BPP, R, G, B>(
                width,
                r,
                g,
                b,
                eidos_core::CvBackendKind::Neon,
                MaskHighlightPackedRowKernel::Neon(
                    neon::mask_highlight_average_bpp4_neon::<R, G, B>,
                ),
            );
        }
        Self::new_layout::<BPP, R, G, B>(
            width,
            r,
            g,
            b,
            eidos_core::CvBackendKind::ScalarSpecialized,
            MaskHighlightPackedRowKernel::Scalar(
                mask_highlight_average_packed_row_scalar_planned::<BPP, R, G, B>,
            ),
        )
    }

    fn additive_layout<const BPP: usize, const R: usize, const G: usize, const B: usize>(
        width: usize,
        r: u8,
        g: u8,
        b: u8,
    ) -> Self {
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        if BPP == 4
            && width >= 4
            && eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Ssse3)
        {
            return Self::new_layout::<BPP, R, G, B>(
                width,
                r,
                g,
                b,
                eidos_core::CvBackendKind::X86Ssse3,
                MaskHighlightPackedRowKernel::X86Ssse3(
                    x86::mask_highlight_additive_bpp4_ssse3::<R, G, B>,
                ),
            );
        }
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        if BPP == 4
            && width >= 16
            && eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon)
        {
            return Self::new_layout::<BPP, R, G, B>(
                width,
                r,
                g,
                b,
                eidos_core::CvBackendKind::Neon,
                MaskHighlightPackedRowKernel::Neon(
                    neon::mask_highlight_additive_bpp4_neon::<R, G, B>,
                ),
            );
        }
        Self::new_layout::<BPP, R, G, B>(
            width,
            r,
            g,
            b,
            eidos_core::CvBackendKind::ScalarSpecialized,
            MaskHighlightPackedRowKernel::Scalar(
                mask_highlight_additive_packed_row_scalar_planned::<BPP, R, G, B>,
            ),
        )
    }

    fn new_layout<const BPP: usize, const R: usize, const G: usize, const B: usize>(
        width: usize,
        r: u8,
        g: u8,
        b: u8,
        backend: eidos_core::CvBackendKind,
        kernel: MaskHighlightPackedRowKernel,
    ) -> Self {
        Self {
            width,
            color_words: highlight_packed_color_words::<BPP, R, G, B>(r, g, b),
            r,
            g,
            b,
            backend,
            kernel,
        }
    }

    #[must_use]
    pub const fn backend(self) -> eidos_core::CvBackendKind {
        self.backend
    }

    #[inline(always)]
    #[allow(unsafe_code)]
    pub fn apply(&self, mask: &[u8], row: &mut [u8]) {
        match self.kernel {
            MaskHighlightPackedRowKernel::Scalar(kernel) => kernel(self, mask, row),
            #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
            MaskHighlightPackedRowKernel::X86Ssse3(kernel) => {
                // The only constructor for this variant checks SSSE3 once.
                unsafe { kernel(self.width, mask, row, self.r, self.g, self.b) };
            }
            #[cfg(all(feature = "neon", target_arch = "aarch64"))]
            MaskHighlightPackedRowKernel::Neon(kernel) => {
                // The only constructor for this variant checks NEON once.
                unsafe { kernel(self.width, mask, row, self.r, self.g, self.b) };
            }
        }
    }
}

#[inline(always)]
fn mask_highlight_replace_packed_row_scalar_planned<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    plan: &MaskHighlightPackedRowPlan,
    mask: &[u8],
    row: &mut [u8],
) {
    mask_highlight_replace_packed_row_scalar_prepared::<BPP, R, G, B>(
        plan.width,
        mask,
        row,
        &plan.color_words,
        plan.r,
        plan.g,
        plan.b,
    );
}

#[inline(always)]
fn mask_highlight_average_packed_row_scalar_planned<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    plan: &MaskHighlightPackedRowPlan,
    mask: &[u8],
    row: &mut [u8],
) {
    mask_highlight_average_packed_row_scalar_prepared::<BPP, R, G, B>(
        plan.width,
        mask,
        row,
        &plan.color_words,
        plan.r,
        plan.g,
        plan.b,
    );
}

#[inline(always)]
fn mask_highlight_additive_packed_row_scalar_planned<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    plan: &MaskHighlightPackedRowPlan,
    mask: &[u8],
    row: &mut [u8],
) {
    mask_highlight_additive_packed_row_scalar_prepared::<BPP, R, G, B>(
        plan.width,
        mask,
        row,
        &plan.color_words,
        plan.r,
        plan.g,
        plan.b,
    );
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
    let color_words = highlight_packed_color_words::<BPP, R, G, B>(r, g, b);
    mask_highlight_replace_packed_row_scalar_prepared::<BPP, R, G, B>(
        width,
        mask,
        row,
        &color_words,
        r,
        g,
        b,
    );
}

#[inline(always)]
fn mask_highlight_replace_packed_row_scalar_prepared<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    color_words: &[u64; 4],
    r: u8,
    g: u8,
    b: u8,
) {
    let (mask_bulk, mask_tail, row_bulk, row_tail) =
        split_masked_packed_row::<BPP>(width, mask, row);
    if BPP == 3 {
        let (mask_blocks, mask_remainder) = mask_bulk.as_chunks::<8>();
        debug_assert!(mask_remainder.is_empty());
        let (row_blocks, row_remainder) = row_bulk.as_chunks_mut::<24>();
        debug_assert!(row_remainder.is_empty());
        for_each_masked_packed_replace_word3(mask_blocks, row_blocks, color_words);
    } else {
        for_each_masked_packed_word::<BPP, _>(
            mask_bulk,
            row_bulk,
            color_words,
            |value, color, active| value ^ ((value ^ color) & active),
        );
    }
    for_each_masked_packed_tail::<BPP, _>(mask_tail, row_tail, |pixel| {
        pixel[R] = r;
        pixel[G] = g;
        pixel[B] = b;
    });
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
    let color_words = highlight_packed_color_words::<BPP, R, G, B>(r, g, b);
    mask_highlight_average_packed_row_scalar_prepared::<BPP, R, G, B>(
        width,
        mask,
        row,
        &color_words,
        r,
        g,
        b,
    );
}

#[inline(always)]
fn mask_highlight_average_packed_row_scalar_prepared<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    color_words: &[u64; 4],
    r: u8,
    g: u8,
    b: u8,
) {
    let (mask_bulk, mask_tail, row_bulk, row_tail) =
        split_masked_packed_row::<BPP>(width, mask, row);
    for_each_masked_packed_word::<BPP, _>(
        mask_bulk,
        row_bulk,
        color_words,
        |value, color, active| {
            let average = highlight_average_floor_u8x8(value, color);
            value ^ ((value ^ average) & active)
        },
    );
    for_each_masked_packed_tail::<BPP, _>(mask_tail, row_tail, |pixel| {
        pixel[R] = ((u16::from(pixel[R]) + u16::from(r)) / 2) as u8;
        pixel[G] = ((u16::from(pixel[G]) + u16::from(g)) / 2) as u8;
        pixel[B] = ((u16::from(pixel[B]) + u16::from(b)) / 2) as u8;
    });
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
    let color_words = highlight_packed_color_words::<BPP, R, G, B>(r, g, b);
    mask_highlight_additive_packed_row_scalar_prepared::<BPP, R, G, B>(
        width,
        mask,
        row,
        &color_words,
        r,
        g,
        b,
    );
}

#[inline(always)]
fn mask_highlight_additive_packed_row_scalar_prepared<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    color_words: &[u64; 4],
    r: u8,
    g: u8,
    b: u8,
) {
    let (mask_bulk, mask_tail, row_bulk, row_tail) =
        split_masked_packed_row::<BPP>(width, mask, row);
    for_each_masked_packed_word::<BPP, _>(
        mask_bulk,
        row_bulk,
        color_words,
        |value, color, active| highlight_saturating_add_u8x8(value, color & active),
    );
    for_each_masked_packed_tail::<BPP, _>(mask_tail, row_tail, |pixel| {
        pixel[R] = pixel[R].saturating_add(r);
        pixel[G] = pixel[G].saturating_add(g);
        pixel[B] = pixel[B].saturating_add(b);
    });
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
        ($a:expr, $b:expr) => {{
            let a = values[$a];
            let b = values[$b];
            values[$a] = a.min(b);
            values[$b] = a.max(b);
        }};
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
    if BPP == 4 {
        let bytes = len * 4;
        let src = &src[..bytes];
        let dst = &mut dst[..bytes];
        let mut offset = 0usize;
        // Two four-byte pixels are independent lanes in one scalar word.
        while offset + 8 <= bytes {
            let word = u64::from_le_bytes(
                src[offset..offset + 8]
                    .try_into()
                    .expect("two packed four-byte pixels"),
            );
            dst[offset..offset + 8].copy_from_slice(&swap_rb_rgba_pair(word).to_le_bytes());
            offset += 8;
        }
        if offset < bytes {
            dst[offset] = src[offset + 2];
            dst[offset + 1] = src[offset + 1];
            dst[offset + 2] = src[offset];
            dst[offset + 3] = src[offset + 3];
        }
        return;
    }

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

#[inline(always)]
fn swap_rb_rgba_pair(word: u64) -> u64 {
    const RED: u64 = 0x0000_00ff_0000_00ff;
    const GREEN_ALPHA: u64 = 0xff00_ff00_ff00_ff00;
    const BLUE: u64 = 0x00ff_0000_00ff_0000;
    ((word & RED) << 16) | (word & GREEN_ALPHA) | ((word & BLUE) >> 16)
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
