use super::*;
use crate::BitMaskImage;
use crate::ThresholdPolarity;
use crate::threshold::baseline::{
    LocalThresholdMode, adaptive_gaussian_threshold_rows, adaptive_mean_threshold_bitmask,
    adaptive_mean_threshold_bitmask_range, adaptive_mean_threshold_compact_runs,
    adaptive_mean_threshold_compact_runs_mask_range, adaptive_mean_threshold_compact_runs_range,
    adaptive_mean_threshold_dark_bright_runs_range, adaptive_mean_threshold_rows,
    adaptive_mean_threshold_rows_range, adaptive_mean_threshold_runs,
    adaptive_mean_threshold_runs_range, add_strided_local_stats_radius3_row, local_stats_threshold,
    local_stats_threshold_value, local_stats_threshold_value_const,
    radius3_local_stats_edge_window, subtract_strided_local_stats_radius3_row,
    threshold_polarity_value,
};
use crate::threshold::output::apply_threshold_output;
impl AdaptiveMeanThreshold {
    pub fn new(config: AdaptiveThresholdConfig) -> Self {
        Self {
            config,
            scratch: Scratch::new(),
            roi_column_sums: Vec::new(),
            luma_row_ring: Vec::new(),
            luma_row_tags: Vec::new(),
            diagnostics: AdaptiveMeanThresholdDiagnostics::default(),
        }
    }

    pub fn config(&self) -> AdaptiveThresholdConfig {
        self.config
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        let mut diagnostics = self.scratch.diagnostics();
        let column_bytes = self
            .roi_column_sums
            .capacity()
            .saturating_mul(std::mem::size_of::<u32>());
        let ring_bytes = self.luma_row_ring.capacity();
        let tag_bytes = self
            .luma_row_tags
            .capacity()
            .saturating_mul(std::mem::size_of::<usize>());
        let extra_bytes = column_bytes
            .saturating_add(ring_bytes)
            .saturating_add(tag_bytes);
        diagnostics.live_bytes = diagnostics.live_bytes.saturating_add(extra_bytes);
        diagnostics.capacity_bytes = diagnostics.capacity_bytes.saturating_add(extra_bytes);
        diagnostics.peak_capacity_bytes =
            diagnostics.peak_capacity_bytes.saturating_add(extra_bytes);
        diagnostics
    }

    pub fn diagnostics(&self) -> AdaptiveMeanThresholdDiagnostics {
        self.diagnostics
    }

    pub fn apply(&mut self, args: ThresholdArgs<'_>) -> EidosResult<()> {
        self.diagnostics = AdaptiveMeanThresholdDiagnostics::default();
        let source = luma_source(args.src, LumaPolicy::PreferNative)?;
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_mask_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let source_rows = source.rows()?;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        if source_rows.len() != dst_rows.len() || source_rows.width() != dst_rows.row_bytes() {
            return Err(EidosError::IncompatibleFrames {
                reason: "adaptive threshold source luma shape and destination mask shape differ",
            });
        }
        adaptive_mean_threshold_rows(
            self.config,
            ThresholdPolarity::Binary,
            source_rows,
            &mut dst_rows,
            &mut self.scratch,
            &mut self.luma_row_ring,
            &mut self.luma_row_tags,
            &mut self.diagnostics,
        )
    }

    pub fn apply_roi(&mut self, args: RoiThresholdArgs<'_>) -> EidosResult<()> {
        self.apply_roi_with_polarity(args, ThresholdPolarity::Binary)
    }

    pub fn apply_with_polarity(
        &mut self,
        args: ThresholdArgs<'_>,
        polarity: ThresholdPolarity,
    ) -> EidosResult<()> {
        self.diagnostics = AdaptiveMeanThresholdDiagnostics::default();
        let source = luma_source(args.src, LumaPolicy::PreferNative)?;
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_mask_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let source_rows = source.rows()?;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        if source_rows.len() != dst_rows.len() || source_rows.width() != dst_rows.row_bytes() {
            return Err(EidosError::IncompatibleFrames {
                reason: "adaptive threshold source luma shape and destination mask shape differ",
            });
        }
        adaptive_mean_threshold_rows(
            self.config,
            polarity,
            source_rows,
            &mut dst_rows,
            &mut self.scratch,
            &mut self.luma_row_ring,
            &mut self.luma_row_tags,
            &mut self.diagnostics,
        )
    }

    pub fn apply_runs_with_polarity(
        &mut self,
        src: &FrameLease,
        dst: &mut RunImage,
        polarity: ThresholdPolarity,
    ) -> EidosResult<()> {
        self.diagnostics = AdaptiveMeanThresholdDiagnostics::default();
        let source = luma_source(src, LumaPolicy::PreferNative)?;
        let source_rows = source.rows()?;
        adaptive_mean_threshold_runs(
            self.config,
            polarity,
            source_rows,
            dst,
            &mut self.scratch,
            &mut self.diagnostics,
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
        self.diagnostics = AdaptiveMeanThresholdDiagnostics::default();
        let source = luma_source(src, LumaPolicy::PreferNative)?;
        let source_rows = source.rows()?;
        adaptive_mean_threshold_runs_range(
            self.config,
            polarity,
            source_rows,
            row_start,
            row_end,
            dst,
            &mut self.scratch,
            &mut self.diagnostics,
        )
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
        self.diagnostics = AdaptiveMeanThresholdDiagnostics::default();
        let source = luma_source(src, LumaPolicy::PreferNative)?;
        let source_rows = source.rows()?;
        adaptive_mean_threshold_dark_bright_runs_range(
            self.config,
            bright_offset,
            source_rows,
            row_start,
            row_end,
            dark_dst,
            bright_dst,
            &mut self.scratch,
            &mut self.diagnostics,
        )
    }

    pub fn apply_compact_runs_with_polarity(
        &mut self,
        src: &FrameLease,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
    ) -> EidosResult<()> {
        self.diagnostics = AdaptiveMeanThresholdDiagnostics::default();
        let source = luma_source(src, LumaPolicy::PreferNative)?;
        let source_rows = source.rows()?;
        adaptive_mean_threshold_compact_runs(
            self.config,
            polarity,
            source_rows,
            dst,
            &mut self.scratch,
            &mut self.diagnostics,
        )
    }

    pub fn apply_compact_runs_range_with_polarity(
        &mut self,
        src: &FrameLease,
        dst: &mut CompactRunImage,
        polarity: ThresholdPolarity,
        row_start: usize,
        row_end: usize,
    ) -> EidosResult<()> {
        self.diagnostics = AdaptiveMeanThresholdDiagnostics::default();
        let source = luma_source(src, LumaPolicy::PreferNative)?;
        let source_rows = source.rows()?;
        adaptive_mean_threshold_compact_runs_range(
            self.config,
            polarity,
            source_rows,
            row_start,
            row_end,
            dst,
            &mut self.scratch,
            &mut self.diagnostics,
        )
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
        self.diagnostics = AdaptiveMeanThresholdDiagnostics::default();
        let source = luma_source(src, LumaPolicy::PreferNative)?;
        let source_rows = source.rows()?;
        adaptive_mean_threshold_compact_runs_mask_range(
            self.config,
            polarity,
            source_rows,
            row_start,
            row_end,
            dst,
            mask_rows,
            &mut self.scratch,
            &mut self.diagnostics,
        )
    }

    pub fn apply_bitmask_with_polarity(
        &mut self,
        src: &FrameLease,
        dst: &mut BitMaskImage,
        polarity: ThresholdPolarity,
    ) -> EidosResult<()> {
        self.diagnostics = AdaptiveMeanThresholdDiagnostics::default();
        let source = luma_source(src, LumaPolicy::PreferNative)?;
        let source_rows = source.rows()?;
        adaptive_mean_threshold_bitmask(
            self.config,
            polarity,
            source_rows,
            dst,
            &mut self.scratch,
            &mut self.diagnostics,
        )
    }

    pub fn apply_bitmask_range_with_polarity(
        &mut self,
        src: &FrameLease,
        dst: &mut BitMaskImage,
        polarity: ThresholdPolarity,
        row_start: usize,
        row_end: usize,
    ) -> EidosResult<()> {
        self.diagnostics = AdaptiveMeanThresholdDiagnostics::default();
        let source = luma_source(src, LumaPolicy::PreferNative)?;
        let source_rows = source.rows()?;
        adaptive_mean_threshold_bitmask_range(
            self.config,
            polarity,
            source_rows,
            row_start,
            row_end,
            dst,
            &mut self.scratch,
            &mut self.diagnostics,
        )
    }

    pub fn apply_roi_with_polarity(
        &mut self,
        args: RoiThresholdArgs<'_>,
        polarity: ThresholdPolarity,
    ) -> EidosResult<()> {
        let roi = roi_view(args.src, args.roi)?;
        let source_rows = roi.luma_rows(LumaPolicy::PreferNative)?;
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_mask_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        adaptive_mean_threshold_roi_rows(
            self.config,
            source_rows,
            &mut dst_rows,
            args.roi,
            &mut self.roi_column_sums,
            polarity,
        )
    }

    pub fn apply_row_range_with_polarity(
        &mut self,
        args: ThresholdArgs<'_>,
        row_start: usize,
        row_end: usize,
        polarity: ThresholdPolarity,
    ) -> EidosResult<()> {
        self.diagnostics = AdaptiveMeanThresholdDiagnostics::default();
        let source = luma_source(args.src, LumaPolicy::PreferNative)?;
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_mask_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let source_rows = source.rows()?;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        if source_rows.len() != dst_rows.len() || source_rows.width() != dst_rows.row_bytes() {
            return Err(EidosError::IncompatibleFrames {
                reason: "adaptive threshold source luma shape and destination mask shape differ",
            });
        }
        adaptive_mean_threshold_rows_range(
            self.config,
            polarity,
            source_rows,
            &mut dst_rows,
            &mut self.scratch,
            &mut self.luma_row_ring,
            &mut self.luma_row_tags,
            &mut self.diagnostics,
            row_start,
            row_end,
        )
    }

    pub fn apply_with_output<'a>(
        &mut self,
        args: ThresholdOutputArgs<'a>,
    ) -> EidosResult<MaskOutputResult<'a>> {
        apply_threshold_output(args, |src, dst| self.apply(ThresholdArgs { src, dst }))
    }
}

fn adaptive_mean_threshold_roi_rows(
    config: AdaptiveThresholdConfig,
    src: eidos_frame::RoiLumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    roi: eidos_frame::FrameRoi,
    column_sums: &mut Vec<u32>,
    polarity: ThresholdPolarity,
) -> EidosResult<()> {
    let height = src.len();
    let width = src.width();
    let radius = config.radius;
    column_sums.clear();
    column_sums.resize(width, 0);

    let mut summed_y_min = 0usize;
    let mut summed_y_max = 0usize;
    if height > 0 {
        summed_y_max = radius.min(height.saturating_sub(1));
        for yy in summed_y_min..=summed_y_max {
            let row = src.row(yy)?;
            for (x, sum) in column_sums.iter_mut().enumerate().take(width) {
                *sum = sum.saturating_add(u32::from(row.value(x)?));
            }
        }
    }

    let mut result = Ok(());
    dst.for_each_row_mut(|frame_y, mut dst_row| {
        if result.is_err()
            || frame_y < roi.y as usize
            || frame_y >= roi.y.saturating_add(roi.height) as usize
        {
            return;
        }
        let y = frame_y - roi.y as usize;
        let y_min = y.saturating_sub(radius);
        let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
        while summed_y_min < y_min {
            let Ok(row) = src.row(summed_y_min) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "adaptive mean ROI source row is outside frame data",
                });
                return;
            };
            for (x, sum) in column_sums.iter_mut().enumerate().take(width) {
                match row.value(x) {
                    Ok(value) => *sum = sum.saturating_sub(u32::from(value)),
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                }
            }
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let Ok(row) = src.row(summed_y_max) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "adaptive mean ROI source row is outside frame data",
                });
                return;
            };
            for (x, sum) in column_sums.iter_mut().enumerate().take(width) {
                match row.value(x) {
                    Ok(value) => *sum = sum.saturating_add(u32::from(value)),
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                }
            }
        }
        if width == 0 {
            return;
        }
        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "adaptive mean ROI source row is outside frame data",
            });
            return;
        };
        let dst_data = dst_row.data();
        let dst_x0 = roi.x as usize;
        let mut x_min = 0usize;
        let mut x_max = radius.min(width.saturating_sub(1));
        let mut window_sum = 0u32;
        for sum in column_sums.iter().take(x_max + 1).skip(x_min) {
            window_sum = window_sum.saturating_add(*sum);
        }
        let window_height = (summed_y_max - summed_y_min + 1) as u32;
        for x in 0..width {
            let count = ((x_max - x_min + 1) as u32).saturating_mul(window_height);
            let value = match src_row.value(x) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            dst_data[dst_x0 + x] = threshold_polarity_value(
                adaptive_mean_threshold_value(value, window_sum, count, config.offset),
                polarity,
            );
            if x + 1 < width {
                let next_x_min = (x + 1).saturating_sub(radius);
                let next_x_max = (x + 1).saturating_add(radius).min(width.saturating_sub(1));
                while x_min < next_x_min {
                    window_sum = window_sum.saturating_sub(column_sums[x_min]);
                    x_min += 1;
                }
                while x_max < next_x_max {
                    x_max += 1;
                    window_sum = window_sum.saturating_add(column_sums[x_max]);
                }
            }
        }
    });
    result
}

#[inline]
fn adaptive_mean_threshold_value(value: u8, window_sum: u32, count: u32, offset: i16) -> u8 {
    let adjusted = i32::from(value) + i32::from(offset);
    if adjusted < 0 {
        return 0;
    }
    let rounded_numerator = u64::from(window_sum) + u64::from(count / 2);
    let upper = (adjusted as u64 + 1).saturating_mul(u64::from(count));
    if rounded_numerator < upper { 255 } else { 0 }
}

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
        }
    }

    pub fn config(&self) -> AdaptiveThresholdConfig {
        self.config
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        let mut diagnostics = self.scratch.diagnostics();
        let column_bytes = self
            .column_sums
            .capacity()
            .saturating_mul(std::mem::size_of::<u64>());
        let radius3_column_bytes = self
            .radius3_column_sums
            .capacity()
            .saturating_mul(std::mem::size_of::<u16>());
        let radius3_packed_column_bytes = self
            .radius3_packed_column_sums
            .capacity()
            .saturating_mul(std::mem::size_of::<u16>());
        let ring_bytes = self.luma_row_ring.capacity();
        let tag_bytes = self
            .luma_row_tags
            .capacity()
            .saturating_mul(std::mem::size_of::<usize>());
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
        let source = luma_source(args.src, LumaPolicy::PreferNative)?;
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_mask_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let source_rows = source.rows()?;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        if source_rows.len() != dst_rows.len() || source_rows.width() != dst_rows.row_bytes() {
            return Err(EidosError::IncompatibleFrames {
                reason: "adaptive Gaussian threshold source luma shape and destination mask shape differ",
            });
        }
        adaptive_gaussian_threshold_rows(
            self.config,
            source_rows,
            &mut dst_rows,
            &mut self.scratch,
            &mut self.column_sums,
            &mut self.radius3_column_sums,
            &mut self.radius3_packed_column_sums,
            &mut self.luma_row_ring,
            &mut self.luma_row_tags,
        )
    }

    pub fn apply_with_output<'a>(
        &mut self,
        args: ThresholdOutputArgs<'a>,
    ) -> EidosResult<MaskOutputResult<'a>> {
        apply_threshold_output(args, |src, dst| self.apply(ThresholdArgs { src, dst }))
    }
}

impl BradleyRothThreshold {
    pub fn new(config: BradleyRothThresholdConfig) -> Self {
        Self {
            config,
            integral: Vec::new(),
        }
    }

    pub fn config(&self) -> BradleyRothThresholdConfig {
        self.config
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        let bytes = self
            .integral
            .capacity()
            .saturating_mul(std::mem::size_of::<u32>());
        ScratchDiagnostics {
            live_bytes: bytes,
            capacity_bytes: bytes,
            peak_capacity_bytes: bytes,
            ..ScratchDiagnostics::default()
        }
    }

    pub fn apply(&mut self, args: ThresholdArgs<'_>) -> EidosResult<()> {
        if self.config.sensitivity_milli > 1000 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "Bradley-Roth threshold sensitivity must be <= 1000 milli-units",
            });
        }
        let source = luma_source(args.src, LumaPolicy::PreferNative)?;
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_mask_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let source_rows = source.rows()?;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        if source_rows.len() != dst_rows.len() || source_rows.width() != dst_rows.row_bytes() {
            return Err(EidosError::IncompatibleFrames {
                reason: "Bradley-Roth threshold source luma shape and destination mask shape differ",
            });
        }
        bradley_roth_integral_threshold_rows(
            self.config,
            source_rows,
            &mut dst_rows,
            &mut self.integral,
        )
    }

    pub fn apply_with_output<'a>(
        &mut self,
        args: ThresholdOutputArgs<'a>,
    ) -> EidosResult<MaskOutputResult<'a>> {
        apply_threshold_output(args, |src, dst| self.apply(ThresholdArgs { src, dst }))
    }
}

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

impl MeanSauvolaCascadeThreshold {
    pub fn new(config: MeanSauvolaCascadeThresholdConfig) -> Self {
        Self {
            config,
            scratch: Scratch::new(),
            column_sums: Vec::new(),
            column_squared_sums: Vec::new(),
        }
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
            self.config,
            source_rows,
            &mut dst_rows,
            &mut self.scratch,
            &mut self.column_sums,
            &mut self.column_squared_sums,
        )
    }

    pub fn apply_with_output<'a>(
        &mut self,
        args: ThresholdOutputArgs<'a>,
    ) -> EidosResult<MaskOutputResult<'a>> {
        apply_threshold_output(args, |src, dst| self.apply(ThresholdArgs { src, dst }))
    }
}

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

impl SauvolaThreshold {
    pub fn new(config: LocalThresholdConfig) -> Self {
        Self {
            config,
            scratch: Scratch::new(),
        }
    }

    pub fn config(&self) -> LocalThresholdConfig {
        self.config
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.scratch.diagnostics()
    }

    pub fn apply(&mut self, args: ThresholdArgs<'_>) -> EidosResult<()> {
        local_stats_threshold(
            args,
            self.config,
            LocalThresholdMode::Sauvola,
            &mut self.scratch,
        )
    }
}

impl NiblackThreshold {
    pub fn new(config: LocalThresholdConfig) -> Self {
        Self {
            config,
            scratch: Scratch::new(),
        }
    }

    pub fn config(&self) -> LocalThresholdConfig {
        self.config
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        self.scratch.diagnostics()
    }

    pub fn apply(&mut self, args: ThresholdArgs<'_>) -> EidosResult<()> {
        local_stats_threshold(
            args,
            self.config,
            LocalThresholdMode::Niblack,
            &mut self.scratch,
        )
    }
}

impl IntegralSauvolaThreshold {
    pub fn new(config: LocalThresholdConfig) -> Self {
        Self {
            config,
            integral: Vec::new(),
            squared_integral: Vec::new(),
        }
    }

    pub fn config(&self) -> LocalThresholdConfig {
        self.config
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        integral_local_stats_diagnostics(&self.integral, &self.squared_integral)
    }

    pub fn apply(&mut self, args: ThresholdArgs<'_>) -> EidosResult<()> {
        integral_local_stats_threshold(
            args,
            self.config,
            LocalThresholdMode::Sauvola,
            &mut self.integral,
            &mut self.squared_integral,
        )
    }

    pub fn apply_with_output<'a>(
        &mut self,
        args: ThresholdOutputArgs<'a>,
    ) -> EidosResult<MaskOutputResult<'a>> {
        apply_threshold_output(args, |src, dst| self.apply(ThresholdArgs { src, dst }))
    }
}

impl IntegralNiblackThreshold {
    pub fn new(config: LocalThresholdConfig) -> Self {
        Self {
            config,
            integral: Vec::new(),
            squared_integral: Vec::new(),
        }
    }

    pub fn config(&self) -> LocalThresholdConfig {
        self.config
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        integral_local_stats_diagnostics(&self.integral, &self.squared_integral)
    }

    pub fn apply(&mut self, args: ThresholdArgs<'_>) -> EidosResult<()> {
        integral_local_stats_threshold(
            args,
            self.config,
            LocalThresholdMode::Niblack,
            &mut self.integral,
            &mut self.squared_integral,
        )
    }

    pub fn apply_with_output<'a>(
        &mut self,
        args: ThresholdOutputArgs<'a>,
    ) -> EidosResult<MaskOutputResult<'a>> {
        apply_threshold_output(args, |src, dst| self.apply(ThresholdArgs { src, dst }))
    }
}

fn integral_local_stats_diagnostics(
    integral: &Vec<u32>,
    squared_integral: &Vec<u64>,
) -> ScratchDiagnostics {
    let bytes = integral
        .capacity()
        .saturating_mul(std::mem::size_of::<u32>())
        .saturating_add(
            squared_integral
                .capacity()
                .saturating_mul(std::mem::size_of::<u64>()),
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
    integral_local_stats_threshold_rows(
        config,
        mode,
        source_rows,
        &mut dst_rows,
        integral,
        squared_integral,
    )
}

fn integral_local_stats_threshold_rows(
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
            config,
            mode,
            y,
            radius,
            src.len(),
            src.width(),
            |x| src_data[x * STRIDE],
            dst_row.data(),
            integral,
            squared_integral,
            stride,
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
            config,
            mode,
            y,
            radius,
            height,
            width,
            |x| match src_row.value(x) {
                Ok(value) => value,
                Err(err) => {
                    result = Err(err);
                    0
                }
            },
            dst_row.data(),
            integral,
            squared_integral,
            stride,
        );
    });
    result
}

fn emit_integral_local_stats_row(
    config: LocalThresholdConfig,
    mode: LocalThresholdMode,
    y: usize,
    radius: usize,
    height: usize,
    width: usize,
    mut value_at: impl FnMut(usize) -> u8,
    dst: &mut [u8],
    integral: &[u32],
    squared_integral: &[u64],
    stride: usize,
) {
    let y0 = y.saturating_sub(radius);
    let y1 = y.saturating_add(radius).saturating_add(1).min(height);
    for x in 0..width {
        let x0 = x.saturating_sub(radius);
        let x1 = x.saturating_add(radius).saturating_add(1).min(width);
        let sum = integral_window_sum(integral, stride, x0, y0, x1, y1);
        let squared_sum = integral_window_sum_u64(squared_integral, stride, x0, y0, x1, y1);
        let count = (x1 - x0).saturating_mul(y1 - y0) as u32;
        dst[x] =
            local_stats_threshold_value(value_at(x), sum, squared_sum, count, config.k_milli, mode);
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
