#[allow(unused_imports)]
use eidos_core::prelude::*;
pub(crate) fn adaptive_mean_threshold_rows(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
    luma_row_ring: &mut Vec<u8>,
    luma_row_tags: &mut Vec<usize>,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    adaptive_mean_threshold_rows_range(
        config,
        polarity,
        src,
        dst,
        scratch,
        luma_row_ring,
        luma_row_tags,
        diagnostics,
        0,
        usize::MAX,
    )
}

pub(crate) fn adaptive_mean_threshold_runs(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut RunImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    if config.radius != 3 {
        return Err(EidosError::IncompatibleFrames {
            reason: "adaptive mean run output currently requires radius 3",
        });
    }
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return adaptive_mean_radius3_strided_runs_u16::<1>(
            config,
            polarity,
            src,
            dst,
            scratch,
            diagnostics,
        );
    }
    if src.kind() == LumaSourceKind::Yuyv {
        return adaptive_mean_radius3_strided_runs_u16::<2>(
            config,
            polarity,
            src,
            dst,
            scratch,
            diagnostics,
        );
    }
    Err(EidosError::IncompatibleFrames {
        reason: "adaptive mean run output currently requires native, NV12, or YUYV luma",
    })
}

pub(crate) fn adaptive_mean_threshold_runs_range(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    dst: &mut Vec<BinaryRun>,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    if config.radius != 3 {
        return Err(EidosError::IncompatibleFrames {
            reason: "adaptive mean run output currently requires radius 3",
        });
    }
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return adaptive_mean_radius3_strided_runs_range_u16::<1>(
            config,
            polarity,
            src,
            row_start,
            row_end,
            dst,
            scratch,
            diagnostics,
        );
    }
    if src.kind() == LumaSourceKind::Yuyv {
        return adaptive_mean_radius3_strided_runs_range_u16::<2>(
            config,
            polarity,
            src,
            row_start,
            row_end,
            dst,
            scratch,
            diagnostics,
        );
    }
    Err(EidosError::IncompatibleFrames {
        reason: "adaptive mean run output currently requires native, NV12, or YUYV luma",
    })
}

pub(crate) fn adaptive_mean_threshold_dark_bright_runs_range(
    dark_config: AdaptiveThresholdConfig,
    bright_offset: i16,
    src: eidos_frame::LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    dark_dst: &mut Vec<BinaryRun>,
    bright_dst: &mut Vec<BinaryRun>,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    if dark_config.radius != 3 {
        return Err(EidosError::IncompatibleFrames {
            reason: "adaptive mean dual run output currently requires radius 3",
        });
    }
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return adaptive_mean_radius3_strided_dark_bright_runs_range_u16::<1>(
            dark_config,
            bright_offset,
            src,
            row_start,
            row_end,
            dark_dst,
            bright_dst,
            scratch,
            diagnostics,
        );
    }
    if src.kind() == LumaSourceKind::Yuyv {
        return adaptive_mean_radius3_strided_dark_bright_runs_range_u16::<2>(
            dark_config,
            bright_offset,
            src,
            row_start,
            row_end,
            dark_dst,
            bright_dst,
            scratch,
            diagnostics,
        );
    }
    Err(EidosError::IncompatibleFrames {
        reason: "adaptive mean dual run output currently requires native, NV12, or YUYV luma",
    })
}

pub(crate) fn adaptive_mean_threshold_compact_runs(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut CompactRunImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    // Wherever the mask route runs the shared vector window rows (portable
    // SIMD, and x86/NEON away from their radius-3 rows), the run route runs
    // the same rows into a one-row buffer, so both use one kernel and emit
    // the same foreground. The older hand-written radius-5 run rows
    // disagreed with the mask route on x86 and NEON (seen at offsets 0 and
    // -9), so they no longer serve this entry.
    let rule = MeanRule {
        offset: config.offset,
        polarity,
    };
    // Packed colour has no strided run row, so it always takes the window
    // route, which materializes its luma once; the strided rows below serve
    // native, NV12 and YUYV luma only.
    let packed = matches!(src.kind(), LumaSourceKind::PackedColor(_));
    let window_route = match crate::luma_vector::selected_backend() {
        CvBackendKind::PortableSimd => box_sums_fit_i16(config.radius),
        CvBackendKind::ScalarSpecialized => packed,
        _ => config.radius != 3 || packed,
    };
    if window_route && box_threshold_supported(rule, config.radius) {
        dst.reset_dimensions(src.width() as u32, src.len() as u32)?;
        dst.reserve_runs(src.width().saturating_mul(src.len()).saturating_div(32));
        let buffer = scratch.named_bytes(
            "adaptive-mean-run-window",
            window_threshold_runs_buffer_len(&src),
        );
        box_threshold_compact_runs(rule, config.radius, src, dst, buffer, diagnostics)?;
        dst.finish_rows();
        return Ok(());
    }
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    {
        diagnostics.threshold_runs_fused = true;
    }
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return if config.radius == 3 {
            adaptive_mean_radius3_strided_compact_runs_u16::<1>(
                config,
                polarity,
                src,
                dst,
                scratch,
                diagnostics,
            )
        } else if config.radius == 5 {
            adaptive_mean_radius5_strided_compact_runs_range_u16::<1>(
                config,
                polarity,
                src,
                0,
                usize::MAX,
                dst,
                scratch,
                diagnostics,
            )
        } else {
            adaptive_mean_strided_compact_runs_range_u16::<1>(
                config,
                polarity,
                src,
                0,
                usize::MAX,
                dst,
                scratch,
                diagnostics,
            )
        };
    }
    if src.kind() == LumaSourceKind::Yuyv {
        return if config.radius == 3 {
            adaptive_mean_radius3_strided_compact_runs_u16::<2>(
                config,
                polarity,
                src,
                dst,
                scratch,
                diagnostics,
            )
        } else if config.radius == 5 {
            adaptive_mean_radius5_strided_compact_runs_range_u16::<2>(
                config,
                polarity,
                src,
                0,
                usize::MAX,
                dst,
                scratch,
                diagnostics,
            )
        } else {
            adaptive_mean_strided_compact_runs_range_u16::<2>(
                config,
                polarity,
                src,
                0,
                usize::MAX,
                dst,
                scratch,
                diagnostics,
            )
        };
    }
    Err(EidosError::IncompatibleFrames {
        reason: "adaptive mean compact run output currently requires native, NV12, or YUYV luma",
    })
}

/// The route a sliced compact-runs pass takes: the route
/// [`adaptive_mean_threshold_compact_runs`] picks for the same source, so
/// the slices write the runs the whole-frame call writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SlicedRunsRoute {
    /// The shared vector window rows, resumed between slices.
    Window(WindowRunsCursor),
    /// The radius-3 strided rows of native or NV12 (`stride` 1) or YUYV
    /// (`stride` 2) luma, resumed between slices.
    Radius3 { stride: usize, cursor: Radius3RunsCursor },
    /// Every other route: the whole-frame call once every row is ready.
    Whole { done: bool },
}

impl SlicedRunsRoute {
    /// The route for `src`, mirroring [`adaptive_mean_threshold_compact_runs`].
    pub(crate) fn select(config: AdaptiveThresholdConfig, polarity: ThresholdPolarity, src: &eidos_frame::LumaRows<'_>) -> Self {
        let rule = MeanRule {
            offset: config.offset,
            polarity,
        };
        let packed = matches!(src.kind(), LumaSourceKind::PackedColor(_));
        let window_route = match crate::luma_vector::selected_backend() {
            CvBackendKind::PortableSimd => box_sums_fit_i16(config.radius),
            CvBackendKind::ScalarSpecialized => packed,
            _ => config.radius != 3 || packed,
        };
        if window_route && box_threshold_supported(rule, config.radius) {
            return Self::Window(WindowRunsCursor::default());
        }
        if config.radius == 3 {
            if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
                return Self::Radius3 { stride: 1, cursor: Radius3RunsCursor::default() };
            }
            if src.kind() == LumaSourceKind::Yuyv {
                return Self::Radius3 { stride: 2, cursor: Radius3RunsCursor::default() };
            }
        }
        Self::Whole { done: false }
    }

    /// Destination rows finished so far, of `height`.
    pub(crate) fn rows_done(&self, height: usize) -> usize {
        match self {
            Self::Window(cursor) => cursor.next_y,
            Self::Radius3 { cursor, .. } => cursor.next_y,
            Self::Whole { done } => if *done { height } else { 0 },
        }
    }
}

/// Advances a sliced compact-runs pass to source rows `0..rows_ready`.
/// `dst` was reset to the source size and `window` / `column_sums` are the
/// pass's own buffers, kept between calls. Returns the destination rows
/// finished.
#[allow(clippy::too_many_arguments)]
pub(crate) fn adaptive_mean_threshold_compact_runs_advance(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    rows_ready: usize,
    route: &mut SlicedRunsRoute,
    window: &mut Vec<u8>,
    column_sums: &mut Vec<u16>,
    dst: &mut CompactRunImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<usize> {
    let height = src.len();
    match route {
        SlicedRunsRoute::Window(cursor) => {
            let rule = MeanRule {
                offset: config.offset,
                polarity,
            };
            let len = window_threshold_runs_buffer_len(&src);
            if window.len() < len {
                window.resize(len, 0);
            }
            box_threshold_compact_runs_advance(
                rule,
                config.radius,
                src,
                rows_ready,
                cursor,
                dst,
                &mut window[..len],
                diagnostics,
            )?;
            if cursor.next_y == height {
                dst.finish_rows();
            }
        }
        SlicedRunsRoute::Radius3 { stride, cursor } => {
            #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
            {
                diagnostics.threshold_runs_fused = true;
            }
            let width = src.width();
            if column_sums.len() < width {
                column_sums.resize(width, 0);
            }
            let sums = &mut column_sums[..width];
            if *stride == 1 {
                adaptive_mean_radius3_strided_compact_runs_advance_u16::<1>(
                    config, polarity, src, rows_ready, cursor, sums, dst, diagnostics,
                )?;
            } else {
                adaptive_mean_radius3_strided_compact_runs_advance_u16::<2>(
                    config, polarity, src, rows_ready, cursor, sums, dst, diagnostics,
                )?;
            }
        }
        SlicedRunsRoute::Whole { done } => {
            if !*done && rows_ready >= height {
                adaptive_mean_threshold_compact_runs(config, polarity, src, dst, scratch, diagnostics)?;
                *done = true;
            }
        }
    }
    Ok(route.rows_done(height))
}

pub(crate) fn adaptive_mean_threshold_compact_runs_range(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    dst: &mut CompactRunImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return if config.radius == 3 {
            adaptive_mean_radius3_strided_compact_runs_range_u16::<1>(
                config,
                polarity,
                src,
                row_start,
                row_end,
                dst,
                scratch,
                diagnostics,
            )
        } else if config.radius == 5 {
            adaptive_mean_radius5_strided_compact_runs_range_u16::<1>(
                config,
                polarity,
                src,
                row_start,
                row_end,
                dst,
                scratch,
                diagnostics,
            )
        } else {
            adaptive_mean_strided_compact_runs_range_u16::<1>(
                config,
                polarity,
                src,
                row_start,
                row_end,
                dst,
                scratch,
                diagnostics,
            )
        };
    }
    if src.kind() == LumaSourceKind::Yuyv {
        return if config.radius == 3 {
            adaptive_mean_radius3_strided_compact_runs_range_u16::<2>(
                config,
                polarity,
                src,
                row_start,
                row_end,
                dst,
                scratch,
                diagnostics,
            )
        } else if config.radius == 5 {
            adaptive_mean_radius5_strided_compact_runs_range_u16::<2>(
                config,
                polarity,
                src,
                row_start,
                row_end,
                dst,
                scratch,
                diagnostics,
            )
        } else {
            adaptive_mean_strided_compact_runs_range_u16::<2>(
                config,
                polarity,
                src,
                row_start,
                row_end,
                dst,
                scratch,
                diagnostics,
            )
        };
    }
    Err(EidosError::IncompatibleFrames {
        reason: "adaptive mean compact run output currently requires native, NV12, or YUYV luma",
    })
}

pub(crate) fn adaptive_mean_threshold_compact_runs_mask_range(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    dst: &mut CompactRunImage,
    mask_rows: &mut [u8],
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return adaptive_mean_strided_compact_runs_mask_range_u16::<1>(
            config,
            polarity,
            src,
            row_start,
            row_end,
            dst,
            mask_rows,
            scratch,
            diagnostics,
        );
    }
    if src.kind() == LumaSourceKind::Yuyv {
        return adaptive_mean_strided_compact_runs_mask_range_u16::<2>(
            config,
            polarity,
            src,
            row_start,
            row_end,
            dst,
            mask_rows,
            scratch,
            diagnostics,
        );
    }
    Err(EidosError::IncompatibleFrames {
        reason: "adaptive mean compact run mask sidecar output currently requires native, NV12, or YUYV luma",
    })
}

pub(crate) fn adaptive_mean_threshold_bitmask(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut BitMaskImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return adaptive_mean_strided_bitmask_u16::<1>(
            config,
            polarity,
            src,
            dst,
            scratch,
            diagnostics,
        );
    }
    if src.kind() == LumaSourceKind::Yuyv {
        return adaptive_mean_strided_bitmask_u16::<2>(
            config,
            polarity,
            src,
            dst,
            scratch,
            diagnostics,
        );
    }
    Err(EidosError::IncompatibleFrames {
        reason: "adaptive mean bitmask output currently requires native, NV12, or YUYV luma",
    })
}

pub(crate) fn adaptive_mean_threshold_rows_range(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    scratch: &mut Scratch,
    luma_row_ring: &mut Vec<u8>,
    luma_row_tags: &mut Vec<usize>,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
    row_start: usize,
    row_end: usize,
) -> EidosResult<()> {
    let height = src.len();
    let width = src.width();
    let row_start = row_start.min(height);
    let row_end = row_end.min(height).max(row_start);
    let radius = config.radius;
    let full_range = row_start == 0 && row_end == height;
    let rule = MeanRule {
        offset: config.offset,
        polarity,
    };
    // Radius 3 keeps its hand-written x86/NEON rows. `wide` widens 16-bit
    // lanes to 32 bits lane by lane, so it only wins while a whole window
    // sums in 16-bit lanes (radius 8 measured 1.15x slower on native luma
    // and 1.07-1.11x on packed color at 2160x2880); the portable arrays
    // measured slower than the scalar rows.
    let vector_range = full_range
        || (radius == 3 && !matches!(src.kind(), LumaSourceKind::PackedColor(_)));
    let vector_backend = match crate::luma_vector::selected_backend() {
        CvBackendKind::PortableSimd => box_sums_fit_i16(radius),
        CvBackendKind::ScalarSpecialized => false,
        _ => radius != 3,
    };
    if vector_range
        && vector_backend
        && box_threshold_supported(rule, radius)
    {
        let buffer = scratch.named_bytes("adaptive-mean-column-planes", window_threshold_buffer_len(&src));
        return box_threshold_rows(rule, radius, src, dst, row_start..row_end, buffer);
    }
    if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        if radius == 3 {
            return adaptive_mean_radius3_strided_rows_u16::<1>(
                config,
                polarity,
                src,
                dst,
                scratch,
                diagnostics,
                row_start,
                row_end,
            );
        }
        if !full_range {
            return Err(EidosError::IncompatibleFrames {
                reason: "adaptive mean row ranges currently require radius 3 native or YUYV luma",
            });
        }
        if adaptive_mean_radius_fits_u16(radius) {
            return adaptive_mean_threshold_strided_rows_u16::<1>(
                config, polarity, src, dst, scratch,
            );
        }
        return adaptive_mean_threshold_strided_rows::<1>(config, polarity, src, dst, scratch);
    }
    if src.kind() == LumaSourceKind::Yuyv {
        if radius == 3 {
            return adaptive_mean_radius3_strided_rows_u16::<2>(
                config,
                polarity,
                src,
                dst,
                scratch,
                diagnostics,
                row_start,
                row_end,
            );
        }
        if !full_range {
            return Err(EidosError::IncompatibleFrames {
                reason: "adaptive mean row ranges currently require radius 3 native or YUYV luma",
            });
        }
        if adaptive_mean_radius_fits_u16(radius) {
            return adaptive_mean_threshold_strided_rows_u16::<2>(
                config, polarity, src, dst, scratch,
            );
        }
        return adaptive_mean_threshold_strided_rows::<2>(config, polarity, src, dst, scratch);
    }
    if let LumaSourceKind::PackedColor(channels) = src.kind() {
        if !full_range {
            return Err(EidosError::IncompatibleFrames {
                reason: "adaptive mean row ranges currently require radius 3 native or YUYV luma",
            });
        }
        return adaptive_mean_threshold_packed_rows(
            config,
            src,
            dst,
            scratch,
            channels,
            luma_row_ring,
            luma_row_tags,
            polarity,
        );
    }
    if !full_range {
        return Err(EidosError::IncompatibleFrames {
            reason: "adaptive mean row ranges currently require radius 3 native or YUYV luma",
        });
    }
    let column_sums = scratch.named_u32s("adaptive-column-sums", width);
    column_sums.fill(0);
    let mut summed_y_min = 0usize;
    let mut summed_y_max = 0usize;
    if height > 0 {
        summed_y_max = radius.min(height.saturating_sub(1));
        for yy in summed_y_min..=summed_y_max {
            let src_row = src.row(yy)?;
            for (x, sum) in column_sums.iter_mut().enumerate() {
                *sum = sum.saturating_add(src_row.value(x)? as u32);
            }
        }
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let y_min = y.saturating_sub(radius);
        let y_max = y.saturating_add(radius).min(height.saturating_sub(1));
        while summed_y_min < y_min {
            let Ok(src_row) = src.row(summed_y_min) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "adaptive threshold source row is outside frame data",
                });
                return;
            };
            for (x, sum) in column_sums.iter_mut().enumerate() {
                match src_row.value(x) {
                    Ok(value) => *sum = sum.saturating_sub(value as u32),
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                }
            }
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let Ok(src_row) = src.row(summed_y_max) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "adaptive threshold source row is outside frame data",
                });
                return;
            };
            for (x, sum) in column_sums.iter_mut().enumerate() {
                match src_row.value(x) {
                    Ok(value) => *sum = sum.saturating_add(value as u32),
                    Err(err) => {
                        result = Err(err);
                        return;
                    }
                }
            }
        }
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;

        let dst_data = dst_row.data();
        let Ok(src_row) = src.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "adaptive threshold source row is outside frame data",
            });
            return;
        };
        let mut window_sum = 0u32;
        let mut left = 0usize;
        let mut right = 0usize;
        for (x, dst) in dst_data.iter_mut().enumerate().take(width) {
            let target_right = x.saturating_add(radius).min(width.saturating_sub(1));
            while right <= target_right {
                window_sum = window_sum.saturating_add(column_sums[right]);
                right += 1;
            }
            let target_left = x.saturating_sub(radius);
            while left < target_left {
                window_sum = window_sum.saturating_sub(column_sums[left]);
                left += 1;
            }
            let horizontal_count = right.saturating_sub(left) as u32;
            let count = horizontal_count.saturating_mul(vertical_count).max(1);
            let mean = ((window_sum + count / 2) / count) as i16;
            let value = match src_row.value(x) {
                Ok(value) => value as i16,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            if value >= mean.saturating_sub(config.offset) {
                *dst = threshold_polarity_value(255, polarity);
            } else {
                *dst = threshold_polarity_value(0, polarity);
            }
        }
    });
    result
}

pub(crate) fn adaptive_mean_radius3_strided_runs_u16<const STRIDE: usize>(
    config: AdaptiveThresholdConfig,
    polarity: ThresholdPolarity,
    src: eidos_frame::LumaRows<'_>,
    dst: &mut RunImage,
    scratch: &mut Scratch,
    diagnostics: &mut AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    #[cfg(not(all(feature = "metrics", feature = "threshold-substage-timing")))]
    let _ = diagnostics;
    const RADIUS: usize = 3;
    let height = src.len();
    let width = src.width();
    dst.reset_dimensions(width as u32, height as u32);
    dst.reserve_runs(width.saturating_mul(height).saturating_div(32));
    if height == 0 {
        return Ok(());
    }

    let column_sums = scratch.named_u16s("adaptive-radius3-column-sums", width);
    let full_upper_table = rounded_threshold_upper_table(49, config.offset);
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    let column_init_start = eidos_core::time::Instant::now();
    column_sums.fill(0);
    let mut summed_y_min = 0usize;
    let mut summed_y_max = RADIUS.min(height.saturating_sub(1));
    for yy in summed_y_min..=summed_y_max {
        let src_row = src.row(yy)?;
        add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
    }
    #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
    {
        diagnostics.column_init_ns = diagnostics
            .column_init_ns
            .saturating_add(column_init_start.elapsed().as_nanos());
    }

    for y in 0..height {
        dst.row_offsets[y] = dst.runs.len();
        let y_min = y.saturating_sub(RADIUS);
        let y_max = y.saturating_add(RADIUS).min(height.saturating_sub(1));
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let column_update_start = eidos_core::time::Instant::now();
        while summed_y_min < y_min && summed_y_max < y_max {
            let old_row = src.row(summed_y_min)?;
            summed_y_max += 1;
            let new_row = src.row(summed_y_max)?;
            add_sub_strided_rows_u16::<STRIDE>(new_row.data(), old_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_min < y_min {
            let src_row = src.row(summed_y_min)?;
            subtract_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
            summed_y_min += 1;
        }
        while summed_y_max < y_max {
            summed_y_max += 1;
            let src_row = src.row(summed_y_max)?;
            add_strided_row_u16::<STRIDE>(src_row.data(), width, column_sums);
        }
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.column_update_ns = diagnostics
                .column_update_ns
                .saturating_add(column_update_start.elapsed().as_nanos());
        }

        let src_row = src.row(y)?;
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let threshold_start = eidos_core::time::Instant::now();
        let vertical_count = y_max.saturating_sub(y_min).saturating_add(1) as u32;
        #[cfg(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))))]
        {
            adaptive_mean_radius3_threshold_luma_row_runs_u16::<STRIDE>(
                src_row.data(),
                column_sums,
                width,
                y as u32,
                vertical_count,
                config.offset,
                &full_upper_table,
                polarity,
                &mut dst.runs,
            );
        }
        #[cfg(not(all(feature = "neon", any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux")))))]
        {
            adaptive_mean_radius3_threshold_luma_row_runs_u16::<STRIDE>(
                src_row.data(),
                column_sums,
                width,
                y as u32,
                vertical_count,
                config.offset,
                &full_upper_table,
                polarity,
                &mut dst.runs,
            );
        }
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            diagnostics.threshold_rows_ns = diagnostics
                .threshold_rows_ns
                .saturating_add(threshold_start.elapsed().as_nanos());
            diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
        }
    }
    dst.row_offsets[height] = dst.runs.len();
    Ok(())
}

