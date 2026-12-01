use super::*;
use crate::edges::baseline::{
    gaussian_to_buffer, laplacian_luma_buffer_row, log_radius1_clamp_rows,
    log_radius1_clamp_rows_parallel,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::time::Instant;
impl LaplacianOfGaussian {
    pub fn new(config: LaplacianOfGaussianConfig) -> Self {
        Self {
            config,
            blurred: Vec::new(),
            gaussian_sums: Vec::new(),
            gaussian_vertical_sums: Vec::new(),
            radius1: crate::edges::LogRadius1Scratch::default(),
            bands: eidos_frame::worker_scratch::WorkerScratchPool::new(),
            derived_luma: eidos_frame::derived_luma::DerivedLumaPlane::new(),
            kernel: Vec::new(),
            exact: Default::default(),
            metrics: CvMetricsState::new(CvOperationId::FilterLaplacianOfGaussian),
        }
    }

    pub fn config(&self) -> LaplacianOfGaussianConfig {
        self.config
    }

    pub fn scratch_capacity_pixels(&self) -> usize {
        self.blurred.capacity()
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.blurred
            .capacity()
            .saturating_add(
                self.gaussian_sums
                    .capacity()
                    .saturating_mul(core::mem::size_of::<u32>()),
            )
            .saturating_add(
                self.gaussian_vertical_sums
                    .capacity()
                    .saturating_mul(core::mem::size_of::<u32>()),
            )
            .saturating_add(self.radius1.capacity_bytes())
            .saturating_add(
                self.bands
                    .retained_bytes(crate::edges::LogBand::capacity_bytes),
            )
            .saturating_add(self.derived_luma.capacity_bytes())
            .saturating_add(self.exact.capacity_bytes())
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        LOG_PATHS
    }

    pub fn apply(&mut self, args: EdgeArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let output_format = args.dst.as_frame().descriptor().fourcc;
        let dimensions = CvDimensions::from(&descriptor);
        let timer = self
            .metrics
            .begin(descriptor.fourcc, output_format, dimensions, None);
        validate_same_dimensions_ref(args.src, args.dst.as_frame())?;
        validate_edge_dst(args.dst)?;
        validate_no_alias_if_required_ref(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        let kernel = log_kernel(descriptor.fourcc, output_format)?;
        let path = kernel.path_kind;
        if self.path_policy() == CvPathPolicy::RequireNative && !path.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, path);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-filter::laplacian_of_gaussian".to_owned(),
                reason: "selected LoG path is not native".to_owned(),
            });
        }
        self.metrics.select_path(path);

        let luma_start = Instant::now();
        let src = luma_source_ref(args.src, LumaPolicy::PreferNative)?;
        let rows = src.rows()?;
        let fast_radius1 = self.config.radius == 1 && self.config.border == BorderMode::Clamp;
        // Under Rayon, derived luma is decoded once so the parallel radius-1
        // route runs on native rows.
        let decoded = self.derived_luma.decode_if(
            fast_radius1,
            &rows,
            eidos_frame::row_execution::RowExecutionWorkHint::Balanced,
        )?;
        let rows = self.derived_luma.rows_or(rows)?;
        self.metrics
            .record_stage_timing(1, luma_start.elapsed().as_nanos());
        let width = rows.width();
        let height = rows.len();
        if fast_radius1 {
            let rows_start = Instant::now();
            let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
            let (result, backend) = crate::backend::tally_route(
                CvBackendKind::ScalarSpecialized,
                pixels,
                || -> EidosResult<_> {
                    if let Some(report) = log_radius1_clamp_rows_parallel(
                        &rows,
                        args.dst.as_frame_mut(),
                        &self.bands,
                    )? {
                        return Ok(Some(report));
                    }
                    let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
                    log_radius1_clamp_rows(&rows, &mut dst_rows, &mut self.radius1)?;
                    Ok(None)
                },
            );
            drop(rows);
            self.metrics
                .record_stage_timing(2, rows_start.elapsed().as_nanos());
            if let Ok(execution) = result {
                self.record_successful_metrics(
                    kernel,
                    descriptor.width,
                    descriptor.height,
                    backend,
                    decoded,
                    execution,
                );
            }
            self.metrics.finish(timer);
            return result.map(|_| ());
        }
        self.blurred.resize(width.saturating_mul(height), 0);
        let blur_start = Instant::now();
        gaussian_to_buffer(
            self.config.radius,
            self.config.border,
            &rows,
            width,
            height,
            &mut self.blurred,
            &mut self.gaussian_sums,
            &mut self.gaussian_vertical_sums,
            &mut self.kernel,
            &mut self.exact,
        )?;
        drop(rows);
        self.metrics
            .record_stage_timing(2, blur_start.elapsed().as_nanos());
        let laplacian_start = Instant::now();
        let blurred = self.blurred.as_slice();
        let (execution, backend) = crate::backend::tally_route(
            CvBackendKind::ScalarSpecialized,
            u64::from(descriptor.width) * u64::from(descriptor.height),
            || {
                row_execution::for_each_visible_row_mut(args.dst.as_frame_mut(), 0, |y, row| {
                    let y0 = y.saturating_sub(1);
                    let y2 = (y + 1).min(height.saturating_sub(1));
                    let top = &blurred[y0 * width..(y0 + 1) * width];
                    let center = &blurred[y * width..(y + 1) * width];
                    let bottom = &blurred[y2 * width..(y2 + 1) * width];
                    laplacian_luma_buffer_row(top, center, bottom, row);
                    Ok(())
                })
            },
        );
        let execution = execution?;
        self.metrics
            .record_stage_timing(3, laplacian_start.elapsed().as_nanos());
        self.record_successful_metrics(
            kernel,
            descriptor.width,
            descriptor.height,
            backend,
            decoded,
            Some(execution),
        );
        self.metrics.finish(timer);
        Ok(())
    }

    fn record_successful_metrics(
        &mut self,
        kernel: &LumaFilterKernel,
        width: u32,
        height: u32,
        backend: CvBackendKind,
        decoded: row_execution::ExecutionSummary,
        execution: Option<row_execution::RowExecutionReport>,
    ) {
        self.metrics.select_backend(backend);
        let mut executor = decoded;
        if let Some(report) = execution {
            executor.merge(report);
        }
        executor.record_into(&mut self.metrics);
        let pixels = u64::from(width) * u64::from(height);
        self.metrics.record_pixels(pixels, pixels);
        self.metrics.record_io_bytes(
            luma_filter_input_bytes(kernel.input_format, width, height),
            luma_filter_output_bytes(width, height),
        );
        self.metrics
            .record_scratch_high_water(self.scratch_capacity_bytes());
    }
}

eidos_core::impl_cv_instrumented_op!(
    LaplacianOfGaussian,
    CvOperationId::FilterLaplacianOfGaussian
);

macro_rules! log_kernels {
    ($(($input:expr, $path:expr, $reads:expr)),+ $(,)?) => {
        const LOG_KERNELS: &[LumaFilterKernel] = &[
            $(
                LumaFilterKernel {
                    input_format: $input,
                    path_kind: $path,
                    input_reads_per_pixel: $reads,
                },
            )+
        ];

        const LOG_PATHS: &[CvPathDeclaration] = &[
            $(
                luma_filter_path(CvOperationId::FilterLaplacianOfGaussian, $input, FourCc::R8, $path, $reads),
                luma_filter_path(CvOperationId::FilterLaplacianOfGaussian, $input, FourCc::GREY, $path, $reads),
            )+
        ];
    };
}

log_kernels! {
    (FourCc::R8, CvPathKind::Native, 1),
    (FourCc::GREY, CvPathKind::Native, 1),
    (FourCc::NV12, CvPathKind::Native, 1),
    (FourCc::YUYV, CvPathKind::DerivedLuma, 2),
    (FourCc::RG24, CvPathKind::DerivedLuma, 3),
    (FourCc::RGB3, CvPathKind::DerivedLuma, 3),
    (FourCc::BGR3, CvPathKind::DerivedLuma, 3),
    (FourCc::BG24, CvPathKind::DerivedLuma, 3),
    (FourCc::RGBA, CvPathKind::DerivedLuma, 4),
    (FourCc::BGRA, CvPathKind::DerivedLuma, 4),
}

fn log_kernel(
    input_format: FourCc,
    output_format: FourCc,
) -> EidosResult<&'static LumaFilterKernel> {
    if !matches!(output_format, FourCc::R8 | FourCc::GREY) {
        return Err(EidosError::UnsupportedFormat {
            fourcc: output_format,
        });
    }
    LOG_KERNELS
        .iter()
        .find(|kernel| kernel.input_format == eidos_frame::luma_layout_twin(input_format))
        .ok_or(EidosError::UnsupportedFormat {
            fourcc: input_format,
        })
}
