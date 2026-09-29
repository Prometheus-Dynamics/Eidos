use super::*;
use eidos_core::CvBackendKind;
use eidos_frame::swap_rgb_bgr_packed_row_with_backend;
use eidos_frame::vector::{Lane1, U8x};

#[derive(Clone, Copy, Debug)]
pub(crate) struct PackedChannelOrderPlan {
    kind: PackedChannelOrderKind,
}

impl PackedChannelOrderPlan {
    pub(crate) fn new(src_channels: PackedChannels, dst_channels: PackedChannels) -> Self {
        let kind = match (src_channels, dst_channels) {
            (PackedChannels::Rgb, PackedChannels::Rgb)
            | (PackedChannels::Bgr, PackedChannels::Bgr) => PackedChannelOrderKind::Copy3,
            (PackedChannels::Rgba, PackedChannels::Rgba)
            | (PackedChannels::Bgra, PackedChannels::Bgra) => PackedChannelOrderKind::Copy4,
            (PackedChannels::Rgb, PackedChannels::Bgr)
            | (PackedChannels::Bgr, PackedChannels::Rgb) => PackedChannelOrderKind::Swap3,
            (PackedChannels::Rgba, PackedChannels::Bgra)
            | (PackedChannels::Bgra, PackedChannels::Rgba) => PackedChannelOrderKind::Swap4,
            (PackedChannels::Rgb, PackedChannels::Rgba)
            | (PackedChannels::Bgr, PackedChannels::Bgra) => PackedChannelOrderKind::AddAlpha,
            (PackedChannels::Rgb, PackedChannels::Bgra)
            | (PackedChannels::Bgr, PackedChannels::Rgba) => PackedChannelOrderKind::SwapAddAlpha,
            (PackedChannels::Rgba, PackedChannels::Rgb)
            | (PackedChannels::Bgra, PackedChannels::Bgr) => PackedChannelOrderKind::DropAlpha,
            (PackedChannels::Rgba, PackedChannels::Bgr)
            | (PackedChannels::Bgra, PackedChannels::Rgb) => PackedChannelOrderKind::SwapDropAlpha,
        };
        Self { kind }
    }

    pub(crate) const fn is_copy(self) -> bool {
        matches!(
            self.kind,
            PackedChannelOrderKind::Copy3 | PackedChannelOrderKind::Copy4
        )
    }

    /// Converts one row and returns the backend that wrote it.
    #[inline]
    pub(crate) fn apply_row(self, width: usize, src: &[u8], dst: &mut [u8]) -> CvBackendKind {
        match self.kind {
            PackedChannelOrderKind::Copy3 => {
                copy_packed_row::<3>(width, src, dst);
                CvBackendKind::ScalarSpecialized
            }
            PackedChannelOrderKind::Copy4 => {
                copy_packed_row::<4>(width, src, dst);
                CvBackendKind::ScalarSpecialized
            }
            // A within-pixel four-byte swap needs no channel split; its
            // single-shuffle SSSE3/NEON kernel is the fastest form.
            PackedChannelOrderKind::Swap4 => {
                swap_rgb_bgr_packed_row_with_backend(PackedChannels::Rgba, width, src, dst)
            }
            kind => {
                let (src_bpp, dst_bpp) = kind.bytes_per_pixel();
                let pixels = width.min(src.len() / src_bpp).min(dst.len() / dst_bpp);
                if !super::packed_lanes(WIDE_REORDER) {
                    scalar_reorder_row(kind, pixels, src, dst);
                    return CvBackendKind::ScalarSpecialized;
                }
                eidos_frame::vector::dispatch(ReorderRow {
                    kind,
                    pixels,
                    src,
                    dst,
                })
                .1
            }
        }
    }
}

/// One row of a channel reorder, run on whichever vector backend dispatch
/// selects.
struct ReorderRow<'a> {
    kind: PackedChannelOrderKind,
    pixels: usize,
    src: &'a [u8],
    dst: &'a mut [u8],
}

impl eidos_frame::vector::U8Kernel for ReorderRow<'_> {
    type Output = ();

    #[inline(always)]
    fn run<V: U8x>(self) {
        let (src_bpp, dst_bpp) = self.kind.bytes_per_pixel();
        let full = self.pixels / V::LANES * V::LANES;
        for start in (0..full).step_by(V::LANES) {
            reorder_block::<V>(
                self.kind,
                &self.src[start * src_bpp..],
                &mut self.dst[start * dst_bpp..],
            );
        }
        for pixel in full..self.pixels {
            reorder_block::<Lane1>(
                self.kind,
                &self.src[pixel * src_bpp..],
                &mut self.dst[pixel * dst_bpp..],
            );
        }
    }
}

/// Reorders a row with scalar word code, where the lanes lose.
fn scalar_reorder_row(kind: PackedChannelOrderKind, pixels: usize, src: &[u8], dst: &mut [u8]) {
    match kind {
        PackedChannelOrderKind::Swap3 => swap_rgb_bgr_row_3(pixels, src, dst),
        PackedChannelOrderKind::AddAlpha => convert_3_to_4::<false>(pixels, src, dst),
        PackedChannelOrderKind::SwapAddAlpha => convert_3_to_4::<true>(pixels, src, dst),
        PackedChannelOrderKind::DropAlpha => convert_4_to_3::<false>(pixels, src, dst),
        PackedChannelOrderKind::SwapDropAlpha => convert_4_to_3::<true>(pixels, src, dst),
        PackedChannelOrderKind::Copy3
        | PackedChannelOrderKind::Copy4
        | PackedChannelOrderKind::Swap4 => {
            unreachable!("copies and four-byte swaps have their own kernels")
        }
    }
}

/// Reorders `V::LANES` pixels: split into channels, permute, merge.
#[inline(always)]
fn reorder_block<V: U8x>(kind: PackedChannelOrderKind, src: &[u8], dst: &mut [u8]) {
    let opaque = V::splat(u8::MAX);
    match kind {
        PackedChannelOrderKind::Swap3 => {
            let [r, g, b] = V::load3(src);
            V::store3([b, g, r], dst);
        }
        PackedChannelOrderKind::AddAlpha => {
            let [r, g, b] = V::load3(src);
            V::store4([r, g, b, opaque], dst);
        }
        PackedChannelOrderKind::SwapAddAlpha => {
            let [r, g, b] = V::load3(src);
            V::store4([b, g, r, opaque], dst);
        }
        PackedChannelOrderKind::DropAlpha => {
            let [r, g, b, _] = V::load4(src);
            V::store3([r, g, b], dst);
        }
        PackedChannelOrderKind::SwapDropAlpha => {
            let [r, g, b, _] = V::load4(src);
            V::store3([b, g, r], dst);
        }
        PackedChannelOrderKind::Copy3
        | PackedChannelOrderKind::Copy4
        | PackedChannelOrderKind::Swap4 => {
            unreachable!("copies and four-byte swaps have their own kernels")
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PackedChannelOrderKind {
    Copy3,
    Copy4,
    Swap3,
    Swap4,
    AddAlpha,
    SwapAddAlpha,
    DropAlpha,
    SwapDropAlpha,
}

/// `wide` keeps the word rows for every reorder: on 1080p rows the lanes
/// measured 0.8x (three-byte swaps), 0.9-1.0x (adding alpha) and 0.7x
/// (dropping alpha) of them on x86-64, and 0.86x, 0.77-0.93x and 0.4-0.7x
/// on the CM5.
const WIDE_REORDER: bool = false;

impl PackedChannelOrderKind {
    /// Source and destination bytes per pixel.
    const fn bytes_per_pixel(self) -> (usize, usize) {
        match self {
            Self::Copy3 | Self::Swap3 => (3, 3),
            Self::Copy4 | Self::Swap4 => (4, 4),
            Self::AddAlpha | Self::SwapAddAlpha => (3, 4),
            Self::DropAlpha | Self::SwapDropAlpha => (4, 3),
        }
    }
}

#[inline]
fn copy_packed_row<const BPP: usize>(width: usize, src: &[u8], dst: &mut [u8]) {
    let pixels = width.min(src.len() / BPP).min(dst.len() / BPP);
    let bytes = pixels * BPP;
    dst[..bytes].copy_from_slice(&src[..bytes]);
}

#[inline]
fn swap_rgb_bgr_row_3(width: usize, src: &[u8], dst: &mut [u8]) {
    let pixels = width.min(src.len() / 3).min(dst.len() / 3);
    let bytes = pixels * 3;
    let src = &src[..bytes];
    let dst = &mut dst[..bytes];
    let mut offset = 0usize;

    // Two RGB pixels fit in the low six bytes of one scalar word. Stores
    // overlap the next pair by two bytes; the following store or scalar tail
    // immediately overwrites them. Exact slices above prove all pointer
    // accesses are in bounds, and channel_swap_frame rejects aliasing.
    // Four independent pair transforms give the compiler enough work to hide
    // load and bit-permutation latency.
    while offset + 26 <= bytes {
        for pair_offset in [0usize, 6, 12, 18] {
            let at = offset + pair_offset;
            let word = read_u64_at(src, at);
            write_u64_at(dst, at, swap_rgb24_pair(word));
        }
        offset += 24;
    }

    while offset + 8 <= bytes {
        let word = read_u64_at(src, offset);
        write_u64_at(dst, offset, swap_rgb24_pair(word));
        offset += 6;
    }

    for (src_pixel, dst_pixel) in src[offset..bytes]
        .chunks_exact(3)
        .zip(dst[offset..bytes].chunks_exact_mut(3))
    {
        dst_pixel[0] = src_pixel[2];
        dst_pixel[1] = src_pixel[1];
        dst_pixel[2] = src_pixel[0];
    }
}

#[inline]
fn convert_3_to_4<const SWAP_RED_BLUE: bool>(width: usize, src: &[u8], dst: &mut [u8]) {
    let pixels = width.min(src.len() / 3).min(dst.len() / 4);
    let src_bytes = pixels * 3;
    let dst_bytes = pixels * 4;
    let src = &src[..src_bytes];
    let dst = &mut dst[..dst_bytes];
    let mut src_offset = 0usize;
    let mut dst_offset = 0usize;

    // Reading eight bytes for a six-byte pair lets the common interior use
    // one load and one store. Exact slices prove pointer accesses are in
    // bounds; the final one or two pixels remain scalar.
    while src_offset + 26 <= src_bytes {
        for pair in 0..4 {
            let src_at = src_offset + pair * 6;
            let dst_at = dst_offset + pair * 8;
            let word = read_u64_at(src, src_at);
            let output = if SWAP_RED_BLUE {
                swap_add_opaque_alpha_pair(word)
            } else {
                add_opaque_alpha_pair(word)
            };
            write_u64_at(dst, dst_at, output);
        }
        src_offset += 24;
        dst_offset += 32;
    }
    while src_offset + 8 <= src_bytes {
        let word = read_u64_at(src, src_offset);
        let output = if SWAP_RED_BLUE {
            swap_add_opaque_alpha_pair(word)
        } else {
            add_opaque_alpha_pair(word)
        };
        write_u64_at(dst, dst_offset, output);
        src_offset += 6;
        dst_offset += 8;
    }

    while src_offset < src_bytes {
        let src_pixel = &src[src_offset..src_offset + 3];
        let dst_pixel = &mut dst[dst_offset..dst_offset + 4];
        if SWAP_RED_BLUE {
            dst_pixel[..3].copy_from_slice(&[src_pixel[2], src_pixel[1], src_pixel[0]]);
        } else {
            dst_pixel[..3].copy_from_slice(src_pixel);
        }
        dst_pixel[3] = 255;
        src_offset += 3;
        dst_offset += 4;
    }
}

#[inline]
fn convert_4_to_3<const SWAP_RED_BLUE: bool>(width: usize, src: &[u8], dst: &mut [u8]) {
    let pixels = width.min(src.len() / 4).min(dst.len() / 3);
    let src = &src[..pixels * 4];
    let dst = &mut dst[..pixels * 3];
    let mut index = 0usize;

    // The fourth byte overlaps the following pixel and is overwritten by the
    // next word or scalar tail. Keeping one pixel per store avoids the severe
    // store-forwarding penalty of packing two 24-bit outputs into u64 stores.
    while index + 1 < pixels {
        let src_offset = index * 4;
        let output = drop_alpha_pixel::<SWAP_RED_BLUE>(read_u32_at(src, src_offset));
        let dst_offset = index * 3;
        dst[dst_offset..dst_offset + 4].copy_from_slice(&output.to_le_bytes());
        index += 1;
    }

    if index < pixels {
        let src_offset = index * 4;
        let dst_offset = index * 3;
        let src_pixel = &src[src_offset..src_offset + 4];
        let dst_pixel = &mut dst[dst_offset..dst_offset + 3];
        if SWAP_RED_BLUE {
            dst_pixel.copy_from_slice(&[src_pixel[2], src_pixel[1], src_pixel[0]]);
        } else {
            dst_pixel.copy_from_slice(&src_pixel[..3]);
        }
    }
}

#[inline(always)]
fn drop_alpha_pixel<const SWAP_RED_BLUE: bool>(word: u32) -> u32 {
    if SWAP_RED_BLUE {
        ((word & 0x0000_00ff) << 16) | (word & 0x0000_ff00) | ((word & 0x00ff_0000) >> 16)
    } else {
        word & 0x00ff_ffff
    }
}

#[inline(always)]
#[allow(unsafe_code)]
fn read_u32_at(bytes: &[u8], offset: usize) -> u32 {
    debug_assert!(
        offset
            .checked_add(core::mem::size_of::<u32>())
            .is_some_and(|end| end <= bytes.len())
    );
    // Each caller clips the row to an exact pixel extent and proves the
    // fixed-width word lies inside it before entering the hot loop.
    unsafe { u32::from_le(bytes.as_ptr().add(offset).cast::<u32>().read_unaligned()) }
}

#[inline(always)]
#[allow(unsafe_code)]
fn read_u64_at(bytes: &[u8], offset: usize) -> u64 {
    debug_assert!(
        offset
            .checked_add(core::mem::size_of::<u64>())
            .is_some_and(|end| end <= bytes.len())
    );
    // Each caller clips the row to an exact pixel extent and proves the
    // fixed-width word lies inside it before entering the hot loop.
    unsafe { u64::from_le(bytes.as_ptr().add(offset).cast::<u64>().read_unaligned()) }
}

#[inline(always)]
#[allow(unsafe_code)]
fn write_u64_at(bytes: &mut [u8], offset: usize, word: u64) {
    debug_assert!(
        offset
            .checked_add(core::mem::size_of::<u64>())
            .is_some_and(|end| end <= bytes.len())
    );
    // The same clipped-row proof covers the deliberately overlapping packed
    // stores; a following store or the scalar tail rewrites the overlap.
    unsafe {
        bytes
            .as_mut_ptr()
            .add(offset)
            .cast::<u64>()
            .write_unaligned(word.to_le());
    }
}

#[inline(always)]
fn swap_rgb24_pair(word: u64) -> u64 {
    let reversed = word.swap_bytes();
    (reversed >> 40) | ((reversed & 0x0000_00ff_ffff_0000) << 8)
}

#[inline(always)]
fn add_opaque_alpha_pair(word: u64) -> u64 {
    const RGB24: u64 = 0x00ff_ffff;
    const OPAQUE_ALPHA: u64 = 0xff00_0000_ff00_0000;
    (word & RGB24) | ((word & (RGB24 << 24)) << 8) | OPAQUE_ALPHA
}

#[inline(always)]
fn swap_add_opaque_alpha_pair(word: u64) -> u64 {
    add_opaque_alpha_pair(swap_rgb24_pair(word))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PackedConversionMode {
    SameLayout,
    AlphaChange,
    RgbBgrSwap,
    MixedLayout,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct PackedColorConversionPlan {
    pub(crate) src_bpp: usize,
    pub(crate) dst_bpp: usize,
    pub(crate) src_offsets: RgbaOffsets,
    pub(crate) dst_offsets: RgbaOffsets,
    pub(crate) mode: PackedConversionMode,
}

impl PackedColorConversionPlan {
    pub(crate) fn new(src_channels: PackedChannels, dst_channels: PackedChannels) -> Self {
        let mode = if src_channels == dst_channels {
            PackedConversionMode::SameLayout
        } else if matches!(
            (src_channels, dst_channels),
            (PackedChannels::Rgb, PackedChannels::Rgba)
                | (PackedChannels::Rgba, PackedChannels::Rgb)
                | (PackedChannels::Bgr, PackedChannels::Bgra)
                | (PackedChannels::Bgra, PackedChannels::Bgr)
        ) {
            PackedConversionMode::AlphaChange
        } else if matches!(
            (src_channels, dst_channels),
            (PackedChannels::Rgb, PackedChannels::Bgr)
                | (PackedChannels::Bgr, PackedChannels::Rgb)
                | (PackedChannels::Rgba, PackedChannels::Bgra)
                | (PackedChannels::Bgra, PackedChannels::Rgba)
        ) {
            PackedConversionMode::RgbBgrSwap
        } else {
            PackedConversionMode::MixedLayout
        };
        Self {
            src_bpp: src_channels.bytes_per_pixel(),
            dst_bpp: dst_channels.bytes_per_pixel(),
            src_offsets: rgba_offsets(src_channels),
            dst_offsets: rgba_offsets(dst_channels),
            mode,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct RgbaOffsets {
    pub(crate) r: usize,
    pub(crate) g: usize,
    pub(crate) b: usize,
    pub(crate) a: Option<usize>,
}

pub(crate) fn rgba_offsets(channels: PackedChannels) -> RgbaOffsets {
    match channels {
        PackedChannels::Rgb => RgbaOffsets {
            r: 0,
            g: 1,
            b: 2,
            a: None,
        },
        PackedChannels::Bgr => RgbaOffsets {
            r: 2,
            g: 1,
            b: 0,
            a: None,
        },
        PackedChannels::Rgba => RgbaOffsets {
            r: 0,
            g: 1,
            b: 2,
            a: Some(3),
        },
        PackedChannels::Bgra => RgbaOffsets {
            r: 2,
            g: 1,
            b: 0,
            a: Some(3),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lanes against the scalar word rows on 1080p rows for each reorder,
    /// interleaved; minimums are printed. `-- --ignored --nocapture`.
    #[test]
    #[ignore = "timing"]
    #[allow(clippy::print_stdout, reason = "the timing report")]
    fn time_reorder_lanes_against_the_word_rows() {
        use PackedChannelOrderKind::*;
        let pixels = 1920;
        let src: Vec<u8> = (0..pixels * 4).map(|i| (i * 7 + 3) as u8).collect();
        let mut dst = vec![0u8; pixels * 4];
        for kind in [Swap3, AddAlpha, SwapAddAlpha, DropAlpha, SwapDropAlpha] {
            let mut best = [u128::MAX; 2];
            for _ in 0..300 {
                for (route, best) in best.iter_mut().enumerate() {
                    let start = std::time::Instant::now();
                    for _ in 0..16 {
                        let (src, dst) =
                            (std::hint::black_box(&src), std::hint::black_box(&mut dst));
                        if route == 0 {
                            scalar_reorder_row(kind, pixels, src, dst);
                        } else {
                            eidos_frame::vector::dispatch(ReorderRow {
                                kind,
                                pixels,
                                src,
                                dst,
                            });
                        }
                        std::hint::black_box(&dst[..]);
                    }
                    *best = (*best).min(start.elapsed().as_nanos() / 16);
                }
            }
            println!("{kind:?} ns/row: word {} lanes {}", best[0], best[1]);
        }
    }

    #[test]
    fn channel_order_plan_specializes_every_physical_layout_pair() {
        use PackedChannelOrderKind::*;

        let cases = [
            (PackedChannels::Rgb, PackedChannels::Rgb, Copy3),
            (PackedChannels::Rgb, PackedChannels::Bgr, Swap3),
            (PackedChannels::Rgb, PackedChannels::Rgba, AddAlpha),
            (PackedChannels::Rgb, PackedChannels::Bgra, SwapAddAlpha),
            (PackedChannels::Bgr, PackedChannels::Rgb, Swap3),
            (PackedChannels::Bgr, PackedChannels::Bgr, Copy3),
            (PackedChannels::Bgr, PackedChannels::Rgba, SwapAddAlpha),
            (PackedChannels::Bgr, PackedChannels::Bgra, AddAlpha),
            (PackedChannels::Rgba, PackedChannels::Rgb, DropAlpha),
            (PackedChannels::Rgba, PackedChannels::Bgr, SwapDropAlpha),
            (PackedChannels::Rgba, PackedChannels::Rgba, Copy4),
            (PackedChannels::Rgba, PackedChannels::Bgra, Swap4),
            (PackedChannels::Bgra, PackedChannels::Rgb, SwapDropAlpha),
            (PackedChannels::Bgra, PackedChannels::Bgr, DropAlpha),
            (PackedChannels::Bgra, PackedChannels::Rgba, Swap4),
            (PackedChannels::Bgra, PackedChannels::Bgra, Copy4),
        ];

        for (src, dst, expected) in cases {
            assert_eq!(PackedChannelOrderPlan::new(src, dst).kind, expected);
        }
    }

    #[test]
    fn scalar_pair_word_transforms_match_byte_layout_oracles() {
        for seed in 0u32..4096 {
            let bytes: [u8; 8] = std::array::from_fn(|lane| {
                seed.wrapping_mul(0x9e37_79b9)
                    .rotate_left((lane * 5) as u32)
                    .wrapping_add((lane as u32).wrapping_mul(0x045d_9f3b)) as u8
            });
            let word = u64::from_le_bytes(bytes);

            assert_eq!(
                &swap_rgb24_pair(word).to_le_bytes()[..6],
                &[bytes[2], bytes[1], bytes[0], bytes[5], bytes[4], bytes[3]],
                "swap3 seed {seed}"
            );
            assert_eq!(
                add_opaque_alpha_pair(word).to_le_bytes(),
                [
                    bytes[0], bytes[1], bytes[2], 255, bytes[3], bytes[4], bytes[5], 255,
                ],
                "add alpha seed {seed}"
            );
            assert_eq!(
                swap_add_opaque_alpha_pair(word).to_le_bytes(),
                [
                    bytes[2], bytes[1], bytes[0], 255, bytes[5], bytes[4], bytes[3], 255,
                ],
                "swap-add alpha seed {seed}"
            );
        }
    }

    #[test]
    fn scalar_channel_order_rows_match_oracle_at_every_block_tail_and_slice_limit() {
        const CHANNELS: [PackedChannels; 4] = [
            PackedChannels::Rgb,
            PackedChannels::Bgr,
            PackedChannels::Rgba,
            PackedChannels::Bgra,
        ];

        for src_channels in CHANNELS {
            for dst_channels in CHANNELS {
                let plan = PackedChannelOrderPlan::new(src_channels, dst_channels);
                for pixels in 0..=35usize {
                    // One pass makes the requested width the limiting factor;
                    // another makes both slices end in partial pixels. This
                    // exercises every remainder of the two-pixel word kernels.
                    assert_row_matches_oracle(
                        plan,
                        src_channels,
                        dst_channels,
                        pixels,
                        pixels + 5,
                        0,
                        0,
                    );
                    for src_tail in 0..src_channels.bytes_per_pixel() {
                        for dst_tail in 0..dst_channels.bytes_per_pixel() {
                            assert_row_matches_oracle(
                                plan,
                                src_channels,
                                dst_channels,
                                pixels + 5,
                                pixels,
                                src_tail,
                                dst_tail,
                            );
                        }
                    }
                }
            }
        }
    }

    fn assert_row_matches_oracle(
        plan: PackedChannelOrderPlan,
        src_channels: PackedChannels,
        dst_channels: PackedChannels,
        requested_width: usize,
        available_pixels: usize,
        src_tail: usize,
        dst_tail: usize,
    ) {
        let src_bpp = src_channels.bytes_per_pixel();
        let dst_bpp = dst_channels.bytes_per_pixel();
        let mut src = vec![0x6d; available_pixels * src_bpp + src_tail];
        for (index, pixel) in src[..available_pixels * src_bpp]
            .chunks_exact_mut(src_bpp)
            .enumerate()
        {
            encode_test_pixel(src_channels, index, pixel);
        }
        let source_before = src.clone();
        let mut actual = vec![0xa5; available_pixels * dst_bpp + dst_tail];
        let mut expected = actual.clone();
        let converted = requested_width.min(available_pixels);
        for index in 0..converted {
            let src_offset = index * src_bpp;
            let dst_offset = index * dst_bpp;
            convert_test_pixel(
                src_channels,
                dst_channels,
                &src[src_offset..src_offset + src_bpp],
                &mut expected[dst_offset..dst_offset + dst_bpp],
            );
        }

        plan.apply_row(requested_width, &src, &mut actual);
        assert_eq!(
            actual, expected,
            "{src_channels:?}->{dst_channels:?}, requested={requested_width}, available={available_pixels}, src_tail={src_tail}, dst_tail={dst_tail}"
        );
        assert_eq!(
            src, source_before,
            "source changed for {src_channels:?}->{dst_channels:?}"
        );
    }

    fn encode_test_pixel(channels: PackedChannels, index: usize, pixel: &mut [u8]) {
        let values = [
            (index as u8).wrapping_mul(17).wrapping_add(3),
            (index as u8).wrapping_mul(29).wrapping_add(5),
            (index as u8).wrapping_mul(43).wrapping_add(7),
            (index as u8).wrapping_mul(61).wrapping_add(11),
        ];
        let offsets = rgba_offsets(channels);
        pixel[offsets.r] = values[0];
        pixel[offsets.g] = values[1];
        pixel[offsets.b] = values[2];
        if let Some(alpha) = offsets.a {
            pixel[alpha] = values[3];
        }
    }

    fn convert_test_pixel(
        src_channels: PackedChannels,
        dst_channels: PackedChannels,
        src: &[u8],
        dst: &mut [u8],
    ) {
        let src_offsets = rgba_offsets(src_channels);
        let dst_offsets = rgba_offsets(dst_channels);
        dst[dst_offsets.r] = src[src_offsets.r];
        dst[dst_offsets.g] = src[src_offsets.g];
        dst[dst_offsets.b] = src[src_offsets.b];
        if let Some(dst_alpha) = dst_offsets.a {
            dst[dst_alpha] = src_offsets.a.map_or(255, |src_alpha| src[src_alpha]);
        }
    }

    #[test]
    fn packed_conversion_plan_classifies_layout_modes() {
        let cases = [
            (
                PackedChannels::Rgb,
                PackedChannels::Rgb,
                PackedConversionMode::SameLayout,
            ),
            (
                PackedChannels::Rgb,
                PackedChannels::Rgba,
                PackedConversionMode::AlphaChange,
            ),
            (
                PackedChannels::Bgra,
                PackedChannels::Bgr,
                PackedConversionMode::AlphaChange,
            ),
            (
                PackedChannels::Rgb,
                PackedChannels::Bgr,
                PackedConversionMode::RgbBgrSwap,
            ),
            (
                PackedChannels::Rgba,
                PackedChannels::Bgra,
                PackedConversionMode::RgbBgrSwap,
            ),
            (
                PackedChannels::Rgb,
                PackedChannels::Bgra,
                PackedConversionMode::MixedLayout,
            ),
            (
                PackedChannels::Bgra,
                PackedChannels::Rgb,
                PackedConversionMode::MixedLayout,
            ),
        ];

        for (src, dst, expected) in cases {
            let plan = PackedColorConversionPlan::new(src, dst);
            assert_eq!(plan.src_bpp, src.bytes_per_pixel());
            assert_eq!(plan.dst_bpp, dst.bytes_per_pixel());
            assert_eq!(plan.mode, expected, "{src:?}->{dst:?}");
        }
    }
}
