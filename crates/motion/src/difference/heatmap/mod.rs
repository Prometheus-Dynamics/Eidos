use super::*;
use crate::difference::baseline::validate_heatmap_r8;
use eidos_core::FrameLeaseCompat as _;

/// Below this many bytes of pixel work a row loop stays on the calling thread.
const ROW_PARALLEL_MIN_BYTES: usize = 1_966_080;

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
            CvDimensions::from(&descriptor),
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
        let height = descriptor.height as usize;
        let frame = args.heatmap.as_frame_mut();
        // Tight planes fade as whole-row bands, sparing the per-row setup.
        // The in-place fade is the lightest row there is: Rayon's per-call
        // cost loses to it through 720p (0.4x serial at 640x480, 0.8x at
        // 720p) and wins from 1080p (1.1x).
        let result = match frame.try_as_contiguous_visible_plane_mut(0)? {
            Some(mut plane) => eidos_frame::row_execution::for_each_tight_band_mut(
                plane.data(),
                height,
                width,
                eidos_frame::row_execution::auto_policy_with_min_bytes(
                    width * height,
                    ROW_PARALLEL_MIN_BYTES,
                ),
                eidos_frame::row_execution::RowExecutionWorkHint::Balanced,
                |_, band| {
                    eidos_frame::saturating_sub_constant_u8_row(band.len(), band, decay);
                    Ok(())
                },
            ),
            None => eidos_frame::row_execution::for_each_visible_row_mut(frame, 0, |_, row| {
                eidos_frame::saturating_sub_constant_u8_row(width, row, decay);
                Ok(())
            })
            .map(eidos_frame::row_execution::ExecutionSummary::from),
        };
        if let Ok(execution) = &result {
            execution.record_into(&mut self.metrics);
            let pixels = u64::from(descriptor.width) * u64::from(descriptor.height);
            // `eidos_frame`'s rows do not note; the selected backend wrote
            // every pixel.
            eidos_frame::backend_tally::note(
                self.metrics.metrics().selected_backend,
                pixels as usize,
            );
            self.metrics.record_pixels(pixels, pixels);
            self.metrics.record_io_bytes(pixels, pixels);
        }
        self.metrics.finish(timer);
        result.map(|_| ())
    }
}

eidos_core::impl_cv_instrumented_op!(HeatMapFade, CvOperationId::MotionHeatMapFade);
