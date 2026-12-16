//! Semi-global block matching on a rectified pair with OpenCV's
//! `StereoSGBM` semantics (`MODE_SGBM` and `MODE_HH`, grey images).
//!
//! As `computeDisparitySGBM` in OpenCV 4:
//!
//! 1. Per row, the sampling-insensitive BT dissimilarity
//!    (`calcPixelCostBT`) of every pixel and disparity on two channels: the
//!    x-Sobel response (`2 (I[x+1] - I[x-1])` plus the same of the rows
//!    above and below) clipped to `[-ftzero, ftzero]` and shifted by
//!    `ftzero`, and the raw image with its dissimilarity divided by 4.
//!    `ftzero = max(pre_filter_cap, 15) | 1`.
//! 2. The costs summed over a `block_size` square, rows and columns
//!    replicated at the border of the matched column range.
//! 3. Semi-global aggregation ([`crate::sgm`]): 5 directions in one pass
//!    (`Sgbm`: the four from the left and above, then right to left along
//!    the row) or 8 in two (`Hh`).
//! 4. Per pixel the disparity of least cost; rejected when another
//!    disparity more than one away is within `uniqueness_ratio` percent
//!    (of the paper's sums, with `P2` per path added back to the offset
//!    form); refined by a parabola to 1/16 pixel.
//! 5. The left-right check: the right image's best disparity per column
//!    (from the same costs) must agree within `disp12_max_diff` (OpenCV
//!    uses 1 when it is not positive).
//! 6. A 3x3 median of the disparities, then the speckle filter.
//!
//! The output is OpenCV's `CV_16S` disparity: 16 times the disparity, and
//! `(min_disparity - 1) * 16` where there is none.

use alloc::vec::Vec;
use eidos_frame::BorrowedLuma;

use eidos_core::EidosError;
#[allow(unused_imports)]
use eidos_core::prelude::*;

use crate::EidosResult;
use crate::sgm::{Directions, MAX_COST, PathRows};
use crate::stereo::{DISP_SCALE, filter_speckles, median3};

/// OpenCV's `StereoSGBM` modes that this matcher runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SgbmMode {
    /// `MODE_SGBM`: 5 directions, one pass, memory per row.
    #[default]
    Sgbm,
    /// `MODE_HH`: 8 directions, two passes over a whole-image cost volume.
    Hh,
}

/// The parameters of `cv::StereoSGBM::create`, with its defaults.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StereoSgbmConfig {
    pub min_disparity: i32,
    /// A positive multiple of 16.
    pub num_disparities: usize,
    /// Odd, 1 to 11 (OpenCV's `blockSize`; 0 means 5).
    pub block_size: usize,
    /// Penalty of a disparity step of one; 0 means 2.
    pub p1: i32,
    /// Penalty of a larger step; 0 means 5, and it is raised to `p1 + 1`.
    pub p2: i32,
    /// Largest left-right disagreement; not positive means 1.
    pub disp12_max_diff: i32,
    pub pre_filter_cap: i32,
    /// Percent; negative means 10.
    pub uniqueness_ratio: i32,
    /// Largest speckle (pixels) the speckle filter removes; 0 disables it.
    pub speckle_window_size: usize,
    /// Largest disparity change within a speckle (whole pixels).
    pub speckle_range: i32,
    pub mode: SgbmMode,
}

impl Default for StereoSgbmConfig {
    fn default() -> Self {
        Self {
            min_disparity: 0,
            num_disparities: 16,
            block_size: 3,
            p1: 0,
            p2: 0,
            disp12_max_diff: 0,
            pre_filter_cap: 0,
            uniqueness_ratio: 0,
            speckle_window_size: 0,
            speckle_range: 0,
            mode: SgbmMode::Sgbm,
        }
    }
}

/// Semi-global block matching with OpenCV's semantics (see the module
/// docs). It keeps its scratch between calls.
#[derive(Clone, Debug, Default)]
pub struct StereoSgbm {
    config: StereoSgbmConfig,
    pixel_cost: Vec<u16>,
    prefiltered: [Vec<u8>; 4],
    bounds: [Vec<u8>; 2],
    bounds_left: [Vec<u8>; 2],
    hsum: Vec<u16>,
    costs: Vec<u16>,
    sums: Vec<i16>,
    rows: PathRows,
    disp2: Vec<i16>,
    disp2_cost: Vec<i16>,
    median: Vec<i16>,
    speckle_labels: Vec<u32>,
    speckle_stack: Vec<u32>,
    speckle_small: Vec<bool>,
}

/// The parameters with OpenCV's substitutions applied.
#[derive(Clone, Copy, Debug)]
struct Resolved {
    min_d: i32,
    labels: usize,
    half_block: usize,
    p1: i32,
    p2: i32,
    disp12_max_diff: i32,
    ftzero: i32,
    uniqueness: i32,
    /// `paths * P2`: the offset-form sums plus this are the paper's sums.
    offset: i32,
}

impl StereoSgbm {
    pub fn new(config: StereoSgbmConfig) -> Self {
        Self {
            config,
            ..Self::default()
        }
    }

    pub fn config(&self) -> &StereoSgbmConfig {
        &self.config
    }

    fn resolve(&self) -> EidosResult<Resolved> {
        let c = self.config;
        let invalid = |reason| Err(EidosError::InvalidFrameDescriptor { reason });
        if c.num_disparities == 0
            || !c.num_disparities.is_multiple_of(16)
            || c.num_disparities > 4096
        {
            return invalid("SGBM num_disparities must be a positive multiple of 16");
        }
        let block = if c.block_size > 0 { c.block_size } else { 5 };
        if block % 2 == 0 || block > 11 {
            return invalid("SGBM block_size must be odd and at most 11");
        }
        let p1 = if c.p1 > 0 { c.p1 } else { 2 };
        let p2 = (if c.p2 > 0 { c.p2 } else { 5 }).max(p1 + 1);
        Ok(Resolved {
            min_d: c.min_disparity,
            labels: c.num_disparities,
            half_block: block / 2,
            p1,
            p2,
            disp12_max_diff: if c.disp12_max_diff > 0 {
                c.disp12_max_diff
            } else {
                1
            },
            ftzero: c.pre_filter_cap.max(15) | 1,
            uniqueness: if c.uniqueness_ratio >= 0 {
                c.uniqueness_ratio
            } else {
                10
            },
            offset: match c.mode {
                SgbmMode::Sgbm => 5,
                SgbmMode::Hh => 8,
            } * p2,
        })
    }

    /// The disparity of `left` against `right` (same size) into `out`
    /// (tight, `width * height`, OpenCV's fixed point).
    pub fn compute(
        &mut self,
        left: BorrowedLuma<'_>,
        right: BorrowedLuma<'_>,
        out: &mut Vec<i16>,
    ) -> EidosResult<()> {
        let r = self.resolve()?;
        let (width, height) = (left.width(), left.height());
        if right.width() != width || right.height() != height {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "SGBM images differ in size",
            });
        }
        let invalid = ((r.min_d - 1) * DISP_SCALE) as i16;
        out.clear();
        out.resize(width * height, invalid);
        let max_d = r.min_d + r.labels as i32;
        let min_x1 = max_d.max(0);
        let max_x1 = width as i32 + r.min_d.min(0);
        if min_x1 >= max_x1 {
            return Ok(());
        }
        let (min_x1, width1) = (min_x1 as usize, (max_x1 - min_x1) as usize);
        let labels = r.labels;
        let row_len = width1 * labels;
        let hh = self.config.mode == SgbmMode::Hh;

        let ring = 2 * r.half_block + 2;
        let hsum_len = ring * row_len;
        if self.hsum.len() != hsum_len {
            self.hsum.resize(hsum_len, 0);
        }
        let vol_len = row_len * if hh { height } else { 1 };
        if self.costs.len() != vol_len {
            self.costs.resize(vol_len, 0);
        }
        if self.sums.len() != vol_len {
            self.sums.resize(vol_len, 0);
        }

        let block_side = 2 * r.half_block + 1;
        let max_cost = (block_side * block_side) as i32 * (2 * r.ftzero + 63);

        // Pass 1: costs, and the forward directions.
        self.rows.begin(width1, labels);
        for y in 0..height {
            self.block_costs(
                left.as_borrowed(),
                right.as_borrowed(),
                y,
                &r,
                min_x1,
                width1,
                hh,
            );
            let range = if hh {
                y * row_len..(y + 1) * row_len
            } else {
                0..row_len
            };
            let costs = &self.costs[range.clone()];
            let sums = &mut self.sums[range];
            self.rows.row_u16(
                costs,
                sums,
                true,
                Directions::ALL,
                r.p1,
                r.p2,
                max_cost,
                true,
            );
            if !hh {
                // Right to left along the row: the fifth direction.
                self.rows.row_u16(
                    costs,
                    sums,
                    false,
                    Directions::ROW,
                    r.p1,
                    r.p2,
                    max_cost,
                    false,
                );
                let sums = &self.sums[..row_len];
                decide_row(
                    sums,
                    &r,
                    min_x1,
                    width,
                    &mut out[y * width..(y + 1) * width],
                    &mut self.disp2,
                    &mut self.disp2_cost,
                );
            }
            self.rows.next_row();
        }
        if hh {
            // Pass 2: the backward directions, and the decisions.
            self.rows.begin(width1, labels);
            for y in (0..height).rev() {
                let range = y * row_len..(y + 1) * row_len;
                self.rows.row_u16(
                    &self.costs[range.clone()],
                    &mut self.sums[range.clone()],
                    false,
                    Directions::ALL,
                    r.p1,
                    r.p2,
                    max_cost,
                    false,
                );
                decide_row(
                    &self.sums[range],
                    &r,
                    min_x1,
                    width,
                    &mut out[y * width..(y + 1) * width],
                    &mut self.disp2,
                    &mut self.disp2_cost,
                );
                self.rows.next_row();
            }
        }
        median3(out, width, height, &mut self.median);
        if self.config.speckle_window_size > 0 {
            filter_speckles(
                out,
                width,
                height,
                invalid,
                self.config.speckle_window_size,
                DISP_SCALE * self.config.speckle_range,
                &mut self.speckle_labels,
                &mut self.speckle_stack,
                &mut self.speckle_small,
            );
        }
        Ok(())
    }

    /// The block-summed costs of row `y` into the cost row (row `y` of the
    /// volume under `hh`): the running sums of OpenCV's `hsumBuf`.
    fn block_costs(
        &mut self,
        left: BorrowedLuma<'_>,
        right: BorrowedLuma<'_>,
        y: usize,
        r: &Resolved,
        min_x1: usize,
        width1: usize,
        hh: bool,
    ) {
        let height = left.height();
        let labels = r.labels;
        let row_len = width1 * labels;
        let sh2 = r.half_block;
        let ring = 2 * sh2 + 2;
        let c_at = if hh { y * row_len } else { 0 };
        let rows: core::ops::RangeInclusive<usize> =
            if y == 0 { 0..=sh2 } else { y + sh2..=y + sh2 };
        if y == 0 {
            self.costs[c_at..c_at + row_len].fill(0);
        }
        for k in rows {
            if k < height {
                self.row_pixel_costs(
                    left.as_borrowed(),
                    right.as_borrowed(),
                    k,
                    r,
                    min_x1,
                    width1,
                );
                let at = (k % ring) * row_len;
                let hsum = &mut self.hsum[at..at + row_len];
                horizontal_sums(&self.pixel_cost, hsum, width1, labels, r.half_block);
            }
            let add_at = (k.min(height - 1) % ring) * row_len;
            #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
            if super::rvv::available() {
                let add = &self.hsum[add_at..add_at + row_len];
                if y == 0 {
                    let scale = if k == 0 { sh2 as u16 + 1 } else { 1 };
                    super::rvv::axpy_u16(&mut self.costs[c_at..c_at + row_len], add, scale);
                } else {
                    let sub_at = (y.saturating_sub(sh2 + 1) % ring) * row_len;
                    let prev_at = if hh { c_at - row_len } else { 0 };
                    let sub = &self.hsum[sub_at..sub_at + row_len];
                    super::rvv::add_sub_u16_at(&mut self.costs, c_at, prev_at, add, sub, row_len);
                }
                continue;
            }
            #[cfg(all(feature = "neon", target_arch = "aarch64"))]
            if super::neon::available() {
                let add = &self.hsum[add_at..add_at + row_len];
                if y == 0 {
                    let scale = if k == 0 { sh2 as u16 + 1 } else { 1 };
                    super::neon::axpy_u16(&mut self.costs[c_at..c_at + row_len], add, scale);
                } else {
                    let sub_at = (y.saturating_sub(sh2 + 1) % ring) * row_len;
                    let prev_at = if hh { c_at - row_len } else { 0 };
                    let sub = &self.hsum[sub_at..sub_at + row_len];
                    super::neon::add_sub_u16_at(&mut self.costs, c_at, prev_at, add, sub, row_len);
                }
                continue;
            }
            #[cfg(all(feature = "x86", target_arch = "x86_64"))]
            if super::x86::available() {
                let add = &self.hsum[add_at..add_at + row_len];
                if y == 0 {
                    let scale = if k == 0 { sh2 as u16 + 1 } else { 1 };
                    super::x86::axpy_u16(&mut self.costs[c_at..c_at + row_len], add, scale);
                } else {
                    let sub_at = (y.saturating_sub(sh2 + 1) % ring) * row_len;
                    let prev_at = if hh { c_at - row_len } else { 0 };
                    let sub = &self.hsum[sub_at..sub_at + row_len];
                    super::x86::add_sub_u16_at(&mut self.costs, c_at, prev_at, add, sub, row_len);
                }
                continue;
            }
            if y == 0 {
                let scale = if k == 0 { sh2 as u16 + 1 } else { 1 };
                let (costs, hsum) = (&mut self.costs, &self.hsum);
                for (c, &h) in costs[c_at..c_at + row_len]
                    .iter_mut()
                    .zip(&hsum[add_at..add_at + row_len])
                {
                    *c = c.wrapping_add(h.wrapping_mul(scale));
                }
            } else {
                let sub_at = (y.saturating_sub(sh2 + 1) % ring) * row_len;
                let prev_at = if hh { c_at - row_len } else { 0 };
                let add = &self.hsum[add_at..add_at + row_len];
                let sub = &self.hsum[sub_at..sub_at + row_len];
                if prev_at == c_at {
                    let c = &mut self.costs[c_at..c_at + row_len];
                    for ((c, &a), &b) in c.iter_mut().zip(add).zip(sub) {
                        *c = c.wrapping_add(a).wrapping_sub(b);
                    }
                } else {
                    let (before, rest) = self.costs.split_at_mut(c_at);
                    let prev = &before[prev_at..prev_at + row_len];
                    for (((c, &p), &a), &b) in
                        rest[..row_len].iter_mut().zip(prev).zip(add).zip(sub)
                    {
                        *c = p.wrapping_add(a).wrapping_sub(b);
                    }
                }
            }
        }
    }

    /// OpenCV's `calcPixelCostBT` of row `y` into `pixel_cost` (`width1`
    /// columns from `min_x1`, `labels` disparities each).
    fn row_pixel_costs(
        &mut self,
        left: BorrowedLuma<'_>,
        right: BorrowedLuma<'_>,
        y: usize,
        r: &Resolved,
        min_x1: usize,
        width1: usize,
    ) {
        let width = left.width();
        let labels = r.labels;
        let ftzero = r.ftzero;
        // [left sobel, left raw, right sobel reversed, right raw reversed].
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        if super::neon::available() {
            for buffer in &mut self.prefiltered {
                if buffer.len() != width {
                    buffer.resize(width, ftzero as u8);
                }
            }
            let [l_sobel, l_raw, r_sobel, r_raw] = &mut self.prefiltered;
            let north_l = left.line(y.saturating_sub(1));
            let row_l = left.line(y);
            let south_l = left.line((y + 1).min(left.height() - 1));
            super::neon::sgbm_prefilter_row(north_l, row_l, south_l, ftzero, false, l_sobel, l_raw);
            let north_r = right.line(y.saturating_sub(1));
            let row_r = right.line(y);
            let south_r = right.line((y + 1).min(right.height() - 1));
            super::neon::sgbm_prefilter_row(north_r, row_r, south_r, ftzero, true, r_sobel, r_raw);
            let total = width1 * labels;
            if self.pixel_cost.len() != total {
                self.pixel_cost.resize(total, 0);
            }
            let [low2, high2] = &mut self.bounds;
            let [low1, high1] = &mut self.bounds_left;
            if low2.len() != width {
                low2.resize(width, 0);
                high2.resize(width, 0);
                low1.resize(width, 0);
                high1.resize(width, 0);
            }
            for channel in 0..2 {
                let shift = if channel == 0 { 0 } else { 2 };
                let p1 = &self.prefiltered[channel];
                let p2 = &self.prefiltered[channel + 2];
                super::neon::bt_bounds(p1, low1, high1);
                super::neon::bt_bounds(p2, low2, high2);
                super::neon::bt_row_costs(
                    &mut self.pixel_cost,
                    p1,
                    low1,
                    high1,
                    p2,
                    low2,
                    high2,
                    width,
                    min_x1,
                    width1,
                    r.min_d,
                    labels,
                    shift,
                    channel == 0,
                );
            }
            return;
        }
        let clip = |v: i32| (v.clamp(-ftzero, ftzero) + ftzero) as u8;
        let ftz = ftzero as u8;
        for buffer in &mut self.prefiltered {
            if buffer.len() != width {
                buffer.resize(width, ftz);
            }
            if width > 0 {
                buffer[0] = ftz;
                buffer[width - 1] = ftz;
            }
        }
        for (image, sobel_at, reversed) in [(left, 0, false), (right, 2, true)] {
            let row = image.line(y);
            let north = image.line(y.saturating_sub(1));
            let south = image.line((y + 1).min(image.height() - 1));
            let (sobel_dst, raw_dst) = {
                let (_, rest) = self.prefiltered.split_at_mut(sobel_at);
                let (s, r) = rest.split_at_mut(1);
                (&mut s[0], &mut r[0])
            };
            if reversed {
                for x in 1..width.saturating_sub(1) {
                    let g_r = i32::from(row[x + 1]) - i32::from(row[x - 1]);
                    let g_n = i32::from(north[x + 1]) - i32::from(north[x - 1]);
                    let g_s = i32::from(south[x + 1]) - i32::from(south[x - 1]);
                    let at = width - 1 - x;
                    sobel_dst[at] = clip(g_r * 2 + g_n + g_s);
                    raw_dst[at] = row[x];
                }
            } else {
                for x in 1..width.saturating_sub(1) {
                    let g_r = i32::from(row[x + 1]) - i32::from(row[x - 1]);
                    let g_n = i32::from(north[x + 1]) - i32::from(north[x - 1]);
                    let g_s = i32::from(south[x + 1]) - i32::from(south[x - 1]);
                    sobel_dst[x] = clip(g_r * 2 + g_n + g_s);
                    raw_dst[x] = row[x];
                }
            }
        }
        let total = width1 * labels;
        if self.pixel_cost.len() != total {
            self.pixel_cost.resize(total, 0);
        }
        for channel in 0..2 {
            let shift = if channel == 0 { 0 } else { 2 };
            let p1 = &self.prefiltered[channel];
            let p2 = &self.prefiltered[channel + 2];
            let [low, high] = &mut self.bounds;
            if low.len() != width {
                low.resize(width, 0);
                high.resize(width, 0);
            }
            if width == 1 {
                low[0] = p2[0];
                high[0] = p2[0];
            } else if width >= 2 {
                let v0 = i32::from(p2[0]);
                let vr0 = (v0 + i32::from(p2[1])) >> 1;
                low[0] = v0.min(vr0) as u8;
                high[0] = v0.max(vr0) as u8;
                for x in 1..width - 1 {
                    let v = i32::from(p2[x]);
                    let vl = (v + i32::from(p2[x - 1])) >> 1;
                    let vr = (v + i32::from(p2[x + 1])) >> 1;
                    low[x] = vl.min(vr).min(v) as u8;
                    high[x] = vl.max(vr).max(v) as u8;
                }
                let vn = i32::from(p2[width - 1]);
                let vln = (vn + i32::from(p2[width - 2])) >> 1;
                low[width - 1] = vn.min(vln) as u8;
                high[width - 1] = vn.max(vln) as u8;
            }
            let _ = &self.bounds_left;
            for i in 0..width1 {
                let x = min_x1 + i;
                let u = i32::from(p1[x]);
                let ul = if x > 0 {
                    (u + i32::from(p1[x - 1])) >> 1
                } else {
                    u
                };
                let ur = if x + 1 < width {
                    (u + i32::from(p1[x + 1])) >> 1
                } else {
                    u
                };
                let u0 = ul.min(ur).min(u);
                let u1 = ul.max(ur).max(u);
                // The right pixels x - d for d = min_d.. are, reversed, the
                // run from j0 up.
                let j0 = (width as i32 - 1 - x as i32 + r.min_d) as usize;
                let (v, v0, v1) = (
                    &p2[j0..j0 + labels],
                    &low[j0..j0 + labels],
                    &high[j0..j0 + labels],
                );
                let costs = &mut self.pixel_cost[i * labels..(i + 1) * labels];
                #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
                {
                    if channel == 0 {
                        costs.fill(0);
                    }
                    if super::rvv::bt_costs(costs, v, v0, v1, (u, u0, u1), shift) {
                        continue;
                    }
                }
                #[cfg(all(feature = "x86", target_arch = "x86_64"))]
                {
                    if channel == 0 {
                        costs.fill(0);
                    }
                    if super::x86::bt_costs(costs, v, v0, v1, (u, u0, u1), shift) {
                        continue;
                    }
                }
                if channel == 0 {
                    for k in 0..labels {
                        let (vk, v0k, v1k) = (i32::from(v[k]), i32::from(v0[k]), i32::from(v1[k]));
                        let c0 = (u - v1k).max(v0k - u).max(0);
                        let c1 = (vk - u1).max(u0 - vk).max(0);
                        costs[k] = c0.min(c1) as u16;
                    }
                } else {
                    for k in 0..labels {
                        let (vk, v0k, v1k) = (i32::from(v[k]), i32::from(v0[k]), i32::from(v1[k]));
                        let c0 = (u - v1k).max(v0k - u).max(0);
                        let c1 = (vk - u1).max(u0 - vk).max(0);
                        costs[k] += (c0.min(c1) >> shift) as u16;
                    }
                }
            }
        }
    }
}

/// The `2 half + 1` wide sums along the row of the per-pixel costs, the
/// first and last column replicated.
fn horizontal_sums(pixel: &[u16], hsum: &mut [u16], width1: usize, labels: usize, half: usize) {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if super::rvv::horizontal_sums(pixel, hsum, width1, labels, half) {
        return;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if super::neon::horizontal_sums(pixel, hsum, width1, labels, half) {
        return;
    }
    #[cfg(all(feature = "x86", target_arch = "x86_64"))]
    if super::x86::horizontal_sums(pixel, hsum, width1, labels, half) {
        return;
    }
    let first = &pixel[..labels];
    for (d, h) in hsum[..labels].iter_mut().enumerate() {
        let mut sum = first[d].wrapping_mul(half as u16 + 1);
        for x in 1..=half {
            sum = sum.wrapping_add(pixel[x.min(width1 - 1) * labels + d]);
        }
        *h = sum;
    }
    for x in 1..width1 {
        let add = &pixel[(x + half).min(width1 - 1) * labels..][..labels];
        let sub = &pixel[x.saturating_sub(half + 1) * labels..][..labels];
        let (before, rest) = hsum.split_at_mut(x * labels);
        let prev = &before[(x - 1) * labels..];
        for (((h, &p), &a), &b) in rest[..labels].iter_mut().zip(prev).zip(add).zip(sub) {
            *h = p.wrapping_add(a).wrapping_sub(b);
        }
    }
}

/// One row's disparities from its aggregated costs (offset form), with
/// the uniqueness test, the sub-pixel step and the left-right check, as
/// OpenCV's last pass does.
fn decide_row(
    sums: &[i16],
    r: &Resolved,
    min_x1: usize,
    width: usize,
    out: &mut [i16],
    disp2: &mut Vec<i16>,
    disp2_cost: &mut Vec<i16>,
) {
    let labels = r.labels;
    let width1 = sums.len() / labels;
    let invalid = ((r.min_d - 1) * DISP_SCALE) as i16;
    out.fill(invalid);
    disp2.clear();
    disp2.resize(width, invalid);
    disp2_cost.clear();
    disp2_cost.resize(width, MAX_COST);
    for x in (0..width1).rev() {
        let s = &sums[x * labels..(x + 1) * labels];
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        let (min_s, best) = if super::neon::available() {
            match super::neon::sgbm_select_disparity(s, r.uniqueness, r.offset) {
                Some(found) => found,
                None => continue,
            }
        } else {
            let mut min_s = i32::from(MAX_COST);
            let mut best = 0usize;
            for (d, &v) in s.iter().enumerate() {
                if i32::from(v) < min_s {
                    min_s = i32::from(v);
                    best = d;
                }
            }
            if r.uniqueness > 0 {
                let plain_min = min_s + r.offset;
                let unique = if r.uniqueness < 100 {
                    let u = 100 - r.uniqueness;
                    let max_bad = (plain_min * 100 - 1).div_euclid(u) - r.offset;
                    let lo_end = best.saturating_sub(1);
                    let hi_start = (best + 2).min(labels);
                    !s[..lo_end].iter().any(|&v| i32::from(v) <= max_bad)
                        && !s[hi_start..].iter().any(|&v| i32::from(v) <= max_bad)
                } else {
                    s.iter().enumerate().all(|(d, &v)| {
                        !((i32::from(v) + r.offset) * (100 - r.uniqueness) < plain_min * 100
                            && d.abs_diff(best) > 1)
                    })
                };
                if !unique {
                    continue;
                }
            }
            (min_s, best)
        };
        #[cfg(not(all(feature = "neon", target_arch = "aarch64")))]
        let (min_s, best) = {
            let mut min_s = i32::from(MAX_COST);
            let mut best = 0usize;
            for (d, &v) in s.iter().enumerate() {
                if i32::from(v) < min_s {
                    min_s = i32::from(v);
                    best = d;
                }
            }
            // The test compares the paper's sums: the offset form plus P2 per
            // path (this matches OpenCV 4 bit for bit).
            if r.uniqueness > 0 {
                let plain_min = min_s + r.offset;
                let unique = if r.uniqueness < 100 {
                    let u = 100 - r.uniqueness;
                    let max_bad = (plain_min * 100 - 1).div_euclid(u) - r.offset;
                    let lo_end = best.saturating_sub(1);
                    let hi_start = (best + 2).min(labels);
                    !s[..lo_end].iter().any(|&v| i32::from(v) <= max_bad)
                        && !s[hi_start..].iter().any(|&v| i32::from(v) <= max_bad)
                } else {
                    s.iter().enumerate().all(|(d, &v)| {
                        !((i32::from(v) + r.offset) * (100 - r.uniqueness) < plain_min * 100
                            && d.abs_diff(best) > 1)
                    })
                };
                if !unique {
                    continue;
                }
            }
            (min_s, best)
        };
        let x2 = x as i32 + min_x1 as i32 - best as i32 - r.min_d;
        if (0..width as i32).contains(&x2) && i32::from(disp2_cost[x2 as usize]) > min_s {
            disp2_cost[x2 as usize] = min_s as i16;
            disp2[x2 as usize] = (best as i32 + r.min_d) as i16;
        }
        let d = if best > 0 && best + 1 < labels {
            let (a, b, c) = (
                i32::from(s[best - 1]),
                i32::from(s[best]),
                i32::from(s[best + 1]),
            );
            let denom2 = (a + c - 2 * b).max(1);
            best as i32 * DISP_SCALE + ((a - c) * DISP_SCALE + denom2) / (denom2 * 2)
        } else {
            best as i32 * DISP_SCALE
        };
        out[x + min_x1] = (d + r.min_d * DISP_SCALE) as i16;
    }
    let min_d = r.min_d;
    for x in min_x1..min_x1 + width1 {
        let d1 = i32::from(out[x]);
        if d1 == i32::from(invalid) {
            continue;
        }
        let low = d1 >> 4;
        let high = (d1 + DISP_SCALE - 1) >> 4;
        let (xl, xh) = (x as i32 - low, x as i32 - high);
        let disagrees = |xx: i32, d: i32| {
            (0..width as i32).contains(&xx) && {
                let other = i32::from(disp2[xx as usize]);
                other >= min_d && (other - d).abs() > r.disp12_max_diff
            }
        };
        if disagrees(xl, low) && disagrees(xh, high) {
            out[x] = invalid;
        }
    }
}
