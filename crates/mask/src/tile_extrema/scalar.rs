use super::TileCutoffMode;
use crate::ThresholdPolarity;
use crate::types::{CompactRunImage, RowRun};
use eidos_frame::DirectLumaFormat;

#[inline(always)]
pub(super) fn normalize_tile(tile: usize) -> usize {
    if tile >= 8 {
        8
    } else if tile >= 4 {
        4
    } else {
        2
    }
}

#[inline(always)]
pub(super) fn ravg_u8(a: u8, b: u8) -> u8 {
    ((u16::from(a) + u16::from(b) + 1) >> 1) as u8
}

#[inline(always)]
pub(super) fn prop_cutoff_u8(nmin: u8, nmax: u8, frac_16: u8) -> u8 {
    let p8 = ravg_u8(nmin, nmax);
    if frac_16 >= 8 {
        return p8;
    }
    let p4 = ravg_u8(nmin, p8);
    if frac_16 <= 4 {
        return p4;
    }
    let p6 = ravg_u8(p4, p8);
    match frac_16 {
        5 => ravg_u8(p4, p6),
        6 => p6,
        _ => ravg_u8(p6, p8),
    }
}

/// 1D horizontal 3-tap min/max (+ `[1,2,1]/4` mean when `need_mean`) over `0..tw`.
/// When the tile row is uniform (`row_range.0 == row_range.1`), fills output
/// buffers directly without touching `raw_*` or running the 3-tap filter.
#[inline]
#[allow(clippy::too_many_arguments)]
pub(super) fn h3_filter(
    raw_min: &[u8],
    raw_max: &[u8],
    raw_mean: &[u8],
    h_min: &mut [u8],
    h_max: &mut [u8],
    h_mean: &mut [u8],
    tw: usize,
    need_mean: bool,
    row_range: (u8, u8),
) {
    if tw == 0 {
        return;
    }
    if row_range.0 == row_range.1 {
        let v = row_range.0;
        h_min[..tw].fill(v);
        h_max[..tw].fill(v);
        if need_mean {
            h_mean[..tw].fill(v);
        }
        return;
    }
    if tw == 1 {
        h_min[0] = raw_min[0];
        h_max[0] = raw_max[0];
        if need_mean {
            h_mean[0] = raw_mean[0];
        }
        return;
    }
    h_min[0] = raw_min[0].min(raw_min[1]);
    h_max[0] = raw_max[0].max(raw_max[1]);
    if need_mean {
        h_mean[0] = ravg_u8(ravg_u8(raw_mean[0], raw_mean[1]), raw_mean[0]);
    }
    let mut x = 1usize;
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) && tw >= 34 {
        #[allow(unsafe_code)]
        unsafe {
            x = super::x86::h3_filter_avx2(
                raw_min, raw_max, raw_mean, h_min, h_max, h_mean, tw, need_mean,
            );
        }
    }
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    if super::neon::available() && tw >= 18 {
        #[allow(unsafe_code)]
        unsafe {
            x = super::neon::h3_filter_neon(
                raw_min, raw_max, raw_mean, h_min, h_max, h_mean, tw, need_mean,
            );
        }
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if super::rvv::available() && tw >= 10 {
        #[allow(unsafe_code)]
        unsafe {
            x = super::rvv::h3_filter_rvv(
                raw_min, raw_max, raw_mean, h_min, h_max, h_mean, tw, need_mean,
            );
        }
    }
    let last = tw - 1;
    if x < last {
        let mut mn_p = raw_min[x - 1];
        let mut mn_c = raw_min[x];
        let mut mx_p = raw_max[x - 1];
        let mut mx_c = raw_max[x];
        if need_mean {
            let mut m_p = raw_mean[x - 1];
            let mut m_c = raw_mean[x];
            while x < last {
                let mn_n = raw_min[x + 1];
                let mx_n = raw_max[x + 1];
                let m_n = raw_mean[x + 1];
                h_min[x] = mn_p.min(mn_c).min(mn_n);
                h_max[x] = mx_p.max(mx_c).max(mx_n);
                h_mean[x] = ravg_u8(ravg_u8(m_p, m_n), m_c);
                mn_p = mn_c;
                mn_c = mn_n;
                mx_p = mx_c;
                mx_c = mx_n;
                m_p = m_c;
                m_c = m_n;
                x += 1;
            }
        } else {
            while x < last {
                let mn_n = raw_min[x + 1];
                let mx_n = raw_max[x + 1];
                h_min[x] = mn_p.min(mn_c).min(mn_n);
                h_max[x] = mx_p.max(mx_c).max(mx_n);
                mn_p = mn_c;
                mn_c = mn_n;
                mx_p = mx_c;
                mx_c = mx_n;
                x += 1;
            }
        }
    }
    if need_mean {
        h_mean[last] = ravg_u8(ravg_u8(raw_mean[last - 1], raw_mean[last]), raw_mean[last]);
    }
    h_min[last] = raw_min[last - 1].min(raw_min[last]);
    h_max[last] = raw_max[last - 1].max(raw_max[last]);
}

/// 1D vertical 3-tap min/max + contrast gate + strict upper cutoff `cut[..tw]`.
#[inline]
#[allow(clippy::too_many_arguments)]
pub(super) fn v3_cutoffs(
    h_min_a: &[u8],
    h_min_b: &[u8],
    h_min_c: &[u8],
    h_max_a: &[u8],
    h_max_b: &[u8],
    h_max_c: &[u8],
    h_mean_a: &[u8],
    h_mean_b: &[u8],
    h_mean_c: &[u8],
    cut: &mut [u8],
    tw: usize,
    min_contrast: u8,
    mode: TileCutoffMode,
) -> bool {
    let mut any_active = false;
    let mut x = 0usize;
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) && tw >= 32 {
        #[allow(unsafe_code)]
        unsafe {
            let (done, active) = super::x86::v3_cutoffs_avx2(
                h_min_a,
                h_min_b,
                h_min_c,
                h_max_a,
                h_max_b,
                h_max_c,
                h_mean_a,
                h_mean_b,
                h_mean_c,
                cut,
                tw,
                min_contrast,
                mode,
            );
            x = done;
            any_active = active;
        }
    }
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    if super::neon::available() && tw >= 16 {
        #[allow(unsafe_code)]
        unsafe {
            let (done, active) = super::neon::v3_cutoffs_neon(
                h_min_a,
                h_min_b,
                h_min_c,
                h_max_a,
                h_max_b,
                h_max_c,
                h_mean_a,
                h_mean_b,
                h_mean_c,
                cut,
                tw,
                min_contrast,
                mode,
            );
            x = done;
            any_active = active;
        }
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if super::rvv::available() && tw >= 8 {
        #[allow(unsafe_code)]
        unsafe {
            let (done, active) = super::rvv::v3_cutoffs_rvv(
                h_min_a,
                h_min_b,
                h_min_c,
                h_max_a,
                h_max_b,
                h_max_c,
                h_mean_a,
                h_mean_b,
                h_mean_c,
                cut,
                tw,
                min_contrast,
                mode,
            );
            x = done;
            any_active = active;
        }
    }
    let min_c = min_contrast.max(1);
    if x < tw {
        match mode {
            TileCutoffMode::AdaptiveMean {
                offset,
                range_shift,
            } => {
                let rs = range_shift.min(7);
                while x < tw {
                    let nmin = h_min_a[x].min(h_min_b[x]).min(h_min_c[x]);
                    let nmax = h_max_a[x].max(h_max_b[x]).max(h_max_c[x]);
                    if nmax.wrapping_sub(nmin) >= min_c {
                        let bg = ravg_u8(ravg_u8(h_mean_a[x], h_mean_c[x]), h_mean_b[x]);
                        let eff_off = offset.min(bg >> rs);
                        let c = if bg >= eff_off {
                            bg.saturating_sub(eff_off).saturating_add(1)
                        } else {
                            0
                        };
                        cut[x] = c;
                        if c != 0 {
                            any_active = true;
                        }
                    } else {
                        cut[x] = 0;
                    }
                    x += 1;
                }
            }
            TileCutoffMode::GaussianMean { offset } => {
                while x < tw {
                    let nmin = h_min_a[x].min(h_min_b[x]).min(h_min_c[x]);
                    let nmax = h_max_a[x].max(h_max_b[x]).max(h_max_c[x]);
                    if nmax.wrapping_sub(nmin) >= min_c {
                        let bg = ravg_u8(ravg_u8(h_mean_a[x], h_mean_c[x]), h_mean_b[x]);
                        let c = if bg >= offset {
                            bg.saturating_sub(offset).saturating_add(1)
                        } else {
                            0
                        };
                        cut[x] = c;
                        if c != 0 {
                            any_active = true;
                        }
                    } else {
                        cut[x] = 0;
                    }
                    x += 1;
                }
            }
            TileCutoffMode::HybridMeanMid {
                offset,
                range_shift,
            } => {
                let rs = range_shift.min(7);
                while x < tw {
                    let nmin = h_min_a[x].min(h_min_b[x]).min(h_min_c[x]);
                    let nmax = h_max_a[x].max(h_max_b[x]).max(h_max_c[x]);
                    let range = nmax.wrapping_sub(nmin);
                    if range >= min_c {
                        let mid = ravg_u8(nmin, nmax);
                        let bg = ravg_u8(ravg_u8(h_mean_a[x], h_mean_c[x]), h_mean_b[x]);
                        let base = ravg_u8(mid, bg);
                        let eff_off = offset.min(range >> rs);
                        let c = if base >= eff_off {
                            base.saturating_sub(eff_off).saturating_add(1)
                        } else {
                            0
                        };
                        cut[x] = c;
                        if c != 0 {
                            any_active = true;
                        }
                    } else {
                        cut[x] = 0;
                    }
                    x += 1;
                }
            }
            TileCutoffMode::Extrema { frac_16, bias } => {
                while x < tw {
                    let nmin = h_min_a[x].min(h_min_b[x]).min(h_min_c[x]);
                    let nmax = h_max_a[x].max(h_max_b[x]).max(h_max_c[x]);
                    if nmax.wrapping_sub(nmin) >= min_c {
                        let base = prop_cutoff_u8(nmin, nmax, frac_16);
                        let c = if bias > 0 {
                            base.saturating_add(bias as u8)
                        } else if bias < 0 {
                            base.saturating_sub(bias.unsigned_abs()).max(1)
                        } else {
                            base.max(1)
                        };
                        cut[x] = c;
                        if c != 0 {
                            any_active = true;
                        }
                    } else {
                        cut[x] = 0;
                    }
                    x += 1;
                }
            }
        }
    }
    let pad_end = tw.div_ceil(8) * 8;
    cut[tw..pad_end].fill(0);
    any_active
}

/// Computes per-tile `(min, max, mean)` across `rows` (`1..=TILE` rows),
/// returning the tile row's overall `(row_min, row_max)`.
pub(super) fn reduce_rows_stats<const TILE: usize>(
    rows: &[&[u8]],
    width: usize,
    raw_min: &mut [u8],
    raw_max: &mut [u8],
    raw_mean: &mut [u8],
    need_mean: bool,
) -> (u8, u8) {
    let tw = width.div_ceil(TILE);
    let mut tx = 0usize;
    let mut row_min = u8::MAX;
    let mut row_max = 0u8;
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    if rows.len() == TILE
        && eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2)
        && width >= 32
    {
        #[allow(unsafe_code)]
        unsafe {
            let (done, rmin, rmax) = super::x86::reduce_full_tile_rows_stats_avx2::<TILE>(
                rows, width, raw_min, raw_max, raw_mean, need_mean,
            );
            tx = done;
            row_min = rmin;
            row_max = rmax;
        }
    }
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    if super::neon::available() && rows.len() == TILE && width >= 16 {
        #[allow(unsafe_code)]
        unsafe {
            let (done, rmin, rmax) = super::neon::reduce_full_tile_rows_stats_neon::<TILE>(
                rows, width, raw_min, raw_max, raw_mean, need_mean,
            );
            tx = done;
            row_min = rmin;
            row_max = rmax;
        }
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if super::rvv::available() && rows.len() == TILE && width >= TILE {
        #[allow(unsafe_code)]
        unsafe {
            let (done, rmin, rmax) = super::rvv::reduce_full_tile_rows_stats_rvv::<TILE>(
                rows, width, raw_min, raw_max, raw_mean, need_mean,
            );
            tx = done;
            row_min = rmin;
            row_max = rmax;
        }
    }
    #[cfg(target_pointer_width = "32")]
    if tx == 0 && rows.len() == TILE && width >= 4 {
        let (done, rmin, rmax) = super::swar32::reduce_full_tile_rows_stats_swar32::<TILE>(
            rows, width, raw_min, raw_max, raw_mean, need_mean,
        );
        tx = done;
        row_min = rmin;
        row_max = rmax;
    }
    let n_rows = rows.len() as u32;
    while tx < tw {
        let x0 = tx * TILE;
        let x1 = (x0 + TILE).min(width);
        let mut mn = u8::MAX;
        let mut mx = 0u8;
        let mut sum = 0u32;
        for row in rows {
            for &px in &row[x0..x1] {
                mn = mn.min(px);
                mx = mx.max(px);
                sum += u32::from(px);
            }
        }
        raw_min[tx] = mn;
        raw_max[tx] = mx;
        row_min = row_min.min(mn);
        row_max = row_max.max(mx);
        if need_mean {
            let count = (x1 - x0) as u32 * n_rows;
            raw_mean[tx] = ((sum + (count >> 1)) / count.max(1)) as u8;
        }
        tx += 1;
    }
    (row_min, row_max)
}

/// Fused downscale of `n_rows` (`1..=TILE`) directly into `ring_slot`,
/// simultaneously reducing per-tile `(min, max, mean)` and returning the
/// tile row's overall `(row_min, row_max)`.
#[allow(clippy::too_many_arguments)]
pub(super) fn produce_tile_row_downscaled<const TILE: usize>(
    fmt: DirectLumaFormat,
    src_data: &[u8],
    src_stride: usize,
    shift: u32,
    strided_coarse: bool,
    width: usize,
    y0: usize,
    n_rows: usize,
    ring_slot: &mut [u8],
    ring_stride: usize,
    raw_min: &mut [u8],
    raw_max: &mut [u8],
    raw_mean: &mut [u8],
    need_mean: bool,
) -> (u8, u8) {
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    if shift == 1
        && fmt == DirectLumaFormat::Plane1Bpp
        && n_rows == TILE
        && eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2)
        && width >= 32
    {
        #[allow(unsafe_code)]
        unsafe {
            return super::x86::box2_tile_row_stats_avx2::<TILE>(
                src_data,
                src_stride,
                width,
                y0,
                ring_slot,
                ring_stride,
                raw_min,
                raw_max,
                raw_mean,
                need_mean,
            );
        }
    }
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    if super::neon::available()
        && shift == 1
        && fmt == DirectLumaFormat::Plane1Bpp
        && n_rows == TILE
        && width >= 16
    {
        #[allow(unsafe_code)]
        unsafe {
            return super::neon::box2_tile_row_stats_neon::<TILE>(
                src_data,
                src_stride,
                width,
                y0,
                ring_slot,
                ring_stride,
                raw_min,
                raw_max,
                raw_mean,
                need_mean,
            );
        }
    }
    #[cfg(target_pointer_width = "32")]
    if shift == 1
        && fmt == DirectLumaFormat::Plane1Bpp
        && TILE == 2
        && n_rows == 2
        && width >= 4
        && (src_data.as_ptr() as usize & 3) == 0
        && (src_stride & 3) == 0
    {
        return super::swar32::box2_tile_row_stats_swar32(
            src_data,
            src_stride,
            width,
            y0,
            ring_slot,
            ring_stride,
            raw_min,
            raw_max,
            raw_mean,
            need_mean,
        );
    }

    let src_row_bytes = (width << shift) * fmt.bytes_per_pixel();
    for r in 0..n_rows {
        let y = y0 + r;
        let dst_row = &mut ring_slot[r * ring_stride..r * ring_stride + width];
        if shift == 1 {
            let s0 = (y * 2) * src_stride;
            let s1 = s0 + src_stride;
            if let (Some(r0), Some(r1)) = (
                src_data.get(s0..s0 + src_row_bytes),
                src_data.get(s1..s1 + src_row_bytes),
            ) {
                eidos_frame::box2_row_direct(fmt, r0, r1, dst_row, width);
            }
        } else if strided_coarse {
            let (s0, s1) = match fmt {
                DirectLumaFormat::Bayer8 => {
                    let r2 = (y * 4 + 2) * src_stride;
                    (r2, r2 + src_stride)
                }
                _ => {
                    let r2 = (y * 4 + 2) * src_stride;
                    (r2, r2)
                }
            };
            if let (Some(r0), Some(r1)) = (
                src_data.get(s0..s0 + src_row_bytes),
                src_data.get(s1..s1 + src_row_bytes),
            ) {
                eidos_frame::box4_coarse_row_direct(fmt, r0, r1, dst_row, width);
            }
        } else {
            let s0 = (y * 4) * src_stride;
            let s1 = s0 + src_stride;
            let s2 = s1 + src_stride;
            let s3 = s2 + src_stride;
            if let (Some(r0), Some(r1), Some(r2), Some(r3)) = (
                src_data.get(s0..s0 + src_row_bytes),
                src_data.get(s1..s1 + src_row_bytes),
                src_data.get(s2..s2 + src_row_bytes),
                src_data.get(s3..s3 + src_row_bytes),
            ) {
                eidos_frame::box4_row_direct(fmt, r0, r1, r2, r3, dst_row, width);
            }
        }
    }
    let mut row_ptrs: [&[u8]; 8] = [&[]; 8];
    for (r, slot) in row_ptrs.iter_mut().enumerate().take(n_rows) {
        *slot = &ring_slot[r * ring_stride..r * ring_stride + width];
    }
    reduce_rows_stats::<TILE>(
        &row_ptrs[..n_rows],
        width,
        raw_min,
        raw_max,
        raw_mean,
        need_mean,
    )
}

/// Emits foreground runs for one row `row[..width]` using per-tile cutoffs.
#[inline]
pub(super) fn threshold_row_with_cutoffs<const TILE: usize>(
    row: &[u8],
    cut: &[u8],
    width: usize,
    polarity: ThresholdPolarity,
    runs: &mut CompactRunImage,
) {
    const NO_RUN: usize = usize::MAX;
    let invert = polarity == ThresholdPolarity::BinaryInv;
    let mut run_start = NO_RUN;
    #[allow(unused_mut)]
    let mut x = 0usize;

    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if invert && super::rvv::available() && width >= TILE {
        #[allow(unsafe_code)]
        unsafe {
            x = super::rvv::threshold_row_inv_rvv::<TILE>(row, cut, width, &mut run_start, runs);
        }
    }

    let tw = width.div_ceil(TILE);
    runs.with_reserved_row(width / 2 + 2, |writer| {
        #[cfg(all(feature = "x86", target_arch = "x86_64"))]
        if x == 0
            && invert
            && eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2)
            && width >= 32
        {
            #[allow(unsafe_code)]
            unsafe {
                x = super::x86::threshold_row_inv_avx2::<TILE>(
                    row,
                    cut,
                    width,
                    &mut run_start,
                    writer,
                );
            }
        }

        #[cfg(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ))]
        if x == 0 && invert && super::neon::available() && width >= 16 {
            #[allow(unsafe_code)]
            unsafe {
                x = super::neon::threshold_row_inv_neon::<TILE>(
                    row,
                    cut,
                    width,
                    &mut run_start,
                    writer,
                );
            }
        }

        let mut tx = x / TILE;
        if tx < tw {
            let row_aligned = (row.as_ptr() as usize) & 3 == 0;
            let cut_aligned = (cut.as_ptr() as usize) & 3 == 0;
            let mut local_start = run_start;
            while tx < tw {
                // Bulk-skip 4 flat tiles (`4 * TILE` pixels) in a single 32-bit load.
                if cut_aligned && (tx & 3) == 0 && tx + 4 <= tw {
                    #[allow(unsafe_code)]
                    let c4 = unsafe { core::ptr::read(cut.as_ptr().add(tx).cast::<u32>()) };
                    if c4 == 0 {
                        if local_start != NO_RUN {
                            writer.push(RowRun {
                                start_x: local_start as u16,
                                end_x: (tx * TILE) as u16,
                            });
                            local_start = NO_RUN;
                        }
                        tx += 4;
                        continue;
                    }
                    // Fast aligned 32-bit 4-pixel word threshold for TILE == 2 (2 tiles per u32).
                    if TILE == 2 && invert && row_aligned && (tx * 2 + 8) <= width {
                        let x0 = tx * 2;
                        let c0 = (c4 & 0xFF) as u8;
                        let c1 = ((c4 >> 8) & 0xFF) as u8;
                        let c2 = ((c4 >> 16) & 0xFF) as u8;
                        let c3 = (c4 >> 24) as u8;
                        #[allow(unsafe_code)]
                        let (w0, w1) = unsafe {
                            let p = row.as_ptr().add(x0).cast::<u32>();
                            (
                                u32::from_le(core::ptr::read(p)),
                                u32::from_le(core::ptr::read(p.add(1))),
                            )
                        };
                        let bits = u32::from(((w0 & 0xFF) as u8) < c0)
                            | (u32::from((((w0 >> 8) & 0xFF) as u8) < c0) << 1)
                            | (u32::from((((w0 >> 16) & 0xFF) as u8) < c1) << 2)
                            | (u32::from(((w0 >> 24) as u8) < c1) << 3)
                            | (u32::from(((w1 & 0xFF) as u8) < c2) << 4)
                            | (u32::from((((w1 >> 8) & 0xFF) as u8) < c2) << 5)
                            | (u32::from((((w1 >> 16) & 0xFF) as u8) < c3) << 6)
                            | (u32::from(((w1 >> 24) as u8) < c3) << 7);
                        local_start = append_bit_runs_reserved(bits, 8, x0, local_start, writer);
                        tx += 4;
                        continue;
                    }
                }
                let c = cut[tx];
                let x0 = tx * TILE;
                let x1 = (x0 + TILE).min(width);
                if c == 0 {
                    if local_start != NO_RUN {
                        writer.push(RowRun {
                            start_x: local_start as u16,
                            end_x: x0 as u16,
                        });
                        local_start = NO_RUN;
                    }
                    tx += 1;
                    continue;
                }
                let mut bits = 0u32;
                if invert {
                    for (i, &px) in row[x0..x1].iter().enumerate() {
                        bits |= u32::from(px < c) << i;
                    }
                } else {
                    for (i, &px) in row[x0..x1].iter().enumerate() {
                        bits |= u32::from(px >= c) << i;
                    }
                }
                local_start = append_bit_runs_reserved(bits, x1 - x0, x0, local_start, writer);
                tx += 1;
            }
            run_start = local_start;
        }
        if run_start != NO_RUN {
            writer.push(RowRun {
                start_x: run_start as u16,
                end_x: width as u16,
            });
        }
    });
}

#[inline(always)]
pub(super) fn append_bit_runs_reserved(
    mut bits: u32,
    len: usize,
    base_x: usize,
    mut run_start: usize,
    writer: &mut crate::types::ReservedRowRuns<'_>,
) -> usize {
    const NO_RUN: usize = usize::MAX;
    if bits == 0 {
        if run_start != NO_RUN {
            writer.push(RowRun {
                start_x: run_start as u16,
                end_x: base_x as u16,
            });
            return NO_RUN;
        }
        return NO_RUN;
    }
    let full_mask = if len >= 32 {
        u32::MAX
    } else {
        (1u32 << len) - 1
    };
    if bits == full_mask {
        if run_start == NO_RUN {
            run_start = base_x;
        }
        return run_start;
    }
    let mut pos = 0usize;
    if run_start != NO_RUN {
        let ones = bits.trailing_ones() as usize;
        if ones == len {
            return run_start;
        }
        writer.push(RowRun {
            start_x: run_start as u16,
            end_x: (base_x + ones) as u16,
        });
        bits >>= ones;
        pos += ones;
    }
    while bits != 0 {
        let zeros = bits.trailing_zeros() as usize;
        pos += zeros;
        bits >>= zeros;
        let ones = bits.trailing_ones() as usize;
        let start = base_x + pos;
        if pos + ones == len {
            return start;
        }
        writer.push(RowRun {
            start_x: start as u16,
            end_x: (start + ones) as u16,
        });
        pos += ones;
        bits >>= ones;
    }
    NO_RUN
}
