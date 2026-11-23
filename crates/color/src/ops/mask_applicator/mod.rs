use super::*;
use eidos_core::FrameLeaseCompat as _;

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
            // Clears `pixels` pixels: a row, or a band of whole rows.
            let clear = |pixels: usize, mask: &[u8], row: &mut [u8]| {
                let backend = if !vector {
                    mask_clear_rgb_packed_row(channels, pixels, mask, row)?;
                    CvBackendKind::ScalarSpecialized
                } else if mask.len() < pixels || row.len() < pixels * bpp {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "packed mask-clear row is shorter than visible width",
                    });
                } else {
                    crate::rows::clear_unmasked_row(channels, pixels, mask, row)
                };
                eidos_frame::backend_tally::note(backend, pixels);
                Ok(())
            };
            // Only native splits make the rows bandwidth-bound.
            let hint = crate::rows::packed_row_hint(crate::rows::packed_lanes(false));
            let height = args.frame.plane_shape(0)?.height;
            let tight_mask = args.mask.as_frame().try_as_contiguous_visible_plane(0)?;
            let (rows, backend) =
                eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
                    // Tight planes clear as whole-row bands, sparing the
                    // per-row setup. Four-byte rows are a cheap word select
                    // that Rayon's per-call cost outweighs below 2 MiB.
                    if let Some(mask_plane) = tight_mask
                        && let Some(mut plane) =
                            args.frame.try_as_contiguous_visible_plane_mut(0)?
                    {
                        let plane_slice = plane.data();
                        let policy = if bpp == 4 {
                            eidos_frame::row_execution::auto_policy_with_min_bytes(
                                plane_slice.len(),
                                crate::ops::ROW_PARALLEL_MIN_BYTES,
                            )
                        } else {
                            eidos_frame::row_execution::RowExecutionPolicy::Auto
                        };
                        return eidos_frame::row_execution::for_each_tight_band_mut(
                            plane_slice,
                            height,
                            width * bpp,
                            policy,
                            hint,
                            |band, rows| {
                                let mask = &mask_plane[band.start * width..band.end * width];
                                clear(band.len() * width, mask, rows)
                            },
                        );
                    }
                    // Strided four-byte rows stay serial: through the per-row
                    // executor they measured 0.65-1.07x of serial rows.
                    let policy = if bpp == 4 {
                        eidos_frame::row_execution::RowExecutionPolicy::Serial
                    } else {
                        eidos_frame::row_execution::RowExecutionPolicy::Auto
                    };
                    let mask_rows = args.mask.as_frame().visible_rows(0)?;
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
                            clear(width, mask, row)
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
