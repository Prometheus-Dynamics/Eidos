//! Quarter turns through lane-square tiles on the shared vector lanes.
//!
//! A tile holds `LANES` source rows of `LANES` pixels, read as `BPP` blocks
//! of `LANES` bytes per row. Each block is transposed as bytes by
//! `log2(LANES)` perfect shuffles: interleaving rows `i` and `i + LANES / 2`
//! with [`U8x::zip`] moves one bit of the row index into the column index
//! per round. Register `j` of a transposed block then holds byte `j` of the
//! block in every source row, so the three registers of one RGB24 source
//! pixel merge into its destination row with `store3`. With native zips
//! (AVX2, NEON) the luma turns measured 1.1-1.15x faster than the 8x8 word
//! transposes on AVX2; `rotate_lanes` says where each layout runs.

use eidos_core::CvBackendKind;
use eidos_frame::vector::{U8Kernel, U8x, dispatch};

/// The widest register, in lanes; tiles are at most this square.
const MAX_LANES: usize = 32;

/// Rotates the band of destination rows `dst_y_start..` of luma (`BPP` 1)
/// or RGB24 (`BPP` 3) pixels through lane tiles and returns the backend, or
/// `None` without writing where the word code is faster. Rows and columns
/// past the last whole tile are gathered pixel by pixel.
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
            let tile_columns = self.src_height / lanes * lanes;
            for local_y in (0..tile_rows).step_by(lanes) {
                for source_y in (0..tile_columns).step_by(lanes) {
                    self.tile::<V>(local_y, source_y);
                }
            }
            self.gather_tails(tile_rows, tile_columns);
            true
        }
    }
    impl<const BPP: usize, const CLOCKWISE: bool> Band<'_, BPP, CLOCKWISE> {
        /// The source column shown in destination row `dst_y`.
        #[inline(always)]
        fn source_x(&self, dst_y: usize) -> usize {
            if CLOCKWISE {
                dst_y
            } else {
                self.src_width - 1 - dst_y
            }
        }

        /// The source row shown in destination column `dst_x`.
        #[inline(always)]
        fn source_y(&self, dst_x: usize) -> usize {
            if CLOCKWISE {
                self.src_height - 1 - dst_x
            } else {
                dst_x
            }
        }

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
            let mut blocks = [[V::splat(0); MAX_LANES]; BPP];
            for (block, transposed) in blocks.iter_mut().enumerate() {
                let column = source_x * BPP + block * lanes;
                for (index, row) in transposed[..lanes].iter_mut().enumerate() {
                    // Clockwise turns reverse the source rows, so each
                    // transposed row lands in ascending destination columns.
                    let offset = if CLOCKWISE { lanes - 1 - index } else { index };
                    *row = V::load(&self.src[(source_y + offset) * self.src_stride + column..]);
                }
                transpose::<V>(transposed);
            }
            let dst_x = if CLOCKWISE {
                self.src_height - source_y - lanes
            } else {
                source_y
            };
            for pixel in 0..lanes {
                let local = if CLOCKWISE {
                    local_y + pixel
                } else {
                    local_y + lanes - 1 - pixel
                };
                let dst = &mut self.dst[local * self.dst_stride + dst_x * BPP..];
                let first = BPP * pixel;
                if BPP == 1 {
                    byte(&blocks, first).store(dst);
                } else {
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

        /// Gathers band rows `tile_rows..` whole, and the destination
        /// columns of source rows `tile_columns..` in the tiled rows.
        fn gather_tails(&mut self, tile_rows: usize, tile_columns: usize) {
            for local_y in 0..self.band_rows {
                let columns = if local_y >= tile_rows {
                    0..self.src_height
                } else if CLOCKWISE {
                    0..self.src_height - tile_columns
                } else {
                    tile_columns..self.src_height
                };
                let source_x = self.source_x(self.dst_y_start + local_y) * BPP;
                for dst_x in columns {
                    let source = self.source_y(dst_x) * self.src_stride + source_x;
                    let dst = local_y * self.dst_stride + dst_x * BPP;
                    self.dst[dst..dst + BPP].copy_from_slice(&self.src[source..source + BPP]);
                }
            }
        }
    }
    /// Tile byte `index` of every source row, from the transposed blocks.
    #[inline(always)]
    fn byte<V: U8x, const BPP: usize>(blocks: &[[V; MAX_LANES]; BPP], index: usize) -> V {
        blocks[index / V::LANES][index % V::LANES]
    }
    /// Transposes `LANES` rows of `LANES` bytes in place.
    #[inline(always)]
    fn transpose<V: U8x>(rows: &mut [V; MAX_LANES]) {
        let lanes = V::LANES;
        for _ in 0..lanes.trailing_zeros() {
            let mut zipped = [V::splat(0); MAX_LANES];
            for index in 0..lanes / 2 {
                let [low, high] = V::zip(rows[index], rows[index + lanes / 2]);
                zipped[2 * index] = low;
                zipped[2 * index + 1] = high;
            }
            *rows = zipped;
        }
    }
    if !super::super::rotate_lanes(BPP) {
        return None;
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
