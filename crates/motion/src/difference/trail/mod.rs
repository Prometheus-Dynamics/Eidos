use super::*;
use crate::difference::baseline::validate_heatmap_r8;
use eidos_core::FrameLeaseCompat as _;

const MOTION_TRAIL_PATHS: &[CvPathDeclaration] = &[
    motion_trail_path(FourCc::R8, FourCc::R8),
    motion_trail_path(FourCc::R8, FourCc::GREY),
    motion_trail_path(FourCc::GREY, FourCc::R8),
    motion_trail_path(FourCc::GREY, FourCc::GREY),
];

const fn motion_trail_path(input: FourCc, output: FourCc) -> CvPathDeclaration {
    CvPathDeclaration::new(
        CvOperationId::MotionTrail,
        CvPathKind::Native,
        input,
        output,
        2,
        1,
    )
}

impl MotionTrail {
    pub fn new(config: MotionTrailConfig) -> Self {
        Self {
            config,
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MotionTrail),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        MOTION_TRAIL_PATHS
    }

    pub fn apply(&mut self, args: MotionTrailArgs<'_>) -> EidosResult<()> {
        let mask_descriptor = args.mask.as_frame().descriptor();
        let heat_descriptor = args.heatmap.as_frame().descriptor();
        let timer = self.metrics.begin(
            mask_descriptor.fourcc,
            heat_descriptor.fourcc,
            CvDimensions::from(&mask_descriptor),
            None,
        );
        validate_same_dimensions(args.mask.as_frame(), args.heatmap.as_frame())?;
        validate_motion_dst(args.mask)?;
        validate_heatmap_r8(args.heatmap)?;
        validate_writable(args.heatmap.as_frame_mut())?;
        self.metrics.select_path(CvPathKind::Native);
        self.metrics
            .select_backend(pointwise_u8_backend(mask_descriptor.width as usize));

        let mask_rows = args.mask.as_frame().visible_rows(0)?;
        let width = mask_rows.row_bytes();
        let active_increment = self.config.active_increment;
        let inactive_decay = self.config.inactive_decay;
        let height = mask_rows.len();
        let tight_mask = args.mask.as_frame().try_as_contiguous_visible_plane(0)?;
        let heatmap = args.heatmap.as_frame_mut();
        // Tight planes run as whole-row bands, sparing the per-row setup.
        // Rayon's per-call cost outweighs the light rows at 640x480 (0.7x
        // serial); from 720p it is 1.2-1.8x faster.
        let result = if let Some(mask_plane) = tight_mask
            && let Some(mut heat_plane) = heatmap.try_as_contiguous_visible_plane_mut(0)?
        {
            eidos_frame::row_execution::for_each_tight_band_mut(
                heat_plane.data(),
                height,
                width,
                eidos_frame::row_execution::auto_policy_with_min_bytes(width * height, 512 * 1024),
                eidos_frame::row_execution::RowExecutionWorkHint::Balanced,
                |band, heat| {
                    eidos_frame::masked_saturating_add_else_sub_u8_row(
                        heat.len(),
                        &mask_plane[band.start * width..band.end * width],
                        heat,
                        active_increment,
                        inactive_decay,
                    );
                    Ok(())
                },
            )
        } else {
            eidos_frame::row_execution::for_each_visible_row_mut(heatmap, 0, |y, heat_row| {
                let mask_row = mask_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "motion trail mask row is outside data",
                })?;
                eidos_frame::masked_saturating_add_else_sub_u8_row(
                    width,
                    mask_row.data(),
                    heat_row,
                    active_increment,
                    inactive_decay,
                );
                Ok(())
            })
            .map(eidos_frame::row_execution::ExecutionSummary::from)
        };
        if let Ok(execution) = &result {
            execution.record_into(&mut self.metrics);
            let pixels = u64::from(mask_descriptor.width) * u64::from(mask_descriptor.height);
            // `eidos_frame`'s rows do not note; the selected backend wrote
            // every pixel.
            eidos_frame::backend_tally::note(
                self.metrics.metrics().selected_backend,
                pixels as usize,
            );
            self.metrics.record_pixels(pixels.saturating_mul(2), pixels);
            self.metrics
                .record_io_bytes(pixels.saturating_mul(2), pixels);
        }
        self.metrics.finish(timer);
        result.map(|_| ())
    }
}

eidos_core::impl_cv_instrumented_op!(MotionTrail, CvOperationId::MotionTrail);
