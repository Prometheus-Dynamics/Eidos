//! Quarter turns through lane-square tiles on the shared vector lanes.
//!
//! A tile holds `LANES` source rows of `LANES` pixels, read as `BPP` blocks
//! of `LANES` bytes per row. Luma tiles go from the source rows to the
//! destination rows in one [`U8x::transpose_tile`]; with it the AVX2 luma
//! turns measured 2.2-2.4x faster than through `zip` rounds (Myra 1080p
//! rotate-90 and rotate-270 cells). RGB24 blocks are transposed in
//! registers with [`U8x::transpose`]: register `j` of a transposed block
//! then holds byte `j` of the block in every source row, so the three
//! registers of one source pixel merge into its destination row with
//! `store3`. `rotate_lanes` says where each layout runs.
//!
//! Four-byte pixels move whole instead: their tiles are `LANES / 4` pixels
//! square, one register per source row, transposed as 32-bit groups with
//! [`U8x::transpose_quads`].

use eidos_core::CvBackendKind;
use eidos_frame::vector::{MAX_LANES, TileRows, U8Kernel, U8x, dispatch};

/// Rotates the band of destination rows `dst_y_start..` of luma (`BPP` 1),
/// RGB24 (`BPP` 3) or four-byte (`BPP` 4) pixels through lane tiles and
/// returns the backend, or `None` without writing where the word code is
/// faster. Source rows past the last whole tile take one more tile that
/// overlaps it; band rows past the last whole tile are gathered pixel by
/// pixel.
#[allow(clippy::too_many_arguments)]
pub(super) fn rotate_band<const BPP: usize, const CLOCKWISE: bool>(
    src: &[u8],
    src_stride: usize,
    dst_band: &mut [u8],
    dst_stride: usize,
    src_width: usize,
    src_height: usize,
    dst_y_start: usize,
    band_rows: usize,
) -> Option<CvBackendKind> {
    struct Band<'a, const BPP: usize, const CLOCKWISE: bool> {
        src: &'a [u8],
        src_stride: usize,
        dst: &'a mut [u8],
        dst_stride: usize,
        src_width: usize,
        src_height: usize,
        dst_y_start: usize,
        band_rows: usize,
    }
    impl<const BPP: usize, const CLOCKWISE: bool> U8Kernel for Band<'_, BPP, CLOCKWISE> {
        type Output = bool;
        #[inline(always)]
        fn run<V: U8x>(mut self) -> bool {
            if V::LANES > MAX_LANES {
                return false;
            }
            let lanes = V::LANES;
            let tile_rows = self.band_rows / lanes * lanes;
            let tile_columns = covered_columns(self.src_height, lanes);
            let (whole, overlap) = tile_layout(self.src_height, lanes);
            for local_y in (0..tile_rows).step_by(lanes) {
                for source_y in (0..whole).step_by(lanes) {
                    self.tile::<V>(local_y, source_y);
                }
                if let Some(source_y) = overlap {
                    self.tile::<V>(local_y, source_y);
                }
            }
            gather_tails::<BPP, CLOCKWISE>(
                self.src,
                self.src_stride,
                self.dst,
                self.dst_stride,
                [self.src_width, self.src_height],
                [self.dst_y_start, self.band_rows],
                [tile_rows, tile_columns],
            );
            true
        }
    }
    impl<const BPP: usize, const CLOCKWISE: bool> Band<'_, BPP, CLOCKWISE> {
        /// Rotates the tile of band rows `local_y..local_y + LANES` and source
        /// rows `source_y..source_y + LANES`.
        #[inline(always)]
        fn tile<V: U8x>(&mut self, local_y: usize, source_y: usize) {
            let lanes = V::LANES;
            let dst_y = self.dst_y_start + local_y;
            // The lowest source column the tile reads.
            let source_x = if CLOCKWISE {
                dst_y
            } else {
                self.src_width - dst_y - lanes
            };
            // `blocks[b][j]` holds byte `b * LANES + j` of the tile's pixels
            // in every source row.
            let dst_x = if CLOCKWISE {
                self.src_height - source_y - lanes
            } else {
                source_y
            };
            if BPP == 1 {
                // Clockwise turns read the source rows bottom-up, so each
                // transposed row lands in ascending destination columns;
                // counter-clockwise ones write the band rows bottom-up.
                let (first_source, first_local) = if CLOCKWISE {
                    (source_y + lanes - 1, local_y)
                } else {
                    (source_y, local_y + lanes - 1)
                };
                let (src_step, dst_step) = (step(self.src_stride), step(self.dst_stride));
                V::transpose_tile(
                    self.src,
                    TileRows {
                        first: first_source * self.src_stride + source_x,
                        step: if CLOCKWISE { -src_step } else { src_step },
                    },
                    self.dst,
                    TileRows {
                        first: first_local * self.dst_stride + dst_x,
                        step: if CLOCKWISE { dst_step } else { -dst_step },
                    },
                );
                return;
            }
            let mut blocks = [[V::splat(0); MAX_LANES]; BPP];
            for (block, transposed) in blocks.iter_mut().enumerate() {
                let column = source_x * BPP + block * lanes;
                for (index, row) in transposed[..lanes].iter_mut().enumerate() {
                    // Clockwise turns reverse the source rows, so each
                    // transposed row lands in ascending destination columns.
                    let offset = if CLOCKWISE { lanes - 1 - index } else { index };
                    *row = V::load(&self.src[(source_y + offset) * self.src_stride + column..]);
                }
                V::transpose(transposed);
            }
            for pixel in 0..lanes {
                let local = if CLOCKWISE {
                    local_y + pixel
                } else {
                    local_y + lanes - 1 - pixel
                };
                let dst = &mut self.dst[local * self.dst_stride + dst_x * BPP..];
                let first = BPP * pixel;
                V::store3(
                    [
                        byte(&blocks, first),
                        byte(&blocks, first + 1),
                        byte(&blocks, first + 2),
                    ],
                    dst,
                );
            }
        }
    }
    /// A row stride as a tile row step; strides index slices, so they fit.
    #[inline(always)]
    fn step(stride: usize) -> isize {
        isize::try_from(stride).expect("strides fit isize")
    }
    /// Tile byte `index` of every source row, from the transposed blocks.
    #[inline(always)]
    fn byte<V: U8x, const BPP: usize>(blocks: &[[V; MAX_LANES]; BPP], index: usize) -> V {
        blocks[index / V::LANES][index % V::LANES]
    }
    if !super::super::rotate_lanes(BPP) {
        return None;
    }
    if BPP == 4 {
        return rotate_quad_band::<CLOCKWISE>(
            src,
            src_stride,
            dst_band,
            dst_stride,
            [src_width, src_height],
            [dst_y_start, band_rows],
        );
    }
    let (ran, backend) = dispatch(Band::<BPP, CLOCKWISE> {
        src,
        src_stride,
        dst: dst_band,
        dst_stride,
        src_width,
        src_height,
        dst_y_start,
        band_rows,
    });
    ran.then_some(backend)
}

/// Destination rows per slab of a four-byte band: a slab's 64-byte
/// destination lines (16 KiB) and the source rows of two tiles stay in L1
/// while consecutive tiles fill each line.
const QUAD_SLAB_ROWS: usize = 256;

/// Rotates a band of four-byte pixels through square tiles of `LANES / 4`
/// pixels: one register per source row of a tile, transposed as 32-bit
/// groups by `log2(LANES / 4)` rounds of [`U8x::zip_quads`], so register
/// `j` holds the tile's source column `j` and stores whole as part of a
/// destination row. Within each slab of [`QUAD_SLAB_ROWS`] destination
/// rows it walks source rows outermost, so each source line is used up
/// while it is in L1.
fn rotate_quad_band<const CLOCKWISE: bool>(
    src: &[u8],
    src_stride: usize,
    dst_band: &mut [u8],
    dst_stride: usize,
    [src_width, src_height]: [usize; 2],
    [dst_y_start, band_rows]: [usize; 2],
) -> Option<CvBackendKind> {
    const BPP: usize = 4;
    /// The widest tile side, in pixels.
    const MAX_SIDE: usize = MAX_LANES / BPP;
    struct Band<'a, const CLOCKWISE: bool> {
        src: &'a [u8],
        src_stride: usize,
        dst: &'a mut [u8],
        dst_stride: usize,
        src_size: [usize; 2],
        band: [usize; 2],
    }
    impl<const CLOCKWISE: bool> U8Kernel for Band<'_, CLOCKWISE> {
        type Output = bool;
        #[inline(always)]
        fn run<V: U8x>(self) -> bool {
            let side = V::LANES / BPP;
            if V::LANES > MAX_LANES || side < 2 {
                return false;
            }
            let [src_width, src_height] = self.src_size;
            let [dst_y_start, band_rows] = self.band;
            let tile_rows = band_rows / side * side;
            let tile_columns = covered_columns(src_height, side);
            for slab in (0..tile_rows).step_by(QUAD_SLAB_ROWS) {
                for source_y in tile_starts(src_height, side) {
                    // The destination column of the tile's first pixel.
                    let dst_x = if CLOCKWISE {
                        src_height - source_y - side
                    } else {
                        source_y
                    };
                    for local_y in (slab..tile_rows.min(slab + QUAD_SLAB_ROWS)).step_by(side) {
                        let dst_y = dst_y_start + local_y;
                        let source_x = if CLOCKWISE {
                            dst_y
                        } else {
                            src_width - dst_y - side
                        };
                        let mut rows = [V::splat(0); MAX_SIDE];
                        for (index, row) in rows[..side].iter_mut().enumerate() {
                            // Clockwise turns reverse the source rows, so each
                            // transposed row lands in ascending columns.
                            let offset = if CLOCKWISE { side - 1 - index } else { index };
                            *row = V::load(
                                &self.src[(source_y + offset) * self.src_stride + source_x * BPP..],
                            );
                        }
                        V::transpose_quads(&mut rows);
                        for (pixel, row) in rows[..side].iter().enumerate() {
                            let local = if CLOCKWISE {
                                local_y + pixel
                            } else {
                                local_y + side - 1 - pixel
                            };
                            row.store(&mut self.dst[local * self.dst_stride + dst_x * BPP..]);
                        }
                    }
                }
            }
            gather_tails::<BPP, CLOCKWISE>(
                self.src,
                self.src_stride,
                self.dst,
                self.dst_stride,
                self.src_size,
                self.band,
                [tile_rows, tile_columns],
            );
            true
        }
    }
    let (ran, backend) = dispatch(Band::<CLOCKWISE> {
        src,
        src_stride,
        dst: dst_band,
        dst_stride,
        src_size: [src_width, src_height],
        band: [dst_y_start, band_rows],
    });
    ran.then_some(backend)
}

/// The first source rows of the tiles of a band: whole tiles, then one
/// more ending at the last source row where rows remain, overlapping the
/// previous tile (it rewrites the same bytes) instead of gathering them.
#[inline(always)]
fn tile_starts(src_height: usize, side: usize) -> impl Iterator<Item = usize> {
    let (whole, overlap) = tile_layout(src_height, side);
    (0..whole).step_by(side).chain(overlap)
}

/// The source rows the whole tiles span, and the first source row of the
/// overlapping last tile, if rows remain.
#[inline(always)]
fn tile_layout(src_height: usize, side: usize) -> (usize, Option<usize>) {
    let whole = src_height / side * side;
    let overlap = (whole != src_height && whole != 0).then(|| src_height - side);
    (whole, overlap)
}

/// The source rows [`tile_starts`] covers in the tiled band rows.
#[inline(always)]
fn covered_columns(src_height: usize, side: usize) -> usize {
    if src_height < side { 0 } else { src_height }
}

/// Gathers band rows `tile_rows..` whole, and the destination columns of
/// source rows `tile_columns..` in the tiled rows, pixel by pixel.
#[inline(always)]
fn gather_tails<const BPP: usize, const CLOCKWISE: bool>(
    src: &[u8],
    src_stride: usize,
    dst: &mut [u8],
    dst_stride: usize,
    [src_width, src_height]: [usize; 2],
    [dst_y_start, band_rows]: [usize; 2],
    [tile_rows, tile_columns]: [usize; 2],
) {
    for local_y in 0..band_rows {
        let columns = if local_y >= tile_rows {
            0..src_height
        } else if CLOCKWISE {
            0..src_height - tile_columns
        } else {
            tile_columns..src_height
        };
        let dst_y = dst_y_start + local_y;
        let source_x = if CLOCKWISE {
            dst_y
        } else {
            src_width - 1 - dst_y
        } * BPP;
        for dst_x in columns {
            let source_y = if CLOCKWISE {
                src_height - 1 - dst_x
            } else {
                dst_x
            };
            let source = source_y * src_stride + source_x;
            let at = local_y * dst_stride + dst_x * BPP;
            dst[at..at + BPP].copy_from_slice(&src[source..source + BPP]);
        }
    }
}
