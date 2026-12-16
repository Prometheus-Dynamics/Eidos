use super::window_normalize::NormalizeRule;
use super::*;
use crate::blur::{
    luma_filter_input_bytes, luma_filter_output_bytes, luma_filter_path, luma_source_path,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::row_execution::ExecutionSummary;
use eidos_frame::window_stats::{
    ParallelWindowStats, WindowStatsBuffers, box_window_rows, window_fits,
};

impl RowRingMeanStddevNormalize {
    pub fn new(config: RowRingMeanStddevNormalizeConfig) -> Self {
        Self {
            config,
            column_sums: Vec::new(),
            column_squared_sums: Vec::new(),
            window: WindowStatsBuffers::new(),
            parallel: ParallelWindowStats::new(),
            metrics: CvMetricsState::new(CvOperationId::FilterRowRingMeanStddevNormalize),
        }
    }

    pub fn config(&self) -> RowRingMeanStddevNormalizeConfig {
        self.config
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.column_sums
            .capacity()
            .saturating_mul(core::mem::size_of::<u32>())
            .saturating_add(
                self.column_squared_sums
                    .capacity()
                    .saturating_mul(core::mem::size_of::<u64>()),
            )
            .saturating_add(self.window.capacity_bytes())
            .saturating_add(self.parallel.capacity_bytes())
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn apply(&mut self, args: FrameToFrameArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let Self {
            config,
            column_sums,
            column_squared_sums,
            window,
            parallel,
            metrics,
        } = self;
        metrics.measure(
            descriptor.fourcc,
            args.dst.as_frame().descriptor().fourcc,
            CvDimensions::from(&descriptor),
            || {
                let ((path, executor), backend) = tallied(|| {
                    row_ring_normalize(
                        *config,
                        column_sums,
                        column_squared_sums,
                        window,
                        parallel,
                        args,
                    )
                })?;
                let pixels = luma_frame_bytes(descriptor.width, descriptor.height);
                let run = executor
                    .on(CvRun::new(path, backend))
                    .with_pixels(pixels, pixels)
                    .with_io_bytes(
                        luma_filter_input_bytes(
                            descriptor.fourcc,
                            descriptor.width,
                            descriptor.height,
                        ),
                        luma_filter_output_bytes(descriptor.width, descriptor.height),
                    );
                Ok(((), run))
            },
        )
    }
}

/// Normalizes `args.src` into `args.dst` and returns the luma path it read
/// and the executor.
fn row_ring_normalize(
    config: RowRingMeanStddevNormalizeConfig,
    column_sums: &mut Vec<u32>,
    column_squared_sums: &mut Vec<u64>,
    window: &mut WindowStatsBuffers,
    parallel: &mut ParallelWindowStats,
    args: FrameToFrameArgs<'_>,
) -> EidosResult<(CvPathKind, ExecutionSummary)> {
    validate_same_dimensions_ref(args.src, args.dst.as_frame())?;
    validate_luma_dst(args.dst)?;
    validate_no_alias_if_required_ref(args.src, args.dst.as_frame())?;
    validate_writable(args.dst.as_frame_mut())?;
    if config.target_stddev == 0 || config.min_stddev == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "row-ring mean/stddev normalization stddev values must be non-zero",
        });
    }

    let src = luma_source_ref(args.src, LumaPolicy::PreferNative)?;
    let src_rows = src.rows()?;
    let path = luma_source_path(src_rows.kind());
    let rule = NormalizeRule::new(config.target_mean, config.target_stddev, config.min_stddev);
    if let Some(executor) = parallel.run(rule, config.radius, &src_rows, args.dst.as_frame_mut())? {
        return Ok((path, executor));
    }
    let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
    if src_rows.len() != dst_rows.len() || src_rows.width() != dst_rows.row_bytes() {
        return Err(EidosError::IncompatibleFrames {
            reason: "row-ring mean/stddev normalize source and destination luma shapes differ",
        });
    }

    let width = src_rows.width();
    let height = src_rows.len();
    if width == 0 || height == 0 {
        return Ok((path, ExecutionSummary::serial()));
    }

    let radius = config.radius;
    if window_fits(radius, width, height) {
        box_window_rows(rule, radius, &src_rows, &mut dst_rows, window)?;
        return Ok((path, ExecutionSummary::serial()));
    }
    column_sums.clear();
    column_squared_sums.clear();
    column_sums.resize(width, 0);
    column_squared_sums.resize(width, 0);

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
            if let Err(err) = add_row(&src_rows, summed_y_max, column_sums, column_squared_sums) {
                result = Err(err);
                return;
            }
            summed_y_max += 1;
        }
        while summed_y_min < y_min {
            if let Err(err) =
                subtract_row(&src_rows, summed_y_min, column_sums, column_squared_sums)
            {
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
                window_sum = window_sum.saturating_add(column_sums[summed_x_max]);
                window_squared_sum =
                    window_squared_sum.saturating_add(column_squared_sums[summed_x_max]);
                summed_x_max += 1;
            }
            while summed_x_min < x_min {
                window_sum = window_sum.saturating_sub(column_sums[summed_x_min]);
                window_squared_sum =
                    window_squared_sum.saturating_sub(column_squared_sums[summed_x_min]);
                summed_x_min += 1;
            }

            let horizontal_count = summed_x_max.saturating_sub(summed_x_min).max(1);
            let count = horizontal_count.saturating_mul(vertical_count).max(1) as f32;
            let value = if let Some(data) = src_data {
                data[x]
            } else {
                match src_row.value(x) {
                    Ok(value) => value,
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                }
            };
            dst_data[x] = rule.value(value, u64::from(window_sum), window_squared_sum, count);
        }
    });
    result.map(|()| (path, ExecutionSummary::serial()))
}

crate::blur::luma_filter_paths!(
    ROW_RING_PATHS,
    row_ring_path,
    CvOperationId::FilterRowRingMeanStddevNormalize
);

eidos_core::impl_cv_instrumented_op!(
    RowRingMeanStddevNormalize,
    CvOperationId::FilterRowRingMeanStddevNormalize,
    paths = ROW_RING_PATHS
);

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
