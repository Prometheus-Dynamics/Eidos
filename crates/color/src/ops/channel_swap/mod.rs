use super::*;
use crate::ops::baseline::{channel_swap_frame, convert_packed_color_roi};

const CHANNEL_SWAP_PATHS: [CvPathDeclaration; 36] =
    packed_conversion_paths(CvOperationId::ColorChannelSwap);
const IN_PLACE_CHANNEL_SWAP_PATHS: [CvPathDeclaration; 6] =
    packed_native_paths(CvOperationId::ColorInPlaceChannelSwap);

impl ChannelSwap {
    pub fn new() -> Self {
        Self {
            metrics: eidos_core::CvMetricsState::new(CvOperationId::ColorChannelSwap),
        }
    }

    pub fn apply(&mut self, args: ColorConvertArgs<'_>) -> EidosResult<()> {
        let input = args.src.descriptor();
        let output = args.dst.descriptor();
        let dimensions = CvDimensions {
            width: input.width,
            height: input.height,
        };
        let timer = self
            .metrics
            .begin(input.fourcc, output.fourcc, dimensions, None);
        let path = packed_conversion_path(input.fourcc, output.fourcc);
        if self.path_policy() == CvPathPolicy::RequireNative && !path.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, path);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-color::channel_swap".to_owned(),
                reason: "selected channel-swap path changes the packed format".to_owned(),
            });
        }
        self.metrics.select_path(path);
        if path == CvPathKind::Converted {
            self.metrics.record_conversion(input.fourcc, output.fourcc);
        }

        let result = channel_swap_frame(args);
        if let Ok(execution) = &result {
            self.metrics.select_backend(channel_swap_backend(
                execution.src_channels,
                execution.dst_channels,
            ));
            record_row_parallelism(&mut self.metrics, execution.rows);
            let pixels = u64::from(input.width) * u64::from(input.height);
            self.metrics.record_pixels(pixels, pixels);
            self.metrics.record_io_bytes(
                pixels.saturating_mul(execution.src_channels.bytes_per_pixel() as u64),
                pixels.saturating_mul(execution.dst_channels.bytes_per_pixel() as u64),
            );
        }
        self.metrics.finish(timer);
        result.map(|_| ())
    }

    pub fn apply_roi(&mut self, args: ColorConvertRoiArgs<'_>) -> EidosResult<()> {
        let input = args.src.descriptor();
        let output = args.dst.descriptor();
        let dimensions = CvDimensions {
            width: input.width,
            height: input.height,
        };
        let roi_dimensions = CvDimensions {
            width: args.roi.width,
            height: args.roi.height,
        };
        let timer = self.metrics.begin(
            input.fourcc,
            output.fourcc,
            dimensions,
            Some(roi_dimensions),
        );
        let path = packed_conversion_path(input.fourcc, output.fourcc);
        if self.path_policy() == CvPathPolicy::RequireNative && !path.is_native() {
            self.metrics
                .reject_path_by_policy(CvPathPolicy::RequireNative, path);
            self.metrics.finish(timer);
            return Err(EidosError::OperationFailed {
                context: "eidos-color::channel_swap_roi".to_owned(),
                reason: "selected channel-swap ROI path changes the packed format".to_owned(),
            });
        }
        self.metrics.select_path(path);
        self.metrics
            .select_backend(CvBackendKind::ScalarSpecialized);
        if path == CvPathKind::Converted {
            self.metrics.record_conversion(input.fourcc, output.fourcc);
        }

        let result = convert_packed_color_roi(args, |rgba| rgba);
        if result.is_ok() {
            self.metrics
                .select_parallelism(eidos_core::CvParallelismKind::Serial, 1);
            let input_bpp = packed_bytes_per_pixel(input.fourcc).unwrap_or_default();
            let output_bpp = packed_bytes_per_pixel(output.fourcc).unwrap_or_default();
            let pixels = u64::from(roi_dimensions.width) * u64::from(roi_dimensions.height);
            self.metrics.record_pixels(pixels, pixels);
            self.metrics.record_io_bytes(
                pixels.saturating_mul(input_bpp as u64),
                pixels.saturating_mul(output_bpp as u64),
            );
        }
        self.metrics.finish(timer);
        result
    }
}

impl Default for ChannelSwap {
    fn default() -> Self {
        Self::new()
    }
}

eidos_core::impl_cv_instrumented_op!(
    ChannelSwap,
    CvOperationId::ColorChannelSwap,
    paths = &CHANNEL_SWAP_PATHS
);

impl InPlaceChannelSwap {
    pub fn new() -> Self {
        Self {
            metrics: eidos_core::CvMetricsState::new(CvOperationId::ColorInPlaceChannelSwap),
        }
    }

    pub fn apply(&mut self, args: ColorAdjustArgs<'_>) -> EidosResult<()> {
        let descriptor = args.frame.descriptor();
        let dimensions = CvDimensions {
            width: descriptor.width,
            height: descriptor.height,
        };
        let timer = self
            .metrics
            .begin(descriptor.fourcc, descriptor.fourcc, dimensions, None);
        let writable = validate_writable(args.frame)?;
        let channels = match writable.format_class() {
            FrameFormatClass::PackedColor(channels) => channels,
            _ => {
                return Err(EidosError::UnsupportedFormat {
                    fourcc: descriptor.fourcc,
                });
            }
        };
        let bpp = channels.bytes_per_pixel();
        self.metrics.select_path(CvPathKind::Native);
        self.metrics
            .select_backend(CvBackendKind::ScalarSpecialized);
        let result =
            eidos_frame::row_execution::for_each_visible_row_mut(writable.frame(), 0, |_, row| {
                for pixel in row.chunks_exact_mut(bpp) {
                    pixel.swap(0, 2);
                }
                Ok(())
            });
        let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
        finish_color_row_operation(&mut self.metrics, timer, result, pixels, bpp, bpp)
    }
}

impl Default for InPlaceChannelSwap {
    fn default() -> Self {
        Self::new()
    }
}

eidos_core::impl_cv_instrumented_op!(
    InPlaceChannelSwap,
    CvOperationId::ColorInPlaceChannelSwap,
    paths = &IN_PLACE_CHANNEL_SWAP_PATHS
);

fn channel_swap_backend(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
) -> CvBackendKind {
    let accelerated = matches!(
        (src_channels, dst_channels),
        (PackedChannels::Rgba, PackedChannels::Bgra) | (PackedChannels::Bgra, PackedChannels::Rgba)
    );
    if accelerated {
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        if eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon) {
            return CvBackendKind::Neon;
        }
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Ssse3) {
            return CvBackendKind::X86Ssse3;
        }
    }
    let _ = accelerated;
    CvBackendKind::ScalarSpecialized
}

fn packed_bytes_per_pixel(format: FourCc) -> Option<usize> {
    match FrameFormatClass::from_fourcc(format) {
        FrameFormatClass::PackedColor(channels) => Some(channels.bytes_per_pixel()),
        _ => None,
    }
}
