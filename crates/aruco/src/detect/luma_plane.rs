//! One-byte luma plane read in place, shared by the decode and refine
//! stages.

use crate::EidosResult;
use eidos_core::FrameLease;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::{LumaPolicy, LumaSourceKind, luma_source};

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
pub(crate) mod neon;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
#[cfg(all(feature = "x86", target_arch = "x86_64"))]
pub(crate) mod x86;

/// One-byte luma plane read in place, with its row stride.
#[derive(Clone, Copy)]
pub(crate) struct StridedLuma<'a> {
    data: &'a [u8],
    stride: usize,
    width: usize,
    height: usize,
}

impl<'a> StridedLuma<'a> {
    pub(crate) fn new(data: &'a [u8], stride: usize, width: usize, height: usize) -> Option<Self> {
        if width == 0 || height == 0 || stride < width {
            return None;
        }
        let required = (height - 1).checked_mul(stride)?.checked_add(width)?;
        (data.len() >= required).then_some(Self {
            data,
            stride,
            width,
            height,
        })
    }
}

/// Owning `PlaneView` guard for a one-byte luma plane, borrowing out a `Copy` [`StridedLuma`].
pub(crate) struct StridedLumaGuard<'a> {
    plane: eidos_core::PlaneView<'a>,
    width: usize,
    height: usize,
}

impl<'a> StridedLumaGuard<'a> {
    pub(crate) fn from_frame(frame: &'a FrameLease) -> EidosResult<Option<Self>> {
        let source = luma_source(frame, LumaPolicy::PreferNative)?;
        if !matches!(source.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
            return Ok(None);
        }
        let (width, height) = {
            let rows = source.rows()?;
            (rows.width(), rows.len())
        };
        let plane = source.first_plane()?;
        if StridedLuma::new(plane.data(), plane.stride(), width, height).is_none() {
            return Ok(None);
        }
        Ok(Some(Self {
            plane,
            width,
            height,
        }))
    }

    #[inline(always)]
    pub(crate) fn as_strided(&self) -> StridedLuma<'_> {
        StridedLuma {
            data: self.plane.data(),
            stride: self.plane.stride(),
            width: self.width,
            height: self.height,
        }
    }
}

impl<'a> StridedLuma<'a> {
    /// Rounded 3x3 mean around `(sx, sy)` with edge clamping; the same value
    /// as the contiguous decode sampler on a tight plane.
    #[inline(always)]
    pub(crate) fn mean3x3(&self, sx: i32, sy: i32) -> u8 {
        let max_x = self.width as i32 - 1;
        let max_y = self.height as i32 - 1;
        let x0 = sx.saturating_sub(1).clamp(0, max_x) as usize;
        let x1 = sx.clamp(0, max_x) as usize;
        let x2 = sx.saturating_add(1).clamp(0, max_x) as usize;
        let y0 = sy.saturating_sub(1).clamp(0, max_y) as usize * self.stride;
        let y1 = sy.clamp(0, max_y) as usize * self.stride;
        let y2 = sy.saturating_add(1).clamp(0, max_y) as usize * self.stride;
        let data = self.data;
        eidos_core::dataflow::add(eidos_core::dataflow::SAMPLES, 1);
        for row in [y0, y1, y2] {
            eidos_core::dataflow::touch_at(data, row + x0, x2 - x0 + 1);
        }
        let sum = u16::from(data[y0 + x0])
            + u16::from(data[y0 + x1])
            + u16::from(data[y0 + x2])
            + u16::from(data[y1 + x0])
            + u16::from(data[y1 + x1])
            + u16::from(data[y1 + x2])
            + u16::from(data[y2 + x0])
            + u16::from(data[y2 + x1])
            + u16::from(data[y2 + x2]);
        ((sum + 4) / 9) as u8
    }

    /// The interior samples of a decode grid with RVV lanes, a row at a
    /// time (`rvv::mean3x3_grid_row`), or NEON lanes, the whole grid
    /// (`neon::mean3x3_grid`): cell `(gx, gy)` of the `n x n`
    /// grid (`n` the rows' length) into `out[gy n + gx]`. False, with
    /// nothing promised in `out`, when the lanes do not run here.
    #[inline(always)]
    pub(crate) fn mean3x3_grid_rows(
        &self,
        x: (&[f32], &[f32]),
        y: (&[f32], &[f32]),
        out: &mut [u8],
    ) -> bool {
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        if rvv::available() {
            let n = x.0.len();
            for gy in 0..n {
                let v = (gy as f32 + 0.5) / n as f32;
                if !rvv::mean3x3_grid_row(
                    self.data,
                    self.stride,
                    x,
                    y,
                    v,
                    &mut out[gy * n..(gy + 1) * n],
                ) {
                    return false;
                }
            }
            return true;
        }
        #[cfg(all(feature = "x86", target_arch = "x86_64"))]
        return x86::mean3x3_grid(self.data, self.stride, x, y, out);
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        return neon::mean3x3_grid(self.data, self.stride, x, y, out);
        #[allow(unreachable_code)]
        let _ = (x, y, out);
        false
    }

    /// The interior samples of arbitrary decode grid cells with RVV lanes,
    /// up to nine cells a pass (`rvv::mean3x3_cells`), or NEON lanes, four
    /// cells a vector (`neon::mean3x3_cells`): cell `i` is the rounded 3x3
    /// mean at the rounded centre `(xs[i], ys[i])`, into `out[i]`. False,
    /// with nothing promised in `out`, when the lanes do not run here or a
    /// window would leave the plane.
    #[inline(always)]
    pub(crate) fn mean3x3_cells(&self, xs: &[f32], ys: &[f32], out: &mut [u8]) -> bool {
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        if rvv::available() {
            for ((xs, ys), out) in xs.chunks(9).zip(ys.chunks(9)).zip(out.chunks_mut(9)) {
                if !rvv::mean3x3_cells(self.data, self.stride, xs, ys, out) {
                    return false;
                }
            }
            return true;
        }
        #[cfg(all(feature = "x86", target_arch = "x86_64"))]
        return x86::mean3x3_cells(self.data, self.stride, xs, ys, out);
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        return neon::mean3x3_cells(self.data, self.stride, xs, ys, out);
        #[allow(unreachable_code)]
        let _ = (xs, ys, out);
        false
    }

    /// Whether every pixel within one of the box `[x0, x1] x [y0, y1]` is in
    /// the plane, so [`Self::mean3x3_interior`] may sample anywhere in it.
    #[inline(always)]
    pub(crate) fn box_is_interior(&self, x0: i32, y0: i32, x1: i32, y1: i32) -> bool {
        x0 >= 1 && y0 >= 1 && x1 + 1 < self.width as i32 && y1 + 1 < self.height as i32
    }

    /// [`Self::mean3x3`] for a centre whose 3x3 neighbourhood is in the
    /// plane (no clamping needed, so none is done).
    #[inline(always)]
    pub(crate) fn mean3x3_interior(&self, sx: i32, sy: i32) -> u8 {
        let top = (sy as usize - 1) * self.stride + sx as usize - 1;
        let rows = &self.data[top..top + 2 * self.stride + 3];
        eidos_core::dataflow::add(eidos_core::dataflow::SAMPLES, 1);
        for k in 0..3 {
            eidos_core::dataflow::touch_at(rows, k * self.stride, 3);
        }
        let row = |offset: usize| {
            u16::from(rows[offset]) + u16::from(rows[offset + 1]) + u16::from(rows[offset + 2])
        };
        let sum = row(0) + row(self.stride) + row(2 * self.stride);
        ((sum + 4) / 9) as u8
    }

    /// The plane's bytes, row stride, width and height, for lane kernels
    /// that walk it.
    #[cfg(any(
        all(feature = "neon", target_arch = "aarch64"),
        all(feature = "x86", target_arch = "x86_64")
    ))]
    #[inline(always)]
    pub(crate) fn parts(&self) -> (&'a [u8], usize, usize, usize) {
        (self.data, self.stride, self.width, self.height)
    }

    /// Bilinear sample at `(x, y)`, pixel centres at integer coordinates;
    /// positions outside the plane clamp to the edge. Not rounded.
    #[inline(always)]
    pub(crate) fn bilinear(&self, x: f32, y: f32) -> f32 {
        let max_x = (self.width - 1) as f32;
        let max_y = (self.height - 1) as f32;
        let x = x.clamp(0.0, max_x);
        let y = y.clamp(0.0, max_y);
        let x0 = x as usize;
        let y0 = y as usize;
        let fx = x - x0 as f32;
        let fy = y - y0 as f32;
        let x1 = (x0 + 1).min(self.width - 1);
        let y1 = (y0 + 1).min(self.height - 1);
        let row0 = y0 * self.stride;
        let row1 = y1 * self.stride;
        let data = self.data;
        eidos_core::dataflow::add(eidos_core::dataflow::SAMPLES, 1);
        eidos_core::dataflow::touch_at(data, row0 + x0, x1 - x0 + 1);
        eidos_core::dataflow::touch_at(data, row1 + x0, x1 - x0 + 1);
        let p00 = f32::from(data[row0 + x0]);
        let p10 = f32::from(data[row0 + x1]);
        let p01 = f32::from(data[row1 + x0]);
        let p11 = f32::from(data[row1 + x1]);
        let top = (p10 - p00) * fx + p00;
        let bottom = (p11 - p01) * fx + p01;
        (bottom - top) * fy + top
    }

    /// Whether every point of the segment `a`..`b` lies where
    /// [`Self::bilinear_interior_steps`] may sample it: `0 <= x < width - 1` and
    /// `0 <= y < height - 1`. The region is convex, so the endpoints decide.
    #[inline(always)]
    pub(crate) fn segment_is_interior(&self, a: (f32, f32), b: (f32, f32)) -> bool {
        let max_x = (self.width - 1) as f32;
        let max_y = (self.height - 1) as f32;
        // The margin absorbs rounding of the points the caller steps along
        // the segment.
        let inside =
            |(x, y): (f32, f32)| x >= 0.01 && y >= 0.01 && x <= max_x - 0.01 && y <= max_y - 0.01;
        inside(a) && inside(b)
    }

    /// Bilinear samples at `start + j * step` for every `j` in
    /// `0..out.len()`, for a segment [`Self::segment_is_interior`] accepted.
    /// Positions step in 16.16 fixed point, so each sample costs integer
    /// shifts instead of float-to-integer conversions; the position error
    /// stays below 1/1000 px over 64 steps.
    #[inline(always)]
    pub(crate) fn bilinear_interior_steps(
        &self,
        start: (f32, f32),
        step: (f32, f32),
        out: &mut [f32],
    ) {
        const ONE: f32 = 65536.0;
        let x = (start.0 * ONE).round() as i64;
        let y = (start.1 * ONE).round() as i64;
        let dx = (step.0 * ONE).round() as i64;
        let dy = (step.1 * ONE).round() as i64;
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        if rvv::available() {
            return rvv::bilinear_steps(self.data, self.stride, (x, y), (dx, dy), out);
        }
        #[cfg(all(feature = "x86", target_arch = "x86_64"))]
        if x86::bilinear_steps(self.data, self.stride, (x, y), (dx, dy), out) {
            return;
        }
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        return neon::bilinear_steps(self.data, self.stride, (x, y), (dx, dy), out);
        #[allow(unreachable_code)]
        self.bilinear_steps_scalar((x, y), (dx, dy), out);
    }

    /// [`Self::bilinear_interior_steps`]' walk from the 16.16 position
    /// `(x, y)` in 16.16 steps `(dx, dy)`.
    #[inline(always)]
    fn bilinear_steps_scalar(
        &self,
        (mut x, mut y): (i64, i64),
        (dx, dy): (i64, i64),
        out: &mut [f32],
    ) {
        const INV_ONE: f32 = 1.0 / 65536.0;
        for value in out {
            let x0 = (x >> 16) as usize;
            let y0 = (y >> 16) as usize;
            let fx = (x & 0xffff) as f32 * INV_ONE;
            let fy = (y & 0xffff) as f32 * INV_ONE;
            *value = self.bilinear_taps(x0, y0, fx, fy);
            x += dx;
            y += dy;
        }
    }

    #[inline(always)]
    fn bilinear_taps(&self, x0: usize, y0: usize, fx: f32, fy: f32) -> f32 {
        let index = y0 * self.stride + x0;
        let top_row = &self.data[index..index + 2];
        let bottom_row = &self.data[index + self.stride..index + self.stride + 2];
        eidos_core::dataflow::add(eidos_core::dataflow::SAMPLES, 1);
        eidos_core::dataflow::touch(top_row.as_ptr(), 2);
        eidos_core::dataflow::touch(bottom_row.as_ptr(), 2);
        let p00 = f32::from(top_row[0]);
        let p10 = f32::from(top_row[1]);
        let p01 = f32::from(bottom_row[0]);
        let p11 = f32::from(bottom_row[1]);
        let top = (p10 - p00) * fx + p00;
        let bottom = (p11 - p01) * fx + p01;
        (bottom - top) * fy + top
    }
}
