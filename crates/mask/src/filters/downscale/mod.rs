use super::*;
use crate::filters::downscale_kernel::downscale_mask_rows;
use crate::telemetry::{mask_run, pixel_count};

impl MaskDownscale {
    pub fn new(config: MaskDownscaleConfig) -> Self {
        Self {
            config,
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskDownscale),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        MASK_DOWNSCALE_PATHS
    }

    pub fn config(&self) -> MaskDownscaleConfig {
        self.config
    }

    pub fn apply(&mut self, args: MaskDownscaleArgs<'_>) -> EidosResult<()> {
        let descriptor = args.src.as_frame().descriptor();
        let dst_descriptor = args.dst.as_frame().descriptor();
        let factor = self.config.factor.max(1) as usize;
        self.metrics.measure_noted(
            descriptor.fourcc,
            dst_descriptor.fourcc,
            CvDimensions::from(&descriptor),
            || {
                validate_mask_dst(args.src)?;
                validate_mask_dst(args.dst)?;
                validate_no_alias_if_required(args.src.as_frame(), args.dst.as_frame())?;
                validate_writable(args.dst.as_frame_mut())?;
                let src_rows = args.src.as_frame().visible_rows(0)?;
                let dst_shape = args.dst.as_frame().plane_shape(0)?;
                let expected_w = (src_rows.row_bytes() / factor).max(1);
                let expected_h = (src_rows.len() / factor).max(1);
                if dst_shape.row_bytes != expected_w || dst_shape.height != expected_h {
                    return Err(EidosError::IncompatibleFrames {
                        reason: "downscale destination dimensions do not match source/factor",
                    });
                }
                let (report, backend) =
                    eidos_frame::backend_tally::tally(CvBackendKind::Scalar, || {
                        downscale_mask_rows(src_rows, args.dst.as_frame_mut(), factor)
                    });
                let run = eidos_frame::row_execution::ExecutionSummary::from(report?).on(mask_run(
                    backend,
                    pixel_count(descriptor.width, descriptor.height),
                    pixel_count(dst_descriptor.width, dst_descriptor.height),
                ));
                Ok(((), run))
            },
        )
    }
}

eidos_core::impl_cv_instrumented_op!(MaskDownscale, CvOperationId::MaskDownscale);

const MASK_DOWNSCALE_PATHS: &[CvPathDeclaration] =
    &CvPathDeclaration::native_for(CvOperationId::MaskDownscale, crate::MASK_FORMATS, 4, 1);
