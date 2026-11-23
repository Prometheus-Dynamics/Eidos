use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
#[cfg(feature = "rayon")]
use rayon::prelude::*;

#[derive(Clone, Copy)]
struct VhgwRowConfig {
    radius: usize,
    window: usize,
    dilate: bool,
    zero_edges_for_erosion: bool,
}

struct VhgwRowScratch<'a> {
    prefix: &'a mut [u8],
    suffix: &'a mut [u8],
}

pub(super) fn vhgw_rect_horizontal(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    radius: usize,
    dilate: bool,
    scratch: &mut Vec<u8>,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    let src_rows = src.as_frame().visible_rows(0)?;
    {
        let dst_rows = dst.as_frame().visible_rows(0)?;
        if src_rows.len() != dst_rows.len() || src_rows.row_bytes() != dst_rows.row_bytes() {
            return Err(EidosError::IncompatibleFrames {
                reason: "morphology source and destination shapes differ",
            });
        }
    }
    let width = src_rows.row_bytes();
    #[cfg(feature = "rayon")]
    if should_parallel_vhgw(width, src_rows.len()) {
        return vhgw_rect_horizontal_rayon(src_rows, dst, radius, dilate);
    }

    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    let needed = width.saturating_mul(2);
    if scratch.len() < needed {
        scratch.resize(needed, 0);
    }
    let (prefix, suffix) = scratch[..needed].split_at_mut(width);
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "morphology row is outside frame data",
            });
            return;
        };
        vhgw_row(
            src_row.data(),
            dst_row.data(),
            radius,
            dilate,
            true,
            prefix,
            suffix,
        );
    });
    result.map(|_| eidos_frame::row_execution::ExecutionSummary::serial())
}

pub(super) fn vhgw_rect_vertical(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    radius: usize,
    dilate: bool,
    scratch: &mut Vec<u8>,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    let src_rows = src.as_frame().visible_rows(0)?;
    {
        let dst_rows = dst.as_frame().visible_rows(0)?;
        if src_rows.len() != dst_rows.len() || src_rows.row_bytes() != dst_rows.row_bytes() {
            return Err(EidosError::IncompatibleFrames {
                reason: "morphology source and destination shapes differ",
            });
        }
    }
    let height = src_rows.len();
    let width = src_rows.row_bytes();
    let mutability = dst.as_frame().mutability();
    let mut dst_write = dst
        .as_frame_mut()
        .write()
        .ok_or(EidosError::FrameNotWritable { mutability })?;
    let dst_plane = dst_write
        .plane(0)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "morphology destination has no writable plane",
        })?;
    let dst_stride = dst_plane.stride;
    let dst_data = dst_plane.data;
    let needed = height.saturating_mul(4);
    if scratch.len() < needed {
        scratch.resize(needed, 0);
    }
    let (column, rest) = scratch[..needed].split_at_mut(height);
    let (out_column, rest) = rest.split_at_mut(height);
    let (prefix, suffix) = rest.split_at_mut(height);

    for x in 0..width {
        for (y, value) in column.iter_mut().enumerate().take(height) {
            let row = src_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "morphology row is outside frame data",
            })?;
            *value = row.data()[x];
        }
        vhgw_row(column, out_column, radius, dilate, true, prefix, suffix);
        for (y, value) in out_column.iter().copied().enumerate().take(height) {
            dst_data[y * dst_stride + x] = value;
        }
    }
    Ok(eidos_frame::row_execution::ExecutionSummary::serial())
}

#[cfg(feature = "rayon")]
fn vhgw_rect_horizontal_rayon(
    src_rows: eidos_core::VisibleRows<'_>,
    dst: &mut MaskFrame,
    radius: usize,
    dilate: bool,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    let shape = dst.as_frame().plane_shape(0)?;
    {
        // Validate the complete writable layout before splitting it into
        // disjoint mutable rows. This also materializes owned storage.
        let rows = dst.as_frame_mut().visible_rows_mut(0)?;
        debug_assert_eq!(rows.len(), shape.height);
        debug_assert_eq!(rows.row_bytes(), shape.row_bytes);
    }
    let required_len = if shape.height == 0 || shape.row_bytes == 0 {
        0
    } else {
        (shape.height - 1)
            .checked_mul(shape.stride)
            .and_then(|prefix| prefix.checked_add(shape.row_bytes))
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "parallel VHGW destination span overflowed",
            })?
    };
    let mutability = dst.as_frame().mutability();
    let mut write = dst
        .as_frame_mut()
        .write()
        .ok_or(EidosError::FrameNotWritable { mutability })?;
    let plane = write.plane(0).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "parallel VHGW destination has no writable plane",
    })?;
    let actual_len = plane.data.len();
    let data = plane
        .data
        .get_mut(..required_len)
        .ok_or_else(|| EidosError::InvalidFrameLayout {
            reason: format!(
                "parallel VHGW destination is too small: expected {required_len} bytes, got {actual_len}"
            ),
        })?;
    let workers = rayon::current_num_threads();
    let target_bands = workers.saturating_mul(4).min(shape.height).max(1);
    let rows_per_band = shape.height.div_ceil(target_bands);
    let band_stride =
        rows_per_band
            .checked_mul(shape.stride)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "parallel VHGW band span overflowed",
            })?;
    data.par_chunks_mut(band_stride).enumerate().try_for_each(
        |(band_index, band)| -> EidosResult<()> {
            let first_y = band_index.saturating_mul(rows_per_band);
            let mut prefix = vec![0; shape.row_bytes];
            let mut suffix = vec![0; shape.row_bytes];
            for (local_y, dst_row) in band.chunks_mut(shape.stride).enumerate() {
                let y = first_y + local_y;
                if y >= shape.height {
                    break;
                }
                let src_row = src_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "parallel VHGW source row is outside frame data",
                })?;
                vhgw_row(
                    src_row.data(),
                    &mut dst_row[..shape.row_bytes],
                    radius,
                    dilate,
                    true,
                    &mut prefix,
                    &mut suffix,
                );
            }
            Ok(())
        },
    )?;

    let mut report = eidos_frame::row_execution::ExecutionSummary::default();
    report.merge(
        eidos_frame::row_execution::ExecutionSummary::from_parallelism(
            eidos_core::CvParallelismKind::Rayon,
            workers,
        ),
    );
    Ok(report)
}

#[cfg(feature = "rayon")]
fn should_parallel_vhgw(width: usize, height: usize) -> bool {
    let workers = rayon::current_num_threads();
    workers > 1
        && height >= workers.saturating_mul(2)
        && width.saturating_mul(height)
            >= workers.saturating_mul(eidos_frame::row_execution::AUTO_MIN_VISIBLE_BYTES_PER_WORKER)
}

fn vhgw_row(
    src: &[u8],
    dst: &mut [u8],
    radius: usize,
    dilate: bool,
    zero_edges_for_erosion: bool,
    prefix: &mut [u8],
    suffix: &mut [u8],
) {
    let len = src.len();
    if len == 0 {
        return;
    }
    let config = VhgwRowConfig {
        radius,
        window: radius.saturating_mul(2).saturating_add(1).max(1),
        dilate,
        zero_edges_for_erosion,
    };
    debug_assert!(dst.len() >= len);
    debug_assert!(prefix.len() >= len);
    debug_assert!(suffix.len() >= len);
    vhgw_row_impl(src, dst, config, VhgwRowScratch { prefix, suffix });
}

fn vhgw_row_impl(src: &[u8], dst: &mut [u8], config: VhgwRowConfig, scratch: VhgwRowScratch<'_>) {
    let len = src.len();
    for (i, &value) in src.iter().enumerate().take(len) {
        if i % config.window == 0 {
            scratch.prefix[i] = value;
        } else {
            scratch.prefix[i] = vhgw_select(scratch.prefix[i - 1], value, config.dilate);
        }
    }
    for i in (0..len).rev() {
        if i + 1 == len || i % config.window == config.window - 1 {
            scratch.suffix[i] = src[i];
        } else {
            scratch.suffix[i] = vhgw_select(scratch.suffix[i + 1], src[i], config.dilate);
        }
    }
    for (x, out) in dst.iter_mut().enumerate().take(len) {
        let start = x.saturating_sub(config.radius);
        let end = x.saturating_add(config.radius).min(len - 1);
        if x < config.radius || x.saturating_add(config.radius) >= len {
            *out = if config.zero_edges_for_erosion && !config.dilate {
                0
            } else {
                vhgw_window_value(&src[start..=end], config.dilate)
            };
            continue;
        }
        *out = vhgw_select(scratch.suffix[start], scratch.prefix[end], config.dilate);
    }
}

#[inline(always)]
fn vhgw_select(lhs: u8, rhs: u8, dilate: bool) -> u8 {
    if dilate { lhs.max(rhs) } else { lhs.min(rhs) }
}

#[inline]
fn vhgw_window_value(values: &[u8], dilate: bool) -> u8 {
    if dilate {
        values.iter().copied().max().unwrap_or(0)
    } else {
        values.iter().copied().min().unwrap_or(0)
    }
}
