use super::*;
use eidos_core::FrameLeaseCompat as _;

const COLOR_ADJUST_PATHS: [CvPathDeclaration; 6] = packed_native_paths(CvOperationId::ColorAdjust);

impl ColorAdjust {
    pub fn new(config: ColorAdjustConfig) -> Self {
        Self {
            config,
            metrics: eidos_core::CvMetricsState::new(CvOperationId::ColorAdjust),
        }
    }

    pub fn config(&self) -> ColorAdjustConfig {
        self.config
    }

    pub fn apply(&mut self, args: ColorAdjustArgs<'_>) -> EidosResult<()> {
        let descriptor = args.frame.descriptor();
        let dimensions = CvDimensions::from(&descriptor);
        let timer = self
            .metrics
            .begin(descriptor.fourcc, descriptor.fourcc, dimensions, None);
        let writable = validate_writable(args.frame)?;
        let channels = match writable.format_class() {
            FrameFormatClass::PackedColor(channels) => channels,
            _ => {
                return Err(EidosError::UnsupportedFormat {
                    fourcc: descriptor.fourcc,
                });
            }
        };
        let width = descriptor.width as usize;
        let bytes_per_pixel = channels.bytes_per_pixel();
        let plan = PackedAdjustmentPlan::new(self.config, channels, width);
        self.metrics.select_path(CvPathKind::Native);
        let (result, backend) =
            eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
                eidos_frame::row_execution::for_each_visible_row_mut(
                    writable.frame(),
                    0,
                    |_, row| {
                        eidos_frame::backend_tally::note(plan.apply_row(row), width);
                        Ok(())
                    },
                )
            });
        self.metrics.select_backend(backend);
        let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
        finish_color_row_operation(
            &mut self.metrics,
            timer,
            result,
            pixels,
            bytes_per_pixel,
            bytes_per_pixel,
        )
    }
}

eidos_core::impl_cv_instrumented_op!(
    ColorAdjust,
    CvOperationId::ColorAdjust,
    paths = &COLOR_ADJUST_PATHS
);
