use super::*;
use crate::adjustments::in_place_luma_paths;
use crate::edges::baseline::{non_max_suppression_rows, non_max_suppression_rows_vector};
use eidos_core::CvRun;

impl NonMaxSuppression {
    pub fn new(config: NonMaxSuppressionConfig) -> Self {
        Self {
            config,
            metrics: CvMetricsState::new(CvOperationId::FilterNonMaxSuppression),
        }
    }

    pub fn config(&self) -> NonMaxSuppressionConfig {
        self.config
    }

    pub fn apply(&mut self, args: EdgeToEdgeArgs<'_>) -> EidosResult<()> {
        let descriptor = args.magnitude.as_frame().descriptor();
        let config = self.config;
        self.metrics.measure(
            descriptor.fourcc,
            args.dst.as_frame().descriptor().fourcc,
            CvDimensions::from(&descriptor),
            || {
                validate_edge_dst(args.magnitude)?;
                validate_luma_dst(args.orientation)?;
                validate_edge_dst(args.dst)?;
                validate_same_dimensions(args.magnitude.as_frame(), args.orientation.as_frame())?;
                validate_same_dimensions(args.magnitude.as_frame(), args.dst.as_frame())?;
                validate_no_alias_if_required(args.magnitude.as_frame(), args.dst.as_frame())?;
                validate_no_alias_if_required(args.orientation.as_frame(), args.dst.as_frame())?;
                validate_writable(args.dst.as_frame_mut())?;
                let (backend, execution) =
                    if cfg!(any(feature = "simd", feature = "x86", feature = "neon")) {
                        let (report, backend) = non_max_suppression_rows_vector(
                            args.magnitude,
                            args.orientation,
                            args.dst,
                            config.threshold,
                        )?;
                        (backend, Some(report))
                    } else {
                        (
                            non_max_suppression_rows(
                                args.magnitude,
                                args.orientation,
                                args.dst,
                                config,
                            )?,
                            None,
                        )
                    };
                let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
                // Magnitude and orientation planes are both read once.
                let executor = execution.map_or(
                    row_execution::ExecutionSummary::serial(),
                    row_execution::ExecutionSummary::from_rows,
                );
                let run = executor
                    .on(CvRun::new(CvPathKind::Native, backend))
                    .with_pixels(pixels, pixels)
                    .with_io_bytes(pixels * 2, pixels);
                Ok(((), run))
            },
        )
    }
}

eidos_core::impl_cv_instrumented_op!(
    NonMaxSuppression,
    CvOperationId::FilterNonMaxSuppression,
    paths = &NON_MAX_SUPPRESSION_PATHS
);

const NON_MAX_SUPPRESSION_PATHS: [CvPathDeclaration; 2] =
    in_place_luma_paths(CvOperationId::FilterNonMaxSuppression, 4, false);
