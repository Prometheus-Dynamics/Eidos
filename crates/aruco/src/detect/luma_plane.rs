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
        // Exact reciprocal of 9 for all `sum + 4 <= 2299` (max 9*255 + 4 = 2299):
        // floor(x * 7282 / 65536) == floor(x / 9) with zero hardware division.
        ((u32::from(sum + 4) * 7282) >> 16) as u8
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
        #[cfg(target_pointer_width = "32")]
        {
            // Fast path on 32-bit targets: coordinates < 32767 px fit directly in
            // 16.16 `i32`, avoiding four `f32 -> i64` (`__fixsfdi`) and `roundf` calls
            // per profile.
            if start.0.abs() < 32760.0
                && start.1.abs() < 32760.0
                && step.0.abs() < 32760.0
                && step.1.abs() < 32760.0
            {
                let to_i32 = |v: f32| -> i32 {
                    let s = v * ONE;
                    if s >= 0.0 {
                        (s + 0.5) as i32
                    } else {
                        (s - 0.5) as i32
                    }
                };
                self.bilinear_steps_scalar_i32(
                    (to_i32(start.0), to_i32(start.1)),
                    (to_i32(step.0), to_i32(step.1)),
                    out,
                );
                return;
            }
        }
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
    ///
    /// Uses fixed-point integer bilinear interpolation with a single slice
    /// borrow per sample, eliminating 4 per-tap `u8 -> f32` conversions and
    /// floating-point interpolation ops (on 32-bit MCUs, stays in native `i32`
    /// with 11-bit fractional weights so soft-float calls drop from 11 to 2 per
    /// sample with zero overflow).
    #[inline(always)]
    fn bilinear_steps_scalar(&self, (x, y): (i64, i64), (dx, dy): (i64, i64), out: &mut [f32]) {
        #[cfg(target_pointer_width = "32")]
        {
            if let (Ok(x32), Ok(y32), Ok(dx32), Ok(dy32)) = (
                i32::try_from(x),
                i32::try_from(y),
                i32::try_from(dx),
                i32::try_from(dy),
            ) {
                self.bilinear_steps_scalar_i32((x32, y32), (dx32, dy32), out);
                return;
            }
        }
        self.bilinear_steps_scalar_i64((x, y), (dx, dy), out);
    }

    #[inline(always)]
    fn bilinear_steps_scalar_i64(
        &self,
        (mut x, mut y): (i64, i64),
        (dx, dy): (i64, i64),
        out: &mut [f32],
    ) {
        const INV_ONE_SQ: f32 = 1.0 / 4_294_967_296.0;
        let data = self.data;
        let stride = self.stride;
        for value in out {
            let x0 = (x >> 16) as usize;
            let y0 = (y >> 16) as usize;
            let fx = x & 0xffff;
            let fy = y & 0xffff;
            let base = y0 * stride + x0;
            let rows = &data[base..base + stride + 2];
            eidos_core::dataflow::add(eidos_core::dataflow::SAMPLES, 1);
            eidos_core::dataflow::touch(rows.as_ptr(), 2);
            eidos_core::dataflow::touch(rows[stride..].as_ptr(), 2);
            let p00 = i64::from(rows[0]);
            let p10 = i64::from(rows[1]);
            let p01 = i64::from(rows[stride]);
            let p11 = i64::from(rows[stride + 1]);
            let top = (p00 << 16) + (p10 - p00) * fx;
            let bot = (p01 << 16) + (p11 - p01) * fx;
            let val = (top << 16) + (bot - top) * fy;
            *value = (val as f32) * INV_ONE_SQ;
            x += dx;
            y += dy;
        }
    }

    #[cfg(any(target_pointer_width = "32", test))]
    #[inline(always)]
    fn bilinear_steps_scalar_i32(
        &self,
        (mut x, mut y): (i32, i32),
        (dx, dy): (i32, i32),
        out: &mut [f32],
    ) {
        // 11-bit symmetric fractional weights (1/2048 px):
        // top, bot in 0..=522_240; |bot - top| * 2047 <= 1_069_025_280;
        // val in 0..=1_069_547_520 < i32::MAX -> guaranteed overflow-free in i32.
        const INV_SHIFT22: f32 = 1.0 / 4_194_304.0;
        let data = self.data;
        let stride = self.stride;
        for value in out {
            let x0 = (x >> 16) as usize;
            let y0 = (y >> 16) as usize;
            let fx = (x >> 5) & 0x7ff;
            let fy = (y >> 5) & 0x7ff;
            let base = y0 * stride + x0;
            let rows = &data[base..base + stride + 2];
            eidos_core::dataflow::add(eidos_core::dataflow::SAMPLES, 1);
            eidos_core::dataflow::touch(rows.as_ptr(), 2);
            eidos_core::dataflow::touch(rows[stride..].as_ptr(), 2);
            let p00 = i32::from(rows[0]);
            let p10 = i32::from(rows[1]);
            let p01 = i32::from(rows[stride]);
            let p11 = i32::from(rows[stride + 1]);
            let top = (p00 << 11) + (p10 - p00) * fx;
            let bot = (p01 << 11) + (p11 - p01) * fx;
            let val = (top << 11) + (bot - top) * fy;
            *value = (val as f32) * INV_SHIFT22;
            x = x.wrapping_add(dx);
            y = y.wrapping_add(dy);
        }
    }

    /// Samples an interior segment directly into Q22 `i32` fixed-point values
    /// (`luma * 4_194_304`, range `0..=1_069_547_520 < i32::MAX`), avoiding
    /// per-sample `i32 -> f32` conversion and float scaling when callers only
    /// need linear differences and a scale-invariant peak ratio.
    #[inline]
    pub(crate) fn bilinear_interior_steps_q22(
        &self,
        start: (f32, f32),
        step: (f32, f32),
        out: &mut [i32],
    ) {
        const SCALE: f32 = 65_536.0;
        let mut x = (start.0 * SCALE) as i32;
        let mut y = (start.1 * SCALE) as i32;
        let dx = (step.0 * SCALE) as i32;
        let dy = (step.1 * SCALE) as i32;
        let data = self.data;
        let stride = self.stride;
        for value in out {
            let x0 = (x >> 16) as usize;
            let y0 = (y >> 16) as usize;
            let fx = (x >> 5) & 0x7ff;
            let fy = (y >> 5) & 0x7ff;
            let base = y0 * stride + x0;
            let rows = &data[base..base + stride + 2];
            eidos_core::dataflow::add(eidos_core::dataflow::SAMPLES, 1);
            eidos_core::dataflow::touch(rows.as_ptr(), 2);
            eidos_core::dataflow::touch(rows[stride..].as_ptr(), 2);
            let p00 = i32::from(rows[0]);
            let p10 = i32::from(rows[1]);
            let p01 = i32::from(rows[stride]);
            let p11 = i32::from(rows[stride + 1]);
            let top = (p00 << 11) + (p10 - p00) * fx;
            let bot = (p01 << 11) + (p11 - p01) * fx;
            *value = (top << 11) + (bot - top) * fy;
            x = x.wrapping_add(dx);
            y = y.wrapping_add(dy);
        }
    }
}

#[cfg(test)]
mod bilinear_scalar_tests {
    use super::*;

    #[test]
    fn fixed_point_bilinear_i64_and_i32_match_float_reference() {
        let (w, h, stride) = (48usize, 40usize, 52usize);
        let mut data = vec![0u8; h * stride];
        for y in 0..h {
            for x in 0..w {
                data[y * stride + x] = ((x * 7 + y * 13 + ((x ^ y) & 15) * 9) & 0xff) as u8;
            }
        }
        let plane = StridedLuma::new(&data, stride, w, h).expect("plane");
        let start = (4.37f32, 6.81f32);
        let step = (0.41f32, 0.29f32);
        let x = (start.0 * 65536.0).round() as i64;
        let y = (start.1 * 65536.0).round() as i64;
        let dx = (step.0 * 65536.0).round() as i64;
        let dy = (step.1 * 65536.0).round() as i64;

        let mut got64 = [0.0f32; 48];
        let mut got32 = [0.0f32; 48];
        plane.bilinear_steps_scalar_i64((x, y), (dx, dy), &mut got64);
        plane.bilinear_steps_scalar_i32((x as i32, y as i32), (dx as i32, dy as i32), &mut got32);

        for j in 0..48 {
            let px = (x + dx * j as i64) as f32 / 65536.0;
            let py = (y + dy * j as i64) as f32 / 65536.0;
            let want = plane.bilinear(px, py);
            assert!(
                (got64[j] - want).abs() <= 1e-4,
                "i64 j={j}: got={} want={want}",
                got64[j]
            );
            assert!(
                (got32[j] - want).abs() <= 0.15,
                "i32 j={j}: got={} want={want}",
                got32[j]
            );
        }
    }
}
