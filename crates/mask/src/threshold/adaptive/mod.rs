use super::*;
use crate::BitMaskImage;
use crate::ThresholdPolarity;
use crate::telemetry::luma_to_mask_paths;
use crate::threshold::baseline::{
    AdaptiveGaussianThresholdWork, BradleyRothRule, LocalStatsRule, LocalThresholdMode, MeanRule,
    adaptive_gaussian_threshold_rows, adaptive_mean_threshold_bitmask,
    adaptive_mean_threshold_bitmask_range, adaptive_mean_threshold_compact_runs,
    adaptive_mean_threshold_compact_runs_mask_range, adaptive_mean_threshold_compact_runs_range,
    adaptive_mean_threshold_dark_bright_runs_range, adaptive_mean_threshold_rows,
    adaptive_mean_threshold_rows_range, adaptive_mean_threshold_runs,
    adaptive_mean_threshold_runs_range, add_strided_local_stats_radius3_row,
    binomial3_threshold_supported, box_threshold_rows, box_threshold_supported,
    local_stats_threshold, local_stats_threshold_value, local_stats_threshold_value_const,
    radius3_local_stats_edge_window, subtract_strided_local_stats_radius3_row,
    threshold_polarity_value, window_threshold_buffer_len,
};
use crate::threshold::output::apply_threshold_output;
#[allow(unused_imports)]
use eidos_core::prelude::*;
mod adaptive_mean;
mod integral_local_stats;
mod mean_sauvola;
#[cfg(test)]
mod vector_tests;
impl AdaptiveGaussianThreshold {
    pub fn new(config: AdaptiveThresholdConfig) -> Self {
        Self {
            config,
            scratch: Scratch::new(),
            column_sums: Vec::new(),
            radius3_column_sums: Vec::new(),
            radius3_packed_column_sums: Vec::new(),
            luma_row_ring: Vec::new(),
            luma_row_tags: Vec::new(),
            parallel: ParallelWindow::new(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskAdaptiveGaussianThreshold),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        ADAPTIVE_GAUSSIAN_THRESHOLD_PATHS
    }

    pub fn config(&self) -> AdaptiveThresholdConfig {
        self.config
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.parallel.add_to(self.serial_scratch_diagnostics())
    }

    fn serial_scratch_diagnostics(&self) -> ScratchDiagnostics {
        let mut diagnostics = self.scratch.diagnostics();
        let column_bytes = self
            .column_sums
            .capacity()
            .saturating_mul(core::mem::size_of::<u64>());
        let radius3_column_bytes = self
            .radius3_column_sums
            .capacity()
            .saturating_mul(core::mem::size_of::<u16>());
        let radius3_packed_column_bytes = self
            .radius3_packed_column_sums
            .capacity()
            .saturating_mul(core::mem::size_of::<u16>());
        let ring_bytes = self.luma_row_ring.capacity();
        let tag_bytes = self
            .luma_row_tags
            .capacity()
            .saturating_mul(core::mem::size_of::<usize>());
        let extra_bytes = column_bytes
            .saturating_add(radius3_column_bytes)
            .saturating_add(radius3_packed_column_bytes)
            .saturating_add(ring_bytes)
            .saturating_add(tag_bytes);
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
            radius3_column_sums,
            radius3_packed_column_sums,
            luma_row_ring,
            luma_row_tags,
            parallel,
            metrics,
        } = self;
        measure_luma_threshold_executor(
            metrics,
            args.src,
            dst_format,
            full_region(args.src),
            || {
                let mut args = args;
                let rule = MeanRule {
                    offset: config.offset,
                    polarity: ThresholdPolarity::Binary,
                };
                if config.radius == 3
                    && binomial3_threshold_supported(rule)
                    && let Some(executor) = try_parallel(&mut args, |rows, dst| {
                        parallel.threshold(rule, 3, true, rows, dst)
                    })?
                {
                    return Ok(executor);
                }
                let source = luma_source(args.src, LumaPolicy::PreferNative)?;
                validate_same_dimensions(args.src, args.dst.as_frame())?;
                validate_mask_dst(args.dst)?;
                validate_no_alias_if_required(args.src, args.dst.as_frame())?;
                validate_writable(args.dst.as_frame_mut())?;

                let source_rows = source.rows()?;
                let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
                if source_rows.len() != dst_rows.len()
                    || source_rows.width() != dst_rows.row_bytes()
                {
                    return Err(EidosError::IncompatibleFrames {
                        reason: "adaptive Gaussian threshold source luma shape and destination mask shape differ",
                    });
                }
                adaptive_gaussian_threshold_rows(
                    *config,
                    source_rows,
                    &mut dst_rows,
                    AdaptiveGaussianThresholdWork {
                        scratch,
                        column_sums,
                        radius3_column_sums,
                        radius3_packed_column_sums,
                        luma_row_ring,
                        luma_row_tags,
                    },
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
    AdaptiveGaussianThreshold,
    CvOperationId::MaskAdaptiveGaussianThreshold
);

const ADAPTIVE_GAUSSIAN_THRESHOLD_PATHS: &[CvPathDeclaration] =
    &luma_to_mask_paths(CvOperationId::MaskAdaptiveGaussianThreshold);

impl BradleyRothThreshold {
    pub fn new(config: BradleyRothThresholdConfig) -> Self {
        Self {
            config,
            integral: Vec::new(),
            column_planes: Vec::new(),
            parallel: ParallelWindow::new(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskBradleyRothThreshold),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        BRADLEY_ROTH_THRESHOLD_PATHS
    }

    pub fn config(&self) -> BradleyRothThresholdConfig {
        self.config
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.parallel.add_to(self.serial_scratch_diagnostics())
    }

    fn serial_scratch_diagnostics(&self) -> ScratchDiagnostics {
        let bytes = self
            .integral
            .capacity()
            .saturating_mul(core::mem::size_of::<u32>())
            .saturating_add(self.column_planes.capacity());
        ScratchDiagnostics {
            live_bytes: bytes,
            capacity_bytes: bytes,
            peak_capacity_bytes: bytes,
            ..ScratchDiagnostics::default()
        }
    }

    pub fn apply(&mut self, args: ThresholdArgs<'_>) -> EidosResult<()> {
        let dst_format = args.dst.as_frame().descriptor().fourcc;
        let Self {
            config,
            integral,
            column_planes,
            parallel,
            metrics,
        } = self;
        measure_luma_threshold_executor(
            metrics,
            args.src,
            dst_format,
            full_region(args.src),
            || {
                if config.sensitivity_milli > 1000 {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "Bradley-Roth threshold sensitivity must be <= 1000 milli-units",
                    });
                }
                let mut args = args;
                let rule = BradleyRothRule {
                    keep_milli: i32::from(1000 - config.sensitivity_milli),
                };
                if box_threshold_supported(rule, config.radius)
                    && let Some(executor) = try_parallel(&mut args, |rows, dst| {
                        parallel.threshold(rule, config.radius, false, rows, dst)
                    })?
                {
                    return Ok(executor);
                }
                let source = luma_source(args.src, LumaPolicy::PreferNative)?;
                validate_same_dimensions(args.src, args.dst.as_frame())?;
                validate_mask_dst(args.dst)?;
                validate_no_alias_if_required(args.src, args.dst.as_frame())?;
                validate_writable(args.dst.as_frame_mut())?;

                let source_rows = source.rows()?;
                let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
                if source_rows.len() != dst_rows.len()
                    || source_rows.width() != dst_rows.row_bytes()
                {
                    return Err(EidosError::IncompatibleFrames {
                        reason: "Bradley-Roth threshold source luma shape and destination mask shape differ",
                    });
                }
                if bradley_roth_vector_route(rule, config.radius, source_rows) {
                    column_planes.resize(window_threshold_buffer_len(source_rows), 0);
                    let rows = 0..source_rows.len();
                    return box_threshold_rows(
                        rule,
                        config.radius,
                        source_rows,
                        &mut dst_rows,
                        rows,
                        column_planes,
                    )
                    .map(|()| ExecutionSummary::serial());
                }
                bradley_roth_integral_threshold_rows(*config, source_rows, &mut dst_rows, integral)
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
    BradleyRothThreshold,
    CvOperationId::MaskBradleyRothThreshold
);

const BRADLEY_ROTH_THRESHOLD_PATHS: &[CvPathDeclaration] =
    &luma_to_mask_paths(CvOperationId::MaskBradleyRothThreshold);

impl BoxLocalHighPassThreshold {
    pub fn new(config: BoxLocalHighPassThresholdConfig) -> Self {
        Self {
            config,
            threshold: AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
                radius: config.radius,
                offset: config.dark_contrast,
            }),
        }
    }

    pub fn config(&self) -> BoxLocalHighPassThresholdConfig {
        self.config
    }

    pub fn diagnostics(&self) -> AdaptiveMeanThresholdDiagnostics {
        self.threshold.diagnostics()
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.threshold.scratch_diagnostics()
    }

    pub fn apply(&mut self, args: ThresholdArgs<'_>) -> EidosResult<()> {
        self.threshold
            .apply_with_polarity(args, ThresholdPolarity::BinaryInv)
    }

    pub fn apply_runs(&mut self, src: &FrameLease, dst: &mut RunImage) -> EidosResult<()> {
        self.threshold
            .apply_runs_with_polarity(src, dst, ThresholdPolarity::BinaryInv)
    }

    pub fn apply_runs_with_polarity(
        &mut self,
        src: &FrameLease,
        dst: &mut RunImage,
        polarity: ThresholdPolarity,
    ) -> EidosResult<()> {
        self.threshold.apply_runs_with_polarity(src, dst, polarity)
    }

    pub fn apply_runs_range(
        &mut self,
        src: &FrameLease,
        dst: &mut Vec<BinaryRun>,
        row_start: usize,
        row_end: usize,
    ) -> EidosResult<()> {
        self.threshold.apply_runs_range_with_polarity(
            src,
            dst,
            ThresholdPolarity::BinaryInv,
            row_start,
            row_end,
        )
    }

    pub fn apply_runs_range_with_polarity(
        &mut self,
        src: &FrameLease,
        dst: &mut Vec<BinaryRun>,
        polarity: ThresholdPolarity,
        row_start: usize,
        row_end: usize,
    ) -> EidosResult<()> {
        self.threshold
            .apply_runs_range_with_polarity(src, dst, polarity, row_start, row_end)
    }

    pub fn apply_dark_bright_runs_range(
        &mut self,
        src: &FrameLease,
        dark_dst: &mut Vec<BinaryRun>,
        bright_dst: &mut Vec<BinaryRun>,
        bright_offset: i16,
        row_start: usize,
        row_end: usize,
    ) -> EidosResult<()> {
        self.threshold.apply_dark_bright_runs_range(
            src,
            dark_dst,
            bright_dst,
            bright_offset,
            row_start,
            row_end,
        )
    }

    pub fn apply_compact_runs(
        &mut self,
        src: &FrameLease,
        dst: &mut CompactRunImage,
    ) -> EidosResult<()> {
        self.threshold
            .apply_compact_runs_with_polarity(src, dst, ThresholdPolarity::BinaryInv)
    }

    pub fn apply_compact_runs_range_with_polarity(
        &mut self,
        src: &FrameLease,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
        row_start: usize,
        row_end: usize,
    ) -> EidosResult<()> {
        self.threshold
            .apply_compact_runs_range_with_polarity(src, dst, polarity, row_start, row_end)
    }

    pub fn apply_compact_runs_mask_range_with_polarity(
        &mut self,
        src: &FrameLease,
        dst: &mut CompactRunImage,
        mask_rows: &mut [u8],
        polarity: ThresholdPolarity,
        row_start: usize,
        row_end: usize,
    ) -> EidosResult<()> {
        self.threshold.apply_compact_runs_mask_range_with_polarity(
            src, dst, mask_rows, polarity, row_start, row_end,
        )
    }

    pub fn apply_bitmask(&mut self, src: &FrameLease, dst: &mut BitMaskImage) -> EidosResult<()> {
        self.threshold
            .apply_bitmask_with_polarity(src, dst, ThresholdPolarity::BinaryInv)
    }

    pub fn apply_bitmask_range_with_polarity(
        &mut self,
        src: &FrameLease,
        dst: &mut BitMaskImage,
        polarity: ThresholdPolarity,
        row_start: usize,
        row_end: usize,
    ) -> EidosResult<()> {
        self.threshold
            .apply_bitmask_range_with_polarity(src, dst, polarity, row_start, row_end)
    }

    pub fn apply_roi(&mut self, args: RoiThresholdArgs<'_>) -> EidosResult<()> {
        self.threshold
            .apply_roi_with_polarity(args, ThresholdPolarity::BinaryInv)
    }

    pub fn apply_with_output<'a>(
        &mut self,
        args: ThresholdOutputArgs<'a>,
    ) -> EidosResult<MaskOutputResult<'a>> {
        apply_threshold_output(args, |src, dst| self.apply(ThresholdArgs { src, dst }))
    }
}

/// Whether Bradley-Roth runs on the vector box rows: a vector backend is
/// selected, the window fits the column planes and 32-bit lanes, and the
/// scalar route's saturating `u32` integral never saturates, so both
/// routes sum the same window.
fn bradley_roth_vector_route(
    rule: BradleyRothRule,
    radius: usize,
    src: eidos_frame::LumaRows<'_>,
) -> bool {
    let integral_max = 2 * 255 * (src.width() as u64) * (src.len() as u64);
    crate::luma_vector::vector_hardware_selected()
        && box_threshold_supported(rule, radius)
        && integral_max <= u64::from(u32::MAX)
}

fn bradley_roth_integral_threshold_rows(
    config: BradleyRothThresholdConfig,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    integral: &mut Vec<u32>,
) -> EidosResult<()> {
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return bradley_roth_integral_threshold_strided_rows::<1>(config, src, dst, integral);
    }
    if src.kind() == LumaSourceKind::Yuyv {
        return bradley_roth_integral_threshold_strided_rows::<2>(config, src, dst, integral);
    }

    let height = src.len();
    let width = src.width();
    let integral_stride = width.saturating_add(1);
    integral.clear();
    integral.resize(integral_stride.saturating_mul(height.saturating_add(1)), 0);

    for y in 0..height {
        let row = src.row(y)?;
        let mut row_sum = 0u32;
        for x in 0..width {
            row_sum = row_sum.saturating_add(u32::from(row.value(x)?));
            let above = integral[y * integral_stride + x + 1];
            integral[(y + 1) * integral_stride + x + 1] = above.saturating_add(row_sum);
        }
    }

    let radius = config.radius;
    let keep_milli = u64::from(1000u16.saturating_sub(config.sensitivity_milli));
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "Bradley-Roth threshold source row is outside frame data",
            });
            return;
        };
        let y0 = y.saturating_sub(radius);
        let y1 = y.saturating_add(radius).saturating_add(1).min(height);
        for x in 0..width {
            let x0 = x.saturating_sub(radius);
            let x1 = x.saturating_add(radius).saturating_add(1).min(width);
            let sum = integral_window_sum(integral, integral_stride, x0, y0, x1, y1);
            let count = (x1 - x0).saturating_mul(y1 - y0) as u64;
            let value = match src_row.value(x) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            let lhs = u64::from(value).saturating_mul(count).saturating_mul(1000);
            let rhs = u64::from(sum).saturating_mul(keep_milli);
            dst_row.data()[x] = if lhs <= rhs { 0 } else { 255 };
        }
    });
    result
}

fn bradley_roth_integral_threshold_strided_rows<const STRIDE: usize>(
    config: BradleyRothThresholdConfig,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    integral: &mut Vec<u32>,
) -> EidosResult<()> {
    let height = src.len();
    let width = src.width();
    let integral_stride = width.saturating_add(1);
    integral.clear();
    integral.resize(integral_stride.saturating_mul(height.saturating_add(1)), 0);

    for y in 0..height {
        let row = src.row(y)?;
        let data = row.data();
        let mut row_sum = 0u32;
        for x in 0..width {
            row_sum = row_sum.saturating_add(u32::from(data[x * STRIDE]));
            let above = integral[y * integral_stride + x + 1];
            integral[(y + 1) * integral_stride + x + 1] = above.saturating_add(row_sum);
        }
    }

    let radius = config.radius;
    let keep_milli = u64::from(1000u16.saturating_sub(config.sensitivity_milli));
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "Bradley-Roth threshold source row is outside frame data",
            });
            return;
        };
        let src_data = src_row.data();
        let dst_data = dst_row.data();
        let y0 = y.saturating_sub(radius);
        let y1 = y.saturating_add(radius).saturating_add(1).min(height);
        for x in 0..width {
            let x0 = x.saturating_sub(radius);
            let x1 = x.saturating_add(radius).saturating_add(1).min(width);
            let sum = integral_window_sum(integral, integral_stride, x0, y0, x1, y1);
            let count = (x1 - x0).saturating_mul(y1 - y0) as u64;
            let value = src_data[x * STRIDE];
            let lhs = u64::from(value).saturating_mul(count).saturating_mul(1000);
            let rhs = u64::from(sum).saturating_mul(keep_milli);
            dst_data[x] = if lhs <= rhs { 0 } else { 255 };
        }
    });
    result
}

fn integral_window_sum(
    integral: &[u32],
    stride: usize,
    x0: usize,
    y0: usize,
    x1: usize,
    y1: usize,
) -> u32 {
    integral[y1 * stride + x1]
        .saturating_add(integral[y0 * stride + x0])
        .saturating_sub(integral[y0 * stride + x1])
        .saturating_sub(integral[y1 * stride + x0])
}

/// `diagnostics` plus the retained window-statistics buffers.
fn with_window_bytes(
    mut diagnostics: ScratchDiagnostics,
    window: &eidos_frame::window_stats::WindowStatsBuffers,
) -> ScratchDiagnostics {
    let bytes = window.capacity_bytes();
    diagnostics.live_bytes = diagnostics.live_bytes.saturating_add(bytes);
    diagnostics.capacity_bytes = diagnostics.capacity_bytes.saturating_add(bytes);
    diagnostics.peak_capacity_bytes = diagnostics.peak_capacity_bytes.saturating_add(bytes);
    diagnostics
}
