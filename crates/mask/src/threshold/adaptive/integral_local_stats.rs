use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::window_stats::{
    WindowStatsBuffers, integral_fits, integral_window_rows, window_fits,
};

impl SauvolaThreshold {
    pub fn new(config: LocalThresholdConfig) -> Self {
        Self {
            config,
            scratch: Scratch::new(),
            window: WindowStatsBuffers::new(),
            parallel: ParallelWindow::new(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskSauvolaThreshold),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        const PATHS: &[CvPathDeclaration] =
            &luma_to_mask_paths(CvOperationId::MaskSauvolaThreshold);
        PATHS
    }

    pub fn config(&self) -> LocalThresholdConfig {
        self.config
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.parallel.add_to(self.serial_scratch_diagnostics())
    }

    fn serial_scratch_diagnostics(&self) -> ScratchDiagnostics {
        with_window_bytes(self.scratch.diagnostics(), &self.window)
    }

    pub fn apply(&mut self, args: ThresholdArgs<'_>) -> EidosResult<()> {
        let (src, dst_format) = (args.src, args.dst.as_frame().descriptor().fourcc);
        let (config, scratch, window) = (self.config, &mut self.scratch, &mut self.window);
        let parallel = &mut self.parallel;
        measure_luma_threshold_executor(
            &mut self.metrics,
            src.frame_ref(),
            dst_format,
            full_region(src.frame_ref()),
            || {
                let mut args = args;
                let mode = LocalThresholdMode::Sauvola;
                if let Some(executor) = local_stats_parallel(&mut args, config, mode, parallel)? {
                    return Ok(executor);
                }
                local_stats_threshold(args, config, mode, scratch, window)
                    .map(|()| ExecutionSummary::serial())
            },
        )
    }
}

eidos_core::impl_cv_instrumented_op!(SauvolaThreshold, CvOperationId::MaskSauvolaThreshold);

impl NiblackThreshold {
    pub fn new(config: LocalThresholdConfig) -> Self {
        Self {
            config,
            scratch: Scratch::new(),
            window: WindowStatsBuffers::new(),
            parallel: ParallelWindow::new(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskNiblackThreshold),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        const PATHS: &[CvPathDeclaration] =
            &luma_to_mask_paths(CvOperationId::MaskNiblackThreshold);
        PATHS
    }

    pub fn config(&self) -> LocalThresholdConfig {
        self.config
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.parallel.add_to(self.serial_scratch_diagnostics())
    }

    fn serial_scratch_diagnostics(&self) -> ScratchDiagnostics {
        with_window_bytes(self.scratch.diagnostics(), &self.window)
    }

    pub fn apply(&mut self, args: ThresholdArgs<'_>) -> EidosResult<()> {
        let (src, dst_format) = (args.src, args.dst.as_frame().descriptor().fourcc);
        let (config, scratch, window) = (self.config, &mut self.scratch, &mut self.window);
        let parallel = &mut self.parallel;
        measure_luma_threshold_executor(
            &mut self.metrics,
            src.frame_ref(),
            dst_format,
            full_region(src.frame_ref()),
            || {
                let mut args = args;
                let mode = LocalThresholdMode::Niblack;
                if let Some(executor) = local_stats_parallel(&mut args, config, mode, parallel)? {
                    return Ok(executor);
                }
                local_stats_threshold(args, config, mode, scratch, window)
                    .map(|()| ExecutionSummary::serial())
            },
        )
    }
}

eidos_core::impl_cv_instrumented_op!(NiblackThreshold, CvOperationId::MaskNiblackThreshold);

impl IntegralSauvolaThreshold {
    pub fn new(config: LocalThresholdConfig) -> Self {
        Self {
            config,
            integral: Vec::new(),
            squared_integral: Vec::new(),
            window: WindowStatsBuffers::new(),
            parallel: ParallelWindow::new(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskIntegralSauvolaThreshold),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        const PATHS: &[CvPathDeclaration] =
            &luma_to_mask_paths(CvOperationId::MaskIntegralSauvolaThreshold);
        PATHS
    }

    pub fn config(&self) -> LocalThresholdConfig {
        self.config
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.parallel.add_to(self.serial_scratch_diagnostics())
    }

    fn serial_scratch_diagnostics(&self) -> ScratchDiagnostics {
        with_window_bytes(
            integral_local_stats_diagnostics(&self.integral, &self.squared_integral),
            &self.window,
        )
    }

    pub fn apply(&mut self, args: ThresholdArgs<'_>) -> EidosResult<()> {
        let (src, dst_format) = (args.src, args.dst.as_frame().descriptor().fourcc);
        let Self {
            config,
            integral,
            squared_integral,
            window,
            parallel,
            metrics,
        } = self;
        measure_luma_threshold_executor(
            metrics,
            src.frame_ref(),
            dst_format,
            full_region(src.frame_ref()),
            || {
                let mut args = args;
                let mode = LocalThresholdMode::Sauvola;
                let (width, height) = (src.descriptor().width, src.descriptor().height);
                if integral_fits(width as usize, height as usize)
                    && let Some(executor) =
                        local_stats_parallel(&mut args, *config, mode, parallel)?
                {
                    return Ok(executor);
                }
                integral_local_stats_threshold(
                    args,
                    *config,
                    mode,
                    integral,
                    squared_integral,
                    window,
                )
                .map(|()| ExecutionSummary::serial())
            },
        )
    }

    pub fn apply_with_output<'a>(
        &mut self,
        args: ThresholdOutputArgs<'a>,
    ) -> EidosResult<MaskOutputResult<'a>> {
        apply_threshold_output(args, |src, dst| self.apply(ThresholdArgs { src, dst }))
    }
}

eidos_core::impl_cv_instrumented_op!(
    IntegralSauvolaThreshold,
    CvOperationId::MaskIntegralSauvolaThreshold
);

impl IntegralNiblackThreshold {
    pub fn new(config: LocalThresholdConfig) -> Self {
        Self {
            config,
            integral: Vec::new(),
            squared_integral: Vec::new(),
            window: WindowStatsBuffers::new(),
            parallel: ParallelWindow::new(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskIntegralNiblackThreshold),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        const PATHS: &[CvPathDeclaration] =
            &luma_to_mask_paths(CvOperationId::MaskIntegralNiblackThreshold);
        PATHS
    }

    pub fn config(&self) -> LocalThresholdConfig {
        self.config
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.parallel.add_to(self.serial_scratch_diagnostics())
    }

    fn serial_scratch_diagnostics(&self) -> ScratchDiagnostics {
        with_window_bytes(
            integral_local_stats_diagnostics(&self.integral, &self.squared_integral),
            &self.window,
        )
    }

    pub fn apply(&mut self, args: ThresholdArgs<'_>) -> EidosResult<()> {
        let (src, dst_format) = (args.src, args.dst.as_frame().descriptor().fourcc);
        let Self {
            config,
            integral,
            squared_integral,
            window,
            parallel,
            metrics,
        } = self;
        measure_luma_threshold_executor(
            metrics,
            src.frame_ref(),
            dst_format,
            full_region(src.frame_ref()),
            || {
                let mut args = args;
                let mode = LocalThresholdMode::Niblack;
                let (width, height) = (src.descriptor().width, src.descriptor().height);
                if integral_fits(width as usize, height as usize)
                    && let Some(executor) =
                        local_stats_parallel(&mut args, *config, mode, parallel)?
                {
                    return Ok(executor);
                }
                integral_local_stats_threshold(
                    args,
                    *config,
                    mode,
                    integral,
                    squared_integral,
                    window,
                )
                .map(|()| ExecutionSummary::serial())
            },
        )
    }

    pub fn apply_with_output<'a>(
        &mut self,
        args: ThresholdOutputArgs<'a>,
    ) -> EidosResult<MaskOutputResult<'a>> {
        apply_threshold_output(args, |src, dst| self.apply(ThresholdArgs { src, dst }))
    }
}

eidos_core::impl_cv_instrumented_op!(
    IntegralNiblackThreshold,
    CvOperationId::MaskIntegralNiblackThreshold
);

fn integral_local_stats_diagnostics(
    integral: &Vec<u32>,
    squared_integral: &Vec<u64>,
) -> ScratchDiagnostics {
    let bytes = integral
        .capacity()
        .saturating_mul(core::mem::size_of::<u32>())
        .saturating_add(
            squared_integral
                .capacity()
                .saturating_mul(core::mem::size_of::<u64>()),
        );
    ScratchDiagnostics {
        live_bytes: bytes,
        capacity_bytes: bytes,
        peak_capacity_bytes: bytes,
        ..ScratchDiagnostics::default()
    }
}

fn integral_local_stats_threshold(
    args: ThresholdArgs<'_>,
    config: LocalThresholdConfig,
    mode: LocalThresholdMode,
    integral: &mut Vec<u32>,
    squared_integral: &mut Vec<u64>,
    window: &mut WindowStatsBuffers,
) -> EidosResult<()> {
    let source = luma_source(args.src, LumaPolicy::PreferNative)?;
    validate_same_dimensions(args.src, args.dst.as_frame())?;
    validate_mask_dst(args.dst)?;
    validate_no_alias_if_required(args.src, args.dst.as_frame())?;
    validate_writable(args.dst.as_frame_mut())?;

    let source_rows = source.rows()?;
    let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
    if source_rows.len() != dst_rows.len() || source_rows.width() != dst_rows.row_bytes() {
        return Err(EidosError::IncompatibleFrames {
            reason: "integral local statistics threshold source luma shape and destination mask shape differ",
        });
    }
    let (width, height) = (source_rows.width(), source_rows.len());
    if window_fits(config.radius, width, height) && integral_fits(width, height) {
        let k_milli = config.k_milli;
        return match mode {
            LocalThresholdMode::Sauvola => integral_window_rows(
                LocalStatsRule::<true> { k_milli },
                config.radius,
                &source_rows,
                &mut dst_rows,
                window,
            ),
            LocalThresholdMode::Niblack => integral_window_rows(
                LocalStatsRule::<false> { k_milli },
                config.radius,
                &source_rows,
                &mut dst_rows,
                window,
            ),
        };
    }
    integral_local_stats_threshold_rows(
        config,
        mode,
        source_rows,
        &mut dst_rows,
        integral,
        squared_integral,
    )
}

pub(super) fn integral_local_stats_threshold_rows(
    config: LocalThresholdConfig,
    mode: LocalThresholdMode,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    integral: &mut Vec<u32>,
    squared_integral: &mut Vec<u64>,
) -> EidosResult<()> {
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return integral_local_stats_threshold_strided_rows::<1>(
            config,
            mode,
            src,
            dst,
            integral,
            squared_integral,
        );
    }
    if src.kind() == LumaSourceKind::Yuyv {
        return integral_local_stats_threshold_strided_rows::<2>(
            config,
            mode,
            src,
            dst,
            integral,
            squared_integral,
        );
    }

    let height = src.len();
    let width = src.width();
    let stride = width.saturating_add(1);
    integral.clear();
    squared_integral.clear();
    integral.resize(stride.saturating_mul(height.saturating_add(1)), 0);
    squared_integral.resize(stride.saturating_mul(height.saturating_add(1)), 0);

    for y in 0..height {
        let row = src.row(y)?;
        let mut row_sum = 0u32;
        let mut row_squared_sum = 0u64;
        for x in 0..width {
            let value = u32::from(row.value(x)?);
            row_sum = row_sum.saturating_add(value);
            row_squared_sum =
                row_squared_sum.saturating_add(u64::from(value.saturating_mul(value)));
            integral[(y + 1) * stride + x + 1] =
                integral[y * stride + x + 1].saturating_add(row_sum);
            squared_integral[(y + 1) * stride + x + 1] =
                squared_integral[y * stride + x + 1].saturating_add(row_squared_sum);
        }
    }
    integral_local_stats_emit_rows(config, mode, src, dst, integral, squared_integral, stride)
}

fn integral_local_stats_threshold_strided_rows<const STRIDE: usize>(
    config: LocalThresholdConfig,
    mode: LocalThresholdMode,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    integral: &mut Vec<u32>,
    squared_integral: &mut Vec<u64>,
) -> EidosResult<()> {
    let height = src.len();
    let width = src.width();
    let stride = width.saturating_add(1);
    integral.clear();
    squared_integral.clear();
    integral.resize(stride.saturating_mul(height.saturating_add(1)), 0);
    squared_integral.resize(stride.saturating_mul(height.saturating_add(1)), 0);

    for y in 0..height {
        let row = src.row(y)?;
        let data = row.data();
        let mut row_sum = 0u32;
        let mut row_squared_sum = 0u64;
        for x in 0..width {
            let value = u32::from(data[x * STRIDE]);
            row_sum = row_sum.saturating_add(value);
            row_squared_sum =
                row_squared_sum.saturating_add(u64::from(value.saturating_mul(value)));
            integral[(y + 1) * stride + x + 1] =
                integral[y * stride + x + 1].saturating_add(row_sum);
            squared_integral[(y + 1) * stride + x + 1] =
                squared_integral[y * stride + x + 1].saturating_add(row_squared_sum);
        }
    }

    let radius = config.radius;
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "integral local statistics threshold source row is outside frame data",
            });
            return;
        };
        let src_data = src_row.data();
        emit_integral_local_stats_row(
            IntegralLocalStatsRowContext {
                config,
                mode,
                y,
                radius,
                height: src.len(),
                width: src.width(),
                integral,
                squared_integral,
                stride,
            },
            |x| src_data[x * STRIDE],
            dst_row.data(),
        );
    });
    result
}

fn integral_local_stats_emit_rows(
    config: LocalThresholdConfig,
    mode: LocalThresholdMode,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    integral: &[u32],
    squared_integral: &[u64],
    stride: usize,
) -> EidosResult<()> {
    let radius = config.radius;
    let height = src.len();
    let width = src.width();
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "integral local statistics threshold source row is outside frame data",
            });
            return;
        };
        emit_integral_local_stats_row(
            IntegralLocalStatsRowContext {
                config,
                mode,
                y,
                radius,
                height,
                width,
                integral,
                squared_integral,
                stride,
            },
            |x| match src_row.value(x) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    0
                }
            },
            dst_row.data(),
        );
    });
    result
}

struct IntegralLocalStatsRowContext<'a> {
    config: LocalThresholdConfig,
    mode: LocalThresholdMode,
    y: usize,
    radius: usize,
    height: usize,
    width: usize,
    integral: &'a [u32],
    squared_integral: &'a [u64],
    stride: usize,
}

fn emit_integral_local_stats_row(
    ctx: IntegralLocalStatsRowContext<'_>,
    mut value_at: impl FnMut(usize) -> u8,
    dst: &mut [u8],
) {
    let y0 = ctx.y.saturating_sub(ctx.radius);
    let y1 = ctx
        .y
        .saturating_add(ctx.radius)
        .saturating_add(1)
        .min(ctx.height);
    for (x, dst) in dst.iter_mut().enumerate().take(ctx.width) {
        let x0 = x.saturating_sub(ctx.radius);
        let x1 = x
            .saturating_add(ctx.radius)
            .saturating_add(1)
            .min(ctx.width);
        let sum = integral_window_sum(ctx.integral, ctx.stride, x0, y0, x1, y1);
        let squared_sum = integral_window_sum_u64(ctx.squared_integral, ctx.stride, x0, y0, x1, y1);
        let count = (x1 - x0).saturating_mul(y1 - y0) as u32;
        *dst = local_stats_threshold_value(
            value_at(x),
            sum,
            squared_sum,
            count,
            ctx.config.k_milli,
            ctx.mode,
        );
    }
}

fn integral_window_sum_u64(
    integral: &[u64],
    stride: usize,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
) -> u64 {
    integral[y1 * stride + x1]
        .saturating_add(integral[y0 * stride + x0])
        .saturating_sub(integral[y0 * stride + x1])
        .saturating_sub(integral[y1 * stride + x0])
}

/// The Rayon route of the Sauvola and Niblack thresholds. The integral
/// variants share it: while `window_fits` and `integral_fits` hold, their
/// wrapping integral window sums equal the sliding box sums, so the output
/// is the same.
fn local_stats_parallel(
    args: &mut ThresholdArgs<'_>,
    config: LocalThresholdConfig,
    mode: LocalThresholdMode,
    parallel: &mut ParallelWindow,
) -> EidosResult<Option<ExecutionSummary>> {
    let k_milli = config.k_milli;
    try_parallel(
        args.src.frame_ref(),
        &mut *args.dst,
        |rows, dst| match mode {
            LocalThresholdMode::Sauvola => {
                parallel.stats(LocalStatsRule::<true> { k_milli }, config.radius, rows, dst)
            }
            LocalThresholdMode::Niblack => parallel.stats(
                LocalStatsRule::<false> { k_milli },
                config.radius,
                rows,
                dst,
            ),
        },
    )
}
