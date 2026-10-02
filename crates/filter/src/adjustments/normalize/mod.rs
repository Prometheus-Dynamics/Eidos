use super::*;
use crate::adjustments::STRETCH_ON_VECTOR_LAYER;
use crate::adjustments::baseline::{
    build_stretch_table, derive_exact_u8_stretch_affine, derive_exact_u8_stretch_reciprocal,
    min_max_luma,
};

impl MinMaxNormalize {
    pub fn new() -> Self {
        Self {
            metrics: CvMetricsState::new(CvOperationId::FilterMinMaxNormalize),
        }
    }

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<(u8, u8)> {
        let descriptor = args.frame.as_frame().descriptor();
        self.metrics.measure(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            || {
                validate_luma_dst(args.frame)?;
                validate_writable(args.frame.as_frame_mut())?;
                // The min/max scan is auxiliary; the stretch pass writes the
                // output, so it sets the backend.
                let (min_value, max_value) = min_max_luma(args.frame)?;
                let pixels = luma_frame_bytes(descriptor.width, descriptor.height);
                let run = CvRun::new(CvPathKind::Native, CvBackendKind::ScalarSpecialized);
                if min_value == max_value || (min_value == 0 && max_value == u8::MAX) {
                    let run = run.with_pixels(pixels, 0).with_io_bytes(pixels, 0);
                    return Ok(((min_value, max_value), run));
                }
                let range = max_value - min_value;
                // Without the vector stretch the 256-entry LUT is the faster
                // scalar route.
                let affine = STRETCH_ON_VECTOR_LAYER
                    .then(|| derive_exact_u8_stretch_affine(range))
                    .flatten();
                // Ranges without an exact shift-8 affine take the exact
                // reciprocal form, which ran about 2x faster than the table
                // lookup on AVX2 (640x480, Ryzen 9 5900X).
                let reciprocal = (STRETCH_ON_VECTOR_LAYER && affine.is_none())
                    .then(|| derive_exact_u8_stretch_reciprocal(range))
                    .flatten();
                let (execution, backend) = if let Some(affine) = affine {
                    apply_luma_exact_stretch_affine_in_place(args.frame, min_value, range, affine)?
                } else if let Some(reciprocal) = reciprocal {
                    apply_luma_exact_stretch_reciprocal_in_place(
                        args.frame, min_value, range, reciprocal,
                    )?
                } else {
                    let mut table = [0u8; 256];
                    build_stretch_table(min_value, max_value, &mut table);
                    apply_luma_lut_in_place(args.frame, &table)?
                };
                let run = CvRun::new(CvPathKind::Native, backend)
                    .with_pixels(pixels, pixels)
                    .with_io_bytes(pixels * 2, pixels);
                Ok((
                    (min_value, max_value),
                    ExecutionSummary::from(execution).on(run),
                ))
            },
        )
    }
}

impl Default for MinMaxNormalize {
    fn default() -> Self {
        Self::new()
    }
}

eidos_core::impl_cv_instrumented_op!(
    MinMaxNormalize,
    CvOperationId::FilterMinMaxNormalize,
    paths = &MIN_MAX_NORMALIZE_PATHS
);

const MIN_MAX_NORMALIZE_PATHS: [CvPathDeclaration; 2] =
    in_place_luma_paths(CvOperationId::FilterMinMaxNormalize, 2, false);
