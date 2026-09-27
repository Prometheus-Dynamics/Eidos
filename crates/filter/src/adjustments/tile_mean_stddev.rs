use super::*;

impl TileMeanStddevNormalize {
    pub fn new(config: TileMeanStddevNormalizeConfig) -> Self {
        Self {
            config,
            metrics: CvMetricsState::new(CvOperationId::FilterTileMeanStddevNormalize),
        }
    }

    pub fn config(&self) -> TileMeanStddevNormalizeConfig {
        self.config
    }

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<()> {
        let descriptor = args.frame.as_frame().descriptor();
        let Self { config, metrics } = self;
        metrics.measure(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            || {
                tile_normalize_f32(*config, args.frame)?;
                Ok(((), scalar_in_place_luma_run(&descriptor, 2)))
            },
        )
    }
}

fn tile_normalize_f32(
    config: TileMeanStddevNormalizeConfig,
    frame: &mut eidos_core::LumaFrame,
) -> EidosResult<()> {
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
    let tiles_y = height.div_ceil(tile_height);
    let mut planes = frame.as_frame_mut().planes_mut();
    let Some(mut plane) = planes.pop() else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "tile mean/stddev normalize frame has no luma plane",
        });
    };
    let stride = plane.stride();
    let data = plane.data();

    for tile_y in 0..tiles_y {
        let y0 = tile_y * tile_height;
        let y1 = y0.saturating_add(tile_height).min(height);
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
            if count == 0 {
                continue;
            }
            let count_f = count as f32;
            let mean = sum as f32 / count_f;
            let variance = (sum_sq as f32 / count_f) - mean * mean;
            let stddev = variance.max(0.0).sqrt();
            let scale = config.target_stddev as f32 / stddev.max(config.min_stddev as f32);
            let target_mean = config.target_mean as f32;
            for y in y0..y1 {
                let row = tile_row_mut(data, stride, y, "destination")?;
                for value in &mut row[x0..x1] {
                    let normalized = ((*value as f32 - mean) * scale) + target_mean;
                    *value = normalized.round().clamp(0.0, 255.0) as u8;
                }
            }
        }
    }
    Ok(())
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
            metrics: CvMetricsState::new(CvOperationId::FilterTileMeanStddevFixedPointNormalize),
        }
    }

    pub fn config(&self) -> TileMeanStddevNormalizeConfig {
        self.config
    }

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<()> {
        let descriptor = args.frame.as_frame().descriptor();
        let Self { config, metrics } = self;
        metrics.measure(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            || {
                tile_normalize_fixed_point(*config, args.frame)?;
                Ok(((), scalar_in_place_luma_run(&descriptor, 2)))
            },
        )
    }
}

fn tile_normalize_fixed_point(
    config: TileMeanStddevNormalizeConfig,
    frame: &mut eidos_core::LumaFrame,
) -> EidosResult<()> {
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
    let mut planes = frame.as_frame_mut().planes_mut();
    let Some(mut plane) = planes.pop() else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "fixed-point tile mean/stddev normalize frame has no luma plane",
        });
    };
    let stride = plane.stride();
    let data = plane.data();

    for tile_y in 0..tiles_y {
        let y0 = tile_y * tile_height;
        let y1 = y0.saturating_add(tile_height).min(height);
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
                continue;
            }
            let count_f = count as f64;
            let mean = sum as f64 / count_f;
            let variance = ((sum_sq as f64 / count_f) - mean * mean).max(0.0);
            let stddev = variance.sqrt().max(config.min_stddev as f64);
            let scale_q16 = ((config.target_stddev as f64 / stddev) * 65_536.0).round() as i64;
            let offset_q16 =
                ((config.target_mean as f64 * 65_536.0) - mean * scale_q16 as f64).round() as i64;
            for y in y0..y1 {
                let row = tile_row_mut(data, stride, y, "destination")?;
                for value in &mut row[x0..x1] {
                    *value = apply_fixed_point_normalize(*value, scale_q16, offset_q16);
                }
            }
        }
    }
    Ok(())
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

fn tile_row<'a>(
    data: &'a [u8],
    stride: usize,
    y: usize,
    phase: &'static str,
) -> EidosResult<&'a [u8]> {
    let row_start = y.saturating_mul(stride);
    data.get(row_start..row_start.saturating_add(stride)).ok_or(
        EidosError::InvalidFrameDescriptor {
            reason: if phase == "source" {
                "tile mean/stddev normalize source row is outside frame data"
            } else {
                "tile mean/stddev normalize row is outside frame data"
            },
        },
    )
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
