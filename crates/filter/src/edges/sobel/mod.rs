use super::*;

edge_filter_paths!(
    SOBEL_EDGES_PATHS,
    sobel_edges_path,
    CvOperationId::FilterSobelEdges
);

impl SobelEdges {
    pub fn new() -> Self {
        Self {
            edge: EdgeLuma::new_with_operation_id(
                EdgeConfig::sobel(),
                CvOperationId::FilterSobelEdges,
            ),
        }
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        SOBEL_EDGES_PATHS
    }

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
    }

    pub fn with_path_policy(mut self, policy: CvPathPolicy) -> Self {
        self.set_path_policy(policy);
        self
    }

    pub fn apply(&mut self, args: EdgeArgs<'_>) -> EidosResult<()> {
        self.edge.apply(args)
    }

    /// Applies 3x3 clamp-border Sobel edge magnitude over `y_range` of a shared
    /// read-only [`eidos_frame::BorrowedLuma`], writing `y_range.len()` rows into
    /// `dst` (`dst_stride >= src.width()`, `dst.len() >= y_range.len() * dst_stride`).
    ///
    /// Zero-allocation and safe to run concurrently across disjoint row bands on
    /// any number of homogeneous or heterogeneous cores with byte-identical
    /// output to [`Self::apply`].
    pub fn apply_luma_band(
        src: &eidos_frame::BorrowedLuma<'_>,
        y_range: core::ops::Range<usize>,
        dst: &mut [u8],
        dst_stride: usize,
    ) -> EidosResult<()> {
        let width = src.width();
        let height = src.height();
        if y_range.start > y_range.end || y_range.end > height {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "Sobel band y_range is outside source height",
            });
        }
        let rows = y_range.end - y_range.start;
        if rows == 0 {
            return Ok(());
        }
        if dst_stride < width {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "Sobel band destination stride is smaller than source width",
            });
        }
        let required = rows
            .checked_mul(dst_stride)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "Sobel band destination byte count overflows",
            })?;
        if dst.len() < required {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "Sobel band destination buffer is smaller than requested rows",
            });
        }
        let last_y = height - 1;
        for (local_y, y) in y_range.enumerate() {
            let row0 = src.line(y.saturating_sub(1));
            let row1 = src.line(y);
            let row2 = src.line((y + 1).min(last_y));
            let out_start = local_y * dst_stride;
            let out = &mut dst[out_start..out_start + width];
            eidos_frame::gradient_3x3_magnitude_u8_clamp_row(
                eidos_frame::Gradient3x3MagnitudeMode::Sobel,
                row0,
                row1,
                row2,
                width,
                out,
            );
        }
        Ok(())
    }

    /// Applies 3x3 clamp-border Sobel edge magnitude over `src`, dispatching
    /// disjoint row bands through `exec` into `dst` (`dst_stride >= src.width()`,
    /// `dst.len() >= src.height() * dst_stride`).
    ///
    /// Zero heap allocation and byte-identical to [`Self::apply`] regardless of
    /// worker count or heterogeneous band weights.
    pub fn apply_luma_with_executor(
        src: &eidos_frame::BorrowedLuma<'_>,
        dst: &mut [u8],
        dst_stride: usize,
        exec: &impl eidos_core::BandExecutor,
    ) -> EidosResult<()> {
        let width = src.width();
        let height = src.height();
        if dst_stride < width {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "Sobel destination stride is smaller than source width",
            });
        }
        let required =
            height
                .checked_mul(dst_stride)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "Sobel destination byte count overflows",
                })?;
        if dst.len() < required {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "Sobel destination buffer is smaller than source height * dst_stride",
            });
        }
        if height == 0 {
            return Ok(());
        }
        let src_data = src.data();
        let src_stride = src.stride();
        let last_y = height - 1;
        exec.run_bands_mut(height, dst_stride, dst, |_band_idx, y_range, dst_band| {
            for (local_y, y) in y_range.enumerate() {
                let y0 = y.saturating_sub(1) * src_stride;
                let y1 = y * src_stride;
                let y2 = (y + 1).min(last_y) * src_stride;
                let row0 = &src_data[y0..y0 + width];
                let row1 = &src_data[y1..y1 + width];
                let row2 = &src_data[y2..y2 + width];
                let out_start = local_y * dst_stride;
                let out = &mut dst_band[out_start..out_start + width];
                eidos_frame::gradient_3x3_magnitude_u8_clamp_row(
                    eidos_frame::Gradient3x3MagnitudeMode::Sobel,
                    row0,
                    row1,
                    row2,
                    width,
                    out,
                );
            }
        });
        Ok(())
    }

    pub fn scratch_capacity_bytes(&self) -> usize {
        self.edge.scratch_capacity_bytes()
    }

    pub fn retained_capacity_bytes(&self) -> usize {
        self.edge.retained_capacity_bytes()
    }
}

impl Default for SobelEdges {
    fn default() -> Self {
        Self::new()
    }
}

impl CvInstrumentedOp for SobelEdges {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::FilterSobelEdges
    }

    fn supported_paths(&self) -> &'static [CvPathDeclaration] {
        Self::supported_paths()
    }

    fn metrics_level(&self) -> CvMetricsLevel {
        self.edge.metrics_level()
    }

    fn set_metrics_level(&mut self, level: CvMetricsLevel) {
        self.edge.set_metrics_level(level);
    }

    fn path_policy(&self) -> CvPathPolicy {
        self.edge.path_policy()
    }

    fn set_path_policy(&mut self, policy: CvPathPolicy) {
        self.edge.set_path_policy(policy);
    }

    fn metrics(&self) -> &CvOperationMetrics {
        self.edge.metrics()
    }

    fn reset_metrics(&mut self) {
        self.edge.reset_metrics();
    }
}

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
    fn sobel_luma_band_and_ncore_executor_match_full_frame_byte_for_byte() {
        let (w, h) = (67usize, 53usize);
        let pixels: Vec<u8> = (0..w * h)
            .map(|i| {
                let (x, y) = (i % w, i / w);
                if (12..48).contains(&x) && (10..38).contains(&y) {
                    230
                } else {
                    ((x * 7 + y * 13) % 180) as u8
                }
            })
            .collect();
        let src_frame =
            eidos_frame::from_bytes(FourCc::R8, w as u32, h as u32, &pixels).expect("src");
        let mut full_dst = eidos_core::EdgeFrame::try_from_frame(
            eidos_frame::allocate(FourCc::R8, w as u32, h as u32).expect("dst"),
        )
        .expect("edge frame");
        SobelEdges::new()
            .apply(EdgeArgs {
                src: (&src_frame).into(),
                dst: &mut full_dst,
            })
            .expect("full sobel");
        let want = full_dst.as_frame().to_visible_vec().expect("visible");

        let luma = eidos_frame::BorrowedLuma::tight_grey(&pixels, w, h).expect("luma");
        let stride = w + 5; // padded stride
        for mid in [0usize, 1, 2, h / 2, h - 2, h - 1, h] {
            let mut buf = vec![0xAAu8; h * stride];
            let (top, bot) = buf.split_at_mut(mid * stride);
            SobelEdges::apply_luma_band(&luma, 0..mid, top, stride).expect("top");
            SobelEdges::apply_luma_band(&luma, mid..h, bot, stride).expect("bot");
            for y in 0..h {
                assert_eq!(
                    &buf[y * stride..y * stride + w],
                    &want[y * w..(y + 1) * w],
                    "mid={mid} row={y}"
                );
                assert!(
                    buf[y * stride + w..(y + 1) * stride]
                        .iter()
                        .all(|&b| b == 0xAA)
                );
            }
        }

        // Single-core InlineExecutor and multi-thread symmetric/heterogeneous N-core splits.
        let mut inline_buf = vec![0xAAu8; h * stride];
        SobelEdges::apply_luma_with_executor(
            &luma,
            &mut inline_buf,
            stride,
            &eidos_core::InlineExecutor,
        )
        .expect("inline");
        for y in 0..h {
            assert_eq!(
                &inline_buf[y * stride..y * stride + w],
                &want[y * w..(y + 1) * w]
            );
        }

        for weights in [&[1u32, 1][..], &[9, 1], &[5, 3, 1], &[1, 1, 1, 1]] {
            let mut buf = vec![0xAAu8; h * stride];
            SobelEdges::apply_luma_with_executor(
                &luma,
                &mut buf,
                stride,
                &TestScopedExecutor(weights),
            )
            .expect("ncore");
            for y in 0..h {
                assert_eq!(
                    &buf[y * stride..y * stride + w],
                    &want[y * w..(y + 1) * w],
                    "weights={weights:?} row={y}"
                );
                assert!(
                    buf[y * stride + w..(y + 1) * stride]
                        .iter()
                        .all(|&b| b == 0xAA)
                );
            }
        }
    }
}
