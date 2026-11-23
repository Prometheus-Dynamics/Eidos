use super::tile_parallel::{SumSquares, TileBands, TileGrid};
use super::tile_vector::{AffineF32, AffineQ16, map_tiles_row};
use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::row_execution::ExecutionSummary;

impl TileMeanStddevNormalize {
    pub fn new(config: TileMeanStddevNormalizeConfig) -> Self {
        Self {
            config,
            bands: TileBands::default(),
            metrics: CvMetricsState::new(CvOperationId::FilterTileMeanStddevNormalize),
        }
    }

    pub fn config(&self) -> TileMeanStddevNormalizeConfig {
        self.config
    }

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<()> {
        let descriptor = args.frame.as_frame().descriptor();
        let Self {
            config,
            bands,
            metrics,
        } = self;
        metrics.measure(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            || {
                let (executor, backend) =
                    tallied(|| tile_normalize_f32(*config, bands, args.frame))?;
                Ok(((), executor.on(in_place_luma_run(&descriptor, 2, backend))))
            },
        )
    }
}

fn tile_normalize_f32(
    config: TileMeanStddevNormalizeConfig,
    bands: &mut TileBands<SumSquares, AffineF32>,
    frame: &mut eidos_core::LumaFrame,
) -> EidosResult<ExecutionSummary> {
    validate_luma_dst(frame)?;
    validate_writable(frame.as_frame_mut())?;
    if config.target_stddev == 0 || config.min_stddev == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "tile mean/stddev normalization stddev values must be non-zero",
        });
    }

    let shape = frame.as_frame().plane_shape(0)?;
    let width = shape.width;
    let height = shape.height;
    let tile_width = config.tile_width.max(1) as usize;
    let tile_height = config.tile_height.max(1) as usize;
    let tiles_x = width.div_ceil(tile_width);
    let grid = TileGrid {
        width,
        height,
        tile_width,
        tile_height,
    };
    if TileBands::<SumSquares, AffineF32>::applies(grid) {
        let mut executor = bands.gather(frame.as_frame_mut(), grid)?;
        bands.set_maps(grid, |tile_x, tile_y, tile| {
            let count = grid.count(tile_x, tile_y);
            (count != 0).then(|| affine_f32(config, tile.sum, tile.squares, count))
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
            reason: "tile mean/stddev normalize frame has no luma plane",
        });
    };
    tile_normalize_f32_rows(
        config,
        grid,
        plane.data,
        plane.stride,
        bands.serial_maps(tiles_x),
    )?;
    Ok(ExecutionSummary::serial())
}

/// [`tile_normalize_f32`]'s serial pass over the luma plane `data`: the
/// frame access stays in the caller, so the tile loops hold only the plane.
#[inline(never)]
fn tile_normalize_f32_rows(
    config: TileMeanStddevNormalizeConfig,
    grid: TileGrid,
    data: &mut [u8],
    stride: usize,
    maps: &mut Vec<Option<AffineF32>>,
) -> EidosResult<()> {
    let TileGrid {
        width,
        height,
        tile_width,
        tile_height,
    } = grid;
    let tiles_x = width.div_ceil(tile_width);
    let tiles_y = height.div_ceil(tile_height);
    // Each band of tiles gathers its statistics, then maps its rows.
    for tile_y in 0..tiles_y {
        let y0 = tile_y * tile_height;
        let y1 = y0.saturating_add(tile_height).min(height);
        maps.clear();
        for tile_x in 0..tiles_x {
            let x0 = tile_x * tile_width;
            let x1 = x0.saturating_add(tile_width).min(width);
            let mut sum = 0u64;
            let mut sum_sq = 0u64;
            for y in y0..y1 {
                let row = tile_row(data, stride, y, "source")?;
                for value in &row[x0..x1] {
                    let value = u64::from(*value);
                    sum = sum.saturating_add(value);
                    sum_sq = sum_sq.saturating_add(value.saturating_mul(value));
                }
            }
            let count = (x1 - x0).saturating_mul(y1 - y0);
            maps.push((count != 0).then(|| affine_f32(config, sum, sum_sq, count)));
        }
        for y in y0..y1 {
            let row = tile_row_mut(data, stride, y, "destination")?;
            map_tiles_row(&mut row[..width], tile_width, maps);
        }
    }
    Ok(())
}

/// The map of a tile of `count` pixels summing to `sum` and `squares`.
fn affine_f32(
    config: TileMeanStddevNormalizeConfig,
    sum: u64,
    squares: u64,
    count: usize,
) -> AffineF32 {
    let count_f = count as f32;
    let mean = sum as f32 / count_f;
    let variance = (squares as f32 / count_f) - mean * mean;
    let stddev = variance.max(0.0).sqrt();
    let scale = config.target_stddev as f32 / stddev.max(config.min_stddev as f32);
    AffineF32 {
        mean,
        scale,
        target_mean: config.target_mean as f32,
    }
}

eidos_core::impl_cv_instrumented_op!(
    TileMeanStddevNormalize,
    CvOperationId::FilterTileMeanStddevNormalize,
    paths = &TILE_MEAN_STDDEV_PATHS
);

const TILE_MEAN_STDDEV_PATHS: [CvPathDeclaration; 2] =
    in_place_luma_paths(CvOperationId::FilterTileMeanStddevNormalize, 2, false);

impl TileMeanStddevFixedPointNormalize {
    pub fn new(config: TileMeanStddevNormalizeConfig) -> Self {
        Self {
            config,
            bands: TileBands::default(),
            metrics: CvMetricsState::new(CvOperationId::FilterTileMeanStddevFixedPointNormalize),
        }
    }

    pub fn config(&self) -> TileMeanStddevNormalizeConfig {
        self.config
    }

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<()> {
        let descriptor = args.frame.as_frame().descriptor();
        let Self {
            config,
            bands,
            metrics,
        } = self;
        metrics.measure(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            || {
                let (executor, backend) =
                    tallied(|| tile_normalize_fixed_point(*config, bands, args.frame))?;
                Ok(((), executor.on(in_place_luma_run(&descriptor, 2, backend))))
            },
        )
    }
}

fn tile_normalize_fixed_point(
    config: TileMeanStddevNormalizeConfig,
    bands: &mut TileBands<SumSquares, AffineQ16>,
    frame: &mut eidos_core::LumaFrame,
) -> EidosResult<ExecutionSummary> {
    validate_luma_dst(frame)?;
    validate_writable(frame.as_frame_mut())?;
    if config.target_stddev == 0 || config.min_stddev == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "fixed-point tile mean/stddev normalization stddev values must be non-zero",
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
    if TileBands::<SumSquares, AffineQ16>::applies(grid) {
        let mut executor = bands.gather(frame.as_frame_mut(), grid)?;
        // Tiles whose products could overflow `i32` stay scalar.
        let mut wide_tiles = Vec::new();
        bands.set_maps(grid, |tile_x, tile_y, tile| {
            let count = grid.count(tile_x, tile_y);
            if count == 0 {
                return None;
            }
            let (scale_q16, offset_q16) = fixed_point_affine(config, tile.sum, tile.squares, count);
            let map = AffineQ16::new(scale_q16, offset_q16);
            if map.is_none() {
                let x0 = tile_x * tile_width;
                let columns = x0..(x0 + tile_width).min(width);
                wide_tiles.push((tile_y, columns, scale_q16, offset_q16));
            }
            map
        });
        executor.merge(bands.map_rows(frame.as_frame_mut(), grid, |band, row| {
            for (_, columns, scale_q16, offset_q16) in
                wide_tiles.iter().filter(|tile| tile.0 == band)
            {
                for value in &mut row[columns.clone()] {
                    *value = apply_fixed_point_normalize(*value, *scale_q16, *offset_q16);
                }
            }
        })?);
        return Ok(executor);
    }
    let mutability = frame.as_frame().mutability();
    let mut write = frame
        .as_frame_mut()
        .write()
        .ok_or(EidosError::FrameNotWritable { mutability })?;
    let Some(plane) = write.plane(0) else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "fixed-point tile mean/stddev normalize frame has no luma plane",
        });
    };
    let stride = plane.stride;
    let data = plane.data;

    // Each band of tiles gathers its statistics, then maps its rows; tiles
    // whose fixed-point products could overflow `i32` stay scalar.
    let maps = bands.serial_maps(tiles_x);
    let mut wide_tiles = Vec::new();
    for tile_y in 0..tiles_y {
        let y0 = tile_y * tile_height;
        let y1 = y0.saturating_add(tile_height).min(height);
        maps.clear();
        wide_tiles.clear();
        for tile_x in 0..tiles_x {
            let x0 = tile_x * tile_width;
            let x1 = x0.saturating_add(tile_width).min(width);
            let mut sum = 0u64;
            let mut sum_sq = 0u64;
            for y in y0..y1 {
                let row = tile_row(data, stride, y, "source")?;
                for value in &row[x0..x1] {
                    let value = u64::from(*value);
                    sum += value;
                    sum_sq += value * value;
                }
            }
            let count = (x1 - x0).saturating_mul(y1 - y0);
            if count == 0 {
                maps.push(None);
                continue;
            }
            let (scale_q16, offset_q16) = fixed_point_affine(config, sum, sum_sq, count);
            let map = AffineQ16::new(scale_q16, offset_q16);
            if map.is_none() {
                wide_tiles.push((x0..x1, scale_q16, offset_q16));
            }
            maps.push(map);
        }
        for y in y0..y1 {
            let row = tile_row_mut(data, stride, y, "destination")?;
            map_tiles_row(&mut row[..width], tile_width, maps);
            for (columns, scale_q16, offset_q16) in &wide_tiles {
                for value in &mut row[columns.clone()] {
                    *value = apply_fixed_point_normalize(*value, *scale_q16, *offset_q16);
                }
            }
        }
    }
    Ok(ExecutionSummary::serial())
}

/// The Q16 scale and offset of a tile of `count` pixels summing to `sum`
/// and `squares`.
fn fixed_point_affine(
    config: TileMeanStddevNormalizeConfig,
    sum: u64,
    squares: u64,
    count: usize,
) -> (i64, i64) {
    let count_f = count as f64;
    let mean = sum as f64 / count_f;
    let variance = ((squares as f64 / count_f) - mean * mean).max(0.0);
    let stddev = variance.sqrt().max(config.min_stddev as f64);
    let scale_q16 = ((config.target_stddev as f64 / stddev) * 65_536.0).round() as i64;
    let offset_q16 =
        ((config.target_mean as f64 * 65_536.0) - mean * scale_q16 as f64).round() as i64;
    (scale_q16, offset_q16)
}

eidos_core::impl_cv_instrumented_op!(
    TileMeanStddevFixedPointNormalize,
    CvOperationId::FilterTileMeanStddevFixedPointNormalize,
    paths = &TILE_MEAN_STDDEV_FIXED_POINT_PATHS
);

const TILE_MEAN_STDDEV_FIXED_POINT_PATHS: [CvPathDeclaration; 2] = in_place_luma_paths(
    CvOperationId::FilterTileMeanStddevFixedPointNormalize,
    2,
    false,
);

#[inline(always)]
fn apply_fixed_point_normalize(value: u8, scale_q16: i64, offset_q16: i64) -> u8 {
    let normalized_q16 = i64::from(value) * scale_q16 + offset_q16;
    ((normalized_q16 + 32_768) >> 16).clamp(0, 255) as u8
}

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
fn tile_row<'a>(
    data: &'a [u8],
    stride: usize,
    y: usize,
    phase: &'static str,
) -> EidosResult<&'a [u8]> {
    let row_start = y.saturating_mul(stride);
    data.get(row_start..row_start.saturating_add(stride))
        .ok_or_else(|| EidosError::InvalidFrameDescriptor {
            reason: if phase == "source" {
                "tile mean/stddev normalize source row is outside frame data"
            } else {
                "tile mean/stddev normalize row is outside frame data"
            },
        })
}

fn tile_row_mut<'a>(
    data: &'a mut [u8],
    stride: usize,
    y: usize,
    phase: &'static str,
) -> EidosResult<&'a mut [u8]> {
    let row_start = y.saturating_mul(stride);
    data.get_mut(row_start..row_start.saturating_add(stride))
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: if phase == "destination" {
                "tile mean/stddev normalize destination row is outside frame data"
            } else {
                "tile mean/stddev normalize row is outside frame data"
            },
        })
}
