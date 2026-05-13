use super::*;
use crate::threshold::baseline::{
    LocalThresholdMode, adaptive_gaussian_threshold_rows, adaptive_mean_threshold_rows,
    local_stats_threshold,
};
use crate::threshold::output::apply_threshold_output;
impl AdaptiveMeanThreshold {
    pub fn new(config: AdaptiveThresholdConfig) -> Self {
        Self {
            config,
            scratch: Scratch::new(),
            luma_row_ring: Vec::new(),
            luma_row_tags: Vec::new(),
        }
    }

    pub fn config(&self) -> AdaptiveThresholdConfig {
        self.config
    }

    pub fn scratch_diagnostics(&self) -> ScratchDiagnostics {
        let mut diagnostics = self.scratch.diagnostics();
        let ring_bytes = self.luma_row_ring.capacity();
        let tag_bytes = self
            .luma_row_tags
            .capacity()
            .saturating_mul(std::mem::size_of::<usize>());
        let extra_bytes = ring_bytes.saturating_add(tag_bytes);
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
                reason: "adaptive threshold source luma shape and destination mask shape differ",
            });
        }
        adaptive_mean_threshold_rows(
            self.config,
            source_rows,
            &mut dst_rows,
            &mut self.scratch,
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
