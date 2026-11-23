use super::tile_parallel::{Sum, TileBands, TileGrid};
use super::tile_vector::{GainMilli, map_tiles_row};
use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::row_execution::ExecutionSummary;

impl TileMeanGainMapCorrection {
    pub fn new(config: TileMeanGainMapConfig) -> Self {
        Self {
            config,
            gains_milli: Vec::new(),
            bands: TileBands::default(),
            metrics: CvMetricsState::new(CvOperationId::FilterTileMeanGainMapCorrection),
        }
    }

    pub fn config(&self) -> TileMeanGainMapConfig {
        self.config
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.gains_milli.capacity() * core::mem::size_of::<u16>() + self.bands.capacity_bytes()
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<()> {
        let descriptor = args.frame.as_frame().descriptor();
        let Self {
            config,
            gains_milli,
            bands,
            metrics,
        } = self;
        metrics.measure(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            || {
                let (executor, backend) =
                    tallied(|| gain_map_correct(*config, gains_milli, bands, args.frame))?;
                Ok(((), executor.on(in_place_luma_run(&descriptor, 2, backend))))
            },
        )
    }
}

fn gain_map_correct(
    config: TileMeanGainMapConfig,
    gains_milli: &mut Vec<u16>,
    bands: &mut TileBands<Sum, GainMilli>,
    frame: &mut eidos_core::LumaFrame,
) -> EidosResult<ExecutionSummary> {
    validate_luma_dst(frame)?;
    validate_writable(frame.as_frame_mut())?;
    if config.min_mean == 0 || config.max_gain_milli == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "tile mean gain-map correction min mean and max gain must be non-zero",
        });
    }

    let shape = frame.as_frame().plane_shape(0)?;
    let width = shape.width;
    let height = shape.height;
    let tile_width = config.tile_width.max(1) as usize;
    let tile_height = config.tile_height.max(1) as usize;
    let tiles_x = width.div_ceil(tile_width);
    let tiles_y = height.div_ceil(tile_height);
    let tile_count = tiles_x.saturating_mul(tiles_y);
    gains_milli.resize(tile_count, 1000);
    let grid = TileGrid {
        width,
        height,
        tile_width,
        tile_height,
    };
    if TileBands::<Sum, GainMilli>::applies(grid) {
        let mut executor = bands.gather(frame.as_frame_mut(), grid)?;
        bands.set_maps(grid, |tile_x, tile_y, tile| {
            let count = grid.count(tile_x, tile_y) as u64;
            let gain = &mut gains_milli[tile_y * tiles_x + tile_x];
            if count != 0 {
                *gain = tile_gain_milli(config, tile.0, count);
            }
            // A unit gain leaves its tile unchanged.
            (*gain != 1000).then_some(GainMilli { gain: *gain })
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
            reason: "tile mean gain-map correction frame has no luma plane",
        });
    };
    let stride = plane.stride;
    let data = plane.data;

    for tile_y in 0..tiles_y {
        let y0 = tile_y * tile_height;
        let y1 = y0.saturating_add(tile_height).min(height);
        for tile_x in 0..tiles_x {
            let x0 = tile_x * tile_width;
            let x1 = x0.saturating_add(tile_width).min(width);
            let mut sum = 0u64;
            for y in y0..y1 {
                let row = gain_map_row(data, stride, y, "source")?;
                // A `u64` sum of bytes cannot overflow, so the plain sum
                // (which vectorizes) equals the saturating one.
                sum += row[x0..x1]
                    .iter()
                    .map(|&value| u64::from(value))
                    .sum::<u64>();
            }
            let count = (x1 - x0).saturating_mul(y1 - y0) as u64;
            if count == 0 {
                continue;
            }
            gains_milli[tile_y * tiles_x + tile_x] = tile_gain_milli(config, sum, count);
        }
    }

    let maps = bands.serial_maps(tiles_x);
    for tile_y in 0..tiles_y {
        let y0 = tile_y * tile_height;
        let y1 = y0.saturating_add(tile_height).min(height);
        let gains = &gains_milli[tile_y * tiles_x..(tile_y + 1) * tiles_x];
        maps.clear();
        // A unit gain leaves its tile unchanged.
        maps.extend(
            gains
                .iter()
                .map(|&gain| (gain != 1000).then_some(GainMilli { gain })),
        );
        for y in y0..y1 {
            let row = gain_map_row_mut(data, stride, y, "destination")?;
            map_tiles_row(&mut row[..width], tile_width, maps);
        }
    }

    Ok(ExecutionSummary::serial())
}

/// The gain of a tile of `count` pixels summing to `sum`, in milli-units.
fn tile_gain_milli(config: TileMeanGainMapConfig, sum: u64, count: u64) -> u16 {
    let mean = ((sum + count / 2) / count).max(u64::from(config.min_mean));
    let raw_gain = u64::from(config.target_mean).saturating_mul(1000) / mean;
    raw_gain
        .min(u64::from(config.max_gain_milli))
        .min(u64::from(u16::MAX)) as u16
}

eidos_core::impl_cv_instrumented_op!(
    TileMeanGainMapCorrection,
    CvOperationId::FilterTileMeanGainMapCorrection,
    paths = &TILE_GAIN_MAP_PATHS
);

const TILE_GAIN_MAP_PATHS: [CvPathDeclaration; 2] =
    in_place_luma_paths(CvOperationId::FilterTileMeanGainMapCorrection, 2, true);

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
fn gain_map_row<'a>(
    data: &'a [u8],
    stride: usize,
    y: usize,
    phase: &'static str,
) -> EidosResult<&'a [u8]> {
    let row_start = y.saturating_mul(stride);
    data.get(row_start..row_start.saturating_add(stride))
        .ok_or_else(|| EidosError::InvalidFrameDescriptor {
            reason: if phase == "source" {
                "tile mean gain-map correction source row is outside frame data"
            } else {
                "tile mean gain-map correction row is outside frame data"
            },
        })
}

fn gain_map_row_mut<'a>(
    data: &'a mut [u8],
    stride: usize,
    y: usize,
    phase: &'static str,
) -> EidosResult<&'a mut [u8]> {
    let row_start = y.saturating_mul(stride);
    data.get_mut(row_start..row_start.saturating_add(stride))
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: if phase == "destination" {
                "tile mean gain-map correction destination row is outside frame data"
            } else {
                "tile mean gain-map correction row is outside frame data"
            },
        })
}
