//! One-byte luma plane read in place, shared by the decode and refine
//! stages.

use crate::EidosResult;
use eidos_core::FrameRef;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::rgb565::rgb565_to_luma_u8;
use eidos_frame::{DirectLumaFormat, LumaPolicy, LumaSourceKind, luma_source_ref};

mod linear;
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
    /// Code to linear light for the corner refiner's samplers
    /// ([`Self::with_linear`]); `None` reads the codes as they are.
    linear: Option<&'a LinearTable>,
}

/// Linear light of each 8-bit code, in luma units (white 255): as an integer
/// with [`LINEAR_FRAC_BITS`] fractional bits (at most `255 << 7 = 32_640`)
/// for the integer walks, and as the same value in `f32` (exact: an integer
/// under 2^15 times 2^-7) for the float walks, so neither converts a tap.
#[derive(Clone)]
pub(crate) struct LinearTable {
    light: [u16; 256],
    level: [f32; 256],
}
/// Fractional bits of a [`LinearTable`] light.
pub(crate) const LINEAR_FRAC_BITS: u32 = 7;
/// One [`LinearTable`] light unit as a luma value.
const INV_LINEAR_ONE_UNIT: f32 = 1.0 / (1u32 << LINEAR_FRAC_BITS) as f32;

impl LinearTable {
    /// The table of `light` (luma units times 128, each at most 32_640).
    pub(crate) const fn new(light: [u16; 256]) -> Self {
        let mut level = [0.0f32; 256];
        let mut code = 0;
        while code < 256 {
            level[code] = light[code] as f32 * INV_LINEAR_ONE_UNIT;
            code += 1;
        }
        Self { light, level }
    }

    /// Every code's light, times 128.
    #[inline(always)]
    pub(crate) fn lights(&self) -> &[u16; 256] {
        &self.light
    }

    /// Every code's light as a luma value (the x86 lobe lanes read it).
    #[allow(dead_code)]
    #[inline(always)]
    pub(crate) fn levels(&self) -> &[f32; 256] {
        &self.level
    }

    /// The light of `code`, times 128.
    #[inline(always)]
    pub(crate) fn light(&self, code: u8) -> i32 {
        i32::from(self.light[usize::from(code)])
    }

    /// The light of `code` as a luma value.
    #[inline(always)]
    pub(crate) fn level(&self, code: u8) -> f32 {
        self.level[usize::from(code)]
    }
}

impl PartialEq for LinearTable {
    fn eq(&self, other: &Self) -> bool {
        // `level` follows from `light`.
        self.light == other.light
    }
}

impl Eq for LinearTable {}

impl core::fmt::Debug for LinearTable {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("LinearTable").field(&self.light).finish()
    }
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
            linear: None,
        })
    }

    /// The plane read through `table` (code to linear light) by the corner
    /// refiner's samplers ([`Self::bilinear`], [`Self::bilinear_interior_steps`],
    /// [`Self::bilinear_interior_steps_q22`], [`Self::fast_1d_interior_steps_q22`]),
    /// which then interpolate and difference light instead of codes. Their
    /// vector lanes take the scalar walk with a table. `None` keeps the codes.
    #[inline(always)]
    pub(crate) fn with_linear(self, table: Option<&'a LinearTable>) -> Self {
        // The Q22 walks' range needs light of at most 255 luma units (see
        // `linear.rs`); the built-in and the checked caller tables hold that.
        debug_assert!(
            table.is_none_or(|t| t.lights().iter().all(|&v| v <= 255 << LINEAR_FRAC_BITS)),
            "linear table over white"
        );
        Self {
            linear: table,
            ..self
        }
    }

    /// The table the samplers read through ([`Self::with_linear`]), for the
    /// vector backends.
    #[allow(dead_code)]
    #[inline(always)]
    pub(crate) fn linear_table(&self) -> Option<&'a LinearTable> {
        self.linear
    }

    /// The level the samplers give a flat area of `code`.
    #[inline(always)]
    pub(crate) fn code_level(&self, code: u8) -> f32 {
        match self.linear {
            Some(table) => table.level(code),
            None => f32::from(code),
        }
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

    /// Reads one pixel's luma at `(x, y)` using nearest-neighbor rounding
    /// (single-byte / single-cache-line read for `Plane1Bpp`, `Yuyv`, `Uyvy`,
    /// `Rgb565Le`, and `Rgb565Be`; 2×2 CFA block average for `Bayer8`).
    #[inline(always)]
    pub(crate) fn sample_nearest_u8(&self, x: f32, y: f32) -> u8 {
        let max_x = (self.width - 1) as f32;
        let max_y = (self.height - 1) as f32;
        let ix = (x + 0.5).clamp(0.0, max_x) as usize;
        let iy = (y + 0.5).clamp(0.0, max_y) as usize;
        let row = iy * self.stride;
        match self.format {
            DirectLumaFormat::Plane1Bpp => self.data[row + ix],
            DirectLumaFormat::Yuyv => self.data[row + ix * 2],
            DirectLumaFormat::Uyvy => self.data[row + ix * 2 + 1],
            DirectLumaFormat::Rgb565Le => {
                let off = row + ix * 2;
                rgb565_to_luma_u8(u16::from_le_bytes([self.data[off], self.data[off + 1]]))
            }
            DirectLumaFormat::Rgb565Be => {
                let off = row + ix * 2;
                rgb565_to_luma_u8(u16::from_be_bytes([self.data[off], self.data[off + 1]]))
            }
            DirectLumaFormat::Bayer8 => {
                let bx = ix.min(self.width.saturating_sub(2));
                let by = iy.min(self.height.saturating_sub(2));
                let r0 = by * self.stride + bx;
                let r1 = r0 + self.stride;
                let sum = u16::from(self.data[r0])
                    + u16::from(self.data[r0 + 1])
                    + u16::from(self.data[r1])
                    + u16::from(self.data[r1 + 1]);
                ((sum + 2) >> 2) as u8
            }
        }
    }

    /// Bandwidth-reduced 1D linear-interpolated interior profile sampler in Q22
    /// (`luma * 2^22`) for `CornerRefinerConfig::FAST` on non-Bayer formats:
    /// fixes the cross-axis coordinate to the nearest integer pixel and linearly
    /// interpolates only along the dominant axis, touching 1 row (1 PSRAM cache
    /// line) per horizontal step and 1 pixel per row per vertical step with a
    /// 2-tap sliding register cache.
    pub(crate) fn fast_1d_interior_steps_q22(
        &self,
        start: (f32, f32),
        step: (f32, f32),
        out: &mut [i32],
    ) {
        if out.is_empty() {
            return;
        }
        if let Some(table) = self.linear {
            return self.linear_fast_1d_q22(start, step, out, table);
        }
        if self.format == DirectLumaFormat::Bayer8 {
            self.bayer_bilinear_steps_q22(start, step, out);
            return;
        }
        const SCALE: f32 = 65_536.0;
        if self.width < 2
            || self.height < 2
            || out.len() > 256
            || !(start.0 >= 0.0
                && start.1 >= 0.0
                && start.0 < 28_000.0
                && start.1 < 28_000.0
                && step.0.abs() <= 16.0
                && step.1.abs() <= 16.0)
        {
            self.bilinear_interior_steps_q22(start, step, out);
            return;
        }
        let mut x = (start.0 * SCALE) as i32;
        let mut y = (start.1 * SCALE) as i32;
        let dx = (step.0 * SCALE) as i32;
        let dy = (step.1 * SCALE) as i32;
        let last = (out.len() - 1) as i32;
        let end_x = x.wrapping_add(dx.wrapping_mul(last));
        let end_y = y.wrapping_add(dy.wrapping_mul(last));
        let max_x = (self.width - 2) as i32;
        let max_y = (self.height - 2) as i32;
        let min_x = (x >> 16).min(end_x >> 16);
        let hi_x = (x >> 16).max(end_x >> 16);
        let min_y = (y >> 16).min(end_y >> 16);
        let hi_y = (y >> 16).max(end_y >> 16);
        if min_x < 0 || min_y < 0 || hi_x > max_x || hi_y > max_y {
            self.bilinear_interior_steps_q22(start, step, out);
            return;
        }

        let ptr = self.data.as_ptr();
        let stride = self.stride;
        let horiz = step.0.abs() >= step.1.abs();

        // Monomorphized 1D dominant-axis linear profile using raw pointers after
        // the linear endpoint proof above (`0 <= x >> 16 <= width - 2`,
        // `0 <= y >> 16 <= height - 2`, `out.len() <= 256`, `|step| <= 16` ->
        // no Q16 wrap, every `(ix, iy)` and `(ix+1, iy)` / `(ix, iy+1)` lies
        // strictly inside `(height - 1) * stride + width * bpp <= data.len()`):
        // - Horizontal `Plane1Bpp`/`Yuyv`/`Uyvy`: branchless 2-tap load from the
        //   same cache line (zero mispredicted cache branches, zero bounds checks).
        // - Vertical: 2-tap sliding cache with incremental `row0_ptr +=/-= stride`
        //   so consecutive rows avoid `iy * stride` multiplies and re-reads.
        macro_rules! run_fast_1d_direct {
            ($load_pair_h:expr, $load_one:expr) => {{
                #[allow(unsafe_code)]
                // SAFETY: Proven above: `self.width >= 2`, `self.height >= 2`,
                // `min_x >= 0`, `min_y >= 0`, `hi_x <= width - 2`,
                // `hi_y <= height - 2`, no Q16 overflow across `out.len() <= 256`
                // steps, and `StridedLuma::new_with_format` guaranteed
                // `data.len() >= (height - 1) * stride + width * bpp`.
                unsafe {
                    if horiz {
                        let y_start_i = ((y + 0x8000) >> 16) as usize;
                        let y_end_i = ((end_y + 0x8000) >> 16) as usize;
                        if y_start_i == y_end_i {
                            let row_ptr = ptr.add(y_start_i * stride);
                            for dst in out {
                                let ix = (x >> 16) as usize;
                                let fx = x & 0xFFFF;
                                let (p0, p1) = $load_pair_h(row_ptr, ix);
                                *dst = ((p0 << 16) + fx * (p1 - p0)) << 6;
                                x = x.wrapping_add(dx);
                            }
                        } else {
                            let mut prev_y = usize::MAX;
                            let mut row_ptr = ptr;
                            for dst in out {
                                let ix = (x >> 16) as usize;
                                let iy = ((y + 0x8000) >> 16) as usize;
                                let fx = x & 0xFFFF;
                                if iy != prev_y {
                                    row_ptr = ptr.add(iy * stride);
                                    prev_y = iy;
                                }
                                let (p0, p1) = $load_pair_h(row_ptr, ix);
                                *dst = ((p0 << 16) + fx * (p1 - p0)) << 6;
                                x = x.wrapping_add(dx);
                                y = y.wrapping_add(dy);
                            }
                        }
                    } else {
                        let mut prev_a = usize::MAX;
                        let mut prev_b = usize::MAX;
                        let (mut p0, mut p1) = (0i32, 0i32);
                        let mut row0_ptr = ptr;
                        for dst in out {
                            let ix = ((x + 0x8000) >> 16) as usize;
                            let iy = (y >> 16) as usize;
                            let fy = y & 0xFFFF;
                            if ix == prev_a && iy == prev_b {
                                // Cache hit.
                            } else if ix == prev_a && iy == prev_b.wrapping_add(1) {
                                p0 = p1;
                                row0_ptr = row0_ptr.add(stride);
                                p1 = $load_one(row0_ptr.add(stride), ix);
                            } else if ix == prev_a && iy.wrapping_add(1) == prev_b {
                                p1 = p0;
                                row0_ptr = row0_ptr.sub(stride);
                                p0 = $load_one(row0_ptr, ix);
                            } else {
                                row0_ptr = ptr.add(iy * stride);
                                p0 = $load_one(row0_ptr, ix);
                                p1 = $load_one(row0_ptr.add(stride), ix);
                            }
                            prev_a = ix;
                            prev_b = iy;
                            *dst = ((p0 << 16) + fy * (p1 - p0)) << 6;
                            x = x.wrapping_add(dx);
                            y = y.wrapping_add(dy);
                        }
                    }
                }
            }};
        }

        match self.format {
            DirectLumaFormat::Plane1Bpp => {
                run_fast_1d_direct!(
                    |row: *const u8, px: usize| {
                        (i32::from(*row.add(px)), i32::from(*row.add(px + 1)))
                    },
                    |row: *const u8, px: usize| i32::from(*row.add(px))
                );
            }
            DirectLumaFormat::Yuyv => {
                run_fast_1d_direct!(
                    |row: *const u8, px: usize| {
                        let p = row.add(px * 2);
                        (i32::from(*p), i32::from(*p.add(2)))
                    },
                    |row: *const u8, px: usize| i32::from(*row.add(px * 2))
                );
            }
            DirectLumaFormat::Uyvy => {
                run_fast_1d_direct!(
                    |row: *const u8, px: usize| {
                        let p = row.add(px * 2);
                        (i32::from(*p.add(1)), i32::from(*p.add(3)))
                    },
                    |row: *const u8, px: usize| i32::from(*row.add(px * 2 + 1))
                );
            }
            DirectLumaFormat::Rgb565Le => {
                run_fast_1d_direct!(
                    |row: *const u8, px: usize| {
                        let p = row.add(px * 2);
                        let a = i32::from(rgb565_to_luma_u8(u16::from_le_bytes([*p, *p.add(1)])));
                        let b = i32::from(rgb565_to_luma_u8(u16::from_le_bytes([
                            *p.add(2),
                            *p.add(3),
                        ])));
                        (a, b)
                    },
                    |row: *const u8, px: usize| {
                        let p = row.add(px * 2);
                        i32::from(rgb565_to_luma_u8(u16::from_le_bytes([*p, *p.add(1)])))
                    }
                );
            }
            DirectLumaFormat::Rgb565Be => {
                run_fast_1d_direct!(
                    |row: *const u8, px: usize| {
                        let p = row.add(px * 2);
                        let a = i32::from(rgb565_to_luma_u8(u16::from_be_bytes([*p, *p.add(1)])));
                        let b = i32::from(rgb565_to_luma_u8(u16::from_be_bytes([
                            *p.add(2),
                            *p.add(3),
                        ])));
                        (a, b)
                    },
                    |row: *const u8, px: usize| {
                        let p = row.add(px * 2);
                        i32::from(rgb565_to_luma_u8(u16::from_be_bytes([*p, *p.add(1)])))
                    }
                );
            }
            DirectLumaFormat::Bayer8 => {}
        }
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
    pub(crate) fn from_frame(frame: FrameRef<'a>) -> EidosResult<Option<Self>> {
        let Some(format) = DirectLumaFormat::from_fourcc(frame.format().code) else {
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
        let source = luma_source_ref(frame, LumaPolicy::PreferNative)?;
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
            linear: None,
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
    #[allow(dead_code)]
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

    /// Exact float equivalent of `box_is_interior(x0.floor()-1, y0.floor()-1, x1.ceil()+1, y1.ceil()+1)`
    /// without invoking `libm::floorf` / `libm::ceilf` on `no_std` targets.
    /// When `true`, every rounded cell centre `(sx, sy)` inside `[x0, x1] x [y0, y1]`
    /// (with up to 1 px margin) satisfies `1 <= sx <= width - 2` and `1 <= sy <= height - 2`.
    #[inline(always)]
    pub(crate) fn box_f32_is_interior_3x3(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> bool {
        self.width >= 5
            && self.height >= 5
            && x0 >= 2.0
            && y0 >= 2.0
            && x1 <= (self.width - 3) as f32
            && y1 <= (self.height - 3) as f32
            && x1 < 28_000.0
            && y1 < 28_000.0
    }

    /// Whether every convex cell centre inside `[x0, x1] x [y0, y1]` (including
    /// Q16 stepping error < 0.001 px) rounds strictly inside `[0, width - 1] x [0, height - 1]`.
    #[inline(always)]
    pub(crate) fn box_f32_is_interior_1tap(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> bool {
        self.width >= 2
            && self.height >= 2
            && x0 >= 0.5
            && y0 >= 0.5
            && x1 <= (self.width - 1) as f32 - 0.5
            && y1 <= (self.height - 1) as f32 - 0.5
            && x1 < 28_000.0
            && y1 < 28_000.0
    }

    /// Whether every convex cell centre inside `[x0, x1] x [y0, y1]` (including
    /// Q16 stepping error < 0.001 px) has its 2x2 bilinear footprint strictly
    /// inside `[0, width - 1] x [0, height - 1]`.
    #[cfg(any(test, not(target_pointer_width = "64")))]
    #[inline(always)]
    pub(crate) fn box_f32_is_interior_bilinear(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> bool {
        self.width >= 3
            && self.height >= 3
            && x0 >= 0.01
            && y0 >= 0.01
            && x1 <= (self.width - 2) as f32 - 0.01
            && y1 <= (self.height - 2) as f32 - 0.01
            && x1 < 28_000.0
            && y1 < 28_000.0
    }

    /// Precomputed 2D Q16 incremental stepper for an `n x n` bilinear cell grid
    /// (`1 <= n <= 9`), keeping all coordinates in registers with zero stack
    /// arrays, zero divisions, and only 8 `f32 -> i32` conversions per quad.
    #[inline(always)]
    fn init_grid_step_q16(
        corners: [crate::PointF; 4],
        n: usize,
        bias_q16: i32,
    ) -> (i32, i32, i32, i32, i32, i32, i32, i32) {
        const INV_N: [f32; 10] = [
            0.0,
            1.0,
            1.0 / 2.0,
            1.0 / 3.0,
            1.0 / 4.0,
            1.0 / 5.0,
            1.0 / 6.0,
            1.0 / 7.0,
            1.0 / 8.0,
            1.0 / 9.0,
        ];
        const FP: f32 = 65_536.0;
        let (p00, p10, p11, p01) = (corners[0], corners[1], corners[2], corners[3]);
        let inv_n = INV_N[n];
        let inv_n2 = inv_n * inv_n;
        let tx = (p10.x - p00.x) * inv_n;
        let ty = (p10.y - p00.y) * inv_n;
        let lx = (p01.x - p00.x) * inv_n;
        let ly = (p01.y - p00.y) * inv_n;
        let tw_x = ((p11.x - p01.x) - (p10.x - p00.x)) * inv_n2;
        let tw_y = ((p11.y - p01.y) - (p10.y - p00.y)) * inv_n2;
        let start_x = p00.x + 0.5 * (tx + lx) + 0.25 * tw_x;
        let start_y = p00.y + 0.5 * (ty + ly) + 0.25 * tw_y;
        (
            ((start_x * FP) as i32).wrapping_add(bias_q16),
            ((start_y * FP) as i32).wrapping_add(bias_q16),
            ((lx + 0.5 * tw_x) * FP) as i32,
            ((ly + 0.5 * tw_y) * FP) as i32,
            ((tx + 0.5 * tw_x) * FP) as i32,
            ((ty + 0.5 * tw_y) * FP) as i32,
            (tw_x * FP) as i32,
            (tw_y * FP) as i32,
        )
    }

    /// Starts loading the cache lines that
    /// [`Self::sample_grid_nearest_interior_corners_q16`] reads for this
    /// grid, so they arrive while the caller works on the quad before it. A
    /// hint only: it changes no result, and corners off the plane are fine.
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    pub(crate) fn prefetch_grid(&self, corners: [crate::PointF; 4], n: usize) {
        if n == 0 || n > 9 || !self.is_plane_1bpp() {
            return;
        }
        let (mut row_x, mut row_y, row_step_x, row_step_y, mut step_x, mut step_y, tw_x, tw_y) =
            Self::init_grid_step_q16(corners, n, 0x8000);
        let base = self.data.as_ptr();
        for _ in 0..n {
            let (mut x, mut y) = (row_x, row_y);
            for _ in 0..n {
                let row = ((y >> 16) as usize).wrapping_mul(self.stride);
                neon::prefetch(base.wrapping_add(row.wrapping_add((x >> 16) as usize)));
                x = x.wrapping_add(step_x);
                y = y.wrapping_add(step_y);
            }
            row_x = row_x.wrapping_add(row_step_x);
            row_y = row_y.wrapping_add(row_step_y);
            step_x = step_x.wrapping_add(tw_x);
            step_y = step_y.wrapping_add(tw_y);
        }
    }

    /// Samples an interior `n x n` bilinear cell grid (`1 <= n <= 9`) as 3x3
    /// means directly from `corners` using register-only 2D Q16 stepping and raw
    /// pointer loads after the caller has verified [`Self::box_f32_is_interior_3x3`]
    /// (zero `memset`, zero stack arrays, zero `divu`, zero bounds checks).
    #[inline]
    pub(crate) fn sample_grid_mean3x3_interior_corners_q16(
        &self,
        corners: [crate::PointF; 4],
        n: usize,
        values: &mut [u8],
    ) {
        if n == 0 || n > 9 || values.len() < n * n {
            return;
        }
        // Bias `-0x8000` combines `+0x8000` (round to nearest) and `-0x1_0000`
        // (`sx - 1` / `sy - 1` top-left of the 3x3 neighbourhood).
        let (
            mut row_x,
            mut row_y,
            row_step_x,
            row_step_y,
            mut col_step_x,
            mut col_step_y,
            tw_x,
            tw_y,
        ) = Self::init_grid_step_q16(corners, n, -0x8000);
        let ptr = self.data.as_ptr();
        let s = self.stride;
        let s2 = s * 2;
        let mut out_ptr = values.as_mut_ptr();

        macro_rules! run_mean3x3_grid {
            ($sample:expr) => {{
                #[allow(unsafe_code)]
                // SAFETY:
                // - `1 <= n <= 9` and `values.len() >= n * n` checked above, so
                //   `out_ptr` writes exactly `n * n` bytes inside `values`.
                // - Caller verified `box_f32_is_interior_3x3`, so every convex
                //   cell centre satisfies `1 <= sx <= width - 2` and
                //   `1 <= sy <= height - 2`, meaning `0 <= sx0 <= width - 3` and
                //   `0 <= sy0 <= height - 3`.
                unsafe {
                    for _gy in 0..n {
                        let mut cx = row_x;
                        let mut cy = row_y;
                        for _gx in 0..n {
                            let sx0 = (cx >> 16) as usize;
                            let sy0 = (cy >> 16) as usize;
                            cx = cx.wrapping_add(col_step_x);
                            cy = cy.wrapping_add(col_step_y);
                            *out_ptr = $sample(ptr, s, s2, sx0, sy0);
                            out_ptr = out_ptr.add(1);
                        }
                        row_x = row_x.wrapping_add(row_step_x);
                        row_y = row_y.wrapping_add(row_step_y);
                        col_step_x = col_step_x.wrapping_add(tw_x);
                        col_step_y = col_step_y.wrapping_add(tw_y);
                    }
                }
            }};
        }

        match self.format {
            DirectLumaFormat::Plane1Bpp => {
                run_mean3x3_grid!(
                    |ptr: *const u8, s: usize, s2: usize, sx0: usize, sy0: usize| {
                        let p = ptr.add(sy0 * s + sx0);
                        let sum = u32::from(*p)
                            + u32::from(*p.add(1))
                            + u32::from(*p.add(2))
                            + u32::from(*p.add(s))
                            + u32::from(*p.add(s + 1))
                            + u32::from(*p.add(s + 2))
                            + u32::from(*p.add(s2))
                            + u32::from(*p.add(s2 + 1))
                            + u32::from(*p.add(s2 + 2));
                        (((sum + 4) * 7282) >> 16) as u8
                    }
                );
            }
            DirectLumaFormat::Bayer8 => {
                run_mean3x3_grid!(
                    |ptr: *const u8, s: usize, s2: usize, sx0: usize, sy0: usize| {
                        let p = ptr.add(sy0 * s + sx0);
                        let r0 = u32::from(*p) + (u32::from(*p.add(1)) << 1) + u32::from(*p.add(2));
                        let r1 = u32::from(*p.add(s))
                            + (u32::from(*p.add(s + 1)) << 1)
                            + u32::from(*p.add(s + 2));
                        let r2 = u32::from(*p.add(s2))
                            + (u32::from(*p.add(s2 + 1)) << 1)
                            + u32::from(*p.add(s2 + 2));
                        ((r0 + (r1 << 1) + r2 + 8) >> 4) as u8
                    }
                );
            }
            DirectLumaFormat::Yuyv => {
                run_mean3x3_grid!(
                    |ptr: *const u8, s: usize, s2: usize, sx0: usize, sy0: usize| {
                        let p = ptr.add(sy0 * s + sx0 * 2);
                        let sum = u32::from(*p)
                            + u32::from(*p.add(2))
                            + u32::from(*p.add(4))
                            + u32::from(*p.add(s))
                            + u32::from(*p.add(s + 2))
                            + u32::from(*p.add(s + 4))
                            + u32::from(*p.add(s2))
                            + u32::from(*p.add(s2 + 2))
                            + u32::from(*p.add(s2 + 4));
                        (((sum + 4) * 7282) >> 16) as u8
                    }
                );
            }
            DirectLumaFormat::Uyvy => {
                run_mean3x3_grid!(
                    |ptr: *const u8, s: usize, s2: usize, sx0: usize, sy0: usize| {
                        let p = ptr.add(sy0 * s + sx0 * 2);
                        let sum = u32::from(*p.add(1))
                            + u32::from(*p.add(3))
                            + u32::from(*p.add(5))
                            + u32::from(*p.add(s + 1))
                            + u32::from(*p.add(s + 3))
                            + u32::from(*p.add(s + 5))
                            + u32::from(*p.add(s2 + 1))
                            + u32::from(*p.add(s2 + 3))
                            + u32::from(*p.add(s2 + 5));
                        (((sum + 4) * 7282) >> 16) as u8
                    }
                );
            }
            DirectLumaFormat::Rgb565Le => {
                run_mean3x3_grid!(
                    |ptr: *const u8, s: usize, s2: usize, sx0: usize, sy0: usize| {
                        let p = ptr.add(sy0 * s + sx0 * 2);
                        let mut rs = 0u32;
                        let mut gs = 0u32;
                        let mut bs = 0u32;
                        for row in [0usize, s, s2] {
                            let r = p.add(row);
                            let p0 = u16::from_le_bytes([*r, *r.add(1)]);
                            let p1 = u16::from_le_bytes([*r.add(2), *r.add(3)]);
                            let p2 = u16::from_le_bytes([*r.add(4), *r.add(5)]);
                            rs += u32::from(p0 >> 11) + u32::from(p1 >> 11) + u32::from(p2 >> 11);
                            gs += u32::from((p0 >> 5) & 0x3F)
                                + u32::from((p1 >> 5) & 0x3F)
                                + u32::from((p2 >> 5) & 0x3F);
                            bs +=
                                u32::from(p0 & 0x1F) + u32::from(p1 & 0x1F) + u32::from(p2 & 0x1F);
                        }
                        let sum256 = rs * 633 + gs * 607 + bs * 239;
                        ((((sum256 >> 4) + 72) * 7282) >> 20) as u8
                    }
                );
            }
            DirectLumaFormat::Rgb565Be => {
                run_mean3x3_grid!(
                    |ptr: *const u8, s: usize, s2: usize, sx0: usize, sy0: usize| {
                        let p = ptr.add(sy0 * s + sx0 * 2);
                        let mut rs = 0u32;
                        let mut gs = 0u32;
                        let mut bs = 0u32;
                        for row in [0usize, s, s2] {
                            let r = p.add(row);
                            let p0 = u16::from_be_bytes([*r, *r.add(1)]);
                            let p1 = u16::from_be_bytes([*r.add(2), *r.add(3)]);
                            let p2 = u16::from_be_bytes([*r.add(4), *r.add(5)]);
                            rs += u32::from(p0 >> 11) + u32::from(p1 >> 11) + u32::from(p2 >> 11);
                            gs += u32::from((p0 >> 5) & 0x3F)
                                + u32::from((p1 >> 5) & 0x3F)
                                + u32::from((p2 >> 5) & 0x3F);
                            bs +=
                                u32::from(p0 & 0x1F) + u32::from(p1 & 0x1F) + u32::from(p2 & 0x1F);
                        }
                        let sum256 = rs * 633 + gs * 607 + bs * 239;
                        ((((sum256 >> 4) + 72) * 7282) >> 20) as u8
                    }
                );
            }
        }
    }

    /// Samples an interior `n x n` bilinear cell grid (`1 <= n <= 9`) as 1-tap
    /// nearest pixels directly from `corners` using register-only 2D Q16 stepping
    /// and hoisted format dispatch after the caller has verified
    /// [`Self::box_f32_is_interior_1tap`] (zero `memset`, zero `divu`, zero
    /// bounds checks).
    #[inline]
    pub(crate) fn sample_grid_nearest_interior_corners_q16(
        &self,
        corners: [crate::PointF; 4],
        n: usize,
        values: &mut [u8],
    ) {
        if n == 0 || n > 9 || values.len() < n * n {
            return;
        }
        let (
            mut row_x,
            mut row_y,
            row_step_x,
            row_step_y,
            mut col_step_x,
            mut col_step_y,
            tw_x,
            tw_y,
        ) = Self::init_grid_step_q16(corners, n, 0x8000);
        let ptr = self.data.as_ptr();
        let s = self.stride;
        let mut out_ptr = values.as_mut_ptr();

        macro_rules! run_1tap_grid {
            ($sample:expr) => {{
                #[allow(unsafe_code)]
                // SAFETY:
                // - `1 <= n <= 9` and `values.len() >= n * n` checked above, so
                //   `out_ptr` writes exactly `n * n` bytes inside `values`.
                // - Caller verified `box_f32_is_interior_1tap`, so `0 <= sx < width`
                //   and `0 <= sy < height`.
                unsafe {
                    for _gy in 0..n {
                        let mut cx = row_x;
                        let mut cy = row_y;
                        for _gx in 0..n {
                            let sx = (cx >> 16) as usize;
                            let sy = (cy >> 16) as usize;
                            cx = cx.wrapping_add(col_step_x);
                            cy = cy.wrapping_add(col_step_y);
                            *out_ptr = $sample(ptr, s, sx, sy);
                            out_ptr = out_ptr.add(1);
                        }
                        row_x = row_x.wrapping_add(row_step_x);
                        row_y = row_y.wrapping_add(row_step_y);
                        col_step_x = col_step_x.wrapping_add(tw_x);
                        col_step_y = col_step_y.wrapping_add(tw_y);
                    }
                }
            }};
        }

        match self.format {
            DirectLumaFormat::Plane1Bpp => {
                run_1tap_grid!(
                    |ptr: *const u8, s: usize, sx: usize, sy: usize| *ptr.add(sy * s + sx)
                );
            }
            DirectLumaFormat::Yuyv => {
                run_1tap_grid!(
                    |ptr: *const u8, s: usize, sx: usize, sy: usize| *ptr.add(sy * s + sx * 2)
                );
            }
            DirectLumaFormat::Uyvy => {
                run_1tap_grid!(
                    |ptr: *const u8, s: usize, sx: usize, sy: usize| *ptr.add(sy * s + sx * 2 + 1)
                );
            }
            DirectLumaFormat::Rgb565Le => {
                run_1tap_grid!(|ptr: *const u8, s: usize, sx: usize, sy: usize| {
                    let p = ptr.add(sy * s + sx * 2);
                    rgb565_to_luma_u8(u16::from_le_bytes([*p, *p.add(1)]))
                });
            }
            DirectLumaFormat::Rgb565Be => {
                run_1tap_grid!(|ptr: *const u8, s: usize, sx: usize, sy: usize| {
                    let p = ptr.add(sy * s + sx * 2);
                    rgb565_to_luma_u8(u16::from_be_bytes([*p, *p.add(1)]))
                });
            }
            DirectLumaFormat::Bayer8 => {
                let max_bx = self.width - 2;
                let max_by = self.height - 2;
                run_1tap_grid!(|ptr: *const u8, s: usize, sx: usize, sy: usize| {
                    let bx = sx.min(max_bx);
                    let by = sy.min(max_by);
                    let p = ptr.add(by * s + bx);
                    let sum = u32::from(*p)
                        + u32::from(*p.add(1))
                        + u32::from(*p.add(s))
                        + u32::from(*p.add(s + 1));
                    ((sum + 2) >> 2) as u8
                });
            }
        }
    }

    /// Samples an interior `n x n` bilinear cell grid (`1 <= n <= 9`) on a 1bpp
    /// luma plane with pure-integer Q8 bilinear interpolation and register-only
    /// 2D Q16 stepping (zero float ops inside the cell loop).
    #[cfg(any(test, not(target_pointer_width = "64")))]
    #[inline]
    pub(crate) fn sample_grid_bilinear_interior_corners_q16(
        &self,
        corners: [crate::PointF; 4],
        n: usize,
        values: &mut [u8],
    ) {
        if n == 0 || n > 9 || values.len() < n * n || !self.is_plane_1bpp() {
            return;
        }
        let (
            mut row_x,
            mut row_y,
            row_step_x,
            row_step_y,
            mut col_step_x,
            mut col_step_y,
            tw_x,
            tw_y,
        ) = Self::init_grid_step_q16(corners, n, 0);
        let ptr = self.data.as_ptr();
        let s = self.stride;
        let mut out_ptr = values.as_mut_ptr();
        #[allow(unsafe_code)]
        // SAFETY:
        // - `1 <= n <= 9`, `values.len() >= n * n`, and `Plane1Bpp` checked above.
        // - Caller verified every corner lies strictly within
        //   `[0.01, width - 2.01] x [0.01, height - 2.01]`, so every cell centre
        //   satisfies `0 <= x0 <= width - 2` and `0 <= y0 <= height - 2`, keeping
        //   `(x0, y0), (x0 + 1, y0), (x0, y0 + 1), (x0 + 1, y0 + 1)` in bounds.
        unsafe {
            for _gy in 0..n {
                let mut cx = row_x;
                let mut cy = row_y;
                for _gx in 0..n {
                    let x0 = (cx >> 16) as usize;
                    let y0 = (cy >> 16) as usize;
                    let fx = ((cx >> 8) & 255) as u32;
                    let fy = ((cy >> 8) & 255) as u32;
                    cx = cx.wrapping_add(col_step_x);
                    cy = cy.wrapping_add(col_step_y);
                    let p = ptr.add(y0 * s + x0);
                    let w0 = 256 - fx;
                    let top = u32::from(*p) * w0 + u32::from(*p.add(1)) * fx;
                    let bot = u32::from(*p.add(s)) * w0 + u32::from(*p.add(s + 1)) * fx;
                    *out_ptr = ((top * (256 - fy) + bot * fy + 32_768) >> 16) as u8;
                    out_ptr = out_ptr.add(1);
                }
                row_x = row_x.wrapping_add(row_step_x);
                row_y = row_y.wrapping_add(row_step_y);
                col_step_x = col_step_x.wrapping_add(tw_x);
                col_step_y = col_step_y.wrapping_add(tw_y);
            }
        }
    }

    /// Samples arbitrary interior cell coordinates `(xs[i], ys[i])` as 3x3
    /// means with hoisted format dispatch after the caller has verified
    /// [`Self::box_f32_is_interior_3x3`] for the enclosing quad.
    #[inline]
    pub(crate) fn sample_cells_mean3x3_interior(&self, xs: &[f32], ys: &[f32], values: &mut [u8]) {
        let ptr = self.data.as_ptr();
        let s = self.stride;
        let s2 = s * 2;
        macro_rules! run_cells {
            ($sample:expr) => {{
                for ((dst, &x), &y) in values.iter_mut().zip(xs).zip(ys) {
                    let sx = (x + 0.5) as usize;
                    let sy = (y + 0.5) as usize;
                    #[allow(unsafe_code)]
                    // SAFETY: Caller verified `box_f32_is_interior_3x3` (`x, y >= 2.0`
                    // and `<= dim - 3.0`), so `1 <= sx <= width - 2` and
                    // `1 <= sy <= height - 2`.
                    {
                        *dst = unsafe { $sample(ptr, s, s2, sx, sy) };
                    }
                }
            }};
        }
        match self.format {
            DirectLumaFormat::Plane1Bpp => {
                run_cells!(
                    |ptr: *const u8, s: usize, s2: usize, sx: usize, sy: usize| {
                        let p = ptr.add((sy - 1) * s + (sx - 1));
                        let sum = u16::from(*p)
                            + u16::from(*p.add(1))
                            + u16::from(*p.add(2))
                            + u16::from(*p.add(s))
                            + u16::from(*p.add(s + 1))
                            + u16::from(*p.add(s + 2))
                            + u16::from(*p.add(s2))
                            + u16::from(*p.add(s2 + 1))
                            + u16::from(*p.add(s2 + 2));
                        ((u32::from(sum + 4) * 7282) >> 16) as u8
                    }
                );
            }
            DirectLumaFormat::Bayer8 => {
                run_cells!(
                    |ptr: *const u8, s: usize, s2: usize, sx: usize, sy: usize| {
                        let p = ptr.add((sy - 1) * s + (sx - 1));
                        let r0 = u16::from(*p) + (u16::from(*p.add(1)) << 1) + u16::from(*p.add(2));
                        let r1 = u16::from(*p.add(s))
                            + (u16::from(*p.add(s + 1)) << 1)
                            + u16::from(*p.add(s + 2));
                        let r2 = u16::from(*p.add(s2))
                            + (u16::from(*p.add(s2 + 1)) << 1)
                            + u16::from(*p.add(s2 + 2));
                        ((r0 + (r1 << 1) + r2 + 8) >> 4) as u8
                    }
                );
            }
            DirectLumaFormat::Yuyv => {
                run_cells!(
                    |ptr: *const u8, s: usize, s2: usize, sx: usize, sy: usize| {
                        let p = ptr.add((sy - 1) * s + (sx - 1) * 2);
                        let sum = u16::from(*p)
                            + u16::from(*p.add(2))
                            + u16::from(*p.add(4))
                            + u16::from(*p.add(s))
                            + u16::from(*p.add(s + 2))
                            + u16::from(*p.add(s + 4))
                            + u16::from(*p.add(s2))
                            + u16::from(*p.add(s2 + 2))
                            + u16::from(*p.add(s2 + 4));
                        ((u32::from(sum + 4) * 7282) >> 16) as u8
                    }
                );
            }
            DirectLumaFormat::Uyvy => {
                run_cells!(
                    |ptr: *const u8, s: usize, s2: usize, sx: usize, sy: usize| {
                        let p = ptr.add((sy - 1) * s + (sx - 1) * 2);
                        let sum = u16::from(*p.add(1))
                            + u16::from(*p.add(3))
                            + u16::from(*p.add(5))
                            + u16::from(*p.add(s + 1))
                            + u16::from(*p.add(s + 3))
                            + u16::from(*p.add(s + 5))
                            + u16::from(*p.add(s2 + 1))
                            + u16::from(*p.add(s2 + 3))
                            + u16::from(*p.add(s2 + 5));
                        ((u32::from(sum + 4) * 7282) >> 16) as u8
                    }
                );
            }
            DirectLumaFormat::Rgb565Le => {
                run_cells!(
                    |ptr: *const u8, s: usize, s2: usize, sx: usize, sy: usize| {
                        let p = ptr.add((sy - 1) * s + (sx - 1) * 2);
                        let mut rs = 0u32;
                        let mut gs = 0u32;
                        let mut bs = 0u32;
                        for row in [0usize, s, s2] {
                            let r = p.add(row);
                            let p0 = u16::from_le_bytes([*r, *r.add(1)]);
                            let p1 = u16::from_le_bytes([*r.add(2), *r.add(3)]);
                            let p2 = u16::from_le_bytes([*r.add(4), *r.add(5)]);
                            rs += u32::from(p0 >> 11) + u32::from(p1 >> 11) + u32::from(p2 >> 11);
                            gs += u32::from((p0 >> 5) & 0x3F)
                                + u32::from((p1 >> 5) & 0x3F)
                                + u32::from((p2 >> 5) & 0x3F);
                            bs +=
                                u32::from(p0 & 0x1F) + u32::from(p1 & 0x1F) + u32::from(p2 & 0x1F);
                        }
                        let sum256 = rs * 633 + gs * 607 + bs * 239;
                        ((((sum256 >> 4) + 72) * 7282) >> 20) as u8
                    }
                );
            }
            DirectLumaFormat::Rgb565Be => {
                run_cells!(
                    |ptr: *const u8, s: usize, s2: usize, sx: usize, sy: usize| {
                        let p = ptr.add((sy - 1) * s + (sx - 1) * 2);
                        let mut rs = 0u32;
                        let mut gs = 0u32;
                        let mut bs = 0u32;
                        for row in [0usize, s, s2] {
                            let r = p.add(row);
                            let p0 = u16::from_be_bytes([*r, *r.add(1)]);
                            let p1 = u16::from_be_bytes([*r.add(2), *r.add(3)]);
                            let p2 = u16::from_be_bytes([*r.add(4), *r.add(5)]);
                            rs += u32::from(p0 >> 11) + u32::from(p1 >> 11) + u32::from(p2 >> 11);
                            gs += u32::from((p0 >> 5) & 0x3F)
                                + u32::from((p1 >> 5) & 0x3F)
                                + u32::from((p2 >> 5) & 0x3F);
                            bs +=
                                u32::from(p0 & 0x1F) + u32::from(p1 & 0x1F) + u32::from(p2 & 0x1F);
                        }
                        let sum256 = rs * 633 + gs * 607 + bs * 239;
                        ((((sum256 >> 4) + 72) * 7282) >> 20) as u8
                    }
                );
            }
        }
    }

    /// [`Self::mean3x3`] for a centre whose 3x3 neighbourhood is in the
    /// plane (no clamping needed, so none is done).
    #[cfg(test)]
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
    #[cfg(test)]
    #[inline(always)]
    pub(crate) fn mean3x3_interior_packed2(&self, sx: i32, sy: i32) -> u8 {
        match self.format {
            DirectLumaFormat::Yuyv => self.mean3x3_interior_yuyv(sx, sy),
            DirectLumaFormat::Uyvy => self.mean3x3_interior_uyvy(sx, sy),
            DirectLumaFormat::Rgb565Le => self.mean3x3_interior_rgb565_le(sx, sy),
            DirectLumaFormat::Rgb565Be => self.mean3x3_interior_rgb565_be(sx, sy),
            DirectLumaFormat::Plane1Bpp | DirectLumaFormat::Bayer8 => {
                self.mean3x3_interior_r8(sx, sy)
            }
        }
    }

    /// Monomorphized `YUYV` interior 3x3 mean (single slice bounds check, Y at bytes 0, 2, 4).
    #[cfg(test)]
    #[inline(always)]
    pub(crate) fn mean3x3_interior_yuyv(&self, sx: i32, sy: i32) -> u8 {
        let top = (sy as usize - 1) * self.stride + (sx as usize - 1) * 2;
        let rows = &self.data[top..top + 2 * self.stride + 6];
        eidos_core::dataflow::add(eidos_core::dataflow::SAMPLES, 1);
        for k in 0..3 {
            eidos_core::dataflow::touch_at(rows, k * self.stride, 6);
        }
        let s = self.stride;
        let s2 = s * 2;
        let sum = u16::from(rows[0])
            + u16::from(rows[2])
            + u16::from(rows[4])
            + u16::from(rows[s])
            + u16::from(rows[s + 2])
            + u16::from(rows[s + 4])
            + u16::from(rows[s2])
            + u16::from(rows[s2 + 2])
            + u16::from(rows[s2 + 4]);
        ((u32::from(sum + 4) * 7282) >> 16) as u8
    }

    /// Monomorphized `UYVY` interior 3x3 mean (single slice bounds check, Y at bytes 1, 3, 5).
    #[cfg(test)]
    #[inline(always)]
    pub(crate) fn mean3x3_interior_uyvy(&self, sx: i32, sy: i32) -> u8 {
        let top = (sy as usize - 1) * self.stride + (sx as usize - 1) * 2;
        let rows = &self.data[top..top + 2 * self.stride + 6];
        eidos_core::dataflow::add(eidos_core::dataflow::SAMPLES, 1);
        for k in 0..3 {
            eidos_core::dataflow::touch_at(rows, k * self.stride, 6);
        }
        let s = self.stride;
        let s2 = s * 2;
        let sum = u16::from(rows[1])
            + u16::from(rows[3])
            + u16::from(rows[5])
            + u16::from(rows[s + 1])
            + u16::from(rows[s + 3])
            + u16::from(rows[s + 5])
            + u16::from(rows[s2 + 1])
            + u16::from(rows[s2 + 3])
            + u16::from(rows[s2 + 5]);
        ((u32::from(sum + 4) * 7282) >> 16) as u8
    }

    /// Monomorphized little-endian `RGB565` interior 3x3 mean: sums `(R5, G6, B5)`
    /// across all 9 pixels before a single luma dot-product (9x fewer multiplies).
    #[cfg(test)]
    #[inline(always)]
    pub(crate) fn mean3x3_interior_rgb565_le(&self, sx: i32, sy: i32) -> u8 {
        let top = (sy as usize - 1) * self.stride + (sx as usize - 1) * 2;
        let rows = &self.data[top..top + 2 * self.stride + 6];
        eidos_core::dataflow::add(eidos_core::dataflow::SAMPLES, 1);
        for k in 0..3 {
            eidos_core::dataflow::touch_at(rows, k * self.stride, 6);
        }
        let s = self.stride;
        let s2 = s * 2;
        let mut rs = 0u32;
        let mut gs = 0u32;
        let mut bs = 0u32;
        for row in [0usize, s, s2] {
            let p0 = u16::from_le_bytes([rows[row], rows[row + 1]]);
            let p1 = u16::from_le_bytes([rows[row + 2], rows[row + 3]]);
            let p2 = u16::from_le_bytes([rows[row + 4], rows[row + 5]]);
            rs += u32::from(p0 >> 11) + u32::from(p1 >> 11) + u32::from(p2 >> 11);
            gs += u32::from((p0 >> 5) & 0x3F)
                + u32::from((p1 >> 5) & 0x3F)
                + u32::from((p2 >> 5) & 0x3F);
            bs += u32::from(p0 & 0x1F) + u32::from(p1 & 0x1F) + u32::from(p2 & 0x1F);
        }
        let sum256 = rs * 633 + gs * 607 + bs * 239;
        ((((sum256 >> 4) + 72) * 7282) >> 20) as u8
    }

    /// Monomorphized big-endian `RGB565` interior 3x3 mean: sums `(R5, G6, B5)`
    /// across all 9 pixels before a single luma dot-product (9x fewer multiplies).
    #[cfg(test)]
    #[inline(always)]
    pub(crate) fn mean3x3_interior_rgb565_be(&self, sx: i32, sy: i32) -> u8 {
        let top = (sy as usize - 1) * self.stride + (sx as usize - 1) * 2;
        let rows = &self.data[top..top + 2 * self.stride + 6];
        eidos_core::dataflow::add(eidos_core::dataflow::SAMPLES, 1);
        for k in 0..3 {
            eidos_core::dataflow::touch_at(rows, k * self.stride, 6);
        }
        let s = self.stride;
        let s2 = s * 2;
        let mut rs = 0u32;
        let mut gs = 0u32;
        let mut bs = 0u32;
        for row in [0usize, s, s2] {
            let p0 = u16::from_be_bytes([rows[row], rows[row + 1]]);
            let p1 = u16::from_be_bytes([rows[row + 2], rows[row + 3]]);
            let p2 = u16::from_be_bytes([rows[row + 4], rows[row + 5]]);
            rs += u32::from(p0 >> 11) + u32::from(p1 >> 11) + u32::from(p2 >> 11);
            gs += u32::from((p0 >> 5) & 0x3F)
                + u32::from((p1 >> 5) & 0x3F)
                + u32::from((p2 >> 5) & 0x3F);
            bs += u32::from(p0 & 0x1F) + u32::from(p1 & 0x1F) + u32::from(p2 & 0x1F);
        }
        let sum256 = rs * 633 + gs * 607 + bs * 239;
        ((((sum256 >> 4) + 72) * 7282) >> 20) as u8
    }

    /// Monomorphized R8 interior 3x3 mean (avoids per-cell `self.bayer` check).
    #[cfg(test)]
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
    #[cfg(test)]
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
        if let Some(table) = self.linear {
            return self.linear_bilinear(x, y, table);
        }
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
    /// shifts `(u, v) = (x - 0.5, y - 0.5)` and bilinearly interpolates the 4
    /// surrounding 2×2 raw Bayer block means `B(ix, iy)..B(ix+1, iy+1)` from
    /// the clamped 3×3 raw Bayer neighborhood. Every 2×2 block contains exact
    /// `(1R + 2G + 1B)/4` regardless of parity or pattern (`RGGB`/`BGGR`/
    /// `GRBG`/`GBRG`), eliminating CFA ripple with zero phase shift, sharper
    /// edge response, and 9 loads across 3 rows instead of 16 across 4 rows.
    #[inline]
    fn bayer_bilinear(&self, x: f32, y: f32) -> f32 {
        let max_u = self.width.saturating_sub(2) as f32;
        let max_v = self.height.saturating_sub(2) as f32;
        let u = (x - 0.5).clamp(0.0, max_u);
        let v = (y - 0.5).clamp(0.0, max_v);
        let ix = u as usize;
        let iy = v as usize;
        let fx = u - ix as f32;
        let fy = v - iy as f32;
        let x1 = (ix + 1).min(self.width - 1);
        let x2 = (ix + 2).min(self.width - 1);
        let y1 = (iy + 1).min(self.height - 1);
        let y2 = (iy + 2).min(self.height - 1);
        let data = self.data;
        let s = self.stride;
        let h_pair = |row_y: usize| -> (u16, u16) {
            let r = row_y * s;
            let a = u16::from(data[r + ix]);
            let b = u16::from(data[r + x1]);
            let c = u16::from(data[r + x2]);
            (a + b, b + c)
        };
        let (h00, h01) = h_pair(iy);
        let (h10, h11) = h_pair(y1);
        let (h20, h21) = h_pair(y2);
        let b00 = f32::from(h00 + h10) * 0.25;
        let b10 = f32::from(h01 + h11) * 0.25;
        let b01 = f32::from(h10 + h20) * 0.25;
        let b11 = f32::from(h11 + h21) * 0.25;
        let top = (b10 - b00) * fx + b00;
        let bottom = (b11 - b01) * fx + b01;
        (bottom - top) * fy + top
    }

    /// Whether every point of the segment `a`..`b` lies where
    /// [`Self::bilinear_interior_steps`] may sample it: `0 <= x < width - 1` and
    /// `0 <= y < height - 1` (or `0.51 <= x <= width - 1.51` for Bayer8 shifted
    /// 3×3 windows). The region is convex, so the endpoints decide.
    #[inline(always)]
    pub(crate) fn segment_is_interior(&self, a: (f32, f32), b: (f32, f32)) -> bool {
        if self.format == DirectLumaFormat::Bayer8 {
            if self.width < 3 || self.height < 3 {
                return false;
            }
            let max_x = (self.width - 2) as f32 + 0.49;
            let max_y = (self.height - 2) as f32 + 0.49;
            let inside = |(x, y): (f32, f32)| x >= 0.51 && y >= 0.51 && x <= max_x && y <= max_y;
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
        if let Some(table) = self.linear {
            // On x86 the scalar light walk costs what the AVX2 code lane
            // does (a table load per tap where the lane converts), and an
            // AVX2 gather of the light was slower than both: no x86 lane.
            #[cfg(all(feature = "neon", target_arch = "aarch64"))]
            if self.format == DirectLumaFormat::Plane1Bpp {
                // The scalar light walk's rounded 16.16 positions.
                const ONE: f32 = 65536.0;
                let fixed = |v: f32| (v * ONE).round() as i64;
                let (at, by) = (
                    (fixed(start.0), fixed(start.1)),
                    (fixed(step.0), fixed(step.1)),
                );
                if neon::bilinear_steps_light(self.data, self.stride, at, by, out, table.lights()) {
                    return;
                }
            }
            return self.linear_steps(start, step, out, table);
        }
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
            for (j, value) in out.iter_mut().enumerate() {
                let s = j as f32;
                *value = self.bilinear(step.0 * s + start.0, step.1 * s + start.1);
            }
            // Needed on 64-bit targets, where the block below follows.
            #[allow(clippy::needless_return)]
            return;
        }
        #[cfg(not(target_pointer_width = "32"))]
        {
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
    }

    /// [`Self::bilinear_interior_steps`]' walk from the 16.16 position
    /// `(x, y)` in 16.16 steps `(dx, dy)`.
    ///
    /// Uses a single slice borrow per sample and the exact IEEE-754 operation
    /// order matched bit-for-bit by the `x86`, `neon`, and `rvv` SIMD backends.
    /// On 32-bit MCUs without SIMD, [`Self::bilinear_interior_steps`] uses
    /// [`Self::bilinear_steps_scalar_i32`] instead so soft-float calls drop
    /// from 11 to 2 per sample with zero overflow.
    #[cfg(not(target_pointer_width = "32"))]
    #[inline(always)]
    fn bilinear_steps_scalar(
        &self,
        (mut x, mut y): (i64, i64),
        (dx, dy): (i64, i64),
        out: &mut [f32],
    ) {
        const INV_ONE: f32 = 1.0 / 65536.0;
        let data = self.data;
        let stride = self.stride;
        for value in out {
            let x0 = (x >> 16) as usize;
            let y0 = (y >> 16) as usize;
            let fx = (x & 0xffff) as f32 * INV_ONE;
            let fy = (y & 0xffff) as f32 * INV_ONE;
            let base = y0 * stride + x0;
            let rows = &data[base..base + stride + 2];
            eidos_core::dataflow::add(eidos_core::dataflow::SAMPLES, 1);
            eidos_core::dataflow::touch(rows.as_ptr(), 2);
            eidos_core::dataflow::touch(rows[stride..].as_ptr(), 2);
            let p00 = f32::from(rows[0]);
            let p10 = f32::from(rows[1]);
            let p01 = f32::from(rows[stride]);
            let p11 = f32::from(rows[stride + 1]);
            let top = (p10 - p00) * fx + p00;
            let bottom = (p11 - p01) * fx + p01;
            *value = (bottom - top) * fy + top;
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
        if let Some(table) = self.linear {
            #[cfg(all(feature = "neon", target_arch = "aarch64"))]
            if self.format == DirectLumaFormat::Plane1Bpp {
                // The scalar light walk's truncated 16.16 positions.
                const SCALE: f32 = 65_536.0;
                let fixed = |v: f32| (v * SCALE) as i32;
                let (at, by) = (
                    (fixed(start.0), fixed(start.1)),
                    (fixed(step.0), fixed(step.1)),
                );
                if neon::bilinear_steps_q22_light(
                    self.data,
                    self.stride,
                    at,
                    by,
                    out,
                    table.lights(),
                ) {
                    return;
                }
            }
            return self.linear_steps_q22(start, step, out, table);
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
            #[cfg(all(feature = "neon", target_arch = "aarch64"))]
            if neon::bilinear_steps_q22(data, stride, (x, y), (dx, dy), out) {
                return;
            }
            let mut prev_x0 = usize::MAX;
            let mut prev_y0 = usize::MAX;
            let (mut p00, mut p10, mut p01, mut p11) = (0i32, 0i32, 0i32, 0i32);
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
                if x0 != prev_x0 || y0 != prev_y0 {
                    let base = y0 * stride + x0;
                    p00 = i32::from(unsafe { *data.get_unchecked(base) });
                    p10 = i32::from(unsafe { *data.get_unchecked(base + 1) });
                    p01 = i32::from(unsafe { *data.get_unchecked(base + stride) });
                    p11 = i32::from(unsafe { *data.get_unchecked(base + stride + 1) });
                    prev_x0 = x0;
                    prev_y0 = y0;
                }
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
        let mut u = ((start.0 - 0.5) * SCALE) as i32;
        let mut v = ((start.1 - 0.5) * SCALE) as i32;
        let dx = (step.0 * SCALE) as i32;
        let dy = (step.1 * SCALE) as i32;
        let data = self.data;
        let s = self.stride;
        let s2 = s * 2;
        let last = (out.len() - 1) as i32;
        let end_u = u.wrapping_add(dx.wrapping_mul(last));
        let end_v = v.wrapping_add(dy.wrapping_mul(last));
        let min_ix = (u >> 16).min(end_u >> 16);
        let max_ix = (u >> 16).max(end_u >> 16);
        let min_iy = (v >> 16).min(end_v >> 16);
        let max_iy = (v >> 16).max(end_v >> 16);
        let all_in_bounds = min_ix >= 0
            && min_iy >= 0
            && (max_ix as usize) + 2 < self.width
            && (max_iy as usize) + 2 < self.height
            && (max_iy as usize) * s + (max_ix as usize) + s2 + 3 <= data.len();
        if all_in_bounds {
            let ptr = data.as_ptr();
            let mut prev_ix = usize::MAX;
            let mut prev_iy = usize::MAX;
            // Bit 0: row-slide cache (`h00/h01/h20/h21`) valid; bit 1: col-slide cache (`v00/v01/v20/v21`) valid.
            let mut cache_mode = 0u8;
            let (mut b00, mut b10, mut b01, mut b11) = (0i32, 0i32, 0i32, 0i32);
            let (mut h00, mut h01, mut h20, mut h21) = (0i32, 0i32, 0i32, 0i32);
            let (mut v00, mut v01, mut v20, mut v21) = (0i32, 0i32, 0i32, 0i32);
            for value in out {
                let ix = (u >> 16) as usize;
                let iy = (v >> 16) as usize;
                let fx = (u >> 5) & 0x7ff;
                let fy = (v >> 5) & 0x7ff;
                if ix != prev_ix || iy != prev_iy {
                    let base = iy * s + ix;
                    #[allow(unsafe_code)]
                    // SAFETY: `all_in_bounds` verified linear endpoints `(min/max_ix, min/max_iy)`
                    // lie strictly within `[0..width-2) x [0..height-2)` and `base + s2 + 3 <= data.len()`.
                    unsafe {
                        let p = ptr.add(base);
                        if (cache_mode & 1) != 0 && ix == prev_ix && iy == prev_iy.wrapping_add(1) {
                            let r2 = p.add(s2);
                            let a = i32::from(*r2);
                            let b = i32::from(*r2.add(1));
                            let c = i32::from(*r2.add(2));
                            let nh0 = a + b;
                            let nh1 = b + c;
                            b00 = b01;
                            b10 = b11;
                            b01 = h20 + nh0;
                            b11 = h21 + nh1;
                            h20 = nh0;
                            h21 = nh1;
                            cache_mode = 1;
                        } else if (cache_mode & 1) != 0
                            && ix == prev_ix
                            && iy.wrapping_add(1) == prev_iy
                        {
                            let a = i32::from(*p);
                            let b = i32::from(*p.add(1));
                            let c = i32::from(*p.add(2));
                            let nh0 = a + b;
                            let nh1 = b + c;
                            b01 = b00;
                            b11 = b10;
                            b00 = nh0 + h00;
                            b10 = nh1 + h01;
                            h00 = nh0;
                            h01 = nh1;
                            cache_mode = 1;
                        } else if (cache_mode & 2) != 0
                            && iy == prev_iy
                            && ix == prev_ix.wrapping_add(1)
                        {
                            let n0 = i32::from(*p.add(2));
                            let n1 = i32::from(*p.add(s + 2));
                            let n2 = i32::from(*p.add(s2 + 2));
                            let nv0 = n0 + n1;
                            let nv1 = n1 + n2;
                            b00 = b10;
                            b01 = b11;
                            b10 = v20 + nv0;
                            b11 = v21 + nv1;
                            v20 = nv0;
                            v21 = nv1;
                            cache_mode = 2;
                        } else if (cache_mode & 2) != 0
                            && iy == prev_iy
                            && ix.wrapping_add(1) == prev_ix
                        {
                            let n0 = i32::from(*p);
                            let n1 = i32::from(*p.add(s));
                            let n2 = i32::from(*p.add(s2));
                            let nv0 = n0 + n1;
                            let nv1 = n1 + n2;
                            b10 = b00;
                            b11 = b01;
                            b00 = nv0 + v00;
                            b01 = nv1 + v01;
                            v00 = nv0;
                            v01 = nv1;
                            cache_mode = 2;
                        } else {
                            let a0 = i32::from(*p);
                            let b0 = i32::from(*p.add(1));
                            let c0 = i32::from(*p.add(2));
                            let a1 = i32::from(*p.add(s));
                            let b1 = i32::from(*p.add(s + 1));
                            let c1 = i32::from(*p.add(s + 2));
                            let a2 = i32::from(*p.add(s2));
                            let b2 = i32::from(*p.add(s2 + 1));
                            let c2 = i32::from(*p.add(s2 + 2));
                            let (r00, r01) = (a0 + b0, b0 + c0);
                            let (r10, r11) = (a1 + b1, b1 + c1);
                            let (r20, r21) = (a2 + b2, b2 + c2);
                            h00 = r00;
                            h01 = r01;
                            h20 = r20;
                            h21 = r21;
                            v00 = a0 + a1;
                            v01 = a1 + a2;
                            v20 = c0 + c1;
                            v21 = c1 + c2;
                            b00 = r00 + r10;
                            b10 = r01 + r11;
                            b01 = r10 + r20;
                            b11 = r11 + r21;
                            cache_mode = 3;
                        }
                    }
                    prev_ix = ix;
                    prev_iy = iy;
                }
                // `b..` holds `4 * luma` (<= 1020), so `top`/`bot` hold `luma * 2048`
                // and `*value` holds exact Q22 `luma * 4_194_304 < i32::MAX`.
                let top = (b00 << 9) + (((b10 - b00) * fx) >> 2);
                let bot = (b01 << 9) + (((b11 - b01) * fx) >> 2);
                *value = (top << 11) + (bot - top) * fy;
                u = u.wrapping_add(dx);
                v = v.wrapping_add(dy);
            }
            return;
        }
        for value in out {
            let ix = (u >> 16).clamp(0, self.width.saturating_sub(3) as i32) as usize;
            let iy = (v >> 16).clamp(0, self.height.saturating_sub(3) as i32) as usize;
            let fx = (u >> 5) & 0x7ff;
            let fy = (v >> 5) & 0x7ff;
            let base = iy * s + ix;
            let rows = &data[base..base + s2 + 3];
            let h_pair = |off: usize| -> (i32, i32) {
                let a = i32::from(rows[off]);
                let b = i32::from(rows[off + 1]);
                let c = i32::from(rows[off + 2]);
                (a + b, b + c)
            };
            let (h00, h01) = h_pair(0);
            let (h10, h11) = h_pair(s);
            let (h20, h21) = h_pair(s2);
            let b00 = h00 + h10;
            let b10 = h01 + h11;
            let b01 = h10 + h20;
            let b11 = h11 + h21;
            let top = (b00 << 9) + (((b10 - b00) * fx) >> 2);
            let bot = (b01 << 9) + (((b11 - b01) * fx) >> 2);
            *value = (top << 11) + (bot - top) * fy;
            u = u.wrapping_add(dx);
            v = v.wrapping_add(dy);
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

        #[inline(always)]
        fn rgb565_luma_fast(px: u16) -> i32 {
            let r5 = u32::from(px >> 11);
            let g6 = u32::from((px >> 5) & 0x3F);
            let b5 = u32::from(px & 0x1F);
            ((r5 * 633 + g6 * 607 + b5 * 239) >> 8) as i32
        }

        // Same-cell `(prev_x0, prev_y0)` skip + 4-way cardinal 1-step slide:
        // skips 100% of loads on repeated 0.5 px sub-steps and loads only 2
        // pixels (instead of 4) on +/-x/+/-y integer transitions across all 4
        // tag sides, cutting memory traffic and RGB565 conversions by ~3.5x.
        macro_rules! run_loop_cached {
            ($read_one:expr, $read_pair:expr) => {{
                let mut x = x_init;
                let mut y = y_init;
                let mut prev_x0 = usize::MAX;
                let mut prev_y0 = usize::MAX;
                let (mut p00, mut p10, mut p01, mut p11) = (0i32, 0i32, 0i32, 0i32);
                for value in out.iter_mut() {
                    let x0 = (x >> 16) as usize;
                    let y0 = (y >> 16) as usize;
                    let fx = (x >> 5) & 0x7ff;
                    let fy = (y >> 5) & 0x7ff;
                    if x0 != prev_x0 || y0 != prev_y0 {
                        let base = y0 * stride + x0 * 2;
                        if x0 == prev_x0 && y0 == prev_y0.wrapping_add(1) {
                            p00 = p01;
                            p10 = p11;
                            (p01, p11) = $read_pair(base + stride);
                        } else if x0 == prev_x0 && y0.wrapping_add(1) == prev_y0 {
                            p01 = p00;
                            p11 = p10;
                            (p00, p10) = $read_pair(base);
                        } else if y0 == prev_y0 && x0 == prev_x0.wrapping_add(1) {
                            p00 = p10;
                            p01 = p11;
                            p10 = $read_one(base + 2);
                            p11 = $read_one(base + stride + 2);
                        } else if y0 == prev_y0 && x0.wrapping_add(1) == prev_x0 {
                            p10 = p00;
                            p11 = p01;
                            p00 = $read_one(base);
                            p01 = $read_one(base + stride);
                        } else {
                            (p00, p10) = $read_pair(base);
                            (p01, p11) = $read_pair(base + stride);
                        }
                        prev_x0 = x0;
                        prev_y0 = y0;
                    }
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
                DirectLumaFormat::Yuyv => run_loop_cached!(
                    |off: usize| unsafe { i32::from(*ptr.add(off)) },
                    |off: usize| unsafe {
                        (i32::from(*ptr.add(off)), i32::from(*ptr.add(off + 2)))
                    }
                ),
                DirectLumaFormat::Uyvy => run_loop_cached!(
                    |off: usize| unsafe { i32::from(*ptr.add(off + 1)) },
                    |off: usize| unsafe {
                        (i32::from(*ptr.add(off + 1)), i32::from(*ptr.add(off + 3)))
                    }
                ),
                DirectLumaFormat::Rgb565Le => run_loop_cached!(
                    |off: usize| unsafe {
                        rgb565_luma_fast(u16::from_le_bytes([*ptr.add(off), *ptr.add(off + 1)]))
                    },
                    |off: usize| unsafe {
                        let a = u16::from_le_bytes([*ptr.add(off), *ptr.add(off + 1)]);
                        let b = u16::from_le_bytes([*ptr.add(off + 2), *ptr.add(off + 3)]);
                        (rgb565_luma_fast(a), rgb565_luma_fast(b))
                    }
                ),
                DirectLumaFormat::Rgb565Be => run_loop_cached!(
                    |off: usize| unsafe {
                        rgb565_luma_fast(u16::from_be_bytes([*ptr.add(off), *ptr.add(off + 1)]))
                    },
                    |off: usize| unsafe {
                        let a = u16::from_be_bytes([*ptr.add(off), *ptr.add(off + 1)]);
                        let b = u16::from_be_bytes([*ptr.add(off + 2), *ptr.add(off + 3)]);
                        (rgb565_luma_fast(a), rgb565_luma_fast(b))
                    }
                ),
                DirectLumaFormat::Plane1Bpp | DirectLumaFormat::Bayer8 => unreachable!(),
            }
            return;
        }

        // Boundary fallback: clamp each step to `[0, width - 1] x [0, height - 1]`.
        let max_x = self.width as i32 - 1;
        let max_y = self.height as i32 - 1;
        let mut x = x_init;
        let mut y = y_init;
        for value in out.iter_mut() {
            let x0 = (x >> 16).clamp(0, max_x) as usize;
            let x1 = ((x >> 16) + 1).clamp(0, max_x) as usize;
            let y0 = (y >> 16).clamp(0, max_y) as usize;
            let y1 = ((y >> 16) + 1).clamp(0, max_y) as usize;
            let fx = (x >> 5) & 0x7ff;
            let fy = (y >> 5) & 0x7ff;
            let r0 = y0 * stride;
            let r1 = y1 * stride;
            let p00 = i32::from(self.sample_packed2_at(r0, x0));
            let p10 = i32::from(self.sample_packed2_at(r0, x1));
            let p01 = i32::from(self.sample_packed2_at(r1, x0));
            let p11 = i32::from(self.sample_packed2_at(r1, x1));
            let top = (p00 << 11) + (p10 - p00) * fx;
            let bot = (p01 << 11) + (p11 - p01) * fx;
            *value = (top << 11) + (bot - top) * fy;
            x = x.wrapping_add(dx);
            y = y.wrapping_add(dy);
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

        #[cfg(not(target_pointer_width = "32"))]
        let mut got64 = [0.0f32; 48];
        let mut got32 = [0.0f32; 48];
        #[cfg(not(target_pointer_width = "32"))]
        plane.bilinear_steps_scalar((x, y), (dx, dy), &mut got64);
        plane.bilinear_steps_scalar_i32((x as i32, y as i32), (dx as i32, dy as i32), &mut got32);

        for j in 0..48 {
            let px = (x + dx * j as i64) as f32 / 65536.0;
            let py = (y + dy * j as i64) as f32 / 65536.0;
            let want = plane.bilinear(px, py);
            #[cfg(not(target_pointer_width = "32"))]
            assert!(
                (got64[j] - want).abs() <= 1e-4,
                "f32 j={j}: got={} want={want}",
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

        // 3. Verify incremental cardinal (+x, -x, +y, -y) and oblique sliding
        //    caches in `bayer_bilinear_steps_q22` match scalar `bayer_bilinear`.
        let mut noisy = vec![0u8; w * h];
        let mut seed = 0x1234_5678u32;
        for px in &mut noisy {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            *px = (seed >> 24) as u8;
        }
        let nplane = StridedLuma::new_bayer(&noisy, w, w, h).expect("noisy bayer");
        for (start, step) in [
            ((5.25f32, 11.75f32), (0.5f32, 0.0f32)),
            ((24.75, 11.75), (-0.5, 0.0)),
            ((13.35, 5.15), (0.0, 0.5)),
            ((13.35, 25.85), (0.0, -0.5)),
            ((6.2, 7.4), (0.35, 0.35)),
            ((24.8, 7.4), (-0.4, 0.3)),
            ((24.8, 24.6), (-0.3, -0.4)),
        ] {
            let mut q22 = [0i32; 25];
            nplane.bilinear_interior_steps_q22(start, step, &mut q22);
            for (k, &got_q) in q22.iter().enumerate() {
                let x = start.0 + step.0 * k as f32;
                let y = start.1 + step.1 * k as f32;
                let got = got_q as f32 / 4_194_304.0;
                let want = nplane.bilinear(x, y);
                assert!(
                    (got - want).abs() < 0.15,
                    "slide mismatch step={step:?} k={k} ({x},{y}): got={got} want={want}"
                );
            }
        }
    }

    #[test]
    fn packed2_sliding_cache_and_mean3x3_match_scalar_reference() {
        let (w, h) = (32usize, 32usize);
        let stride = w * 2 + 8; // padded 2-bpp stride
        let mut buf = vec![0u8; stride * h];
        let mut seed = 0x51A7_91D3u32;
        for b in &mut buf {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            *b = (seed >> 24) as u8;
        }
        for fmt in [
            DirectLumaFormat::Yuyv,
            DirectLumaFormat::Uyvy,
            DirectLumaFormat::Rgb565Le,
            DirectLumaFormat::Rgb565Be,
        ] {
            let plane = StridedLuma::new_with_format(&buf, stride, w, h, fmt).expect("packed2");
            // 1. Interior 3x3 mean parity vs clamped `mean3x3` (exact for YUV422, <= 1 LSB for fused RGB565).
            for y in 1..h - 1 {
                for x in 1..w - 1 {
                    let fast = plane.mean3x3_interior(x as i32, y as i32);
                    let ref_m = plane.mean3x3(x as i32, y as i32);
                    let tol = if matches!(fmt, DirectLumaFormat::Yuyv | DirectLumaFormat::Uyvy) {
                        0
                    } else {
                        1
                    };
                    assert!(
                        fast.abs_diff(ref_m) <= tol,
                        "{fmt:?} mean3x3 ({x},{y}): fast={fast} ref={ref_m}"
                    );
                }
            }
            // 2. 7-direction interior sliding-cache parity + out-of-bounds clamp fallback.
            for (start, step) in [
                ((4.25f32, 11.75f32), (0.5f32, 0.0f32)),
                ((25.75, 11.75), (-0.5, 0.0)),
                ((13.35, 4.15), (0.0, 0.5)),
                ((13.35, 26.85), (0.0, -0.5)),
                ((5.2, 6.4), (0.35, 0.35)),
                ((25.8, 6.4), (-0.4, 0.3)),
                ((25.8, 25.6), (-0.3, -0.4)),
                ((-1.5, 12.25), (0.5, 0.0)),
            ] {
                let mut q22 = [0i32; 25];
                plane.bilinear_interior_steps_q22(start, step, &mut q22);
                for (k, &got_q) in q22.iter().enumerate() {
                    let x = start.0 + step.0 * k as f32;
                    let y = start.1 + step.1 * k as f32;
                    let got = got_q as f32 / 4_194_304.0;
                    let want = plane.bilinear(x, y);
                    let tol = if matches!(fmt, DirectLumaFormat::Yuyv | DirectLumaFormat::Uyvy) {
                        0.15
                    } else {
                        1.2
                    };
                    assert!(
                        (got - want).abs() <= tol,
                        "{fmt:?} slide mismatch step={step:?} k={k} ({x},{y}): got={got} want={want}"
                    );
                }
            }
        }
    }
}
