use super::*;
use crate::adjustments::baseline::{
    GaussianBlendLinearMode, GaussianBlendPlan, blend_gaussian_3x3_clamp_in_place,
    blend_gaussian_3x3_clamp_linear_in_place, gaussian_blur_into_scratch,
    try_blend_gaussian_3x3_clamp_parallel_in_place,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::time::Instant;

impl HighBoostSharpen {
    pub fn new(config: HighBoostConfig) -> Self {
        Self {
            config,
            blurred: Vec::new(),
            kernel: Vec::new(),
            exact: Default::default(),
            horizontal_sums: Vec::new(),
            source_rows: Vec::new(),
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
            .saturating_add(self.kernel.capacity() * core::mem::size_of::<u32>())
            .saturating_add(self.exact.capacity_bytes())
            .saturating_add(self.horizontal_sums.capacity() * core::mem::size_of::<u16>())
            .saturating_add(self.source_rows.capacity())
            .saturating_add(self.blend_table.capacity())
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        HIGH_BOOST_PATHS
    }

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<()> {
        let descriptor = args.frame.as_frame().descriptor();
        let dimensions = CvDimensions::from(&descriptor);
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
        if self.config.radius == 1
            && self.config.border == crate::BorderMode::Clamp
            && let Some(mode) = GaussianBlendLinearMode::high_boost(boost)
        {
            let blend_start = Instant::now();
            if crate::adjustments::blend_vector::vector_blend() {
                let (execution, backend) =
                    crate::adjustments::blend_vector::blend_gaussian_3x3_clamp_vector_in_place(
                        args.frame,
                        &mut self.source_rows,
                        mode,
                    )?;
                self.metrics
                    .record_stage_timing(3, blend_start.elapsed().as_nanos());
                self.record_successful_metrics(
                    descriptor.width,
                    descriptor.height,
                    backend,
                    execution,
                );
                self.metrics.finish(timer);
                return Ok(());
            }
            let execution = try_blend_gaussian_3x3_clamp_parallel_in_place(
                args.frame,
                &mut self.horizontal_sums,
                GaussianBlendPlan::Linear(mode),
            )?;
            if let Some((execution, backend)) = execution {
                self.metrics
                    .record_stage_timing(3, blend_start.elapsed().as_nanos());
                self.record_successful_metrics(
                    descriptor.width,
                    descriptor.height,
                    backend,
                    Some(execution),
                );
                self.metrics.finish(timer);
                return Ok(());
            }
            let backend = blend_gaussian_3x3_clamp_linear_in_place(
                args.frame,
                &mut self.horizontal_sums,
                mode,
            )?;
            self.metrics
                .record_stage_timing(3, blend_start.elapsed().as_nanos());
            self.record_successful_metrics(descriptor.width, descriptor.height, backend, None);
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
            let execution = try_blend_gaussian_3x3_clamp_parallel_in_place(
                args.frame,
                &mut self.horizontal_sums,
                GaussianBlendPlan::Table(&self.blend_table),
            )?;
            if let Some((execution, backend)) = execution {
                self.metrics
                    .record_stage_timing(3, blend_start.elapsed().as_nanos());
                self.record_successful_metrics(
                    descriptor.width,
                    descriptor.height,
                    backend,
                    Some(execution),
                );
                self.metrics.finish(timer);
                return Ok(());
            }
            blend_gaussian_3x3_clamp_in_place(
                args.frame,
                &mut self.horizontal_sums,
                &self.blend_table,
            )?;
            self.metrics
                .record_stage_timing(3, blend_start.elapsed().as_nanos());
            self.record_successful_metrics(
                descriptor.width,
                descriptor.height,
                CvBackendKind::ScalarSpecialized,
                None,
            );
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
            &mut self.exact,
        )?;
        self.metrics
            .record_stage_timing(2, blur_start.elapsed().as_nanos());
        let blend_start = Instant::now();
        let blurred = self.blurred.as_slice();
        let blend_table = self.blend_table.as_slice();
        let execution =
            row_execution::for_each_visible_row_mut(args.frame.as_frame_mut(), 0, |y, row| {
                eidos_frame::backend_tally::note(CvBackendKind::ScalarSpecialized, width);
                for x in 0..width {
                    let original = row[x] as usize;
                    let blurred = blurred[y * width + x] as usize;
                    row[x] = blend_table[(original << 8) | blurred];
                }
                Ok(())
            })?;
        self.metrics
            .record_stage_timing(3, blend_start.elapsed().as_nanos());
        self.record_successful_metrics(
            descriptor.width,
            descriptor.height,
            CvBackendKind::ScalarSpecialized,
            Some(execution),
        );
        self.metrics.finish(timer);
        Ok(())
    }

    fn record_successful_metrics(
        &mut self,
        width: u32,
        height: u32,
        backend: CvBackendKind,
        execution: Option<row_execution::RowExecutionReport>,
    ) {
        self.metrics.select_backend(backend);
        self.metrics.select_parallelism(
            if execution.is_some_and(|report| report.used_rayon()) {
                CvParallelismKind::Rayon
            } else {
                CvParallelismKind::Serial
            },
            execution.map_or(1, |report| report.worker_threads()),
        );
        let bytes = luma_frame_bytes(width, height);
        self.metrics.record_pixels(bytes, bytes);
        self.metrics.record_io_bytes(bytes, bytes);
        self.metrics
            .record_scratch_high_water(self.scratch_capacity_bytes());
    }
}

eidos_core::impl_cv_instrumented_op!(HighBoostSharpen, CvOperationId::FilterHighBoostSharpen);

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
                .round_ties_even()
                .clamp(0.0, 255.0) as u8;
        }
    }
}
