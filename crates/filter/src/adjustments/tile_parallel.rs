//! Rayon routes of the tile adjustments.
//!
//! The serial routes walk one band of tiles at a time: gather the band's
//! statistics, then map its rows. On Rayon both passes run on the row
//! executor over the whole frame: every task accumulates the tiles of the
//! bands its rows fall in and merges them into the frame's tiles when it
//! leaves a band, then every row is mapped with its band's maps. The
//! statistics are integer sums and counts, so the merge order never changes
//! them. All buffers are op-owned and reused across calls.

use super::tile_vector::{TileMap, map_tiles_row};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::sync::{Mutex, PoisonError};
use eidos_core::{EidosError, EidosResult, FrameLease};
use eidos_frame::row_execution::{self, ExecutionSummary};
use eidos_frame::worker_scratch::{PooledScratch, WorkerScratchPool};

/// One tile's statistics.
pub(crate) trait TileAccumulator: Default + Send {
    /// Adds one row's pixels of the tile.
    fn add(&mut self, pixels: &[u8]);
    fn merge(&mut self, other: &Self);
}

/// The frame's tile grid.
#[derive(Clone, Copy)]
pub(super) struct TileGrid {
    pub(super) width: usize,
    pub(super) height: usize,
    pub(super) tile_width: usize,
    pub(super) tile_height: usize,
}

impl TileGrid {
    pub(super) fn tiles_x(self) -> usize {
        self.width.div_ceil(self.tile_width)
    }

    pub(super) fn tiles_y(self) -> usize {
        self.height.div_ceil(self.tile_height)
    }

    /// Pixel count of tile `(tile_x, tile_y)`.
    pub(super) fn count(self, tile_x: usize, tile_y: usize) -> usize {
        let x0 = tile_x * self.tile_width;
        let y0 = tile_y * self.tile_height;
        let x1 = (x0 + self.tile_width).min(self.width);
        let y1 = (y0 + self.tile_height).min(self.height);
        (x1 - x0) * (y1 - y0)
    }
}

/// Op-owned buffers of the Rayon tile routes: the gathered tiles (row-major
/// by band), the task band buffers and the per-tile maps (which the serial
/// routes borrow a band at a time).
pub(crate) struct TileBands<A, M> {
    tiles: Vec<A>,
    pool: WorkerScratchPool<Vec<A>>,
    maps: Vec<Option<M>>,
}

impl<A, M> Default for TileBands<A, M> {
    fn default() -> Self {
        Self {
            tiles: Vec::new(),
            pool: WorkerScratchPool::default(),
            maps: Vec::new(),
        }
    }
}

impl<A: TileAccumulator, M: TileMap + Sync> TileBands<A, M> {
    pub(crate) fn capacity_bytes(&self) -> usize {
        let accumulator = core::mem::size_of::<A>();
        self.tiles.capacity() * accumulator
            + self
                .pool
                .retained_bytes(|tiles| tiles.capacity() * accumulator)
            + self.maps.capacity() * core::mem::size_of::<Option<M>>()
    }

    /// The emptied map storage, lent to the serial path for one band of
    /// `tiles_x` maps at a time so it allocates nothing once warm.
    pub(super) fn serial_maps(&mut self, tiles_x: usize) -> &mut Vec<Option<M>> {
        self.maps.clear();
        self.maps.reserve_exact(tiles_x);
        &mut self.maps
    }

    /// Whether the automatic scheduler runs a `grid`-sized frame on Rayon.
    pub(super) fn applies(grid: TileGrid) -> bool {
        row_execution::auto_prefers_rayon(grid.height, grid.width.saturating_mul(grid.height))
    }

    /// Gathers every tile of `frame`'s luma plane on the row executor.
    pub(super) fn gather(
        &mut self,
        frame: &mut FrameLease,
        grid: TileGrid,
    ) -> EidosResult<ExecutionSummary> {
        let tiles_x = grid.tiles_x();
        let tile_count = tiles_x * grid.tiles_y();
        self.tiles.clear();
        self.tiles.resize_with(tile_count, A::default);
        let sink = Mutex::new(core::mem::take(&mut self.tiles));
        let pool = &self.pool;
        let report = row_execution::for_each_visible_row_mut_with_state(
            frame,
            0,
            || BandShard {
                band: None,
                local: pool.take_for_task(|| Vec::with_capacity(tiles_x), |_| true),
                sink: &sink,
                tiles_x,
            },
            |shard, y, row| {
                let band = y / grid.tile_height;
                if shard.band != Some(band) {
                    shard.flush();
                    shard.band = Some(band);
                    shard.local.clear();
                    shard.local.resize_with(tiles_x, A::default);
                }
                let row = row
                    .get(..grid.width)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "tile row is shorter than the frame width",
                    })?;
                for (tile, pixels) in shard.local.iter_mut().zip(row.chunks(grid.tile_width)) {
                    tile.add(pixels);
                }
                Ok(())
            },
        );
        self.tiles = sink.into_inner().unwrap_or_else(PoisonError::into_inner);
        Ok(report?.into())
    }

    /// Builds every tile's map from its gathered statistics.
    pub(super) fn set_maps(
        &mut self,
        grid: TileGrid,
        mut map: impl FnMut(usize, usize, &A) -> Option<M>,
    ) {
        let tiles_x = grid.tiles_x();
        self.maps.clear();
        self.maps.extend(
            self.tiles
                .iter()
                .enumerate()
                .map(|(index, tile)| map(index % tiles_x, index / tiles_x, tile)),
        );
    }

    /// Maps every row of `frame` with its band's maps; `wide` then rewrites
    /// whatever a band's maps left to it.
    pub(super) fn map_rows(
        &self,
        frame: &mut FrameLease,
        grid: TileGrid,
        wide: impl Fn(usize, &mut [u8]) + Sync,
    ) -> EidosResult<ExecutionSummary> {
        let tiles_x = grid.tiles_x();
        let maps = self.maps.as_slice();
        let report = row_execution::for_each_visible_row_mut(frame, 0, |y, row| {
            let band = y / grid.tile_height;
            let row = row
                .get_mut(..grid.width)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "tile row is shorter than the frame width",
                })?;
            map_tiles_row(row, grid.tile_width, &maps[band * tiles_x..][..tiles_x]);
            wide(band, row);
            Ok(())
        })?;
        Ok(report.into())
    }
}

/// A task's accumulators for the band it is in; merged into the frame's
/// tiles when the task leaves the band and when it ends.
struct BandShard<'a, A: TileAccumulator> {
    band: Option<usize>,
    local: PooledScratch<'a, Vec<A>>,
    sink: &'a Mutex<Vec<A>>,
    tiles_x: usize,
}

impl<A: TileAccumulator> BandShard<'_, A> {
    fn flush(&mut self) {
        let Some(band) = self.band.take() else {
            return;
        };
        let mut sink = self.sink.lock().unwrap_or_else(PoisonError::into_inner);
        for (total, tile) in sink[band * self.tiles_x..][..self.tiles_x]
            .iter_mut()
            .zip(self.local.iter())
        {
            total.merge(tile);
        }
    }
}

impl<A: TileAccumulator> Drop for BandShard<'_, A> {
    fn drop(&mut self) {
        self.flush();
    }
}

/// Sum and sum of squares of a tile's pixels.
#[derive(Clone, Copy, Default)]
pub(crate) struct SumSquares {
    pub(super) sum: u64,
    pub(super) squares: u64,
}

impl TileAccumulator for SumSquares {
    fn add(&mut self, pixels: &[u8]) {
        for &value in pixels {
            let value = u64::from(value);
            self.sum += value;
            self.squares += value * value;
        }
    }

    fn merge(&mut self, other: &Self) {
        self.sum += other.sum;
        self.squares += other.squares;
    }
}

/// Sum of a tile's pixels.
#[derive(Clone, Copy, Default)]
pub(crate) struct Sum(pub(super) u64);

impl TileAccumulator for Sum {
    fn add(&mut self, pixels: &[u8]) {
        self.0 += pixels.iter().map(|&value| u64::from(value)).sum::<u64>();
    }

    fn merge(&mut self, other: &Self) {
        self.0 += other.0;
    }
}

/// Histogram of a tile's pixels.
#[derive(Clone)]
pub(crate) struct Histogram(pub(super) [u32; 256]);

impl Default for Histogram {
    fn default() -> Self {
        Self([0; 256])
    }
}

impl TileAccumulator for Histogram {
    fn add(&mut self, pixels: &[u8]) {
        for &value in pixels {
            let bin = &mut self.0[usize::from(value)];
            *bin = bin.saturating_add(1);
        }
    }

    fn merge(&mut self, other: &Self) {
        for (bin, other) in self.0.iter_mut().zip(&other.0) {
            *bin = bin.saturating_add(*other);
        }
    }
}
