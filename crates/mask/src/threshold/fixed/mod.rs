use super::*;
use crate::threshold::baseline::{threshold_luma_frame, threshold_luma_roi_rows};
use crate::threshold::output::{allocate_mask_from_spec, mask_storage_bytes};
impl ThresholdLuma {
    pub fn new(config: ThresholdConfig) -> Self {
        Self {
            config,
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskThresholdLuma),
        }
    }

    pub fn config(&self) -> ThresholdConfig {
        self.config
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        THRESHOLD_LUMA_PATHS
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn apply(&mut self, args: ThresholdArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let dst_format = args.dst.as_frame().descriptor().fourcc;
        let dimensions = CvDimensions {
            width: descriptor.width,
            height: descriptor.height,
        };
        let timer = self
            .metrics
            .begin(descriptor.fourcc, dst_format, dimensions, None);
        let kernel = threshold_luma_kernel(descriptor.fourcc, dst_format)?;
        let path = kernel.path_kind;
        if self.path_policy() == CvPathPolicy::RequireNative && !path.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, path);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-mask::threshold_luma".to_owned(),
                reason: "selected threshold path is not native".to_owned(),
            });
        }
        let source = luma_source(args.src, LumaPolicy::PreferNative)?;
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_mask_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let source_rows = source.rows()?;
        let dst_shape = args.dst.as_frame().plane_shape(0)?;
        if source_rows.len() != dst_shape.height || source_rows.width() != dst_shape.row_bytes {
            return Err(EidosError::IncompatibleFrames {
                reason: "threshold source luma shape and destination mask shape differ",
            });
        }
        self.metrics.select_path(path);
        self.metrics
            .select_backend(threshold_luma_execution_backend(
                kernel.input_format,
                self.config.level,
            ));
        let result = threshold_luma_frame(self.config.level, source_rows, args.dst.as_frame_mut());
        if let Ok(execution) = &result {
            self.metrics.select_parallelism(
                if execution.used_rayon() {
                    eidos_core::CvParallelismKind::Rayon
                } else {
                    eidos_core::CvParallelismKind::Serial
                },
                execution.worker_threads(),
            );
        }
        if result.is_ok() {
            let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
            self.metrics.record_pixels(pixels, pixels);
            self.metrics.record_io_bytes(
                threshold_luma_input_bytes(kernel, descriptor.width, descriptor.height),
                threshold_luma_output_bytes(descriptor.width, descriptor.height),
            );
        }
        self.metrics.finish(timer);
        result.map(|_| ())
    }

    pub fn apply_roi(&mut self, args: RoiThresholdArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let dst_format = args.dst.as_frame().descriptor().fourcc;
        let dimensions = CvDimensions {
            width: descriptor.width,
            height: descriptor.height,
        };
        let roi_dimensions = Some(CvDimensions {
            width: args.roi.width,
            height: args.roi.height,
        });
        let timer = self
            .metrics
            .begin(descriptor.fourcc, dst_format, dimensions, roi_dimensions);
        let kernel = threshold_luma_kernel(descriptor.fourcc, dst_format)?;
        let path = kernel.path_kind;
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_mask_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let roi = roi_view(args.src, args.roi)?;
        let source_rows = roi.luma_rows(LumaPolicy::PreferNative)?;
        if self.path_policy() == CvPathPolicy::RequireNative && !path.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, path);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-mask::threshold_luma".to_owned(),
                reason: "selected threshold path is not native".to_owned(),
            });
        }
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        self.metrics.select_path(path);
        self.metrics
            .select_backend(threshold_luma_execution_backend(
                kernel.input_format,
                self.config.level,
            ));
        let result =
            threshold_luma_roi_rows(self.config.level, source_rows, &mut dst_rows, args.roi);
        if result.is_ok() {
            self.metrics
                .select_parallelism(eidos_core::CvParallelismKind::Serial, 1);
            let pixels = u64::from(args.roi.width) * u64::from(args.roi.height);
            self.metrics.record_pixels(pixels, pixels);
            self.metrics.record_io_bytes(
                threshold_luma_input_bytes(kernel, args.roi.width, args.roi.height),
                threshold_luma_output_bytes(args.roi.width, args.roi.height),
            );
        }
        self.metrics.finish(timer);
        result
    }

    pub fn allocate_dst(&self, src: &FrameLease, timestamp: u64) -> EidosResult<MaskFrame> {
        allocate_mask_from_spec(
            src,
            MaskSpec {
                timestamp,
                ..MaskSpec::default()
            },
        )
    }

    pub fn apply_with_output<'a>(
        &mut self,
        args: ThresholdOutputArgs<'a>,
    ) -> EidosResult<MaskOutputResult<'a>> {
        match args.output {
            MaskOutput::Borrowed(dst) => {
                self.apply(ThresholdArgs { src: args.src, dst })?;
                self.metrics.record_borrowed_output();
                Ok(MaskOutputResult::Borrowed(dst))
            }
            MaskOutput::Alloc(spec) => {
                let mut dst = allocate_mask_from_spec(args.src, spec)?;
                let output_bytes = mask_storage_bytes(&dst);
                self.apply(ThresholdArgs {
                    src: args.src,
                    dst: &mut dst,
                })?;
                self.metrics.record_allocated_output(output_bytes);
                Ok(MaskOutputResult::Allocated(dst))
            }
        }
    }

    pub fn apply_to_new(&mut self, src: &FrameLease, timestamp: u64) -> EidosResult<MaskFrame> {
        match self.apply_with_output(ThresholdOutputArgs {
            src,
            output: MaskOutput::Alloc(MaskSpec {
                timestamp,
                ..MaskSpec::default()
            }),
        })? {
            MaskOutputResult::Allocated(mask) => Ok(mask),
            MaskOutputResult::Borrowed(_) => unreachable!("alloc output returned borrowed mask"),
        }
    }
}

impl CvInstrumentedOp for ThresholdLuma {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::MaskThresholdLuma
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
struct ThresholdLumaKernel {
    input_format: FourCc,
    path_kind: CvPathKind,
    input_reads_per_pixel: u8,
}

macro_rules! threshold_luma_kernels {
    ($(($input:expr, $path:expr, $reads:expr)),+ $(,)?) => {
        const THRESHOLD_LUMA_KERNELS: &[ThresholdLumaKernel] = &[
            $(
                ThresholdLumaKernel {
                    input_format: $input,
                    path_kind: $path,
                    input_reads_per_pixel: $reads,
                },
            )+
        ];

        const THRESHOLD_LUMA_PATHS: &[CvPathDeclaration] = &[
            $(
                threshold_path($input, FourCc::R8, $path, $reads),
                threshold_path($input, FourCc::GREY, $path, $reads),
            )+
        ];
    };
}

threshold_luma_kernels! {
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

fn threshold_luma_kernel(
    input_format: FourCc,
    output_format: FourCc,
) -> EidosResult<&'static ThresholdLumaKernel> {
    if !matches!(output_format, FourCc::R8 | FourCc::GREY) {
        return Err(EidosError::UnsupportedFormat {
            fourcc: output_format,
        });
    }
    THRESHOLD_LUMA_KERNELS
        .iter()
        .find(|kernel| kernel.input_format == input_format)
        .ok_or(EidosError::UnsupportedFormat {
            fourcc: input_format,
        })
}

fn threshold_luma_execution_backend(input_format: FourCc, level: u8) -> CvBackendKind {
    if level == 0 {
        CvBackendKind::Scalar
    } else {
        threshold_luma_backend(input_format)
    }
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
fn threshold_luma_backend(input_format: FourCc) -> CvBackendKind {
    threshold_luma_x86_backend(input_format, eidos_core::detected_x86_features())
}

#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
fn threshold_luma_x86_backend(
    input_format: FourCc,
    features: eidos_core::X86FeatureSet,
) -> CvBackendKind {
    match input_format {
        FourCc::R8 | FourCc::GREY | FourCc::NV12 => {
            if features.supports(eidos_core::X86Feature::Avx2) {
                CvBackendKind::X86Avx2
            } else if features.supports(eidos_core::X86Feature::Sse2) {
                CvBackendKind::X86Sse2
            } else {
                CvBackendKind::Scalar
            }
        }
        FourCc::YUYV => {
            if features.supports(eidos_core::X86Feature::Avx2) {
                CvBackendKind::X86Avx2
            } else if features.supports(eidos_core::X86Feature::Sse2) {
                CvBackendKind::X86Sse2
            } else {
                CvBackendKind::ScalarSpecialized
            }
        }
        FourCc::RGBA | FourCc::BGRA => {
            if features.supports(eidos_core::X86Feature::Avx2) {
                CvBackendKind::X86Avx2
            } else if features.supports(eidos_core::X86Feature::Ssse3) {
                CvBackendKind::X86Ssse3
            } else {
                CvBackendKind::ScalarSpecialized
            }
        }
        FourCc::RG24 | FourCc::RGB3 | FourCc::BGR3 | FourCc::BG24 => {
            if features.supports(eidos_core::X86Feature::Ssse3) {
                CvBackendKind::X86Ssse3
            } else {
                CvBackendKind::ScalarSpecialized
            }
        }
        _ => CvBackendKind::Scalar,
    }
}

#[cfg(all(
    test,
    feature = "x86",
    any(target_arch = "x86", target_arch = "x86_64")
))]
mod x86_backend_tests {
    use super::*;

    #[test]
    fn yuyv_without_sse2_reports_scalar_specialized() {
        assert_eq!(
            threshold_luma_x86_backend(FourCc::YUYV, eidos_core::X86FeatureSet::default()),
            CvBackendKind::ScalarSpecialized
        );
        assert_eq!(
            threshold_luma_x86_backend(FourCc::R8, eidos_core::X86FeatureSet::default()),
            CvBackendKind::Scalar
        );
    }
}

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
fn threshold_luma_backend(input_format: FourCc) -> CvBackendKind {
    if eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon) {
        match input_format {
            FourCc::R8
            | FourCc::GREY
            | FourCc::NV12
            | FourCc::YUYV
            | FourCc::RG24
            | FourCc::RGB3
            | FourCc::BGR3
            | FourCc::BG24
            | FourCc::RGBA
            | FourCc::BGRA => CvBackendKind::Neon,
            _ => CvBackendKind::Scalar,
        }
    } else {
        threshold_luma_scalar_backend(input_format)
    }
}

#[cfg(not(any(
    all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
    all(feature = "neon", target_arch = "aarch64")
)))]
fn threshold_luma_backend(input_format: FourCc) -> CvBackendKind {
    #[cfg(feature = "simd")]
    if matches!(input_format, FourCc::R8 | FourCc::GREY | FourCc::NV12)
        && eidos_frame::row_kernels::simd::is_preferred_u8_backend()
    {
        return CvBackendKind::PortableSimd;
    }
    threshold_luma_scalar_backend(input_format)
}

#[cfg(any(
    not(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))),
    all(feature = "neon", target_arch = "aarch64")
))]
fn threshold_luma_scalar_backend(input_format: FourCc) -> CvBackendKind {
    match input_format {
        FourCc::R8 | FourCc::GREY | FourCc::NV12 => CvBackendKind::Scalar,
        FourCc::YUYV
        | FourCc::RG24
        | FourCc::RGB3
        | FourCc::BGR3
        | FourCc::BG24
        | FourCc::RGBA
        | FourCc::BGRA => CvBackendKind::ScalarSpecialized,
        _ => CvBackendKind::Scalar,
    }
}

fn threshold_luma_input_bytes(kernel: &ThresholdLumaKernel, width: u32, height: u32) -> u64 {
    let format = match kernel.input_format {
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

fn threshold_luma_output_bytes(width: u32, height: u32) -> u64 {
    visible_frame_bytes(width, height, FrameFormatClass::Luma8).unwrap_or(0) as u64
}

const fn threshold_path(
    input_format: FourCc,
    output_format: FourCc,
    path_kind: CvPathKind,
    input_reads_per_pixel: u8,
) -> CvPathDeclaration {
    CvPathDeclaration::new(
        CvOperationId::MaskThresholdLuma,
        path_kind,
        input_format,
        output_format,
        input_reads_per_pixel,
        1,
    )
}
