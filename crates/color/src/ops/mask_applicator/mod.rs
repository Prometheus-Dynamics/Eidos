use super::*;

/// Whether `wide` clears unmasked pixels on the lanes: no consistent win
/// (0.87-1.38x on x86-64 across runs, 0.95x on the CM5).
const WIDE_CLEAR_UNMASKED: bool = false;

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
            // The vector select needs native channel splits (AVX2, NEON), or
            // `wide` per `WIDE_CLEAR_UNMASKED`; elsewhere the scalar
            // word-wide select is faster.
            let vector = crate::rows::packed_lanes(WIDE_CLEAR_UNMASKED);
            let mask_rows = args.mask.as_frame().visible_rows(0)?;
            let (rows, backend) =
                eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
                    // Only native splits make the rows bandwidth-bound.
                    let hint = crate::rows::packed_row_hint(crate::rows::packed_lanes(false));
                    // Four-byte rows are a cheap word select: at 1080p Rayon
                    // measured 0.65-1.07x of serial rows on 24 workers, no
                    // consistent win, so they stay serial.
                    let policy = if bpp == 4 {
                        eidos_frame::row_execution::RowExecutionPolicy::Serial
                    } else {
                        eidos_frame::row_execution::RowExecutionPolicy::Auto
                    };
                    eidos_frame::row_execution::for_each_visible_row_mut_rayon_or_loop(
                        args.frame,
                        0,
                        policy,
                        hint,
                        |y, row| {
                            let mask = mask_rows
                                .row(y)
                                .ok_or(EidosError::InvalidFrameDescriptor {
                                    reason: "apply-mask row is outside mask data",
                                })?
                                .data();
                            let backend = if !vector {
                                mask_clear_rgb_packed_row(channels, width, mask, row)?;
                                CvBackendKind::ScalarSpecialized
                            } else if mask.len() < width || row.len() < width * bpp {
                                return Err(EidosError::InvalidFrameDescriptor {
                                    reason: "packed mask-clear row is shorter than visible width",
                                });
                            } else {
                                crate::rows::clear_unmasked_row(channels, width, mask, row)
                            };
                            eidos_frame::backend_tally::note(backend, width);
                            Ok(())
                        },
                    )
                });
            // Each pixel reads its color and one mask byte.
            Ok(rows?.on(color_run(
                CvPathKind::Native,
                backend,
                frame_pixels(&input),
                bpp + 1,
                bpp,
            )))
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
