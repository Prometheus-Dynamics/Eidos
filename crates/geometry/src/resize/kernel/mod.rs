//! Cubic and Lanczos3 resize in OpenCV's `resize` arithmetic: half-pixel
//! source coordinates (`(d + 0.5) * scale - 0.5` in `f32`, no clamp), tap
//! weights rounded to 11-bit fixed point (`INTER_RESIZE_COEF_BITS`), an
//! integer horizontal then vertical sum, and `(sum + 2^21) >> 22` with
//! saturation. Taps past the source (or ROI) edge repeat the edge pixel.
//! OpenCV's vectorized vertical pass rounds in `f32`, so it can land one
//! level away where a sum sits on a rounding tie.

use super::*;
use crate::interp_weights::{MAX_TAPS, SeparableKernel};
#[allow(unused_imports)]
use eidos_core::prelude::*;

mod lanes;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;

const COEF_SCALE: f32 = 2048.0;
const ROUND_SHIFT: u32 = 22;

/// Per-output-coordinate taps of one axis: `taps` clamped source indices
/// (absolute frame coordinates) and their fixed-point weights.
#[derive(Clone, Debug, Default)]
pub(crate) struct ResizeKernelAxis {
    index: Vec<u32>,
    coef: Vec<i16>,
}

/// Reusable axis tables for [`resize_kernel`].
#[derive(Clone, Debug, Default)]
pub(crate) struct ResizeKernelTables {
    x: ResizeKernelAxis,
    y: ResizeKernelAxis,
    lanes: lanes::LaneTables,
}

impl ResizeKernelTables {
    pub(crate) fn scratch_bytes(&self) -> usize {
        let indices = self.x.index.capacity() + self.y.index.capacity();
        let coefs = self.x.coef.capacity() + self.y.coef.capacity();
        indices * core::mem::size_of::<u32>()
            + coefs * core::mem::size_of::<i16>()
            + self.lanes.scratch_bytes()
    }
}

/// Fills `axis` for `dst_len` outputs over `src_len` inputs starting at
/// frame coordinate `origin`.
fn build_axis(
    axis: &mut ResizeKernelAxis,
    kernel: SeparableKernel,
    origin: usize,
    src_len: usize,
    dst_len: usize,
) {
    let taps = kernel.taps();
    axis.index.clear();
    axis.coef.clear();
    axis.index.reserve(dst_len * taps);
    axis.coef.reserve(dst_len * taps);
    // OpenCV: scale = 1 / inv_scale with inv_scale = dst / src, in f64.
    let scale = 1.0 / (dst_len as f64 / src_len as f64);
    let last = src_len as i64 - 1;
    for d in 0..dst_len {
        let f = ((d as f64 + 0.5) * scale - 0.5) as f32;
        let s = f.floor();
        let weights = kernel.weights(f - s);
        let first = s as i64 - i64::from(kernel.lead());
        for (k, weight) in weights.iter().enumerate().take(taps) {
            let tap = (first + k as i64).clamp(0, last) as usize;
            axis.index.push((origin + tap) as u32);
            axis.coef
                .push((weight * COEF_SCALE).round_ties_even() as i16);
        }
    }
}

/// The separable sum of one output channel, before its rounding shift.
#[cfg_attr(
    all(feature = "neon", target_arch = "aarch64", not(test)),
    allow(dead_code)
)]
pub(crate) fn resize_channel_sum_scalar(
    rows: &[&[u8]],
    y_coef: &[i16],
    x_index: &[u32],
    x_coef: &[i16],
    bpp: usize,
    channel: usize,
) -> i64 {
    let mut sum = 0i64;
    for (row, &beta) in rows.iter().zip(y_coef) {
        let mut horizontal = 0i32;
        for (&x, &alpha) in x_index.iter().zip(x_coef) {
            horizontal += i32::from(row[x as usize * bpp + channel]) * i32::from(alpha);
        }
        sum += i64::from(horizontal) * i64::from(beta);
    }
    sum
}

/// Resizes the `roi` of the source into the whole destination.
pub(crate) fn resize_kernel(
    tables: &mut ResizeKernelTables,
    src_rows: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::FrameLease,
    roi: crate::RectI,
    dst_width: usize,
    dst_height: usize,
    bpp: usize,
    kernel: SeparableKernel,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    build_axis(
        &mut tables.x,
        kernel,
        roi.x as usize,
        roi.width as usize,
        dst_width,
    );
    build_axis(
        &mut tables.y,
        kernel,
        roi.y as usize,
        roi.height as usize,
        dst_height,
    );
    let taps = kernel.taps();
    tables.lanes.build(&tables.x, &tables.y, taps, bpp);
    let tables = &*tables;
    crate::helpers::for_each_work_row(dst, crate::helpers::RowWork::Kernel, |dy, dst_row| {
        let mut rows: [&[u8]; MAX_TAPS] = [&[]; MAX_TAPS];
        for (k, row) in rows.iter_mut().enumerate().take(taps) {
            let y = tables.y.index[dy * taps + k] as usize;
            *row = src_rows
                .row(y)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "kernel resize source row is outside frame data",
                })?
                .data();
        }
        let y_coef = &tables.y.coef[dy * taps..dy * taps + taps];
        let dst_row =
            dst_row
                .get_mut(..dst_width * bpp)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "kernel resize destination row is shorter than its width",
                })?;
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        if rvv::resize_row(
            &rows[..taps],
            y_coef,
            &tables.x.index,
            &tables.x.coef,
            bpp,
            dst_row,
        ) {
            return Ok(());
        }
        let lane_columns =
            if lanes::resize_row_lanes(&tables.lanes, &rows[..taps], y_coef, bpp, dst_row) {
                tables.lanes.columns()
            } else {
                0..0
            };
        for (dx, dst_pixel) in dst_row.chunks_exact_mut(bpp).enumerate() {
            if lane_columns.contains(&dx) {
                continue;
            }
            let x_index = &tables.x.index[dx * taps..dx * taps + taps];
            let x_coef = &tables.x.coef[dx * taps..dx * taps + taps];
            for (channel, out) in dst_pixel.iter_mut().enumerate() {
                #[cfg(all(feature = "neon", target_arch = "aarch64"))]
                let sum = crate::kernel_neon::resize_channel_sum(
                    &rows[..taps],
                    y_coef,
                    x_index,
                    x_coef,
                    bpp,
                    channel,
                );
                #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
                let sum =
                    resize_channel_sum_scalar(&rows[..taps], y_coef, x_index, x_coef, bpp, channel);
                *out = ((sum + (1 << (ROUND_SHIFT - 1))) >> ROUND_SHIFT).clamp(0, 255) as u8;
            }
        }
        Ok(())
    })
}
