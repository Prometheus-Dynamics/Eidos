use super::*;
use crate::telemetry::{luma_to_mask_paths, luma_to_mask_run};
use crate::threshold::baseline::{
    GlobalThresholdLumaLocation, accumulate_luma_bytes_direct, build_global_threshold_histogram,
    histogram_threshold_parallel, otsu_level, threshold_luma_rows,
    threshold_materialized_luma_rows, triangle_level,
};
use crate::threshold::output::allocate_mask_from_spec;
use eidos_frame::row_execution::ExecutionSummary;

/// Builds the histogram, picks the level and thresholds the frame, recording
/// the backend of the threshold pass.
#[inline]
fn apply_histogram_threshold(
    metrics: &mut eidos_core::CvMetricsState,
    histogram: &mut [u32; 256],
    args: OtsuThresholdArgs<'_>,
    level_for_histogram: fn(&[u32; 256]) -> u8,
    incompatible_shape_reason: &'static str,
) -> EidosResult<u8> {
    let descriptor = args.src.descriptor();
    metrics.measure_noted(
        descriptor.fourcc,
        args.dst.as_frame().descriptor().fourcc,
        CvDimensions::from(&descriptor),
        || {
            let (level, backend, executor) = histogram_threshold_rows(
                histogram,
                args,
                level_for_histogram,
                incompatible_shape_reason,
            )?;
            let run = executor.on(luma_to_mask_run(
                descriptor.fourcc,
                descriptor.width,
                descriptor.height,
                backend,
            ));
            Ok((level, run))
        },
    )
}

fn histogram_threshold_rows(
    histogram: &mut [u32; 256],
    args: OtsuThresholdArgs<'_>,
    level_for_histogram: fn(&[u32; 256]) -> u8,
    incompatible_shape_reason: &'static str,
) -> EidosResult<(u8, CvBackendKind, ExecutionSummary)> {
    let source = luma_source_ref(args.src, LumaPolicy::PreferNative)?;
    validate_same_dimensions_ref(args.src, args.dst.as_frame())?;
    validate_mask_dst(args.dst)?;
    validate_no_alias_if_required_ref(args.src, args.dst.as_frame())?;
    validate_writable(args.dst.as_frame_mut())?;

    let source_rows = source.rows()?;
    let dst_shape = args.dst.as_frame().plane_shape(0)?;
    if source_rows.len() != dst_shape.height || source_rows.width() != dst_shape.row_bytes {
        return Err(EidosError::IncompatibleFrames {
            reason: incompatible_shape_reason,
        });
    }
    let (parallel, backend) = eidos_frame::backend_tally::tally(CvBackendKind::Scalar, || {
        histogram_threshold_parallel(
            args.src,
            &source_rows,
            args.dst.as_frame_mut(),
            histogram,
            level_for_histogram,
        )
    });
    if let Some((level, executor)) = parallel? {
        return Ok((level, backend, executor));
    }
    let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
    let luma_location = build_global_threshold_histogram(&source_rows, &mut dst_rows, histogram)?;
    let level = level_for_histogram(histogram);
    let backend = match luma_location {
        GlobalThresholdLumaLocation::Source => {
            threshold_luma_rows(level, source_rows, &mut dst_rows)?
        }
        GlobalThresholdLumaLocation::Destination => {
            // Packed and YUYV luma was materialized into the destination by
            // the histogram pass; the compare runs in place on it.
            threshold_materialized_luma_rows(level, &mut dst_rows)
        }
    };
    Ok((level, backend, ExecutionSummary::serial()))
}

pub struct OtsuThreshold {
    histogram: [u32; 256],
    metrics: eidos_core::CvMetricsState,
}

impl OtsuThreshold {
    pub fn new() -> Self {
        Self {
            histogram: [0; 256],
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskOtsuThreshold),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        OTSU_THRESHOLD_PATHS
    }

    pub fn histogram(&self) -> &[u32; 256] {
        &self.histogram
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        core::mem::size_of_val(&self.histogram)
    }

    pub fn apply(&mut self, args: OtsuThresholdArgs<'_>) -> EidosResult<u8> {
        apply_histogram_threshold(
            &mut self.metrics,
            &mut self.histogram,
            args,
            otsu_level,
            "Otsu source luma shape and destination mask shape differ",
        )
    }

    pub fn apply_to_new(
        &mut self,
        src: &FrameLease,
        timestamp: u64,
    ) -> EidosResult<(MaskFrame, u8)> {
        let mut dst = allocate_mask_from_spec(
            src.into(),
            MaskSpec {
                timestamp,
                ..MaskSpec::default()
            },
        )?;
        let level = self.apply(OtsuThresholdArgs {
            src: src.into(),
            dst: &mut dst,
        })?;
        Ok((dst, level))
    }

    /// Zeroes `histogram` and accumulates luma counts for `y_range` of a shared
    /// read-only [`eidos_frame::BorrowedLuma`].
    ///
    /// Zero-allocation and safe to run concurrently across disjoint bands on
    /// any number of cores: accumulate partial histograms, combine with
    /// [`Self::merge_histograms`] or [`Self::add_histogram`], compute the level
    /// with [`Self::level_from_histogram`], and threshold all bands in parallel
    /// with [`Self::threshold_luma_band`].
    pub fn accumulate_luma_histogram(
        src: &eidos_frame::BorrowedLuma<'_>,
        y_range: core::ops::Range<usize>,
        histogram: &mut [u32; 256],
    ) -> EidosResult<()> {
        if y_range.start > y_range.end || y_range.end > src.height() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "Otsu histogram band y_range is outside source height",
            });
        }
        histogram.fill(0);
        for y in y_range {
            accumulate_luma_bytes_direct(src.line(y), histogram);
        }
        Ok(())
    }

    /// Sums two partial 256-bin histograms into `out` (saturating at `u32::MAX`).
    pub fn merge_histograms(a: &[u32; 256], b: &[u32; 256], out: &mut [u32; 256]) {
        for i in 0..256 {
            out[i] = a[i].saturating_add(b[i]);
        }
    }

    /// Adds `partial` bin counts into `acc` in place (saturating at `u32::MAX`).
    pub fn add_histogram(acc: &mut [u32; 256], partial: &[u32; 256]) {
        for i in 0..256 {
            acc[i] = acc[i].saturating_add(partial[i]);
        }
    }

    /// Computes the Otsu threshold level from a 256-bin luma histogram using
    /// the integer fast path for frames up to 524,288 pixels.
    pub fn level_from_histogram(histogram: &[u32; 256]) -> u8 {
        otsu_level(histogram)
    }

    /// Thresholds `y_range` of `src` at `level` into `dst` (`dst_stride >= src.width()`,
    /// `dst.len() >= y_range.len() * dst_stride`), writing `255` where `px >= level`
    /// and `0` otherwise. Zero-allocation and safe to run on disjoint bands in parallel.
    pub fn threshold_luma_band(
        src: &eidos_frame::BorrowedLuma<'_>,
        y_range: core::ops::Range<usize>,
        level: u8,
        dst: &mut [u8],
        dst_stride: usize,
    ) -> EidosResult<()> {
        let width = src.width();
        if y_range.start > y_range.end || y_range.end > src.height() {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "Otsu threshold band y_range is outside source height",
            });
        }
        let rows = y_range.end - y_range.start;
        if rows == 0 {
            return Ok(());
        }
        if dst_stride < width {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "Otsu threshold band destination stride is smaller than source width",
            });
        }
        let required = rows
            .checked_mul(dst_stride)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "Otsu threshold band destination byte count overflows",
            })?;
        if dst.len() < required {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "Otsu threshold band destination buffer is smaller than requested rows",
            });
        }
        for (local_y, y) in y_range.enumerate() {
            let out_start = local_y * dst_stride;
            let out = &mut dst[out_start..out_start + width];
            eidos_frame::threshold_luma_native_row_with_backend(level, src.line(y), out);
        }
        Ok(())
    }

    /// Runs two-pass Otsu thresholding over `src` into `dst` (`dst_stride >= src.width()`,
    /// `dst.len() >= src.height() * dst_stride`), dispatching both the histogram
    /// accumulation pass and the thresholding pass through `exec`.
    ///
    /// Zero heap allocation (each worker uses a 1 KiB stack histogram merged once
    /// per band) and returns the exact same threshold level and mask bytes as
    /// [`Self::apply`] regardless of worker count or band weights.
    pub fn apply_luma_with_executor(
        src: &eidos_frame::BorrowedLuma<'_>,
        dst: &mut [u8],
        dst_stride: usize,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<u8> {
        let width = src.width();
        let height = src.height();
        if dst_stride < width {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "Otsu destination stride is smaller than source width",
            });
        }
        let required =
            height
                .checked_mul(dst_stride)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "Otsu destination byte count overflows",
                })?;
        if dst.len() < required {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "Otsu destination buffer is smaller than source height * dst_stride",
            });
        }
        if height == 0 {
            return Ok(0);
        }

        let src_data = src.data();
        let src_stride = src.stride();

        let level = if exec.worker_count() <= 1 {
            let mut histogram = [0u32; 256];
            for y in 0..height {
                let row_start = y * src_stride;
                accumulate_luma_bytes_direct(
                    &src_data[row_start..row_start + width],
                    &mut histogram,
                );
            }
            otsu_level(&histogram)
        } else {
            let merged = eidos_core::sync::Mutex::new([0u32; 256]);
            exec.run_bands(height, |_band_idx, y_range| {
                let mut local = [0u32; 256];
                for y in y_range {
                    let row_start = y * src_stride;
                    accumulate_luma_bytes_direct(
                        &src_data[row_start..row_start + width],
                        &mut local,
                    );
                }
                let mut guard = match merged.lock() {
                    Ok(g) => g,
                    Err(poisoned) => poisoned.into_inner(),
                };
                Self::add_histogram(&mut guard, &local);
            });
            let histogram = match merged.into_inner() {
                Ok(h) => h,
                Err(poisoned) => poisoned.into_inner(),
            };
            otsu_level(&histogram)
        };

        exec.run_bands_mut(height, dst_stride, dst, |_band_idx, y_range, dst_band| {
            for (local_y, y) in y_range.enumerate() {
                let row_start = y * src_stride;
                let out_start = local_y * dst_stride;
                eidos_frame::threshold_luma_native_row_with_backend(
                    level,
                    &src_data[row_start..row_start + width],
                    &mut dst_band[out_start..out_start + width],
                );
            }
        });

        Ok(level)
    }
}

impl Default for OtsuThreshold {
    fn default() -> Self {
        Self::new()
    }
}

impl TriangleThreshold {
    pub fn new() -> Self {
        Self {
            histogram: [0; 256],
            metrics: eidos_core::CvMetricsState::new(CvOperationId::MaskTriangleThreshold),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        TRIANGLE_THRESHOLD_PATHS
    }

    pub fn histogram(&self) -> &[u32; 256] {
        &self.histogram
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        core::mem::size_of_val(&self.histogram)
    }

    pub fn apply(&mut self, args: OtsuThresholdArgs<'_>) -> EidosResult<u8> {
        apply_histogram_threshold(
            &mut self.metrics,
            &mut self.histogram,
            args,
            triangle_level,
            "Triangle source luma shape and destination mask shape differ",
        )
    }
}

impl Default for TriangleThreshold {
    fn default() -> Self {
        Self::new()
    }
}

eidos_core::impl_cv_instrumented_op!(OtsuThreshold, CvOperationId::MaskOtsuThreshold);
eidos_core::impl_cv_instrumented_op!(TriangleThreshold, CvOperationId::MaskTriangleThreshold);

const OTSU_THRESHOLD_PATHS: &[CvPathDeclaration] =
    &luma_to_mask_paths(CvOperationId::MaskOtsuThreshold);
const TRIANGLE_THRESHOLD_PATHS: &[CvPathDeclaration] =
    &luma_to_mask_paths(CvOperationId::MaskTriangleThreshold);

#[cfg(test)]
mod band_tests {
    use super::*;

    struct TestScopedExecutor(&'static [u32]);

    impl eidos_core::BandExecutor for TestScopedExecutor {
        fn worker_count(&self) -> usize {
            self.0.iter().filter(|&&w| w > 0).count().max(1)
        }

        fn run_bands<F>(&self, total_rows: usize, f: F)
        where
            F: Fn(usize, core::ops::Range<usize>) + Sync,
        {
            std::thread::scope(|s| {
                eidos_core::for_each_weighted_band(total_rows, self.0, |idx, range| {
                    let f_ref = &f;
                    s.spawn(move || f_ref(idx, range));
                });
            });
        }

        fn run_bands_mut<F>(&self, total_rows: usize, dst_stride: usize, dst: &mut [u8], f: F)
        where
            F: Fn(usize, core::ops::Range<usize>, &mut [u8]) + Sync,
        {
            std::thread::scope(|s| {
                eidos_core::for_each_weighted_band_mut(
                    total_rows,
                    dst_stride,
                    dst,
                    self.0,
                    |idx, range, slice| {
                        let f_ref = &f;
                        s.spawn(move || f_ref(idx, range, slice));
                    },
                );
            });
        }
    }

    #[test]
    fn otsu_luma_band_and_ncore_executor_match_full_frame_byte_for_byte() {
        let (w, h) = (73usize, 59usize);
        let pixels: Vec<u8> = (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                if (15..55).contains(&x) && (12..44).contains(&y) {
                    210u8.wrapping_add((x % 15) as u8)
                } else {
                    ((x * 3 + y * 5) % 90) as u8
                }
            })
            .collect();
        let src_frame =
            eidos_frame::from_bytes(FourCc::R8, w as u32, h as u32, &pixels).expect("src");
        let mut full_mask = eidos_frame::allocate_mask(w as u32, h as u32).expect("mask");
        let want_level = OtsuThreshold::new()
            .apply(OtsuThresholdArgs {
                src: (&src_frame).into(),
                dst: &mut full_mask,
            })
            .expect("full otsu");
        let want_bytes = full_mask.as_frame().to_visible_vec().expect("visible");

        let luma = eidos_frame::BorrowedLuma::tight_grey(&pixels, w, h).expect("luma");
        let stride = w + 3;
        for mid in [0usize, 1, h / 2, h - 1, h] {
            let (mut h0, mut h1, mut merged) = ([0u32; 256], [0u32; 256], [0u32; 256]);
            OtsuThreshold::accumulate_luma_histogram(&luma, 0..mid, &mut h0).expect("h0");
            OtsuThreshold::accumulate_luma_histogram(&luma, mid..h, &mut h1).expect("h1");
            OtsuThreshold::merge_histograms(&h0, &h1, &mut merged);
            let got_level = OtsuThreshold::level_from_histogram(&merged);
            assert_eq!(got_level, want_level, "mid={mid}");

            let mut buf = vec![0x55u8; h * stride];
            let (top, bot) = buf.split_at_mut(mid * stride);
            OtsuThreshold::threshold_luma_band(&luma, 0..mid, got_level, top, stride).expect("top");
            OtsuThreshold::threshold_luma_band(&luma, mid..h, got_level, bot, stride).expect("bot");
            for y in 0..h {
                assert_eq!(
                    &buf[y * stride..y * stride + w],
                    &want_bytes[y * w..(y + 1) * w],
                    "mid={mid} row={y}"
                );
            }
        }

        // InlineExecutor and symmetric/heterogeneous multi-thread N-core executors.
        let mut inline_buf = vec![0x55u8; h * stride];
        let inline_level = OtsuThreshold::apply_luma_with_executor(
            &luma,
            &mut inline_buf,
            stride,
            &eidos_core::InlineExecutor,
        )
        .expect("inline");
        assert_eq!(inline_level, want_level);
        for y in 0..h {
            assert_eq!(
                &inline_buf[y * stride..y * stride + w],
                &want_bytes[y * w..(y + 1) * w]
            );
        }

        for weights in [&[1u32, 1][..], &[9, 1], &[5, 3, 1], &[1, 1, 1, 1]] {
            let mut buf = vec![0x55u8; h * stride];
            let got_level = OtsuThreshold::apply_luma_with_executor(
                &luma,
                &mut buf,
                stride,
                &TestScopedExecutor(weights),
            )
            .expect("ncore");
            assert_eq!(got_level, want_level, "weights={weights:?}");
            for y in 0..h {
                assert_eq!(
                    &buf[y * stride..y * stride + w],
                    &want_bytes[y * w..(y + 1) * w],
                    "weights={weights:?} row={y}"
                );
                assert!(
                    buf[y * stride + w..(y + 1) * stride]
                        .iter()
                        .all(|&b| b == 0x55)
                );
            }
        }
    }
}
