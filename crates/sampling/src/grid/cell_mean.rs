//! Clamp-border cell means over native luma on the shared vector lanes.
//!
//! Every cell of a grid row reads the same clamped source rows, so the lanes
//! first add those rows into one column-sum row, then each cell adds its
//! clamped columns of that row. The sums are the scalar sums regrouped, so
//! every backend is byte-identical to the per-cell loops.

use super::*;
use eidos_core::CvBackendKind;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::vector::{I16x, Lane1, U8Kernel, U8x, dispatch};

/// Rows per cell whose column sums still fit the 16-bit lanes.
const MAX_CELL_ROWS: usize = u16::MAX as usize / u8::MAX as usize;

/// Whether the column-sum route applies and pays off: the cells must fit
/// the 16-bit sums and cover at least half of each source row, since every
/// source row a grid row reads is summed across its full width. Empty
/// sources keep the scalar loop and its errors.
pub(super) fn column_sums_apply(source: SampleSize, grid: GridSampler, cell: SampleSize) -> bool {
    source.width > 0
        && source.height > 0
        && cell.height <= MAX_CELL_ROWS
        && grid.cells_x.saturating_mul(cell.width).saturating_mul(2) >= source.width
}

/// Writes the cell means and returns the backend that computed them.
/// `sums` is the column-sum row, grown to the source width and kept by the
/// caller between calls.
pub(super) fn sample_cell_grid_mean_clamp_columns(
    src: &LumaRows<'_>,
    source: SampleSize,
    grid: GridSampler,
    cell: SampleSize,
    dst: &mut [u8],
    sums: &mut Vec<i16>,
) -> EidosResult<CvBackendKind> {
    struct Job<'a, 'b> {
        src: &'b LumaRows<'a>,
        source: SampleSize,
        grid: GridSampler,
        cell: SampleSize,
        dst: &'b mut [u8],
        sums: &'b mut [i16],
    }
    impl U8Kernel for Job<'_, '_> {
        type Output = EidosResult<()>;
        #[inline(always)]
        fn run<V: U8x>(self) -> EidosResult<()> {
            let width = self.source.width;
            let last_row = self.source.height.saturating_sub(1) as i32;
            let last_column = width.saturating_sub(1) as i32;
            let len = (self.cell.width * self.cell.height) as u32;
            for y in 0..self.grid.cells_y {
                let oy = (self.grid.origin.y + y as f32 * self.grid.step_y).round() as i32;
                self.sums[..width].fill(0);
                for yy in 0..self.cell.height {
                    let sy = oy.saturating_add(yy as i32).clamp(0, last_row) as usize;
                    let row = self.src.row(sy)?;
                    let data = row.data();
                    if data.len() < width {
                        return Err(EidosError::InvalidFrameDescriptor {
                            reason: "native luma row is shorter than source width",
                        });
                    }
                    add_row::<V>(&data[..width], self.sums);
                }
                for x in 0..self.grid.cells_x {
                    let ox = (self.grid.origin.x + x as f32 * self.grid.step_x).round() as i32;
                    let mut sum = 0u32;
                    for xx in 0..self.cell.width {
                        let sx = ox.saturating_add(xx as i32).clamp(0, last_column) as usize;
                        sum += u32::from(self.sums[sx] as u16);
                    }
                    self.dst[y * self.grid.cells_x + x] = ((sum + len / 2) / len).min(255) as u8;
                }
            }
            Ok(())
        }
    }
    if sums.len() < source.width {
        sums.resize(source.width, 0);
    }
    let (result, backend) = dispatch(Job {
        src,
        source,
        grid,
        cell,
        dst,
        sums: &mut sums[..source.width],
    });
    result.map(|()| backend)
}

/// Adds a row of bytes into 16-bit column sums, wrapping.
#[inline(always)]
fn add_row<V: U8x>(row: &[u8], sums: &mut [i16]) {
    let full = row.len() / V::LANES * V::LANES;
    for x in (0..full).step_by(V::LANES) {
        add_block::<V>(row, sums, x);
    }
    for x in full..row.len() {
        add_block::<Lane1>(row, sums, x);
    }
}

#[inline(always)]
fn add_block<V: U8x>(row: &[u8], sums: &mut [i16], x: usize) {
    let [low, high] = V::load(&row[x..]).widen();
    let [sum_low, sum_high] = V::load_i16_wide(&sums[x..]);
    V::store_i16_wide(
        [sum_low.wrapping_add(low), sum_high.wrapping_add(high)],
        &mut sums[x..],
    );
}

#[cfg(test)]
mod tests {
    use super::super::sample_cell_grid_luma_mean_clamp_native;
    use super::*;
    use eidos_frame::{LumaPolicy, luma_source};
    use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};

    fn frame(width: usize, height: usize, seed: usize) -> eidos_core::FrameLease {
        let mut frame = FrameFixture::new(FixtureSize {
            width: width as u32,
            height: height as u32,
        })
        .format(FixtureFormat::R8)
        .stride_padding(3)
        .build()
        .expect("frame");
        frame
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|y, mut row| {
                for (x, value) in row.data()[..width].iter_mut().enumerate() {
                    *value = match (x * 7 + y * 3 + seed) % 13 {
                        0 => 0,
                        1 | 2 => 255,
                        _ => (x * 31 + y * 17 + seed * 5) as u8,
                    };
                }
            });
        frame
    }

    #[test]
    fn column_sums_match_per_cell_means() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.sampling.sample_cell_grid_direct",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.sampling.sample_cell_grid_direct",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.sampling.sample_cell_grid_direct",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.sampling.sample_cell_grid_direct",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.sampling.sample_cell_grid_direct",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                let grids = [
                    (0.0, 0.0, 4.0, 3.0, 5, 4, 4, 3),
                    (-2.4, -1.6, 3.5, 2.5, 7, 6, 5, 4),
                    (1.5, 0.5, 9.0, 8.0, 8, 5, 10, 9),
                    (-30.0, 2.0, 1.0, 1.0, 90, 3, 1, 257),
                ];
                for width in (1..70).step_by(3).chain([128, 129, 320]) {
                    for height in [1, 2, 9] {
                        let frame = frame(width, height, width + height);
                        let rows = luma_source(&frame, LumaPolicy::PreferNative)
                            .expect("luma")
                            .rows()
                            .expect("rows");
                        let source = SampleSize { width, height };
                        for (ox, oy, sx, sy, cells_x, cells_y, cw, ch) in grids {
                            let grid = GridSampler {
                                origin: SamplePoint { x: ox, y: oy },
                                step_x: sx,
                                step_y: sy,
                                cells_x,
                                cells_y,
                            };
                            let cell = SampleSize {
                                width: cw,
                                height: ch,
                            };
                            let mut expected = vec![0u8; cells_x * cells_y];
                            sample_cell_grid_luma_mean_clamp_native(
                                &rows,
                                source,
                                grid,
                                cell,
                                &mut expected,
                            )
                            .expect("scalar cells");
                            let mut actual = vec![0xa5; cells_x * cells_y];
                            sample_cell_grid_mean_clamp_columns(
                                &rows,
                                source,
                                grid,
                                cell,
                                &mut actual,
                                &mut Vec::new(),
                            )
                            .expect("lane cells");
                            assert_eq!(
                                actual, expected,
                                "width {width} height {height} grid {grid:?}"
                            );
                        }
                    }
                }
            },
        );
    }
}
