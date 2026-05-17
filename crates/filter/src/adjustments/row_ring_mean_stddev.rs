use super::*;

impl RowRingMeanStddevNormalize {
    pub fn new(config: RowRingMeanStddevNormalizeConfig) -> Self {
        Self {
            config,
            column_sums: Vec::new(),
            column_squared_sums: Vec::new(),
        }
    }

    pub fn config(&self) -> RowRingMeanStddevNormalizeConfig {
        self.config
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.column_sums
            .capacity()
            .saturating_mul(std::mem::size_of::<u32>())
            .saturating_add(
                self.column_squared_sums
                    .capacity()
                    .saturating_mul(std::mem::size_of::<u64>()),
            )
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn apply(&mut self, args: FrameToFrameArgs<'_>) -> EidosResult<()> {
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_luma_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        if self.config.target_stddev == 0 || self.config.min_stddev == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "row-ring mean/stddev normalization stddev values must be non-zero",
            });
        }

        let src = luma_source(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        if src_rows.len() != dst_rows.len() || src_rows.width() != dst_rows.row_bytes() {
            return Err(EidosError::IncompatibleFrames {
                reason: "row-ring mean/stddev normalize source and destination luma shapes differ",
            });
        }

        let width = src_rows.width();
        let height = src_rows.len();
        if width == 0 || height == 0 {
            return Ok(());
        }

        self.column_sums.clear();
        self.column_squared_sums.clear();
        self.column_sums.resize(width, 0);
        self.column_squared_sums.resize(width, 0);

        let radius = self.config.radius;
        let target_mean = self.config.target_mean as f32;
        let target_stddev = self.config.target_stddev as f32;
        let min_stddev = self.config.min_stddev as f32;

        let mut result = Ok(());
        let mut summed_y_min = 0usize;
        let mut summed_y_max = 0usize;
        dst_rows.for_each_row_mut(|y, mut dst_row| {
            if result.is_err() {
                return;
            }
            let y_min = y.saturating_sub(radius);
            let y_max = y.saturating_add(radius).saturating_add(1).min(height);
            while summed_y_max < y_max {
                if let Err(err) = add_row(
                    &src_rows,
                    summed_y_max,
                    &mut self.column_sums,
                    &mut self.column_squared_sums,
                ) {
                    result = Err(err);
                    return;
                }
                summed_y_max += 1;
            }
            while summed_y_min < y_min {
                if let Err(err) = subtract_row(
                    &src_rows,
                    summed_y_min,
                    &mut self.column_sums,
                    &mut self.column_squared_sums,
                ) {
                    result = Err(err);
                    return;
                }
                summed_y_min += 1;
            }

            let vertical_count = summed_y_max.saturating_sub(summed_y_min).max(1);
            let src_row = match src_rows.row(y) {
                Ok(row) => row,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            let src_data = matches!(
                src_row.kind(),
                LumaSourceKind::Native | LumaSourceKind::Nv12
            )
            .then(|| src_row.data());
            let dst_data = dst_row.data();

            let mut summed_x_min = 0usize;
            let mut summed_x_max = 0usize;
            let mut window_sum = 0u32;
            let mut window_squared_sum = 0u64;
            for x in 0..width {
                let x_min = x.saturating_sub(radius);
                let x_max = x.saturating_add(radius).saturating_add(1).min(width);
                while summed_x_max < x_max {
                    window_sum = window_sum.saturating_add(self.column_sums[summed_x_max]);
                    window_squared_sum =
                        window_squared_sum.saturating_add(self.column_squared_sums[summed_x_max]);
                    summed_x_max += 1;
                }
                while summed_x_min < x_min {
                    window_sum = window_sum.saturating_sub(self.column_sums[summed_x_min]);
                    window_squared_sum =
                        window_squared_sum.saturating_sub(self.column_squared_sums[summed_x_min]);
                    summed_x_min += 1;
                }

                let horizontal_count = summed_x_max.saturating_sub(summed_x_min).max(1);
                let count = horizontal_count.saturating_mul(vertical_count).max(1) as f32;
                let mean = window_sum as f32 / count;
                let variance = (window_squared_sum as f32 / count - mean * mean).max(0.0);
                let stddev = variance.sqrt().max(min_stddev);
                let value = if let Some(data) = src_data {
                    data[x] as f32
                } else {
                    match src_row.value(x) {
                        Ok(value) => value as f32,
                        Err(err) => {
                            result = Err(err);
                            return;
                        }
                    }
                };
                let normalized = ((value - mean) * (target_stddev / stddev)) + target_mean;
                dst_data[x] = normalized.round().clamp(0.0, 255.0) as u8;
            }
        });
        result
    }
}

fn add_row(
    rows: &eidos_frame::LumaRows<'_>,
    y: usize,
    sums: &mut [u32],
    squared_sums: &mut [u64],
) -> EidosResult<()> {
    let row = rows.row(y)?;
    if matches!(row.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        for (x, value) in row.data().iter().copied().enumerate().take(rows.width()) {
            let value = u32::from(value);
            sums[x] = sums[x].saturating_add(value);
            squared_sums[x] =
                squared_sums[x].saturating_add(u64::from(value.saturating_mul(value)));
        }
    } else {
        for x in 0..rows.width() {
            let value = u32::from(row.value(x)?);
            sums[x] = sums[x].saturating_add(value);
            squared_sums[x] =
                squared_sums[x].saturating_add(u64::from(value.saturating_mul(value)));
        }
    }
    Ok(())
}

fn subtract_row(
    rows: &eidos_frame::LumaRows<'_>,
    y: usize,
    sums: &mut [u32],
    squared_sums: &mut [u64],
) -> EidosResult<()> {
    let row = rows.row(y)?;
    if matches!(row.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        for (x, value) in row.data().iter().copied().enumerate().take(rows.width()) {
            let value = u32::from(value);
            sums[x] = sums[x].saturating_sub(value);
            squared_sums[x] =
                squared_sums[x].saturating_sub(u64::from(value.saturating_mul(value)));
        }
    } else {
        for x in 0..rows.width() {
            let value = u32::from(row.value(x)?);
            sums[x] = sums[x].saturating_sub(value);
            squared_sums[x] =
                squared_sums[x].saturating_sub(u64::from(value.saturating_mul(value)));
        }
    }
    Ok(())
}
