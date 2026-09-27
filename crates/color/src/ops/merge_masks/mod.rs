use super::*;

static MERGE_MASKS_PATHS: [CvPathDeclaration; 2] = CvPathDeclaration::native_for(
    CvOperationId::ColorMergeMasks,
    [FourCc::R8, FourCc::GREY],
    2,
    1,
);

impl MergeMasks {
    pub fn new() -> Self {
        Self {
            metrics: CvMetricsState::new(CvOperationId::ColorMergeMasks),
        }
    }

    pub fn apply(&mut self, args: MergeMasksArgs<'_>) -> EidosResult<()> {
        let output = args.dst.as_frame().descriptor();
        // The inputs are validated to share the destination's layout; report
        // the first one's format when there is one.
        let input = args
            .masks
            .first()
            .map_or_else(|| output.clone(), |mask| mask.as_frame().descriptor());
        measure_color(&mut self.metrics, &input, output.fourcc, None, || {
            validate_mask_dst(args.dst)?;
            validate_writable(args.dst.as_frame_mut())?;
            for mask in args.masks {
                validate_mask_dst(mask)?;
                validate_same_dimensions(mask.as_frame(), args.dst.as_frame())?;
            }
            let dst_width = args.dst.as_frame().plane_shape(0)?.width;
            let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
            let mask_rows: Vec<_> = args
                .masks
                .iter()
                .map(|mask| mask.as_frame().visible_rows(0))
                .collect::<Result<_, _>>()?;
            let mut result = Ok(());
            dst_rows.for_each_row_mut(|y, mut dst_row| {
                if result.is_err() {
                    return;
                }
                let dst = &mut dst_row.data()[..dst_width];
                let source = |index: usize| {
                    mask_rows[index]
                        .row(y)
                        .map(|row| &row.data()[..dst_width])
                        .ok_or(EidosError::InvalidFrameDescriptor {
                            reason: "merge-mask row is outside mask data",
                        })
                };
                // One vectorizable pass writes the first pair; any further masks
                // are ORed in place.
                let merged = (|| -> EidosResult<()> {
                    match mask_rows.len() {
                        0 => dst.fill(0),
                        1 => dst.copy_from_slice(source(0)?),
                        count => {
                            let (first, second) = (source(0)?, source(1)?);
                            for ((value, &a), &b) in dst.iter_mut().zip(first).zip(second) {
                                *value = a | b;
                            }
                            for index in 2..count {
                                for (value, &mask) in dst.iter_mut().zip(source(index)?) {
                                    *value |= mask;
                                }
                            }
                        }
                    }
                    Ok(())
                })();
                if let Err(err) = merged {
                    result = Err(err);
                }
            });
            result?;
            // Plain scalar loops, left to the compiler to vectorize.
            let pixels = frame_pixels(&output);
            Ok(
                CvRun::new(CvPathKind::Native, CvBackendKind::ScalarSpecialized)
                    .with_pixels(pixels, pixels)
                    .with_io_bytes(pixels.saturating_mul(mask_rows.len() as u64), pixels),
            )
        })
    }
}

impl Default for MergeMasks {
    fn default() -> Self {
        Self::new()
    }
}

eidos_core::impl_cv_instrumented_op!(
    MergeMasks,
    CvOperationId::ColorMergeMasks,
    paths = &MERGE_MASKS_PATHS
);
