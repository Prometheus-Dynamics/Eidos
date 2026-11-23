use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

mod lanes;

impl FrameRotator {
    /// Allocates a destination for rotating `src` by `rotation`, with the
    /// source's format, color space and timestamp and the rotated size.
    pub fn allocate_output(
        src: &eidos_core::FrameLease,
        rotation: Rotation,
    ) -> EidosResult<eidos_core::FrameLease> {
        let descriptor = src.descriptor();
        let (width, height) = rotation.output_size(descriptor.width, descriptor.height);
        eidos_frame::allocate_resized_like(src, width, height)
    }

    pub fn apply(&mut self, args: RotateArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            args.dst.descriptor().fourcc,
            CvDimensions::from(&descriptor),
            None,
        );
        finish_transform_metrics(&mut self.metrics, timer, || rotate_frame(args))
    }
}

fn rotate_frame(args: RotateArgs<'_>) -> EidosResult<TransformExecution> {
    validate_compatible_format(args.src, args.dst)?;
    validate_no_alias_if_required(args.src, args.dst)?;
    let readable = validate_readable(args.src)?;
    validate_writable(args.dst)?;
    let src_width = args.src.descriptor().width as usize;
    let src_height = args.src.descriptor().height as usize;
    let expected = args
        .rotation
        .output_size(src_width as u32, src_height as u32);
    let dst_width = args.dst.descriptor().width as usize;
    let dst_height = args.dst.descriptor().height as usize;
    if (dst_width as u32, dst_height as u32) != expected {
        return Err(EidosError::IncompatibleFrames {
            reason: "rotation destination must have the rotated source dimensions",
        });
    }
    let bpp =
        writable_transform_bytes_per_pixel(readable.format_class(), args.src.descriptor().fourcc)?;
    if matches!(args.rotation, Rotation::Rotate90 | Rotation::Rotate270) {
        return rotate_quarter_turn(
            args.src,
            args.dst,
            args.rotation,
            src_width,
            src_height,
            bpp,
        );
    }
    let visible_bytes = src_width.saturating_mul(src_height).saturating_mul(bpp);
    if !crate::helpers::rayon_pays(src_height, visible_bytes, crate::helpers::RowWork::Copy) {
        let backend = transfer_visible_rows_serial(
            args.src, args.dst, src_width, src_height, bpp, true, true,
        )?;
        return Ok(TransformExecution::serial(
            (src_width as u64).saturating_mul(src_height as u64),
            bpp,
        )
        .with_backend(backend));
    }
    let src_rows = args.src.visible_rows(0)?;
    let (rows, backend) =
        eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
            crate::helpers::for_each_row(args.dst, true, |dy, dst_row| {
                if matches!(args.rotation, Rotation::Rotate180) {
                    let sy = src_height - 1 - dy;
                    let src_row = src_rows.row(sy).ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "rotate source row is outside frame data",
                    })?;
                    let row_len = src_width.saturating_mul(bpp);
                    if let (Some(src), Some(dst)) =
                        (src_row.data().get(..row_len), dst_row.get_mut(..row_len))
                    {
                        let backend = reverse_row(src, dst, bpp);
                        eidos_frame::backend_tally::note(backend, src_width);
                        return Ok(());
                    }
                }
                for dx in 0..dst_width {
                    let (sx, sy) = match args.rotation {
                        Rotation::Rotate90 => (dy, src_height - 1 - dx),
                        Rotation::Rotate180 => (src_width - 1 - dx, src_height - 1 - dy),
                        Rotation::Rotate270 => (src_width - 1 - dy, dx),
                    };
                    let src_row = src_rows.row(sy).ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "rotate source row is outside frame data",
                    })?;
                    copy_pixel(src_row.data(), dst_row, sx, dx, bpp, "rotate")?;
                }
                Ok(())
            })
        });
    Ok(TransformExecution::from_row_report(
        rows?,
        (src_width as u64).saturating_mul(src_height as u64),
        bpp,
    )
    .with_backend(backend))
}

const QUARTER_TURN_BAND_ROWS: usize = 32;

fn rotate_quarter_turn(
    src: &eidos_core::FrameLease,
    dst: &mut eidos_core::FrameLease,
    rotation: Rotation,
    src_width: usize,
    src_height: usize,
    bytes_per_pixel: usize,
) -> EidosResult<TransformExecution> {
    let src_row_bytes =
        src_width
            .checked_mul(bytes_per_pixel)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "quarter-turn source row byte count overflowed",
            })?;
    let dst_row_bytes =
        src_height
            .checked_mul(bytes_per_pixel)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "quarter-turn destination row byte count overflowed",
            })?;
    let src_shape = src.plane_shape(0)?;
    let dst_shape = dst.plane_shape(0)?;
    if src_shape.height != src_height
        || src_shape.row_bytes != src_row_bytes
        || dst_shape.height != src_width
        || dst_shape.row_bytes != dst_row_bytes
    {
        return Err(EidosError::InvalidFrameLayout {
            reason: "quarter-turn plane shape does not match the frame descriptor".to_owned(),
        });
    }
    let src_span = visible_plane_span(
        src_shape.height,
        src_shape.row_bytes,
        src_shape.stride,
        "quarter-turn source plane span overflowed",
    )?;
    let dst_span = visible_plane_span(
        dst_shape.height,
        dst_shape.row_bytes,
        dst_shape.stride,
        "quarter-turn destination plane span overflowed",
    )?;

    // Materialize owned destination storage and validate the full visible
    // layout before splitting its plane into independently writable bands.
    let _ = dst.visible_rows_mut(0)?;
    let src_planes = src.planes();
    let src_data = src_planes
        .first()
        .and_then(|plane| plane.data().get(..src_span))
        .ok_or_else(|| EidosError::InvalidFrameLayout {
            reason: "quarter-turn source plane is shorter than its visible span".to_owned(),
        })?;
    let dst_mutability = dst.mutability();
    let mut dst_write = dst.write().ok_or(EidosError::FrameNotWritable {
        mutability: dst_mutability,
    })?;
    let dst_plane = dst_write
        .plane(0)
        .ok_or_else(|| EidosError::InvalidFrameLayout {
            reason: "quarter-turn destination plane is missing".to_owned(),
        })?;
    let dst_data =
        dst_plane
            .data
            .get_mut(..dst_span)
            .ok_or_else(|| EidosError::InvalidFrameLayout {
                reason: "quarter-turn destination plane is shorter than its visible span"
                    .to_owned(),
            })?;

    let ((used_rayon, worker_threads), backend) =
        eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
            match (bytes_per_pixel, rotation) {
                (1, Rotation::Rotate90) => rotate_quarter_turn_layout::<1, true>(
                    src_data,
                    src_shape.stride,
                    dst_data,
                    dst_shape.stride,
                    src_width,
                    src_height,
                ),
                (1, Rotation::Rotate270) => rotate_quarter_turn_layout::<1, false>(
                    src_data,
                    src_shape.stride,
                    dst_data,
                    dst_shape.stride,
                    src_width,
                    src_height,
                ),
                (3, Rotation::Rotate90) => rotate_quarter_turn_layout::<3, true>(
                    src_data,
                    src_shape.stride,
                    dst_data,
                    dst_shape.stride,
                    src_width,
                    src_height,
                ),
                (3, Rotation::Rotate270) => rotate_quarter_turn_layout::<3, false>(
                    src_data,
                    src_shape.stride,
                    dst_data,
                    dst_shape.stride,
                    src_width,
                    src_height,
                ),
                (4, Rotation::Rotate90) => rotate_quarter_turn_layout::<4, true>(
                    src_data,
                    src_shape.stride,
                    dst_data,
                    dst_shape.stride,
                    src_width,
                    src_height,
                ),
                (4, Rotation::Rotate270) => rotate_quarter_turn_layout::<4, false>(
                    src_data,
                    src_shape.stride,
                    dst_data,
                    dst_shape.stride,
                    src_width,
                    src_height,
                ),
                _ => unreachable!("quarter-turn dispatch only accepts supported direct layouts"),
            }
        });

    let pixels = (src_width as u64).saturating_mul(src_height as u64);
    #[cfg(feature = "rayon")]
    if used_rayon {
        return Ok(
            TransformExecution::rayon(pixels, bytes_per_pixel, worker_threads)
                .with_backend(backend),
        );
    }
    let _ = (used_rayon, worker_threads);
    Ok(TransformExecution::serial(pixels, bytes_per_pixel).with_backend(backend))
}

fn visible_plane_span(
    rows: usize,
    row_bytes: usize,
    stride: usize,
    overflow_reason: &'static str,
) -> EidosResult<usize> {
    if rows == 0 || row_bytes == 0 {
        return Ok(0);
    }
    if stride < row_bytes {
        return Err(EidosError::InvalidFrameLayout {
            reason: "quarter-turn plane stride is shorter than its visible row".to_owned(),
        });
    }
    (rows - 1)
        .checked_mul(stride)
        .and_then(|prefix| prefix.checked_add(row_bytes))
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: overflow_reason,
        })
}

fn rotate_quarter_turn_layout<const BYTES_PER_PIXEL: usize, const CLOCKWISE: bool>(
    src: &[u8],
    src_stride: usize,
    dst: &mut [u8],
    dst_stride: usize,
    src_width: usize,
    src_height: usize,
) -> (bool, usize) {
    let band_bytes = QUARTER_TURN_BAND_ROWS.saturating_mul(dst_stride);
    let band_count = src_width.div_ceil(QUARTER_TURN_BAND_ROWS);
    let visible_bytes = src_width
        .saturating_mul(src_height)
        .saturating_mul(BYTES_PER_PIXEL);

    #[cfg(feature = "rayon")]
    // Tile transposes, not plain copies: they pay on Rayon well below the
    // bandwidth-bound gate (VGA RGB24 turns 2.6x on four workers).
    if crate::helpers::rayon_pays(src_width, visible_bytes, crate::helpers::RowWork::Light) {
        use rayon::prelude::*;

        let tally = eidos_frame::backend_tally::capture();
        // Four-byte lane tiles sweep a worker's share of destination rows
        // as wide bands, as the serial turn sweeps the whole frame.
        if BYTES_PER_PIXEL == 4 && super::rotate_lanes(4) {
            let band_rows = crate::helpers::rayon_band_rows(src_width, QUARTER_TURN_BAND_ROWS);
            dst.par_chunks_mut(band_rows.saturating_mul(dst_stride))
                .enumerate()
                .for_each(|(band_index, band)| {
                    let dst_y_start = band_index * band_rows;
                    let rows = band_rows.min(src_width - dst_y_start);
                    tally.run(|| {
                        if let Some(backend) = lanes::rotate_band::<BYTES_PER_PIXEL, CLOCKWISE>(
                            src,
                            src_stride,
                            band,
                            dst_stride,
                            src_width,
                            src_height,
                            dst_y_start,
                            rows,
                        ) {
                            eidos_frame::backend_tally::note(backend, rows * src_height);
                            return;
                        }
                        let first = dst_y_start / QUARTER_TURN_BAND_ROWS;
                        for (index, band) in band.chunks_mut(band_bytes).enumerate() {
                            rotate_quarter_turn_dispatched_band::<BYTES_PER_PIXEL, CLOCKWISE>(
                                src,
                                src_stride,
                                band,
                                dst_stride,
                                src_width,
                                src_height,
                                first + index,
                            );
                        }
                    });
                });
            return (true, rayon::current_num_threads());
        }
        dst.par_chunks_mut(band_bytes)
            .take(band_count)
            .enumerate()
            .for_each(|(band_index, band)| {
                tally.run(|| {
                    rotate_quarter_turn_dispatched_band::<BYTES_PER_PIXEL, CLOCKWISE>(
                        src, src_stride, band, dst_stride, src_width, src_height, band_index,
                    );
                });
            });
        return (true, rayon::current_num_threads());
    }

    let _ = visible_bytes;
    // Serial four-byte lane tiles sweep each block of source rows across the
    // whole frame as one band: each source line is read once, in order, and
    // a destination line fills over two consecutive blocks. That measured
    // 1.12-1.2x faster than 32-row bands (1080p RGBA turns on AVX2); luma
    // tied and RGB24 measured 0.9x, so those keep their bands.
    if BYTES_PER_PIXEL == 4
        && let Some(backend) = lanes::rotate_band::<BYTES_PER_PIXEL, CLOCKWISE>(
            src, src_stride, dst, dst_stride, src_width, src_height, 0, src_width,
        )
    {
        eidos_frame::backend_tally::note(backend, src_width * src_height);
        return (false, 1);
    }
    if CLOCKWISE || BYTES_PER_PIXEL == 4 {
        for (band_index, band) in dst.chunks_mut(band_bytes).take(band_count).enumerate() {
            rotate_quarter_turn_dispatched_band::<BYTES_PER_PIXEL, CLOCKWISE>(
                src, src_stride, band, dst_stride, src_width, src_height, band_index,
            );
        }
    } else {
        // Counter-clockwise luma/RGB24 output bands map to source columns in
        // reverse. Visiting their disjoint destination bands backwards
        // restores forward source traversal. Four-byte pixels instead keep
        // forward destination traversal; their wider sequential stores are
        // more valuable than advancing the sparse source columns forward.
        for (band_index, band) in dst
            .chunks_mut(band_bytes)
            .take(band_count)
            .enumerate()
            .rev()
        {
            rotate_quarter_turn_dispatched_band::<BYTES_PER_PIXEL, CLOCKWISE>(
                src, src_stride, band, dst_stride, src_width, src_height, band_index,
            );
        }
    }
    (false, 1)
}

#[inline]
fn rotate_quarter_turn_dispatched_band<const BYTES_PER_PIXEL: usize, const CLOCKWISE: bool>(
    src: &[u8],
    src_stride: usize,
    dst_band: &mut [u8],
    dst_stride: usize,
    src_width: usize,
    src_height: usize,
    band_index: usize,
) {
    if matches!(BYTES_PER_PIXEL, 1 | 3 | 4) {
        let dst_y_start = band_index * QUARTER_TURN_BAND_ROWS;
        let band_rows = (src_width - dst_y_start).min(QUARTER_TURN_BAND_ROWS);
        if let Some(backend) = lanes::rotate_band::<BYTES_PER_PIXEL, CLOCKWISE>(
            src,
            src_stride,
            dst_band,
            dst_stride,
            src_width,
            src_height,
            dst_y_start,
            band_rows,
        ) {
            eidos_frame::backend_tally::note(backend, band_rows * src_height);
            return;
        }
    }
    if BYTES_PER_PIXEL == 1 {
        rotate_luma_quarter_turn_band::<CLOCKWISE>(
            src, src_stride, dst_band, dst_stride, src_width, src_height, band_index,
        );
    } else if BYTES_PER_PIXEL == 3 {
        rotate_three_byte_quarter_turn_band::<CLOCKWISE>(
            src, src_stride, dst_band, dst_stride, src_width, src_height, band_index,
        );
    } else if BYTES_PER_PIXEL == 4 {
        rotate_four_byte_quarter_turn_band::<CLOCKWISE>(
            src, src_stride, dst_band, dst_stride, src_width, src_height, band_index,
        );
    } else {
        rotate_quarter_turn_band::<BYTES_PER_PIXEL, CLOCKWISE>(
            src, src_stride, dst_band, dst_stride, src_width, src_height, band_index,
        );
    }
}

/// Source rows per cache block in the paired luma quarter-turn.
const LUMA_SOURCE_BLOCK_ROWS: usize = 128;

/// Transposes complete 8x8 luma tiles in one word per source and destination
/// row. The scalar byte-gather tail only covers incomplete tiles.
#[inline]
#[allow(unsafe_code)]
fn rotate_luma_quarter_turn_band<const CLOCKWISE: bool>(
    src: &[u8],
    src_stride: usize,
    dst_band: &mut [u8],
    dst_stride: usize,
    src_width: usize,
    src_height: usize,
    band_index: usize,
) {
    const WORD_PIXELS: usize = core::mem::size_of::<u64>();
    const PAIRED_TILE_PIXELS: usize = WORD_PIXELS * 2;

    let dst_y_start = band_index * QUARTER_TURN_BAND_ROWS;
    let band_rows = (src_width - dst_y_start).min(QUARTER_TURN_BAND_ROWS);
    let full_band_rows = band_rows / WORD_PIXELS * WORD_PIXELS;
    let paired_band_rows = band_rows / PAIRED_TILE_PIXELS * PAIRED_TILE_PIXELS;
    let full_source_rows = src_height / WORD_PIXELS * WORD_PIXELS;

    if paired_band_rows != 0 && full_source_rows != 0 {
        // Every paired tile reads 16 bytes from source rows below
        // `full_source_rows` at columns inside `0..src_width`, and writes 8
        // bytes at columns inside `0..src_height` of band rows below
        // `paired_band_rows`. These two checks bound all of those accesses.
        assert!(
            (full_source_rows - 1) * src_stride + src_width <= src.len()
                && (paired_band_rows - 1) * dst_stride + src_height <= dst_band.len(),
            "quarter-turn luma band exceeds its validated plane spans"
        );
        // Blocking the source rows keeps each block's 16-byte strips resident
        // across the band's column pairs instead of streaming the whole
        // source height once per pair.
        for block_start in (0..full_source_rows).step_by(LUMA_SOURCE_BLOCK_ROWS) {
            let block_end = (block_start + LUMA_SOURCE_BLOCK_ROWS).min(full_source_rows);
            for local_y_start in (0..paired_band_rows).step_by(PAIRED_TILE_PIXELS) {
                let destination_y = dst_y_start + local_y_start;
                let source_x_start = if CLOCKWISE {
                    destination_y
                } else {
                    src_width - destination_y - PAIRED_TILE_PIXELS
                };
                for source_y_start in (block_start..block_end).step_by(WORD_PIXELS) {
                    let destination_x = if CLOCKWISE {
                        src_height - source_y_start - WORD_PIXELS
                    } else {
                        source_y_start
                    };
                    // SAFETY: the assertion above bounds the source rows,
                    // source columns, band rows and destination columns this
                    // tile touches.
                    unsafe {
                        rotate_luma_tile_pair_unchecked::<CLOCKWISE>(
                            src,
                            src_stride,
                            source_y_start,
                            source_x_start,
                            dst_band,
                            dst_stride,
                            local_y_start,
                            destination_x,
                        );
                    }
                }
            }
        }
    }

    // An odd final 8-row tile still uses the single-word loader. This keeps
    // arbitrary widths fully tiled rather than sending a wide tail through
    // the scalar pixel gather.
    if full_band_rows != paired_band_rows {
        let local_y_start = paired_band_rows;
        let destination_y = dst_y_start + local_y_start;
        let source_x_start = if CLOCKWISE {
            destination_y
        } else {
            src_width - destination_y - WORD_PIXELS
        };
        for source_y_start in (0..full_source_rows).step_by(WORD_PIXELS) {
            let transposed = load_transposed_luma_tile::<CLOCKWISE>(
                src,
                src_stride,
                source_y_start,
                source_x_start,
            );
            let destination_x = if CLOCKWISE {
                src_height - source_y_start - WORD_PIXELS
            } else {
                source_y_start
            };
            store_transposed_luma_tile::<CLOCKWISE>(
                transposed,
                dst_band,
                dst_stride,
                local_y_start,
                destination_x,
            );
        }
    }

    // Complete source-row and destination-row tails. These regions do not
    // overlap, so every remaining pixel is written exactly once.
    for local_y in 0..band_rows {
        let destination_x_range = if local_y >= full_band_rows {
            0..src_height
        } else if CLOCKWISE {
            0..src_height - full_source_rows
        } else {
            full_source_rows..src_height
        };
        let destination_y = dst_y_start + local_y;
        let source_x = if CLOCKWISE {
            destination_y
        } else {
            src_width - 1 - destination_y
        };
        let destination_row_start = local_y * dst_stride;
        for destination_x in destination_x_range {
            let source_y = if CLOCKWISE {
                src_height - 1 - destination_x
            } else {
                destination_x
            };
            dst_band[destination_row_start + destination_x] = src[source_y * src_stride + source_x];
        }
    }
}

#[inline(always)]
fn store_transposed_luma_tile<const CLOCKWISE: bool>(
    transposed: [u64; 8],
    dst_band: &mut [u8],
    dst_stride: usize,
    local_y_start: usize,
    destination_x: usize,
) {
    for local_y in 0..8 {
        let output = if CLOCKWISE {
            transposed[7 - local_y]
        } else {
            transposed[local_y]
        };
        let destination_start = (local_y_start + local_y) * dst_stride + destination_x;
        dst_band[destination_start..destination_start + 8].copy_from_slice(&output.to_le_bytes());
    }
}

/// Rotates one 16-column by 8-row source tile into 16 destination rows.
///
/// # Safety
///
/// Source rows `source_y_start..source_y_start + 8` must hold bytes
/// `source_x_start..source_x_start + 16` inside `src`, and band rows
/// `local_y_start..local_y_start + 16` must hold bytes
/// `destination_x..destination_x + 8` inside `dst_band`.
#[inline(always)]
#[allow(unsafe_code, clippy::too_many_arguments)]
unsafe fn rotate_luma_tile_pair_unchecked<const CLOCKWISE: bool>(
    src: &[u8],
    src_stride: usize,
    source_y_start: usize,
    source_x_start: usize,
    dst_band: &mut [u8],
    dst_stride: usize,
    local_y_start: usize,
    destination_x: usize,
) {
    let mut lower_columns = [0u64; 8];
    let mut upper_columns = [0u64; 8];
    for row_offset in 0..8 {
        let source_row_offset = if CLOCKWISE {
            row_offset
        } else {
            7 - row_offset
        };
        let start = (source_y_start + source_row_offset) * src_stride + source_x_start;
        // SAFETY: the caller guarantees `start..start + 16` is inside `src`.
        let source_word =
            u128::from_le(unsafe { src.as_ptr().add(start).cast::<u128>().read_unaligned() });
        lower_columns[row_offset] = source_word as u64;
        upper_columns[row_offset] = (source_word >> 64) as u64;
    }
    let (lower_columns, upper_columns) = (
        transpose_luma_8x8(lower_columns),
        transpose_luma_8x8(upper_columns),
    );
    let (first_tile, second_tile) = if CLOCKWISE {
        (lower_columns, upper_columns)
    } else {
        (upper_columns, lower_columns)
    };
    let destination = dst_band.as_mut_ptr();
    for local_y in 0..8 {
        let (first, second) = if CLOCKWISE {
            (first_tile[7 - local_y], second_tile[7 - local_y])
        } else {
            (first_tile[local_y], second_tile[local_y])
        };
        let first_start = (local_y_start + local_y) * dst_stride + destination_x;
        let second_start = first_start + 8 * dst_stride;
        // SAFETY: the caller guarantees 8 bytes at `destination_x` in band
        // rows `local_y_start..local_y_start + 16` are inside `dst_band`.
        unsafe {
            destination
                .add(first_start)
                .cast::<u64>()
                .write_unaligned(first.to_le());
            destination
                .add(second_start)
                .cast::<u64>()
                .write_unaligned(second.to_le());
        }
    }
}

#[inline(always)]
fn load_transposed_luma_tile<const CLOCKWISE: bool>(
    src: &[u8],
    src_stride: usize,
    source_y_start: usize,
    source_x_start: usize,
) -> [u64; 8] {
    const WORD_PIXELS: usize = core::mem::size_of::<u64>();
    let mut source_rows = [0u64; WORD_PIXELS];
    for (row_offset, source_word) in source_rows.iter_mut().enumerate() {
        let source_row_offset = if CLOCKWISE {
            row_offset
        } else {
            WORD_PIXELS - 1 - row_offset
        };
        let start = (source_y_start + source_row_offset) * src_stride + source_x_start;
        *source_word = u64::from_le_bytes(
            src[start..start + WORD_PIXELS]
                .try_into()
                .expect("validated luma transpose word"),
        );
    }
    transpose_luma_8x8(source_rows)
}

/// A 4x4 RGB24 tile is held as four 96-bit row values. Packing one complete
/// destination row at a time avoids the per-pixel slice copies that otherwise
/// dominate packed quarter-turns.
#[inline]
fn rotate_three_byte_quarter_turn_band<const CLOCKWISE: bool>(
    src: &[u8],
    src_stride: usize,
    dst_band: &mut [u8],
    dst_stride: usize,
    src_width: usize,
    src_height: usize,
    band_index: usize,
) {
    const TILE_PIXELS: usize = 4;
    const BYTES_PER_PIXEL: usize = 3;
    const TILE_BYTES: usize = TILE_PIXELS * BYTES_PER_PIXEL;

    let dst_y_start = band_index * QUARTER_TURN_BAND_ROWS;
    let band_rows = (src_width - dst_y_start).min(QUARTER_TURN_BAND_ROWS);
    let full_band_rows = band_rows / TILE_PIXELS * TILE_PIXELS;
    let full_source_rows = src_height / TILE_PIXELS * TILE_PIXELS;

    for local_y_start in (0..full_band_rows).step_by(TILE_PIXELS) {
        let destination_y = dst_y_start + local_y_start;
        let source_x_start = if CLOCKWISE {
            destination_y
        } else {
            src_width - destination_y - TILE_PIXELS
        };
        let source_x_byte = source_x_start * BYTES_PER_PIXEL;
        for source_y_start in (0..full_source_rows).step_by(TILE_PIXELS) {
            let mut source_rows = [0u128; TILE_PIXELS];
            for (row_offset, source_word) in source_rows.iter_mut().enumerate() {
                let source_row_offset = if CLOCKWISE {
                    TILE_PIXELS - 1 - row_offset
                } else {
                    row_offset
                };
                let start = (source_y_start + source_row_offset) * src_stride + source_x_byte;
                let source_tile_row = &src[start..start + TILE_BYTES];
                let low = u64::from_le_bytes(
                    source_tile_row[..8]
                        .try_into()
                        .expect("validated RGB24 transpose low word"),
                );
                let high = u32::from_le_bytes(
                    source_tile_row[8..]
                        .try_into()
                        .expect("validated RGB24 transpose high word"),
                );
                *source_word = u128::from(low) | (u128::from(high) << 64);
            }

            let destination_x = if CLOCKWISE {
                src_height - source_y_start - TILE_PIXELS
            } else {
                source_y_start
            };
            let destination_start = destination_x * BYTES_PER_PIXEL;
            let destination_rows = dst_band[local_y_start * dst_stride..]
                .chunks_mut(dst_stride)
                .take(TILE_PIXELS);
            for (local_y, destination_row) in destination_rows.enumerate() {
                let source_column = if CLOCKWISE {
                    local_y
                } else {
                    TILE_PIXELS - 1 - local_y
                };
                let output = transpose_three_byte_column(source_rows, source_column);
                let output_bytes = output.to_le_bytes();
                destination_row[destination_start..destination_start + TILE_BYTES]
                    .copy_from_slice(&output_bytes[..TILE_BYTES]);
            }
        }
    }

    for local_y in 0..band_rows {
        let destination_x_range = if local_y >= full_band_rows {
            0..src_height
        } else if CLOCKWISE {
            0..src_height - full_source_rows
        } else {
            full_source_rows..src_height
        };
        let destination_y = dst_y_start + local_y;
        let source_x = if CLOCKWISE {
            destination_y
        } else {
            src_width - 1 - destination_y
        };
        let source_x_byte = source_x * BYTES_PER_PIXEL;
        let destination_row_start = local_y * dst_stride;
        for destination_x in destination_x_range {
            let source_y = if CLOCKWISE {
                src_height - 1 - destination_x
            } else {
                destination_x
            };
            let source_start = source_y * src_stride + source_x_byte;
            let destination_start = destination_row_start + destination_x * BYTES_PER_PIXEL;
            dst_band[destination_start..destination_start + BYTES_PER_PIXEL]
                .copy_from_slice(&src[source_start..source_start + BYTES_PER_PIXEL]);
        }
    }
}

#[inline(always)]
fn transpose_three_byte_column(rows: [u128; 4], column: usize) -> u128 {
    const PIXEL_MASK: u128 = 0x00ff_ffff;
    let shift = column * 24;
    ((rows[0] >> shift) & PIXEL_MASK)
        | (((rows[1] >> shift) & PIXEL_MASK) << 24)
        | (((rows[2] >> shift) & PIXEL_MASK) << 48)
        | (((rows[3] >> shift) & PIXEL_MASK) << 72)
}

/// Four packed bytes form one scalar lane. A 4x4 tile therefore fits in four
/// `u128` source words and four `u128` destination words while channel order
/// inside every pixel remains untouched.
#[inline]
#[allow(unsafe_code)]
fn rotate_four_byte_quarter_turn_band<const CLOCKWISE: bool>(
    src: &[u8],
    src_stride: usize,
    dst_band: &mut [u8],
    dst_stride: usize,
    src_width: usize,
    src_height: usize,
    band_index: usize,
) {
    const TILE_PIXELS: usize = 4;
    const BYTES_PER_PIXEL: usize = 4;

    let dst_y_start = band_index * QUARTER_TURN_BAND_ROWS;
    let band_rows = (src_width - dst_y_start).min(QUARTER_TURN_BAND_ROWS);
    let full_band_rows = band_rows / TILE_PIXELS * TILE_PIXELS;
    let full_source_rows = src_height / TILE_PIXELS * TILE_PIXELS;

    if full_band_rows != 0 && full_source_rows != 0 {
        // Every tile reads 16 bytes from source rows below
        // `full_source_rows` inside each row's `src_width` pixels, and writes
        // 16 bytes inside the `src_height` pixels of band rows below
        // `full_band_rows`. These two checks bound all of those accesses.
        assert!(
            (full_source_rows - 1) * src_stride + src_width * BYTES_PER_PIXEL <= src.len()
                && (full_band_rows - 1) * dst_stride + src_height * BYTES_PER_PIXEL
                    <= dst_band.len(),
            "quarter-turn four-byte band exceeds its validated plane spans"
        );
        let source = src.as_ptr();
        let destination = dst_band.as_mut_ptr();
        // Source rows outer: each block of four source rows is read once
        // for every tile of the band, while its lines are still in L1.
        for source_y_start in (0..full_source_rows).step_by(TILE_PIXELS) {
            let destination_x = if CLOCKWISE {
                src_height - source_y_start - TILE_PIXELS
            } else {
                source_y_start
            };
            let destination_start = destination_x * BYTES_PER_PIXEL;
            for local_y_start in (0..full_band_rows).step_by(TILE_PIXELS) {
                let destination_y = dst_y_start + local_y_start;
                let source_x_start = if CLOCKWISE {
                    destination_y
                } else {
                    src_width - destination_y - TILE_PIXELS
                };
                let source_x_byte = source_x_start * BYTES_PER_PIXEL;
                let mut source_rows = [0u128; TILE_PIXELS];
                for (row_offset, source_word) in source_rows.iter_mut().enumerate() {
                    let source_row_offset = if CLOCKWISE {
                        row_offset
                    } else {
                        TILE_PIXELS - 1 - row_offset
                    };
                    let start = (source_y_start + source_row_offset) * src_stride + source_x_byte;
                    // SAFETY: the assertion above bounds this source row
                    // and its 16 bytes at `source_x_byte`.
                    *source_word =
                        u128::from_le(unsafe { source.add(start).cast::<u128>().read_unaligned() });
                }
                let transposed = transpose_four_byte_4x4(source_rows);
                for local_y in 0..TILE_PIXELS {
                    let output = if CLOCKWISE {
                        transposed[TILE_PIXELS - 1 - local_y]
                    } else {
                        transposed[local_y]
                    };
                    let start = (local_y_start + local_y) * dst_stride + destination_start;
                    // SAFETY: the assertion above bounds this band row
                    // and its 16 bytes at `destination_start`.
                    unsafe {
                        destination
                            .add(start)
                            .cast::<u128>()
                            .write_unaligned(output.to_le());
                    }
                }
            }
        }
    }

    for local_y in 0..band_rows {
        let destination_x_range = if local_y >= full_band_rows {
            0..src_height
        } else if CLOCKWISE {
            0..src_height - full_source_rows
        } else {
            full_source_rows..src_height
        };
        let destination_y = dst_y_start + local_y;
        let source_x = if CLOCKWISE {
            destination_y
        } else {
            src_width - 1 - destination_y
        };
        let source_x_byte = source_x * BYTES_PER_PIXEL;
        let destination_row_start = local_y * dst_stride;
        for destination_x in destination_x_range {
            let source_y = if CLOCKWISE {
                src_height - 1 - destination_x
            } else {
                destination_x
            };
            let source_start = source_y * src_stride + source_x_byte;
            let destination_start = destination_row_start + destination_x * BYTES_PER_PIXEL;
            dst_band[destination_start..destination_start + BYTES_PER_PIXEL]
                .copy_from_slice(&src[source_start..source_start + BYTES_PER_PIXEL]);
        }
    }
}

#[inline(always)]
fn transpose_four_byte_4x4(mut rows: [u128; 4]) -> [u128; 4] {
    transpose_four_byte_swap(
        &mut rows,
        0,
        2,
        64,
        0x0000_0000_0000_0000_ffff_ffff_ffff_ffff,
    );
    transpose_four_byte_swap(
        &mut rows,
        1,
        3,
        64,
        0x0000_0000_0000_0000_ffff_ffff_ffff_ffff,
    );
    transpose_four_byte_swap(
        &mut rows,
        0,
        1,
        32,
        0x0000_0000_ffff_ffff_0000_0000_ffff_ffff,
    );
    transpose_four_byte_swap(
        &mut rows,
        2,
        3,
        32,
        0x0000_0000_ffff_ffff_0000_0000_ffff_ffff,
    );
    rows
}

#[inline(always)]
fn transpose_four_byte_swap(
    rows: &mut [u128; 4],
    left_index: usize,
    right_index: usize,
    shift: u32,
    mask: u128,
) {
    let left = rows[left_index];
    let right = rows[right_index];
    let exchanged = (left ^ (right >> shift)) & mask;
    rows[left_index] = left ^ exchanged;
    rows[right_index] = right ^ (exchanged << shift);
}

#[inline(always)]
fn transpose_luma_8x8(mut rows: [u64; 8]) -> [u64; 8] {
    transpose_luma_swap(&mut rows, 0, 4, 32, 0x0000_0000_ffff_ffff);
    transpose_luma_swap(&mut rows, 1, 5, 32, 0x0000_0000_ffff_ffff);
    transpose_luma_swap(&mut rows, 2, 6, 32, 0x0000_0000_ffff_ffff);
    transpose_luma_swap(&mut rows, 3, 7, 32, 0x0000_0000_ffff_ffff);

    transpose_luma_swap(&mut rows, 0, 2, 16, 0x0000_ffff_0000_ffff);
    transpose_luma_swap(&mut rows, 1, 3, 16, 0x0000_ffff_0000_ffff);
    transpose_luma_swap(&mut rows, 4, 6, 16, 0x0000_ffff_0000_ffff);
    transpose_luma_swap(&mut rows, 5, 7, 16, 0x0000_ffff_0000_ffff);

    transpose_luma_swap(&mut rows, 0, 1, 8, 0x00ff_00ff_00ff_00ff);
    transpose_luma_swap(&mut rows, 2, 3, 8, 0x00ff_00ff_00ff_00ff);
    transpose_luma_swap(&mut rows, 4, 5, 8, 0x00ff_00ff_00ff_00ff);
    transpose_luma_swap(&mut rows, 6, 7, 8, 0x00ff_00ff_00ff_00ff);
    rows
}

#[inline(always)]
fn transpose_luma_swap(
    rows: &mut [u64; 8],
    left_index: usize,
    right_index: usize,
    shift: u32,
    mask: u64,
) {
    let left = rows[left_index];
    let right = rows[right_index];
    let exchanged = (left ^ (right >> shift)) & mask;
    rows[left_index] = left ^ exchanged;
    rows[right_index] = right ^ (exchanged << shift);
}

#[inline]
fn rotate_quarter_turn_band<const BYTES_PER_PIXEL: usize, const CLOCKWISE: bool>(
    src: &[u8],
    src_stride: usize,
    dst_band: &mut [u8],
    dst_stride: usize,
    src_width: usize,
    src_height: usize,
    band_index: usize,
) {
    let dst_y_start = band_index * QUARTER_TURN_BAND_ROWS;
    let band_rows = (src_width - dst_y_start).min(QUARTER_TURN_BAND_ROWS);
    let source_x_start = if CLOCKWISE {
        dst_y_start
    } else {
        src_width - dst_y_start - band_rows
    };
    let source_start_byte = source_x_start * BYTES_PER_PIXEL;
    let source_end_byte = source_start_byte + band_rows * BYTES_PER_PIXEL;

    for dst_x in 0..src_height {
        let source_y = if CLOCKWISE {
            src_height - 1 - dst_x
        } else {
            dst_x
        };
        let source_row_start = source_y * src_stride;
        let source_pixels = src
            [source_row_start + source_start_byte..source_row_start + source_end_byte]
            .chunks_exact(BYTES_PER_PIXEL);
        let destination_rows = dst_band.chunks_mut(dst_stride).take(band_rows);
        let destination_start = dst_x * BYTES_PER_PIXEL;

        if CLOCKWISE {
            for (destination_row, source_pixel) in destination_rows.zip(source_pixels) {
                destination_row[destination_start..destination_start + BYTES_PER_PIXEL]
                    .copy_from_slice(source_pixel);
            }
        } else {
            for (destination_row, source_pixel) in destination_rows.zip(source_pixels.rev()) {
                destination_row[destination_start..destination_start + BYTES_PER_PIXEL]
                    .copy_from_slice(source_pixel);
            }
        }
    }
}
