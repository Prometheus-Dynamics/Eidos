use super::scalar::{
    h3_filter, normalize_tile, produce_tile_row_downscaled, reduce_rows_stats,
    threshold_row_with_cutoffs, v3_cutoffs,
};
use super::{TileCutoffMode, TileExtremaConfig, TileWork};
use crate::types::CompactRunImage;
use crate::{EidosResult, ThresholdPolarity};
use alloc::vec::Vec;
use eidos_core::EidosError;
use eidos_frame::{DirectLumaFormat, LumaRows};

#[inline(always)]
fn ensure_slot_h3(
    work: &mut TileWork,
    slot: usize,
    tw: usize,
    tw_pad: usize,
    need_mean: bool,
    slot_range: &[(u8, u8); 3],
    slot_h3_ready: &mut [bool; 3],
) {
    if !slot_h3_ready[slot] {
        let off = slot * tw_pad;
        h3_filter(
            &work.raw_min[off..off + tw],
            &work.raw_max[off..off + tw],
            &work.raw_mean[off..off + tw],
            &mut work.h_min[off..off + tw],
            &mut work.h_max[off..off + tw],
            &mut work.h_mean[off..off + tw],
            tw,
            need_mean,
            slot_range[slot],
        );
        slot_h3_ready[slot] = true;
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn tile_plane_runs_range(
    config: TileExtremaConfig,
    polarity: ThresholdPolarity,
    data: &[u8],
    stride: usize,
    width: usize,
    height: usize,
    work: &mut TileWork,
    dst: &mut CompactRunImage,
) -> EidosResult<()> {
    match normalize_tile(config.tile) {
        8 => tile_plane_runs_range_const::<8>(
            config, polarity, data, stride, width, height, work, dst,
        ),
        4 => tile_plane_runs_range_const::<4>(
            config, polarity, data, stride, width, height, work, dst,
        ),
        _ => tile_plane_runs_range_const::<2>(
            config, polarity, data, stride, width, height, work, dst,
        ),
    }
}

#[allow(clippy::too_many_arguments)]
fn tile_plane_runs_range_const<const TILE: usize>(
    config: TileExtremaConfig,
    polarity: ThresholdPolarity,
    data: &[u8],
    stride: usize,
    width: usize,
    height: usize,
    work: &mut TileWork,
    dst: &mut CompactRunImage,
) -> EidosResult<()> {
    dst.reset_dimensions(width as u32, height as u32)?;
    dst.reserve_runs(width.saturating_mul(height).saturating_div(32));
    if height == 0 || width == 0 {
        return Ok(());
    }
    if stride < width || data.len() < (height - 1) * stride + width {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "tile-extrema plane buffer shorter than width x height",
        });
    }

    let need_mean = matches!(
        config.mode,
        TileCutoffMode::GaussianMean { .. }
            | TileCutoffMode::AdaptiveMean { .. }
            | TileCutoffMode::HybridMeanMid { .. }
    );
    let tw = width.div_ceil(TILE);
    let th = height.div_ceil(TILE);
    let (tw_pad, _) = work.ensure(width, TILE);

    let compute_tile_row_raw = |ty: usize, slot: usize, work: &mut TileWork| -> (u8, u8) {
        let y0 = ty * TILE;
        let y1 = (y0 + TILE).min(height);
        let n_rows = y1 - y0;
        let mut row_refs: [&[u8]; 8] = [&[]; 8];
        for (r, rref) in row_refs.iter_mut().enumerate().take(n_rows) {
            let off = (y0 + r) * stride;
            *rref = &data[off..off + width];
        }
        let off = slot * tw_pad;
        reduce_rows_stats::<TILE>(
            &row_refs[..n_rows],
            width,
            &mut work.raw_min[off..off + tw_pad],
            &mut work.raw_max[off..off + tw_pad],
            &mut work.raw_mean[off..off + tw_pad],
            need_mean,
        )
    };

    let min_c = config.min_contrast.max(1);
    let mut slot_range = [(0u8, 0u8); 3];
    let mut slot_h3_ready = [false; 3];
    slot_range[1] = compute_tile_row_raw(0, 1, work);

    let mut prev_slot = 0usize;
    let mut curr_slot = 1usize;
    let mut next_slot = 2usize;

    for ty in 0..th {
        let p_slot = if ty == 0 { curr_slot } else { prev_slot };
        let next_ty = (ty + 1).min(th - 1);
        let n_slot = if next_ty == ty {
            curr_slot
        } else {
            slot_range[next_slot] = compute_tile_row_raw(next_ty, next_slot, work);
            slot_h3_ready[next_slot] = false;
            next_slot
        };

        let band_min = slot_range[p_slot]
            .0
            .min(slot_range[curr_slot].0)
            .min(slot_range[n_slot].0);
        let band_max = slot_range[p_slot]
            .1
            .max(slot_range[curr_slot].1)
            .max(slot_range[n_slot].1);
        let any_active = if band_max.wrapping_sub(band_min) < min_c {
            false
        } else {
            ensure_slot_h3(
                work,
                p_slot,
                tw,
                tw_pad,
                need_mean,
                &slot_range,
                &mut slot_h3_ready,
            );
            ensure_slot_h3(
                work,
                curr_slot,
                tw,
                tw_pad,
                need_mean,
                &slot_range,
                &mut slot_h3_ready,
            );
            ensure_slot_h3(
                work,
                n_slot,
                tw,
                tw_pad,
                need_mean,
                &slot_range,
                &mut slot_h3_ready,
            );
            let p_off = p_slot * tw_pad;
            let c_off = curr_slot * tw_pad;
            let n_off = n_slot * tw_pad;
            v3_cutoffs(
                &work.h_min[p_off..p_off + tw],
                &work.h_min[c_off..c_off + tw],
                &work.h_min[n_off..n_off + tw],
                &work.h_max[p_off..p_off + tw],
                &work.h_max[c_off..c_off + tw],
                &work.h_max[n_off..n_off + tw],
                &work.h_mean[p_off..p_off + tw],
                &work.h_mean[c_off..c_off + tw],
                &work.h_mean[n_off..n_off + tw],
                &mut work.cutoffs,
                tw,
                config.min_contrast,
                config.mode,
            )
        };

        let y0 = ty * TILE;
        let y1 = (y0 + TILE).min(height);
        if !any_active {
            for y in y0..y1 {
                dst.begin_row(y);
                dst.end_row(y);
            }
        } else {
            for y in y0..y1 {
                dst.begin_row(y);
                let off = y * stride;
                threshold_row_with_cutoffs::<TILE>(
                    &data[off..off + width],
                    &work.cutoffs,
                    width,
                    polarity,
                    dst,
                );
                dst.end_row(y);
            }
        }

        let tmp = prev_slot;
        prev_slot = curr_slot;
        curr_slot = next_slot;
        next_slot = tmp;
    }

    dst.finish_rows();
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(super) fn tile_luma_runs_range(
    config: TileExtremaConfig,
    polarity: ThresholdPolarity,
    rows: &LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    work: &mut TileWork,
    dst: &mut CompactRunImage,
    box4_out: Option<&mut [u8]>,
) -> EidosResult<()> {
    match normalize_tile(config.tile) {
        8 => tile_luma_runs_range_const::<8>(
            config, polarity, rows, row_start, row_end, work, dst, box4_out,
        ),
        4 => tile_luma_runs_range_const::<4>(
            config, polarity, rows, row_start, row_end, work, dst, box4_out,
        ),
        _ => tile_luma_runs_range_const::<2>(
            config, polarity, rows, row_start, row_end, work, dst, box4_out,
        ),
    }
}

#[allow(clippy::too_many_arguments)]
fn tile_luma_runs_range_const<const TILE: usize>(
    config: TileExtremaConfig,
    polarity: ThresholdPolarity,
    rows: &LumaRows<'_>,
    row_start: usize,
    row_end: usize,
    work: &mut TileWork,
    dst: &mut CompactRunImage,
    mut box4_out: Option<&mut [u8]>,
) -> EidosResult<()> {
    let height = rows.len();
    let width = rows.width();
    let row_start = row_start.min(height);
    let row_end = row_end.min(height);
    let band_height = row_end.saturating_sub(row_start);
    dst.reset_dimensions(width as u32, band_height as u32)?;
    dst.reserve_runs(width.saturating_mul(band_height).saturating_div(32));
    if band_height == 0 || width == 0 {
        return Ok(());
    }

    let cw = width / 2;
    let ch = height / 2;
    let emit_box4 = TILE == 2 && cw > 0 && ch > 0 && box4_out.is_some();
    let need_mean = emit_box4
        || matches!(
            config.mode,
            TileCutoffMode::GaussianMean { .. }
                | TileCutoffMode::AdaptiveMean { .. }
                | TileCutoffMode::HybridMeanMid { .. }
        );
    let tw = width.div_ceil(TILE);
    let th = height.div_ceil(TILE);
    let (tw_pad, _) = work.ensure(width, TILE);

    let ty_start = row_start / TILE;
    let ty_end = row_end.div_ceil(TILE);
    let direct_1bpp = matches!(
        rows.kind(),
        eidos_frame::LumaSourceKind::Native | eidos_frame::LumaSourceKind::Nv12
    );
    let mut row_scratch: [Vec<u8>; 8] = Default::default();
    if !direct_1bpp {
        for buf in row_scratch.iter_mut().take(TILE) {
            buf.resize(width, 0);
        }
    }

    let compute_tile_row_raw = |ty: usize,
                                slot: usize,
                                row_scratch: &mut [Vec<u8>; 8],
                                work: &mut TileWork|
     -> EidosResult<(u8, u8)> {
        let y0 = ty * TILE;
        let y1 = (y0 + TILE).min(height);
        let n_rows = y1 - y0;
        let off = slot * tw_pad;
        let range = if direct_1bpp {
            let mut row_refs: [&[u8]; 8] = [&[]; 8];
            for (r, rref) in row_refs.iter_mut().enumerate().take(n_rows) {
                *rref = &rows.row(y0 + r)?.data()[..width];
            }
            reduce_rows_stats::<TILE>(
                &row_refs[..n_rows],
                width,
                &mut work.raw_min[off..off + tw_pad],
                &mut work.raw_max[off..off + tw_pad],
                &mut work.raw_mean[off..off + tw_pad],
                need_mean,
            )
        } else {
            for (r, buf) in row_scratch.iter_mut().enumerate().take(n_rows) {
                rows.row(y0 + r)?.copy_luma_to(&mut buf[..width])?;
            }
            let mut row_refs: [&[u8]; 8] = [&[]; 8];
            for (r, rref) in row_refs.iter_mut().enumerate().take(n_rows) {
                *rref = &row_scratch[r][..width];
            }
            reduce_rows_stats::<TILE>(
                &row_refs[..n_rows],
                width,
                &mut work.raw_min[off..off + tw_pad],
                &mut work.raw_max[off..off + tw_pad],
                &mut work.raw_mean[off..off + tw_pad],
                need_mean,
            )
        };
        Ok(range)
    };

    let mut store_box4 = |ty: usize, raw_mean: &[u8]| {
        if emit_box4
            && ty >= ty_start
            && ty < ty_end
            && ty < ch
            && let Some(buf) = box4_out.as_deref_mut()
        {
            let row_off = (ty - ty_start) * cw;
            if let Some(dst_row) = buf.get_mut(row_off..row_off + cw) {
                dst_row.copy_from_slice(&raw_mean[..cw]);
            }
        }
    };

    let min_c = config.min_contrast.max(1);
    let mut slot_range = [(0u8, 0u8); 3];
    let mut slot_h3_ready = [false; 3];
    if ty_start > 0 {
        slot_range[0] = compute_tile_row_raw(ty_start - 1, 0, &mut row_scratch, work)?;
    }
    slot_range[1] = compute_tile_row_raw(ty_start, 1, &mut row_scratch, work)?;
    store_box4(ty_start, &work.raw_mean[tw_pad..tw_pad + tw]);

    let mut prev_slot = 0usize;
    let mut curr_slot = 1usize;
    let mut next_slot = 2usize;

    for ty in ty_start..ty_end {
        let p_slot = if ty == 0 { curr_slot } else { prev_slot };
        let next_ty = (ty + 1).min(th - 1);
        let n_slot = if next_ty == ty {
            curr_slot
        } else {
            slot_range[next_slot] =
                compute_tile_row_raw(next_ty, next_slot, &mut row_scratch, work)?;
            slot_h3_ready[next_slot] = false;
            let n_off = next_slot * tw_pad;
            store_box4(next_ty, &work.raw_mean[n_off..n_off + tw]);
            next_slot
        };

        let band_min = slot_range[p_slot]
            .0
            .min(slot_range[curr_slot].0)
            .min(slot_range[n_slot].0);
        let band_max = slot_range[p_slot]
            .1
            .max(slot_range[curr_slot].1)
            .max(slot_range[n_slot].1);
        let any_active = if band_max.wrapping_sub(band_min) < min_c {
            false
        } else {
            ensure_slot_h3(
                work,
                p_slot,
                tw,
                tw_pad,
                need_mean,
                &slot_range,
                &mut slot_h3_ready,
            );
            ensure_slot_h3(
                work,
                curr_slot,
                tw,
                tw_pad,
                need_mean,
                &slot_range,
                &mut slot_h3_ready,
            );
            ensure_slot_h3(
                work,
                n_slot,
                tw,
                tw_pad,
                need_mean,
                &slot_range,
                &mut slot_h3_ready,
            );
            let p_off = p_slot * tw_pad;
            let c_off = curr_slot * tw_pad;
            let n_off = n_slot * tw_pad;
            v3_cutoffs(
                &work.h_min[p_off..p_off + tw],
                &work.h_min[c_off..c_off + tw],
                &work.h_min[n_off..n_off + tw],
                &work.h_max[p_off..p_off + tw],
                &work.h_max[c_off..c_off + tw],
                &work.h_max[n_off..n_off + tw],
                &work.h_mean[p_off..p_off + tw],
                &work.h_mean[c_off..c_off + tw],
                &work.h_mean[n_off..n_off + tw],
                &mut work.cutoffs,
                tw,
                config.min_contrast,
                config.mode,
            )
        };

        let y0 = (ty * TILE).max(row_start);
        let y1 = ((ty + 1) * TILE).min(row_end);
        if !any_active {
            for y in y0..y1 {
                let local_y = y - row_start;
                dst.begin_row(local_y);
                dst.end_row(local_y);
            }
        } else {
            for y in y0..y1 {
                let local_y = y - row_start;
                dst.begin_row(local_y);
                if direct_1bpp {
                    let row = &rows.row(y)?.data()[..width];
                    threshold_row_with_cutoffs::<TILE>(row, &work.cutoffs, width, polarity, dst);
                } else {
                    rows.row(y)?.copy_luma_to(&mut row_scratch[0][..width])?;
                    threshold_row_with_cutoffs::<TILE>(
                        &row_scratch[0][..width],
                        &work.cutoffs,
                        width,
                        polarity,
                        dst,
                    );
                }
                dst.end_row(local_y);
            }
        }

        let tmp = prev_slot;
        prev_slot = curr_slot;
        curr_slot = next_slot;
        next_slot = tmp;
    }

    dst.finish_rows();
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(super) fn tile_box_downscaled_runs_range(
    config: TileExtremaConfig,
    polarity: ThresholdPolarity,
    fmt: DirectLumaFormat,
    src_data: &[u8],
    src_stride: usize,
    shift: u32,
    strided_coarse: bool,
    width: usize,
    height: usize,
    row_start: usize,
    row_end: usize,
    work: &mut TileWork,
    dst: &mut CompactRunImage,
    box4_out: Option<&mut [u8]>,
) -> EidosResult<()> {
    match normalize_tile(config.tile) {
        8 => tile_box_downscaled_runs_range_const::<8>(
            config,
            polarity,
            fmt,
            src_data,
            src_stride,
            shift,
            strided_coarse,
            width,
            height,
            row_start,
            row_end,
            work,
            dst,
            box4_out,
        ),
        4 => tile_box_downscaled_runs_range_const::<4>(
            config,
            polarity,
            fmt,
            src_data,
            src_stride,
            shift,
            strided_coarse,
            width,
            height,
            row_start,
            row_end,
            work,
            dst,
            box4_out,
        ),
        _ => tile_box_downscaled_runs_range_const::<2>(
            config,
            polarity,
            fmt,
            src_data,
            src_stride,
            shift,
            strided_coarse,
            width,
            height,
            row_start,
            row_end,
            work,
            dst,
            box4_out,
        ),
    }
}

#[allow(clippy::too_many_arguments)]
fn tile_box_downscaled_runs_range_const<const TILE: usize>(
    config: TileExtremaConfig,
    polarity: ThresholdPolarity,
    fmt: DirectLumaFormat,
    src_data: &[u8],
    src_stride: usize,
    shift: u32,
    strided_coarse: bool,
    width: usize,
    height: usize,
    row_start: usize,
    row_end: usize,
    work: &mut TileWork,
    dst: &mut CompactRunImage,
    mut box4_out: Option<&mut [u8]>,
) -> EidosResult<()> {
    let row_start = row_start.min(height);
    let row_end = row_end.min(height);
    let band_height = row_end.saturating_sub(row_start);
    dst.reset_dimensions(width as u32, band_height as u32)?;
    dst.reserve_runs(width.saturating_mul(band_height).saturating_div(32));
    if band_height == 0 || width == 0 {
        return Ok(());
    }

    let cw = width / 2;
    let ch = height / 2;
    let emit_box4 = TILE == 2 && cw > 0 && ch > 0 && box4_out.is_some();
    let need_mean = emit_box4
        || matches!(
            config.mode,
            TileCutoffMode::GaussianMean { .. }
                | TileCutoffMode::AdaptiveMean { .. }
                | TileCutoffMode::HybridMeanMid { .. }
        );
    let tw = width.div_ceil(TILE);
    let th = height.div_ceil(TILE);
    let (tw_pad, ring_stride) = work.ensure(width, TILE);
    let slot_bytes = TILE * ring_stride;

    #[allow(unsafe_code)]
    let ring: &mut [u8] = unsafe {
        core::slice::from_raw_parts_mut(work.ring_u32.as_mut_ptr().cast::<u8>(), 2 * slot_bytes)
    };

    let ty_start = row_start / TILE;
    let ty_end = row_end.div_ceil(TILE);

    let mut store_box4 = |ty: usize, raw_mean: &[u8]| {
        if emit_box4
            && ty >= ty_start
            && ty < ty_end
            && ty < ch
            && let Some(buf) = box4_out.as_deref_mut()
        {
            let row_off = (ty - ty_start) * cw;
            if let Some(dst_row) = buf.get_mut(row_off..row_off + cw) {
                dst_row.copy_from_slice(&raw_mean[..cw]);
            }
        }
    };

    let min_c = config.min_contrast.max(1);
    let mut slot_range = [(0u8, 0u8); 3];
    let mut slot_h3_ready = [false; 3];
    if ty_start > 0 {
        let prev_ty = ty_start - 1;
        let py0 = prev_ty * TILE;
        let pn = (py0 + TILE).min(height) - py0;
        slot_range[0] = produce_tile_row_downscaled::<TILE>(
            fmt,
            src_data,
            src_stride,
            shift,
            strided_coarse,
            width,
            py0,
            pn,
            &mut ring[0..slot_bytes],
            ring_stride,
            &mut work.raw_min[0..tw_pad],
            &mut work.raw_max[0..tw_pad],
            &mut work.raw_mean[0..tw_pad],
            need_mean,
        );
    }

    let cy0 = ty_start * TILE;
    let cn = (cy0 + TILE).min(height) - cy0;
    slot_range[1] = produce_tile_row_downscaled::<TILE>(
        fmt,
        src_data,
        src_stride,
        shift,
        strided_coarse,
        width,
        cy0,
        cn,
        &mut ring[0..slot_bytes],
        ring_stride,
        &mut work.raw_min[tw_pad..2 * tw_pad],
        &mut work.raw_max[tw_pad..2 * tw_pad],
        &mut work.raw_mean[tw_pad..2 * tw_pad],
        need_mean,
    );
    store_box4(ty_start, &work.raw_mean[tw_pad..tw_pad + tw]);

    let mut curr_ring = 0usize;
    let mut prev_slot = 0usize;
    let mut curr_slot = 1usize;
    let mut next_slot = 2usize;

    for ty in ty_start..ty_end {
        let next_ring = curr_ring ^ 1;
        let p_slot = if ty == 0 { curr_slot } else { prev_slot };
        let next_ty = (ty + 1).min(th - 1);
        let n_slot = if next_ty == ty {
            curr_slot
        } else {
            let ny0 = next_ty * TILE;
            let nn = (ny0 + TILE).min(height) - ny0;
            let n_off = next_slot * tw_pad;
            slot_range[next_slot] = produce_tile_row_downscaled::<TILE>(
                fmt,
                src_data,
                src_stride,
                shift,
                strided_coarse,
                width,
                ny0,
                nn,
                &mut ring[next_ring * slot_bytes..(next_ring + 1) * slot_bytes],
                ring_stride,
                &mut work.raw_min[n_off..n_off + tw_pad],
                &mut work.raw_max[n_off..n_off + tw_pad],
                &mut work.raw_mean[n_off..n_off + tw_pad],
                need_mean,
            );
            slot_h3_ready[next_slot] = false;
            store_box4(next_ty, &work.raw_mean[n_off..n_off + tw]);
            next_slot
        };

        let band_min = slot_range[p_slot]
            .0
            .min(slot_range[curr_slot].0)
            .min(slot_range[n_slot].0);
        let band_max = slot_range[p_slot]
            .1
            .max(slot_range[curr_slot].1)
            .max(slot_range[n_slot].1);
        let any_active = if band_max.wrapping_sub(band_min) < min_c {
            false
        } else {
            ensure_slot_h3(
                work,
                p_slot,
                tw,
                tw_pad,
                need_mean,
                &slot_range,
                &mut slot_h3_ready,
            );
            ensure_slot_h3(
                work,
                curr_slot,
                tw,
                tw_pad,
                need_mean,
                &slot_range,
                &mut slot_h3_ready,
            );
            ensure_slot_h3(
                work,
                n_slot,
                tw,
                tw_pad,
                need_mean,
                &slot_range,
                &mut slot_h3_ready,
            );
            let p_off = p_slot * tw_pad;
            let c_off = curr_slot * tw_pad;
            let n_off = n_slot * tw_pad;
            v3_cutoffs(
                &work.h_min[p_off..p_off + tw],
                &work.h_min[c_off..c_off + tw],
                &work.h_min[n_off..n_off + tw],
                &work.h_max[p_off..p_off + tw],
                &work.h_max[c_off..c_off + tw],
                &work.h_max[n_off..n_off + tw],
                &work.h_mean[p_off..p_off + tw],
                &work.h_mean[c_off..c_off + tw],
                &work.h_mean[n_off..n_off + tw],
                &mut work.cutoffs,
                tw,
                config.min_contrast,
                config.mode,
            )
        };

        let y0_tile = ty * TILE;
        let y0 = y0_tile.max(row_start);
        let y1 = (y0_tile + TILE).min(row_end);
        if !any_active {
            for y in y0..y1 {
                let local_y = y - row_start;
                dst.begin_row(local_y);
                dst.end_row(local_y);
            }
        } else {
            let curr_buf = &ring[curr_ring * slot_bytes..(curr_ring + 1) * slot_bytes];
            for y in y0..y1 {
                let local_y = y - row_start;
                let r = y - y0_tile;
                let row = &curr_buf[r * ring_stride..r * ring_stride + width];
                dst.begin_row(local_y);
                threshold_row_with_cutoffs::<TILE>(row, &work.cutoffs, width, polarity, dst);
                dst.end_row(local_y);
            }
        }

        curr_ring = next_ring;
        let tmp = prev_slot;
        prev_slot = curr_slot;
        curr_slot = next_slot;
        next_slot = tmp;
    }

    dst.finish_rows();
    Ok(())
}

// ============================================================================
// x86_64 AVX2 SIMD kernels
// ============================================================================
