use super::*;
use crate::adjustments::baseline::{
    GaussianBlendLinearMode, blend_gaussian_3x3_clamp_in_place,
    blend_gaussian_3x3_clamp_linear_in_place, gaussian_blur_into_scratch,
};
use std::time::Instant;

impl HighBoostSharpen {
    pub fn new(config: HighBoostConfig) -> Self {
        Self {
            config,
            blurred: Vec::new(),
            kernel: Vec::new(),
            horizontal_sums: Vec::new(),
            blend_table: Vec::new(),
            blend_table_boost: None,
            metrics: CvMetricsState::new(CvOperationId::FilterHighBoostSharpen),
        }
    }

    pub fn config(&self) -> HighBoostConfig {
        self.config
    }

    pub fn scratch_capacity_pixels(&self) -> usize {
        self.blurred.capacity()
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.blurred
            .capacity()
            .saturating_add(self.kernel.capacity() * std::mem::size_of::<u32>())
            .saturating_add(self.horizontal_sums.capacity() * std::mem::size_of::<u16>())
            .saturating_add(self.blend_table.capacity())
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        HIGH_BOOST_PATHS
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<()> {
        let descriptor = args.frame.as_frame().descriptor();
        let dimensions = CvDimensions {
            width: descriptor.width,
            height: descriptor.height,
        };
        let timer = self
            .metrics
            .begin(descriptor.fourcc, descriptor.fourcc, dimensions, None);
        validate_luma_dst(args.frame)?;
        validate_writable(args.frame.as_frame_mut())?;
        self.metrics.select_path(CvPathKind::Native);
        if !self.config.boost.is_finite() || self.config.boost < 1.0 {
            self.metrics.finish(timer);
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "high-boost factor must be finite and at least 1.0",
            });
        }
        let boost = self.config.boost;
        let blur_weight = boost - 1.0;
        if self.config.radius == 1 && self.config.border == crate::BorderMode::Clamp && boost == 1.5
        {
            let blend_start = Instant::now();
            blend_gaussian_3x3_clamp_linear_in_place(
                args.frame,
                &mut self.horizontal_sums,
                GaussianBlendLinearMode::HighBoost15,
            )?;
            self.metrics
                .record_stage_timing(3, blend_start.elapsed().as_nanos());
            self.record_successful_metrics(descriptor.width, descriptor.height);
            self.metrics.finish(timer);
            return Ok(());
        }
        let table_start = Instant::now();
        if self.blend_table_boost != Some(boost) {
            build_high_boost_vec_table(boost, blur_weight, &mut self.blend_table);
            self.blend_table_boost = Some(boost);
        }
        self.metrics
            .record_stage_timing(1, table_start.elapsed().as_nanos());
        if self.config.radius == 1 && self.config.border == crate::BorderMode::Clamp {
            let blend_start = Instant::now();
            blend_gaussian_3x3_clamp_in_place(
                args.frame,
                &mut self.horizontal_sums,
                &self.blend_table,
            )?;
            self.metrics
                .record_stage_timing(3, blend_start.elapsed().as_nanos());
            self.record_successful_metrics(descriptor.width, descriptor.height);
            self.metrics.finish(timer);
            return Ok(());
        }
        let blur_start = Instant::now();
        let width = gaussian_blur_into_scratch(
            args.frame,
            self.config.radius,
            self.config.border,
            &mut self.blurred,
            &mut self.kernel,
        )?;
        self.metrics
            .record_stage_timing(2, blur_start.elapsed().as_nanos());
        let mut dst_rows = args.frame.as_frame_mut().visible_rows_mut(0)?;
        let blend_start = Instant::now();
        dst_rows.for_each_row_mut(|y, mut row| {
            for x in 0..width {
                let original = row.data()[x] as usize;
                let blurred = self.blurred[y * width + x] as usize;
                row.data()[x] = self.blend_table[(original << 8) | blurred];
            }
        });
        self.metrics
            .record_stage_timing(3, blend_start.elapsed().as_nanos());
        self.record_successful_metrics(descriptor.width, descriptor.height);
        self.metrics.finish(timer);
        Ok(())
    }

    fn record_successful_metrics(&mut self, width: u32, height: u32) {
        let bytes = luma_frame_bytes(width, height);
        self.metrics.record_pixels(bytes, bytes);
        self.metrics.record_io_bytes(bytes, bytes);
        self.metrics
            .record_scratch_high_water(self.scratch_capacity_bytes());
    }
}

impl CvInstrumentedOp for HighBoostSharpen {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::FilterHighBoostSharpen
    }

    fn supported_paths(&self) -> &'static [CvPathDeclaration] {
        Self::supported_paths()
    }

    fn metrics_level(&self) -> CvMetricsLevel {
        self.metrics.level()
    }

    fn set_metrics_level(&mut self, level: CvMetricsLevel) {
        self.metrics.set_level(level);
    }

    fn path_policy(&self) -> CvPathPolicy {
        self.metrics.path_policy()
    }

    fn set_path_policy(&mut self, policy: CvPathPolicy) {
        self.metrics.set_path_policy(policy);
    }

    fn metrics(&self) -> &CvOperationMetrics {
        self.metrics.metrics()
    }

    fn reset_metrics(&mut self) {
        self.metrics.reset();
    }
}

const HIGH_BOOST_PATHS: &[CvPathDeclaration] = &[
    in_place_luma_path(CvOperationId::FilterHighBoostSharpen, FourCc::R8),
    in_place_luma_path(CvOperationId::FilterHighBoostSharpen, FourCc::GREY),
];

fn build_high_boost_vec_table(boost: f32, blur_weight: f32, table: &mut Vec<u8>) {
    if table.len() != 256 * 256 {
        table.resize(256 * 256, 0);
    }
    for original in 0..=255usize {
        for blurred in 0..=255usize {
            table[(original << 8) | blurred] = (original as f32 * boost
                - blurred as f32 * blur_weight)
                .round()
                .clamp(0.0, 255.0) as u8;
        }
    }
}
