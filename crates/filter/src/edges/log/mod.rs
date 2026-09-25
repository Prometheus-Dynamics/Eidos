use super::*;
#[cfg(feature = "rayon")]
use crate::edges::baseline::gaussian_radius1_clamp_to_buffer_parallel;
use crate::edges::baseline::{
    gaussian_to_buffer, laplacian_luma_buffer_row, log_radius1_clamp_rows,
};
use std::time::Instant;
impl LaplacianOfGaussian {
    pub fn new(config: LaplacianOfGaussianConfig) -> Self {
        Self {
            config,
            blurred: Vec::new(),
            gaussian_sums: Vec::new(),
            gaussian_vertical_sums: Vec::new(),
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
                    .saturating_mul(std::mem::size_of::<u32>()),
            )
            .saturating_add(
                self.gaussian_vertical_sums
                    .capacity()
                    .saturating_mul(std::mem::size_of::<u32>()),
            )
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        LOG_PATHS
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn apply(&mut self, args: EdgeArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let output_format = args.dst.as_frame().descriptor().fourcc;
        let dimensions = CvDimensions {
            width: descriptor.width,
            height: descriptor.height,
        };
        let timer = self
            .metrics
            .begin(descriptor.fourcc, output_format, dimensions, None);
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_edge_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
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
        let src = luma_source(args.src, LumaPolicy::PreferNative)?;
        let rows = src.rows()?;
        self.metrics
            .record_stage_timing(1, luma_start.elapsed().as_nanos());
        let width = rows.width();
        let height = rows.len();
        let fast_radius1 = self.config.radius == 1 && self.config.border == BorderMode::Clamp;
        let scale_fast_path = fast_radius1
            && !matches!(rows.kind(), LumaSourceKind::PackedColor(_))
            && row_execution::auto_prefers_rayon(height, width.saturating_mul(height));
        if fast_radius1 && !scale_fast_path {
            let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
            let rows_start = Instant::now();
            let result = log_radius1_clamp_rows(
                rows,
                &mut dst_rows,
                &mut self.blurred,
                &mut self.gaussian_sums,
            );
            self.metrics
                .record_stage_timing(2, rows_start.elapsed().as_nanos());
            if result.is_ok() {
                self.record_successful_metrics(
                    kernel,
                    descriptor.width,
                    descriptor.height,
                    log_backend(width),
                    None,
                );
            }
            self.metrics.finish(timer);
            return result;
        }
        self.blurred.resize(width.saturating_mul(height), 0);
        let blur_start = Instant::now();
        #[cfg(feature = "rayon")]
        let used_parallel_radius1 = scale_fast_path;
        #[cfg(not(feature = "rayon"))]
        let used_parallel_radius1 = false;
        if used_parallel_radius1 {
            #[cfg(feature = "rayon")]
            gaussian_radius1_clamp_to_buffer_parallel(
                rows,
                width,
                height,
                &mut self.blurred,
                &mut self.gaussian_sums,
                &mut self.gaussian_vertical_sums,
            )?;
        } else {
            gaussian_to_buffer(
                self.config.radius,
                self.config.border,
                rows,
                width,
                height,
                &mut self.blurred,
                &mut self.gaussian_sums,
                &mut self.gaussian_vertical_sums,
            )?;
        }
        self.metrics
            .record_stage_timing(2, blur_start.elapsed().as_nanos());
        let laplacian_start = Instant::now();
        let blurred = self.blurred.as_slice();
        let execution =
            row_execution::for_each_visible_row_mut(args.dst.as_frame_mut(), 0, |y, row| {
                let y0 = y.saturating_sub(1);
                let y2 = (y + 1).min(height.saturating_sub(1));
                let top = &blurred[y0 * width..(y0 + 1) * width];
                let center = &blurred[y * width..(y + 1) * width];
                let bottom = &blurred[y2 * width..(y2 + 1) * width];
                laplacian_luma_buffer_row(top, center, bottom, row);
                Ok(())
            })?;
        self.metrics
            .record_stage_timing(3, laplacian_start.elapsed().as_nanos());
        self.record_successful_metrics(
            kernel,
            descriptor.width,
            descriptor.height,
            log_backend(width),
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

impl CvInstrumentedOp for LaplacianOfGaussian {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::FilterLaplacianOfGaussian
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
        .find(|kernel| kernel.input_format == input_format)
        .ok_or(EidosError::UnsupportedFormat {
            fourcc: input_format,
        })
}

fn log_backend(width: usize) -> CvBackendKind {
    if width < 10 {
        return CvBackendKind::ScalarSpecialized;
    }
    log_vector_backend()
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
fn log_vector_backend() -> CvBackendKind {
    CvBackendKind::Neon
}

#[cfg(all(
    not(all(feature = "neon", target_arch = "aarch64")),
    feature = "x86",
    any(target_arch = "x86", target_arch = "x86_64")
))]
fn log_vector_backend() -> CvBackendKind {
    if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        CvBackendKind::X86Sse2
    } else {
        CvBackendKind::ScalarSpecialized
    }
}

#[cfg(not(any(
    all(feature = "neon", target_arch = "aarch64"),
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
)))]
fn log_vector_backend() -> CvBackendKind {
    CvBackendKind::ScalarSpecialized
}
