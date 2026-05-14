use super::*;
use crate::blur::baseline::median_blur_rows;
use std::time::Instant;

const MEDIAN_BLUR_PATHS: &[CvPathDeclaration] = &[
    median_blur_path(FourCc::R8, FourCc::R8, CvPathKind::Native, 1),
    median_blur_path(FourCc::R8, FourCc::GREY, CvPathKind::Native, 1),
    median_blur_path(FourCc::GREY, FourCc::R8, CvPathKind::Native, 1),
    median_blur_path(FourCc::GREY, FourCc::GREY, CvPathKind::Native, 1),
    median_blur_path(FourCc::NV12, FourCc::R8, CvPathKind::Native, 1),
    median_blur_path(FourCc::NV12, FourCc::GREY, CvPathKind::Native, 1),
    median_blur_path(FourCc::YUYV, FourCc::R8, CvPathKind::DerivedLuma, 2),
    median_blur_path(FourCc::YUYV, FourCc::GREY, CvPathKind::DerivedLuma, 2),
    median_blur_path(FourCc::RG24, FourCc::R8, CvPathKind::DerivedLuma, 3),
    median_blur_path(FourCc::RG24, FourCc::GREY, CvPathKind::DerivedLuma, 3),
    median_blur_path(FourCc::RGB3, FourCc::R8, CvPathKind::DerivedLuma, 3),
    median_blur_path(FourCc::RGB3, FourCc::GREY, CvPathKind::DerivedLuma, 3),
    median_blur_path(FourCc::BGR3, FourCc::R8, CvPathKind::DerivedLuma, 3),
    median_blur_path(FourCc::BGR3, FourCc::GREY, CvPathKind::DerivedLuma, 3),
    median_blur_path(FourCc::BG24, FourCc::R8, CvPathKind::DerivedLuma, 3),
    median_blur_path(FourCc::BG24, FourCc::GREY, CvPathKind::DerivedLuma, 3),
    median_blur_path(FourCc::RGBA, FourCc::R8, CvPathKind::DerivedLuma, 4),
    median_blur_path(FourCc::RGBA, FourCc::GREY, CvPathKind::DerivedLuma, 4),
    median_blur_path(FourCc::BGRA, FourCc::R8, CvPathKind::DerivedLuma, 4),
    median_blur_path(FourCc::BGRA, FourCc::GREY, CvPathKind::DerivedLuma, 4),
];

const fn median_blur_path(
    input_format: FourCc,
    output_format: FourCc,
    path_kind: CvPathKind,
    input_reads_per_pixel: u8,
) -> CvPathDeclaration {
    luma_filter_path(
        CvOperationId::FilterMedianBlur,
        input_format,
        output_format,
        path_kind,
        input_reads_per_pixel,
    )
}

impl MedianBlur {
    pub fn new(config: BlurConfig) -> Self {
        Self {
            config,
            window: Vec::new(),
            metrics: CvMetricsState::new(CvOperationId::FilterMedianBlur),
        }
    }

    pub fn config(&self) -> BlurConfig {
        self.config
    }

    pub fn scratch_capacity_pixels(&self) -> usize {
        self.window.capacity()
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        MEDIAN_BLUR_PATHS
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

        let kernel = luma_filter_kernel(descriptor.fourcc, output_format)?;
        if self.path_policy() == CvPathPolicy::RequireNative && !kernel.path_kind.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, kernel.path_kind);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-filter::median_blur".to_owned(),
                reason: "selected median blur path is not native".to_owned(),
            });
        }
        self.metrics.select_path(kernel.path_kind);

        let luma_start = Instant::now();
        let src = luma_source(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        self.metrics
            .record_stage_timing(1, luma_start.elapsed().as_nanos());
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        if src_rows.len() != dst_rows.len() || src_rows.width() != dst_rows.row_bytes() {
            return Err(EidosError::IncompatibleFrames {
                reason: "median blur source luma shape and destination luma shape differ",
            });
        }
        let row_start = Instant::now();
        let result = median_blur_rows(self.config, src_rows, &mut dst_rows, &mut self.window);
        if result.is_ok() {
            self.metrics
                .record_stage_timing(2, row_start.elapsed().as_nanos());
            let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
            self.metrics.record_pixels(pixels, pixels);
            self.metrics.record_io_bytes(
                luma_filter_input_bytes(descriptor.fourcc, descriptor.width, descriptor.height),
                luma_filter_output_bytes(descriptor.width, descriptor.height),
            );
            self.metrics
                .record_scratch_high_water(self.scratch_capacity_pixels());
            self.metrics.finish(timer);
        }
        result
    }
}

impl CvInstrumentedOp for MedianBlur {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::FilterMedianBlur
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
