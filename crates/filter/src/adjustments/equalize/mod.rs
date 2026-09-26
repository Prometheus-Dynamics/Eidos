use super::*;
use crate::adjustments::baseline::build_equalize_table;

impl EqualizeHistogram {
    pub fn new() -> Self {
        Self {
            histogram: [0; 256],
            table: [0; 256],
            metrics: CvMetricsState::new(CvOperationId::FilterEqualizeHistogram),
        }
    }

    pub fn histogram(&self) -> &[u32; 256] {
        &self.histogram
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        std::mem::size_of_val(&self.histogram) + std::mem::size_of_val(&self.table)
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.scratch_capacity_bytes()
    }

    pub fn apply(&mut self, args: LumaInPlaceArgs<'_>) -> EidosResult<()> {
        let descriptor = args.frame.as_frame().descriptor();
        let timer = self.metrics.begin(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions {
                width: descriptor.width,
                height: descriptor.height,
            },
            None,
        );
        let result = (|| {
            validate_luma_dst(args.frame)?;
            validate_writable(args.frame.as_frame_mut())?;
            let (histogram, histogram_execution) = row_execution::fold_visible_rows(
                args.frame.as_frame(),
                0,
                || [0u32; 256],
                |histogram, _, row| {
                    for &value in row {
                        histogram[value as usize] = histogram[value as usize].saturating_add(1);
                    }
                    Ok(())
                },
                |left, right| {
                    for (left_bin, right_bin) in left.iter_mut().zip(right) {
                        *left_bin = left_bin.saturating_add(right_bin);
                    }
                    Ok(())
                },
            )?;
            self.histogram = histogram;
            build_equalize_table(&self.histogram, &mut self.table);
            let lut_execution = apply_luma_lut_in_place(args.frame, &self.table)?;
            Ok((histogram_execution, lut_execution))
        })();
        if let Ok((histogram_execution, lut_execution)) = &result {
            self.metrics.select_path(CvPathKind::Native);
            self.metrics
                .select_backend(CvBackendKind::ScalarSpecialized);
            let used_rayon = histogram_execution.used_rayon() || lut_execution.used_rayon();
            self.metrics.select_parallelism(
                if used_rayon {
                    CvParallelismKind::Rayon
                } else {
                    CvParallelismKind::Serial
                },
                histogram_execution
                    .worker_threads()
                    .max(lut_execution.worker_threads()),
            );
            let pixels = luma_frame_bytes(descriptor.width, descriptor.height);
            self.metrics.record_pixels(pixels.saturating_mul(2), pixels);
            self.metrics
                .record_io_bytes(pixels.saturating_mul(2), pixels);
            self.metrics.record_scratch_high_water(
                std::mem::size_of::<[u32; 256]>()
                    .saturating_mul(histogram_execution.worker_threads()),
            );
            self.metrics
                .record_retained_buffer_high_water(self.retained_capacity_bytes());
        }
        self.metrics.finish(timer);
        result.map(|_| ())
    }
}

impl Default for EqualizeHistogram {
    fn default() -> Self {
        Self::new()
    }
}

const EQUALIZE_HISTOGRAM_PATHS: [CvPathDeclaration; 2] =
    in_place_luma_paths(CvOperationId::FilterEqualizeHistogram, 2, true);

eidos_core::impl_cv_instrumented_op!(
    EqualizeHistogram,
    CvOperationId::FilterEqualizeHistogram,
    paths = &EQUALIZE_HISTOGRAM_PATHS
);
