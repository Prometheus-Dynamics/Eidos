use super::*;

impl MeanSauvolaCascadeThreshold {
    pub fn new(config: MeanSauvolaCascadeThresholdConfig) -> Self {
        Self {
            config,
            scratch: Scratch::new(),
            column_sums: Vec::new(),
            column_squared_sums: Vec::new(),
            metrics: eidos_core::CvMetricsState::new(
                CvOperationId::MaskMeanSauvolaCascadeThreshold,
            ),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        const PATHS: &[CvPathDeclaration] =
            &luma_to_mask_paths(CvOperationId::MaskMeanSauvolaCascadeThreshold);
        PATHS
    }

    pub fn config(&self) -> MeanSauvolaCascadeThresholdConfig {
        self.config
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        let mut diagnostics = self.scratch.diagnostics();
        let extra_bytes = self
            .column_sums
            .capacity()
            .saturating_mul(std::mem::size_of::<u32>())
            .saturating_add(
                self.column_squared_sums
                    .capacity()
                    .saturating_mul(std::mem::size_of::<u64>()),
            );
        diagnostics.live_bytes = diagnostics.live_bytes.saturating_add(extra_bytes);
        diagnostics.capacity_bytes = diagnostics.capacity_bytes.saturating_add(extra_bytes);
        diagnostics.peak_capacity_bytes =
            diagnostics.peak_capacity_bytes.saturating_add(extra_bytes);
        diagnostics
    }

    pub fn apply(&mut self, args: ThresholdArgs<'_>) -> EidosResult<()> {
        let dst_format = args.dst.as_frame().descriptor().fourcc;
        let Self {
            config,
            scratch,
            column_sums,
            column_squared_sums,
            metrics,
        } = self;
        measure_luma_threshold(metrics, args.src, dst_format, full_region(args.src), || {
            let source = luma_source(args.src, LumaPolicy::PreferNative)?;
            validate_same_dimensions(args.src, args.dst.as_frame())?;
            validate_mask_dst(args.dst)?;
            validate_no_alias_if_required(args.src, args.dst.as_frame())?;
            validate_writable(args.dst.as_frame_mut())?;

            let source_rows = source.rows()?;
            let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
            if source_rows.len() != dst_rows.len() || source_rows.width() != dst_rows.row_bytes() {
                return Err(EidosError::IncompatibleFrames {
                    reason: "mean-Sauvola cascade source luma shape and destination mask shape differ",
                });
            }
            mean_sauvola_cascade_threshold_rows(
                *config,
                source_rows,
                &mut dst_rows,
                scratch,
                column_sums,
                column_squared_sums,
            )
        })
    }

    pub fn apply_with_output<'a>(
        &mut self,
        args: ThresholdOutputArgs<'a>,
    ) -> EidosResult<MaskOutputResult<'a>> {
        apply_threshold_output(args, |src, dst| self.apply(ThresholdArgs { src, dst }))
    }
}

eidos_core::impl_cv_instrumented_op!(
    MeanSauvolaCascadeThreshold,
    CvOperationId::MaskMeanSauvolaCascadeThreshold
);

fn mean_sauvola_cascade_threshold_rows(
    config: MeanSauvolaCascadeThresholdConfig,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
    retained_column_sums: &mut Vec<u32>,
    retained_column_squared_sums: &mut Vec<u64>,
) -> EidosResult<()> {
    let height = src.len();
    let width = src.width();
    let radius = config.radius;
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        if config.radius == 3 {
            return mean_sauvola_cascade_threshold_radius3_strided_rows::<1>(
                config, src, dst, scratch,
            );
        }
        return mean_sauvola_cascade_threshold_strided_rows::<1>(
            config,
            src,
            dst,
            retained_column_sums,
            retained_column_squared_sums,
        );
    }
    if src.kind() == LumaSourceKind::Yuyv {
        if config.radius == 3 {
            return mean_sauvola_cascade_threshold_radius3_strided_rows::<2>(
                config, src, dst, scratch,
            );
        }
        return mean_sauvola_cascade_threshold_strided_rows::<2>(
            config,
            src,
            dst,
            retained_column_sums,
            retained_column_squared_sums,
        );
    }
    let pixels = width.saturating_mul(height);
    let (values, column_sums, column_squared_sums) = scratch.local_threshold_buffers(pixels, width);
    column_sums.fill(0);
    column_squared_sums.fill(0);

    for y in 0..height {
        let row = src.row(y)?;
        for x in 0..width {
            values[y * width + x] = row.value(x)?;
        }
    }

    let mut summed_y_min = 0usize;
    let mut summed_y_max = 0usize;
    if height > 0 {
        summed_y_max = radius.min(height.saturating_sub(1));
        for yy in summed_y_min..=summed_y_max {
            let row_start = yy * width;
            for x in 0..width {
                let value = u32::from(values[row_start + x]);
                column_sums[x] = column_sums[x].saturating_add(value);
                column_squared_sums[x] =
                    column_squared_sums[x].saturating_add(u64::from(value.saturating_mul(value)));
            }
        }
    }

    dst.for_each_row_mut(|y, mut dst_row| {
        let y_min = y.saturating_sub(radius);
        let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
        while summed_y_min < y_min {
            let row_start = summed_y_min * width;
            for x in 0..width {
                let value = u32::from(values[row_start + x]);
                column_sums[x] = column_sums[x].saturating_sub(value);
                column_squared_sums[x] =
                    column_squared_sums[x].saturating_sub(u64::from(value.saturating_mul(value)));
            }
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let row_start = summed_y_max * width;
            for x in 0..width {
                let value = u32::from(values[row_start + x]);
                column_sums[x] = column_sums[x].saturating_add(value);
                column_squared_sums[x] =
                    column_squared_sums[x].saturating_add(u64::from(value.saturating_mul(value)));
            }
        }

        if width == 0 {
            return;
        }
        let mut x_min = 0usize;
        let mut x_max = radius.min(width.saturating_sub(1));
        let mut window_sum = 0u32;
        let mut window_squared_sum = 0u64;
        for x in x_min..=x_max {
            window_sum = window_sum.saturating_add(column_sums[x]);
            window_squared_sum = window_squared_sum.saturating_add(column_squared_sums[x]);
        }
        let window_height = (summed_y_max - summed_y_min + 1) as u32;
        let dst_data = dst_row.data();
        for x in 0..width {
            let count = ((x_max - x_min + 1) as u32).saturating_mul(window_height);
            let value = values[y * width + x];
            dst_data[x] = mean_sauvola_cascade_threshold_value(
                value,
                window_sum,
                window_squared_sum,
                count,
                config,
            );
            if x + 1 < width {
                let next_x_min = (x + 1).saturating_sub(radius);
                let next_x_max = (x + 1).saturating_add(radius).min(width.saturating_sub(1));
                while x_min < next_x_min {
                    window_sum = window_sum.saturating_sub(column_sums[x_min]);
                    window_squared_sum =
                        window_squared_sum.saturating_sub(column_squared_sums[x_min]);
                    x_min += 1;
                }
                while x_max < next_x_max {
                    x_max += 1;
                    window_sum = window_sum.saturating_add(column_sums[x_max]);
                    window_squared_sum =
                        window_squared_sum.saturating_add(column_squared_sums[x_max]);
                }
            }
        }
    });
    Ok(())
}

fn mean_sauvola_cascade_threshold_radius3_strided_rows<const STRIDE: usize>(
    config: MeanSauvolaCascadeThresholdConfig,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
) -> EidosResult<()> {
    let height = src.len();
    let width = src.width();
    let (column_sums, column_squared_sums) = scratch.local_threshold_radius3_buffers(width);
    column_sums.fill(0);
    column_squared_sums.fill(0);

    let mut summed_y_min = 0usize;
    let mut summed_y_max = 0usize;
    if height > 0 {
        summed_y_max = 3.min(height.saturating_sub(1));
        for yy in summed_y_min..=summed_y_max {
            add_strided_local_stats_radius3_row::<STRIDE>(
                src.row(yy)?.data(),
                width,
                column_sums,
                column_squared_sums,
            );
        }
    }

    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y_min = y.saturating_sub(3);
        let y_max = y.saturating_add(3).min(height.saturating_sub(1));
        while summed_y_min < y_min {
            let Ok(row) = src.row(summed_y_min) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "mean-Sauvola cascade radius-3 source row is outside frame data",
                });
                return;
            };
            subtract_strided_local_stats_radius3_row::<STRIDE>(
                row.data(),
                width,
                column_sums,
                column_squared_sums,
            );
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let Ok(row) = src.row(summed_y_max) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "mean-Sauvola cascade radius-3 source row is outside frame data",
                });
                return;
            };
            add_strided_local_stats_radius3_row::<STRIDE>(
                row.data(),
                width,
                column_sums,
                column_squared_sums,
            );
        }

        if width == 0 {
            return;
        }
        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "mean-Sauvola cascade radius-3 source row is outside frame data",
            });
            return;
        };
        mean_sauvola_cascade_threshold_radius3_strided_row::<STRIDE>(
            src_row.data(),
            column_sums,
            column_squared_sums,
            dst_row.data(),
            width,
            (summed_y_max - summed_y_min + 1) as u32,
            config,
        );
    });
    result
}

fn mean_sauvola_cascade_threshold_radius3_strided_row<const STRIDE: usize>(
    src_data: &[u8],
    column_sums: &[u16],
    column_squared_sums: &[u32],
    dst_data: &mut [u8],
    width: usize,
    vertical_count: u32,
    config: MeanSauvolaCascadeThresholdConfig,
) {
    const RADIUS: usize = 3;
    const FULL_WIDTH: u32 = 7;
    if width == 0 {
        return;
    }
    let k = config.sauvola_k_milli as f32 * 0.001;
    let left_end = width.min(RADIUS);
    for x in 0..left_end {
        let (window_sum, window_squared_sum, horizontal_count) =
            radius3_local_stats_edge_window(column_sums, column_squared_sums, width, x);
        dst_data[x] = mean_sauvola_cascade_threshold_radius3_value(
            src_data[x * STRIDE],
            window_sum,
            window_squared_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            config.mean_offset,
            config.confidence_margin,
            k,
        );
    }

    if width > RADIUS * 2 {
        let mut window_sum = column_sums[..FULL_WIDTH as usize]
            .iter()
            .copied()
            .map(u32::from)
            .sum::<u32>();
        let mut window_squared_sum = column_squared_sums[..FULL_WIDTH as usize]
            .iter()
            .copied()
            .sum::<u32>();
        let count = FULL_WIDTH.saturating_mul(vertical_count).max(1);
        let interior_end = width - RADIUS;
        for x in RADIUS..interior_end {
            dst_data[x] = mean_sauvola_cascade_threshold_radius3_value(
                src_data[x * STRIDE],
                window_sum,
                window_squared_sum,
                count,
                config.mean_offset,
                config.confidence_margin,
                k,
            );
            if x + 1 < interior_end {
                window_sum = window_sum
                    .saturating_sub(u32::from(column_sums[x - RADIUS]))
                    .saturating_add(u32::from(column_sums[x + RADIUS + 1]));
                window_squared_sum = window_squared_sum
                    .saturating_sub(column_squared_sums[x - RADIUS])
                    .saturating_add(column_squared_sums[x + RADIUS + 1]);
            }
        }
    }

    let right_start = if width > RADIUS * 2 {
        width - RADIUS
    } else {
        left_end
    };
    for x in right_start..width {
        let (window_sum, window_squared_sum, horizontal_count) =
            radius3_local_stats_edge_window(column_sums, column_squared_sums, width, x);
        dst_data[x] = mean_sauvola_cascade_threshold_radius3_value(
            src_data[x * STRIDE],
            window_sum,
            window_squared_sum,
            horizontal_count.saturating_mul(vertical_count).max(1),
            config.mean_offset,
            config.confidence_margin,
            k,
        );
    }
}

#[inline]
fn mean_sauvola_cascade_threshold_radius3_value(
    value: u8,
    window_sum: u32,
    window_squared_sum: u32,
    count: u32,
    mean_offset: i16,
    confidence_margin: u8,
    sauvola_k: f32,
) -> u8 {
    let adjusted = i32::from(value) + i32::from(mean_offset);
    if adjusted < 0 {
        return 0;
    }
    let value_scaled = (adjusted as i64).saturating_mul(i64::from(count));
    let mean_scaled = i64::from(window_sum);
    let margin_scaled = i64::from(confidence_margin).saturating_mul(i64::from(count));
    if value_scaled.saturating_sub(mean_scaled).abs() > margin_scaled {
        if value_scaled >= mean_scaled { 255 } else { 0 }
    } else {
        local_stats_threshold_value_const::<true>(
            value,
            window_sum,
            u64::from(window_squared_sum),
            count.max(1) as f32,
            sauvola_k,
        )
    }
}

fn mean_sauvola_cascade_threshold_strided_rows<const STRIDE: usize>(
    config: MeanSauvolaCascadeThresholdConfig,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    column_sums: &mut Vec<u32>,
    column_squared_sums: &mut Vec<u64>,
) -> EidosResult<()> {
    let height = src.len();
    let width = src.width();
    let radius = config.radius;
    column_sums.clear();
    column_squared_sums.clear();
    column_sums.resize(width, 0);
    column_squared_sums.resize(width, 0);

    let mut summed_y_min = 0usize;
    let mut summed_y_max = 0usize;
    if height > 0 {
        summed_y_max = radius.min(height.saturating_sub(1));
        for yy in summed_y_min..=summed_y_max {
            add_cascade_strided_row::<STRIDE>(
                src.row(yy)?.data(),
                width,
                column_sums,
                column_squared_sums,
            );
        }
    }

    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y_min = y.saturating_sub(radius);
        let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
        while summed_y_min < y_min {
            let Ok(row) = src.row(summed_y_min) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "mean-Sauvola cascade source row is outside frame data",
                });
                return;
            };
            subtract_cascade_strided_row::<STRIDE>(
                row.data(),
                width,
                column_sums,
                column_squared_sums,
            );
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let Ok(row) = src.row(summed_y_max) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "mean-Sauvola cascade source row is outside frame data",
                });
                return;
            };
            add_cascade_strided_row::<STRIDE>(row.data(), width, column_sums, column_squared_sums);
        }

        if width == 0 {
            return;
        }
        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "mean-Sauvola cascade source row is outside frame data",
            });
            return;
        };
        let src_data = src_row.data();
        let dst_data = dst_row.data();
        let mut x_min = 0usize;
        let mut x_max = radius.min(width.saturating_sub(1));
        let mut window_sum = 0u32;
        let mut window_squared_sum = 0u64;
        for x in x_min..=x_max {
            window_sum = window_sum.saturating_add(column_sums[x]);
            window_squared_sum = window_squared_sum.saturating_add(column_squared_sums[x]);
        }
        let window_height = (summed_y_max - summed_y_min + 1) as u32;
        for x in 0..width {
            let count = ((x_max - x_min + 1) as u32).saturating_mul(window_height);
            dst_data[x] = mean_sauvola_cascade_threshold_value(
                src_data[x * STRIDE],
                window_sum,
                window_squared_sum,
                count,
                config,
            );
            if x + 1 < width {
                let next_x_min = (x + 1).saturating_sub(radius);
                let next_x_max = (x + 1).saturating_add(radius).min(width.saturating_sub(1));
                while x_min < next_x_min {
                    window_sum = window_sum.saturating_sub(column_sums[x_min]);
                    window_squared_sum =
                        window_squared_sum.saturating_sub(column_squared_sums[x_min]);
                    x_min += 1;
                }
                while x_max < next_x_max {
                    x_max += 1;
                    window_sum = window_sum.saturating_add(column_sums[x_max]);
                    window_squared_sum =
                        window_squared_sum.saturating_add(column_squared_sums[x_max]);
                }
            }
        }
    });
    result
}

fn add_cascade_strided_row<const STRIDE: usize>(
    row: &[u8],
    width: usize,
    column_sums: &mut [u32],
    column_squared_sums: &mut [u64],
) {
    for x in 0..width {
        let value = u32::from(row[x * STRIDE]);
        column_sums[x] = column_sums[x].saturating_add(value);
        column_squared_sums[x] =
            column_squared_sums[x].saturating_add(u64::from(value.saturating_mul(value)));
    }
}

fn subtract_cascade_strided_row<const STRIDE: usize>(
    row: &[u8],
    width: usize,
    column_sums: &mut [u32],
    column_squared_sums: &mut [u64],
) {
    for x in 0..width {
        let value = u32::from(row[x * STRIDE]);
        column_sums[x] = column_sums[x].saturating_sub(value);
        column_squared_sums[x] =
            column_squared_sums[x].saturating_sub(u64::from(value.saturating_mul(value)));
    }
}

#[inline]
fn mean_sauvola_cascade_threshold_value(
    value: u8,
    window_sum: u32,
    window_squared_sum: u64,
    count: u32,
    config: MeanSauvolaCascadeThresholdConfig,
) -> u8 {
    let count = count.max(1);
    let adjusted = i32::from(value) + i32::from(config.mean_offset);
    if adjusted < 0 {
        return 0;
    }
    let value_scaled = (adjusted as i64).saturating_mul(i64::from(count));
    let mean_scaled = i64::from(window_sum);
    let margin_scaled = i64::from(config.confidence_margin).saturating_mul(i64::from(count));
    let delta = value_scaled.saturating_sub(mean_scaled).abs();
    if delta > margin_scaled {
        if value_scaled >= mean_scaled { 255 } else { 0 }
    } else {
        local_stats_threshold_value(
            value,
            window_sum,
            window_squared_sum,
            count,
            config.sauvola_k_milli,
            LocalThresholdMode::Sauvola,
        )
    }
}
