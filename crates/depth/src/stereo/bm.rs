//! Block matching on a rectified pair with OpenCV's `StereoBM` semantics
//! (grey images, `CV_16S` output).
//!
//! 1. Both images are pre-filtered: the x-Sobel response clipped to
//!    `[-cap, cap]` and shifted by `cap` (`PREFILTER_XSOBEL`), or the
//!    normalized response (`PREFILTER_NORMALIZED_RESPONSE`: the centre
//!    against its `pre_filter_size` box mean), as OpenCV's
//!    `prefilterXSobel` and `prefilterNorm`.
//! 2. Per pixel and disparity, the sum of absolute differences over a
//!    `block_size` square.
//! 3. A pixel is rejected where its left block's texture (the sum of
//!    `|pre-filtered - cap|`) is below `texture_threshold`, or another
//!    disparity more than one away is within `uniqueness_ratio` percent of
//!    the best.
//! 4. The disparity is refined to 1/16 pixel with OpenCV's interpolation.
//! 5. Pixels whose block leaves either image (OpenCV's
//!    `getValidDisparityROI` with whole-image ROIs) are rejected; then the
//!    speckle filter, and with `disp12_max_diff >= 0` the left-right check
//!    of `validateDisparity`.
//!
//! Disparities of equal cost resolve to the largest, as in OpenCV (which
//! scans them from the largest down). `min_disparity` must not be negative.

use alloc::vec::Vec;
use eidos_frame::BorrowedLuma;

use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

use crate::EidosResult;
use crate::stereo::{DISP_SCALE, DISP_SHIFT, filter_speckles};

/// OpenCV's `StereoBM` pre-filters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BmPreFilter {
    /// `PREFILTER_NORMALIZED_RESPONSE`.
    NormalizedResponse,
    /// `PREFILTER_XSOBEL`.
    #[default]
    XSobel,
}

/// The parameters of `cv::StereoBM`, with OpenCV's defaults.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StereoBmConfig {
    pub pre_filter: BmPreFilter,
    /// Odd, 5 to 255.
    pub pre_filter_size: usize,
    /// 1 to 63.
    pub pre_filter_cap: i32,
    /// Odd, 5 to 255, smaller than both image sides.
    pub block_size: usize,
    /// Not negative.
    pub min_disparity: i32,
    /// A positive multiple of 16.
    pub num_disparities: usize,
    pub texture_threshold: i32,
    pub uniqueness_ratio: i32,
    pub speckle_window_size: usize,
    pub speckle_range: i32,
    /// Negative disables the left-right check.
    pub disp12_max_diff: i32,
}

impl Default for StereoBmConfig {
    fn default() -> Self {
        Self {
            pre_filter: BmPreFilter::XSobel,
            pre_filter_size: 9,
            pre_filter_cap: 31,
            block_size: 21,
            min_disparity: 0,
            num_disparities: 64,
            texture_threshold: 10,
            uniqueness_ratio: 15,
            speckle_window_size: 0,
            speckle_range: 0,
            disp12_max_diff: -1,
        }
    }
}

/// Block matching with OpenCV's semantics (see the module docs). It keeps
/// its scratch between calls.
#[derive(Clone, Debug, Default)]
pub struct StereoBm {
    config: StereoBmConfig,
    left: Vec<u8>,
    right: Vec<u8>,
    reversed: Vec<u8>,
    vsum: Vec<i32>,
    columns: Vec<u16>,
    texture_columns: Vec<u32>,
    running: Vec<u32>,
    cost: Vec<u32>,
    disp2: Vec<i32>,
    disp2_cost: Vec<u32>,
    speckle_labels: Vec<u32>,
    speckle_stack: Vec<u32>,
    speckle_small: Vec<bool>,
}

impl StereoBm {
    pub fn new(config: StereoBmConfig) -> Self {
        Self {
            config,
            ..Self::default()
        }
    }

    pub fn config(&self) -> &StereoBmConfig {
        &self.config
    }

    fn validate(&self, width: usize, height: usize) -> EidosResult<()> {
        let c = &self.config;
        let invalid = |reason| Err(EidosError::InvalidFrameDescriptor { reason });
        if c.num_disparities == 0 || !c.num_disparities.is_multiple_of(16) {
            return invalid("BM num_disparities must be a positive multiple of 16");
        }
        if c.block_size.is_multiple_of(2)
            || !(5..=255).contains(&c.block_size)
            || c.block_size >= width.min(height)
        {
            return invalid("BM block_size must be odd, 5 to 255 and below the image size");
        }
        if c.pre_filter_size.is_multiple_of(2) || !(5..=255).contains(&c.pre_filter_size) {
            return invalid("BM pre_filter_size must be odd, 5 to 255");
        }
        if !(1..=63).contains(&c.pre_filter_cap) {
            return invalid("BM pre_filter_cap must be 1 to 63");
        }
        if c.texture_threshold < 0 || c.uniqueness_ratio < 0 || c.min_disparity < 0 {
            return invalid("BM texture_threshold, uniqueness_ratio and min_disparity >= 0");
        }
        Ok(())
    }

    /// The disparity of `left` against `right` (same size) into `out`
    /// (tight, `width * height`, OpenCV's fixed point).
    pub fn compute(
        &mut self,
        left: BorrowedLuma<'_>,
        right: BorrowedLuma<'_>,
        out: &mut Vec<i16>,
    ) -> EidosResult<()> {
        let (width, height) = (left.width(), left.height());
        if right.width() != width || right.height() != height {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "BM images differ in size",
            });
        }
        self.validate(width, height)?;
        let c = self.config;
        let filtered = ((c.min_disparity - 1) << DISP_SHIFT) as i16;
        out.clear();
        out.resize(width * height, filtered);
        let ndisp = c.num_disparities;
        let half = c.block_size / 2;
        let max_d = c.min_disparity as usize + ndisp - 1;
        // getValidDisparityROI with whole-image ROIs.
        let (x_min, x_max) = (max_d + half, width.saturating_sub(half));
        let (y_min, y_max) = (half, height - half);
        if x_min >= x_max || y_min >= y_max {
            return Ok(());
        }
        let cap = c.pre_filter_cap;
        for (image, buffer) in [(left, &mut self.left), (right, &mut self.right)] {
            match c.pre_filter {
                BmPreFilter::XSobel => prefilter_xsobel(image, cap, buffer),
                BmPreFilter::NormalizedResponse => {
                    prefilter_norm(image, c.pre_filter_size, cap, &mut self.vsum, buffer)
                }
            }
        }
        let (l, r) = (&self.left, &self.right);
        // Column sums over the block's rows: per column x (from x_min - half)
        // and disparity, and the texture of the left column.
        let x0 = x_min - half;
        let cols = x_max + half - x0;
        self.columns.clear();
        self.columns.resize(cols * ndisp, 0);
        self.texture_columns.clear();
        self.texture_columns.resize(cols, 0);
        // The right image with its rows reversed, so the pixels x - d for
        // increasing d are one forward run.
        self.reversed.clear();
        self.reversed
            .extend(r.chunks_exact(width).flat_map(|row| row.iter().rev()));
        let reversed = &self.reversed;
        let min_d = c.min_disparity as usize;
        let add_row = |columns: &mut [u16], texture: &mut [u32], y: usize, sign: bool| {
            let lrow = &l[y * width..(y + 1) * width];
            let rrow = &reversed[y * width..(y + 1) * width];
            for i in 0..cols {
                let x = x0 + i;
                let lv = i32::from(lrow[x]);
                let t = (lv - cap).unsigned_abs();
                let start = width - 1 - x + min_d;
                let right = &rrow[start..start + ndisp];
                let column = &mut columns[i * ndisp..(i + 1) * ndisp];
                if sign {
                    texture[i] += t;
                    for (c, &rv) in column.iter_mut().zip(right) {
                        *c = c.wrapping_add(u16::from(lrow[x].abs_diff(rv)));
                    }
                } else {
                    texture[i] -= t;
                    for (c, &rv) in column.iter_mut().zip(right) {
                        *c = c.wrapping_sub(u16::from(lrow[x].abs_diff(rv)));
                    }
                }
            }
        };
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        let add_row = |columns: &mut [u16], texture: &mut [u32], y: usize, sign: bool| {
            let rows = (
                &l[y * width..(y + 1) * width],
                &reversed[y * width..(y + 1) * width],
            );
            if !super::rvv::column_row(
                columns,
                texture,
                rows.0,
                rows.1,
                (x0, cols, ndisp),
                (width, min_d, cap),
                sign,
            ) {
                add_row(columns, texture, y, sign);
            }
        };
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        let add_row = |columns: &mut [u16], texture: &mut [u32], y: usize, sign: bool| {
            let rows = (
                &l[y * width..(y + 1) * width],
                &reversed[y * width..(y + 1) * width],
            );
            if !super::neon::column_row(
                columns,
                texture,
                rows.0,
                rows.1,
                (x0, cols, ndisp),
                (width, min_d, cap),
                sign,
            ) {
                add_row(columns, texture, y, sign);
            }
        };
        #[cfg(all(feature = "x86", target_arch = "x86_64"))]
        let add_row = |columns: &mut [u16], texture: &mut [u32], y: usize, sign: bool| {
            let rows = (
                &l[y * width..(y + 1) * width],
                &reversed[y * width..(y + 1) * width],
            );
            if !super::x86::column_row(
                columns,
                texture,
                rows.0,
                rows.1,
                (x0, cols, ndisp),
                (width, min_d, cap),
                sign,
            ) {
                add_row(columns, texture, y, sign);
            }
        };
        for y in y_min - half..=y_min + half {
            add_row(&mut self.columns, &mut self.texture_columns, y, true);
        }
        self.cost.clear();
        self.cost.resize(width * height, u32::MAX);
        self.running.clear();
        self.running.resize(ndisp, 0);
        for y in y_min..y_max {
            if y > y_min {
                add_row(&mut self.columns, &mut self.texture_columns, y + half, true);
                add_row(
                    &mut self.columns,
                    &mut self.texture_columns,
                    y - half - 1,
                    false,
                );
            }
            // The block sums slide along the row; ties resolve to the largest
            // disparity `k` (OpenCV scans from largest down).
            let mut texture = 0u32;
            for x in x_min..x_max {
                let start = x - half - x0;
                #[allow(unused_mut)]
                let mut fused_min: Option<(u32, usize)> = None;
                if x == x_min {
                    texture = self.texture_columns[start..start + c.block_size]
                        .iter()
                        .sum();
                    self.running.fill(0);
                    for i in start..start + c.block_size {
                        let col = &self.columns[i * ndisp..(i + 1) * ndisp];
                        for (r, &v) in self.running.iter_mut().zip(col) {
                            *r += u32::from(v);
                        }
                    }
                } else {
                    let (add, sub) = (start + c.block_size - 1, start - 1);
                    texture = texture + self.texture_columns[add] - self.texture_columns[sub];
                    let add = &self.columns[add * ndisp..(add + 1) * ndisp];
                    let sub = &self.columns[sub * ndisp..(sub + 1) * ndisp];
                    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
                    let slid = if (texture as i32) >= c.texture_threshold {
                        fused_min = Some(super::neon::running_slide_and_min(
                            &mut self.running,
                            add,
                            sub,
                        ));
                        true
                    } else {
                        super::neon::running_slide(&mut self.running, add, sub)
                    };
                    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
                    let slid = super::x86::running_slide(&mut self.running, add, sub);
                    #[cfg(not(any(
                        all(feature = "x86", target_arch = "x86_64"),
                        all(feature = "neon", target_arch = "aarch64")
                    )))]
                    let slid = false;
                    if !slid {
                        for ((r, &a), &b) in self.running.iter_mut().zip(add).zip(sub) {
                            *r = *r + u32::from(a) - u32::from(b);
                        }
                    }
                }
                if (texture as i32) < c.texture_threshold {
                    continue;
                }
                let running = &self.running;
                let (min_sad, best_k) = if let Some(found) = fused_min {
                    found
                } else {
                    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
                    {
                        super::neon::bm_argmin_u32(running)
                    }
                    #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
                    {
                        let mut best_k = 0usize;
                        let mut min_sad = u32::MAX;
                        for (k, &v) in running.iter().enumerate() {
                            if v <= min_sad {
                                min_sad = v;
                                best_k = k;
                            }
                        }
                        (min_sad, best_k)
                    }
                };
                if c.uniqueness_ratio > 0 {
                    let thresh = min_sad + (min_sad * c.uniqueness_ratio as u32 / 100);
                    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
                    let failed = super::neon::bm_uniqueness_fails_u32(running, best_k, thresh);
                    #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
                    let failed = {
                        let lo_end = best_k.saturating_sub(1);
                        let hi_start = (best_k + 2).min(ndisp);
                        running[..lo_end].iter().any(|&v| v <= thresh)
                            || running[hi_start..].iter().any(|&v| v <= thresh)
                    };
                    if failed {
                        continue;
                    }
                }
                let p = if best_k > 0 {
                    running[best_k - 1]
                } else {
                    running[1]
                } as i32;
                let n = if best_k + 1 < ndisp {
                    running[best_k + 1]
                } else {
                    running[ndisp - 2]
                } as i32;
                let dd = p + n - 2 * min_sad as i32 + (p - n).abs();
                let v1 = best_k as i32 + c.min_disparity;
                let frac = if dd != 0 { (p - n) * 256 / dd } else { 0 };
                let at = y * width + x;
                out[at] = ((v1 * 256 + frac + 15) >> 4) as i16;
                self.cost[at] = min_sad;
            }
        }
        if c.disp12_max_diff >= 0 {
            self.validate_disparity(out, width, height, filtered);
        }
        if c.speckle_window_size > 0 && c.speckle_range >= 0 {
            filter_speckles(
                out,
                width,
                height,
                filtered,
                c.speckle_window_size,
                c.speckle_range,
                &mut self.speckle_labels,
                &mut self.speckle_stack,
                &mut self.speckle_small,
            );
        }
        Ok(())
    }

    /// OpenCV's `validateDisparity`: the right view's disparity per column
    /// is the left pixel of least cost mapped there; a left disparity that
    /// disagrees with it (both roundings) by more than `disp12_max_diff`
    /// is rejected.
    fn validate_disparity(&mut self, out: &mut [i16], width: usize, height: usize, invalid: i16) {
        let c = self.config;
        let max_d = c.min_disparity + c.num_disparities as i32;
        let min_x1 = max_d.max(0) as usize;
        let max_x1 = width;
        let invalid = i32::from(invalid);
        for y in 0..height {
            self.disp2.clear();
            self.disp2.resize(width, invalid);
            self.disp2_cost.clear();
            self.disp2_cost.resize(width, u32::MAX);
            let row = &mut out[y * width..(y + 1) * width];
            let cost = &self.cost[y * width..(y + 1) * width];
            for x in min_x1..max_x1 {
                let d = i32::from(row[x]);
                if d == invalid {
                    continue;
                }
                let x2 = x as i32 - ((d + DISP_SCALE / 2) >> DISP_SHIFT);
                if (0..width as i32).contains(&x2) && self.disp2_cost[x2 as usize] > cost[x] {
                    self.disp2_cost[x2 as usize] = cost[x];
                    self.disp2[x2 as usize] = d;
                }
            }
            for x in min_x1..max_x1 {
                let d = i32::from(row[x]);
                if d == invalid {
                    continue;
                }
                let d0 = d >> DISP_SHIFT;
                let d1 = (d + DISP_SCALE - 1) >> DISP_SHIFT;
                let bad = |xx: i32| {
                    (0..width as i32).contains(&xx) && {
                        let other = self.disp2[xx as usize];
                        other > invalid && (other - d).abs() > c.disp12_max_diff * DISP_SCALE
                    }
                };
                if bad(x as i32 - d0) && bad(x as i32 - d1) {
                    row[x] = invalid as i16;
                }
            }
        }
    }
}

/// `v` clipped to `[-cap, cap]` and shifted by `cap`.
#[inline]
fn clip(v: i32, cap: i32) -> u8 {
    (v.clamp(-cap, cap) + cap) as u8
}

/// OpenCV's `prefilterXSobel`: rows in pairs (the row above the first is
/// row 1, the row below the last is the one above it), the first and last
/// column `cap`, and the last row of an odd-height image `cap` throughout.
fn prefilter_xsobel(image: BorrowedLuma<'_>, cap: i32, out: &mut Vec<u8>) {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if super::rvv::prefilter_xsobel(image.as_borrowed(), cap, out) {
        return;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if super::neon::prefilter_xsobel(image.as_borrowed(), cap, out) {
        return;
    }
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    if super::x86::prefilter_xsobel(image.as_borrowed(), cap, out) {
        return;
    }
    let (width, height) = (image.width(), image.height());
    out.clear();
    out.resize(width * height, cap as u8);
    let mut y = 0;
    while y + 1 < height {
        let r1 = image.line(y);
        let r0 = if y > 0 {
            image.line(y - 1)
        } else {
            image.line(1)
        };
        let r2 = image.line(y + 1);
        let r3 = if y + 2 < height {
            image.line(y + 2)
        } else {
            r1
        };
        for x in 1..width - 1 {
            let g = |r: &[u8]| i32::from(r[x + 1]) - i32::from(r[x - 1]);
            let (d0, d1, d2, d3) = (g(r0), g(r1), g(r2), g(r3));
            out[y * width + x] = clip(d0 + 2 * d1 + d2, cap);
            out[(y + 1) * width + x] = clip(d1 + 2 * d2 + d3, cap);
        }
        y += 2;
    }
}

/// OpenCV's `prefilterNorm`: the centre (weight 4, plus its 4-neighbours)
/// against the `size` box sum, in fixed point, clipped and shifted by `cap`.
fn prefilter_norm(
    image: BorrowedLuma<'_>,
    size: usize,
    cap: i32,
    vsum: &mut Vec<i32>,
    out: &mut Vec<u8>,
) {
    let (width, height) = (image.width(), image.height());
    out.clear();
    out.resize(width * height, 0);
    let half = size / 2;
    let mut scale_g = (size * size / 8) as i32;
    let scale_s = (1024 + scale_g) / (scale_g * 2);
    scale_g *= scale_s;
    // vsum with `half + 1` mirrored entries on each side.
    let pad = half + 1;
    vsum.clear();
    vsum.resize(width + 2 * pad, 0);
    let row0 = image.line(0);
    for x in 0..width {
        vsum[pad + x] = i32::from(row0[x]) * (half as i32 + 2);
    }
    for yy in 1..half {
        let row = image.line(yy.min(height - 1));
        for x in 0..width {
            vsum[pad + x] += i32::from(row[x]);
        }
    }
    for y in 0..height {
        let top = image.line(y.saturating_sub(half + 1));
        let bottom = image.line((y + half).min(height - 1));
        let prev = image.line(y.saturating_sub(1));
        let curr = image.line(y);
        let next = image.line((y + 1).min(height - 1));
        for x in 0..width {
            vsum[pad + x] = (vsum[pad + x] + i32::from(bottom[x]) - i32::from(top[x])) & 0xFFFF;
        }
        for x in 0..=half {
            vsum[pad - x - 1] = vsum[pad];
            vsum[pad + width + x] = vsum[pad + width - 1];
        }
        let v = |x: isize| vsum[(pad as isize + x) as usize];
        let mut sum = v(0) * (half as i32 + 1);
        for x in 1..=half as isize {
            sum += v(x);
        }
        let c = |x: usize| i32::from(curr[x]);
        let dst = &mut out[y * width..(y + 1) * width];
        let val = ((c(0) * 5 + c(1) + i32::from(prev[0]) + i32::from(next[0])) * scale_g
            - sum * scale_s)
            >> 10;
        dst[0] = clip(val, cap);
        let h = half as isize;
        for x in 1..width - 1 {
            sum += v(x as isize + h) - v(x as isize - h - 1);
            let val = ((c(x) * 4 + c(x - 1) + c(x + 1) + i32::from(prev[x]) + i32::from(next[x]))
                * scale_g
                - sum * scale_s)
                >> 10;
            dst[x] = clip(val, cap);
        }
        let x = width - 1;
        sum += v(x as isize + h) - v(x as isize - h - 1);
        let val = ((c(x) * 5 + c(x - 1) + i32::from(prev[x]) + i32::from(next[x])) * scale_g
            - sum * scale_s)
            >> 10;
        dst[x] = clip(val, cap);
    }
}
