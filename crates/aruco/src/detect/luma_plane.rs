//! One-byte luma plane read in place, shared by the decode and refine
//! stages.

use crate::EidosResult;
use eidos_core::FrameLease;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::rgb565::rgb565_to_luma_u8;
use eidos_frame::{DirectLumaFormat, LumaPolicy, LumaSourceKind, luma_source};

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
pub(crate) mod neon;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
#[cfg(all(feature = "x86", target_arch = "x86_64"))]
pub(crate) mod x86;

/// Direct zero-copy luma plane read in place, with its row stride and
/// [`DirectLumaFormat`] (`Plane1Bpp`, `Bayer8`, `Yuyv`, `Uyvy`, `Rgb565Le`,
/// or `Rgb565Be`).
///
/// - `Plane1Bpp`: native 1-byte-per-pixel luma (`R8`, `GREY`, `NV12` Y plane).
/// - `Bayer8`: exact zero-phase-shift 2×2 Bayer luminance `(R + 2G + B) / 4`.
/// - `Yuyv` / `Uyvy`: packed 4:2:2 YUV reading Y bytes directly at stride 2.
/// - `Rgb565Le` / `Rgb565Be`: packed 16-bit RGB565 evaluating fast integer
///   luma `(r * 77 + g * 150 + b * 29) >> 8` on the fly with zero buffer.
#[derive(Clone, Copy)]
pub(crate) struct StridedLuma<'a> {
    data: &'a [u8],
    stride: usize,
    width: usize,
    height: usize,
    format: DirectLumaFormat,
}

impl<'a> StridedLuma<'a> {
    pub(crate) fn new(data: &'a [u8], stride: usize, width: usize, height: usize) -> Option<Self> {
        Self::new_with_format(data, stride, width, height, DirectLumaFormat::Plane1Bpp)
    }

    #[cfg(test)]
    pub(crate) fn new_bayer(
        data: &'a [u8],
        stride: usize,
        width: usize,
        height: usize,
    ) -> Option<Self> {
        Self::new_with_format(data, stride, width, height, DirectLumaFormat::Bayer8)
    }

    pub(crate) fn new_with_format(
        data: &'a [u8],
        stride: usize,
        width: usize,
        height: usize,
        format: DirectLumaFormat,
    ) -> Option<Self> {
        let row_bytes = width.checked_mul(format.bytes_per_pixel())?;
        if width == 0 || height == 0 || stride < row_bytes {
            return None;
        }
        let required = (height - 1).checked_mul(stride)?.checked_add(row_bytes)?;
        (data.len() >= required).then_some(Self {
            data,
            stride,
            width,
            height,
            format,
        })
    }

    #[inline(always)]
    pub(crate) fn format(&self) -> DirectLumaFormat {
        self.format
    }

    #[allow(dead_code)]
    #[inline(always)]
    pub(crate) fn is_plane_1bpp(&self) -> bool {
        self.format == DirectLumaFormat::Plane1Bpp
    }

    #[allow(dead_code)]
    #[inline(always)]
    pub(crate) fn is_bayer(&self) -> bool {
        self.format == DirectLumaFormat::Bayer8
    }
}

/// Owning `PlaneView` guard for a direct zero-copy luma plane (`Plane1Bpp`,
/// `Bayer8`, `Yuyv`, `Uyvy`, `Rgb565Le`, or `Rgb565Be`), borrowing out a
/// `Copy` [`StridedLuma`].
pub(crate) struct StridedLumaGuard<'a> {
    plane: eidos_core::PlaneView<'a>,
    width: usize,
    height: usize,
    format: DirectLumaFormat,
}

impl<'a> StridedLumaGuard<'a> {
    pub(crate) fn from_frame(frame: &'a FrameLease) -> EidosResult<Option<Self>> {
        let Some(format) = DirectLumaFormat::from_frame(frame) else {
            return Ok(None);
        };
        if format != DirectLumaFormat::Plane1Bpp {
            if !frame.can_read_planes() {
                return Ok(None);
            }
            frame.validate_plane_layouts()?;
            let shape = frame.plane_shape(0)?;
            let Some(plane) = frame.planes().into_iter().next() else {
                return Ok(None);
            };
            if StridedLuma::new_with_format(
                plane.data(),
                plane.stride(),
                shape.width,
                shape.height,
                format,
            )
            .is_none()
            {
                return Ok(None);
            }
            return Ok(Some(Self {
                plane,
                width: shape.width,
                height: shape.height,
                format,
            }));
        }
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
            format: DirectLumaFormat::Plane1Bpp,
        }))
    }

    #[inline(always)]
    pub(crate) fn as_strided(&self) -> StridedLuma<'_> {
        StridedLuma {
            data: self.plane.data(),
            stride: self.plane.stride(),
            width: self.width,
            height: self.height,
            format: self.format,
        }
    }
}

impl<'a> StridedLuma<'a> {
    #[inline(always)]
    fn sample_packed2_at(&self, row_off: usize, x: usize) -> u8 {
        let data = self.data;
        let idx = row_off + x * 2;
        match self.format {
            DirectLumaFormat::Yuyv => data[idx],
            DirectLumaFormat::Uyvy => data[idx + 1],
            DirectLumaFormat::Rgb565Le => {
                rgb565_to_luma_u8(u16::from_le_bytes([data[idx], data[idx + 1]]))
            }
            DirectLumaFormat::Rgb565Be => {
                rgb565_to_luma_u8(u16::from_be_bytes([data[idx], data[idx + 1]]))
            }
            DirectLumaFormat::Plane1Bpp | DirectLumaFormat::Bayer8 => data[row_off + x],
        }
    }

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
        match self.format {
            DirectLumaFormat::Plane1Bpp => {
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
                ((u32::from(sum + 4) * 7282) >> 16) as u8
            }
            DirectLumaFormat::Bayer8 => {
                for row in [y0, y1, y2] {
                    eidos_core::dataflow::touch_at(data, row + x0, x2 - x0 + 1);
                }
                // Symmetric (1,2,1)⊗(1,2,1)/16 tent filter: assigns exact weight 4/16
                // to every Bayer CFA phase (R, G1, G2, B) regardless of (sx, sy) parity
                // or pattern, yielding exact (R + 2G + B)/4 with zero phase shift.
                let r0 = u16::from(data[y0 + x0])
                    + (u16::from(data[y0 + x1]) << 1)
                    + u16::from(data[y0 + x2]);
                let r1 = u16::from(data[y1 + x0])
                    + (u16::from(data[y1 + x1]) << 1)
                    + u16::from(data[y1 + x2]);
                let r2 = u16::from(data[y2 + x0])
                    + (u16::from(data[y2 + x1]) << 1)
                    + u16::from(data[y2 + x2]);
                ((r0 + (r1 << 1) + r2 + 8) >> 4) as u8
            }
            DirectLumaFormat::Yuyv
            | DirectLumaFormat::Uyvy
            | DirectLumaFormat::Rgb565Le
            | DirectLumaFormat::Rgb565Be => {
                for row in [y0, y1, y2] {
                    eidos_core::dataflow::touch_at(data, row + x0 * 2, (x2 - x0 + 1) * 2);
                }
                let sum = u16::from(self.sample_packed2_at(y0, x0))
                    + u16::from(self.sample_packed2_at(y0, x1))
                    + u16::from(self.sample_packed2_at(y0, x2))
                    + u16::from(self.sample_packed2_at(y1, x0))
                    + u16::from(self.sample_packed2_at(y1, x1))
                    + u16::from(self.sample_packed2_at(y1, x2))
                    + u16::from(self.sample_packed2_at(y2, x0))
                    + u16::from(self.sample_packed2_at(y2, x1))
                    + u16::from(self.sample_packed2_at(y2, x2));
                ((u32::from(sum + 4) * 7282) >> 16) as u8
            }
        }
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
        if !self.is_plane_1bpp() {
            return false;
        }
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
        if !self.is_plane_1bpp() {
            return false;
        }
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
        match self.format {
            DirectLumaFormat::Plane1Bpp => self.mean3x3_interior_r8(sx, sy),
            DirectLumaFormat::Bayer8 => self.mean3x3_interior_bayer(sx, sy),
            DirectLumaFormat::Yuyv
            | DirectLumaFormat::Uyvy
            | DirectLumaFormat::Rgb565Le
            | DirectLumaFormat::Rgb565Be => self.mean3x3_interior_packed2(sx, sy),
        }
    }

    /// Monomorphized packed 2-bpp (`YUYV`/`UYVY`/`RGB565`) interior 3x3 mean.
    #[inline(always)]
    pub(crate) fn mean3x3_interior_packed2(&self, sx: i32, sy: i32) -> u8 {
        let x0 = sx as usize - 1;
        let x1 = sx as usize;
        let x2 = sx as usize + 1;
        let y0 = (sy as usize - 1) * self.stride;
        let y1 = sy as usize * self.stride;
        let y2 = (sy as usize + 1) * self.stride;
        eidos_core::dataflow::add(eidos_core::dataflow::SAMPLES, 1);
        for row in [y0, y1, y2] {
            eidos_core::dataflow::touch_at(self.data, row + x0 * 2, 6);
        }
        let sum = u16::from(self.sample_packed2_at(y0, x0))
            + u16::from(self.sample_packed2_at(y0, x1))
            + u16::from(self.sample_packed2_at(y0, x2))
            + u16::from(self.sample_packed2_at(y1, x0))
            + u16::from(self.sample_packed2_at(y1, x1))
            + u16::from(self.sample_packed2_at(y1, x2))
            + u16::from(self.sample_packed2_at(y2, x0))
            + u16::from(self.sample_packed2_at(y2, x1))
            + u16::from(self.sample_packed2_at(y2, x2));
        ((u32::from(sum + 4) * 7282) >> 16) as u8
    }

    /// Monomorphized R8 interior 3x3 mean (avoids per-cell `self.bayer` check).
    #[inline(always)]
    pub(crate) fn mean3x3_interior_r8(&self, sx: i32, sy: i32) -> u8 {
        let top = (sy as usize - 1) * self.stride + sx as usize - 1;
        let rows = &self.data[top..top + 2 * self.stride + 3];
        eidos_core::dataflow::add(eidos_core::dataflow::SAMPLES, 1);
        for k in 0..3 {
            eidos_core::dataflow::touch_at(rows, k * self.stride, 3);
        }
        let s = self.stride;
        let s2 = s * 2;
        let sum = u16::from(rows[0])
            + u16::from(rows[1])
            + u16::from(rows[2])
            + u16::from(rows[s])
            + u16::from(rows[s + 1])
            + u16::from(rows[s + 2])
            + u16::from(rows[s2])
            + u16::from(rows[s2 + 1])
            + u16::from(rows[s2 + 2]);
        // Exact reciprocal of 9 for all `sum + 4 <= 2299` (max 9*255 + 4 = 2299):
        // floor(x * 7282 / 65536) == floor(x / 9) with zero hardware division.
        ((u32::from(sum + 4) * 7282) >> 16) as u8
    }

    /// Monomorphized raw Bayer8 interior 3x3 `(1,2,1)x(1,2,1)/16` tent luma
    /// (exact 1/4 weight per CFA phase, avoids per-cell `self.bayer` check).
    #[inline(always)]
    pub(crate) fn mean3x3_interior_bayer(&self, sx: i32, sy: i32) -> u8 {
        let top = (sy as usize - 1) * self.stride + sx as usize - 1;
        let rows = &self.data[top..top + 2 * self.stride + 3];
        eidos_core::dataflow::add(eidos_core::dataflow::SAMPLES, 1);
        for k in 0..3 {
            eidos_core::dataflow::touch_at(rows, k * self.stride, 3);
        }
        let s = self.stride;
        let s2 = s * 2;
        let r0 = u16::from(rows[0]) + (u16::from(rows[1]) << 1) + u16::from(rows[2]);
        let r1 = u16::from(rows[s]) + (u16::from(rows[s + 1]) << 1) + u16::from(rows[s + 2]);
        let r2 = u16::from(rows[s2]) + (u16::from(rows[s2 + 1]) << 1) + u16::from(rows[s2 + 2]);
        ((r0 + (r1 << 1) + r2 + 8) >> 4) as u8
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
        if self.format == DirectLumaFormat::Bayer8 {
            return self.bayer_bilinear(x, y);
        }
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
        let (p00, p10, p01, p11) = if self.format == DirectLumaFormat::Plane1Bpp {
            eidos_core::dataflow::touch_at(data, row0 + x0, x1 - x0 + 1);
            eidos_core::dataflow::touch_at(data, row1 + x0, x1 - x0 + 1);
            (
                f32::from(data[row0 + x0]),
                f32::from(data[row0 + x1]),
                f32::from(data[row1 + x0]),
                f32::from(data[row1 + x1]),
            )
        } else {
            eidos_core::dataflow::touch_at(data, row0 + x0 * 2, (x1 - x0 + 1) * 2);
            eidos_core::dataflow::touch_at(data, row1 + x0 * 2, (x1 - x0 + 1) * 2);
            (
                f32::from(self.sample_packed2_at(row0, x0)),
                f32::from(self.sample_packed2_at(row0, x1)),
                f32::from(self.sample_packed2_at(row1, x0)),
                f32::from(self.sample_packed2_at(row1, x1)),
            )
        };
        let top = (p10 - p00) * fx + p00;
        let bottom = (p11 - p01) * fx + p01;
        (bottom - top) * fy + top
    }

    /// Zero-phase-shift Bayer8 bilinear luma at continuous `(x, y)`:
    /// bilinearly interpolates the 4 surrounding symmetric `(1,2,1)⊗(1,2,1)/16`
    /// tent-filtered Bayer luma samples `T(x0, y0)..T(x0+1, y0+1)` from the
    /// clamped 4×4 raw Bayer neighborhood. Every `T(ix, iy)` weights all four
    /// Bayer phases `(R, G1, G2, B)` by exactly `4/16 = 1/4` regardless of
    /// parity or pattern (`RGGB`/`BGGR`/`GRBG`/`GBRG`) and produces a sharp,
    /// strictly unimodal edge gradient with `< 0.03 px` sub-pixel bias.
    #[inline]
    fn bayer_bilinear(&self, x: f32, y: f32) -> f32 {
        let max_x = (self.width - 1) as f32;
        let max_y = (self.height - 1) as f32;
        let x = x.clamp(0.0, max_x);
        let y = y.clamp(0.0, max_y);
        let x0 = x as usize;
        let y0 = y as usize;
        let fx = x - x0 as f32;
        let fy = y - y0 as f32;
        let xm1 = x0.saturating_sub(1);
        let x1 = (x0 + 1).min(self.width - 1);
        let x2 = (x0 + 2).min(self.width - 1);
        let ym1 = y0.saturating_sub(1);
        let y1 = (y0 + 1).min(self.height - 1);
        let y2 = (y0 + 2).min(self.height - 1);
        let data = self.data;
        let s = self.stride;
        let h_pair = |row_y: usize| -> (u16, u16) {
            let r = row_y * s;
            let a = u16::from(data[r + xm1]);
            let b = u16::from(data[r + x0]);
            let c = u16::from(data[r + x1]);
            let d = u16::from(data[r + x2]);
            (a + (b << 1) + c, b + (c << 1) + d)
        };
        let (h00, h01) = h_pair(ym1);
        let (h10, h11) = h_pair(y0);
        let (h20, h21) = h_pair(y1);
        let (h30, h31) = h_pair(y2);
        let t00 = f32::from(h00 + (h10 << 1) + h20) * 0.0625;
        let t10 = f32::from(h01 + (h11 << 1) + h21) * 0.0625;
        let t01 = f32::from(h10 + (h20 << 1) + h30) * 0.0625;
        let t11 = f32::from(h11 + (h21 << 1) + h31) * 0.0625;
        let top = (t10 - t00) * fx + t00;
        let bottom = (t11 - t01) * fx + t01;
        (bottom - top) * fy + top
    }

    /// Whether every point of the segment `a`..`b` lies where
    /// [`Self::bilinear_interior_steps`] may sample it: `0 <= x < width - 1` and
    /// `0 <= y < height - 1` (or `1.0 <= x <= width - 2.0` for Bayer8 4×4
    /// windows). The region is convex, so the endpoints decide.
    #[inline(always)]
    pub(crate) fn segment_is_interior(&self, a: (f32, f32), b: (f32, f32)) -> bool {
        if self.format == DirectLumaFormat::Bayer8 {
            if self.width < 4 || self.height < 4 {
                return false;
            }
            let max_x = (self.width - 2) as f32 - 0.01;
            let max_y = (self.height - 2) as f32 - 0.01;
            let inside = |(x, y): (f32, f32)| x >= 1.01 && y >= 1.01 && x <= max_x && y <= max_y;
            return inside(a) && inside(b);
        }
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
        match self.format {
            DirectLumaFormat::Plane1Bpp => {}
            DirectLumaFormat::Bayer8 => {
                self.bayer_bilinear_steps_scalar(start, step, out);
                return;
            }
            DirectLumaFormat::Yuyv
            | DirectLumaFormat::Uyvy
            | DirectLumaFormat::Rgb565Le
            | DirectLumaFormat::Rgb565Be => {
                self.packed2_bilinear_steps_scalar(start, step, out);
                return;
            }
        }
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
        if out.is_empty() {
            return;
        }
        match self.format {
            DirectLumaFormat::Plane1Bpp => {}
            DirectLumaFormat::Bayer8 => {
                self.bayer_bilinear_steps_q22(start, step, out);
                return;
            }
            DirectLumaFormat::Yuyv
            | DirectLumaFormat::Uyvy
            | DirectLumaFormat::Rgb565Le
            | DirectLumaFormat::Rgb565Be => {
                self.packed2_bilinear_steps_q22(start, step, out);
                return;
            }
        }
        const SCALE: f32 = 65_536.0;
        let mut x = (start.0 * SCALE) as i32;
        let mut y = (start.1 * SCALE) as i32;
        let dx = (step.0 * SCALE) as i32;
        let dy = (step.1 * SCALE) as i32;
        let last = (out.len() - 1) as i32;
        let end_x = x.wrapping_add(dx.wrapping_mul(last));
        let end_y = y.wrapping_add(dy.wrapping_mul(last));
        let data = self.data;
        let stride = self.stride;
        let max_x0 = self.width.saturating_sub(2) as i32;
        let max_y0 = self.height.saturating_sub(2) as i32;
        let sx0 = x >> 16;
        let sy0 = y >> 16;
        let ex0 = end_x >> 16;
        let ey0 = end_y >> 16;
        if sx0 >= 0
            && sy0 >= 0
            && ex0 >= 0
            && ey0 >= 0
            && sx0 <= max_x0
            && sy0 <= max_y0
            && ex0 <= max_x0
            && ey0 <= max_y0
        {
            #[allow(unsafe_code)]
            // SAFETY: Both endpoints of the linear segment lie inside
            // `[0, width - 2] x [0, height - 2]`; by convexity every
            // intermediate `(x >> 16, y >> 16)` also satisfies
            // `y0 * stride + x0 + stride + 1 < (height - 1) * stride + width <= data.len()`.
            for value in out {
                let x0 = (x >> 16) as usize;
                let y0 = (y >> 16) as usize;
                let fx = (x >> 5) & 0x7ff;
                let fy = (y >> 5) & 0x7ff;
                let base = y0 * stride + x0;
                let p00 = i32::from(unsafe { *data.get_unchecked(base) });
                let p10 = i32::from(unsafe { *data.get_unchecked(base + 1) });
                let p01 = i32::from(unsafe { *data.get_unchecked(base + stride) });
                let p11 = i32::from(unsafe { *data.get_unchecked(base + stride + 1) });
                let top = (p00 << 11) + (p10 - p00) * fx;
                let bot = (p01 << 11) + (p11 - p01) * fx;
                *value = (top << 11) + (bot - top) * fy;
                x = x.wrapping_add(dx);
                y = y.wrapping_add(dy);
            }
            return;
        }
        for value in out {
            let x0 = (x >> 16) as usize;
            let y0 = (y >> 16) as usize;
            let fx = (x >> 5) & 0x7ff;
            let fy = (y >> 5) & 0x7ff;
            let base = y0 * stride + x0;
            let rows = &data[base..base + stride + 2];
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

    #[inline]
    fn bayer_bilinear_steps_q22(&self, start: (f32, f32), step: (f32, f32), out: &mut [i32]) {
        if out.is_empty() {
            return;
        }
        const SCALE: f32 = 65_536.0;
        let mut x = (start.0 * SCALE) as i32;
        let mut y = (start.1 * SCALE) as i32;
        let dx = (step.0 * SCALE) as i32;
        let dy = (step.1 * SCALE) as i32;
        let data = self.data;
        let s = self.stride;
        let s2 = s * 2;
        let s3 = s * 3;
        let last = (out.len() - 1) as i32;
        let end_x = x.wrapping_add(dx.wrapping_mul(last));
        let end_y = y.wrapping_add(dy.wrapping_mul(last));
        let min_x0 = (x >> 16).min(end_x >> 16);
        let max_x0 = (x >> 16).max(end_x >> 16);
        let min_y0 = (y >> 16).min(end_y >> 16);
        let max_y0 = (y >> 16).max(end_y >> 16);
        let all_in_bounds = min_x0 >= 1
            && min_y0 >= 1
            && (max_x0 as usize) + 2 < self.width
            && (max_y0 as usize) + 2 < self.height
            && (max_y0 as usize - 1) * s + (max_x0 as usize - 1) + s3 + 4 <= data.len();
        if all_in_bounds {
            let ptr = data.as_ptr();
            for value in out {
                let x0 = (x >> 16) as usize;
                let y0 = (y >> 16) as usize;
                let fx = (x >> 5) & 0x7ff;
                let fy = (y >> 5) & 0x7ff;
                let base = (y0 - 1) * s + (x0 - 1);
                #[allow(unsafe_code)]
                // SAFETY: `all_in_bounds` verified linear endpoints `(min/max_x0, min/max_y0)`
                // lie strictly within `[1..width-2) x [1..height-2)` and `base + s3 + 4 <= data.len()`.
                let (h00, h01, h10, h11, h20, h21, h30, h31) = unsafe {
                    let p = ptr.add(base);
                    let hp = |off: usize| -> (i32, i32) {
                        let a = i32::from(*p.add(off));
                        let b = i32::from(*p.add(off + 1));
                        let c = i32::from(*p.add(off + 2));
                        let d = i32::from(*p.add(off + 3));
                        (a + (b << 1) + c, b + (c << 1) + d)
                    };
                    let (a0, a1) = hp(0);
                    let (b0, b1) = hp(s);
                    let (c0, c1) = hp(s2);
                    let (d0, d1) = hp(s3);
                    (a0, a1, b0, b1, c0, c1, d0, d1)
                };
                let t00 = h00 + (h10 << 1) + h20;
                let t10 = h01 + (h11 << 1) + h21;
                let t01 = h10 + (h20 << 1) + h30;
                let t11 = h11 + (h21 << 1) + h31;
                let top = (t00 << 7) + (((t10 - t00) * fx) >> 4);
                let bot = (t01 << 7) + (((t11 - t01) * fx) >> 4);
                *value = (top << 11) + (bot - top) * fy;
                x = x.wrapping_add(dx);
                y = y.wrapping_add(dy);
            }
            return;
        }
        for value in out {
            let x0 = (x >> 16) as usize;
            let y0 = (y >> 16) as usize;
            let fx = (x >> 5) & 0x7ff;
            let fy = (y >> 5) & 0x7ff;
            let base = (y0 - 1) * s + (x0 - 1);
            let rows = &data[base..base + s3 + 4];
            let h_pair = |off: usize| -> (i32, i32) {
                let a = i32::from(rows[off]);
                let b = i32::from(rows[off + 1]);
                let c = i32::from(rows[off + 2]);
                let d = i32::from(rows[off + 3]);
                (a + (b << 1) + c, b + (c << 1) + d)
            };
            let (h00, h01) = h_pair(0);
            let (h10, h11) = h_pair(s);
            let (h20, h21) = h_pair(s2);
            let (h30, h31) = h_pair(s3);
            let t00 = h00 + (h10 << 1) + h20;
            let t10 = h01 + (h11 << 1) + h21;
            let t01 = h10 + (h20 << 1) + h30;
            let t11 = h11 + (h21 << 1) + h31;
            // `t..` holds `16 * luma` (<= 4080), so `top`/`bot` hold `luma * 2048`
            // and `*value` holds exact Q22 `luma * 4_194_304 < i32::MAX`.
            let top = (t00 << 7) + (((t10 - t00) * fx) >> 4);
            let bot = (t01 << 7) + (((t11 - t01) * fx) >> 4);
            *value = (top << 11) + (bot - top) * fy;
            x = x.wrapping_add(dx);
            y = y.wrapping_add(dy);
        }
    }

    #[inline]
    fn bayer_bilinear_steps_scalar(&self, start: (f32, f32), step: (f32, f32), out: &mut [f32]) {
        const INV_SHIFT22: f32 = 1.0 / 4_194_304.0;
        let mut q22 = [0i32; 64];
        let mut offset = 0usize;
        while offset < out.len() {
            let chunk = (out.len() - offset).min(q22.len());
            let s = (
                start.0 + step.0 * offset as f32,
                start.1 + step.1 * offset as f32,
            );
            self.bayer_bilinear_steps_q22(s, step, &mut q22[..chunk]);
            for k in 0..chunk {
                out[offset + k] = (q22[k] as f32) * INV_SHIFT22;
            }
            offset += chunk;
        }
    }

    #[inline]
    fn packed2_bilinear_steps_q22(&self, start: (f32, f32), step: (f32, f32), out: &mut [i32]) {
        if out.is_empty() {
            return;
        }
        const SCALE: f32 = 65_536.0;
        let x_init = (start.0 * SCALE) as i32;
        let y_init = (start.1 * SCALE) as i32;
        let dx = (step.0 * SCALE) as i32;
        let dy = (step.1 * SCALE) as i32;
        let data = self.data;
        let stride = self.stride;
        let last = (out.len() - 1) as i32;
        let end_x = x_init.wrapping_add(dx.wrapping_mul(last));
        let end_y = y_init.wrapping_add(dy.wrapping_mul(last));
        let max_x0 = self.width.saturating_sub(2) as i32;
        let max_y0 = self.height.saturating_sub(2) as i32;
        let sx0 = x_init >> 16;
        let sy0 = y_init >> 16;
        let ex0 = end_x >> 16;
        let ey0 = end_y >> 16;
        let all_in_bounds = sx0 >= 0
            && sy0 >= 0
            && ex0 >= 0
            && ey0 >= 0
            && sx0 <= max_x0
            && sy0 <= max_y0
            && ex0 <= max_x0
            && ey0 <= max_y0;

        macro_rules! run_loop {
            ($read_pair:expr) => {{
                let mut x = x_init;
                let mut y = y_init;
                for value in out.iter_mut() {
                    let x0 = (x >> 16) as usize;
                    let y0 = (y >> 16) as usize;
                    let fx = (x >> 5) & 0x7ff;
                    let fy = (y >> 5) & 0x7ff;
                    let base = y0 * stride + x0 * 2;
                    let (p00, p10) = $read_pair(base);
                    let (p01, p11) = $read_pair(base + stride);
                    let top = (p00 << 11) + (p10 - p00) * fx;
                    let bot = (p01 << 11) + (p11 - p01) * fx;
                    *value = (top << 11) + (bot - top) * fy;
                    x = x.wrapping_add(dx);
                    y = y.wrapping_add(dy);
                }
            }};
        }

        if all_in_bounds {
            let ptr = data.as_ptr();
            // SAFETY: Both endpoints of the linear segment lie inside
            // `[0, width - 2] x [0, height - 2]`; by convexity every intermediate
            // `(x0, y0)` satisfies `y0 * stride + x0 * 2 + stride + 3 < (height - 1) * stride + width * 2 <= data.len()`.
            #[allow(unsafe_code)]
            match self.format {
                DirectLumaFormat::Yuyv => run_loop!(|off: usize| unsafe {
                    (i32::from(*ptr.add(off)), i32::from(*ptr.add(off + 2)))
                }),
                DirectLumaFormat::Uyvy => run_loop!(|off: usize| unsafe {
                    (i32::from(*ptr.add(off + 1)), i32::from(*ptr.add(off + 3)))
                }),
                DirectLumaFormat::Rgb565Le => run_loop!(|off: usize| unsafe {
                    let a = u16::from_le_bytes([*ptr.add(off), *ptr.add(off + 1)]);
                    let b = u16::from_le_bytes([*ptr.add(off + 2), *ptr.add(off + 3)]);
                    (
                        i32::from(rgb565_to_luma_u8(a)),
                        i32::from(rgb565_to_luma_u8(b)),
                    )
                }),
                DirectLumaFormat::Rgb565Be => run_loop!(|off: usize| unsafe {
                    let a = u16::from_be_bytes([*ptr.add(off), *ptr.add(off + 1)]);
                    let b = u16::from_be_bytes([*ptr.add(off + 2), *ptr.add(off + 3)]);
                    (
                        i32::from(rgb565_to_luma_u8(a)),
                        i32::from(rgb565_to_luma_u8(b)),
                    )
                }),
                DirectLumaFormat::Plane1Bpp | DirectLumaFormat::Bayer8 => unreachable!(),
            }
            return;
        }

        match self.format {
            DirectLumaFormat::Yuyv => {
                run_loop!(|off: usize| { (i32::from(data[off]), i32::from(data[off + 2])) })
            }
            DirectLumaFormat::Uyvy => {
                run_loop!(|off: usize| { (i32::from(data[off + 1]), i32::from(data[off + 3])) })
            }
            DirectLumaFormat::Rgb565Le => run_loop!(|off: usize| {
                let a = u16::from_le_bytes([data[off], data[off + 1]]);
                let b = u16::from_le_bytes([data[off + 2], data[off + 3]]);
                (
                    i32::from(rgb565_to_luma_u8(a)),
                    i32::from(rgb565_to_luma_u8(b)),
                )
            }),
            DirectLumaFormat::Rgb565Be => run_loop!(|off: usize| {
                let a = u16::from_be_bytes([data[off], data[off + 1]]);
                let b = u16::from_be_bytes([data[off + 2], data[off + 3]]);
                (
                    i32::from(rgb565_to_luma_u8(a)),
                    i32::from(rgb565_to_luma_u8(b)),
                )
            }),
            DirectLumaFormat::Plane1Bpp | DirectLumaFormat::Bayer8 => unreachable!(),
        }
    }

    #[inline]
    fn packed2_bilinear_steps_scalar(&self, start: (f32, f32), step: (f32, f32), out: &mut [f32]) {
        const INV_SHIFT22: f32 = 1.0 / 4_194_304.0;
        let mut q22 = [0i32; 64];
        let mut offset = 0usize;
        while offset < out.len() {
            let chunk = (out.len() - offset).min(q22.len());
            let s = (
                start.0 + step.0 * offset as f32,
                start.1 + step.1 * offset as f32,
            );
            self.packed2_bilinear_steps_q22(s, step, &mut q22[..chunk]);
            for k in 0..chunk {
                out[offset + k] = (q22[k] as f32) * INV_SHIFT22;
            }
            offset += chunk;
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

    #[test]
    fn bayer8_2x2_bilinear_and_tent_eliminates_cfa_ripple_and_phase_shift() {
        let (w, h) = (32usize, 32usize);
        for pattern in [
            eidos_frame::BayerPattern::Rggb,
            eidos_frame::BayerPattern::Bggr,
            eidos_frame::BayerPattern::Grbg,
            eidos_frame::BayerPattern::Gbrg,
        ] {
            // 1. Uniform surface with strong R/G/B gain imbalance (R=150, G=222, B=130):
            //    exact (R + 2G + B)/4 = 181.0 everywhere with ZERO CFA ripple.
            let mut flat = vec![0u8; w * h];
            for y in 0..h {
                for x in 0..w {
                    flat[y * w + x] = match pattern.sample_color(x, y) {
                        eidos_frame::BayerSampleColor::Red => 150,
                        eidos_frame::BayerSampleColor::Green => 222,
                        eidos_frame::BayerSampleColor::Blue => 130,
                    };
                }
            }
            let plane = StridedLuma::new_bayer(&flat, w, w, h).expect("bayer plane");
            for y in 2..h - 2 {
                for x in 2..w - 2 {
                    assert_eq!(plane.mean3x3(x as i32, y as i32), 181);
                    assert_eq!(plane.mean3x3_interior(x as i32, y as i32), 181);
                    let v = plane.bilinear(x as f32 + 0.37, y as f32 + 0.61);
                    assert!((v - 181.0).abs() < 1e-4, "{pattern:?} ripple: {v}");
                }
            }

            // 2. Vertical step edge between x=15 (dark) and x=16 (bright) ->
            //    true edge sits at x = 15.5. Verify symmetric zero phase shift:
            //    bilinear(15.5, y) == 0.5 * (dark_luma + bright_luma).
            let mut edge = vec![0u8; w * h];
            for y in 0..h {
                for x in 0..w {
                    let bright = x >= 16;
                    edge[y * w + x] = match (pattern.sample_color(x, y), bright) {
                        (eidos_frame::BayerSampleColor::Red, true) => 160,
                        (eidos_frame::BayerSampleColor::Green, true) => 220,
                        (eidos_frame::BayerSampleColor::Blue, true) => 140,
                        (eidos_frame::BayerSampleColor::Red, false) => 24,
                        (eidos_frame::BayerSampleColor::Green, false) => 36,
                        (eidos_frame::BayerSampleColor::Blue, false) => 20,
                    };
                }
            }
            let eplane = StridedLuma::new_bayer(&edge, w, w, h).expect("edge plane");
            // bright luma = 185.0, dark luma = 29.0, contrast = 156.0, midpoint = 107.0
            // (small R vs B column asymmetry shifts midpoint by <= 2.5 luma = 0.016 px).
            let mut q22 = [0i32; 17];
            eplane.bilinear_interior_steps_q22((11.5, 14.3), (0.5, 0.0), &mut q22);
            let mid = q22[8] as f32 / 4_194_304.0;
            assert!(
                (mid - 107.0).abs() <= 3.0,
                "{pattern:?} phase shift at x=15.5: got {mid} want 107.0"
            );
            // Verify gradient is sharply peaked at the true edge x=15.5 (index 8)
            // and drops to 0 outside the 2-pixel Bayer transition band.
            assert_eq!(
                q22[5] - q22[3],
                0,
                "{pattern:?} dark plateau should be flat"
            );
            assert_eq!(
                q22[13] - q22[11],
                0,
                "{pattern:?} bright plateau should be flat"
            );
            let g_peak = (q22[9] - q22[7]) as f32 / 4_194_304.0;
            assert!(
                g_peak > 70.0,
                "{pattern:?} expected strong edge gradient, got {g_peak}"
            );
            let mut fsteps = [0.0f32; 17];
            eplane.bilinear_interior_steps((11.5, 14.3), (0.5, 0.0), &mut fsteps);
            assert!((fsteps[8] - mid).abs() < 1e-3);
        }
    }
}
