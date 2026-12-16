pub(crate) use super::*;
use crate::lanes::{LumaSlice, PairRow, run_pair_row};
use eidos_core::{CvBackendKind, FrameLeaseCompat as _};
use eidos_frame::PackedChannels;
use eidos_frame::backend_tally::note;

/// Backend of `eidos_frame`'s stride-2 grayscale arithmetic row, which YUYV
/// pairs still use: the vector lanes have no two-way byte deinterleave.
pub(crate) fn yuyv_arithmetic_backend() -> CvBackendKind {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if eidos_core::detected_neon_features().supports(eidos_core::NeonFeature::Neon) {
        return CvBackendKind::Neon;
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return CvBackendKind::X86Sse2;
    }
    CvBackendKind::ScalarSpecialized
}

/// Whether `wide` derives packed luma pairs on the lanes, per pair op: on
/// x86-64 the lanes measured 1.7-2.3x (absolute difference) and 1.3-1.5x
/// (threshold) faster than `eidos_frame`'s rows, on the CM5 0.2-0.8x.
const WIDE_PACKED_ABS_DIFF: bool = cfg!(target_arch = "x86_64");
const WIDE_PACKED_EXCEEDS: bool = cfg!(target_arch = "x86_64");

/// Whether packed luma pairs of `op` run on the lanes, once per frame.
pub(crate) fn packed_pairs_on_lanes(op: PairRow) -> bool {
    crate::lanes::packed_lanes(match op {
        PairRow::AbsDiff => WIDE_PACKED_ABS_DIFF,
        PairRow::Exceeds(..) => WIDE_PACKED_EXCEEDS,
    })
}

/// Packed pairs off the lanes ([`crate::lanes::packed_lanes`]): SSE2, the
/// portable arrays and `wide` where it loses, where `eidos_frame`'s packed
/// luma rows measured faster. Returns the backend those rows run, which
/// they do not report: SSSE3 shuffles where available, scalar otherwise.
fn packed_pair_scalar_rows(
    op: PairRow,
    prev_channels: PackedChannels,
    current_channels: PackedChannels,
    prev: &[u8],
    current: &[u8],
    pixels: usize,
    dst: &mut [u8],
) -> CvBackendKind {
    let ssse3_layouts = match op {
        PairRow::AbsDiff => {
            eidos_frame::abs_diff_packed_luma_pair_row(
                prev_channels,
                current_channels,
                pixels,
                prev,
                current,
                dst,
            );
            prev_channels == current_channels
        }
        PairRow::Exceeds(mode, threshold) => {
            let mode = match mode {
                DifferenceMode::Absolute => eidos_frame::LumaDifferenceMode::Absolute,
                DifferenceMode::CurrentBrighter => eidos_frame::LumaDifferenceMode::CurrentBrighter,
                DifferenceMode::CurrentDarker => eidos_frame::LumaDifferenceMode::CurrentDarker,
            };
            eidos_frame::packed_luma_difference_mask_row(
                prev_channels,
                current_channels,
                pixels,
                mode,
                threshold,
                prev,
                current,
                dst,
            );
            true
        }
    };
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    if ssse3_layouts && eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Ssse3)
    {
        return CvBackendKind::X86Ssse3;
    }
    let _ = ssse3_layouts;
    CvBackendKind::ScalarSpecialized
}

/// Runs `op` over `pixels` pixels of a luma pair stored as `prev_kind` and
/// `current_kind`, starting at pixel `start`, and notes the backend that
/// wrote them. Returns `false`, writing nothing, for pairs that need the
/// per-pixel route.
pub(crate) fn luma_pair_span(
    op: PairRow,
    (prev_kind, prev): (LumaSourceKind, &[u8]),
    (current_kind, current): (LumaSourceKind, &[u8]),
    start: usize,
    pixels: usize,
    dst: &mut [u8],
) -> EidosResult<bool> {
    let end = start.saturating_add(pixels);
    if let (
        LumaSourceKind::PackedColor(prev_channels),
        LumaSourceKind::PackedColor(current_channels),
    ) = (prev_kind, current_kind)
        && !packed_pairs_on_lanes(op)
    {
        let too_short = || EidosError::InvalidFrameDescriptor {
            reason: "motion packed luma row is shorter than its width",
        };
        let prev = prev
            .get(start * prev_channels.bytes_per_pixel()..end * prev_channels.bytes_per_pixel())
            .ok_or_else(too_short)?;
        let current = current
            .get(
                start * current_channels.bytes_per_pixel()
                    ..end * current_channels.bytes_per_pixel(),
            )
            .ok_or_else(too_short)?;
        let backend = packed_pair_scalar_rows(
            op,
            prev_channels,
            current_channels,
            prev,
            current,
            pixels,
            dst,
        );
        note(backend, pixels);
        return Ok(true);
    }
    // A YUYV frame paired with a native luma row (a stored previous luma)
    // keeps its YUYV side on the lanes on every backend.
    let mixed_yuyv = matches!(
        (prev_kind, current_kind),
        (
            LumaSourceKind::Yuyv,
            LumaSourceKind::Native | LumaSourceKind::Nv12
        ) | (
            LumaSourceKind::Native | LumaSourceKind::Nv12,
            LumaSourceKind::Yuyv
        )
    );
    let (prev_slice, current_slice) = if mixed_yuyv {
        (
            LumaSlice::new_mixed(prev_kind, prev, end)?,
            LumaSlice::new_mixed(current_kind, current, end)?,
        )
    } else {
        (
            LumaSlice::new(prev_kind, prev, end)?,
            LumaSlice::new(current_kind, current, end)?,
        )
    };
    if let (Some(prev), Some(current)) = (prev_slice, current_slice) {
        let backend = run_pair_row(op, prev.skip(start), current.skip(start), pixels, dst);
        note(backend, pixels);
        return Ok(true);
    }
    if !matches!(
        (prev_kind, current_kind),
        (LumaSourceKind::Yuyv, LumaSourceKind::Yuyv)
    ) {
        return Ok(false);
    }
    let bytes = start.saturating_mul(2)..end.saturating_mul(2);
    let too_short = || EidosError::InvalidFrameDescriptor {
        reason: "motion YUYV luma row is shorter than its width",
    };
    let prev = prev.get(bytes.clone()).ok_or_else(too_short)?;
    let current = current.get(bytes).ok_or_else(too_short)?;
    let dst = &mut dst[..pixels];
    let backend = match op {
        PairRow::AbsDiff => {
            eidos_frame::grayscale_arithmetic_strided_row(
                eidos_frame::GrayscaleArithmeticMode::AbsDiff,
                None,
                2,
                pixels,
                current,
                prev,
                dst,
            );
            yuyv_arithmetic_backend()
        }
        PairRow::Exceeds(mode, threshold) => {
            difference_yuyv_slices(mode, threshold, prev, current, dst)
        }
    };
    note(backend, pixels);
    Ok(true)
}

/// Runs `op` over pixels `range` of a row pair into `dst`, which holds
/// exactly those pixels.
fn luma_pair_row(
    op: PairRow,
    prev: LumaRow<'_>,
    current: LumaRow<'_>,
    range: core::ops::Range<usize>,
    dst: &mut [u8],
) -> EidosResult<()> {
    if luma_pair_span(
        op,
        (prev.kind(), prev.data()),
        (current.kind(), current.data()),
        range.start,
        range.len(),
        dst,
    )? {
        return Ok(());
    }
    for (x, dst) in range.clone().zip(dst.iter_mut()) {
        let (prev, current) = (prev.value(x)?, current.value(x)?);
        *dst = match op {
            PairRow::AbsDiff => current.abs_diff(prev),
            PairRow::Exceeds(mode, threshold) => {
                0u8.wrapping_sub(u8::from(mode_delta(mode, prev, current) > threshold))
            }
        };
    }
    note(CvBackendKind::Scalar, range.len());
    Ok(())
}

/// Runs `op` over every visible row, or the whole tight planes at once when
/// the automatic Rayon gate keeps the frame serial.
pub(crate) fn luma_pair_rows(
    op: PairRow,
    prev: LumaRows<'_>,
    current: LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
    shape_mismatch: &'static str,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    let dst_shape = dst.plane_shape(0)?;
    if prev.len() != current.len()
        || prev.width() != current.width()
        || prev.len() != dst_shape.height
        || prev.width() != dst_shape.row_bytes
    {
        return Err(EidosError::IncompatibleFrames {
            reason: shape_mismatch,
        });
    }
    let width = prev.width();
    // Tight planes run as whole-row bands, sparing the per-row setup.
    if let (Some(prev_data), Some(current_data)) = (
        prev.contiguous_source_data(),
        current.contiguous_source_data(),
    ) && let Some(mut dst_data) = dst.try_as_contiguous_visible_plane_mut(0)?
    {
        let dst_data = dst_data.data();
        // Pairs of luma planes are light rows: Rayon's per-call cost loses
        // to them at 640x480 (0.5x serial) and ties at 720p. Derived luma
        // pairs keep the shared gate (1.5x faster at 640x480).
        let light = |kind| matches!(kind, LumaSourceKind::Native | LumaSourceKind::Nv12);
        let policy = if light(prev.kind()) && light(current.kind()) {
            eidos_frame::row_execution::auto_policy_with_min_bytes(dst_data.len(), 1024 * 1024)
        } else {
            eidos_frame::row_execution::RowExecutionPolicy::Auto
        };
        return eidos_frame::row_execution::for_each_tight_band_mut(
            dst_data,
            prev.len(),
            width,
            policy,
            eidos_frame::row_execution::RowExecutionWorkHint::Balanced,
            |band, dst| {
                if luma_pair_span(
                    op,
                    (prev.kind(), prev_data),
                    (current.kind(), current_data),
                    band.start * width,
                    band.len() * width,
                    dst,
                )? {
                    return Ok(());
                }
                for (y, dst_row) in band.zip(dst.chunks_exact_mut(width)) {
                    luma_pair_row(op, prev.row(y)?, current.row(y)?, 0..width, dst_row)?;
                }
                Ok(())
            },
        );
    }
    let rows = eidos_frame::row_execution::for_each_visible_row_mut(dst, 0, |y, dst_row| {
        let dst_row = dst_row
            .get_mut(..width)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "motion difference destination row is shorter than visible width",
            })?;
        luma_pair_row(op, prev.row(y)?, current.row(y)?, 0..width, dst_row)
    })?;
    Ok(eidos_frame::row_execution::ExecutionSummary::from(rows))
}

/// Zeroes the destination, then runs `op` over the ROI of each row.
pub(crate) fn luma_pair_roi_rows(
    op: PairRow,
    prev: LumaRows<'_>,
    current: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    roi: eidos_frame::FrameRoi,
) -> EidosResult<()> {
    let x_end = roi.x.saturating_add(roi.width).min(prev.width() as u32) as usize;
    let y_end = roi.y.saturating_add(roi.height).min(prev.len() as u32) as usize;
    let x_start = roi.x.min(prev.width() as u32) as usize;
    let y_start = roi.y.min(prev.len() as u32) as usize;
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        let dst_row = dst_row.data();
        dst_row.fill(0);
        if result.is_err() || y < y_start || y >= y_end {
            return;
        }
        result = prev.row(y).and_then(|prev_row| {
            luma_pair_row(
                op,
                prev_row,
                current.row(y)?,
                x_start..x_end,
                &mut dst_row[x_start..x_end],
            )
        });
    });
    result
}
