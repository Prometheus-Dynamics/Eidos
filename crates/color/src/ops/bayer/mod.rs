use super::*;
use crate::ops::baseline::{copy_single_plane_to_luma, demosaic_bayer_to_packed};
use eidos_core::FrameLeaseCompat as _;

static BAYER_TO_LUMA_PATHS: [CvPathDeclaration; 8] = format_pair_paths(
    CvOperationId::ColorBayerToLuma,
    CvPathKind::Native,
    &BAYER_FORMATS,
    &SINGLE_BYTE_FORMATS,
);

static BAYER_DEMOSAIC_PATHS: [CvPathDeclaration; 24] = format_pair_paths(
    CvOperationId::ColorBayerDemosaicToRgb,
    CvPathKind::Native,
    &BAYER_FORMATS,
    &PACKED_COLOR_FORMATS,
);

impl BayerToLuma {
    pub fn new() -> Self {
        Self {
            metrics: CvMetricsState::new(CvOperationId::ColorBayerToLuma),
        }
    }

    pub fn apply(&mut self, args: ColorToLumaArgs<'_>) -> EidosResult<()> {
        let input = args.src.descriptor();
        let output_format = args.dst.as_frame().descriptor().fourcc;
        measure_color(&mut self.metrics, &input, output_format, None, || {
            validate_same_dimensions_ref(args.src, args.dst.as_frame())?;
            validate_no_alias_if_required_ref(args.src, args.dst.as_frame())?;
            validate_host_readable_layout_ref(args.src)?;
            validate_writable(args.dst.as_frame_mut())?;
            validate_luma_dst(args.dst)?;
            if !matches!(
                FrameFormatClass::from_fourcc(input.fourcc),
                FrameFormatClass::Bayer(_)
            ) {
                return Err(EidosError::UnsupportedFormat {
                    fourcc: input.fourcc,
                });
            }
            // The raw mosaic bytes are the luma plane: a copy.
            let execution = copy_single_plane_to_luma(args.src, args.dst)?;
            Ok(execution.on(color_run(
                CvPathKind::Native,
                CvBackendKind::ScalarSpecialized,
                frame_pixels(&input),
                1,
                1,
            )))
        })
    }
}

impl Default for BayerToLuma {
    fn default() -> Self {
        Self::new()
    }
}

eidos_core::impl_cv_instrumented_op!(
    BayerToLuma,
    CvOperationId::ColorBayerToLuma,
    paths = &BAYER_TO_LUMA_PATHS
);

impl BayerDemosaicToRgb {
    pub fn new() -> Self {
        Self::new_with_algorithm(BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3)
    }

    pub fn new_with_algorithm(algorithm: BayerDemosaicAlgorithm) -> Self {
        Self {
            algorithm,
            metrics: CvMetricsState::new(CvOperationId::ColorBayerDemosaicToRgb),
        }
    }

    pub fn algorithm(&self) -> BayerDemosaicAlgorithm {
        self.algorithm
    }

    pub fn apply(&mut self, args: ColorConvertArgs<'_>) -> EidosResult<()> {
        let input = args.src.descriptor();
        let output_format = args.dst.descriptor().fourcc;
        let algorithm = self.algorithm;
        measure_color(&mut self.metrics, &input, output_format, None, || {
            validate_same_dimensions_ref(args.src, &*args.dst)?;
            validate_no_alias_if_required_ref(args.src, args.dst)?;
            validate_host_readable_layout_ref(args.src)?;
            let pattern = match FrameFormatClass::from_fourcc(input.fourcc) {
                FrameFormatClass::Bayer(pattern) => pattern,
                _ => {
                    return Err(EidosError::UnsupportedFormat {
                        fourcc: input.fourcc,
                    });
                }
            };
            let dst_channels = match validate_writable(args.dst)?.format_class() {
                FrameFormatClass::PackedColor(channels) => channels,
                _ => {
                    return Err(EidosError::UnsupportedFormat {
                        fourcc: output_format,
                    });
                }
            };
            let (backend, rows) =
                demosaic_bayer_to_packed(args.src, args.dst, pattern, dst_channels, algorithm)?;
            Ok(rows.on(color_run(
                CvPathKind::Native,
                backend,
                frame_pixels(&input),
                1,
                dst_channels.bytes_per_pixel(),
            )))
        })
    }
}

impl Default for BayerDemosaicToRgb {
    fn default() -> Self {
        Self::new()
    }
}

eidos_core::impl_cv_instrumented_op!(
    BayerDemosaicToRgb,
    CvOperationId::ColorBayerDemosaicToRgb,
    paths = &BAYER_DEMOSAIC_PATHS
);
