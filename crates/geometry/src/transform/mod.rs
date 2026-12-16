use crate::helpers::{copy_pixel, first_plane_bytes_per_pixel, validate_compatible_format};
use crate::{
    CropArgs, EidosResult, FlipArgs, FlipAxis, FrameCropper, FrameFlipper, FrameRotator, RectI,
    RotateArgs, Rotation,
};
use eidos_core::FrameRef;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{
    CvBackendKind, CvDimensions, CvMetricsState, CvOperationId, CvParallelismKind,
    CvPathDeclaration, CvPathKind, EidosError, FourCc,
};
use eidos_frame::vector::{U8Kernel, U8x};
use eidos_frame::{
    FrameFormatClass, validate_no_alias_if_required_ref, validate_readable_ref, validate_writable,
};

#[derive(Clone, Copy, Debug)]
struct TransformExecution {
    backend: CvBackendKind,
    parallelism: CvParallelismKind,
    worker_threads: usize,
    pixels: u64,
    bytes_per_pixel: usize,
}

impl TransformExecution {
    fn from_row_report(
        rows: impl Into<eidos_frame::row_execution::ExecutionSummary>,
        pixels: u64,
        bytes_per_pixel: usize,
    ) -> Self {
        let rows = rows.into();
        Self {
            backend: CvBackendKind::ScalarSpecialized,
            parallelism: rows.parallelism(),
            worker_threads: rows.worker_threads(),
            pixels,
            bytes_per_pixel,
        }
    }

    fn serial(pixels: u64, bytes_per_pixel: usize) -> Self {
        Self {
            backend: CvBackendKind::ScalarSpecialized,
            parallelism: CvParallelismKind::Serial,
            worker_threads: 1,
            pixels,
            bytes_per_pixel,
        }
    }

    #[cfg(feature = "rayon")]
    fn rayon(pixels: u64, bytes_per_pixel: usize, worker_threads: usize) -> Self {
        Self {
            backend: CvBackendKind::ScalarSpecialized,
            parallelism: CvParallelismKind::Rayon,
            worker_threads,
            pixels,
            bytes_per_pixel,
        }
    }

    /// Records the backend that wrote the output pixels.
    fn with_backend(self, backend: CvBackendKind) -> Self {
        Self { backend, ..self }
    }
}

fn finish_transform_metrics(
    metrics: &mut CvMetricsState,
    timer: eidos_core::CvTimer,
    work: impl FnOnce() -> EidosResult<TransformExecution>,
) -> EidosResult<()> {
    let result = crate::helpers::tally_output(work, |execution| {
        (execution.backend, execution.pixels as usize)
    });
    if let Ok(execution) = &result {
        metrics.select_path(CvPathKind::Native);
        metrics.select_backend(execution.backend);
        metrics.select_parallelism(execution.parallelism, execution.worker_threads);
        metrics.record_pixels(execution.pixels, execution.pixels);
        let bytes = execution
            .pixels
            .saturating_mul(execution.bytes_per_pixel as u64);
        metrics.record_io_bytes(bytes, bytes);
    }
    metrics.finish(timer);
    result.map(|_| ())
}

fn writable_transform_bytes_per_pixel(
    format: FrameFormatClass,
    fourcc: FourCc,
) -> EidosResult<usize> {
    match format {
        FrameFormatClass::Luma8 => Ok(1),
        FrameFormatClass::PackedColor(channels) => Ok(channels.bytes_per_pixel()),
        FrameFormatClass::Nv12
        | FrameFormatClass::Nv21
        | FrameFormatClass::I420
        | FrameFormatClass::Yv12
        | FrameFormatClass::Yuyv
        | FrameFormatClass::Uyvy
        | FrameFormatClass::Compressed
        | FrameFormatClass::Bayer(_)
        | FrameFormatClass::HighBitDepth(_)
        | FrameFormatClass::Unsupported => Err(EidosError::UnsupportedFormat { fourcc }),
    }
}

/// Reverses a contiguous luma span in portable 64-byte blocks.
///
/// This remains part of the scalar backend: `u128::swap_bytes` is a generic
/// integer operation and requires no target feature. Reverse chunk iterators
/// give the optimizer one shared bound and keep the leading tail exact.
fn reverse_luma_span(src: &[u8], dst: &mut [u8]) {
    const WORD_BYTES: usize = core::mem::size_of::<u128>();
    const BLOCK_BYTES: usize = 4 * WORD_BYTES;
    let source_blocks = src.rchunks_exact(BLOCK_BYTES);
    let source_tail = source_blocks.remainder();
    let mut destination_blocks = dst.chunks_exact_mut(BLOCK_BYTES);
    for (source, destination) in source_blocks.zip(destination_blocks.by_ref()) {
        let word0 = u128::from_ne_bytes(
            source[..WORD_BYTES]
                .try_into()
                .expect("luma reverse word 0"),
        )
        .swap_bytes();
        let word1 = u128::from_ne_bytes(
            source[WORD_BYTES..2 * WORD_BYTES]
                .try_into()
                .expect("luma reverse word 1"),
        )
        .swap_bytes();
        let word2 = u128::from_ne_bytes(
            source[2 * WORD_BYTES..3 * WORD_BYTES]
                .try_into()
                .expect("luma reverse word 2"),
        )
        .swap_bytes();
        let word3 = u128::from_ne_bytes(
            source[3 * WORD_BYTES..]
                .try_into()
                .expect("luma reverse word 3"),
        )
        .swap_bytes();
        destination[..WORD_BYTES].copy_from_slice(&word3.to_ne_bytes());
        destination[WORD_BYTES..2 * WORD_BYTES].copy_from_slice(&word2.to_ne_bytes());
        destination[2 * WORD_BYTES..3 * WORD_BYTES].copy_from_slice(&word1.to_ne_bytes());
        destination[3 * WORD_BYTES..].copy_from_slice(&word0.to_ne_bytes());
    }
    reverse_luma_row_read_backward(source_tail, destination_blocks.into_remainder());
}

fn reverse_luma_row_read_backward(src: &[u8], dst: &mut [u8]) {
    const BLOCK_BYTES: usize = core::mem::size_of::<u128>();
    let source_blocks = src.rchunks_exact(BLOCK_BYTES);
    let source_tail = source_blocks.remainder();
    let mut destination_blocks = dst.chunks_exact_mut(BLOCK_BYTES);
    for (source, destination) in source_blocks.zip(destination_blocks.by_ref()) {
        let value =
            u128::from_ne_bytes(source.try_into().expect("luma reverse block")).swap_bytes();
        destination.copy_from_slice(&value.to_ne_bytes());
    }
    for (destination, source) in destination_blocks
        .into_remainder()
        .iter_mut()
        .zip(source_tail.iter().rev())
    {
        *destination = *source;
    }
}

/// Reverses one luma row while reading source bytes in address order.
///
/// Horizontal transforms restart at every scanline. Forward source traversal
/// lets the hardware prefetcher keep making progress across those short rows;
/// the destination blocks are independent and can be visited right-to-left.
fn reverse_luma_row(src: &[u8], dst: &mut [u8]) {
    const BLOCK_BYTES: usize = core::mem::size_of::<u128>();
    let source_blocks = src.chunks_exact(BLOCK_BYTES);
    let source_tail = source_blocks.remainder();
    let mut destination_blocks = dst.rchunks_exact_mut(BLOCK_BYTES);
    for (source, destination) in source_blocks.zip(destination_blocks.by_ref()) {
        let value =
            u128::from_ne_bytes(source.try_into().expect("luma reverse block")).swap_bytes();
        destination.copy_from_slice(&value.to_ne_bytes());
    }
    for (destination, source) in destination_blocks
        .into_remainder()
        .iter_mut()
        .zip(source_tail.iter().rev())
    {
        *destination = *source;
    }
}

/// Whether `wide` reverses luma on the lanes: 0.6-0.85x of
/// `u128::swap_bytes` on x86-64, no gain on the CM5.
const WIDE_LUMA_REVERSE: bool = false;

/// Whether rows of `bytes_per_pixel`-byte pixels reverse on the vector
/// layer. Luma: where lane reversal is a native shuffle (AVX2, NEON), and on
/// `wide` per [`WIDE_LUMA_REVERSE`]; the array reversals measured 2-3x
/// slower than `u128::swap_bytes`. Three-byte pixels: on AVX2, where
/// `U8x::reverse_triples` (six `pshufb`) measured 2.1-2.5x faster than the
/// 24-byte word code (Myra horizontal flip, flip-both and rotate-180
/// cells); `wide` reverses them through `load3`/`store3`, which measured 3x
/// slower, and NEON (three `tbl`) is not yet measured.
///
/// Four-byte pixels: on AVX2, reversed whole with `U8x::reverse_quads`
/// (one `vpermd` per register), which measured 1.0-1.07x faster than the
/// word copies, row tiles and all (Myra 1080p flip and rotate-180 cells);
/// on `wide` it measured 0.93-1.03x, no consistent difference, so `wide`
/// takes it too. Reversed per channel through `load4` they measured
/// 1.2-2.5x slower. NEON runs the same three- and four-byte kernels (`tbl`
/// and `rev64` + `ext` reversals), not yet timed on hardware.
pub(crate) fn vector_reverse(bytes_per_pixel: usize) -> bool {
    let lanes = crate::helpers::Lanes::selected();
    match bytes_per_pixel {
        1 => lanes.take(WIDE_LUMA_REVERSE),
        3 => lanes == crate::helpers::Lanes::Native,
        4 => lanes.take(true),
        _ => false,
    }
}

/// Whether `wide` rotates luma through lane tiles, whose native zips made
/// quarter turns 1.35-1.4x faster than the word transposes on x86-64 and
/// 1.1-1.3x on the CM5.
const WIDE_ROTATE: bool = true;

/// Whether quarter turns of `bytes_per_pixel`-byte pixels run on lane
/// tiles, checked once per frame. Luma: where channel moves are native
/// (AVX2, NEON), and on `wide` per [`WIDE_ROTATE`]; SSE2 and the portable
/// arrays keep the word code. Three-byte pixels: on AVX2, where the byte
/// tiles measured 1.5-1.6x faster than the 4x4 word tiles (Myra rotate-90
/// and rotate-270 cells), and the native `U8x::transpose` another
/// 1.1-1.3x; on `wide` they measured 0.95x, and NEON is not yet measured.
/// Four-byte pixels: on AVX2, where 8x8 tiles transposed by `zip_quads`
/// measured 1.15-1.25x faster than the 4x4 word tiles (1080p RGBA turns)
/// and `U8x::transpose_quads` another 1.03-1.1x; the 4x4 lane tiles
/// measured 0.9x on SSE2 and 0.5x on `wide` and the arrays. NEON runs the
/// same tiles (`zip` rounds, `st3`), not yet timed on hardware.
pub(crate) fn rotate_lanes(bytes_per_pixel: usize) -> bool {
    match bytes_per_pixel {
        1 => crate::helpers::Lanes::selected().take(WIDE_ROTATE),
        3 | 4 => crate::helpers::Lanes::selected() == crate::helpers::Lanes::Native,
        _ => false,
    }
}

/// Reverses the `BPP`-byte pixels of one register block: luma lane by lane,
/// three-byte pixels whole through `reverse_triples`, four-byte pixels
/// through `reverse_quads` over a block of four registers.
#[inline(always)]
fn reverse_block_vector<V: U8x, const BPP: usize>(src: &[u8], dst: &mut [u8]) {
    if BPP == 1 {
        V::load(src).reverse().store(dst);
    } else if BPP == 4 {
        let lanes = V::LANES;
        for register in 0..4 {
            V::load(&src[(3 - register) * lanes..])
                .reverse_quads()
                .store(&mut dst[register * lanes..]);
        }
    } else {
        let lanes = V::LANES;
        let [first, second, third] = V::reverse_triples([
            V::load(src),
            V::load(&src[lanes..]),
            V::load(&src[2 * lanes..]),
        ]);
        first.store(dst);
        second.store(&mut dst[lanes..]);
        third.store(&mut dst[2 * lanes..]);
    }
}

/// Reverses a row reading `src` forward, like [`reverse_luma_row`].
#[inline(always)]
fn reverse_row_vector<V: U8x, const BPP: usize>(src: &[u8], dst: &mut [u8]) {
    let source_blocks = src.chunks_exact(BPP * V::LANES);
    let source_tail = source_blocks.remainder();
    let mut destination_blocks = dst.rchunks_exact_mut(BPP * V::LANES);
    for (source, destination) in source_blocks.zip(destination_blocks.by_ref()) {
        reverse_block_vector::<V, BPP>(source, destination);
    }
    reverse_fixed_pixels::<BPP>(source_tail, destination_blocks.into_remainder());
}

/// Reverses a span writing `dst` forward, like [`reverse_luma_span`].
#[inline(always)]
fn reverse_span_vector<V: U8x, const BPP: usize>(src: &[u8], dst: &mut [u8]) {
    let source_blocks = src.rchunks_exact(BPP * V::LANES);
    let source_tail = source_blocks.remainder();
    let mut destination_blocks = dst.chunks_exact_mut(BPP * V::LANES);
    for (source, destination) in source_blocks.zip(destination_blocks.by_ref()) {
        reverse_block_vector::<V, BPP>(source, destination);
    }
    reverse_fixed_pixels::<BPP>(source_tail, destination_blocks.into_remainder());
}

/// A plane reversal on the dispatched backend, the vector form of
/// [`reverse_plane_data_serial`].
struct ReversePlane<'a, const BPP: usize> {
    src: &'a [u8],
    src_stride: usize,
    dst: &'a mut [u8],
    dst_stride: usize,
    row_bytes: usize,
    height: usize,
    reverse_rows: bool,
}

impl<const BPP: usize> U8Kernel for ReversePlane<'_, BPP> {
    type Output = ();

    #[inline(always)]
    fn run<V: U8x>(self) {
        let Self {
            src,
            src_stride,
            dst,
            dst_stride,
            row_bytes,
            height,
            reverse_rows,
        } = self;
        if reverse_rows && src_stride == row_bytes && dst_stride == row_bytes {
            reverse_span_vector::<V, BPP>(src, dst);
            return;
        }
        for destination_y in 0..height {
            let source_y = if reverse_rows {
                height - 1 - destination_y
            } else {
                destination_y
            };
            let source_start = source_y * src_stride;
            let destination_start = destination_y * dst_stride;
            reverse_row_vector::<V, BPP>(
                &src[source_start..source_start + row_bytes],
                &mut dst[destination_start..destination_start + row_bytes],
            );
        }
    }
}

/// Reverses the pixels of one row and returns the backend that wrote it, for
/// the row-parallel flip and rotate paths.
fn reverse_row(src: &[u8], dst: &mut [u8], bytes_per_pixel: usize) -> CvBackendKind {
    struct Row<'a, const BPP: usize> {
        src: &'a [u8],
        dst: &'a mut [u8],
    }
    impl<const BPP: usize> U8Kernel for Row<'_, BPP> {
        type Output = ();

        #[inline(always)]
        fn run<V: U8x>(self) {
            reverse_row_vector::<V, BPP>(self.src, self.dst);
        }
    }
    match bytes_per_pixel {
        1 if vector_reverse(1) => eidos_frame::vector::dispatch(Row::<1> { src, dst }).1,
        3 if vector_reverse(3) => eidos_frame::vector::dispatch(Row::<3> { src, dst }).1,
        4 if vector_reverse(4) => eidos_frame::vector::dispatch(Row::<4> { src, dst }).1,
        1 => {
            reverse_luma_row(src, dst);
            CvBackendKind::ScalarSpecialized
        }
        _ => {
            reverse_packed_row(src, dst, bytes_per_pixel);
            CvBackendKind::ScalarSpecialized
        }
    }
}

/// Reverses one packed RGB/RGBA row without changing channel order inside a
/// pixel. The byte width is selected once per row so the hot loops retain
/// compile-time pixel and block sizes.
fn reverse_packed_row(src: &[u8], dst: &mut [u8], bytes_per_pixel: usize) {
    match bytes_per_pixel {
        3 => reverse_rgb24_row(src, dst),
        4 => reverse_bpp4_row(src, dst),
        _ => reverse_dynamic_pixels(src, dst, bytes_per_pixel),
    }
}

/// Reverses eight 24-bit pixels per iteration using three word loads and
/// stores. `from_le_bytes`/`to_le_bytes` make the byte packing independent of
/// host endianness, and reverse chunk iteration leaves only whole pixels in
/// the leading tail.
#[inline(always)]
fn reverse_rgb24_block(source: &[u8], destination: &mut [u8]) {
    const PIXEL_MASK: u64 = 0x00ff_ffff;

    let word0 = u64::from_le_bytes(source[..8].try_into().expect("RGB24 source word 0"));
    let word1 = u64::from_le_bytes(source[8..16].try_into().expect("RGB24 source word 1"));
    let word2 = u64::from_le_bytes(source[16..].try_into().expect("RGB24 source word 2"));

    let pixel0 = word0 & PIXEL_MASK;
    let pixel1 = (word0 >> 24) & PIXEL_MASK;
    let pixel2 = (word0 >> 48) | ((word1 & 0xff) << 16);
    let pixel3 = (word1 >> 8) & PIXEL_MASK;
    let pixel4 = (word1 >> 32) & PIXEL_MASK;
    let pixel5 = (word1 >> 56) | ((word2 & 0xffff) << 8);
    let pixel6 = (word2 >> 16) & PIXEL_MASK;
    let pixel7 = word2 >> 40;

    let output0 = pixel7 | (pixel6 << 24) | ((pixel5 & 0xffff) << 48);
    let output1 = (pixel5 >> 16) | (pixel4 << 8) | (pixel3 << 32) | ((pixel2 & 0xff) << 56);
    let output2 = (pixel2 >> 8) | (pixel1 << 16) | (pixel0 << 40);

    destination[..8].copy_from_slice(&output0.to_le_bytes());
    destination[8..16].copy_from_slice(&output1.to_le_bytes());
    destination[16..].copy_from_slice(&output2.to_le_bytes());
}

fn reverse_rgb24_span(src: &[u8], dst: &mut [u8]) {
    const BLOCK_BYTES: usize = 8 * 3;
    let source_blocks = src.rchunks_exact(BLOCK_BYTES);
    let source_tail = source_blocks.remainder();
    let mut destination_blocks = dst.chunks_exact_mut(BLOCK_BYTES);

    for (source, destination) in source_blocks.zip(destination_blocks.by_ref()) {
        reverse_rgb24_block(source, destination);
    }

    reverse_fixed_pixels::<3>(source_tail, destination_blocks.into_remainder());
}

fn reverse_rgb24_row(src: &[u8], dst: &mut [u8]) {
    reverse_rgb24_span(src, dst);
}

#[inline(always)]
fn reverse_bpp4_word(source: &[u8], destination: &mut [u8]) {
    destination[..4].copy_from_slice(&source[12..16]);
    destination[4..8].copy_from_slice(&source[8..12]);
    destination[8..12].copy_from_slice(&source[4..8]);
    destination[12..16].copy_from_slice(&source[..4]);
}

#[inline(always)]
fn reverse_bpp4_block(source: &[u8], destination: &mut [u8]) {
    reverse_bpp4_word(&source[48..64], &mut destination[..16]);
    reverse_bpp4_word(&source[32..48], &mut destination[16..32]);
    reverse_bpp4_word(&source[16..32], &mut destination[32..48]);
    reverse_bpp4_word(&source[..16], &mut destination[48..64]);
}

fn reverse_bpp4_span(src: &[u8], dst: &mut [u8]) {
    const BLOCK_BYTES: usize = 16 * 4;
    let source_blocks = src.rchunks_exact(BLOCK_BYTES);
    let source_tail = source_blocks.remainder();
    let mut destination_blocks = dst.chunks_exact_mut(BLOCK_BYTES);

    for (source, destination) in source_blocks.zip(destination_blocks.by_ref()) {
        reverse_bpp4_block(source, destination);
    }

    reverse_fixed_pixels::<4>(source_tail, destination_blocks.into_remainder());
}

fn reverse_bpp4_row(src: &[u8], dst: &mut [u8]) {
    const BLOCK_BYTES: usize = 16 * 4;
    let source_blocks = src.chunks_exact(BLOCK_BYTES);
    let source_tail = source_blocks.remainder();
    let mut destination_blocks = dst.rchunks_exact_mut(BLOCK_BYTES);

    for (source, destination) in source_blocks.zip(destination_blocks.by_ref()) {
        reverse_bpp4_block(source, destination);
    }

    reverse_fixed_pixels::<4>(source_tail, destination_blocks.into_remainder());
}

fn reverse_fixed_pixels<const BYTES_PER_PIXEL: usize>(src: &[u8], dst: &mut [u8]) {
    for (destination, source) in dst
        .chunks_exact_mut(BYTES_PER_PIXEL)
        .zip(src.chunks_exact(BYTES_PER_PIXEL).rev())
    {
        destination.copy_from_slice(source);
    }
}

fn reverse_fixed_pixels_write_backward<const BYTES_PER_PIXEL: usize>(src: &[u8], dst: &mut [u8]) {
    for (source, destination) in src
        .chunks_exact(BYTES_PER_PIXEL)
        .zip(dst.chunks_exact_mut(BYTES_PER_PIXEL).rev())
    {
        destination.copy_from_slice(source);
    }
}

fn reverse_dynamic_pixels(src: &[u8], dst: &mut [u8], bytes_per_pixel: usize) {
    for (destination, source) in dst
        .chunks_exact_mut(bytes_per_pixel)
        .zip(src.chunks_exact(bytes_per_pixel).rev())
    {
        destination.copy_from_slice(source);
    }
}

#[inline(always)]
fn reverse_serial_row<const BYTES_PER_PIXEL: usize>(src: &[u8], dst: &mut [u8]) {
    if BYTES_PER_PIXEL == 1 {
        reverse_luma_row(src, dst);
    } else if BYTES_PER_PIXEL == 3 {
        reverse_rgb24_row(src, dst);
    } else if BYTES_PER_PIXEL == 4 {
        reverse_bpp4_row(src, dst);
    } else {
        reverse_fixed_pixels_write_backward::<BYTES_PER_PIXEL>(src, dst);
    }
}

#[inline(always)]
fn reverse_serial_span<const BYTES_PER_PIXEL: usize>(src: &[u8], dst: &mut [u8]) {
    if BYTES_PER_PIXEL == 1 {
        reverse_luma_span(src, dst);
    } else if BYTES_PER_PIXEL == 3 {
        reverse_rgb24_span(src, dst);
    } else if BYTES_PER_PIXEL == 4 {
        reverse_bpp4_span(src, dst);
    } else {
        reverse_fixed_pixels::<BYTES_PER_PIXEL>(src, dst);
    }
}

fn reverse_plane_rows_tiled<
    const BYTES_PER_PIXEL: usize,
    const GROUP_ROWS: usize,
    const TILE_BYTES: usize,
>(
    src: &[u8],
    src_stride: usize,
    dst: &mut [u8],
    dst_stride: usize,
    row_bytes: usize,
    height: usize,
) {
    debug_assert!(GROUP_ROWS > 0);
    debug_assert!(TILE_BYTES > 0);
    debug_assert_eq!(TILE_BYTES % BYTES_PER_PIXEL, 0);

    let full_tiles = row_bytes / TILE_BYTES;
    let leading_tail = row_bytes % TILE_BYTES;
    let mut group_y = 0;
    while group_y < height {
        let group_rows = GROUP_ROWS.min(height - group_y);
        for tile in 0..full_tiles {
            let source_x = row_bytes - (tile + 1) * TILE_BYTES;
            let destination_x = tile * TILE_BYTES;
            for lane in 0..group_rows {
                let source_row = (group_y + lane) * src_stride;
                let destination_row = (group_y + lane) * dst_stride;
                reverse_serial_span::<BYTES_PER_PIXEL>(
                    &src[source_row + source_x..source_row + source_x + TILE_BYTES],
                    &mut dst[destination_row + destination_x
                        ..destination_row + destination_x + TILE_BYTES],
                );
            }
        }
        if leading_tail != 0 {
            for lane in 0..group_rows {
                let source_row = (group_y + lane) * src_stride;
                let destination_row = (group_y + lane) * dst_stride;
                reverse_serial_span::<BYTES_PER_PIXEL>(
                    &src[source_row..source_row + leading_tail],
                    &mut dst
                        [destination_row + row_bytes - leading_tail..destination_row + row_bytes],
                );
            }
        }
        group_y += group_rows;
    }
}

fn reverse_plane_data_serial<const BYTES_PER_PIXEL: usize>(
    src: &[u8],
    src_stride: usize,
    dst: &mut [u8],
    dst_stride: usize,
    row_bytes: usize,
    height: usize,
    reverse_rows: bool,
) {
    if reverse_rows && src_stride == row_bytes && dst_stride == row_bytes {
        reverse_serial_span::<BYTES_PER_PIXEL>(src, dst);
        return;
    }
    if !reverse_rows && BYTES_PER_PIXEL == 3 {
        reverse_plane_rows_tiled::<3, 8, 384>(src, src_stride, dst, dst_stride, row_bytes, height);
        return;
    }
    if !reverse_rows && BYTES_PER_PIXEL == 4 {
        reverse_plane_rows_tiled::<4, 4, 192>(src, src_stride, dst, dst_stride, row_bytes, height);
        return;
    }

    for destination_y in 0..height {
        let source_y = if reverse_rows {
            height - 1 - destination_y
        } else {
            destination_y
        };
        let source_start = source_y * src_stride;
        let destination_start = destination_y * dst_stride;
        reverse_serial_row::<BYTES_PER_PIXEL>(
            &src[source_start..source_start + row_bytes],
            &mut dst[destination_start..destination_start + row_bytes],
        );
    }
}

fn reverse_plane_data_dynamic(
    src: &[u8],
    src_stride: usize,
    dst: &mut [u8],
    dst_stride: usize,
    row_bytes: usize,
    bytes_per_pixel: usize,
    height: usize,
    reverse_rows: bool,
) {
    if reverse_rows && src_stride == row_bytes && dst_stride == row_bytes {
        reverse_dynamic_pixels(src, dst, bytes_per_pixel);
        return;
    }

    for destination_y in 0..height {
        let source_y = if reverse_rows {
            height - 1 - destination_y
        } else {
            destination_y
        };
        let source_start = source_y * src_stride;
        let destination_start = destination_y * dst_stride;
        reverse_dynamic_pixels(
            &src[source_start..source_start + row_bytes],
            &mut dst[destination_start..destination_start + row_bytes],
            bytes_per_pixel,
        );
    }
}

fn copy_reversed_plane_rows_serial(
    src: &[u8],
    src_stride: usize,
    dst: &mut [u8],
    dst_stride: usize,
    row_bytes: usize,
    height: usize,
) {
    for destination_y in 0..height {
        let source_y = height - 1 - destination_y;
        let source_start = source_y * src_stride;
        let destination_start = destination_y * dst_stride;
        dst[destination_start..destination_start + row_bytes]
            .copy_from_slice(&src[source_start..source_start + row_bytes]);
    }
}

/// Transfers every visible row after validating both plane layouts once, and
/// returns the backend that wrote them.
///
/// Serial flip/rotate paths use this instead of re-entering the fallible frame
/// row accessor for every scanline. `reverse_rows` selects bottom-to-top source
/// traversal, while `reverse_pixels` selects pixel reversal inside each row.
/// Vertical flip is therefore a reversed row copy; horizontal flip reverses
/// pixels only; flip-both and rotate-180 select both transformations.
fn transfer_visible_rows_serial(
    src: FrameRef<'_>,
    dst: &mut eidos_core::FrameLease,
    width: usize,
    height: usize,
    bytes_per_pixel: usize,
    reverse_rows: bool,
    reverse_pixels: bool,
) -> EidosResult<CvBackendKind> {
    let row_bytes =
        width
            .checked_mul(bytes_per_pixel)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "reversed row byte count overflowed",
            })?;
    let src_shape = src.plane_shape(0)?;
    let dst_shape = dst.plane_shape(0)?;
    if src_shape.height != height
        || src_shape.row_bytes != row_bytes
        || dst_shape.height != height
        || dst_shape.row_bytes != row_bytes
        || src_shape.stride < row_bytes
        || dst_shape.stride < row_bytes
    {
        return Err(EidosError::InvalidFrameLayout {
            reason: "reversed plane shape does not match the frame descriptor".to_owned(),
        });
    }

    let visible_span = |stride: usize| {
        if height == 0 || row_bytes == 0 {
            return Ok(0);
        }
        (height - 1)
            .checked_mul(stride)
            .and_then(|prefix| prefix.checked_add(row_bytes))
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "reversed plane span overflowed",
            })
    };
    let src_span = visible_span(src_shape.stride)?;
    let dst_span = visible_span(dst_shape.stride)?;

    // Materialize owned output storage and validate its complete layout before
    // borrowing the raw plane span for the hot row loop.
    let _ = dst.visible_rows_mut(0)?;
    let src_planes = src.planes();
    let src_data = src_planes
        .first()
        .and_then(|plane| plane.data().get(..src_span))
        .ok_or_else(|| EidosError::InvalidFrameLayout {
            reason: "reversed source plane is shorter than its visible span".to_owned(),
        })?;
    let dst_mutability = dst.mutability();
    let mut dst_write = dst.write().ok_or(EidosError::FrameNotWritable {
        mutability: dst_mutability,
    })?;
    let dst_plane = dst_write
        .plane(0)
        .ok_or_else(|| EidosError::InvalidFrameLayout {
            reason: "reversed destination plane is missing".to_owned(),
        })?;
    let dst_data =
        dst_plane
            .data
            .get_mut(..dst_span)
            .ok_or_else(|| EidosError::InvalidFrameLayout {
                reason: "reversed destination plane is shorter than its visible span".to_owned(),
            })?;

    if !reverse_pixels {
        copy_reversed_plane_rows_serial(
            src_data,
            src_shape.stride,
            dst_data,
            dst_shape.stride,
            row_bytes,
            height,
        );
        return Ok(CvBackendKind::ScalarSpecialized);
    }

    match bytes_per_pixel {
        1 if vector_reverse(1) => {
            let ((), backend) = eidos_frame::vector::dispatch(ReversePlane::<1> {
                src: src_data,
                src_stride: src_shape.stride,
                dst: dst_data,
                dst_stride: dst_shape.stride,
                row_bytes,
                height,
                reverse_rows,
            });
            return Ok(backend);
        }
        3 if vector_reverse(3) => {
            let ((), backend) = eidos_frame::vector::dispatch(ReversePlane::<3> {
                src: src_data,
                src_stride: src_shape.stride,
                dst: dst_data,
                dst_stride: dst_shape.stride,
                row_bytes,
                height,
                reverse_rows,
            });
            return Ok(backend);
        }
        4 if vector_reverse(4) => {
            let ((), backend) = eidos_frame::vector::dispatch(ReversePlane::<4> {
                src: src_data,
                src_stride: src_shape.stride,
                dst: dst_data,
                dst_stride: dst_shape.stride,
                row_bytes,
                height,
                reverse_rows,
            });
            return Ok(backend);
        }
        1 => reverse_plane_data_serial::<1>(
            src_data,
            src_shape.stride,
            dst_data,
            dst_shape.stride,
            row_bytes,
            height,
            reverse_rows,
        ),
        3 => reverse_plane_data_serial::<3>(
            src_data,
            src_shape.stride,
            dst_data,
            dst_shape.stride,
            row_bytes,
            height,
            reverse_rows,
        ),
        4 => reverse_plane_data_serial::<4>(
            src_data,
            src_shape.stride,
            dst_data,
            dst_shape.stride,
            row_bytes,
            height,
            reverse_rows,
        ),
        _ => reverse_plane_data_dynamic(
            src_data,
            src_shape.stride,
            dst_data,
            dst_shape.stride,
            row_bytes,
            bytes_per_pixel,
            height,
            reverse_rows,
        ),
    }
    Ok(CvBackendKind::ScalarSpecialized)
}

const fn transform_path(
    operation_id: CvOperationId,
    format: FourCc,
    bytes_per_pixel: u8,
) -> CvPathDeclaration {
    CvPathDeclaration::new(
        operation_id,
        CvPathKind::Native,
        format,
        format,
        bytes_per_pixel,
        bytes_per_pixel,
    )
}

macro_rules! transform_paths {
    ($name:ident, $operation_id:expr) => {
        const $name: &[CvPathDeclaration] = &[
            transform_path($operation_id, FourCc::R8, 1),
            transform_path($operation_id, FourCc::GREY, 1),
            transform_path($operation_id, FourCc::RG24, 3),
            transform_path($operation_id, FourCc::RGB3, 3),
            transform_path($operation_id, FourCc::BGR3, 3),
            transform_path($operation_id, FourCc::BG24, 3),
            transform_path($operation_id, FourCc::RGBA, 4),
            transform_path($operation_id, FourCc::BGRA, 4),
        ];
    };
}

transform_paths!(ROTATE_PATHS, CvOperationId::GeometryFrameRotator);
transform_paths!(FLIP_PATHS, CvOperationId::GeometryFrameFlipper);
transform_paths!(CROP_PATHS, CvOperationId::GeometryFrameCropper);

mod crop;
mod flip;
mod rotate;

macro_rules! impl_transform_instrumentation {
    ($type:ty, $operation_id:expr, $paths:ident) => {
        impl $type {
            pub fn new() -> Self {
                Self {
                    metrics: CvMetricsState::new($operation_id),
                }
            }
        }

        impl Default for $type {
            fn default() -> Self {
                Self::new()
            }
        }

        eidos_core::impl_cv_instrumented_op!($type, $operation_id, paths = $paths);
    };
}

impl_transform_instrumentation!(
    FrameRotator,
    CvOperationId::GeometryFrameRotator,
    ROTATE_PATHS
);
impl_transform_instrumentation!(
    FrameFlipper,
    CvOperationId::GeometryFrameFlipper,
    FLIP_PATHS
);
impl_transform_instrumentation!(
    FrameCropper,
    CvOperationId::GeometryFrameCropper,
    CROP_PATHS
);
