use super::*;
use crate::ops::baseline::{channel_swap_frame, convert_packed_color_roi};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// Whether `wide` swaps red and blue in place on the lanes: 1.4x on
/// x86-64, no gain on the CM5 (1.0x).
const WIDE_SWAP_IN_PLACE: bool = cfg!(target_arch = "x86_64");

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

        let (result, backend) =
            eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
                channel_swap_frame(args)
            });
        if let Ok(execution) = &result {
            self.metrics.select_backend(backend);
            execution.rows.record_into(&mut self.metrics);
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

        let result = convert_packed_color_roi(args, |rgba| rgba).map(|_| ());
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
        let dimensions = CvDimensions::from(&descriptor);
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
        let width = descriptor.width as usize;
        // Byte swaps only pay off on the vector lanes where the backend
        // splits channels natively (AVX2, NEON), and on `wide` per
        // `WIDE_SWAP_IN_PLACE`.
        let vector = crate::rows::packed_lanes(WIDE_SWAP_IN_PLACE);
        self.metrics.select_path(CvPathKind::Native);
        // Swaps `pixels` pixels in place: a row, or a band of whole rows.
        let swap = |pixels: usize, row: &mut [u8]| {
            let backend = if vector {
                crate::rows::swap_red_blue_in_place_row(channels, pixels, row)
            } else {
                for pixel in row.chunks_exact_mut(bpp).take(pixels) {
                    pixel.swap(0, 2);
                }
                CvBackendKind::ScalarSpecialized
            };
            eidos_frame::backend_tally::note(backend, pixels);
            Ok(())
        };
        let height = descriptor.height as usize;
        let frame = writable.frame();
        let (result, backend) =
            eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
                // Tight planes swap as whole-row bands, sparing the per-row
                // setup. Rayon's per-call cost outweighs the light swap at
                // 640x480 (0.9x serial); from 720p it is 1.2-1.5x faster.
                match frame.try_as_contiguous_visible_plane_mut(0)? {
                    Some(mut plane) => eidos_frame::row_execution::for_each_tight_band_mut(
                        plane.data(),
                        height,
                        width * bpp,
                        eidos_frame::row_execution::auto_policy_with_min_bytes(
                            width * height * bpp,
                            crate::ops::ROW_PARALLEL_MIN_BYTES,
                        ),
                        eidos_frame::row_execution::RowExecutionWorkHint::Balanced,
                        |band, rows| swap(band.len() * width, rows),
                    ),
                    None => {
                        eidos_frame::row_execution::for_each_visible_row_mut(frame, 0, |_, row| {
                            swap(width, row)
                        })
                        .map(eidos_frame::row_execution::ExecutionSummary::from)
                    }
                }
            });
        self.metrics.select_backend(backend);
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

fn packed_bytes_per_pixel(format: FourCc) -> Option<usize> {
    match FrameFormatClass::from_fourcc(format) {
        FrameFormatClass::PackedColor(channels) => Some(channels.bytes_per_pixel()),
        _ => None,
    }
}
