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
//!
//! Four-byte pixels move whole instead: their tiles are `LANES / 4` pixels
//! square, one register per source row, transposed as 32-bit groups with
//! [`U8x::zip_quads`].

use eidos_core::CvBackendKind;
use eidos_frame::vector::{U8Kernel, U8x, dispatch};

/// The widest register, in lanes; tiles are at most this square.
const MAX_LANES: usize = 32;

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

/// Rotates a band of four-byte pixels through square tiles of `LANES / 4`
/// pixels: one register per source row of a tile, transposed as 32-bit
/// groups by `log2(LANES / 4)` rounds of [`U8x::zip_quads`], so register
/// `j` holds the tile's source column `j` and stores whole as part of a
/// destination row. Like the word tiles it replaces, it walks source rows
/// outermost, so each source line is used up while it is in L1.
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
            for source_y in tile_starts(src_height, side) {
                // The destination column of the tile's first pixel.
                let dst_x = if CLOCKWISE {
                    src_height - source_y - side
                } else {
                    source_y
                };
                for local_y in (0..tile_rows).step_by(side) {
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
                    transpose_quads::<V>(&mut rows);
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
    /// Transposes `LANES / 4` rows of `LANES / 4` four-byte groups in place.
    #[inline(always)]
    fn transpose_quads<V: U8x>(rows: &mut [V; MAX_SIDE]) {
        let side = V::LANES / BPP;
        for _ in 0..side.trailing_zeros() {
            let mut zipped = [V::splat(0); MAX_SIDE];
            for index in 0..side / 2 {
                let [low, high] = V::zip_quads(rows[index], rows[index + side / 2]);
                zipped[2 * index] = low;
                zipped[2 * index + 1] = high;
            }
            *rows = zipped;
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
