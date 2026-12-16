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
            kind if shuffle_lanes() => {
                let (src_bpp, dst_bpp) = kind.bytes_per_pixel();
                let pixels = width.min(src.len() / src_bpp).min(dst.len() / dst_bpp);
                let (src_row, dst_row) = (&src[..pixels * src_bpp], &mut dst[..pixels * dst_bpp]);
                let (done, backend) = match kind.chunk_bytes() {
                    (15, 15) => shuffle::<15, 15>(kind, src_row, dst_row),
                    (16, 16) => shuffle::<16, 16>(kind, src_row, dst_row),
                    (12, 16) => shuffle::<12, 16>(kind, src_row, dst_row),
                    _ => shuffle::<16, 12>(kind, src_row, dst_row),
                };
                let (src, dst) = (&src[done * src_bpp..], &mut dst[done * dst_bpp..]);
                let tail = match kind {
                    PackedChannelOrderKind::Swap4 => swap_rgb_bgr_packed_row_with_backend(
                        PackedChannels::Rgba,
                        pixels - done,
                        src,
                        dst,
                    ),
                    kind => {
                        scalar_reorder_row(kind, pixels - done, src, dst);
                        CvBackendKind::ScalarSpecialized
                    }
                };
                if 2 * done > pixels { backend } else { tail }
            }
            // A within-pixel four-byte swap needs no channel split; its
            // single-shuffle SSSE3/NEON kernel is the fastest form there.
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

/// Whether reorders run as byte shuffles ([`ShuffleRow`]): on AVX2, where
/// `lookup16` is one `pshufb` and they measured 2-3x faster than the
/// channel split and merge on 1080p rows. NEON keeps its native `ld3`/`st3`
/// and `ld4` split, and SSE2 and `wide` have no single-instruction shuffle.
fn shuffle_lanes() -> bool {
    super::lane_backend() == CvBackendKind::X86Avx2
}

/// A reorder as byte shuffles: every 16-byte source chunk is a `lookup16`
/// table, and a constant index register per chunk picks each output byte.
/// Each register holds `V::LANES / 16` chunks' output, so on AVX2 two chunks
/// fill one 32-byte store. Returns the pixels written; the caller finishes
/// the rest.
struct ShuffleRow<'a, const SRC: usize, const DST: usize> {
    /// `SRC` and `DST` are its [`PackedChannelOrderKind::chunk_bytes`].
    kind: PackedChannelOrderKind,
    /// Exactly the row's pixels.
    src: &'a [u8],
    dst: &'a mut [u8],
}

fn shuffle<const SRC: usize, const DST: usize>(
    kind: PackedChannelOrderKind,
    src: &[u8],
    dst: &mut [u8],
) -> (usize, CvBackendKind) {
    debug_assert_eq!(kind.chunk_bytes(), (SRC, DST));
    eidos_frame::vector::dispatch(ShuffleRow::<SRC, DST> { kind, src, dst })
}

/// Index 128 and up selects zero in [`U8x::lookup16`].
const ZERO: u8 = 0x80;

impl PackedChannelOrderKind {
    /// Source bytes one shuffle chunk consumes and destination bytes it
    /// writes: whole pixels, reading at most 16 bytes.
    const fn chunk_bytes(self) -> (usize, usize) {
        match self {
            Self::Swap3 => (15, 15),
            Self::Swap4 => (16, 16),
            Self::AddAlpha | Self::SwapAddAlpha => (12, 16),
            Self::DropAlpha | Self::SwapDropAlpha => (16, 12),
            Self::Copy3 | Self::Copy4 => unreachable!(),
        }
    }

    /// The chunk byte that destination byte `j` of a chunk copies, or
    /// `None` for an opaque alpha byte.
    const fn chunk_source(self, j: usize) -> Option<usize> {
        let swap = [2, 1, 0, 3];
        match self {
            Self::Swap3 => Some(j / 3 * 3 + swap[j % 3]),
            Self::Swap4 => Some(j / 4 * 4 + swap[j % 4]),
            Self::AddAlpha | Self::SwapAddAlpha if j % 4 == 3 => None,
            Self::AddAlpha => Some(j / 4 * 3 + j % 4),
            Self::SwapAddAlpha => Some(j / 4 * 3 + swap[j % 4]),
            Self::DropAlpha => Some(j / 3 * 4 + j % 3),
            Self::SwapDropAlpha => Some(j / 3 * 4 + swap[j % 3]),
            Self::Copy3 | Self::Copy4 => unreachable!(),
        }
    }
}

impl<const SRC: usize, const DST: usize> eidos_frame::vector::U8Kernel
    for ShuffleRow<'_, SRC, DST>
{
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(self) -> usize {
        let chunks = V::LANES / 16;
        if chunks == 0 {
            return 0;
        }
        let (_, dst_bpp) = self.kind.bytes_per_pixel();
        // Lane `i` of chunk `c`'s index register selects destination byte
        // `i` from chunk `c`, or zero where another chunk (or alpha) owns it.
        let mut index = [[ZERO; 32]; 2];
        let mut alpha = [0u8; 32];
        for (c, lanes) in index.iter_mut().enumerate().take(chunks) {
            for j in 0..DST {
                match self.kind.chunk_source(j) {
                    Some(source) => lanes[c * DST + j] = source as u8,
                    None => alpha[c * DST + j] = u8::MAX,
                }
            }
        }
        let index = [V::load(&index[0]), V::load(&index[1])];
        let alpha = V::load(&alpha);
        // One register reads `chunks` chunks, the last one 16 bytes, and
        // stores a full register; four run per bounds check.
        let (src_advance, dst_advance) = (chunks * SRC, chunks * DST);
        let (src_group, dst_group) = (
            GROUP * src_advance - SRC + 16,
            (GROUP - 1) * dst_advance + V::LANES,
        );
        let (mut s, mut d) = (0, 0);
        while s + src_group <= self.src.len() && d + dst_group <= self.dst.len() {
            let src = &self.src[s..s + src_group];
            let dst = &mut self.dst[d..d + dst_group];
            for g in 0..GROUP {
                shuffle_register::<V, SRC>(
                    &src[g * src_advance..],
                    &mut dst[g * dst_advance..],
                    index,
                    alpha,
                );
            }
            (s, d) = (s + GROUP * src_advance, d + GROUP * dst_advance);
        }
        while s + src_advance - SRC + 16 <= self.src.len() && d + V::LANES <= self.dst.len() {
            shuffle_register::<V, SRC>(&self.src[s..], &mut self.dst[d..], index, alpha);
            (s, d) = (s + src_advance, d + dst_advance);
        }
        d / dst_bpp
    }
}

/// Registers per bounds check in [`ShuffleRow`].
const GROUP: usize = 4;

/// One output register of [`ShuffleRow`] from `V::LANES / 16` chunks
/// `SRC` bytes apart.
#[inline(always)]
fn shuffle_register<V: U8x, const SRC: usize>(src: &[u8], dst: &mut [u8], index: [V; 2], alpha: V) {
    let first: &[u8; 16] = src[..16].try_into().expect("16-byte chunk");
    let mut out = index[0].lookup16(first);
    if V::LANES >= 32 {
        let second: &[u8; 16] = src[SRC..][..16].try_into().expect("16-byte chunk");
        out = out.or(index[1].lookup16(second));
    }
    // Only adding alpha reads 12-byte chunks.
    if SRC == 12 {
        out = out.or(alpha);
    }
    out.store(dst);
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
                            (core::hint::black_box(&src), core::hint::black_box(&mut dst));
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
                        core::hint::black_box(&dst[..]);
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
            let bytes: [u8; 8] = core::array::from_fn(|lane| {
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
        crate::accel::conform_all(
            &[
                ("eidos.color.channel_swap", daedalus_accel::Backend::Neon32),
                ("eidos.color.channel_swap", daedalus_accel::Backend::Rvv),
                ("eidos.color.channel_swap", daedalus_accel::Backend::Neon64),
                ("eidos.color.channel_swap", daedalus_accel::Backend::X86Avx2),
                ("eidos.color.channel_swap", daedalus_accel::Backend::X86Sse2),
                (
                    "eidos.color.in_place_channel_swap",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.color.in_place_channel_swap",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.color.in_place_channel_swap",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.color.in_place_channel_swap",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.color.in_place_channel_swap",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                const CHANNELS: [PackedChannels; 4] = [
                    PackedChannels::Rgb,
                    PackedChannels::Bgr,
                    PackedChannels::Rgba,
                    PackedChannels::Bgra,
                ];

                for src_channels in CHANNELS {
                    for dst_channels in CHANNELS {
                        let plan = PackedChannelOrderPlan::new(src_channels, dst_channels);
                        for pixels in (0..=70usize).chain([127, 128, 129, 1920]) {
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
            },
        );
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
