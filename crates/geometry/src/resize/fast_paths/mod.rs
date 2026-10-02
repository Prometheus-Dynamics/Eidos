use super::*;

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
mod vector;
pub(crate) use vector::{HalfRow, half_lanes, linear_double_lanes};
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
mod x86;

/// The row policy for a downscale whose work scales with `source_bytes`
/// rather than its smaller output: Rayon when the automatic gate accepts the
/// source, otherwise [`Auto`], which then weighs the output as before.
///
/// [`Auto`]: eidos_frame::row_execution::RowExecutionPolicy::Auto
fn source_weighted_policy(
    dst_height: usize,
    source_bytes: usize,
    hint: eidos_frame::row_execution::RowExecutionWorkHint,
) -> eidos_frame::row_execution::RowExecutionPolicy {
    use eidos_frame::row_execution::{RowExecutionPolicy, auto_prefers_rayon_with_hint};
    if auto_prefers_rayon_with_hint(dst_height, source_bytes, hint) {
        RowExecutionPolicy::Rayon
    } else {
        RowExecutionPolicy::Auto
    }
}

pub(crate) fn resize_area_half_fast(
    src_rows: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::FrameLease,
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dst_height: usize,
    bpp: usize,
) -> Option<(
    EidosResult<eidos_frame::row_execution::RowExecutionReport>,
    CvBackendKind,
)> {
    if !matches!(bpp, 1 | 3 | 4)
        || src_width != dst_width.saturating_mul(2)
        || src_height != dst_height.saturating_mul(2)
    {
        return None;
    }

    let (result, backend) =
        eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
            eidos_frame::row_execution::for_each_visible_row_mut_with_hint(
                dst,
                0,
                eidos_frame::row_execution::RowExecutionWorkHint::BandwidthBound,
                |dy, dst_row| {
                    let row0 = src_rows
                        .row(dy * 2)
                        .ok_or(EidosError::InvalidFrameDescriptor {
                            reason: "area resize source row is outside frame data",
                        })?;
                    let row1 =
                        src_rows
                            .row(dy * 2 + 1)
                            .ok_or(EidosError::InvalidFrameDescriptor {
                                reason: "area resize source row is outside frame data",
                            })?;
                    let src0 = row0.data();
                    let src1 = row1.data();
                    let src_row_bytes = src_width.saturating_mul(bpp);
                    let dst_row_bytes = dst_width.saturating_mul(bpp);
                    if src0.len() < src_row_bytes
                        || src1.len() < src_row_bytes
                        || dst_row.len() < dst_row_bytes
                    {
                        return Err(EidosError::InvalidFrameDescriptor {
                            reason: "area resize row is shorter than visible width",
                        });
                    }
                    let backend = resize_area_half_row_u8(
                        &src0[..src_row_bytes],
                        &src1[..src_row_bytes],
                        &mut dst_row[..dst_row_bytes],
                        bpp,
                    );
                    eidos_frame::backend_tally::note(backend, dst_width);
                    Ok(())
                },
            )
        });
    Some((result, backend))
}

/// Exact half-pixel bilinear enlargement for a 2x scale in both dimensions.
///
/// For this ratio every interior coefficient is either 1/4 or 3/4. Walking
/// adjacent source pixels directly avoids coordinate maps, indirect gathers,
/// and general fixed-point multiplies. The two truncation stages intentionally
/// match OpenCV `INTER_LINEAR`'s 11-bit u8 implementation.
pub(crate) fn resize_linear_double_fast(
    src_rows: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::FrameLease,
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dst_height: usize,
    bpp: usize,
) -> Option<(
    EidosResult<eidos_frame::row_execution::RowExecutionReport>,
    CvBackendKind,
)> {
    if !matches!(bpp, 1 | 3 | 4)
        || dst_width != src_width.saturating_mul(2)
        || dst_height != src_height.saturating_mul(2)
    {
        return None;
    }

    let result = eidos_frame::row_execution::for_each_visible_row_mut_with_hint(
        dst,
        0,
        eidos_frame::row_execution::RowExecutionWorkHint::ComputeHeavy,
        |dy, dst_row| {
            let (y0, y1, top_multiplier, bottom_multiplier) = if dy == 0 {
                (0, 0, 1, 3)
            } else if dy + 1 == dst_height {
                (src_height - 1, src_height - 1, 3, 1)
            } else {
                let y0 = (dy - 1) / 2;
                if dy & 1 == 1 {
                    (y0, y0 + 1, 3, 1)
                } else {
                    (y0, y0 + 1, 1, 3)
                }
            };
            let row0 = src_rows.row(y0).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "linear-double source row is outside frame data",
            })?;
            let row1 = src_rows.row(y1).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "linear-double source row is outside frame data",
            })?;
            let source_bytes = src_width.saturating_mul(bpp);
            let destination_bytes = dst_width.saturating_mul(bpp);
            if row0.data().len() < source_bytes
                || row1.data().len() < source_bytes
                || dst_row.len() < destination_bytes
            {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "linear-double row is shorter than the visible width",
                });
            }
            let row0 = &row0.data()[..source_bytes];
            let row1 = &row1.data()[..source_bytes];
            let dst_row = &mut dst_row[..destination_bytes];
            match bpp {
                1 => resize_linear_double_row::<1>(
                    row0,
                    row1,
                    dst_row,
                    top_multiplier,
                    bottom_multiplier,
                ),
                3 => resize_linear_double_row::<3>(
                    row0,
                    row1,
                    dst_row,
                    top_multiplier,
                    bottom_multiplier,
                ),
                4 => resize_linear_double_row::<4>(
                    row0,
                    row1,
                    dst_row,
                    top_multiplier,
                    bottom_multiplier,
                ),
                _ => unreachable!("validated linear-double bytes per pixel"),
            }
            Ok(())
        },
    );
    Some((result, CvBackendKind::ScalarSpecialized))
}

/// Serial companion to [`resize_linear_double_fast`] that emits both output
/// rows belonging to one source-row interval in a single pass.
///
/// The general row executor deliberately presents one mutable row at a time so
/// it can safely split work for Rayon. When execution is known to be serial,
/// pairing the rows avoids repeating the horizontal interpolation for the
/// upper and lower quarter-pixel samples. Stride padding remains untouched.
pub(crate) fn resize_linear_double_paired_serial_fast(
    src_rows: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::FrameLease,
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dst_height: usize,
    bpp: usize,
) -> Option<(EidosResult<()>, CvBackendKind)> {
    if !matches!(bpp, 1 | 3 | 4)
        || dst_width != src_width.saturating_mul(2)
        || dst_height != src_height.saturating_mul(2)
    {
        return None;
    }

    let mut backend = CvBackendKind::ScalarSpecialized;
    let result = (|| {
        let destination_bytes = dst_width.saturating_mul(bpp);
        let shape = dst.plane_shape(0)?;
        if shape.height != dst_height
            || shape.row_bytes < destination_bytes
            || shape.stride < destination_bytes
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "linear-double destination layout is incompatible with its dimensions",
            });
        }

        // Materialize owned storage and run Styx's complete writable-layout
        // validation before borrowing the raw plane span below.
        {
            let rows = dst.visible_rows_mut(0)?;
            if rows.len() != dst_height || rows.row_bytes() < destination_bytes {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "linear-double destination rows are shorter than the visible width",
                });
            }
        }

        let required_span = (dst_height - 1)
            .checked_mul(shape.stride)
            .and_then(|prefix| prefix.checked_add(destination_bytes))
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "linear-double destination plane span overflowed",
            })?;
        let mut planes = dst.planes_mut();
        let plane = planes
            .get_mut(0)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "linear-double destination plane is missing",
            })?;
        let actual_len = plane.data().len();
        let data = plane
            .data()
            .get_mut(..required_span)
            .ok_or_else(|| EidosError::InvalidFrameLayout {
                reason: format!(
                    "linear-double destination plane is too small: expected {required_span} bytes, got {actual_len}"
                ),
            })?;

        let first_source = src_rows.row(0).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "linear-double first source row is outside frame data",
        })?;
        let source_bytes = src_width.saturating_mul(bpp);
        if first_source.data().len() < source_bytes {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "linear-double source row is shorter than the visible width",
            });
        }
        let first_source = &first_source.data()[..source_bytes];
        resize_linear_double_row_dispatch(
            first_source,
            first_source,
            &mut data[..destination_bytes],
            1,
            3,
            bpp,
        );

        for source_y in 0..src_height.saturating_sub(1) {
            let row0 = src_rows
                .row(source_y)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "linear-double source row is outside frame data",
                })?;
            let row1 = src_rows
                .row(source_y + 1)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "linear-double source row is outside frame data",
                })?;
            if row0.data().len() < source_bytes || row1.data().len() < source_bytes {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "linear-double source row is shorter than the visible width",
                });
            }

            let upper_y = source_y * 2 + 1;
            let lower_y = upper_y + 1;
            let upper_start = upper_y * shape.stride;
            let lower_start = lower_y * shape.stride;
            let (before_lower, lower_and_after) = data.split_at_mut(lower_start);
            let upper = before_lower
                .get_mut(upper_start..upper_start + destination_bytes)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "linear-double upper destination row is outside frame data",
                })?;
            let lower = lower_and_after.get_mut(..destination_bytes).ok_or(
                EidosError::InvalidFrameDescriptor {
                    reason: "linear-double lower destination row is outside frame data",
                },
            )?;
            backend = resize_linear_double_row_pair_dispatch(
                &row0.data()[..source_bytes],
                &row1.data()[..source_bytes],
                upper,
                lower,
                bpp,
            );
        }

        let last_source =
            src_rows
                .row(src_height - 1)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "linear-double last source row is outside frame data",
                })?;
        if last_source.data().len() < source_bytes {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "linear-double source row is shorter than the visible width",
            });
        }
        let last_start = (dst_height - 1) * shape.stride;
        let last_destination = data
            .get_mut(last_start..last_start + destination_bytes)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "linear-double last destination row is outside frame data",
            })?;
        let last_source = &last_source.data()[..source_bytes];
        resize_linear_double_row_dispatch(last_source, last_source, last_destination, 3, 1, bpp);
        Ok(())
    })();
    Some((result, backend))
}

#[inline]
fn resize_linear_double_row_dispatch(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    top_multiplier: u32,
    bottom_multiplier: u32,
    bpp: usize,
) {
    match bpp {
        1 => resize_linear_double_row::<1>(row0, row1, dst, top_multiplier, bottom_multiplier),
        3 => resize_linear_double_row::<3>(row0, row1, dst, top_multiplier, bottom_multiplier),
        4 => resize_linear_double_row::<4>(row0, row1, dst, top_multiplier, bottom_multiplier),
        _ => unreachable!("validated linear-double bytes per pixel"),
    }
}

#[inline]
fn resize_linear_double_row_pair_dispatch(
    row0: &[u8],
    row1: &[u8],
    upper: &mut [u8],
    lower: &mut [u8],
    bpp: usize,
) -> CvBackendKind {
    match bpp {
        1 => resize_linear_double_row_pair::<1>(row0, row1, upper, lower),
        3 => resize_linear_double_row_pair::<3>(row0, row1, upper, lower),
        4 => resize_linear_double_row_pair::<4>(row0, row1, upper, lower),
        _ => unreachable!("validated linear-double bytes per pixel"),
    }
}

#[inline]
fn resize_linear_double_row<const BPP: usize>(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
    top_multiplier: u32,
    bottom_multiplier: u32,
) {
    match (top_multiplier, bottom_multiplier) {
        (3, 1) => resize_linear_double_row_impl::<BPP, true>(row0, row1, dst),
        (1, 3) => resize_linear_double_row_impl::<BPP, false>(row0, row1, dst),
        _ => unreachable!("linear-double vertical multipliers are one and three"),
    }
}

#[inline]
fn resize_linear_double_row_impl<const BPP: usize, const TOP_THREE: bool>(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
) {
    match BPP {
        1 => resize_linear_double_row_luma::<TOP_THREE>(row0, row1, dst),
        3 => resize_linear_double_row_packed3::<TOP_THREE>(row0, row1, dst),
        4 => resize_linear_double_row_packed4::<TOP_THREE>(row0, row1, dst),
        _ => unreachable!("linear-double row has a validated pixel width"),
    }
}

/// Writes one linear-double row pair and returns the backend: the lanes
/// write the interior where [`linear_double_lanes`] holds, and the first
/// and last output pixels, which only interpolate vertically, stay scalar.
#[inline]
fn resize_linear_double_row_pair<const BPP: usize>(
    row0: &[u8],
    row1: &[u8],
    upper: &mut [u8],
    lower: &mut [u8],
) -> CvBackendKind {
    if linear_double_lanes(BPP) && !row0.is_empty() {
        let backend = vector::linear_double_pair::<BPP>([row0, row1], upper, lower);
        let (last, destination_last) = (row0.len() - BPP, upper.len() - BPP);
        for channel in 0..BPP {
            for (source, destination) in [
                (channel, channel),
                (last + channel, destination_last + channel),
            ] {
                let top = u32::from(row0[source]) * 4;
                let bottom = u32::from(row1[source]) * 4;
                upper[destination] = opencv_linear_2x_vertical::<true>(top, bottom);
                lower[destination] = opencv_linear_2x_vertical::<false>(top, bottom);
            }
        }
        return backend;
    }
    match BPP {
        1 => resize_linear_double_row_pair_luma(row0, row1, upper, lower),
        3 => resize_linear_double_row_pair_packed3(row0, row1, upper, lower),
        4 => resize_linear_double_row_pair_packed4(row0, row1, upper, lower),
        _ => unreachable!("linear-double row pair has a validated pixel width"),
    }
    CvBackendKind::ScalarSpecialized
}

fn resize_linear_double_row_pair_luma(
    row0: &[u8],
    row1: &[u8],
    upper: &mut [u8],
    lower: &mut [u8],
) {
    let source_pixels = row0.len();
    if source_pixels == 0 {
        return;
    }
    let first_top = u32::from(row0[0]) * 4;
    let first_bottom = u32::from(row1[0]) * 4;
    upper[0] = opencv_linear_2x_vertical::<true>(first_top, first_bottom);
    lower[0] = opencv_linear_2x_vertical::<false>(first_top, first_bottom);

    let intervals = source_pixels - 1;
    let block_intervals = intervals / 8 * 8;
    let top_left_blocks = row0[..block_intervals].chunks_exact(8);
    let top_right_blocks = row0[1..1 + block_intervals].chunks_exact(8);
    let bottom_left_blocks = row1[..block_intervals].chunks_exact(8);
    let bottom_right_blocks = row1[1..1 + block_intervals].chunks_exact(8);
    let upper_blocks = upper[1..1 + block_intervals * 2].chunks_exact_mut(16);
    let lower_blocks = lower[1..1 + block_intervals * 2].chunks_exact_mut(16);
    for (((((top_left, top_right), bottom_left), bottom_right), upper_block), lower_block) in
        top_left_blocks
            .zip(top_right_blocks)
            .zip(bottom_left_blocks)
            .zip(bottom_right_blocks)
            .zip(upper_blocks)
            .zip(lower_blocks)
    {
        let top_left: &[u8; 8] = top_left
            .try_into()
            .expect("linear-double pair luma exact top-left block");
        let top_right: &[u8; 8] = top_right
            .try_into()
            .expect("linear-double pair luma exact top-right block");
        let bottom_left: &[u8; 8] = bottom_left
            .try_into()
            .expect("linear-double pair luma exact bottom-left block");
        let bottom_right: &[u8; 8] = bottom_right
            .try_into()
            .expect("linear-double pair luma exact bottom-right block");
        let upper_block: &mut [u8; 16] = upper_block
            .try_into()
            .expect("linear-double pair luma exact upper block");
        let lower_block: &mut [u8; 16] = lower_block
            .try_into()
            .expect("linear-double pair luma exact lower block");
        resize_linear_double_luma8_pair(
            top_left,
            top_right,
            bottom_left,
            bottom_right,
            upper_block,
            lower_block,
        );
    }
    let mut source_x = block_intervals;
    while source_x < intervals {
        let top_left = u32::from(row0[source_x]);
        let top_right = u32::from(row0[source_x + 1]);
        let bottom_left = u32::from(row1[source_x]);
        let bottom_right = u32::from(row1[source_x + 1]);
        let top_first = top_left * 3 + top_right;
        let top_second = top_left + top_right * 3;
        let bottom_first = bottom_left * 3 + bottom_right;
        let bottom_second = bottom_left + bottom_right * 3;
        let first_output = 1 + source_x * 2;
        upper[first_output] = opencv_linear_2x_vertical::<true>(top_first, bottom_first);
        upper[first_output + 1] = opencv_linear_2x_vertical::<true>(top_second, bottom_second);
        lower[first_output] = opencv_linear_2x_vertical::<false>(top_first, bottom_first);
        lower[first_output + 1] = opencv_linear_2x_vertical::<false>(top_second, bottom_second);
        source_x += 1;
    }

    let last = source_pixels - 1;
    let destination_last = source_pixels * 2 - 1;
    let last_top = u32::from(row0[last]) * 4;
    let last_bottom = u32::from(row1[last]) * 4;
    upper[destination_last] = opencv_linear_2x_vertical::<true>(last_top, last_bottom);
    lower[destination_last] = opencv_linear_2x_vertical::<false>(last_top, last_bottom);
}

#[inline(always)]
fn resize_linear_double_luma8_pair(
    top_left: &[u8; 8],
    top_right: &[u8; 8],
    bottom_left: &[u8; 8],
    bottom_right: &[u8; 8],
    upper: &mut [u8; 16],
    lower: &mut [u8; 16],
) {
    for lane in 0..8 {
        let top_left = u16::from(top_left[lane]);
        let top_right = u16::from(top_right[lane]);
        let bottom_left = u16::from(bottom_left[lane]);
        let bottom_right = u16::from(bottom_right[lane]);
        let top_first = top_left * 3 + top_right;
        let top_second = top_left + top_right * 3;
        let bottom_first = bottom_left * 3 + bottom_right;
        let bottom_second = bottom_left + bottom_right * 3;
        let output = lane * 2;
        upper[output] = opencv_linear_2x_vertical_u16::<true>(top_first, bottom_first);
        upper[output + 1] = opencv_linear_2x_vertical_u16::<true>(top_second, bottom_second);
        lower[output] = opencv_linear_2x_vertical_u16::<false>(top_first, bottom_first);
        lower[output + 1] = opencv_linear_2x_vertical_u16::<false>(top_second, bottom_second);
    }
}

#[inline(never)]
fn resize_linear_double_row_pair_packed3(
    row0: &[u8],
    row1: &[u8],
    upper: &mut [u8],
    lower: &mut [u8],
) {
    let source_pixels = row0.len() / 3;
    if source_pixels == 0 {
        return;
    }

    // Re-state the equal visible extents lost at the noinline boundary. Both
    // production callers already guarantee them; slicing checks each once.
    let source_bytes = source_pixels * 3;
    let destination_bytes = source_bytes * 2;
    let row0 = &row0[..source_bytes];
    let row1 = &row1[..source_bytes];
    let upper = &mut upper[..destination_bytes];
    let lower = &mut lower[..destination_bytes];

    let destination_last = destination_bytes - 3;
    let (upper_body, upper_last) = upper.split_at_mut(destination_last);
    let (lower_body, lower_last) = lower.split_at_mut(destination_last);
    let mut top_pixels = row0.chunks_exact(3);
    let mut bottom_pixels = row1.chunks_exact(3);
    let mut top_left =
        load_packed3_pixel_lanes(top_pixels.next().expect("non-empty packed3 top row"));
    let mut bottom_left =
        load_packed3_pixel_lanes(bottom_pixels.next().expect("non-empty packed3 bottom row"));
    let first_top = top_left * 4;
    let first_bottom = bottom_left * 4;
    let upper_first = opencv_linear_2x_vertical_lanes::<true>(first_top, first_bottom);
    let lower_first = opencv_linear_2x_vertical_lanes::<false>(first_top, first_bottom);
    upper_body[..3].copy_from_slice(&upper_first.to_le_bytes()[..3]);
    lower_body[..3].copy_from_slice(&lower_first.to_le_bytes()[..3]);

    for (((top_pixel, bottom_pixel), upper_out), lower_out) in top_pixels
        .zip(bottom_pixels)
        .zip(upper_body[3..].chunks_exact_mut(6))
        .zip(lower_body[3..].chunks_exact_mut(6))
    {
        let top_right = load_packed3_pixel_lanes(top_pixel);
        let bottom_right = load_packed3_pixel_lanes(bottom_pixel);
        let top_first = top_left * 3 + top_right;
        let top_second = top_left + top_right * 3;
        let bottom_first = bottom_left * 3 + bottom_right;
        let bottom_second = bottom_left + bottom_right * 3;
        let upper_first = opencv_linear_2x_vertical_lanes::<true>(top_first, bottom_first);
        let upper_second = opencv_linear_2x_vertical_lanes::<true>(top_second, bottom_second);
        let lower_first = opencv_linear_2x_vertical_lanes::<false>(top_first, bottom_first);
        let lower_second = opencv_linear_2x_vertical_lanes::<false>(top_second, bottom_second);
        let upper_packed = u64::from(upper_first) | (u64::from(upper_second) << 24);
        let lower_packed = u64::from(lower_first) | (u64::from(lower_second) << 24);
        upper_out.copy_from_slice(&upper_packed.to_le_bytes()[..6]);
        lower_out.copy_from_slice(&lower_packed.to_le_bytes()[..6]);
        top_left = top_right;
        bottom_left = bottom_right;
    }

    let last_top = top_left * 4;
    let last_bottom = bottom_left * 4;
    let upper_value = opencv_linear_2x_vertical_lanes::<true>(last_top, last_bottom);
    let lower_value = opencv_linear_2x_vertical_lanes::<false>(last_top, last_bottom);
    upper_last.copy_from_slice(&upper_value.to_le_bytes()[..3]);
    lower_last.copy_from_slice(&lower_value.to_le_bytes()[..3]);
}

#[inline(never)]
fn resize_linear_double_row_pair_packed4(
    row0: &[u8],
    row1: &[u8],
    upper: &mut [u8],
    lower: &mut [u8],
) {
    let source_pixels = row0.len() / 4;
    if source_pixels == 0 {
        return;
    }

    let source_bytes = source_pixels * 4;
    let destination_bytes = source_bytes * 2;
    let row0 = &row0[..source_bytes];
    let row1 = &row1[..source_bytes];
    let upper = &mut upper[..destination_bytes];
    let lower = &mut lower[..destination_bytes];

    let destination_last = destination_bytes - 4;
    let (upper_body, upper_last) = upper.split_at_mut(destination_last);
    let (lower_body, lower_last) = lower.split_at_mut(destination_last);
    let mut top_pixels = row0.chunks_exact(4);
    let mut bottom_pixels = row1.chunks_exact(4);
    let mut top_left = expand_u8x4(load_packed4_pixel(
        top_pixels.next().expect("non-empty packed4 top row"),
    ));
    let mut bottom_left = expand_u8x4(load_packed4_pixel(
        bottom_pixels.next().expect("non-empty packed4 bottom row"),
    ));
    let first_top = top_left * 4;
    let first_bottom = bottom_left * 4;
    let upper_first = opencv_linear_2x_vertical_lanes_packed4::<true>(first_top, first_bottom);
    let lower_first = opencv_linear_2x_vertical_lanes_packed4::<false>(first_top, first_bottom);
    upper_body[..4].copy_from_slice(&upper_first.to_le_bytes());
    lower_body[..4].copy_from_slice(&lower_first.to_le_bytes());

    for (((top_pixel, bottom_pixel), upper_out), lower_out) in top_pixels
        .zip(bottom_pixels)
        .zip(upper_body[4..].chunks_exact_mut(8))
        .zip(lower_body[4..].chunks_exact_mut(8))
    {
        let top_right = expand_u8x4(load_packed4_pixel(top_pixel));
        let bottom_right = expand_u8x4(load_packed4_pixel(bottom_pixel));
        let top_first = top_left * 3 + top_right;
        let top_second = top_left + top_right * 3;
        let bottom_first = bottom_left * 3 + bottom_right;
        let bottom_second = bottom_left + bottom_right * 3;
        let upper_first = opencv_linear_2x_vertical_lanes_packed4::<true>(top_first, bottom_first);
        let upper_second =
            opencv_linear_2x_vertical_lanes_packed4::<true>(top_second, bottom_second);
        let lower_first = opencv_linear_2x_vertical_lanes_packed4::<false>(top_first, bottom_first);
        let lower_second =
            opencv_linear_2x_vertical_lanes_packed4::<false>(top_second, bottom_second);
        let upper_packed = u64::from(upper_first) | (u64::from(upper_second) << 32);
        let lower_packed = u64::from(lower_first) | (u64::from(lower_second) << 32);
        upper_out.copy_from_slice(&upper_packed.to_le_bytes());
        lower_out.copy_from_slice(&lower_packed.to_le_bytes());
        top_left = top_right;
        bottom_left = bottom_right;
    }

    let last_top = top_left * 4;
    let last_bottom = bottom_left * 4;
    let upper_value = opencv_linear_2x_vertical_lanes_packed4::<true>(last_top, last_bottom);
    let lower_value = opencv_linear_2x_vertical_lanes_packed4::<false>(last_top, last_bottom);
    upper_last.copy_from_slice(&upper_value.to_le_bytes());
    lower_last.copy_from_slice(&lower_value.to_le_bytes());
}

fn resize_linear_double_row_luma<const TOP_THREE: bool>(row0: &[u8], row1: &[u8], dst: &mut [u8]) {
    let source_pixels = row0.len();
    if source_pixels == 0 {
        return;
    }
    dst[0] = opencv_linear_2x_vertical::<TOP_THREE>(u32::from(row0[0]) * 4, u32::from(row1[0]) * 4);

    let intervals = source_pixels - 1;
    let mut source_x = 0usize;
    while source_x + 4 <= intervals {
        let top_left = expand_u8x4(u32::from_le_bytes(
            row0[source_x..source_x + 4]
                .try_into()
                .expect("linear-double luma top-left block"),
        ));
        let top_right = expand_u8x4(u32::from_le_bytes(
            row0[source_x + 1..source_x + 5]
                .try_into()
                .expect("linear-double luma top-right block"),
        ));
        let bottom_left = expand_u8x4(u32::from_le_bytes(
            row1[source_x..source_x + 4]
                .try_into()
                .expect("linear-double luma bottom-left block"),
        ));
        let bottom_right = expand_u8x4(u32::from_le_bytes(
            row1[source_x + 1..source_x + 5]
                .try_into()
                .expect("linear-double luma bottom-right block"),
        ));
        let first = opencv_linear_2x_vertical_lanes::<TOP_THREE>(
            top_left * 3 + top_right,
            bottom_left * 3 + bottom_right,
        );
        let second = opencv_linear_2x_vertical_lanes::<TOP_THREE>(
            top_left + top_right * 3,
            bottom_left + bottom_right * 3,
        );
        let interleaved = expand_u8x4(first) | (expand_u8x4(second) << 8);
        let output = 1 + source_x * 2;
        dst[output..output + 8].copy_from_slice(&interleaved.to_le_bytes());
        source_x += 4;
    }
    while source_x < intervals {
        let first_output = 1 + source_x * 2;
        dst[first_output] = opencv_linear_2x_vertical::<TOP_THREE>(
            u32::from(row0[source_x]) * 3 + u32::from(row0[source_x + 1]),
            u32::from(row1[source_x]) * 3 + u32::from(row1[source_x + 1]),
        );
        dst[first_output + 1] = opencv_linear_2x_vertical::<TOP_THREE>(
            u32::from(row0[source_x]) + u32::from(row0[source_x + 1]) * 3,
            u32::from(row1[source_x]) + u32::from(row1[source_x + 1]) * 3,
        );
        source_x += 1;
    }

    let destination_last = source_pixels * 2 - 1;
    dst[destination_last] = opencv_linear_2x_vertical::<TOP_THREE>(
        u32::from(row0[source_pixels - 1]) * 4,
        u32::from(row1[source_pixels - 1]) * 4,
    );
}

fn resize_linear_double_row_packed3<const TOP_THREE: bool>(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
) {
    let source_pixels = row0.len() / 3;
    if source_pixels == 0 {
        return;
    }
    let first = opencv_linear_2x_vertical_lanes::<TOP_THREE>(
        load_packed3_lanes(row0, 0) * 4,
        load_packed3_lanes(row1, 0) * 4,
    );
    dst[..3].copy_from_slice(&first.to_le_bytes()[..3]);

    for source_x in 0..source_pixels.saturating_sub(1) {
        let top_left = load_packed3_lanes(row0, source_x);
        let top_right = load_packed3_lanes(row0, source_x + 1);
        let bottom_left = load_packed3_lanes(row1, source_x);
        let bottom_right = load_packed3_lanes(row1, source_x + 1);
        let first = opencv_linear_2x_vertical_lanes::<TOP_THREE>(
            top_left * 3 + top_right,
            bottom_left * 3 + bottom_right,
        );
        let second = opencv_linear_2x_vertical_lanes::<TOP_THREE>(
            top_left + top_right * 3,
            bottom_left + bottom_right * 3,
        );
        let packed = u64::from(first) | (u64::from(second) << 24);
        let output = (source_x * 2 + 1) * 3;
        dst[output..output + 6].copy_from_slice(&packed.to_le_bytes()[..6]);
    }

    let source_last = source_pixels - 1;
    let destination_last = (source_pixels * 2 - 1) * 3;
    let last = opencv_linear_2x_vertical_lanes::<TOP_THREE>(
        load_packed3_lanes(row0, source_last) * 4,
        load_packed3_lanes(row1, source_last) * 4,
    );
    dst[destination_last..destination_last + 3].copy_from_slice(&last.to_le_bytes()[..3]);
}

fn resize_linear_double_row_packed4<const TOP_THREE: bool>(
    row0: &[u8],
    row1: &[u8],
    dst: &mut [u8],
) {
    let source_pixels = row0.len() / 4;
    if source_pixels == 0 {
        return;
    }
    let first = opencv_linear_2x_vertical_lanes::<TOP_THREE>(
        expand_u8x4(load_packed4(row0, 0)) * 4,
        expand_u8x4(load_packed4(row1, 0)) * 4,
    );
    dst[..4].copy_from_slice(&first.to_le_bytes());

    for source_x in 0..source_pixels.saturating_sub(1) {
        let top_left = expand_u8x4(load_packed4(row0, source_x));
        let top_right = expand_u8x4(load_packed4(row0, source_x + 1));
        let bottom_left = expand_u8x4(load_packed4(row1, source_x));
        let bottom_right = expand_u8x4(load_packed4(row1, source_x + 1));
        let first = opencv_linear_2x_vertical_lanes::<TOP_THREE>(
            top_left * 3 + top_right,
            bottom_left * 3 + bottom_right,
        );
        let second = opencv_linear_2x_vertical_lanes::<TOP_THREE>(
            top_left + top_right * 3,
            bottom_left + bottom_right * 3,
        );
        let packed = u64::from(first) | (u64::from(second) << 32);
        let output = (source_x * 2 + 1) * 4;
        dst[output..output + 8].copy_from_slice(&packed.to_le_bytes());
    }

    let source_last = source_pixels - 1;
    let destination_last = (source_pixels * 2 - 1) * 4;
    let last = opencv_linear_2x_vertical_lanes::<TOP_THREE>(
        expand_u8x4(load_packed4(row0, source_last)) * 4,
        expand_u8x4(load_packed4(row1, source_last)) * 4,
    );
    dst[destination_last..destination_last + 4].copy_from_slice(&last.to_le_bytes());
}

#[inline(always)]
fn opencv_linear_2x_vertical<const TOP_THREE: bool>(top_sum: u32, bottom_sum: u32) -> u8 {
    let sum = if TOP_THREE {
        ((top_sum * 3) >> 2) + (bottom_sum >> 2)
    } else {
        (top_sum >> 2) + ((bottom_sum * 3) >> 2)
    };
    ((sum + 2) >> 2) as u8
}

#[inline(always)]
fn opencv_linear_2x_vertical_u16<const TOP_THREE: bool>(top_sum: u16, bottom_sum: u16) -> u8 {
    let sum = if TOP_THREE {
        ((top_sum * 3) >> 2) + (bottom_sum >> 2)
    } else {
        (top_sum >> 2) + ((bottom_sum * 3) >> 2)
    };
    ((sum + 2) >> 2) as u8
}

#[inline(always)]
fn opencv_linear_2x_vertical_lanes<const TOP_THREE: bool>(top_sum: u64, bottom_sum: u64) -> u32 {
    const CLEAR_LOW_TWO_LANES: u64 = 0xfffc_fffc_fffc_fffc;
    const ROUND_LANES: u64 = 0x0002_0002_0002_0002;
    const BYTE_LANES: u64 = 0x00ff_00ff_00ff_00ff;
    let (top, bottom) = if TOP_THREE {
        (
            ((top_sum * 3) & CLEAR_LOW_TWO_LANES) >> 2,
            (bottom_sum & CLEAR_LOW_TWO_LANES) >> 2,
        )
    } else {
        (
            (top_sum & CLEAR_LOW_TWO_LANES) >> 2,
            ((bottom_sum * 3) & CLEAR_LOW_TWO_LANES) >> 2,
        )
    };
    let lanes = (((top + bottom + ROUND_LANES) & CLEAR_LOW_TWO_LANES) >> 2) & BYTE_LANES;
    ((lanes & 0xff)
        | ((lanes >> 8) & 0xff00)
        | ((lanes >> 16) & 0x00ff_0000)
        | ((lanes >> 24) & 0xff00_0000)) as u32
}

#[inline(always)]
fn opencv_linear_2x_vertical_lanes_packed4<const TOP_THREE: bool>(
    top_sum: u64,
    bottom_sum: u64,
) -> u32 {
    const CLEAR_LOW_TWO_LANES: u64 = 0xfffc_fffc_fffc_fffc;
    const ROUND_LANES: u64 = 0x0002_0002_0002_0002;
    const BYTE_LANES: u64 = 0x00ff_00ff_00ff_00ff;
    const PAIRED_BYTES: u64 = 0x0000_ffff_0000_ffff;
    let (top, bottom) = if TOP_THREE {
        (
            ((top_sum * 3) & CLEAR_LOW_TWO_LANES) >> 2,
            (bottom_sum & CLEAR_LOW_TWO_LANES) >> 2,
        )
    } else {
        (
            (top_sum & CLEAR_LOW_TWO_LANES) >> 2,
            ((bottom_sum * 3) & CLEAR_LOW_TWO_LANES) >> 2,
        )
    };
    let lanes = (((top + bottom + ROUND_LANES) & CLEAR_LOW_TWO_LANES) >> 2) & BYTE_LANES;
    let pairs = (lanes | (lanes >> 8)) & PAIRED_BYTES;
    (pairs | (pairs >> 16)) as u32
}

#[inline(always)]
fn expand_u8x4(value: u32) -> u64 {
    let value = u64::from(value);
    (value & 0xff)
        | ((value & 0xff00) << 8)
        | ((value & 0x00ff_0000) << 16)
        | ((value & 0xff00_0000) << 24)
}

#[inline(always)]
fn load_packed3_lanes(row: &[u8], pixel: usize) -> u64 {
    let offset = pixel * 3;
    if let Some(bytes) = row.get(offset..offset + 4) {
        let value = u32::from_le_bytes(
            bytes
                .try_into()
                .expect("linear-double packed3 overlapping pixel"),
        ) & 0x00ff_ffff;
        expand_u8x4(value)
    } else {
        u64::from(row[offset])
            | (u64::from(row[offset + 1]) << 16)
            | (u64::from(row[offset + 2]) << 32)
    }
}

#[inline(always)]
fn load_packed3_pixel_lanes(pixel: &[u8]) -> u64 {
    debug_assert_eq!(pixel.len(), 3);
    u64::from(pixel[0]) | (u64::from(pixel[1]) << 16) | (u64::from(pixel[2]) << 32)
}

#[inline(always)]
fn load_packed4(row: &[u8], pixel: usize) -> u32 {
    let offset = pixel * 4;
    u32::from_le_bytes(
        row[offset..offset + 4]
            .try_into()
            .expect("linear-double packed4 pixel"),
    )
}

#[inline(always)]
fn load_packed4_pixel(pixel: &[u8]) -> u32 {
    u32::from_le_bytes(pixel.try_into().expect("linear-double packed4 exact pixel"))
}

/// Exact 4x4 area reduction for the common quarter-size pyramid step.
///
/// Keeping this behind the normal area-resize facade avoids per-output-pixel
/// source-row lookup and dynamic kernel loops while preserving the generic
/// integer-ratio fallback for every other scale.
pub(crate) fn resize_area_quarter_fast(
    src_rows: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::FrameLease,
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dst_height: usize,
    bpp: usize,
) -> Option<(
    EidosResult<eidos_frame::row_execution::RowExecutionReport>,
    CvBackendKind,
)> {
    if !matches!(bpp, 1 | 3 | 4)
        || src_width != dst_width.saturating_mul(4)
        || src_height != dst_height.saturating_mul(4)
    {
        return None;
    }

    let result = eidos_frame::row_execution::for_each_visible_row_mut_with_hint(
        dst,
        0,
        eidos_frame::row_execution::RowExecutionWorkHint::ComputeHeavy,
        |dy, dst_row| {
            let row0 = src_rows
                .row(dy * 4)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "area resize source row is outside frame data",
                })?;
            let row1 = src_rows
                .row(dy * 4 + 1)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "area resize source row is outside frame data",
                })?;
            let row2 = src_rows
                .row(dy * 4 + 2)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "area resize source row is outside frame data",
                })?;
            let row3 = src_rows
                .row(dy * 4 + 3)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "area resize source row is outside frame data",
                })?;
            let src_row_bytes = src_width.saturating_mul(bpp);
            let dst_row_bytes = dst_width.saturating_mul(bpp);
            if row0.data().len() < src_row_bytes
                || row1.data().len() < src_row_bytes
                || row2.data().len() < src_row_bytes
                || row3.data().len() < src_row_bytes
                || dst_row.len() < dst_row_bytes
            {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "area resize row is shorter than visible width",
                });
            }
            let rows = [
                &row0.data()[..src_row_bytes],
                &row1.data()[..src_row_bytes],
                &row2.data()[..src_row_bytes],
                &row3.data()[..src_row_bytes],
            ];
            match bpp {
                1 => resize_area_quarter_row::<1>(rows, &mut dst_row[..dst_row_bytes]),
                3 => resize_area_quarter_row::<3>(rows, &mut dst_row[..dst_row_bytes]),
                4 => resize_area_quarter_row::<4>(rows, &mut dst_row[..dst_row_bytes]),
                _ => unreachable!("validated quarter-area bytes per pixel"),
            }
            Ok(())
        },
    );
    Some((result, CvBackendKind::ScalarSpecialized))
}

#[inline]
fn resize_area_quarter_row<const BPP: usize>(rows: [&[u8]; 4], dst: &mut [u8]) {
    let source_pixels = 4 * BPP;
    for ((((src0, src1), src2), src3), output) in rows[0]
        .chunks_exact(source_pixels)
        .zip(rows[1].chunks_exact(source_pixels))
        .zip(rows[2].chunks_exact(source_pixels))
        .zip(rows[3].chunks_exact(source_pixels))
        .zip(dst.chunks_exact_mut(BPP))
    {
        for channel in 0..BPP {
            let sum = u16::from(src0[channel])
                + u16::from(src0[BPP + channel])
                + u16::from(src0[2 * BPP + channel])
                + u16::from(src0[3 * BPP + channel])
                + u16::from(src1[channel])
                + u16::from(src1[BPP + channel])
                + u16::from(src1[2 * BPP + channel])
                + u16::from(src1[3 * BPP + channel])
                + u16::from(src2[channel])
                + u16::from(src2[BPP + channel])
                + u16::from(src2[2 * BPP + channel])
                + u16::from(src2[3 * BPP + channel])
                + u16::from(src3[channel])
                + u16::from(src3[BPP + channel])
                + u16::from(src3[2 * BPP + channel])
                + u16::from(src3[3 * BPP + channel]);
            output[channel] = ((sum + 8) >> 4) as u8;
        }
    }
}

pub(crate) fn resize_nearest_integer_downscale_fast(
    src_rows: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::FrameLease,
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dst_height: usize,
    bpp: usize,
) -> Option<(
    EidosResult<eidos_frame::row_execution::RowExecutionReport>,
    CvBackendKind,
)> {
    if !matches!(bpp, 1 | 3 | 4) || dst_width == 0 || dst_height == 0 {
        return None;
    }
    let factor_x = src_width / dst_width;
    let factor_y = src_height / dst_height;
    if factor_x < 2
        || factor_y < 2
        || src_width != dst_width.saturating_mul(factor_x)
        || src_height != dst_height.saturating_mul(factor_y)
    {
        return None;
    }

    let hint = eidos_frame::row_execution::RowExecutionWorkHint::BandwidthBound;
    let policy = source_weighted_policy(dst_height, src_width * bpp * src_height, hint);
    let (result, backend) =
        eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
            eidos_frame::row_execution::for_each_visible_row_mut_with_policy_and_hint(
                dst,
                0,
                policy,
                hint,
                |dy, dst_row| {
                    let src_row = src_rows.row(dy * factor_y).ok_or(
                        EidosError::InvalidFrameDescriptor {
                            reason: "nearest integer downscale source row is outside frame data",
                        },
                    )?;
                    let src = src_row.data();
                    let needed_src = src_width.saturating_mul(bpp);
                    let needed_dst = dst_width.saturating_mul(bpp);
                    if src.len() < needed_src || dst_row.len() < needed_dst {
                        return Err(EidosError::InvalidFrameDescriptor {
                            reason: "nearest integer downscale row is shorter than visible width",
                        });
                    }
                    let backend = resize_nearest_integer_row(
                        &src[..needed_src],
                        &mut dst_row[..needed_dst],
                        factor_x,
                        bpp,
                    );
                    eidos_frame::backend_tally::note(backend, dst_width);
                    Ok(())
                },
            )
        });
    Some((result, backend))
}

/// Fast path for exact integer nearest-neighbor enlargement.
///
/// The generic resizer intentionally handles every rational scale through
/// checked coordinate mapping. Exact integer enlargement can instead expand
/// source pixels directly, avoiding division and fallible per-pixel copies.
/// Rows remain independent, so the shared executor can still select serial or
/// Rayon operation without changing the public facade.
pub(crate) fn resize_nearest_integer_upscale_fast(
    src_rows: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::FrameLease,
    src_width: usize,
    src_height: usize,
    dst_width: usize,
    dst_height: usize,
    bpp: usize,
) -> Option<(
    EidosResult<eidos_frame::row_execution::RowExecutionReport>,
    CvBackendKind,
)> {
    if !matches!(bpp, 1 | 3 | 4) || src_width == 0 || src_height == 0 {
        return None;
    }
    let factor_x = dst_width / src_width;
    let factor_y = dst_height / src_height;
    if factor_x < 2
        || factor_y < 2
        || dst_width != src_width.saturating_mul(factor_x)
        || dst_height != src_height.saturating_mul(factor_y)
    {
        return None;
    }

    let result = eidos_frame::row_execution::for_each_visible_row_mut_with_hint(
        dst,
        0,
        eidos_frame::row_execution::RowExecutionWorkHint::BandwidthBound,
        |dy, dst_row| {
            let src_row =
                src_rows
                    .row(dy / factor_y)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "nearest integer upscale source row is outside frame data",
                    })?;
            let needed_src = src_width.saturating_mul(bpp);
            let needed_dst = dst_width.saturating_mul(bpp);
            if src_row.data().len() < needed_src || dst_row.len() < needed_dst {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "nearest integer upscale row is shorter than visible width",
                });
            }
            resize_nearest_integer_upscale_row(
                &src_row.data()[..needed_src],
                &mut dst_row[..needed_dst],
                factor_x,
                bpp,
            );
            Ok(())
        },
    );
    Some((result, CvBackendKind::ScalarSpecialized))
}

fn resize_nearest_half_row_u8(src: &[u8], dst: &mut [u8]) -> CvBackendKind {
    let (written, vector_backend) = vector_resize_nearest_half_row_u8(src, dst);
    if written == dst.len() {
        return vector_backend;
    }
    resize_nearest_half_row_u8_scalar(&src[written * 2..], &mut dst[written..]);
    if written == 0 {
        CvBackendKind::ScalarSpecialized
    } else {
        vector_backend
    }
}

fn resize_area_half_row_u8(row0: &[u8], row1: &[u8], dst: &mut [u8], bpp: usize) -> CvBackendKind {
    if bpp == 3 && half_lanes(HalfRow::AreaPacked3) {
        return vector::area_half_row_packed3([row0, row1], dst);
    }
    if bpp == 4 && half_lanes(HalfRow::AreaPacked4) {
        return vector::area_half_row_packed4([row0, row1], dst);
    }
    if bpp == 1 && half_lanes(HalfRow::AreaLuma) {
        return vector::area_half_row_luma([row0, row1], dst);
    }
    if bpp == 1 {
        let (written, vector_backend) = vector_resize_area_half_row_u8(row0, row1, dst);
        if written == dst.len() {
            return vector_backend;
        }
        resize_area_half_row_u8_scalar(
            &row0[written * 2..],
            &row1[written * 2..],
            &mut dst[written..],
        );
        if written != 0 {
            return vector_backend;
        }
    } else {
        resize_area_half_row_packed_scalar(row0, row1, dst, bpp);
    }
    CvBackendKind::ScalarSpecialized
}

fn resize_nearest_half_row_packed4(src: &[u8], dst: &mut [u8]) -> CvBackendKind {
    let (written_pixels, vector_backend) = vector_resize_nearest_half_row_packed4(src, dst);
    if written_pixels * 4 == dst.len() {
        return vector_backend;
    }
    resize_nearest_half_row_packed4_scalar(
        &src[written_pixels * 8..],
        &mut dst[written_pixels * 4..],
    );
    if written_pixels == 0 {
        CvBackendKind::ScalarSpecialized
    } else {
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        {
            return CvBackendKind::Neon;
        }
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        {
            return CvBackendKind::X86Sse2;
        }
        #[allow(unreachable_code)]
        CvBackendKind::ScalarSpecialized
    }
}

fn resize_nearest_half_row_rgb3(src: &[u8], dst: &mut [u8]) -> CvBackendKind {
    // NEON keeps its own row, whose `vuzp1` picks even lanes in registers;
    // the shared lanes pick them through a stack round trip.
    let (written_pixels, vector_backend) = vector_resize_nearest_half_row_rgb3(src, dst);
    if written_pixels * 3 == dst.len() {
        return vector_backend;
    }
    if written_pixels == 0 && half_lanes(HalfRow::NearestPacked3) {
        return vector::nearest_half_row_packed3(src, dst);
    }
    resize_nearest_half_row_rgb3_scalar(&src[written_pixels * 6..], &mut dst[written_pixels * 3..]);
    if written_pixels == 0 {
        CvBackendKind::ScalarSpecialized
    } else {
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        {
            return CvBackendKind::Neon;
        }
        #[allow(unreachable_code)]
        CvBackendKind::ScalarSpecialized
    }
}

fn vector_resize_area_half_row_u8(
    _row0: &[u8],
    _row1: &[u8],
    _dst: &mut [u8],
) -> (usize, CvBackendKind) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        let written = neon::resize_area_half_row_u8(_row0, _row1, _dst);
        if written != 0 {
            return (written, CvBackendKind::Neon);
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        let written = x86::resize_area_half_row_u8(_row0, _row1, _dst);
        if written != 0 {
            return (written, CvBackendKind::X86Sse2);
        }
    }
    #[cfg(feature = "simd")]
    if eidos_frame::row_kernels::simd::is_hardware_accelerated() {
        let written =
            eidos_frame::row_kernels::simd::downscale_area_half_u8_prefix(_row0, _row1, _dst);
        if written != 0 {
            return (written, CvBackendKind::PortableSimd);
        }
    }
    #[allow(unreachable_code)]
    (0, CvBackendKind::ScalarSpecialized)
}

fn vector_resize_nearest_half_row_u8(_src: &[u8], _dst: &mut [u8]) -> (usize, CvBackendKind) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        let written = neon::resize_nearest_half_row_u8(_src, _dst);
        if written != 0 {
            return (written, CvBackendKind::Neon);
        }
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        let written = x86::resize_nearest_half_row_u8(_src, _dst);
        if written != 0 {
            return (written, CvBackendKind::X86Sse2);
        }
    }
    #[cfg(feature = "simd")]
    if eidos_frame::row_kernels::simd::is_hardware_accelerated() {
        let written = eidos_frame::row_kernels::simd::downscale_nearest_half_u8_prefix(_src, _dst);
        if written != 0 {
            return (written, CvBackendKind::PortableSimd);
        }
    }
    #[allow(unreachable_code)]
    (0, CvBackendKind::ScalarSpecialized)
}

fn vector_resize_nearest_half_row_packed4(_src: &[u8], _dst: &mut [u8]) -> (usize, CvBackendKind) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        return (
            neon::resize_nearest_half_row_packed4(_src, _dst),
            CvBackendKind::Neon,
        );
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    {
        return (
            x86::resize_nearest_half_row_packed4(_src, _dst),
            CvBackendKind::X86Sse2,
        );
    }
    #[allow(unreachable_code)]
    (0, CvBackendKind::ScalarSpecialized)
}

fn vector_resize_nearest_half_row_rgb3(_src: &[u8], _dst: &mut [u8]) -> (usize, CvBackendKind) {
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    {
        return (
            neon::resize_nearest_half_row_rgb3(_src, _dst),
            CvBackendKind::Neon,
        );
    }
    #[allow(unreachable_code)]
    (0, CvBackendKind::ScalarSpecialized)
}

fn resize_nearest_half_row_u8_scalar(src: &[u8], dst: &mut [u8]) {
    for (dx, out) in dst.iter_mut().enumerate() {
        *out = src[dx * 2];
    }
}

fn resize_nearest_integer_row(
    src: &[u8],
    dst: &mut [u8],
    factor_x: usize,
    bpp: usize,
) -> CvBackendKind {
    if factor_x == 2 {
        return match bpp {
            1 => resize_nearest_half_row_u8(src, dst),
            3 => resize_nearest_half_row_rgb3(src, dst),
            4 => resize_nearest_half_row_packed4(src, dst),
            _ => CvBackendKind::ScalarSpecialized,
        };
    }
    if bpp == 1 && factor_x == 4 && half_lanes(HalfRow::NearestQuarterLuma) {
        return vector::nearest_quarter_row_luma(src, dst);
    }
    match bpp {
        1 => resize_nearest_integer_row_u8_scalar(src, dst, factor_x),
        3 => resize_nearest_integer_row_packed3_scalar(src, dst, factor_x),
        4 if factor_x == 4 => resize_nearest_quarter_row_packed4_scalar(src, dst),
        4 => resize_nearest_integer_row_packed4_scalar(src, dst, factor_x),
        _ => {}
    }
    CvBackendKind::ScalarSpecialized
}

#[inline(always)]
fn resize_nearest_integer_row_u8_scalar(src: &[u8], dst: &mut [u8], factor_x: usize) {
    for (dx, out) in dst.iter_mut().enumerate() {
        *out = src[dx * factor_x];
    }
}

#[inline(always)]
fn resize_nearest_integer_row_packed3_scalar(src: &[u8], dst: &mut [u8], factor_x: usize) {
    for (dx, out) in dst.chunks_exact_mut(3).enumerate() {
        let start = dx * factor_x * 3;
        out.copy_from_slice(&src[start..start + 3]);
    }
}

fn resize_nearest_integer_row_packed4_scalar(src: &[u8], dst: &mut [u8], factor_x: usize) {
    for (dx, out) in dst.chunks_exact_mut(4).enumerate() {
        let start = dx * factor_x * 4;
        out.copy_from_slice(&src[start..start + 4]);
    }
}

fn resize_nearest_quarter_row_packed4_scalar(src: &[u8], dst: &mut [u8]) {
    let (source_blocks, source_tail) = src.as_chunks::<64>();
    let (destination_blocks, destination_tail) = dst.as_chunks_mut::<16>();

    for (source, destination) in source_blocks.iter().zip(destination_blocks) {
        destination[0..4].copy_from_slice(&source[0..4]);
        destination[4..8].copy_from_slice(&source[16..20]);
        destination[8..12].copy_from_slice(&source[32..36]);
        destination[12..16].copy_from_slice(&source[48..52]);
    }

    let (source_pixels, _) = source_tail.as_chunks::<16>();
    let (destination_pixels, _) = destination_tail.as_chunks_mut::<4>();
    for (source, destination) in source_pixels.iter().zip(destination_pixels) {
        destination.copy_from_slice(&source[..4]);
    }
}

fn resize_nearest_integer_upscale_row(src: &[u8], dst: &mut [u8], factor_x: usize, bpp: usize) {
    if factor_x == 2 {
        match bpp {
            1 => resize_nearest_double_row_u8_scalar(src, dst),
            3 => resize_nearest_double_row_rgb3_scalar(src, dst),
            4 => resize_nearest_double_row_packed4_scalar(src, dst),
            _ => {}
        }
        return;
    }

    let repeated_bytes = match bpp.checked_mul(factor_x) {
        Some(bytes) => bytes,
        None => return,
    };
    for (pixel, repeated) in src
        .chunks_exact(bpp)
        .zip(dst.chunks_exact_mut(repeated_bytes))
    {
        for output in repeated.chunks_exact_mut(bpp) {
            output.copy_from_slice(pixel);
        }
    }
}

fn resize_nearest_double_row_u8_scalar(src: &[u8], dst: &mut [u8]) {
    let groups = src.len().min(dst.len() / 2) / 4;
    for group in 0..groups {
        let src_offset = group * 4;
        let dst_offset = group * 8;
        let value = u64::from(u32::from_le_bytes(
            src[src_offset..src_offset + 4]
                .try_into()
                .expect("nearest-double four-byte source group"),
        ));
        let spread16 = (value | (value << 16)) & 0x0000_ffff_0000_ffff;
        let spread8 = (spread16 | (spread16 << 8)) & 0x00ff_00ff_00ff_00ff;
        let doubled = spread8 | (spread8 << 8);
        dst[dst_offset..dst_offset + 8].copy_from_slice(&doubled.to_le_bytes());
    }
    let written = groups * 4;
    for (index, value) in src[written..].iter().copied().enumerate() {
        let out = (written + index) * 2;
        dst[out] = value;
        dst[out + 1] = value;
    }
}

fn resize_nearest_double_row_rgb3_scalar(src: &[u8], dst: &mut [u8]) {
    let pixels = (src.len() / 3).min(dst.len() / 6);
    let pairs = pixels / 2;
    for pair in 0..pairs {
        let src_offset = pair * 6;
        let dst_offset = pair * 12;
        let first = &src[src_offset..src_offset + 3];
        let second = &src[src_offset + 3..src_offset + 6];
        dst[dst_offset..dst_offset + 3].copy_from_slice(first);
        dst[dst_offset + 3..dst_offset + 6].copy_from_slice(first);
        dst[dst_offset + 6..dst_offset + 9].copy_from_slice(second);
        dst[dst_offset + 9..dst_offset + 12].copy_from_slice(second);
    }
    if !pixels.is_multiple_of(2) {
        let src_offset = (pixels - 1) * 3;
        let dst_offset = (pixels - 1) * 6;
        let pixel = &src[src_offset..src_offset + 3];
        dst[dst_offset..dst_offset + 3].copy_from_slice(pixel);
        dst[dst_offset + 3..dst_offset + 6].copy_from_slice(pixel);
    }
}

fn resize_nearest_double_row_packed4_scalar(src: &[u8], dst: &mut [u8]) {
    for (pixel, doubled) in src.chunks_exact(4).zip(dst.chunks_exact_mut(8)) {
        let value = u64::from(u32::from_le_bytes(
            pixel.try_into().expect("nearest-double four-byte pixel"),
        ));
        doubled.copy_from_slice(&(value | (value << 32)).to_le_bytes());
    }
}

#[inline(never)]
fn resize_area_half_row_u8_scalar(row0: &[u8], row1: &[u8], dst: &mut [u8]) {
    // Expressing adjacent bytes as a word gives LLVM a compact u16-lane
    // reduction on x86: two source vectors become sixteen exact outputs
    // without the shuffle-and-pack graph produced by the old u64 SWAR loop.
    #[cfg(not(target_arch = "aarch64"))]
    for ((top, bottom), output) in row0
        .chunks_exact(2)
        .zip(row1.chunks_exact(2))
        .zip(dst.iter_mut())
    {
        let top = u16::from_le_bytes(top.try_into().expect("area-half top word"));
        let bottom = u16::from_le_bytes(bottom.try_into().expect("area-half bottom word"));
        let sum = (top & 0xff) + (top >> 8) + (bottom & 0xff) + (bottom >> 8);
        *output = ((sum + 2) >> 2) as u8;
    }

    // AArch64 recognizes this byte-pair form as interleaved input and emits
    // ld2/uaddl/uaddw/rshrn. Keeping it separate avoids making desktop scalar
    // code pay for that target's preferred representation.
    #[cfg(target_arch = "aarch64")]
    for ((top, bottom), output) in row0
        .chunks_exact(2)
        .zip(row1.chunks_exact(2))
        .zip(dst.iter_mut())
    {
        let sum =
            u16::from(top[0]) + u16::from(top[1]) + u16::from(bottom[0]) + u16::from(bottom[1]);
        *output = ((sum + 2) >> 2) as u8;
    }
}

#[inline(always)]
fn resize_area_half_row_packed_scalar(row0: &[u8], row1: &[u8], dst: &mut [u8], bpp: usize) {
    match bpp {
        3 => resize_area_half_row_packed3_scalar(row0, row1, dst),
        4 => resize_area_half_row_packed4_scalar(row0, row1, dst),
        _ => {}
    }
}

#[inline(never)]
fn resize_area_half_row_packed3_scalar(row0: &[u8], row1: &[u8], dst: &mut [u8]) {
    const SOURCE_PAIR_BYTES: usize = 12;
    const DESTINATION_PAIR_BYTES: usize = 6;

    let paired_bytes = dst.len() / DESTINATION_PAIR_BYTES * DESTINATION_PAIR_BYTES;
    let (paired, tail) = dst.split_at_mut(paired_bytes);
    for ((top, bottom), output) in row0
        .chunks_exact(SOURCE_PAIR_BYTES)
        .zip(row1.chunks_exact(SOURCE_PAIR_BYTES))
        .zip(paired.chunks_exact_mut(DESTINATION_PAIR_BYTES))
    {
        // The overlapping words are exact in-bounds loads. Shifting the
        // second word aligns source bytes 6..12 with the low six bytes used
        // by `average_packed3_pair_bytewise`.
        let top_first = u64::from_le_bytes(top[..8].try_into().expect("area-half top word"));
        let top_second = u64::from_le_bytes(top[4..].try_into().expect("area-half top word")) >> 16;
        let bottom_first =
            u64::from_le_bytes(bottom[..8].try_into().expect("area-half bottom word"));
        let bottom_second =
            u64::from_le_bytes(bottom[4..].try_into().expect("area-half bottom word")) >> 16;
        let first = average_packed3_pair_bytewise(top_first, bottom_first);
        let second = average_packed3_pair_bytewise(top_second, bottom_second);
        let packed = u64::from(first) | (u64::from(second) << 24);
        output.copy_from_slice(&packed.to_le_bytes()[..DESTINATION_PAIR_BYTES]);
    }

    if !tail.is_empty() {
        let source = paired_bytes * 2;
        tail[0] = average_2x2_values(
            row0[source],
            row0[source + 3],
            row1[source],
            row1[source + 3],
        );
        tail[1] = average_2x2_values(
            row0[source + 1],
            row0[source + 4],
            row1[source + 1],
            row1[source + 4],
        );
        tail[2] = average_2x2_values(
            row0[source + 2],
            row0[source + 5],
            row1[source + 2],
            row1[source + 5],
        );
    }
}

#[inline(never)]
fn resize_area_half_row_packed4_scalar(row0: &[u8], row1: &[u8], dst: &mut [u8]) {
    const SOURCE_PAIR_BYTES: usize = 16;
    const DESTINATION_PAIR_BYTES: usize = 8;

    let paired_bytes = dst.len() / DESTINATION_PAIR_BYTES * DESTINATION_PAIR_BYTES;
    let (paired, tail) = dst.split_at_mut(paired_bytes);
    for ((top, bottom), output) in row0
        .chunks_exact(SOURCE_PAIR_BYTES)
        .zip(row1.chunks_exact(SOURCE_PAIR_BYTES))
        .zip(paired.chunks_exact_mut(DESTINATION_PAIR_BYTES))
    {
        output[0] = average_2x2_values(top[0], top[4], bottom[0], bottom[4]);
        output[1] = average_2x2_values(top[1], top[5], bottom[1], bottom[5]);
        output[2] = average_2x2_values(top[2], top[6], bottom[2], bottom[6]);
        output[3] = average_2x2_values(top[3], top[7], bottom[3], bottom[7]);
        output[4] = average_2x2_values(top[8], top[12], bottom[8], bottom[12]);
        output[5] = average_2x2_values(top[9], top[13], bottom[9], bottom[13]);
        output[6] = average_2x2_values(top[10], top[14], bottom[10], bottom[14]);
        output[7] = average_2x2_values(top[11], top[15], bottom[11], bottom[15]);
    }

    if !tail.is_empty() {
        let source = paired_bytes * 2;
        tail[0] = average_2x2_values(
            row0[source],
            row0[source + 4],
            row1[source],
            row1[source + 4],
        );
        tail[1] = average_2x2_values(
            row0[source + 1],
            row0[source + 5],
            row1[source + 1],
            row1[source + 5],
        );
        tail[2] = average_2x2_values(
            row0[source + 2],
            row0[source + 6],
            row1[source + 2],
            row1[source + 6],
        );
        tail[3] = average_2x2_values(
            row0[source + 3],
            row0[source + 7],
            row1[source + 3],
            row1[source + 7],
        );
    }
}

#[inline(always)]
fn floor_average_packed3_bytes(left: u64, right: u64) -> (u64, u64) {
    const RGB_LOW_BITS: u64 = 0x0000_0000_0001_0101;
    const RGB_WITHOUT_LOW_BITS: u64 = 0x0000_0000_00fe_fefe;
    let differences = left ^ right;
    let averages = (left & right) + ((differences & RGB_WITHOUT_LOW_BITS) >> 1);
    (averages, differences & RGB_LOW_BITS)
}

/// Exact `(a + b + c + d + 2) >> 2` for three independent byte lanes.
///
/// Pair floors retain one parity bit each. Averaging those floors supplies
/// the base; the combined-floor parity, or two discarded pair bits, supplies
/// the single exact rounding correction. Every lane-local addition is at
/// most 255, so no carry can cross a packed-byte boundary.
#[inline(always)]
fn average_packed3_pair_bytewise(top: u64, bottom: u64) -> u32 {
    const RGB: u64 = 0x0000_0000_00ff_ffff;
    const RGB_LOW_BITS: u64 = 0x0000_0000_0001_0101;

    let top_left = top & RGB;
    let top_right = (top >> 24) & RGB;
    let bottom_left = bottom & RGB;
    let bottom_right = (bottom >> 24) & RGB;
    let (top_average, top_parity) = floor_average_packed3_bytes(top_left, top_right);
    let (bottom_average, bottom_parity) = floor_average_packed3_bytes(bottom_left, bottom_right);
    let (base, combined_parity) = floor_average_packed3_bytes(top_average, bottom_average);
    let correction = combined_parity | (top_parity & bottom_parity & RGB_LOW_BITS);
    (base + correction) as u32
}

#[inline(always)]
fn average_2x2_values(top_left: u8, top_right: u8, bottom_left: u8, bottom_right: u8) -> u8 {
    let sum = u16::from(top_left)
        + u16::from(top_right)
        + u16::from(bottom_left)
        + u16::from(bottom_right);
    ((sum + 2) >> 2) as u8
}

#[inline(never)]
fn resize_nearest_half_row_rgb3_scalar(src: &[u8], dst: &mut [u8]) {
    const SOURCE_PAIR_BYTES: usize = 12;
    const DESTINATION_PAIR_BYTES: usize = 6;
    const RGB: u64 = 0x0000_0000_00ff_ffff;

    let paired_bytes = dst.len() / DESTINATION_PAIR_BYTES * DESTINATION_PAIR_BYTES;
    let (paired, tail) = dst.split_at_mut(paired_bytes);
    for (source, output) in src
        .chunks_exact(SOURCE_PAIR_BYTES)
        .zip(paired.chunks_exact_mut(DESTINATION_PAIR_BYTES))
    {
        let first = u64::from_le_bytes(source[..8].try_into().expect("nearest-half RGB word"));
        let second =
            u64::from_le_bytes(source[4..].try_into().expect("nearest-half RGB word")) >> 16;
        let packed = (first & RGB) | ((second & RGB) << 24);
        output.copy_from_slice(&packed.to_le_bytes()[..DESTINATION_PAIR_BYTES]);
    }

    if !tail.is_empty() {
        let source = paired_bytes * 2;
        tail.copy_from_slice(&src[source..source + 3]);
    }
}

fn resize_nearest_half_row_packed4_scalar(src: &[u8], dst: &mut [u8]) {
    for (dx, out) in dst.chunks_exact_mut(4).enumerate() {
        let start = dx * 8;
        out.copy_from_slice(&src[start..start + 4]);
    }
}

#[cfg(test)]
mod integer_upscale_tests {
    use super::*;

    #[test]
    fn packed3_bytewise_average_matches_every_horizontal_pair_sum() {
        fn split_sum(sum: u16, seed: u16) -> (u8, u8) {
            let minimum = sum.saturating_sub(255);
            let maximum = sum.min(255);
            let span = maximum - minimum + 1;
            let left = minimum + seed % span;
            (left as u8, (sum - left) as u8)
        }

        for top_sum in 0u16..=510 {
            for bottom_sum in 0u16..=510 {
                let top_sums = [top_sum, 510 - top_sum, (top_sum + bottom_sum) % 511];
                let bottom_sums = [
                    bottom_sum,
                    510 - bottom_sum,
                    (top_sum * 73 + bottom_sum * 29) % 511,
                ];
                let mut top = 0u64;
                let mut bottom = 0u64;
                for channel in 0..3 {
                    let (top_left, top_right) =
                        split_sum(top_sums[channel], bottom_sum + channel as u16);
                    let (bottom_left, bottom_right) =
                        split_sum(bottom_sums[channel], top_sum + channel as u16);
                    top |= u64::from(top_left) << (channel * 8);
                    top |= u64::from(top_right) << ((channel + 3) * 8);
                    bottom |= u64::from(bottom_left) << (channel * 8);
                    bottom |= u64::from(bottom_right) << ((channel + 3) * 8);
                }

                let actual = average_packed3_pair_bytewise(top, bottom).to_le_bytes();
                for channel in 0..3 {
                    let expected = ((top_sums[channel] + bottom_sums[channel] + 2) >> 2) as u8;
                    assert_eq!(
                        actual[channel], expected,
                        "top_sum={top_sum} bottom_sum={bottom_sum} channel={channel}"
                    );
                }
            }
        }
    }

    #[test]
    fn packed_area_half_rows_match_widened_oracle_for_pair_tails() {
        for bpp in [3usize, 4] {
            for pixels in [
                1usize, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64, 65,
            ] {
                let row_bytes = pixels * bpp * 2;
                let row0 = (0..row_bytes)
                    .map(|index| index.wrapping_mul(73).wrapping_add(19) as u8)
                    .collect::<Vec<_>>();
                let row1 = (0..row_bytes)
                    .map(|index| index.wrapping_mul(29).wrapping_add(211) as u8)
                    .collect::<Vec<_>>();
                let mut actual = vec![0xa5; pixels * bpp];
                resize_area_half_row_packed_scalar(&row0, &row1, &mut actual, bpp);

                let mut expected = vec![0u8; actual.len()];
                for pixel in 0..pixels {
                    let source = pixel * bpp * 2;
                    let destination = pixel * bpp;
                    for channel in 0..bpp {
                        expected[destination + channel] = average_2x2_values(
                            row0[source + channel],
                            row0[source + bpp + channel],
                            row1[source + channel],
                            row1[source + bpp + channel],
                        );
                    }
                }
                assert_eq!(actual, expected, "bpp={bpp} pixels={pixels}");
            }
        }
    }

    #[test]
    fn luma_area_half_rows_match_widened_oracle_for_vector_tails() {
        for pixels in [
            0usize, 1, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64, 65,
        ] {
            let row_bytes = pixels * 2;
            let row0 = (0..row_bytes)
                .map(|index| match index % 5 {
                    0 => 0,
                    1 => 255,
                    _ => index.wrapping_mul(73).wrapping_add(19) as u8,
                })
                .collect::<Vec<_>>();
            let row1 = (0..row_bytes)
                .map(|index| match index % 7 {
                    0 => 255,
                    1 => 0,
                    _ => index.wrapping_mul(29).wrapping_add(211) as u8,
                })
                .collect::<Vec<_>>();
            let source0 = row0.clone();
            let source1 = row1.clone();
            let mut storage = vec![0xa5; pixels + 6];
            resize_area_half_row_u8_scalar(
                &row0,
                &row1,
                &mut storage[3..3usize.saturating_add(pixels)],
            );

            let expected = (0..pixels)
                .map(|pixel| {
                    let source = pixel * 2;
                    average_2x2_values(
                        row0[source],
                        row0[source + 1],
                        row1[source],
                        row1[source + 1],
                    )
                })
                .collect::<Vec<_>>();
            assert_eq!(&storage[3..3 + pixels], expected);
            assert_eq!(&storage[..3], &[0xa5; 3]);
            assert_eq!(&storage[3 + pixels..], &[0xa5; 3]);
            assert_eq!(row0, source0);
            assert_eq!(row1, source1);
        }
    }

    #[test]
    fn packed3_nearest_half_rows_match_even_pixel_oracle_for_pair_tails() {
        for pixels in [
            0usize, 1, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64, 65,
        ] {
            let source_bytes = pixels * 6;
            let source = (0..source_bytes)
                .map(|index| match index % 7 {
                    0 => 0,
                    1 => 255,
                    _ => index.wrapping_mul(73).wrapping_add(19) as u8,
                })
                .collect::<Vec<_>>();
            let source_before = source.clone();
            let mut storage = vec![0xa5; pixels * 3 + 6];
            resize_nearest_half_row_rgb3_scalar(
                &source,
                &mut storage[3..3usize.saturating_add(pixels * 3)],
            );

            let expected = (0..pixels)
                .flat_map(|pixel| source[pixel * 6..pixel * 6 + 3].iter().copied())
                .collect::<Vec<_>>();
            assert_eq!(&storage[3..3 + pixels * 3], expected);
            assert_eq!(&storage[..3], &[0xa5; 3]);
            assert_eq!(&storage[3 + pixels * 3..], &[0xa5; 3]);
            assert_eq!(source, source_before);
        }
    }

    #[test]
    fn packed4_nearest_quarter_rows_match_sparse_pixel_oracle_and_preserve_guards() {
        const GUARD_BYTES: usize = 11;
        const GUARD_VALUE: u8 = 0xbd;

        for pixels in [
            0usize, 1, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64, 65, 539, 540, 541,
        ] {
            let source = (0..pixels * 16)
                .map(|index| match index % 7 {
                    0 => 0,
                    1 => 255,
                    _ => index.wrapping_mul(73).wrapping_add(19) as u8,
                })
                .collect::<Vec<_>>();
            let source_before = source.clone();
            let mut destination = vec![GUARD_VALUE; pixels * 4 + GUARD_BYTES.saturating_mul(2)];
            let visible = GUARD_BYTES..GUARD_BYTES + pixels * 4;

            let backend =
                resize_nearest_integer_row(&source, &mut destination[visible.clone()], 4, 4);
            let expected = (0..pixels)
                .flat_map(|pixel| source[pixel * 16..pixel * 16 + 4].iter().copied())
                .collect::<Vec<_>>();

            assert_eq!(&destination[visible], expected, "pixels={pixels}");
            assert!(
                destination[..GUARD_BYTES]
                    .iter()
                    .chain(destination[GUARD_BYTES + pixels * 4..].iter())
                    .all(|&value| value == GUARD_VALUE),
                "destination guard pixels={pixels}"
            );
            assert_eq!(source, source_before, "source pixels={pixels}");
            assert_eq!(backend, CvBackendKind::ScalarSpecialized);
        }
    }

    #[test]
    fn packed4_nearest_quarter_dispatch_preserves_other_integer_rows() {
        for bpp in [1usize, 3, 4] {
            for factor in [2usize, 3, 4, 5] {
                if bpp == 4 && factor == 4 {
                    continue;
                }
                for pixels in [0usize, 1, 2, 3, 5, 8, 17, 33] {
                    let source = (0..pixels * factor * bpp)
                        .map(|index| index.wrapping_mul(29).wrapping_add(211) as u8)
                        .collect::<Vec<_>>();
                    let source_before = source.clone();
                    let mut actual = vec![0xa5; pixels * bpp];
                    let expected = (0..pixels)
                        .flat_map(|pixel| {
                            let start = pixel * factor * bpp;
                            source[start..start + bpp].iter().copied()
                        })
                        .collect::<Vec<_>>();

                    let _ = resize_nearest_integer_row(&source, &mut actual, factor, bpp);
                    assert_eq!(
                        actual, expected,
                        "bpp={bpp} factor={factor} pixels={pixels}"
                    );
                    assert_eq!(
                        source, source_before,
                        "source bpp={bpp} factor={factor} pixels={pixels}"
                    );
                }
            }
        }
    }

    #[test]
    fn integer_upscale_rows_match_repeated_pixel_oracle_for_tails_and_formats() {
        for bpp in [1usize, 3, 4] {
            for factor in [2usize, 3, 5] {
                for pixels in [1usize, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 31, 32, 33] {
                    let src = (0..pixels * bpp)
                        .map(|index| index.wrapping_mul(73).wrapping_add(19) as u8)
                        .collect::<Vec<_>>();
                    let mut actual = vec![0xa5; pixels * bpp * factor];
                    let mut expected = Vec::with_capacity(actual.len());
                    for pixel in src.chunks_exact(bpp) {
                        for _ in 0..factor {
                            expected.extend_from_slice(pixel);
                        }
                    }

                    resize_nearest_integer_upscale_row(&src, &mut actual, factor, bpp);
                    assert_eq!(
                        actual, expected,
                        "bpp={bpp} factor={factor} pixels={pixels}"
                    );
                }
            }
        }
    }

    #[test]
    fn linear_double_rows_match_half_pixel_oracle_for_tails_and_formats() {
        for bpp in [1usize, 3, 4] {
            for pixels in [1usize, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 31, 32, 33] {
                let row0 = (0..pixels * bpp)
                    .map(|index| index.wrapping_mul(73).wrapping_add(19) as u8)
                    .collect::<Vec<_>>();
                let row1 = (0..pixels * bpp)
                    .map(|index| index.wrapping_mul(29).wrapping_add(211) as u8)
                    .collect::<Vec<_>>();
                for (top_multiplier, bottom_multiplier) in [(1u32, 3u32), (3, 1)] {
                    let mut actual = vec![0xa5; pixels * bpp * 2];
                    match bpp {
                        1 => resize_linear_double_row::<1>(
                            &row0,
                            &row1,
                            &mut actual,
                            top_multiplier,
                            bottom_multiplier,
                        ),
                        3 => resize_linear_double_row::<3>(
                            &row0,
                            &row1,
                            &mut actual,
                            top_multiplier,
                            bottom_multiplier,
                        ),
                        4 => resize_linear_double_row::<4>(
                            &row0,
                            &row1,
                            &mut actual,
                            top_multiplier,
                            bottom_multiplier,
                        ),
                        _ => unreachable!(),
                    }

                    let mut expected = vec![0u8; actual.len()];
                    for dx in 0..pixels * 2 {
                        let (left, right, left_coefficient, right_coefficient) = if dx == 0 {
                            (0, 0, 2048u32, 0u32)
                        } else if dx + 1 == pixels * 2 {
                            (pixels - 1, pixels - 1, 2048, 0)
                        } else {
                            let left = (dx - 1) / 2;
                            if dx & 1 == 1 {
                                (left, left + 1, 1536, 512)
                            } else {
                                (left, left + 1, 512, 1536)
                            }
                        };
                        for channel in 0..bpp {
                            let top_horizontal = u32::from(row0[left * bpp + channel])
                                * left_coefficient
                                + u32::from(row0[right * bpp + channel]) * right_coefficient;
                            let bottom_horizontal = u32::from(row1[left * bpp + channel])
                                * left_coefficient
                                + u32::from(row1[right * bpp + channel]) * right_coefficient;
                            let top_term = (top_multiplier * 512 * (top_horizontal >> 4)) >> 16;
                            let bottom_term =
                                (bottom_multiplier * 512 * (bottom_horizontal >> 4)) >> 16;
                            expected[dx * bpp + channel] =
                                ((top_term + bottom_term + 2) >> 2) as u8;
                        }
                    }
                    assert_eq!(
                        actual, expected,
                        "bpp={bpp} pixels={pixels} vertical=({top_multiplier},{bottom_multiplier})"
                    );
                }
            }
        }
    }

    #[test]
    fn optimized_vertical_helpers_match_shared_rounding_exhaustively() {
        const REPLICATE_U16: u64 = 0x0001_0001_0001_0001;
        for top in 0u64..=1020 {
            let top_lanes = top * REPLICATE_U16;
            for bottom in 0u64..=1020 {
                let bottom_lanes = bottom * REPLICATE_U16;
                assert_eq!(
                    opencv_linear_2x_vertical_lanes_packed4::<true>(top_lanes, bottom_lanes),
                    opencv_linear_2x_vertical_lanes::<true>(top_lanes, bottom_lanes),
                    "top-three top={top} bottom={bottom}"
                );
                assert_eq!(
                    opencv_linear_2x_vertical_lanes_packed4::<false>(top_lanes, bottom_lanes),
                    opencv_linear_2x_vertical_lanes::<false>(top_lanes, bottom_lanes),
                    "bottom-three top={top} bottom={bottom}"
                );
                assert_eq!(
                    opencv_linear_2x_vertical_u16::<true>(top as u16, bottom as u16),
                    opencv_linear_2x_vertical::<true>(top as u32, bottom as u32),
                    "u16 top-three top={top} bottom={bottom}"
                );
                assert_eq!(
                    opencv_linear_2x_vertical_u16::<false>(top as u16, bottom as u16),
                    opencv_linear_2x_vertical::<false>(top as u32, bottom as u32),
                    "u16 bottom-three top={top} bottom={bottom}"
                );
            }
        }

        let distinct_top = 0x03fc_0201_0001_0000;
        let distinct_bottom = 0x0003_0100_02aa_03fb;
        assert_eq!(
            opencv_linear_2x_vertical_lanes_packed4::<true>(distinct_top, distinct_bottom),
            opencv_linear_2x_vertical_lanes::<true>(distinct_top, distinct_bottom)
        );
        assert_eq!(
            opencv_linear_2x_vertical_lanes_packed4::<false>(distinct_top, distinct_bottom),
            opencv_linear_2x_vertical_lanes::<false>(distinct_top, distinct_bottom)
        );
    }

    #[test]
    fn paired_linear_double_rows_match_independent_exact_rows() {
        for bpp in [1usize, 3, 4] {
            for pixels in [1usize, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 31, 32, 33] {
                let row0 = (0..pixels * bpp)
                    .map(|index| index.wrapping_mul(73).wrapping_add(19) as u8)
                    .collect::<Vec<_>>();
                let row1 = (0..pixels * bpp)
                    .map(|index| index.wrapping_mul(29).wrapping_add(211) as u8)
                    .collect::<Vec<_>>();
                let mut upper = vec![0xa5; pixels * bpp * 2];
                let mut lower = vec![0xa5; pixels * bpp * 2];
                let mut expected_upper = vec![0u8; upper.len()];
                let mut expected_lower = vec![0u8; lower.len()];

                match bpp {
                    1 => {
                        resize_linear_double_row_pair::<1>(&row0, &row1, &mut upper, &mut lower);
                        resize_linear_double_row::<1>(&row0, &row1, &mut expected_upper, 3, 1);
                        resize_linear_double_row::<1>(&row0, &row1, &mut expected_lower, 1, 3);
                    }
                    3 => {
                        resize_linear_double_row_pair::<3>(&row0, &row1, &mut upper, &mut lower);
                        resize_linear_double_row::<3>(&row0, &row1, &mut expected_upper, 3, 1);
                        resize_linear_double_row::<3>(&row0, &row1, &mut expected_lower, 1, 3);
                    }
                    4 => {
                        resize_linear_double_row_pair::<4>(&row0, &row1, &mut upper, &mut lower);
                        resize_linear_double_row::<4>(&row0, &row1, &mut expected_upper, 3, 1);
                        resize_linear_double_row::<4>(&row0, &row1, &mut expected_lower, 1, 3);
                    }
                    _ => unreachable!(),
                }

                assert_eq!(upper, expected_upper, "upper bpp={bpp} pixels={pixels}");
                assert_eq!(lower, expected_lower, "lower bpp={bpp} pixels={pixels}");
            }
        }
    }

    #[test]
    fn paired_linear_double_packed3_preserves_guards_for_adversarial_tails() {
        const GUARD_BYTES: usize = 19;
        const GUARD_VALUE: u8 = 0xbd;

        for pixels in [
            1usize, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64, 65,
        ] {
            let source_bytes = pixels * 3;
            let destination_bytes = source_bytes * 2;

            for pattern in 0..4u8 {
                let mut row0_storage =
                    vec![GUARD_VALUE; source_bytes + GUARD_BYTES.saturating_mul(2)];
                let mut row1_storage =
                    vec![GUARD_VALUE; source_bytes + GUARD_BYTES.saturating_mul(2)];
                let source_range = GUARD_BYTES..GUARD_BYTES + source_bytes;
                for index in 0..source_bytes {
                    let top = match pattern {
                        0 => 0,
                        1 => 255,
                        2 => {
                            if (index + index / 3).is_multiple_of(2) {
                                0
                            } else {
                                255
                            }
                        }
                        _ => index.wrapping_mul(73).wrapping_add(19) as u8,
                    };
                    let bottom = match pattern {
                        0 => 255,
                        1 => 0,
                        2 => 255 - top,
                        _ => index.wrapping_mul(29).wrapping_add(211) as u8,
                    };
                    row0_storage[GUARD_BYTES + index] = top;
                    row1_storage[GUARD_BYTES + index] = bottom;
                }
                let row0_before = row0_storage.clone();
                let row1_before = row1_storage.clone();
                let row0 = &row0_storage[source_range.clone()];
                let row1 = &row1_storage[source_range];

                let mut expected_upper = vec![0u8; destination_bytes];
                let mut expected_lower = vec![0u8; destination_bytes];
                resize_linear_double_row::<3>(row0, row1, &mut expected_upper, 3, 1);
                resize_linear_double_row::<3>(row0, row1, &mut expected_lower, 1, 3);

                let mut upper_storage =
                    vec![GUARD_VALUE; destination_bytes + GUARD_BYTES.saturating_mul(2)];
                let mut lower_storage =
                    vec![GUARD_VALUE; destination_bytes + GUARD_BYTES.saturating_mul(2)];
                let destination_range = GUARD_BYTES..GUARD_BYTES + destination_bytes;
                resize_linear_double_row_pair_packed3(
                    row0,
                    row1,
                    &mut upper_storage[destination_range.clone()],
                    &mut lower_storage[destination_range.clone()],
                );

                assert_eq!(
                    &upper_storage[destination_range.clone()],
                    expected_upper,
                    "upper pixels={pixels} pattern={pattern}"
                );
                assert_eq!(
                    &lower_storage[destination_range], expected_lower,
                    "lower pixels={pixels} pattern={pattern}"
                );
                assert!(
                    upper_storage[..GUARD_BYTES]
                        .iter()
                        .chain(upper_storage[GUARD_BYTES + destination_bytes..].iter())
                        .all(|&value| value == GUARD_VALUE),
                    "upper guard pixels={pixels} pattern={pattern}"
                );
                assert!(
                    lower_storage[..GUARD_BYTES]
                        .iter()
                        .chain(lower_storage[GUARD_BYTES + destination_bytes..].iter())
                        .all(|&value| value == GUARD_VALUE),
                    "lower guard pixels={pixels} pattern={pattern}"
                );
                assert_eq!(
                    row0_storage, row0_before,
                    "top source pixels={pixels} pattern={pattern}"
                );
                assert_eq!(
                    row1_storage, row1_before,
                    "bottom source pixels={pixels} pattern={pattern}"
                );
            }
        }
    }
}
