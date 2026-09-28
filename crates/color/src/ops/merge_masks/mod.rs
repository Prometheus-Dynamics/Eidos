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
            // Up to `INLINE_MASKS` sources keep their row views on the stack.
            let (mut inline_rows, heap_rows);
            let mask_rows: &[eidos_core::VisibleRows<'_>] = match args.masks.first() {
                None => &[],
                Some(first) if args.masks.len() <= INLINE_MASKS => {
                    inline_rows = [first.as_frame().visible_rows(0)?; INLINE_MASKS];
                    for (rows, mask) in inline_rows.iter_mut().zip(args.masks) {
                        *rows = mask.as_frame().visible_rows(0)?;
                    }
                    &inline_rows[..args.masks.len()]
                }
                Some(_) => {
                    heap_rows = args
                        .masks
                        .iter()
                        .map(|mask| mask.as_frame().visible_rows(0))
                        .collect::<Result<Vec<_>, _>>()?;
                    &heap_rows
                }
            };
            // The portable arrays lose to the auto-vectorized scalar loops;
            // every other backend runs the vector rows.
            let vector = crate::rows::lane_backend() != CvBackendKind::ScalarSpecialized;
            // The merge stays serial in a frame loop of its own: at 1080p the
            // two-mask OR measured 2x slower on 24 Rayon workers and
            // 1.04-1.10x slower on the CM5.
            let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
            let (result, backend) =
                eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
                    let mut result = Ok(());
                    dst_rows.for_each_row_mut(|y, mut dst_row| {
                        if result.is_err() {
                            return;
                        }
                        let dst = &mut dst_row.data()[..dst_width];
                        match merge_mask_row(mask_rows, y, vector, dst) {
                            Ok(backend) => eidos_frame::backend_tally::note(backend, dst_width),
                            Err(err) => result = Err(err),
                        }
                    });
                    result
                });
            result?;
            let pixels = frame_pixels(&output);
            Ok(CvRun::new(CvPathKind::Native, backend)
                .with_pixels(pixels, pixels)
                .with_io_bytes(pixels.saturating_mul(mask_rows.len() as u64), pixels))
        })
    }
}

/// Source masks whose row views stay on the stack.
const INLINE_MASKS: usize = 8;

/// ORs row `y` of every source into `dst` and returns the backend that
/// wrote it. One pass writes the first pair; any further masks are ORed in
/// place.
fn merge_mask_row(
    mask_rows: &[eidos_core::VisibleRows<'_>],
    y: usize,
    vector: bool,
    dst: &mut [u8],
) -> EidosResult<CvBackendKind> {
    let width = dst.len();
    let source = |index: usize| {
        mask_rows[index]
            .row(y)
            .map(|row| &row.data()[..width])
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "merge-mask row is outside mask data",
            })
    };
    match mask_rows.len() {
        0 => dst.fill(0),
        1 => dst.copy_from_slice(source(0)?),
        count if vector => {
            let backend = crate::rows::or_masks_row(source(0)?, source(1)?, dst);
            for index in 2..count {
                crate::rows::or_mask_into_row(source(index)?, dst);
            }
            return Ok(backend);
        }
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
    Ok(CvBackendKind::ScalarSpecialized)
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
