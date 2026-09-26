use super::*;
use crate::difference::baseline::validate_heatmap_r8;

const HEAT_MAP_FADE_PATHS: &[CvPathDeclaration] = &[
    CvPathDeclaration::new(
        CvOperationId::MotionHeatMapFade,
        CvPathKind::Native,
        FourCc::R8,
        FourCc::R8,
        1,
        1,
    ),
    CvPathDeclaration::new(
        CvOperationId::MotionHeatMapFade,
        CvPathKind::Native,
        FourCc::GREY,
        FourCc::GREY,
        1,
        1,
    ),
];

impl HeatMapFade {
    pub fn new(config: HeatMapFadeConfig) -> Self {
        Self {
            config,
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MotionHeatMapFade),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        HEAT_MAP_FADE_PATHS
    }

    pub fn apply(&mut self, args: HeatMapFadeArgs<'_>) -> EidosResult<()> {
        let descriptor = args.heatmap.as_frame().descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions {
                width: descriptor.width,
                height: descriptor.height,
            },
            None,
        );
        validate_heatmap_r8(args.heatmap)?;
        validate_writable(args.heatmap.as_frame_mut())?;
        self.metrics.select_path(CvPathKind::Native);
        self.metrics.select_backend(if self.config.decay == 0 {
            CvBackendKind::ScalarSpecialized
        } else {
            pointwise_u8_backend(descriptor.width as usize)
        });

        let width = descriptor.width as usize;
        let decay = self.config.decay;
        let result = eidos_frame::row_execution::for_each_visible_row_mut(
            args.heatmap.as_frame_mut(),
            0,
            |_, row| {
                eidos_frame::saturating_sub_constant_u8_row(width, row, decay);
                Ok(())
            },
        );
        if let Ok(execution) = &result {
            record_row_execution(&mut self.metrics, *execution);
            let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
            self.metrics.record_pixels(pixels, pixels);
            self.metrics.record_io_bytes(pixels, pixels);
        }
        self.metrics.finish(timer);
        result.map(|_| ())
    }
}

eidos_core::impl_cv_instrumented_op!(HeatMapFade, CvOperationId::MotionHeatMapFade);
