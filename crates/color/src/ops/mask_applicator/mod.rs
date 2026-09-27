use super::*;

static MASK_APPLICATOR_PATHS: [CvPathDeclaration; 6] =
    packed_native_paths(CvOperationId::ColorMaskApplicator);

impl MaskApplicator {
    pub fn new() -> Self {
        Self {
            metrics: CvMetricsState::new(CvOperationId::ColorMaskApplicator),
        }
    }

    pub fn apply(&mut self, args: ApplyMaskArgs<'_>) -> EidosResult<()> {
        let input = args.frame.descriptor();
        measure_color(&mut self.metrics, &input, input.fourcc, None, || {
            let writable = validate_writable(args.frame)?;
            let channels = match writable.format_class() {
                FrameFormatClass::PackedColor(channels) => channels,
                _ => {
                    return Err(EidosError::UnsupportedFormat {
                        fourcc: input.fourcc,
                    });
                }
            };
            validate_same_dimensions(args.mask.as_frame(), args.frame)?;
            validate_mask_dst(args.mask)?;
            let width = args.frame.plane_shape(0)?.width;
            let bpp = channels.bytes_per_pixel();
            // The vector select needs native channel splits (AVX2, NEON);
            // elsewhere the scalar word-wide select is faster.
            let vector = eidos_frame::vector::fast_channel_split();
            let mask_rows = args.mask.as_frame().visible_rows(0)?;
            let mut frame_rows = args.frame.visible_rows_mut(0)?;
            let mut result = Ok(CvBackendKind::ScalarSpecialized);
            frame_rows.for_each_row_mut(|y, mut frame_row| {
                if result.is_err() {
                    return;
                }
                let Some(mask_row) = mask_rows.row(y) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "apply-mask row is outside mask data",
                    });
                    return;
                };
                let (mask, row) = (mask_row.data(), frame_row.data());
                result = if !vector {
                    mask_clear_rgb_packed_row(channels, width, mask, row)
                        .map(|_| CvBackendKind::ScalarSpecialized)
                } else if mask.len() < width || row.len() < width * bpp {
                    Err(EidosError::InvalidFrameDescriptor {
                        reason: "packed mask-clear row is shorter than visible width",
                    })
                } else {
                    Ok(crate::rows::clear_unmasked_row(channels, width, mask, row))
                };
            });
            // Each pixel reads its color and one mask byte.
            Ok(color_run(
                CvPathKind::Native,
                result?,
                frame_pixels(&input),
                bpp + 1,
                bpp,
            ))
        })
    }
}

impl Default for MaskApplicator {
    fn default() -> Self {
        Self::new()
    }
}

eidos_core::impl_cv_instrumented_op!(
    MaskApplicator,
    CvOperationId::ColorMaskApplicator,
    paths = &MASK_APPLICATOR_PATHS
);
