//! The corner refiner's samplers on a plane read through a linear-light
//! table ([`StridedLuma::with_linear`]): each tap is the table's value of
//! its code, so the bilinear interpolation, and every difference the
//! refiner takes of it, is in light. The walks step the same 16.16
//! positions as the code walks of the same name; their values are light in
//! luma units (white 255), so the Q22 outputs keep the code walks' range.
//!
//! These are the scalar walks; the NEON lanes of the code walks have table
//! forms (`neon::*_light`) that give these values bit for bit, and these
//! take the walks those decline. On x86 the scalar float walk costs what
//! the AVX2 code lane does, and an AVX2 gather of the light was slower than
//! both, so x86 runs these. A float walk reads each tap's light as an `f32`
//! from the table where the code walk converts the code: a load for a
//! conversion. An integer walk interpolates light times 128 along x, drops
//! the 7 fractional bits and interpolates along y as the code walk does, all
//! in `i32`; with the identity table that is the code walk exactly.

use super::{INV_LINEAR_ONE_UNIT, LINEAR_FRAC_BITS, LinearTable, StridedLuma};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::DirectLumaFormat;

/// Q22 scale of a luma value.
const Q22: f32 = 4_194_304.0;

impl StridedLuma<'_> {
    /// The table's light of the code at whole pixel `(ix, iy)` of a plane
    /// other than Bayer8, in table units.
    #[inline(always)]
    fn light_at(&self, table: &LinearTable, ix: usize, iy: usize) -> i32 {
        let row = iy * self.stride;
        let code = match self.format {
            DirectLumaFormat::Plane1Bpp | DirectLumaFormat::Bayer8 => self.data[row + ix],
            _ => self.sample_packed2_at(row, ix),
        };
        table.light(code)
    }

    /// The light of a 1-byte plane's 2x2 tap block at whole pixel `(x0, y0)`:
    /// top-left, top-right, bottom-left, bottom-right. One bounds check for
    /// the block; the table index is a byte, so its reads need none.
    #[inline(always)]
    fn light_block(&self, table: &LinearTable, x0: usize, y0: usize) -> [i32; 4] {
        let stride = self.stride;
        let base = y0 * stride + x0;
        let rows = &self.data[base..base + stride + 2];
        [
            table.light(rows[0]),
            table.light(rows[1]),
            table.light(rows[stride]),
            table.light(rows[stride + 1]),
        ]
    }

    /// [`Self::light_block`] as luma values.
    #[inline(always)]
    fn level_block(&self, table: &LinearTable, x0: usize, y0: usize) -> [f32; 4] {
        let stride = self.stride;
        let base = y0 * stride + x0;
        let rows = &self.data[base..base + stride + 2];
        [
            table.level(rows[0]),
            table.level(rows[1]),
            table.level(rows[stride]),
            table.level(rows[stride + 1]),
        ]
    }

    /// [`StridedLuma::bilinear`] in light.
    #[inline(always)]
    pub(super) fn linear_bilinear(&self, x: f32, y: f32, table: &LinearTable) -> f32 {
        if self.format == DirectLumaFormat::Bayer8 {
            return self.linear_bayer_bilinear(x, y, table);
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
        eidos_core::dataflow::add(eidos_core::dataflow::SAMPLES, 1);
        let [p00, p10, p01, p11] =
            if self.format == DirectLumaFormat::Plane1Bpp && x1 > x0 && y1 > y0 {
                self.level_block(table, x0, y0)
            } else {
                let tap = |ix: usize, iy: usize| {
                    self.light_at(table, ix, iy) as f32 * INV_LINEAR_ONE_UNIT
                };
                [tap(x0, y0), tap(x1, y0), tap(x0, y1), tap(x1, y1)]
            };
        let top = (p10 - p00) * fx + p00;
        let bottom = (p11 - p01) * fx + p01;
        (bottom - top) * fy + top
    }

    /// The Bayer8 bilinear luma of [`StridedLuma::bilinear`] in light: each
    /// 2x2 block mean is the mean of its four taps' light.
    #[inline]
    fn linear_bayer_bilinear(&self, x: f32, y: f32, table: &LinearTable) -> f32 {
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
        let (data, s) = (self.data, self.stride);
        let light = |at: usize| u32::from(table.lights()[usize::from(data[at])]);
        let h_pair = |row_y: usize| -> (u32, u32) {
            let r = row_y * s;
            let (a, b, c) = (light(r + ix), light(r + x1), light(r + x2));
            (a + b, b + c)
        };
        let (h00, h01) = h_pair(iy);
        let (h10, h11) = h_pair(y1);
        let (h20, h21) = h_pair(y2);
        // Four taps of at most 32_640 each: sums under 2^17, exact in f32.
        let quarter = 0.25 * INV_LINEAR_ONE_UNIT;
        let b00 = (h00 + h10) as f32 * quarter;
        let b10 = (h01 + h11) as f32 * quarter;
        let b01 = (h10 + h20) as f32 * quarter;
        let b11 = (h11 + h21) as f32 * quarter;
        let top = (b10 - b00) * fx + b00;
        let bottom = (b11 - b01) * fx + b01;
        (bottom - top) * fy + top
    }

    /// [`StridedLuma::bilinear_interior_steps`] in light.
    pub(super) fn linear_steps(
        &self,
        start: (f32, f32),
        step: (f32, f32),
        out: &mut [f32],
        table: &LinearTable,
    ) {
        if self.format != DirectLumaFormat::Plane1Bpp {
            for (j, value) in out.iter_mut().enumerate() {
                let s = j as f32;
                *value = self.linear_bilinear(step.0 * s + start.0, step.1 * s + start.1, table);
            }
            return;
        }
        // 32-bit targets: the code walk's 16.16 `i32` positions and 11-bit
        // weights, as `bilinear_steps_scalar_i32` steps them.
        #[cfg(target_pointer_width = "32")]
        {
            const ONE: f32 = 65536.0;
            const INV_SHIFT22: f32 = 1.0 / 4_194_304.0;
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
                let (mut x, mut y) = (to_i32(start.0), to_i32(start.1));
                let (dx, dy) = (to_i32(step.0), to_i32(step.1));
                for value in out {
                    let (x0, y0) = ((x >> 16) as usize, (y >> 16) as usize);
                    let fx = (x >> 5) & 0x7ff;
                    let fy = (y >> 5) & 0x7ff;
                    eidos_core::dataflow::add(eidos_core::dataflow::SAMPLES, 1);
                    let [p00, p10, p01, p11] = self.light_block(table, x0, y0);
                    let val = blend_q22([p00, p10, p01, p11], fx, fy);
                    *value = (val as f32) * INV_SHIFT22;
                    x = x.wrapping_add(dx);
                    y = y.wrapping_add(dy);
                }
            } else {
                for (j, value) in out.iter_mut().enumerate() {
                    let s = j as f32;
                    *value =
                        self.linear_bilinear(step.0 * s + start.0, step.1 * s + start.1, table);
                }
            }
            #[allow(clippy::needless_return)]
            return;
        }
        #[cfg(not(target_pointer_width = "32"))]
        self.linear_steps_64(start, step, out, table);
    }

    /// [`Self::linear_steps`]' walk of a 1-byte plane on 64-bit targets: the
    /// code walk's rounded 16.16 `i64` positions.
    #[cfg(not(target_pointer_width = "32"))]
    fn linear_steps_64(
        &self,
        start: (f32, f32),
        step: (f32, f32),
        out: &mut [f32],
        table: &LinearTable,
    ) {
        const ONE: f32 = 65536.0;
        const INV_ONE: f32 = 1.0 / 65536.0;
        let mut x = (start.0 * ONE).round() as i64;
        let mut y = (start.1 * ONE).round() as i64;
        let dx = (step.0 * ONE).round() as i64;
        let dy = (step.1 * ONE).round() as i64;
        for value in out {
            let (x0, y0) = ((x >> 16) as usize, (y >> 16) as usize);
            let fx = (x & 0xffff) as f32 * INV_ONE;
            let fy = (y & 0xffff) as f32 * INV_ONE;
            eidos_core::dataflow::add(eidos_core::dataflow::SAMPLES, 1);
            let [p00, p10, p01, p11] = self.level_block(table, x0, y0);
            let top = (p10 - p00) * fx + p00;
            let bottom = (p11 - p01) * fx + p01;
            *value = (bottom - top) * fy + top;
            x += dx;
            y += dy;
        }
    }

    /// [`StridedLuma::bilinear_interior_steps_q22`] in light: `out[j]` is the
    /// light times 2^22, at most `255 << 22`.
    pub(super) fn linear_steps_q22(
        &self,
        start: (f32, f32),
        step: (f32, f32),
        out: &mut [i32],
        table: &LinearTable,
    ) {
        if self.format != DirectLumaFormat::Plane1Bpp {
            for (j, value) in out.iter_mut().enumerate() {
                let s = j as f32;
                let v = self.linear_bilinear(step.0 * s + start.0, step.1 * s + start.1, table);
                *value = (v * Q22) as i32;
            }
            return;
        }
        const SCALE: f32 = 65_536.0;
        let mut x = (start.0 * SCALE) as i32;
        let mut y = (start.1 * SCALE) as i32;
        let dx = (step.0 * SCALE) as i32;
        let dy = (step.1 * SCALE) as i32;
        let last = out.len().saturating_sub(1) as i32;
        let (end_x, end_y) = (
            x.wrapping_add(dx.wrapping_mul(last)),
            y.wrapping_add(dy.wrapping_mul(last)),
        );
        let (max_x0, max_y0) = (
            self.width.saturating_sub(2) as i32,
            self.height.saturating_sub(2) as i32,
        );
        let ends = [(x >> 16, y >> 16), (end_x >> 16, end_y >> 16)];
        if ends
            .iter()
            .all(|&(ex, ey)| (0..=max_x0).contains(&ex) && (0..=max_y0).contains(&ey))
        {
            interior_light_walk_q22(
                self.data,
                self.stride,
                table.lights(),
                (x, y),
                (dx, dy),
                out,
            );
            return;
        }
        // Profiles at half-pixel steps share a tap block with the sample
        // before them about half the time.
        let (mut prev_x0, mut prev_y0) = (usize::MAX, usize::MAX);
        let mut taps = [0i32; 4];
        for value in out {
            let (x0, y0) = ((x >> 16) as usize, (y >> 16) as usize);
            let fx = (x >> 5) & 0x7ff;
            let fy = (y >> 5) & 0x7ff;
            if x0 != prev_x0 || y0 != prev_y0 {
                taps = self.light_block(table, x0, y0);
                (prev_x0, prev_y0) = (x0, y0);
            }
            *value = blend_q22(taps, fx, fy);
            x = x.wrapping_add(dx);
            y = y.wrapping_add(dy);
        }
    }

    /// [`StridedLuma::fast_1d_interior_steps_q22`] in light: the cross-axis
    /// coordinate rounds to a whole pixel and the light is interpolated
    /// along the dominant axis only.
    pub(super) fn linear_fast_1d_q22(
        &self,
        start: (f32, f32),
        step: (f32, f32),
        out: &mut [i32],
        table: &LinearTable,
    ) {
        const SCALE: f32 = 65_536.0;
        if self.format == DirectLumaFormat::Bayer8
            || self.width < 2
            || self.height < 2
            || out.len() > 256
            || !(start.0 >= 0.0
                && start.1 >= 0.0
                && start.0 < 28_000.0
                && start.1 < 28_000.0
                && step.0.abs() <= 16.0
                && step.1.abs() <= 16.0)
        {
            return self.linear_steps_q22(start, step, out, table);
        }
        let mut x = (start.0 * SCALE) as i32;
        let mut y = (start.1 * SCALE) as i32;
        let dx = (step.0 * SCALE) as i32;
        let dy = (step.1 * SCALE) as i32;
        let last = (out.len() - 1) as i32;
        let end_x = x.wrapping_add(dx.wrapping_mul(last));
        let end_y = y.wrapping_add(dy.wrapping_mul(last));
        let (max_x, max_y) = ((self.width - 2) as i32, (self.height - 2) as i32);
        if (x >> 16).min(end_x >> 16) < 0
            || (y >> 16).min(end_y >> 16) < 0
            || (x >> 16).max(end_x >> 16) > max_x
            || (y >> 16).max(end_y >> 16) > max_y
        {
            return self.linear_steps_q22(start, step, out, table);
        }
        // Overflow: `p0 << 16` and `f (p1 - p0)` are each under 2^31 in
        // magnitude (light is at most 32_640 < 2^15, `f` under 2^16), and
        // their sum, `p0 (2^16 - f) + p1 f`, is in `0..=32_640 << 16`, under
        // 2^31: no step leaves `i32`. `>> 1` leaves light times 2^22
        // (`16 + LINEAR_FRAC_BITS - 22`).
        const SHIFT: u32 = 16 + LINEAR_FRAC_BITS - 22;
        let horiz = step.0.abs() >= step.1.abs();
        for dst in out {
            let (p0, p1, f) = if horiz {
                let (ix, iy) = ((x >> 16) as usize, ((y + 0x8000) >> 16) as usize);
                let (p0, p1) = (
                    self.light_at(table, ix, iy),
                    self.light_at(table, ix + 1, iy),
                );
                (p0, p1, x & 0xffff)
            } else {
                let (ix, iy) = (((x + 0x8000) >> 16) as usize, (y >> 16) as usize);
                let (p0, p1) = (
                    self.light_at(table, ix, iy),
                    self.light_at(table, ix, iy + 1),
                );
                (p0, p1, y & 0xffff)
            };
            *dst = ((p0 << 16) + f * (p1 - p0)) >> SHIFT;
            x = x.wrapping_add(dx);
            y = y.wrapping_add(dy);
        }
    }
}

/// [`StridedLuma::linear_steps_q22`]'s walk of a segment whose every 2x2
/// tap block is inside the plane: each sample looks up its four taps. No
/// block cache: on x86 the per-sample test cost more than the lookups it
/// saved (the code walk's cache skips only byte loads).
fn interior_light_walk_q22(
    data: &[u8],
    stride: usize,
    lights: &[u16; 256],
    (mut x, mut y): (i32, i32),
    (dx, dy): (i32, i32),
    out: &mut [i32],
) {
    for value in out {
        let (x0, y0) = ((x >> 16) as usize, (y >> 16) as usize);
        let fx = (x >> 5) & 0x7ff;
        let fy = (y >> 5) & 0x7ff;
        let base = y0 * stride + x0;
        #[allow(unsafe_code)]
        // SAFETY: as the code walk's (`bilinear_interior_steps_q22`): both
        // ends of the segment are inside `[0, width - 2] x [0, height - 2]`
        // (the caller checks), so by convexity is every sample's, and
        // `y0 * stride + x0 + stride + 1 < (height - 1) * stride + width <=
        // data.len()`.
        let codes = unsafe {
            [
                *data.get_unchecked(base),
                *data.get_unchecked(base + 1),
                *data.get_unchecked(base + stride),
                *data.get_unchecked(base + stride + 1),
            ]
        };
        *value = blend_q22(
            codes.map(|code| i32::from(lights[usize::from(code)])),
            fx,
            fy,
        );
        x = x.wrapping_add(dx);
        y = y.wrapping_add(dy);
    }
}

/// One sample of the integer walks from its taps' light times 128 (`p00`,
/// `p10`, `p01`, `p11`) and 11-bit weights: the light times 2^22.
///
/// Overflow: taps are at most 32_640 (< 2^15) and the weights at most 2047,
/// so `top` and `bot`, convex sums of `tap << 11`, are in `0..2^26`. `>> 7`
/// drops their fractional bits: the code walk's `top` and `bot` range
/// (`0..=255 << 11`), and with the identity table (`code << 7`) exactly its
/// values. The second stage is the code walk's: at most `255 << 22`.
#[inline(always)]
pub(crate) fn blend_q22([p00, p10, p01, p11]: [i32; 4], fx: i32, fy: i32) -> i32 {
    let top = ((p00 << 11) + (p10 - p00) * fx) >> LINEAR_FRAC_BITS;
    let bot = ((p01 << 11) + (p11 - p01) * fx) >> LINEAR_FRAC_BITS;
    (top << 11) + (bot - top) * fy
}

#[cfg(test)]
mod tests {
    use super::super::StridedLuma;
    use super::*;

    /// With the identity table (each code's light is the code), every table
    /// walk gives the code walk's values bit for bit, whichever backend the
    /// build runs the code walks on: random planes, strides, positions and
    /// directions, the code walks' own interior contracts.
    #[test]
    fn identity_table_walks_are_the_code_walks() {
        let identity = LinearTable::new(core::array::from_fn(|c| (c as u16) << LINEAR_FRAC_BITS));
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = |bound: u64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state % bound.max(1)
        };
        for case in 0..2000 {
            let width = 24 + next(60) as usize;
            let height = 24 + next(60) as usize;
            let stride = width + next(7) as usize;
            let data: Vec<u8> = (0..stride * height).map(|_| next(256) as u8).collect();
            let codes = StridedLuma::new(&data, stride, width, height).expect("plane");
            let light = codes.with_linear(Some(&identity));
            let n = 3 + next(40) as usize;
            let angle = next(3600) as f32 * 0.1f32.to_radians();
            let step_len = if case % 2 == 0 { 0.5 } else { 1.0 };
            let step = (angle.cos() * step_len, angle.sin() * step_len);
            let reach = step_len * n as f32;
            let start = (
                reach
                    + 1.0
                    + next(1000) as f32 / 1000.0 * (width as f32 - 2.0 * reach - 3.0).max(0.0),
                reach
                    + 1.0
                    + next(1000) as f32 / 1000.0 * (height as f32 - 2.0 * reach - 3.0).max(0.0),
            );
            let end = (
                start.0 + step.0 * (n - 1) as f32,
                start.1 + step.1 * (n - 1) as f32,
            );
            if !codes.segment_is_interior(start, end) {
                continue;
            }
            let (mut a, mut b) = (vec![0.0f32; n], vec![0.0f32; n]);
            codes.bilinear_interior_steps(start, step, &mut a);
            light.bilinear_interior_steps(start, step, &mut b);
            assert_eq!(a, b, "steps, case {case}");
            let (mut a, mut b) = (vec![0i32; n], vec![0i32; n]);
            codes.bilinear_interior_steps_q22(start, step, &mut a);
            light.bilinear_interior_steps_q22(start, step, &mut b);
            assert_eq!(a, b, "q22, case {case}");
            codes.fast_1d_interior_steps_q22(start, step, &mut a);
            light.fast_1d_interior_steps_q22(start, step, &mut b);
            assert_eq!(a, b, "fast 1d, case {case}");
            for _ in 0..4 {
                let x = next(width as u64 * 64) as f32 / 64.0 - 2.0;
                let y = next(height as u64 * 64) as f32 / 64.0 - 2.0;
                assert_eq!(
                    codes.bilinear(x, y).to_bits(),
                    light.bilinear(x, y).to_bits()
                );
            }
        }
    }

    /// The sRGB table, light times 128.
    fn srgb_table() -> LinearTable {
        LinearTable::new(core::array::from_fn(|c| {
            let v = c as f64 / 255.0;
            let l = if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            };
            (l * f64::from(255u32 << LINEAR_FRAC_BITS)).round() as u16
        }))
    }

    /// The walks a build runs on a plane with a table (the NEON or x86
    /// lanes where the build has them) give the scalar light walks' values
    /// bit for bit: random planes, strides, positions, directions and
    /// lengths (the lanes' groups and tails), through the sRGB table and
    /// random rising tables up to white.
    #[test]
    fn table_walks_are_the_scalar_light_walks() {
        let mut state = 0x6a09_e667_f3bc_c908u64;
        let mut next = |bound: u64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state % bound.max(1)
        };
        let mut tables = vec![srgb_table()];
        for _ in 0..7 {
            let mut light = [0u16; 256];
            let mut level = 0u32;
            for v in &mut light {
                level = (level + next(256) as u32).min(255 << LINEAR_FRAC_BITS);
                *v = level as u16;
            }
            light[255] = 255 << LINEAR_FRAC_BITS;
            tables.push(LinearTable::new(light));
        }
        for case in 0..3000 {
            let width = 24 + next(60) as usize;
            let height = 24 + next(60) as usize;
            let stride = width + next(7) as usize;
            let data: Vec<u8> = (0..stride * height).map(|_| next(256) as u8).collect();
            let table = &tables[case % tables.len()];
            let plane = StridedLuma::new(&data, stride, width, height)
                .expect("plane")
                .with_linear(Some(table));
            let n = 3 + next(40) as usize;
            let angle = next(3600) as f32 * 0.1f32.to_radians();
            let step_len = [0.5, 1.0, 0.37][case % 3];
            let step = (angle.cos() * step_len, angle.sin() * step_len);
            let reach = step_len * n as f32;
            let start = (
                reach
                    + 1.0
                    + next(1000) as f32 / 1000.0 * (width as f32 - 2.0 * reach - 3.0).max(0.0),
                reach
                    + 1.0
                    + next(1000) as f32 / 1000.0 * (height as f32 - 2.0 * reach - 3.0).max(0.0),
            );
            let end = (
                start.0 + step.0 * (n - 1) as f32,
                start.1 + step.1 * (n - 1) as f32,
            );
            if !plane.segment_is_interior(start, end) {
                continue;
            }
            let (mut want, mut got) = (vec![0.0f32; n], vec![0.0f32; n]);
            plane.linear_steps(start, step, &mut want, table);
            plane.bilinear_interior_steps(start, step, &mut got);
            let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
            assert_eq!(bits(&want), bits(&got), "steps, case {case}");
            let (mut want, mut got) = (vec![0i32; n], vec![0i32; n]);
            plane.linear_steps_q22(start, step, &mut want, table);
            plane.bilinear_interior_steps_q22(start, step, &mut got);
            assert_eq!(want, got, "q22, case {case}");
        }
    }

    /// The Q22 walks' range holds at white: a plane of 255 reads 255 << 22
    /// through the sRGB table, with no overflow.
    #[test]
    fn white_reads_white_in_q22() {
        let table = srgb_table();
        let data = vec![255u8; 32 * 32];
        let plane = StridedLuma::new(&data, 32, 32, 32)
            .expect("plane")
            .with_linear(Some(&table));
        let mut q = [0i32; 16];
        plane.bilinear_interior_steps_q22((3.3, 4.7), (0.5, 0.25), &mut q);
        assert!(q.iter().all(|&v| v == 255 << 22), "{q:?}");
        plane.fast_1d_interior_steps_q22((3.3, 4.7), (1.0, 0.1), &mut q);
        assert!(q.iter().all(|&v| v == 255 << 22), "{q:?}");
        assert_eq!(plane.code_level(255), 255.0);
        assert_eq!(plane.code_level(0), 0.0);
    }
}
