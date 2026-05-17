use super::*;

impl TilePercentileContrastStretch {
    pub fn new(config: TilePercentileContrastConfig) -> Self {
        Self {
            config,
            histogram: [0; 256],
        }
    }

    pub fn config(&self) -> TilePercentileContrastConfig {
        self.config
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        std::mem::size_of_val(&self.histogram)
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<()> {
        validate_luma_dst(args.frame)?;
        validate_writable(args.frame.as_frame_mut())?;
        if self.config.low_percentile_milli >= self.config.high_percentile_milli
            || self.config.high_percentile_milli > 1000
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "tile percentile contrast stretch percentiles must satisfy low < high <= 1000",
            });
        }

        let shape = args.frame.as_frame().plane_shape(0)?;
        let width = shape.width;
        let height = shape.height;
        let tile_width = self.config.tile_width.max(1) as usize;
        let tile_height = self.config.tile_height.max(1) as usize;
        let tiles_x = width.div_ceil(tile_width);
        let tiles_y = height.div_ceil(tile_height);
        let mut planes = args.frame.as_frame_mut().planes_mut();
        let Some(mut plane) = planes.pop() else {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "tile percentile contrast frame has no luma plane",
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
                self.histogram.fill(0);
                for y in y0..y1 {
                    let row_start = y.saturating_mul(stride);
                    let row = data
                        .get(row_start..row_start.saturating_add(stride))
                        .ok_or(EidosError::InvalidFrameDescriptor {
                            reason: "tile percentile contrast source row is outside frame data",
                        })?;
                    for value in &row[x0..x1] {
                        self.histogram[*value as usize] =
                            self.histogram[*value as usize].saturating_add(1);
                    }
                }
                let total = (x1 - x0).saturating_mul(y1 - y0) as u32;
                if total == 0 {
                    continue;
                }
                let low = percentile_from_histogram(
                    &self.histogram,
                    total,
                    self.config.low_percentile_milli,
                );
                let high = percentile_from_histogram(
                    &self.histogram,
                    total,
                    self.config.high_percentile_milli,
                );
                if low >= high {
                    continue;
                }
                let low_i = low as i32;
                let range = (high as i32 - low_i).max(1);
                for y in y0..y1 {
                    let row_start = y.saturating_mul(stride);
                    let row = data.get_mut(row_start..row_start.saturating_add(stride)).ok_or(
                        EidosError::InvalidFrameDescriptor {
                            reason: "tile percentile contrast destination row is outside frame data",
                        },
                    )?;
                    for value in &mut row[x0..x1] {
                        let scaled = ((*value as i32 - low_i) * 255 + range / 2) / range;
                        *value = scaled.clamp(0, 255) as u8;
                    }
                }
            }
        }
        Ok(())
    }
}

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
