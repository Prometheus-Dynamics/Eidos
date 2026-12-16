//! Vectorised bilinear row warping for the plane sweep (`eidos-frame`'s
//! `F32x` / `I32x` layer).
//!
//! Compiled with the `simd`, `x86` or `neon` feature; produces the exact same
//! bytes as the scalar `view_warp_rows` loop, bit for bit.

use alloc::vec::Vec;

use eidos_frame::vector::{F32Of, F32x, I32x, MAX_LANES, U8Kernel, U8x, dispatch};

use crate::sweep::spans::RowSpans;

/// Bilinearly warps the `warp` spans of `rows` from `data` (`src_width x
/// src_height`, `image_stride`) into `padded` (reference grid `width x height`,
/// stride `width + 2 * radius`, offset `(radius, radius)`) and records `seen`
/// (`1` inside, `0` outside), matching the scalar `view_warp_rows` loop bit
/// for bit in a single SIMD dispatch.
#[allow(clippy::too_many_arguments)]
pub(crate) fn warp_rows(
    data: &[u8],
    image_stride: usize,
    src_width: usize,
    src_height: usize,
    width: usize,
    radius: usize,
    blended: &[[f32; 2]],
    xs_nodes: &[usize],
    xs_cell: &[(usize, f32)],
    ys_cell: &[(usize, f32)],
    warp: &RowSpans,
    rows: core::ops::Range<usize>,
    row_nodes: &mut Vec<[f32; 2]>,
    padded: &mut [u8],
    seen: &mut [u8],
) {
    struct Job<'a> {
        data: &'a [u8],
        image_stride: usize,
        src_width: usize,
        src_height: usize,
        width: usize,
        radius: usize,
        blended: &'a [[f32; 2]],
        xs_nodes: &'a [usize],
        xs_cell: &'a [(usize, f32)],
        ys_cell: &'a [(usize, f32)],
        warp: &'a RowSpans,
        rows: core::ops::Range<usize>,
        row_nodes: &'a mut Vec<[f32; 2]>,
        padded: &'a mut [u8],
        seen: &'a mut [u8],
    }
    impl U8Kernel for Job<'_> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            warp_rows_lanes::<F32Of<V>>(
                self.data,
                self.image_stride,
                self.src_width,
                self.src_height,
                self.width,
                self.radius,
                self.blended,
                self.xs_nodes,
                self.xs_cell,
                self.ys_cell,
                self.warp,
                self.rows,
                self.row_nodes,
                self.padded,
                self.seen,
            );
        }
    }
    let _ = dispatch(Job {
        data,
        image_stride,
        src_width,
        src_height,
        width,
        radius,
        blended,
        xs_nodes,
        xs_cell,
        ys_cell,
        warp,
        rows,
        row_nodes,
        padded,
        seen,
    });
}

/// Unchecked interior fixed-point bilinear sample (bit-identical to
/// `crate::sweep::sample_interior`), for callers that have already verified
/// `0 <= x256 < (src_width - 1) * 256`, `0 <= y256 < (src_height - 1) * 256`,
/// and `data.len() >= (src_height - 1) * image_stride + src_width`.
#[allow(unsafe_code)]
#[inline(always)]
unsafe fn sample_interior_unchecked(
    data_ptr: *const u8,
    image_stride: usize,
    x256: f32,
    y256: f32,
) -> u8 {
    let (xi, yi) = (x256 as i32 as u32, y256 as i32 as u32);
    let at = (yi >> 8) as usize * image_stride + (xi >> 8) as usize;
    let (fx, fy) = ((xi & 255) as i32, (yi & 255) as i32);
    // SAFETY: caller verified `at + image_stride + 1 < data.len()`.
    let (p00, p01, p10, p11) = unsafe {
        (
            i32::from(*data_ptr.add(at)),
            i32::from(*data_ptr.add(at + 1)),
            i32::from(*data_ptr.add(at + image_stride)),
            i32::from(*data_ptr.add(at + image_stride + 1)),
        )
    };
    let top = (p00 << 8) + fx * (p01 - p00);
    let bottom = (p10 << 8) + fx * (p11 - p10);
    (((top << 8) + fy * (bottom - top) + (1 << 15)) >> 16) as u8
}

#[allow(clippy::too_many_arguments, unsafe_code)]
#[inline(always)]
fn warp_rows_lanes<F: F32x>(
    data: &[u8],
    image_stride: usize,
    src_width: usize,
    src_height: usize,
    width: usize,
    radius: usize,
    blended: &[[f32; 2]],
    xs_nodes: &[usize],
    xs_cell: &[(usize, f32)],
    ys_cell: &[(usize, f32)],
    warp: &RowSpans,
    rows: core::ops::Range<usize>,
    row_nodes: &mut Vec<[f32; 2]>,
    padded: &mut [u8],
    seen: &mut [u8],
) {
    let gw = xs_nodes.len();
    let pad_stride = width + 2 * radius;
    let (max_x, max_y) = ((src_width - 1) as f32, (src_height - 1) as f32);
    let data_ok = src_height >= 2
        && src_width >= 2
        && data.len() >= (src_height - 1) * image_stride + src_width;
    let data_ptr = data.as_ptr();
    // Use direct L1D loads + fixed-point integer bilinear instead of hardware
    // gather (`vpgatherdd` is microcoded on modern x86 and stalls on 2-px cells).
    // SIMD F32x still accelerates coordinate generation for wide spans (`>= LANES`).
    let mut ramp_arr = [0.0f32; MAX_LANES];
    for (k, slot) in ramp_arr.iter_mut().take(F::LANES).enumerate() {
        *slot = k as f32;
    }
    let v_ramp = F::load(&ramp_arr);
    let v_step_t = F::splat(F::LANES as f32);

    let node_interior = |p: [f32; 2]| p[0] >= 0.0 && p[1] >= 0.0 && p[0] < max_x && p[1] < max_y;

    for y in rows {
        let spans = warp.row(y);
        if spans.is_empty() {
            continue;
        }
        let (j, ty) = ys_cell[y];
        let first_cell = xs_cell[spans[0].0].0;
        let last_cell = xs_cell[spans[spans.len() - 1].1 - 1].0 + 1;
        if row_nodes.len() < gw {
            row_nodes.resize(gw, [0.0; 2]);
        }
        let b0 = &blended[j * gw..];
        let b1 = &blended[(j + 1) * gw..];
        for idx in first_cell..=last_cell {
            let (a, b) = (b0[idx], b1[idx]);
            row_nodes[idx] = [a[0] + (b[0] - a[0]) * ty, a[1] + (b[1] - a[1]) * ty];
        }
        let warped_row = (y + radius) * pad_stride + radius;
        let seen_row = y * width;
        for &(x0, x1) in spans {
            let i_start = xs_cell[x0].0;
            let i_end = xs_cell[x1 - 1].0;
            let mut i = i_start;
            while i <= i_end {
                // Fast batched interior path for consecutive full 2-pixel cells
                // (e.g. `grid_step = 2` wide-angle rig sweeps): checks node bounds
                // once per node and samples 8 pixels per iteration with zero
                // per-pixel slice bounds checks.
                if data_ok && i + 4 <= i_end && i + 5 < gw {
                    let cx0 = xs_nodes[i];
                    if cx0 >= x0
                        && xs_nodes[i + 4] <= x1
                        && xs_nodes[i + 4] - cx0 == 8
                        && xs_nodes[i + 1] == cx0 + 2
                        && xs_nodes[i + 2] == cx0 + 4
                        && xs_nodes[i + 3] == cx0 + 6
                        && node_interior(row_nodes[i])
                        && node_interior(row_nodes[i + 1])
                        && node_interior(row_nodes[i + 2])
                        && node_interior(row_nodes[i + 3])
                        && node_interior(row_nodes[i + 4])
                    {
                        let dst = &mut padded[warped_row + cx0..warped_row + cx0 + 8];
                        let mut k = 0usize;
                        while k < 4 {
                            let a = row_nodes[i + k];
                            let b = row_nodes[i + k + 1];
                            let (ax, ay) = (a[0] * 256.0, a[1] * 256.0);
                            let (sx, sy) =
                                (((b[0] - a[0]) * 0.5) * 256.0, ((b[1] - a[1]) * 0.5) * 256.0);
                            // SAFETY: `data_ok` and both endpoints `a, b` are strictly interior.
                            unsafe {
                                dst[2 * k] =
                                    sample_interior_unchecked(data_ptr, image_stride, ax, ay);
                                dst[2 * k + 1] = sample_interior_unchecked(
                                    data_ptr,
                                    image_stride,
                                    ax + sx,
                                    ay + sy,
                                );
                            }
                            k += 1;
                        }
                        seen[seen_row + cx0..seen_row + cx0 + 8].fill(1);
                        i += 4;
                        continue;
                    }
                }
                let (cell_x0, cell_x1) = (xs_nodes[i], xs_nodes[i + 1]);
                let last = if i + 2 == gw { cell_x1 + 1 } else { cell_x1 };
                let (xa, xb) = (x0.max(cell_x0), x1.min(last));
                if xa >= xb {
                    i += 1;
                    continue;
                }
                let (a, b) = (row_nodes[i], row_nodes[i + 1]);
                let span_u = (cell_x1 - cell_x0).max(1);
                // Exact IEEE-754 reciprocal for common power-of-2 grid steps (1, 2, 4, 8),
                // avoiding slow floating-point division in the inner cell loop.
                let step = match span_u {
                    1 => [b[0] - a[0], b[1] - a[1]],
                    2 => [(b[0] - a[0]) * 0.5, (b[1] - a[1]) * 0.5],
                    4 => [(b[0] - a[0]) * 0.25, (b[1] - a[1]) * 0.25],
                    8 => [(b[0] - a[0]) * 0.125, (b[1] - a[1]) * 0.125],
                    _ => {
                        let span = span_u as f32;
                        [(b[0] - a[0]) / span, (b[1] - a[1]) / span]
                    }
                };
                let t0 = (xa - cell_x0) as f32;
                let t1 = (xb - 1 - cell_x0) as f32;
                let (px0, py0) = (a[0] + step[0] * t0, a[1] + step[1] * t0);
                let (px1, py1) = (a[0] + step[0] * t1, a[1] + step[1] * t1);
                let in_interior = px0 >= 0.0
                    && py0 >= 0.0
                    && px0 < max_x
                    && py0 < max_y
                    && px1 >= 0.0
                    && py1 >= 0.0
                    && px1 < max_x
                    && py1 < max_y;
                if in_interior {
                    let (ax, ay) = (a[0] * 256.0, a[1] * 256.0);
                    let (sx, sy) = (step[0] * 256.0, step[1] * 256.0);
                    let dst = &mut padded[warped_row + xa..warped_row + xb];
                    let len = dst.len();
                    if len == 2 && xa == cell_x0 && data_ok {
                        // SAFETY: `data_ok` and `in_interior` guarantee valid 2x2 reads.
                        unsafe {
                            dst[0] = sample_interior_unchecked(data_ptr, image_stride, ax, ay);
                            dst[1] =
                                sample_interior_unchecked(data_ptr, image_stride, ax + sx, ay + sy);
                        }
                        let s = &mut seen[seen_row + xa..seen_row + xb];
                        s[0] = 1;
                        s[1] = 1;
                        i += 1;
                        continue;
                    }
                    let mut off = 0usize;
                    let mut t = t0;
                    if F::LANES > 1 && len >= F::LANES && data_ok {
                        let v_ax = F::splat(ax);
                        let v_ay = F::splat(ay);
                        let v_sx = F::splat(sx);
                        let v_sy = F::splat(sy);
                        let mut vt = F::splat(t).add(v_ramp);
                        let mut xi_arr = [0i32; MAX_LANES];
                        let mut yi_arr = [0i32; MAX_LANES];
                        while off + F::LANES <= len {
                            v_ax.add(v_sx.mul(vt)).to_i32_trunc().store(&mut xi_arr);
                            v_ay.add(v_sy.mul(vt)).to_i32_trunc().store(&mut yi_arr);
                            for k in 0..F::LANES {
                                let xi = xi_arr[k] as u32;
                                let yi = yi_arr[k] as u32;
                                let at = (yi >> 8) as usize * image_stride + (xi >> 8) as usize;
                                let (fx, fy) = ((xi & 255) as i32, (yi & 255) as i32);
                                // SAFETY: `data_ok` and `in_interior` guarantee `at + image_stride + 1 < data.len()`.
                                let (p00, p01, p10, p11) = unsafe {
                                    (
                                        i32::from(*data_ptr.add(at)),
                                        i32::from(*data_ptr.add(at + 1)),
                                        i32::from(*data_ptr.add(at + image_stride)),
                                        i32::from(*data_ptr.add(at + image_stride + 1)),
                                    )
                                };
                                let top = (p00 << 8) + fx * (p01 - p00);
                                let bot = (p10 << 8) + fx * (p11 - p10);
                                dst[off + k] =
                                    (((top << 8) + fy * (bot - top) + (1 << 15)) >> 16) as u8;
                            }
                            off += F::LANES;
                            vt = vt.add(v_step_t);
                            t += F::LANES as f32;
                        }
                    }
                    if data_ok {
                        for d in &mut dst[off..] {
                            // SAFETY: `data_ok` and `in_interior` guarantee valid 2x2 reads.
                            *d = unsafe {
                                sample_interior_unchecked(
                                    data_ptr,
                                    image_stride,
                                    ax + sx * t,
                                    ay + sy * t,
                                )
                            };
                            t += 1.0;
                        }
                    } else {
                        for d in &mut dst[off..] {
                            *d = crate::sweep::sample_interior(
                                data,
                                image_stride,
                                ax + sx * t,
                                ay + sy * t,
                            );
                            t += 1.0;
                        }
                    }
                    seen[seen_row + xa..seen_row + xb].fill(1);
                    i += 1;
                    continue;
                }
                for x in xa..xb {
                    let t = (x - cell_x0) as f32;
                    let (px, py) = (a[0] + step[0] * t, a[1] + step[1] * t);
                    let inside = px >= 0.0 && py >= 0.0 && px <= max_x && py <= max_y;
                    padded[warped_row + x] = if inside {
                        crate::sweep::sample_raw(
                            data,
                            image_stride,
                            (src_width, src_height),
                            px,
                            py,
                        )
                    } else {
                        0
                    };
                    seen[seen_row + x] = u8::from(inside);
                }
                i += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sweep::{sample_interior, sample_raw};

    fn noise(seed: &mut u64) -> u8 {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        (*seed >> 24) as u8
    }

    fn grid_axis(len: usize, step: usize) -> (Vec<usize>, Vec<(usize, f32)>) {
        let mut nodes = Vec::new();
        let mut x = 0usize;
        while x < len - 1 {
            nodes.push(x);
            x += step;
        }
        nodes.push(len - 1);
        let mut cell = Vec::with_capacity(len);
        let mut idx = 0usize;
        for p in 0..len {
            while idx + 2 < nodes.len() && p >= nodes[idx + 1] {
                idx += 1;
            }
            let span = (nodes[idx + 1] - nodes[idx]).max(1) as f32;
            cell.push((idx, (p - nodes[idx]) as f32 / span));
        }
        (nodes, cell)
    }

    #[allow(clippy::too_many_arguments)]
    fn warp_rows_scalar(
        data: &[u8],
        image_stride: usize,
        width: usize,
        height: usize,
        radius: usize,
        blended: &[[f32; 2]],
        xs_nodes: &[usize],
        xs_cell: &[(usize, f32)],
        ys_cell: &[(usize, f32)],
        warp: &RowSpans,
        rows: core::ops::Range<usize>,
        padded: &mut [u8],
        seen: &mut [u8],
    ) {
        let gw = xs_nodes.len();
        let stride = width + 2 * radius;
        let (max_x, max_y) = ((width - 1) as f32, (height - 1) as f32);
        let mut row_nodes = Vec::with_capacity(gw);
        for y in rows {
            let spans = warp.row(y);
            if spans.is_empty() {
                continue;
            }
            let (j, ty) = ys_cell[y];
            row_nodes.clear();
            row_nodes.extend(
                blended[j * gw..(j + 1) * gw]
                    .iter()
                    .zip(&blended[(j + 1) * gw..(j + 2) * gw])
                    .map(|(a, b)| [a[0] + (b[0] - a[0]) * ty, a[1] + (b[1] - a[1]) * ty]),
            );
            let warped_row = (y + radius) * stride + radius;
            for &(x0, x1) in spans {
                for i in xs_cell[x0].0..=xs_cell[x1 - 1].0 {
                    let (cell_x0, cell_x1) = (xs_nodes[i], xs_nodes[i + 1]);
                    let last = if i + 2 == gw { cell_x1 + 1 } else { cell_x1 };
                    let (xa, xb) = (x0.max(cell_x0), x1.min(last));
                    let (a, b) = (row_nodes[i], row_nodes[i + 1]);
                    let span = (cell_x1 - cell_x0).max(1) as f32;
                    let step = [(b[0] - a[0]) / span, (b[1] - a[1]) / span];
                    let interior = |x: usize| {
                        let t = (x - cell_x0) as f32;
                        let (px, py) = (a[0] + step[0] * t, a[1] + step[1] * t);
                        px >= 0.0 && py >= 0.0 && px < max_x && py < max_y
                    };
                    if xa < xb && interior(xa) && interior(xb - 1) {
                        let (ax, ay) = (a[0] * 256.0, a[1] * 256.0);
                        let (sx, sy) = (step[0] * 256.0, step[1] * 256.0);
                        let mut t = (xa - cell_x0) as f32;
                        for d in &mut padded[warped_row + xa..warped_row + xb] {
                            *d = sample_interior(data, image_stride, ax + sx * t, ay + sy * t);
                            t += 1.0;
                        }
                        seen[y * width + xa..y * width + xb].fill(1);
                        continue;
                    }
                    for x in xa..xb {
                        let t = (x - cell_x0) as f32;
                        let (px, py) = (a[0] + step[0] * t, a[1] + step[1] * t);
                        let inside = px >= 0.0 && py >= 0.0 && px <= max_x && py <= max_y;
                        padded[warped_row + x] = if inside {
                            sample_raw(data, image_stride, (width, height), px, py)
                        } else {
                            0
                        };
                        seen[y * width + x] = u8::from(inside);
                    }
                }
            }
        }
    }

    #[test]
    fn warp_rows_matches_scalar() {
        crate::accel::conform_all(
            &[
                ("eidos.depth.plane_sweep", daedalus_accel::Backend::Neon32),
                ("eidos.depth.plane_sweep", daedalus_accel::Backend::Rvv),
                ("eidos.depth.plane_sweep", daedalus_accel::Backend::Neon64),
                ("eidos.depth.plane_sweep", daedalus_accel::Backend::X86Avx2),
                ("eidos.depth.plane_sweep", daedalus_accel::Backend::X86Sse2),
            ],
            || {
                let mut seed = 0x51a7_cafe_beef_0042u64;
                for &(width, height, stride_pad, step, radius) in &[
                    (64usize, 40usize, 0usize, 16usize, 3usize),
                    (53, 29, 11, 12, 2),
                    (19, 13, 5, 8, 1),
                    (5, 4, 0, 4, 1),
                ] {
                    let image_stride = width + stride_pad;
                    let data: Vec<u8> = (0..image_stride * height)
                        .map(|_| noise(&mut seed))
                        .collect();
                    let (xs_nodes, xs_cell) = grid_axis(width, step);
                    let (ys_nodes, ys_cell) = grid_axis(height, step);
                    let gw = xs_nodes.len();
                    let gh = ys_nodes.len();
                    let mut blended = Vec::with_capacity(gw * gh);
                    for &yn in &ys_nodes {
                        for &xn in &xs_nodes {
                            // Slightly shifted & tilted grid crossing interior,
                            // right/bottom border, and out-of-bounds pixels.
                            let dx = (noise(&mut seed) as f32 / 255.0 - 0.5) * 3.5;
                            let dy = (noise(&mut seed) as f32 / 255.0 - 0.5) * 3.5;
                            blended.push([xn as f32 * 0.94 + dx + 0.3, yn as f32 * 0.95 + dy]);
                        }
                    }
                    // Inject one NaN node on the larger grid to verify NaN handling.
                    if gw >= 3 && gh >= 3 {
                        blended[gw - 1] = [f32::NAN, f32::NAN];
                    }
                    let tiles_x = width.div_ceil(16);
                    let tiles_y = height.div_ceil(16);
                    let tile_on: Vec<bool> = (0..tiles_x * tiles_y)
                        .map(|_| noise(&mut seed) & 3 != 0)
                        .collect();
                    let mut spans = RowSpans::default();
                    spans.set_tiles(&tile_on, tiles_x, 16, width, height);

                    let pad_len = (width + 2 * radius) * (height + 2 * radius) + 64;
                    let mut scalar_pad = vec![0xA5u8; pad_len];
                    let mut scalar_seen = vec![0x5Au8; width * height];
                    let mut simd_pad = vec![0xA5u8; pad_len];
                    let mut simd_seen = vec![0x5Au8; width * height];
                    let mut row_nodes = Vec::new();

                    let mid = height / 2;
                    for rows in [0..mid, mid..height] {
                        warp_rows_scalar(
                            &data,
                            image_stride,
                            width,
                            height,
                            radius,
                            &blended,
                            &xs_nodes,
                            &xs_cell,
                            &ys_cell,
                            &spans,
                            rows.clone(),
                            &mut scalar_pad,
                            &mut scalar_seen,
                        );
                        warp_rows(
                            &data,
                            image_stride,
                            width,
                            height,
                            width,
                            radius,
                            &blended,
                            &xs_nodes,
                            &xs_cell,
                            &ys_cell,
                            &spans,
                            rows,
                            &mut row_nodes,
                            &mut simd_pad,
                            &mut simd_seen,
                        );
                    }
                    assert_eq!(scalar_pad, simd_pad, "pad {width}x{height} +{stride_pad}");
                    assert_eq!(
                        scalar_seen, simd_seen,
                        "seen {width}x{height} +{stride_pad}"
                    );
                }
            },
        );
    }
}
