use super::tile_parallel::{Histogram, TileBands, TileGrid};
use super::tile_vector::{StretchRange, map_tiles_row};
use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::row_execution::ExecutionSummary;

impl TilePercentileContrastStretch {
    pub fn new(config: TilePercentileContrastConfig) -> Self {
        Self {
            config,
            histogram: [0; 256],
            bands: TileBands::default(),
            metrics: CvMetricsState::new(CvOperationId::FilterTilePercentileContrastStretch),
        }
    }

    pub fn config(&self) -> TilePercentileContrastConfig {
        self.config
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        core::mem::size_of_val(&self.histogram) + self.bands.capacity_bytes()
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<()> {
        let descriptor = args.frame.as_frame().descriptor();
        let Self {
            config,
            histogram,
            bands,
            metrics,
        } = self;
        metrics.measure(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            || {
                let (executor, backend) =
                    tallied(|| percentile_stretch(*config, histogram, bands, args.frame))?;
                Ok(((), executor.on(in_place_luma_run(&descriptor, 2, backend))))
            },
        )
    }
}

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
fn percentile_stretch(
    config: TilePercentileContrastConfig,
    histogram: &mut [u32; 256],
    bands: &mut TileBands<Histogram, StretchRange>,
    frame: &mut eidos_core::LumaFrame,
) -> EidosResult<ExecutionSummary> {
    validate_luma_dst(frame)?;
    validate_writable(frame.as_frame_mut())?;
    if config.low_percentile_milli >= config.high_percentile_milli
        || config.high_percentile_milli > 1000
    {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "tile percentile contrast stretch percentiles must satisfy low < high <= 1000",
        });
    }

    let shape = frame.as_frame().plane_shape(0)?;
    let width = shape.width;
    let height = shape.height;
    let tile_width = config.tile_width.max(1) as usize;
    let tile_height = config.tile_height.max(1) as usize;
    let tiles_x = width.div_ceil(tile_width);
    let tiles_y = height.div_ceil(tile_height);
    let grid = TileGrid {
        width,
        height,
        tile_width,
        tile_height,
    };
    if TileBands::<Histogram, StretchRange>::applies(grid) {
        let mut executor = bands.gather(frame.as_frame_mut(), grid)?;
        bands.set_maps(grid, |tile_x, tile_y, tile| {
            let total = grid.count(tile_x, tile_y) as u32;
            (total != 0)
                .then(|| stretch_range(config, &tile.0, total))
                .flatten()
        });
        executor.merge(bands.map_rows(frame.as_frame_mut(), grid, |_, _| {})?);
        return Ok(executor);
    }
    let mutability = frame.as_frame().mutability();
    let mut write = frame
        .as_frame_mut()
        .write()
        .ok_or(EidosError::FrameNotWritable { mutability })?;
    let Some(plane) = write.plane(0) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "tile percentile contrast frame has no luma plane",
        });
    };
    let stride = plane.stride;
    let data = plane.data;

    // Each band of tiles gathers its histograms, then maps its rows.
    let maps = bands.serial_maps(tiles_x);
    for tile_y in 0..tiles_y {
        let y0 = tile_y * tile_height;
        let y1 = y0.saturating_add(tile_height).min(height);
        maps.clear();
        for tile_x in 0..tiles_x {
            let x0 = tile_x * tile_width;
            let x1 = x0.saturating_add(tile_width).min(width);
            histogram.fill(0);
            for y in y0..y1 {
                let row_start = y.saturating_mul(stride);
                let row = data
                    .get(row_start..row_start.saturating_add(stride))
                    .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                        reason: "tile percentile contrast source row is outside frame data",
                    })?;
                for value in &row[x0..x1] {
                    histogram[*value as usize] = histogram[*value as usize].saturating_add(1);
                }
            }
            let total = (x1 - x0).saturating_mul(y1 - y0) as u32;
            maps.push(
                (total != 0)
                    .then(|| stretch_range(config, histogram, total))
                    .flatten(),
            );
        }
        for y in y0..y1 {
            let row_start = y.saturating_mul(stride);
            let row = data
                .get_mut(row_start..row_start.saturating_add(stride))
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "tile percentile contrast destination row is outside frame data",
                })?;
            map_tiles_row(&mut row[..width], tile_width, maps);
        }
    }
    Ok(ExecutionSummary::serial())
}

/// The stretch of a tile of `total` pixels with `histogram`; `None` when
/// its percentiles meet.
fn stretch_range(
    config: TilePercentileContrastConfig,
    histogram: &[u32; 256],
    total: u32,
) -> Option<StretchRange> {
    let low = percentile_from_histogram(histogram, total, config.low_percentile_milli);
    let high = percentile_from_histogram(histogram, total, config.high_percentile_milli);
    (low < high).then_some(StretchRange {
        low,
        range: high - low,
    })
}

eidos_core::impl_cv_instrumented_op!(
    TilePercentileContrastStretch,
    CvOperationId::FilterTilePercentileContrastStretch,
    paths = &TILE_PERCENTILE_PATHS
);

const TILE_PERCENTILE_PATHS: [CvPathDeclaration; 2] =
    in_place_luma_paths(CvOperationId::FilterTilePercentileContrastStretch, 2, true);

fn percentile_from_histogram(histogram: &[u32; 256], total: u32, percentile_milli: u16) -> u8 {
    let rank = (u64::from(total.saturating_sub(1)) * u64::from(percentile_milli) / 1000) as u32;
    let mut cdf = 0u32;
    for (value, count) in histogram.iter().copied().enumerate() {
        cdf = cdf.saturating_add(count);
        if cdf > rank {
            return value as u8;
        }
    }
    255
}
