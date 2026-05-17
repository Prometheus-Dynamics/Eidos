use super::*;
use crate::edges::baseline::{gaussian_to_buffer, laplacian_buffer_pixel, log_radius1_clamp_rows};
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
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        if self.config.radius == 1 && self.config.border == BorderMode::Clamp {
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
                self.record_successful_metrics(kernel, descriptor.width, descriptor.height);
            }
            self.metrics.finish(timer);
            return result;
        }
        self.blurred.resize(width.saturating_mul(height), 0);
        let blur_start = Instant::now();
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
        self.metrics
            .record_stage_timing(2, blur_start.elapsed().as_nanos());
        let laplacian_start = Instant::now();
        dst_rows.for_each_row_mut(|y, mut row| {
            for x in 0..width {
                row.data()[x] = laplacian_buffer_pixel(&self.blurred, width, height, x, y);
            }
        });
        self.metrics
            .record_stage_timing(3, laplacian_start.elapsed().as_nanos());
        self.record_successful_metrics(kernel, descriptor.width, descriptor.height);
        self.metrics.finish(timer);
        Ok(())
    }

    fn record_successful_metrics(&mut self, kernel: &LumaFilterKernel, width: u32, height: u32) {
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
