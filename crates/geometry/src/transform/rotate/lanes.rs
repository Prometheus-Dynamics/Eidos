//! Luma quarter turns through lane-square tiles on the shared vector lanes.
//!
//! A tile of `LANES` source rows is transposed by `log2(LANES)` perfect
//! shuffles: interleaving rows `i` and `i + LANES / 2` with
//! [`U8x::store2`] and reloading moves one bit of the row index into the
//! column index per round. Where `store2` is a native zip (AVX2, NEON) this
//! measured 1.1-1.15x faster than the 8x8 word transposes on AVX2; through
//! the `wide` and portable merges it was 1.6x slower, so those backends keep
//! the word code.

use eidos_core::CvBackendKind;
use eidos_frame::vector::{U8Kernel, U8x, dispatch};

/// The widest register, in lanes; tiles are at most this square.
const MAX_LANES: usize = 32;

/// Rotates the luma band of destination rows `dst_y_start..` through lane
/// tiles and returns the backend, or `None` without writing where the word
/// code is faster. Rows and columns past the last whole tile are gathered
/// pixel by pixel.
#[allow(clippy::too_many_arguments)]
pub(super) fn rotate_luma_band<const CLOCKWISE: bool>(
    src: &[u8],
    src_stride: usize,
    dst_band: &mut [u8],
    dst_stride: usize,
    src_width: usize,
    src_height: usize,
    dst_y_start: usize,
    band_rows: usize,
) -> Option<CvBackendKind> {
    struct Band<'a, const CLOCKWISE: bool> {
        src: &'a [u8],
        src_stride: usize,
        dst: &'a mut [u8],
        dst_stride: usize,
        src_width: usize,
        src_height: usize,
        dst_y_start: usize,
        band_rows: usize,
    }
    impl<const CLOCKWISE: bool> U8Kernel for Band<'_, CLOCKWISE> {
        type Output = bool;
        #[inline(always)]
        fn run<V: U8x>(mut self) -> bool {
            if !V::FAST_CHANNEL_SPLIT || V::LANES > MAX_LANES {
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
    impl<const CLOCKWISE: bool> Band<'_, CLOCKWISE> {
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
            let mut rows = [V::splat(0); MAX_LANES];
            for (index, row) in rows[..lanes].iter_mut().enumerate() {
                // Clockwise turns reverse the source rows, so each
                // transposed row lands in ascending destination columns.
                let offset = if CLOCKWISE { lanes - 1 - index } else { index };
                *row = V::load(&self.src[(source_y + offset) * self.src_stride + source_x..]);
            }
            let mut zipped = [0u8; MAX_LANES * MAX_LANES];
            for _ in 0..lanes.trailing_zeros() {
                for index in 0..lanes / 2 {
                    V::store2(
                        [rows[index], rows[index + lanes / 2]],
                        &mut zipped[2 * index * lanes..],
                    );
                }
                for (index, row) in rows[..lanes].iter_mut().enumerate() {
                    *row = V::load(&zipped[index * lanes..]);
                }
            }
            // Row `j` now holds source column `source_x + j`.
            let dst_x = if CLOCKWISE {
                self.src_height - source_y - lanes
            } else {
                source_y
            };
            for (index, row) in rows[..lanes].iter().enumerate() {
                let local = if CLOCKWISE {
                    local_y + index
                } else {
                    local_y + lanes - 1 - index
                };
                row.store(&mut self.dst[local * self.dst_stride + dst_x..]);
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
                let source_x = self.source_x(self.dst_y_start + local_y);
                for dst_x in columns {
                    self.dst[local_y * self.dst_stride + dst_x] =
                        self.src[self.source_y(dst_x) * self.src_stride + source_x];
                }
            }
        }
    }
    let (ran, backend) = dispatch(Band::<CLOCKWISE> {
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
