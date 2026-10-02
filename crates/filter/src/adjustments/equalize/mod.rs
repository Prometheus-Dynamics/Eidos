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
            CvDimensions::from(&descriptor),
            None,
        );
        let result = (|| {
            validate_luma_dst(args.frame)?;
            validate_writable(args.frame.as_frame_mut())?;
            let (histograms, histogram_execution) = row_execution::fold_visible_rows(
                args.frame.as_frame(),
                0,
                || [[0u32; 256]; HISTOGRAM_LANES],
                |histograms, _, row| {
                    count_row(histograms, row);
                    Ok(())
                },
                |left, right| {
                    for (left, right) in left.iter_mut().zip(&right) {
                        merge_histogram(left, right);
                    }
                    Ok(())
                },
            )?;
            let [mut histogram, rest @ ..] = histograms;
            for other in &rest {
                merge_histogram(&mut histogram, other);
            }
            self.histogram = histogram;
            build_equalize_table(&self.histogram, &mut self.table);
            let (lut_execution, backend) = apply_luma_lut_in_place(args.frame, &self.table)?;
            Ok((histogram_execution, lut_execution, backend))
        })();
        if let Ok((histogram_execution, lut_execution, backend)) = &result {
            self.metrics.select_path(CvPathKind::Native);
            self.metrics.select_backend(*backend);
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

/// Independent histograms counted in turn, so runs of equal bytes do not
/// serialize on one bin's store and reload: equalization measured 1.22x
/// faster than with one histogram (Myra 1080p luma, x86-64).
const HISTOGRAM_LANES: usize = 4;

/// Counts `row` into the histograms, byte `i` into histogram `i % 4`.
fn count_row(histograms: &mut [[u32; 256]; HISTOGRAM_LANES], row: &[u8]) {
    let mut chunks = row.chunks_exact(HISTOGRAM_LANES);
    for chunk in &mut chunks {
        for (histogram, &value) in histograms.iter_mut().zip(chunk) {
            histogram[usize::from(value)] = histogram[usize::from(value)].saturating_add(1);
        }
    }
    for (histogram, &value) in histograms.iter_mut().zip(chunks.remainder()) {
        histogram[usize::from(value)] = histogram[usize::from(value)].saturating_add(1);
    }
}

fn merge_histogram(into: &mut [u32; 256], from: &[u32; 256]) {
    for (into, &from) in into.iter_mut().zip(from) {
        *into = into.saturating_add(from);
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
