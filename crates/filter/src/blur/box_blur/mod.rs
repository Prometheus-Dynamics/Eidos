use super::*;
use crate::blur::baseline::{blur_rows, try_blur_rows_3x3_clamp_parallel};
use std::mem::size_of;
impl BoxBlur {
    pub fn new(config: BlurConfig) -> Self {
        Self {
            config,
            vertical_sums: Vec::new(),
            horizontal_sums: Vec::new(),
            horizontal_sums_u16: Vec::new(),
            horizontal_tags: Vec::new(),
            luma_ring: Vec::new(),
            luma_tags: Vec::new(),
            metrics: eidos_core::CvMetricsState::new(CvOperationId::FilterBoxBlur),
        }
    }

    pub fn config(&self) -> BlurConfig {
        self.config
    }

    pub fn scratch_capacity_pixels(&self) -> usize {
        self.vertical_sums
            .len()
            .min(self.horizontal_sums.len())
            .max(self.vertical_sums.len().min(self.horizontal_sums_u16.len()))
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        BOX_BLUR_PATHS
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
        let dimensions = CvDimensions {
            width: descriptor.width,
            height: descriptor.height,
        };
        let timer = self.metrics.begin(
            descriptor.fourcc,
            args.dst.as_frame().descriptor().fourcc,
            dimensions,
            None,
        );
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_luma_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let kernel = box_blur_kernel(descriptor.fourcc, args.dst.as_frame().descriptor().fourcc)?;
        let path = kernel.path_kind;
        if self.path_policy() == CvPathPolicy::RequireNative && !path.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, path);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-filter::box_blur".to_owned(),
                reason: "selected blur path is not native".to_owned(),
            });
        }
        self.metrics.select_path(path);
        let src = luma_source(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        let dst_shape = args.dst.as_frame().plane_shape(0)?;
        if src_rows.len() != dst_shape.height || src_rows.width() != dst_shape.row_bytes {
            return Err(EidosError::IncompatibleFrames {
                reason: "blur source luma shape and destination luma shape differ",
            });
        }

        let parallel = if self.config.radius == 1 && self.config.border == BorderMode::Clamp {
            try_blur_rows_3x3_clamp_parallel(
                src_rows,
                args.dst.as_frame_mut(),
                &mut self.vertical_sums,
                &mut self.horizontal_sums_u16,
            )
        } else {
            Ok(None)
        };
        let (result, execution) = match parallel {
            Ok(Some(execution)) => (Ok(()), Some(execution)),
            Ok(None) => (
                blur_rows(
                    self.config,
                    src_rows,
                    args.dst.as_frame_mut(),
                    &mut self.vertical_sums,
                    &mut self.horizontal_sums,
                    &mut self.horizontal_sums_u16,
                    &mut self.horizontal_tags,
                    &mut self.luma_ring,
                    &mut self.luma_tags,
                ),
                None,
            ),
            Err(err) => (Err(err), None),
        };
        if result.is_ok() {
            self.metrics.select_backend(
                if self.config.radius == 1
                    && self.config.border == BorderMode::Clamp
                    && matches!(
                        src_rows.kind(),
                        LumaSourceKind::Native | LumaSourceKind::Nv12
                    )
                {
                    box_3x3_backend()
                } else {
                    CvBackendKind::ScalarSpecialized
                },
            );
            self.metrics.select_parallelism(
                if execution.is_some_and(|execution| execution.report.used_rayon()) {
                    CvParallelismKind::Rayon
                } else {
                    CvParallelismKind::Serial
                },
                execution.map_or(1, |execution| execution.report.worker_threads()),
            );
            let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
            let scratch_bytes = (self.vertical_sums.len() + self.horizontal_sums.len())
                * size_of::<u32>()
                + self.horizontal_sums_u16.len() * size_of::<u16>()
                + self.horizontal_tags.len() * size_of::<usize>()
                + self.luma_ring.len()
                + self.luma_tags.len() * size_of::<usize>()
                + execution.map_or(0, |execution| execution.transient_scratch_bytes);
            self.metrics.record_pixels(pixels, pixels);
            self.metrics.record_io_bytes(
                box_blur_input_bytes(kernel.input_format, descriptor.width, descriptor.height),
                box_blur_output_bytes(descriptor.width, descriptor.height),
            );
            self.metrics.record_scratch_high_water(scratch_bytes);
        }
        self.metrics.finish(timer);
        result
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
fn box_3x3_backend() -> CvBackendKind {
    CvBackendKind::Neon
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
fn box_3x3_backend() -> CvBackendKind {
    let features = eidos_core::detected_x86_features();
    if features.supports(eidos_core::X86Feature::Avx2) {
        return CvBackendKind::X86Avx2;
    }
    if features.supports(eidos_core::X86Feature::Sse2) {
        return CvBackendKind::X86Sse2;
    }
    CvBackendKind::ScalarSpecialized
}

#[cfg(not(any(
    all(feature = "neon", target_arch = "aarch64"),
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
)))]
fn box_3x3_backend() -> CvBackendKind {
    #[cfg(feature = "simd")]
    if eidos_frame::row_kernels::simd::is_preferred_u8_backend() {
        return CvBackendKind::PortableSimd;
    }
    CvBackendKind::ScalarSpecialized
}

impl CvInstrumentedOp for BoxBlur {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::FilterBoxBlur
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BoxBlurKernel {
    input_format: FourCc,
    path_kind: CvPathKind,
    input_reads_per_pixel: u8,
}

macro_rules! box_blur_kernels {
    ($(($input:expr, $path:expr, $reads:expr)),+ $(,)?) => {
        const BOX_BLUR_KERNELS: &[BoxBlurKernel] = &[
            $(
                BoxBlurKernel {
                    input_format: $input,
                    path_kind: $path,
                    input_reads_per_pixel: $reads,
                },
            )+
        ];

        const BOX_BLUR_PATHS: &[CvPathDeclaration] = &[
            $(
                blur_path($input, FourCc::R8, $path, $reads),
                blur_path($input, FourCc::GREY, $path, $reads),
            )+
        ];
    };
}

box_blur_kernels! {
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

fn box_blur_kernel(
    input_format: FourCc,
    output_format: FourCc,
) -> EidosResult<&'static BoxBlurKernel> {
    if !matches!(output_format, FourCc::R8 | FourCc::GREY) {
        return Err(EidosError::UnsupportedFormat {
            fourcc: output_format,
        });
    }
    BOX_BLUR_KERNELS
        .iter()
        .find(|kernel| kernel.input_format == input_format)
        .ok_or(EidosError::UnsupportedFormat {
            fourcc: input_format,
        })
}

fn box_blur_input_bytes(input_format: FourCc, width: u32, height: u32) -> u64 {
    let format = match input_format {
        FourCc::R8 | FourCc::GREY | FourCc::NV12 => FrameFormatClass::Luma8,
        FourCc::YUYV => FrameFormatClass::Yuyv,
        FourCc::RG24 | FourCc::RGB3 | FourCc::BG24 | FourCc::BGR3 => {
            FrameFormatClass::PackedColor(PackedChannels::Rgb)
        }
        FourCc::RGBA | FourCc::BGRA => FrameFormatClass::PackedColor(PackedChannels::Rgba),
        _ => return 0,
    };
    visible_frame_bytes(width, height, format).unwrap_or(0) as u64
}

fn box_blur_output_bytes(width: u32, height: u32) -> u64 {
    visible_frame_bytes(width, height, FrameFormatClass::Luma8).unwrap_or(0) as u64
}

const fn blur_path(
    input_format: FourCc,
    output_format: FourCc,
    path_kind: CvPathKind,
    input_reads_per_pixel: u8,
) -> CvPathDeclaration {
    CvPathDeclaration::new(
        CvOperationId::FilterBoxBlur,
        path_kind,
        input_format,
        output_format,
        input_reads_per_pixel,
        1,
    )
    .with_scratch(true)
}
