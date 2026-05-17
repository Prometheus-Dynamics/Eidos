use super::*;
use crate::blur::baseline::{GaussianStageTimings, gaussian_blur_rows};
use std::time::Instant;
impl GaussianBlur {
    pub fn new(config: BlurConfig) -> Self {
        Self {
            config,
            vertical_sums: Vec::new(),
            horizontal_sums: Vec::new(),
            horizontal_sums_u16: Vec::new(),
            horizontal_tags: Vec::new(),
            luma_ring: Vec::new(),
            luma_tags: Vec::new(),
            kernel: Vec::new(),
            metrics: CvMetricsState::new(CvOperationId::FilterGaussianBlur),
        }
    }

    pub fn config(&self) -> BlurConfig {
        self.config
    }

    pub fn scratch_capacity_pixels(&self) -> usize {
        self.vertical_sums.len()
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.vertical_sums
            .capacity()
            .saturating_add(self.horizontal_sums.capacity())
            .saturating_add(self.kernel.capacity())
            .saturating_mul(std::mem::size_of::<u32>())
            .saturating_add(
                self.horizontal_sums_u16
                    .capacity()
                    .saturating_mul(std::mem::size_of::<u16>()),
            )
            .saturating_add(
                self.horizontal_tags
                    .capacity()
                    .saturating_mul(std::mem::size_of::<usize>()),
            )
            .saturating_add(self.luma_ring.capacity())
            .saturating_add(
                self.luma_tags
                    .capacity()
                    .saturating_mul(std::mem::size_of::<usize>()),
            )
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        GAUSSIAN_BLUR_PATHS
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn apply(&mut self, args: FrameToFrameArgs<'_>) -> EidosResult<()> {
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
        validate_luma_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let kernel = gaussian_blur_kernel(descriptor.fourcc, output_format)?;
        let path = kernel.path_kind;
        if self.path_policy() == CvPathPolicy::RequireNative && !path.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, path);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-filter::gaussian_blur".to_owned(),
                reason: "selected blur path is not native".to_owned(),
            });
        }
        self.metrics.select_path(path);

        let luma_start = Instant::now();
        let src = luma_source(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        self.metrics
            .record_stage_timing(1, luma_start.elapsed().as_nanos());
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        if src_rows.len() != dst_rows.len() || src_rows.width() != dst_rows.row_bytes() {
            return Err(EidosError::IncompatibleFrames {
                reason: "Gaussian blur source luma shape and destination luma shape differ",
            });
        }
        let mut stage_timings = GaussianStageTimings::new(self.metrics_level().records_detailed());
        let result = gaussian_blur_rows(
            self.config,
            src_rows,
            &mut dst_rows,
            &mut self.vertical_sums,
            &mut self.horizontal_sums,
            &mut self.horizontal_sums_u16,
            &mut self.horizontal_tags,
            &mut self.luma_ring,
            &mut self.luma_tags,
            &mut self.kernel,
            &mut stage_timings,
        );
        self.metrics
            .record_stage_timing(2, stage_timings.horizontal_ns);
        self.metrics
            .record_stage_timing(3, stage_timings.vertical_output_ns);
        if result.is_ok() {
            let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
            self.metrics.record_pixels(pixels, pixels);
            self.metrics.record_io_bytes(
                luma_filter_input_bytes(kernel.input_format, descriptor.width, descriptor.height),
                luma_filter_output_bytes(descriptor.width, descriptor.height),
            );
            self.metrics
                .record_scratch_high_water(self.scratch_capacity_bytes());
        }
        self.metrics.finish(timer);
        result
    }
}

impl CvInstrumentedOp for GaussianBlur {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::FilterGaussianBlur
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

macro_rules! gaussian_blur_kernels {
    ($(($input:expr, $path:expr, $reads:expr)),+ $(,)?) => {
        const GAUSSIAN_BLUR_KERNELS: &[LumaFilterKernel] = &[
            $(
                LumaFilterKernel {
                    input_format: $input,
                    path_kind: $path,
                    input_reads_per_pixel: $reads,
                },
            )+
        ];

        const GAUSSIAN_BLUR_PATHS: &[CvPathDeclaration] = &[
            $(
                luma_filter_path(CvOperationId::FilterGaussianBlur, $input, FourCc::R8, $path, $reads),
                luma_filter_path(CvOperationId::FilterGaussianBlur, $input, FourCc::GREY, $path, $reads),
            )+
        ];
    };
}

gaussian_blur_kernels! {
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

fn gaussian_blur_kernel(
    input_format: FourCc,
    output_format: FourCc,
) -> EidosResult<&'static LumaFilterKernel> {
    if !matches!(output_format, FourCc::R8 | FourCc::GREY) {
        return Err(EidosError::UnsupportedFormat {
            fourcc: output_format,
        });
    }
    GAUSSIAN_BLUR_KERNELS
        .iter()
        .find(|kernel| kernel.input_format == input_format)
        .ok_or(EidosError::UnsupportedFormat {
            fourcc: input_format,
        })
}
