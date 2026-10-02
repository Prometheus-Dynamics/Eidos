pub(crate) use super::*;

mod vector;
use vector::box_ring_rows;
pub(crate) use vector::box_ring_vector_route;
pub(crate) use vector::{box_3x3_vector_route_applies, box_blur_rows_3x3_clamp_vector};

pub(crate) fn blur_rows(
    config: BlurConfig,
    src: LumaRows<'_>,
    dst_frame: &mut eidos_core::FrameLease,
    vertical_sums: &mut Vec<u32>,
    horizontal_sums: &mut Vec<u32>,
    horizontal_sums_u16: &mut Vec<u16>,
    horizontal_sums_i16: &mut Vec<i16>,
    horizontal_tags: &mut Vec<usize>,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<CvBackendKind> {
    const SCALAR: CvBackendKind = CvBackendKind::ScalarSpecialized;

    if config.radius == 1 && config.border == BorderMode::Clamp {
        if cfg!(not(any(
            feature = "simd",
            all(
                feature = "x86",
                any(target_arch = "x86", target_arch = "x86_64")
            ),
            all(feature = "neon", target_arch = "aarch64")
        ))) {
            if let Some(dst) = dst_frame.try_as_contiguous_visible_plane_mut(0)? {
                return blur_rows_3x3_clamp_scalar_contiguous(src, dst, luma_ring, luma_tags)
                    .map(|()| SCALAR);
            }
            let mut dst = dst_frame.visible_rows_mut(0)?;
            return blur_rows_3x3_clamp_scalar(src, &mut dst, luma_ring, luma_tags)
                .map(|()| SCALAR);
        }
        let mut dst = dst_frame.visible_rows_mut(0)?;
        if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
            return blur_rows_3x3_clamp_native_u16(src, &mut dst, horizontal_sums_u16);
        }
        return blur_rows_3x3_clamp(src, &mut dst, vertical_sums, horizontal_sums).map(|()| SCALAR);
    }
    if config.radius == 2 && config.border == BorderMode::Clamp {
        vertical_sums.resize(src.width(), 0);
        horizontal_sums.clear();
        // The ring rows note the backend of the pixels they write.
        if box_ring_vector_route() {
            horizontal_sums_u16.clear();
            let mut dst = dst_frame.visible_rows_mut(0)?;
            return box_ring_rows(
                src,
                &mut dst,
                horizontal_sums_i16,
                horizontal_tags,
                luma_ring,
                luma_tags,
            )
            .map(|()| SCALAR);
        }
        if let Some(dst) = dst_frame.try_as_contiguous_visible_plane_mut(0)? {
            return blur_rows_5x5_clamp_contiguous(
                src,
                dst,
                horizontal_sums_u16,
                horizontal_tags,
                luma_ring,
                luma_tags,
            )
            .map(|()| SCALAR);
        }
        let mut dst = dst_frame.visible_rows_mut(0)?;
        return blur_rows_5x5_clamp(
            src,
            &mut dst,
            horizontal_sums_u16,
            horizontal_tags,
            luma_ring,
            luma_tags,
        )
        .map(|()| SCALAR);
    }
    if config.radius == 3 && config.border == BorderMode::Clamp {
        horizontal_sums.clear();
        let mut dst = dst_frame.visible_rows_mut(0)?;
        return blur_rows_7x7_clamp(
            src,
            &mut dst,
            vertical_sums,
            horizontal_sums_u16,
            horizontal_tags,
            luma_ring,
            luma_tags,
        )
        .map(|()| SCALAR);
    }
    let radius = config.radius as i32;
    let width = src.width();
    let height = src.len();
    let diameter = config.radius.saturating_mul(2).saturating_add(1);
    let area = diameter.saturating_mul(diameter).max(1);
    let ring_rows = diameter as usize;
    vertical_sums.resize(width, 0);
    horizontal_sums.resize(width.saturating_mul(ring_rows), 0);
    vertical_sums.fill(0);
    let mut dst = dst_frame.visible_rows_mut(0)?;
    for yy in -radius..=radius {
        add_horizontal_sum_row(
            config.border,
            src,
            width,
            height,
            yy,
            radius,
            diameter,
            ring_rows,
            horizontal_sums,
            vertical_sums,
        )?;
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            *dst = ((vertical_sums[x] + area / 2) / area).min(255) as u8;
        }
        if y + 1 < height
            && let Err(err) = subtract_horizontal_sum_row(
                width,
                y as i32 - radius,
                radius,
                ring_rows,
                horizontal_sums,
                vertical_sums,
            )
            .and_then(|()| {
                add_horizontal_sum_row(
                    config.border,
                    src,
                    width,
                    height,
                    y as i32 + radius + 1,
                    radius,
                    diameter,
                    ring_rows,
                    horizontal_sums,
                    vertical_sums,
                )
            })
        {
            result = Err(err);
        }
    });
    result.map(|()| SCALAR)
}

fn blur_rows_3x3_clamp_scalar_contiguous(
    src: LumaRows<'_>,
    dst: &mut [u8],
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    match src.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            luma_ring.clear();
            luma_tags.clear();
            box_blur_rows_3x3_clamp_scalar_native_contiguous(src, dst, width, height)
        }
        LumaSourceKind::Yuyv | LumaSourceKind::PackedColor(_) => {
            luma_ring.resize(width.saturating_mul(4), 0);
            luma_tags.clear();
            luma_tags.resize(4, usize::MAX);
            box_blur_rows_3x3_clamp_scalar_derived_contiguous(
                src, dst, width, height, luma_ring, luma_tags,
            )
        }
    }
}

fn box_blur_rows_3x3_clamp_scalar_native_contiguous(
    src: LumaRows<'_>,
    dst: &mut [u8],
    width: usize,
    height: usize,
) -> EidosResult<()> {
    let visible_len = width
        .checked_mul(height)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scalar contiguous destination size overflowed",
        })?;
    let dst = dst
        .get_mut(..visible_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scalar contiguous destination is shorter than visible dimensions",
        })?;
    for y in (0..height).step_by(2) {
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        let dst_start = y
            .checked_mul(width)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "box blur scalar contiguous row offset overflowed",
            })?;
        if y + 1 == height {
            let rows = match (src.row(y0), src.row(y1), src.row(y2)) {
                (Ok(row0), Ok(row1), Ok(row2)) => [row0.data(), row1.data(), row2.data()],
                _ => {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "box blur scalar block source row is outside frame data",
                    });
                }
            };
            if rows.iter().any(|row| row.len() < width) {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "box blur scalar block source row is shorter than visible width",
                });
            }
            box_blur_3x3_clamp_scalar_row(rows, &mut dst[dst_start..dst_start + width]);
            continue;
        }
        let y3 = (y + 2).min(height.saturating_sub(1));
        let rows = match (src.row(y0), src.row(y1), src.row(y2), src.row(y3)) {
            (Ok(row0), Ok(row1), Ok(row2), Ok(row3)) => {
                [row0.data(), row1.data(), row2.data(), row3.data()]
            }
            _ => {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "box blur scalar block source row is outside frame data",
                });
            }
        };
        if rows.iter().any(|row| row.len() < width) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "box blur scalar block source row is shorter than visible width",
            });
        }
        let dst_pair = &mut dst[dst_start..dst_start + 2 * width];
        let (dst0, dst1) = dst_pair.split_at_mut(width);
        box_blur_3x3_clamp_scalar_row_pair(rows, dst0, dst1);
    }
    Ok(())
}

fn box_blur_rows_3x3_clamp_scalar_derived_contiguous(
    src: LumaRows<'_>,
    dst: &mut [u8],
    width: usize,
    height: usize,
    luma_ring: &mut [u8],
    luma_tags: &mut [usize],
) -> EidosResult<()> {
    let visible_len = width
        .checked_mul(height)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scalar contiguous destination size overflowed",
        })?;
    let dst = dst
        .get_mut(..visible_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scalar contiguous destination is shorter than visible dimensions",
        })?;
    for y in (0..height).step_by(2) {
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        let dst_start = y
            .checked_mul(width)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "box blur scalar contiguous row offset overflowed",
            })?;
        if y + 1 == height {
            let ys = [y0, y1, y2];
            for yy in ys {
                ensure_derived_luma_ring_row(src, width, yy, luma_ring, luma_tags)?;
            }
            let rows = [
                derived_luma_ring_row(luma_ring, width, ys[0], 4),
                derived_luma_ring_row(luma_ring, width, ys[1], 4),
                derived_luma_ring_row(luma_ring, width, ys[2], 4),
            ];
            box_blur_3x3_clamp_scalar_row(rows, &mut dst[dst_start..dst_start + width]);
            continue;
        }
        let y3 = (y + 2).min(height.saturating_sub(1));
        let ys = [y0, y1, y2, y3];
        for yy in ys {
            ensure_derived_luma_ring_row(src, width, yy, luma_ring, luma_tags)?;
        }
        let rows = [
            derived_luma_ring_row(luma_ring, width, ys[0], 4),
            derived_luma_ring_row(luma_ring, width, ys[1], 4),
            derived_luma_ring_row(luma_ring, width, ys[2], 4),
            derived_luma_ring_row(luma_ring, width, ys[3], 4),
        ];
        let dst_pair = &mut dst[dst_start..dst_start + 2 * width];
        let (dst0, dst1) = dst_pair.split_at_mut(width);
        box_blur_3x3_clamp_scalar_row_pair(rows, dst0, dst1);
    }
    Ok(())
}

fn blur_rows_3x3_clamp_scalar(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    match src.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            luma_ring.resize(width, 0);
            luma_tags.clear();
            box_blur_rows_3x3_clamp_scalar_native(src, dst, width, height, luma_ring)
        }
        LumaSourceKind::Yuyv | LumaSourceKind::PackedColor(_) => {
            luma_ring.resize(width.saturating_mul(5), 0);
            luma_tags.clear();
            luma_tags.resize(4, usize::MAX);
            box_blur_rows_3x3_clamp_scalar_derived(src, dst, width, height, luma_ring, luma_tags)
        }
    }
}

fn box_blur_rows_3x3_clamp_scalar_native(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
    pending_row: &mut [u8],
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        if !y.is_multiple_of(2) {
            dst_row.data()[..width].copy_from_slice(&pending_row[..width]);
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        if y + 1 == height {
            let rows = match (src.row(y0), src.row(y1), src.row(y2)) {
                (Ok(row0), Ok(row1), Ok(row2)) => [row0.data(), row1.data(), row2.data()],
                _ => {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "box blur scalar block source row is outside frame data",
                    });
                    return;
                }
            };
            if rows.iter().any(|row| row.len() < width) {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "box blur scalar block source row is shorter than visible width",
                });
                return;
            }
            box_blur_3x3_clamp_scalar_row(rows, &mut dst_row.data()[..width]);
            return;
        }
        let y3 = (y + 2).min(height.saturating_sub(1));
        let rows = match (src.row(y0), src.row(y1), src.row(y2), src.row(y3)) {
            (Ok(row0), Ok(row1), Ok(row2), Ok(row3)) => {
                [row0.data(), row1.data(), row2.data(), row3.data()]
            }
            _ => {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "box blur scalar block source row is outside frame data",
                });
                return;
            }
        };
        if rows.iter().any(|row| row.len() < width) {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "box blur scalar block source row is shorter than visible width",
            });
            return;
        }
        box_blur_3x3_clamp_scalar_row_pair(
            rows,
            &mut dst_row.data()[..width],
            &mut pending_row[..width],
        );
    });
    result
}

fn box_blur_rows_3x3_clamp_scalar_derived(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    width: usize,
    height: usize,
    luma_ring: &mut [u8],
    luma_tags: &mut [usize],
) -> EidosResult<()> {
    let ring_len = width
        .checked_mul(4)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scalar derived row-ring size overflowed",
        })?;
    let required_len = ring_len
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scalar derived scratch size overflowed",
        })?;
    if luma_ring.len() < required_len {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "box blur scalar derived scratch is shorter than configured dimensions",
        });
    }
    let (row_ring, pending_row) = luma_ring.split_at_mut(ring_len);
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        if !y.is_multiple_of(2) {
            dst_row.data()[..width].copy_from_slice(&pending_row[..width]);
            return;
        }
        let y0 = y.saturating_sub(1);
        let y1 = y;
        let y2 = (y + 1).min(height.saturating_sub(1));
        if y + 1 == height {
            let ys = [y0, y1, y2];
            for yy in ys {
                if let Err(err) = ensure_derived_luma_ring_row(src, width, yy, row_ring, luma_tags)
                {
                    result = Err(err);
                    return;
                }
            }
            let rows = [
                derived_luma_ring_row(row_ring, width, ys[0], 4),
                derived_luma_ring_row(row_ring, width, ys[1], 4),
                derived_luma_ring_row(row_ring, width, ys[2], 4),
            ];
            box_blur_3x3_clamp_scalar_row(rows, &mut dst_row.data()[..width]);
            return;
        }
        let y3 = (y + 2).min(height.saturating_sub(1));
        let ys = [y0, y1, y2, y3];
        for yy in ys {
            if let Err(err) = ensure_derived_luma_ring_row(src, width, yy, row_ring, luma_tags) {
                result = Err(err);
                return;
            }
        }
        let rows = [
            derived_luma_ring_row(row_ring, width, ys[0], 4),
            derived_luma_ring_row(row_ring, width, ys[1], 4),
            derived_luma_ring_row(row_ring, width, ys[2], 4),
            derived_luma_ring_row(row_ring, width, ys[3], 4),
        ];
        box_blur_3x3_clamp_scalar_row_pair(
            rows,
            &mut dst_row.data()[..width],
            &mut pending_row[..width],
        );
    });
    result
}

/// Exact scalar 5x5 clamp box blur for tightly packed destinations.
///
/// Two output rows share four of their six horizontal-sum rows. Retaining a
/// sixth ring row lets the vertical kernel reuse that common sum without
/// overwriting the first row before both outputs have consumed it.
#[allow(clippy::too_many_arguments)]
fn blur_rows_5x5_clamp_contiguous(
    src: LumaRows<'_>,
    dst: &mut [u8],
    horizontal_sums: &mut Vec<u16>,
    horizontal_tags: &mut Vec<usize>,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    const RING_ROWS: usize = 6;
    let width = src.width();
    let height = src.len();
    if width == 0 || height == 0 {
        return Ok(());
    }

    let visible_len = width
        .checked_mul(height)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box 5x5 contiguous destination size overflowed",
        })?;
    let dst = dst
        .get_mut(..visible_len)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box 5x5 contiguous destination is shorter than visible dimensions",
        })?;

    horizontal_sums.resize(width.saturating_mul(RING_ROWS), 0);
    horizontal_tags.clear();
    horizontal_tags.resize(RING_ROWS, usize::MAX);
    if matches!(
        src.kind(),
        LumaSourceKind::Yuyv | LumaSourceKind::PackedColor(_)
    ) {
        luma_ring.resize(width.saturating_mul(RING_ROWS), 0);
        luma_tags.clear();
        luma_tags.resize(RING_ROWS, usize::MAX);
    } else {
        luma_ring.clear();
        luma_tags.clear();
    }

    for y in (0..height).step_by(2) {
        let source_rows = [
            y.saturating_sub(2),
            y.saturating_sub(1),
            y,
            y.saturating_add(1).min(height - 1),
            y.saturating_add(2).min(height - 1),
        ];
        for source_y in source_rows {
            ensure_box_5tap_horizontal_row::<RING_ROWS>(
                src,
                width,
                source_y,
                horizontal_sums,
                horizontal_tags,
                luma_ring,
                luma_tags,
            )?;
        }

        let dst_start = y
            .checked_mul(width)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "box 5x5 contiguous destination row offset overflowed",
            })?;
        if y + 1 == height {
            let rows = source_rows.map(|source_y| {
                let slot = source_y % RING_ROWS;
                &horizontal_sums[slot * width..(slot + 1) * width]
            });
            box_5tap_vertical_row(rows, &mut dst[dst_start..dst_start + width]);
            continue;
        }

        let source_y5 = y.saturating_add(3).min(height - 1);
        ensure_box_5tap_horizontal_row::<RING_ROWS>(
            src,
            width,
            source_y5,
            horizontal_sums,
            horizontal_tags,
            luma_ring,
            luma_tags,
        )?;
        let source_rows = [
            source_rows[0],
            source_rows[1],
            source_rows[2],
            source_rows[3],
            source_rows[4],
            source_y5,
        ];
        let rows = source_rows.map(|source_y| {
            let slot = source_y % RING_ROWS;
            &horizontal_sums[slot * width..(slot + 1) * width]
        });
        let pair_end = dst_start.checked_add(width.saturating_mul(2)).ok_or(
            EidosError::InvalidFrameDescriptor {
                reason: "box 5x5 contiguous destination row-pair end overflowed",
            },
        )?;
        let dst_pair =
            dst.get_mut(dst_start..pair_end)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "box 5x5 contiguous destination row pair is outside buffer",
                })?;
        let (dst0, dst1) = dst_pair.split_at_mut(width);
        box_5tap_vertical_row_pair(rows, dst0, dst1);
    }
    Ok(())
}

/// Exact scalar 5x5 clamp box blur backed by five retained row rings.
///
/// The generic arbitrary-radius implementation deliberately favors simple
/// policy handling.  Radius two is common enough to warrant a fixed kernel:
/// each derived source row is converted to luma once, each horizontal sum is
/// computed once, and the vertical pass consumes five cache-local `u16`
/// rows.  This remains the scalar backend; architecture features can layer
/// wider row kernels over the same facade and scratch layout.
fn blur_rows_5x5_clamp(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    horizontal_sums: &mut Vec<u16>,
    horizontal_tags: &mut Vec<usize>,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    const RING_ROWS: usize = 5;
    let width = src.width();
    let height = src.len();
    if width == 0 || height == 0 {
        return Ok(());
    }

    horizontal_sums.resize(width.saturating_mul(RING_ROWS), 0);
    horizontal_tags.clear();
    horizontal_tags.resize(RING_ROWS, usize::MAX);
    if matches!(
        src.kind(),
        LumaSourceKind::Yuyv | LumaSourceKind::PackedColor(_)
    ) {
        luma_ring.resize(width.saturating_mul(RING_ROWS), 0);
        luma_tags.clear();
        luma_tags.resize(RING_ROWS, usize::MAX);
    } else {
        luma_ring.clear();
        luma_tags.clear();
    }

    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let source_rows = [
            y.saturating_sub(2),
            y.saturating_sub(1),
            y,
            y.saturating_add(1).min(height - 1),
            y.saturating_add(2).min(height - 1),
        ];
        for source_y in source_rows {
            if let Err(err) = ensure_box_5tap_horizontal_row::<RING_ROWS>(
                src,
                width,
                source_y,
                horizontal_sums,
                horizontal_tags,
                luma_ring,
                luma_tags,
            ) {
                result = Err(err);
                return;
            }
        }
        let rows = source_rows.map(|source_y| {
            let slot = source_y % RING_ROWS;
            &horizontal_sums[slot * width..(slot + 1) * width]
        });
        box_5tap_vertical_row(rows, &mut dst_row.data()[..width]);
    });
    result
}

#[allow(clippy::too_many_arguments)]
fn ensure_box_5tap_horizontal_row<const RING_ROWS: usize>(
    src: LumaRows<'_>,
    width: usize,
    y: usize,
    horizontal_sums: &mut [u16],
    horizontal_tags: &mut [usize],
    luma_ring: &mut [u8],
    luma_tags: &mut [usize],
) -> EidosResult<()> {
    let slot = y % RING_ROWS;
    if horizontal_tags.get(slot).copied() == Some(y) {
        return Ok(());
    }
    let start = slot
        .checked_mul(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box 5x5 horizontal scratch offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box 5x5 horizontal scratch end overflowed",
        })?;
    let out = horizontal_sums
        .get_mut(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box 5x5 horizontal scratch row is outside buffer",
        })?;

    match src.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            let row = src.row(y)?;
            horizontal_box_5tap_clamp_row(row.data(), width, out)?;
        }
        LumaSourceKind::Yuyv | LumaSourceKind::PackedColor(_) => {
            ensure_derived_luma_ring_row(src, width, y, luma_ring, luma_tags)?;
            let luma = derived_luma_ring_row(luma_ring, width, y, RING_ROWS);
            horizontal_box_5tap_clamp_row(luma, width, out)?;
        }
    }
    horizontal_tags[slot] = y;
    Ok(())
}

fn horizontal_box_5tap_clamp_row(data: &[u8], width: usize, out: &mut [u16]) -> EidosResult<()> {
    if data.len() < width || out.len() < width {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "box 5x5 source or scratch row is shorter than visible width",
        });
    }
    if width == 0 {
        return Ok(());
    }

    let edge = |x: usize| {
        u16::from(data[x.saturating_sub(2)])
            + u16::from(data[x.saturating_sub(1)])
            + u16::from(data[x])
            + u16::from(data[x.saturating_add(1).min(width - 1)])
            + u16::from(data[x.saturating_add(2).min(width - 1)])
    };
    let left_end = width.min(2);
    for x in 0..left_end {
        out[x] = edge(x);
    }
    let interior_end = width.saturating_sub(2);
    if interior_end > 2 {
        let interior_len = interior_end - 2;
        for (out, ((((left2, left1), center), right1), right2)) in
            out[2..interior_end].iter_mut().zip(
                data[..interior_len]
                    .iter()
                    .zip(data[1..1 + interior_len].iter())
                    .zip(data[2..2 + interior_len].iter())
                    .zip(data[3..3 + interior_len].iter())
                    .zip(data[4..4 + interior_len].iter()),
            )
        {
            *out = u16::from(*left2)
                + u16::from(*left1)
                + u16::from(*center)
                + u16::from(*right1)
                + u16::from(*right2);
        }
    }
    for x in interior_end.max(left_end)..width {
        out[x] = edge(x);
    }
    Ok(())
}

fn box_5tap_vertical_row(rows: [&[u16]; 5], dst: &mut [u8]) {
    for (out, ((((row0, row1), row2), row3), row4)) in dst.iter_mut().zip(
        rows[0]
            .iter()
            .zip(rows[1].iter())
            .zip(rows[2].iter())
            .zip(rows[3].iter())
            .zip(rows[4].iter()),
    ) {
        // Five horizontal sums fit in `u16` (5 * 5 * 255 = 6,375). Keeping
        // the additions narrow matters on baseline x86_64: LLVM can retain
        // eight independent lanes instead of widening every input to `u32`.
        let sum = *row0 + *row1 + *row2 + *row3 + *row4;
        *out = rounded_divide_by_25(sum);
    }
}

fn box_5tap_vertical_row_pair(rows: [&[u16]; 6], dst0: &mut [u8], dst1: &mut [u8]) {
    for (x, (out0, out1)) in dst0.iter_mut().zip(dst1.iter_mut()).enumerate() {
        // Both outputs share the middle four horizontal sums. The common sum
        // reaches 5,100; adding either edge stays below 6,375 and within u16.
        let middle = rows[1][x] + rows[2][x] + rows[3][x] + rows[4][x];
        *out0 = rounded_divide_by_25(rows[0][x] + middle);
        *out1 = rounded_divide_by_25(middle + rows[5][x]);
    }
}

/// Returns `(sum + 12) / 25` for every possible 5x5 byte-pixel sum.
///
/// Writing the reciprocal as a high-half multiply followed by a two-bit shift
/// lets baseline targets lower the vector loop to their native unsigned
/// 16-bit multiply-high instruction. The previous mathematically equivalent
/// `u32` multiply forced lane widening and roughly doubled the vertical-pass
/// instruction count.
#[inline(always)]
fn rounded_divide_by_25(sum: u16) -> u8 {
    let rounded = sum + 12;
    let product_high = ((u32::from(rounded) * 10_486) >> 16) as u16;
    (product_high >> 2) as u8
}

/// Exact scalar 7x7 clamp box blur with seven retained horizontal rows.
///
/// The fixed seven-tap rows are expressed as aligned zip chains so LLVM can
/// vectorize a scalar-feature build. This is faster on large rows than a
/// dependency-chained rolling sum while still retaining only seven `u16`
/// rows and never materializing a full intermediate image.
#[allow(clippy::too_many_arguments)]
fn blur_rows_7x7_clamp(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    vertical_sums: &mut Vec<u32>,
    horizontal_sums: &mut Vec<u16>,
    horizontal_tags: &mut Vec<usize>,
    luma_ring: &mut Vec<u8>,
    luma_tags: &mut Vec<usize>,
) -> EidosResult<()> {
    const RING_ROWS: usize = 7;
    let width = src.width();
    let height = src.len();
    if width == 0 || height == 0 {
        return Ok(());
    }

    vertical_sums.resize(width, 0);
    horizontal_sums.resize(width.saturating_mul(RING_ROWS), 0);
    horizontal_tags.clear();
    horizontal_tags.resize(RING_ROWS, usize::MAX);
    if matches!(
        src.kind(),
        LumaSourceKind::Yuyv | LumaSourceKind::PackedColor(_)
    ) {
        luma_ring.resize(width.saturating_mul(RING_ROWS), 0);
        luma_tags.clear();
        luma_tags.resize(RING_ROWS, usize::MAX);
    } else {
        luma_ring.clear();
        luma_tags.clear();
    }

    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let source_rows = [
            y.saturating_sub(3),
            y.saturating_sub(2),
            y.saturating_sub(1),
            y,
            y.saturating_add(1).min(height - 1),
            y.saturating_add(2).min(height - 1),
            y.saturating_add(3).min(height - 1),
        ];
        for source_y in source_rows {
            if let Err(err) = ensure_box_7tap_horizontal_row(
                src,
                width,
                source_y,
                horizontal_sums,
                horizontal_tags,
                luma_ring,
                luma_tags,
            ) {
                result = Err(err);
                return;
            }
        }
        let rows = source_rows.map(|source_y| box_7tap_ring_row(horizontal_sums, width, source_y));
        box_7tap_output_row(rows, &mut dst_row.data()[..width]);
    });
    result
}

#[allow(clippy::too_many_arguments)]
fn ensure_box_7tap_horizontal_row(
    src: LumaRows<'_>,
    width: usize,
    y: usize,
    horizontal_sums: &mut [u16],
    horizontal_tags: &mut [usize],
    luma_ring: &mut [u8],
    luma_tags: &mut [usize],
) -> EidosResult<()> {
    const RING_ROWS: usize = 7;
    let slot = y % RING_ROWS;
    if horizontal_tags.get(slot).copied() == Some(y) {
        return Ok(());
    }
    let start = slot
        .checked_mul(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box 7x7 horizontal scratch offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box 7x7 horizontal scratch end overflowed",
        })?;
    let out = horizontal_sums
        .get_mut(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box 7x7 horizontal scratch row is outside buffer",
        })?;

    match src.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            let row = src.row(y)?;
            horizontal_box_7tap_clamp_row(row.data(), width, out)?;
        }
        LumaSourceKind::Yuyv | LumaSourceKind::PackedColor(_) => {
            ensure_derived_luma_ring_row(src, width, y, luma_ring, luma_tags)?;
            let luma = derived_luma_ring_row(luma_ring, width, y, RING_ROWS);
            horizontal_box_7tap_clamp_row(luma, width, out)?;
        }
    }
    horizontal_tags[slot] = y;
    Ok(())
}

fn horizontal_box_7tap_clamp_row(data: &[u8], width: usize, out: &mut [u16]) -> EidosResult<()> {
    if data.len() < width || out.len() < width {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "box 7x7 source or scratch row is shorter than visible width",
        });
    }
    if width == 0 {
        return Ok(());
    }

    #[inline(always)]
    fn summed(data: &[u8], width: usize, x: usize) -> u16 {
        u16::from(data[x.saturating_sub(3)])
            + u16::from(data[x.saturating_sub(2)])
            + u16::from(data[x.saturating_sub(1)])
            + u16::from(data[x])
            + u16::from(data[x.saturating_add(1).min(width - 1)])
            + u16::from(data[x.saturating_add(2).min(width - 1)])
            + u16::from(data[x.saturating_add(3).min(width - 1)])
    }

    let left_end = width.min(3);
    for x in 0..left_end {
        out[x] = summed(data, width, x);
    }
    let interior_end = width.saturating_sub(3);
    if interior_end > 3 {
        let interior_len = interior_end - 3;
        for (out, ((((((left3, left2), left1), center), right1), right2), right3)) in
            out[3..interior_end].iter_mut().zip(
                data[..interior_len]
                    .iter()
                    .zip(data[1..1 + interior_len].iter())
                    .zip(data[2..2 + interior_len].iter())
                    .zip(data[3..3 + interior_len].iter())
                    .zip(data[4..4 + interior_len].iter())
                    .zip(data[5..5 + interior_len].iter())
                    .zip(data[6..6 + interior_len].iter()),
            )
        {
            *out = u16::from(*left3)
                + u16::from(*left2)
                + u16::from(*left1)
                + u16::from(*center)
                + u16::from(*right1)
                + u16::from(*right2)
                + u16::from(*right3);
        }
    }
    for x in interior_end.max(left_end)..width {
        out[x] = summed(data, width, x);
    }
    Ok(())
}

#[inline]
fn box_7tap_ring_row(horizontal_sums: &[u16], width: usize, y: usize) -> &[u16] {
    let slot = y % 7;
    &horizontal_sums[slot * width..(slot + 1) * width]
}

fn box_7tap_output_row(rows: [&[u16]; 7], dst: &mut [u8]) {
    for (out, ((((((row0, row1), row2), row3), row4), row5), row6)) in dst.iter_mut().zip(
        rows[0]
            .iter()
            .zip(rows[1].iter())
            .zip(rows[2].iter())
            .zip(rows[3].iter())
            .zip(rows[4].iter())
            .zip(rows[5].iter())
            .zip(rows[6].iter()),
    ) {
        // Seven horizontal sums still fit in `u16` (7 * 7 * 255 = 12,495).
        // Keeping them narrow lets LLVM use a packed unsigned multiply-high
        // instead of widening every lane for the reciprocal division.
        let sum = *row0 + *row1 + *row2 + *row3 + *row4 + *row5 + *row6;
        *out = rounded_divide_by_49(sum);
    }
}

/// Returns `(sum + 24) / 49` for every possible 7x7 byte-pixel sum.
///
/// `2_675 / 2^17` is the exact reciprocal on this bounded domain. Expressing
/// its shift as a high-half `u16` multiply plus one bit keeps the scalar source
/// auto-vectorizable without making this an architecture-specific backend.
#[inline(always)]
fn rounded_divide_by_49(sum: u16) -> u8 {
    let rounded = sum + 24;
    let product_high = ((u32::from(rounded) * 2_675) >> 16) as u16;
    (product_high >> 1) as u8
}

/// Runs the common native 3x3 clamp kernel in cache-local output bands.
///
/// `None` deliberately means "keep the low-memory serial row ring". Derived
/// luma sources stay on that route so this optimization does not materialize a
/// second luma image as a side effect. Each Rayon band owns a three-row
/// horizontal ring and materializes its one-row source halo on entry. Peak
/// transient storage is therefore O(width * workers), never O(width * height).
pub(crate) fn try_blur_rows_3x3_clamp_parallel(
    src: LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
    pool: &eidos_frame::worker_scratch::WorkerScratchPool<Box3x3BandState>,
) -> EidosResult<Option<(ParallelBlurExecution, CvBackendKind)>> {
    #[cfg(feature = "rayon")]
    {
        let width = src.width();
        let height = src.len();
        if !matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12)
            || !rayon_blur_work_is_sufficient(width, height)
        {
            return Ok(None);
        }

        let scratch_len = width
            .checked_mul(3)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "parallel box blur band-ring scratch size overflowed",
            })?;
        let (report, backend) =
            eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
                eidos_frame::row_execution::for_each_visible_row_mut_with_state(
                    dst,
                    0,
                    || crate::scratch_pool::pooled(pool, scratch_len),
                    |state, y, dst_row| {
                        let row_backend = state.write_output_row(src, width, height, y, dst_row)?;
                        eidos_frame::backend_tally::note(row_backend, width);
                        Ok(())
                    },
                )
            });
        let report = report?;
        debug_assert!(report.used_rayon());
        let transient_scratch_bytes = scratch_len
            .saturating_mul(std::mem::size_of::<u16>())
            .saturating_mul(report.worker_threads());
        Ok(Some((
            ParallelBlurExecution {
                report,
                transient_scratch_bytes,
            },
            backend,
        )))
    }

    #[cfg(not(feature = "rayon"))]
    {
        let _ = (src, dst, pool);
        Ok(None)
    }
}

#[cfg_attr(not(feature = "rayon"), allow(dead_code))]
pub(crate) struct Box3x3BandState {
    horizontal_sums: Vec<u16>,
    horizontal_tags: [usize; 3],
}

#[cfg(feature = "rayon")]
impl Box3x3BandState {
    fn new(scratch_len: usize) -> Self {
        Self {
            horizontal_sums: vec![0; scratch_len],
            horizontal_tags: [usize::MAX; 3],
        }
    }

    fn write_output_row(
        &mut self,
        src: LumaRows<'_>,
        width: usize,
        height: usize,
        y: usize,
        dst: &mut [u8],
    ) -> EidosResult<CvBackendKind> {
        let source_rows = [y.saturating_sub(1), y, y.saturating_add(1).min(height - 1)];
        for source_y in source_rows {
            self.ensure_horizontal_row(src, width, source_y)?;
        }

        let row0 = scratch_row_u16(&self.horizontal_sums, width, source_rows[0] % 3)?;
        let row1 = scratch_row_u16(&self.horizontal_sums, width, source_rows[1] % 3)?;
        let row2 = scratch_row_u16(&self.horizontal_sums, width, source_rows[2] % 3)?;
        Ok(box_3tap_vertical_row(row0, row1, row2, dst, width))
    }

    fn ensure_horizontal_row(
        &mut self,
        src: LumaRows<'_>,
        width: usize,
        source_y: usize,
    ) -> EidosResult<()> {
        let slot = source_y % 3;
        if self.horizontal_tags[slot] == source_y {
            return Ok(());
        }
        let row = scratch_row_u16_mut(&mut self.horizontal_sums, width, slot)?;
        horizontal_box_sums_3_native_u16(src, width, source_y, row)?;
        self.horizontal_tags[slot] = source_y;
        Ok(())
    }
}

fn horizontal_box_sums_3_native_u16(
    src: LumaRows<'_>,
    width: usize,
    y: usize,
    sums: &mut [u16],
) -> EidosResult<()> {
    let row = src.row(y)?;
    let data = row
        .data()
        .get(..width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "parallel box blur native row is shorter than its visible width",
        })?;
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if super::neon::box_3tap_horizontal_row_u16(data, width, sums) {
        return Ok(());
    }
    #[cfg(all(
        not(all(feature = "neon", target_arch = "aarch64")),
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ))]
    if super::x86::box_3tap_horizontal_row_u16(data, width, sums) {
        return Ok(());
    }
    #[cfg(feature = "simd")]
    {
        eidos_frame::row_kernels::simd::horizontal_box_3tap_u16(data, sums);
        Ok(())
    }
    #[cfg(not(feature = "simd"))]
    {
        if width == 1 {
            sums[0] = 3 * u16::from(data[0]);
            return Ok(());
        }
        sums[0] = 2 * u16::from(data[0]) + u16::from(data[1]);
        let interior_end = width - 1;
        let mut x = 1usize;
        // Keep the common scalar route free of the loop-carried running-sum
        // dependency. LLVM can auto-vectorize these independent three-tap
        // expressions on baseline targets (SSE2 on x86_64), while the small
        // edge/tail remains completely portable scalar code.
        while x + 3 < interior_end {
            sums[x] = u16::from(data[x - 1]) + u16::from(data[x]) + u16::from(data[x + 1]);
            sums[x + 1] = u16::from(data[x]) + u16::from(data[x + 1]) + u16::from(data[x + 2]);
            sums[x + 2] = u16::from(data[x + 1]) + u16::from(data[x + 2]) + u16::from(data[x + 3]);
            sums[x + 3] = u16::from(data[x + 2]) + u16::from(data[x + 3]) + u16::from(data[x + 4]);
            x += 4;
        }
        while x < interior_end {
            sums[x] = u16::from(data[x - 1]) + u16::from(data[x]) + u16::from(data[x + 1]);
            x += 1;
        }
        sums[width - 1] = u16::from(data[width - 2]) + 2 * u16::from(data[width - 1]);
        Ok(())
    }
}

pub(crate) fn blur_rows_3x3_clamp_native_u16(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    horizontal_sums: &mut Vec<u16>,
) -> EidosResult<CvBackendKind> {
    let width = src.width();
    let height = src.len();
    let mut backend = CvBackendKind::ScalarSpecialized;
    if width == 0 || height == 0 {
        return Ok(backend);
    }
    horizontal_sums.resize(width.saturating_mul(3), 0);

    for logical_y in -1..=1 {
        let slot = horizontal_ring_slot(logical_y, 1, 3)?;
        let row_sums = scratch_row_u16_mut(horizontal_sums, width, slot)?;
        horizontal_box_sums_3_native_u16(src, width, clamp_row(logical_y, height), row_sums)?;
    }

    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        {
            let row0 = match scratch_row_u16(horizontal_sums, width, y % 3) {
                Ok(row) => row,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            let row1 = match scratch_row_u16(horizontal_sums, width, (y + 1) % 3) {
                Ok(row) => row,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            let row2 = match scratch_row_u16(horizontal_sums, width, (y + 2) % 3) {
                Ok(row) => row,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            backend = box_3tap_vertical_row(row0, row1, row2, dst_row.data(), width);
        }
        if y + 1 < height {
            let logical_new_y = y as i32 + 2;
            let slot = match horizontal_ring_slot(y as i32 - 1, 1, 3) {
                Ok(slot) => slot,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            let row_sums = match scratch_row_u16_mut(horizontal_sums, width, slot) {
                Ok(row) => row,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            if let Err(err) = horizontal_box_sums_3_native_u16(
                src,
                width,
                clamp_row(logical_new_y, height),
                row_sums,
            ) {
                result = Err(err);
            }
        }
    });
    result.map(|()| backend)
}

fn box_blur_3x3_clamp_scalar_row(rows: [&[u8]; 3], dst: &mut [u8]) {
    let width = dst.len();
    if width == 0 {
        return;
    }
    dst[0] = box_blur_3x3_clamp_scalar_pixel(rows, 0, 0, usize::from(width > 1));
    const LANES: usize = 16;
    const COLUMNS: usize = LANES + 2;
    let mut x = 1usize;
    while x + LANES < width {
        let top: &[u8; COLUMNS] = (&rows[0][x - 1..x - 1 + COLUMNS])
            .try_into()
            .expect("box top column block");
        let center: &[u8; COLUMNS] = (&rows[1][x - 1..x - 1 + COLUMNS])
            .try_into()
            .expect("box center column block");
        let bottom: &[u8; COLUMNS] = (&rows[2][x - 1..x - 1 + COLUMNS])
            .try_into()
            .expect("box bottom column block");
        let mut columns = [0u16; COLUMNS];
        for lane in 0..COLUMNS {
            columns[lane] =
                u16::from(top[lane]) + u16::from(center[lane]) + u16::from(bottom[lane]);
        }
        let mut output = [0u8; LANES];
        for lane in 0..LANES {
            let sum = columns[lane] + columns[lane + 1] + columns[lane + 2];
            output[lane] = rounded_divide_by_9(sum);
        }
        dst[x..x + LANES].copy_from_slice(&output);
        x += LANES;
    }
    while x < width.saturating_sub(1) {
        dst[x] = box_blur_3x3_clamp_scalar_pixel(rows, x - 1, x, x + 1);
        x += 1;
    }
    if width > 1 {
        let last = width - 1;
        dst[last] = box_blur_3x3_clamp_scalar_pixel(rows, last - 1, last, last);
    }
}

fn box_blur_3x3_clamp_scalar_row_pair(rows: [&[u8]; 4], dst0: &mut [u8], dst1: &mut [u8]) {
    let width = dst0.len().min(dst1.len());
    if width == 0 {
        return;
    }
    dst0[0] =
        box_blur_3x3_clamp_scalar_pixel([rows[0], rows[1], rows[2]], 0, 0, usize::from(width > 1));
    dst1[0] =
        box_blur_3x3_clamp_scalar_pixel([rows[1], rows[2], rows[3]], 0, 0, usize::from(width > 1));
    let interior = width.saturating_sub(2);
    if interior != 0 {
        let row0_left = &rows[0][..interior];
        let row0_center = &rows[0][1..interior + 1];
        let row0_right = &rows[0][2..interior + 2];
        let row1_left = &rows[1][..interior];
        let row1_center = &rows[1][1..interior + 1];
        let row1_right = &rows[1][2..interior + 2];
        let row2_left = &rows[2][..interior];
        let row2_center = &rows[2][1..interior + 1];
        let row2_right = &rows[2][2..interior + 2];
        let row3_left = &rows[3][..interior];
        let row3_center = &rows[3][1..interior + 1];
        let row3_right = &rows[3][2..interior + 2];
        let output0 = &mut dst0[1..interior + 1];
        let output1 = &mut dst1[1..interior + 1];
        for lane in 0..interior {
            let middle_left = u16::from(row1_left[lane]) + u16::from(row2_left[lane]);
            let middle_center = u16::from(row1_center[lane]) + u16::from(row2_center[lane]);
            let middle_right = u16::from(row1_right[lane]) + u16::from(row2_right[lane]);
            let upper_left = u16::from(row0_left[lane]) + middle_left;
            let upper_center = u16::from(row0_center[lane]) + middle_center;
            let upper_right = u16::from(row0_right[lane]) + middle_right;
            let lower_left = middle_left + u16::from(row3_left[lane]);
            let lower_center = middle_center + u16::from(row3_center[lane]);
            let lower_right = middle_right + u16::from(row3_right[lane]);
            output0[lane] = rounded_divide_by_9(upper_left + upper_center + upper_right);
            output1[lane] = rounded_divide_by_9(lower_left + lower_center + lower_right);
        }
    }
    if width > 1 {
        let last = width - 1;
        dst0[last] =
            box_blur_3x3_clamp_scalar_pixel([rows[0], rows[1], rows[2]], last - 1, last, last);
        dst1[last] =
            box_blur_3x3_clamp_scalar_pixel([rows[1], rows[2], rows[3]], last - 1, last, last);
    }
}

#[inline(always)]
fn box_blur_3x3_clamp_scalar_pixel(
    rows: [&[u8]; 3],
    left: usize,
    center: usize,
    right: usize,
) -> u8 {
    let sum = rows
        .iter()
        .flat_map(|row| [row[left], row[center], row[right]])
        .map(u16::from)
        .sum::<u16>();
    rounded_divide_by_9(sum)
}

#[inline(always)]
fn rounded_divide_by_9(sum: u16) -> u8 {
    ((u32::from(sum + 4) * 7_282) >> 16) as u8
}

/// Writes one output row of the 3x3 box and returns the backend that ran.
/// Both vector kernels are eight lanes wide; narrower rows run only their
/// scalar tails.
fn box_3tap_vertical_row(
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    dst: &mut [u8],
    width: usize,
) -> CvBackendKind {
    let vector = |backend| {
        if width >= 8 {
            backend
        } else {
            CvBackendKind::ScalarSpecialized
        }
    };
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if super::neon::box_3tap_vertical_row_u16(row0, row1, row2, dst, width) {
        return vector(CvBackendKind::Neon);
    }
    #[cfg(feature = "simd")]
    {
        eidos_frame::row_kernels::simd::vertical_box_3tap_u16_to_u8(
            &row0[..width],
            &row1[..width],
            &row2[..width],
            &mut dst[..width],
        );
        vector(crate::backend::portable_simd_backend())
    }
    #[cfg(not(feature = "simd"))]
    {
        let _ = vector;
        for (x, dst) in dst.iter_mut().enumerate().take(width) {
            *dst = rounded_divide_by_9(row0[x] + row1[x] + row2[x]);
        }
        CvBackendKind::ScalarSpecialized
    }
}

fn scratch_row_u16(horizontal_sums: &[u16], width: usize, slot: usize) -> EidosResult<&[u16]> {
    let start = slot
        .checked_mul(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur u16 scratch row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur u16 scratch row end overflowed",
        })?;
    horizontal_sums
        .get(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur u16 scratch row is outside buffer",
        })
}

fn scratch_row_u16_mut(
    horizontal_sums: &mut [u16],
    width: usize,
    slot: usize,
) -> EidosResult<&mut [u16]> {
    let start = slot
        .checked_mul(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur u16 scratch row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur u16 scratch row end overflowed",
        })?;
    horizontal_sums
        .get_mut(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur u16 scratch row is outside buffer",
        })
}

pub(crate) fn blur_rows_3x3_clamp(
    src: LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    vertical_sums: &mut Vec<u32>,
    horizontal_sums: &mut Vec<u32>,
) -> EidosResult<()> {
    let width = src.width();
    let height = src.len();
    if width == 0 || height == 0 {
        return Ok(());
    }
    vertical_sums.resize(width, 0);
    horizontal_sums.resize(width.saturating_mul(3), 0);
    vertical_sums.fill(0);

    for logical_y in -1..=1 {
        let slot = horizontal_ring_slot(logical_y, 1, 3)?;
        let row_sums = scratch_row_mut(horizontal_sums, width, slot)?;
        horizontal_box_sums_3_clamp(src, width, clamp_row(logical_y, height), row_sums)?;
        for (sum, row_sum) in vertical_sums.iter_mut().zip(row_sums.iter()) {
            *sum += *row_sum;
        }
    }

    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        for (x, dst) in dst_row.data().iter_mut().enumerate().take(width) {
            *dst = ((vertical_sums[x] + 4) / 9) as u8;
        }
        if y + 1 >= height {
            return;
        }

        let logical_old_y = y as i32 - 1;
        let logical_new_y = y as i32 + 2;
        let slot = match horizontal_ring_slot(logical_old_y, 1, 3) {
            Ok(slot) => slot,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        {
            let row_sums = match scratch_row(horizontal_sums, width, slot) {
                Ok(row) => row,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            for (sum, row_sum) in vertical_sums.iter_mut().zip(row_sums.iter()) {
                *sum -= *row_sum;
            }
        }
        {
            let row_sums = match scratch_row_mut(horizontal_sums, width, slot) {
                Ok(row) => row,
                Err(err) => {
                    result = Err(err);
                    return;
                }
            };
            if let Err(err) =
                horizontal_box_sums_3_clamp(src, width, clamp_row(logical_new_y, height), row_sums)
            {
                result = Err(err);
                return;
            }
            for (sum, row_sum) in vertical_sums.iter_mut().zip(row_sums.iter()) {
                *sum += *row_sum;
            }
        }
    });
    result
}

pub(crate) fn clamp_row(y: i32, height: usize) -> usize {
    y.clamp(0, height.saturating_sub(1) as i32) as usize
}

pub(crate) fn scratch_row(
    horizontal_sums: &[u32],
    width: usize,
    slot: usize,
) -> EidosResult<&[u32]> {
    let start = slot
        .checked_mul(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row end overflowed",
        })?;
    horizontal_sums
        .get(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row is outside buffer",
        })
}

pub(crate) fn scratch_row_mut(
    horizontal_sums: &mut [u32],
    width: usize,
    slot: usize,
) -> EidosResult<&mut [u32]> {
    let start = slot
        .checked_mul(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row end overflowed",
        })?;
    horizontal_sums
        .get_mut(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row is outside buffer",
        })
}

pub(crate) fn horizontal_sum_row_into(
    border: BorderMode,
    src: LumaRows<'_>,
    width: usize,
    height: usize,
    y: i32,
    radius: i32,
    diameter: u32,
    out: &mut [u32],
) -> EidosResult<()> {
    if y >= 0 && y < height as i32 {
        return horizontal_box_sums(border, src, width, height, y, radius, out);
    }
    match border {
        BorderMode::Constant(value) => {
            out.fill(u32::from(value).saturating_mul(diameter));
            Ok(())
        }
        BorderMode::Transparent => {
            out.fill(0);
            Ok(())
        }
        BorderMode::Skip => Err(EidosError::InvalidFrameDescriptor {
            reason: "sample skipped by border policy",
        }),
        BorderMode::Clamp | BorderMode::Mirror | BorderMode::Repeat | BorderMode::Reflect101 => {
            let Some((_, mapped_y)) = border_coord(border, 1, height, 0, y) else {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "source frame has no sampleable rows",
                });
            };
            horizontal_box_sums(border, src, width, height, mapped_y as i32, radius, out)
        }
    }
}

pub(crate) fn add_horizontal_sum_row(
    border: BorderMode,
    src: LumaRows<'_>,
    width: usize,
    height: usize,
    y: i32,
    radius: i32,
    diameter: u32,
    ring_rows: usize,
    horizontal_sums: &mut [u32],
    vertical_sums: &mut [u32],
) -> EidosResult<()> {
    {
        let row = horizontal_ring_row_mut(horizontal_sums, width, y, radius, ring_rows)?;
        horizontal_sum_row_into(border, src, width, height, y, radius, diameter, row)?;
    }
    let row = horizontal_ring_row(horizontal_sums, width, y, radius, ring_rows)?;
    for (sum, row_sum) in vertical_sums.iter_mut().zip(row.iter()) {
        *sum = sum.saturating_add(*row_sum);
    }
    Ok(())
}

pub(crate) fn subtract_horizontal_sum_row(
    width: usize,
    y: i32,
    radius: i32,
    ring_rows: usize,
    horizontal_sums: &mut [u32],
    vertical_sums: &mut [u32],
) -> EidosResult<()> {
    let row = horizontal_ring_row(horizontal_sums, width, y, radius, ring_rows)?;
    for (sum, row_sum) in vertical_sums.iter_mut().zip(row.iter()) {
        *sum = sum.saturating_sub(*row_sum);
    }
    Ok(())
}

pub(crate) fn horizontal_ring_row(
    horizontal_sums: &[u32],
    width: usize,
    y: i32,
    radius: i32,
    ring_rows: usize,
) -> EidosResult<&[u32]> {
    let slot = horizontal_ring_slot(y, radius, ring_rows)?;
    let start = slot
        .checked_mul(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row end overflowed",
        })?;
    horizontal_sums
        .get(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row is outside buffer",
        })
}

pub(crate) fn horizontal_ring_row_mut(
    horizontal_sums: &mut [u32],
    width: usize,
    y: i32,
    radius: i32,
    ring_rows: usize,
) -> EidosResult<&mut [u32]> {
    let slot = horizontal_ring_slot(y, radius, ring_rows)?;
    let start = slot
        .checked_mul(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row offset overflowed",
        })?;
    let end = start
        .checked_add(width)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row end overflowed",
        })?;
    horizontal_sums
        .get_mut(start..end)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row is outside buffer",
        })
}

pub(crate) fn horizontal_ring_slot(y: i32, radius: i32, ring_rows: usize) -> EidosResult<usize> {
    if ring_rows == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "box blur scratch row ring is empty",
        });
    }
    Ok((y + radius).rem_euclid(ring_rows as i32) as usize)
}

#[cfg(feature = "rayon")]
impl crate::scratch_pool::Reusable for Box3x3BandState {
    type Shape = usize;

    fn build(scratch_len: usize) -> Self {
        Self::new(scratch_len)
    }

    fn reset(&mut self, scratch_len: usize) -> bool {
        self.horizontal_tags = [usize::MAX; 3];
        crate::scratch_pool::fits(&self.horizontal_sums, scratch_len)
    }
}

#[cfg(test)]
mod radius_two_tests {
    #[test]
    fn reciprocal_divide_by_9_is_exact_for_every_box_sum() {
        for sum in 0u16..=9 * 255 {
            assert_eq!(u16::from(super::rounded_divide_by_9(sum)), (sum + 4) / 9);
        }
    }

    #[test]
    fn reciprocal_divide_by_25_is_exact_for_every_box_sum() {
        for sum in 0u16..=25 * 255 {
            assert_eq!(u16::from(super::rounded_divide_by_25(sum)), (sum + 12) / 25);
        }
    }

    #[test]
    fn reciprocal_divide_by_49_is_exact_for_every_box_sum() {
        for sum in 0u16..=49 * 255 {
            assert_eq!(u16::from(super::rounded_divide_by_49(sum)), (sum + 24) / 49);
        }
    }
}
