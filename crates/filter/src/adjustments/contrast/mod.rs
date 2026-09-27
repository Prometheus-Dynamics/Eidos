use super::*;
use crate::adjustments::baseline::{build_stretch_table, derive_exact_u8_stretch_affine};

impl ContrastStretch {
    pub fn new(config: ContrastStretchConfig) -> Self {
        let mut table = [0u8; 256];
        build_stretch_table(config.low, config.high, &mut table);
        let exact_affine = config
            .high
            .checked_sub(config.low)
            .and_then(derive_exact_u8_stretch_affine);
        Self {
            config,
            table,
            exact_affine,
            metrics: CvMetricsState::new(CvOperationId::FilterContrastStretch),
        }
    }

    pub fn config(&self) -> ContrastStretchConfig {
        self.config
    }

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<()> {
        let descriptor = args.frame.as_frame().descriptor();
        let (config, table, exact_affine) = (self.config, &self.table, self.exact_affine);
        self.metrics.measure(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            || {
                validate_luma_dst(args.frame)?;
                validate_writable(args.frame.as_frame_mut())?;
                if config.low >= config.high {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "contrast stretch low must be less than high",
                    });
                }
                if config.low == 0 && config.high == u8::MAX {
                    return Ok((
                        (),
                        CvRun::new(CvPathKind::Native, CvBackendKind::ScalarSpecialized),
                    ));
                }
                let (execution, backend) = if let Some(affine) = exact_affine {
                    let range = config.high - config.low;
                    apply_luma_exact_stretch_affine_in_place(args.frame, config.low, range, affine)?
                } else {
                    (
                        apply_luma_lut_in_place(args.frame, table)?,
                        CvBackendKind::ScalarSpecialized,
                    )
                };
                let run = CvRun::new(CvPathKind::Native, backend);
                let pixels = luma_frame_bytes(descriptor.width, descriptor.height);
                let run = run
                    .with_pixels(pixels, pixels)
                    .with_io_bytes(pixels, pixels);
                Ok(((), ExecutionSummary::from(execution).on(run)))
            },
        )
    }
}

eidos_core::impl_cv_instrumented_op!(
    ContrastStretch,
    CvOperationId::FilterContrastStretch,
    paths = &CONTRAST_STRETCH_PATHS
);

const CONTRAST_STRETCH_PATHS: [CvPathDeclaration; 2] =
    in_place_luma_paths(CvOperationId::FilterContrastStretch, 1, false);
