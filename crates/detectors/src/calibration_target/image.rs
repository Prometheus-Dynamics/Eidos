//! Luma access and the image measurements the calibration target detectors
//! share: a float copy of the luma plane, Gaussian blur, the multi-scale
//! saddle response that marks chessboard corners, gradient images, and
//! sub-pixel corner refinement.

#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::BorrowedLuma;

/// Float luma, row-major and tight.
#[derive(Clone, Debug)]
pub(crate) struct Gray {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) pixels: Vec<f32>,
}

impl Gray {
    pub(crate) fn from_luma(luma: BorrowedLuma<'_>) -> Self {
        let mut pixels = Vec::with_capacity(luma.width() * luma.height());
        for y in 0..luma.height() {
            for x in 0..luma.width() {
                pixels.push(f32::from(luma.at(x, y)));
            }
        }
        Self {
            width: luma.width(),
            height: luma.height(),
            pixels,
        }
    }

    fn filled(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![0.0; width * height],
        }
    }

    #[inline]
    pub(crate) fn get(&self, x: i64, y: i64) -> f32 {
        let xc = x.clamp(0, self.width as i64 - 1) as usize;
        let yc = y.clamp(0, self.height as i64 - 1) as usize;
        self.pixels[yc * self.width + xc]
    }

    /// Bilinear sample at a pixel-centre coordinate, edge-clamped.
    pub(crate) fn sample(&self, x: f64, y: f64) -> f32 {
        let x0 = x.floor();
        let y0 = y.floor();
        let fx = (x - x0) as f32;
        let fy = (y - y0) as f32;
        let (x0, y0) = (x0 as i64, y0 as i64);
        let top = self.get(x0, y0) * (1.0 - fx) + self.get(x0 + 1, y0) * fx;
        let bottom = self.get(x0, y0 + 1) * (1.0 - fx) + self.get(x0 + 1, y0 + 1) * fx;
        top * (1.0 - fy) + bottom * fy
    }

    /// Separable Gaussian blur with edge clamping.
    pub(crate) fn blur(&self, sigma: f64) -> Self {
        let radius = (3.0 * sigma).ceil().max(1.0) as i64;
        let kernel: Vec<f32> = {
            let raw: Vec<f64> = (-radius..=radius)
                .map(|i| (-((i * i) as f64) / (2.0 * sigma * sigma)).exp())
                .collect();
            let sum: f64 = raw.iter().sum();
            raw.into_iter().map(|v| (v / sum) as f32).collect()
        };
        let mut horizontal = Self::filled(self.width, self.height);
        for y in 0..self.height as i64 {
            for x in 0..self.width as i64 {
                let mut acc = 0.0f32;
                for (k, weight) in kernel.iter().enumerate() {
                    acc += weight * self.get(x + k as i64 - radius, y);
                }
                horizontal.pixels[y as usize * self.width + x as usize] = acc;
            }
        }
        let mut out = Self::filled(self.width, self.height);
        for y in 0..self.height as i64 {
            for x in 0..self.width as i64 {
                let mut acc = 0.0f32;
                for (k, weight) in kernel.iter().enumerate() {
                    acc += weight * horizontal.get(x, y + k as i64 - radius);
                }
                out.pixels[y as usize * self.width + x as usize] = acc;
            }
        }
        out
    }

    /// Central-difference gradient images `(gx, gy)`.
    pub(crate) fn gradients(&self) -> (Self, Self) {
        let mut gx = Self::filled(self.width, self.height);
        let mut gy = Self::filled(self.width, self.height);
        for y in 0..self.height as i64 {
            for x in 0..self.width as i64 {
                let i = y as usize * self.width + x as usize;
                gx.pixels[i] = 0.5 * (self.get(x + 1, y) - self.get(x - 1, y));
                gy.pixels[i] = 0.5 * (self.get(x, y + 1) - self.get(x, y - 1));
            }
        }
        (gx, gy)
    }
}

/// Scale-normalised saddle response, `-det(Hessian)` of the smoothed image,
/// maximised over `sigmas`. Saddles (chessboard corners) are positive; blobs
/// and straight edges are not.
pub(crate) fn saddle_response(gray: &Gray, sigmas: &[f64]) -> Vec<f32> {
    let mut best = vec![f32::MIN; gray.width * gray.height];
    for &sigma in sigmas {
        let smooth = gray.blur(sigma);
        let scale = (sigma * sigma * sigma * sigma) as f32;
        for y in 0..gray.height as i64 {
            for x in 0..gray.width as i64 {
                let c = smooth.get(x, y);
                let lxx = smooth.get(x + 1, y) - 2.0 * c + smooth.get(x - 1, y);
                let lyy = smooth.get(x, y + 1) - 2.0 * c + smooth.get(x, y - 1);
                let lxy = 0.25
                    * (smooth.get(x + 1, y + 1)
                        - smooth.get(x + 1, y - 1)
                        - smooth.get(x - 1, y + 1)
                        + smooth.get(x - 1, y - 1));
                let response = (lxy * lxy - lxx * lyy) * scale;
                let slot = &mut best[y as usize * gray.width + x as usize];
                if response > *slot {
                    *slot = response;
                }
            }
        }
    }
    best
}

/// Local maxima of `response` in a 5x5 window above `threshold`, as
/// `(x, y, response)`.
pub(crate) fn local_maxima(
    response: &[f32],
    width: usize,
    height: usize,
    threshold: f32,
) -> Vec<(usize, usize, f32)> {
    let mut out = Vec::new();
    for y in 2..height.saturating_sub(2) {
        for x in 2..width.saturating_sub(2) {
            let value = response[y * width + x];
            if value <= threshold {
                continue;
            }
            let mut is_max = true;
            'window: for dy in 0..5 {
                for dx in 0..5 {
                    if dx == 2 && dy == 2 {
                        continue;
                    }
                    let other = response[(y + dy - 2) * width + (x + dx - 2)];
                    // Ties break toward the earlier pixel, so a plateau keeps one.
                    if other > value || (other == value && (dy < 2 || (dy == 2 && dx < 2))) {
                        is_max = false;
                        break 'window;
                    }
                }
            }
            if is_max {
                out.push((x, y, value));
            }
        }
    }
    out
}

/// A sub-pixel corner refined from an initial position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RefinedCorner {
    pub(crate) x: f64,
    pub(crate) y: f64,
    /// Smaller over larger eigenvalue of the window's gradient matrix: near
    /// 1 for a corner with two strong edges, near 0 for a straight edge.
    pub(crate) eigen_ratio: f64,
}

/// Gradient-based sub-pixel corner refinement (the `cornerSubPix` rule):
/// the gradients around the corner are orthogonal to the vector from the
/// corner. The window is `(2 * half + 1)` pixels square, Gaussian weighted.
/// Pixels for which `allowed` is false add nothing (a board's own marker
/// edges, say). `None` when the corner leaves `max_shift` or the window has
/// no structure.
pub(crate) fn refine_corner(
    gray: &Gray,
    start_x: f64,
    start_y: f64,
    half: i64,
    max_shift: f64,
    allowed: &dyn Fn(i64, i64) -> bool,
) -> Option<RefinedCorner> {
    let sigma = (half as f64 * 0.5).max(1.0);
    let mut qx = start_x;
    let mut qy = start_y;
    let mut eigen_ratio = 0.0;
    for _ in 0..12 {
        let cx = qx.round() as i64;
        let cy = qy.round() as i64;
        let (mut a11, mut a12, mut a22) = (0.0f64, 0.0f64, 0.0f64);
        let (mut b1, mut b2) = (0.0f64, 0.0f64);
        for dy in -half..=half {
            for dx in -half..=half {
                let px = cx + dx;
                let py = cy + dy;
                if px < 1
                    || py < 1
                    || px >= gray.width as i64 - 1
                    || py >= gray.height as i64 - 1
                    || !allowed(px, py)
                {
                    continue;
                }
                let gx = f64::from(gray.get(px + 1, py) - gray.get(px - 1, py)) * 0.5;
                let gy = f64::from(gray.get(px, py + 1) - gray.get(px, py - 1)) * 0.5;
                let weight = (-((dx * dx + dy * dy) as f64) / (2.0 * sigma * sigma)).exp();
                let (wx, wy) = (weight * gx, weight * gy);
                a11 += wx * gx;
                a12 += wx * gy;
                a22 += wy * gy;
                let along = gx * px as f64 + gy * py as f64;
                b1 += wx * along;
                b2 += wy * along;
            }
        }
        let det = a11 * a22 - a12 * a12;
        let trace = a11 + a22;
        if !(det.is_finite() && trace > 1e-9) || det <= 1e-9 * trace * trace {
            return None;
        }
        let nx = (a22 * b1 - a12 * b2) / det;
        let ny = (a11 * b2 - a12 * b1) / det;
        let disc = (trace * trace * 0.25 - det).max(0.0).sqrt();
        let lmax = trace * 0.5 + disc;
        let lmin = trace * 0.5 - disc;
        eigen_ratio = if lmax > 0.0 { lmin / lmax } else { 0.0 };
        let moved = ((nx - qx).powi(2) + (ny - qy).powi(2)).sqrt();
        qx = nx;
        qy = ny;
        if moved < 1e-3 {
            break;
        }
    }
    let shift = ((qx - start_x).powi(2) + (qy - start_y).powi(2)).sqrt();
    if !(qx.is_finite() && qy.is_finite()) || shift > max_shift {
        return None;
    }
    Some(RefinedCorner {
        x: qx,
        y: qy,
        eigen_ratio,
    })
}

/// Reusable small-patch buffers for [`refine_corner_luma`], avoiding any
/// full-frame float copy or full-frame Gaussian blur.
#[derive(Default)]
pub(crate) struct LocalBlurScratch {
    kernel: Vec<f32>,
    kernel_sigma: f64,
    radius: i64,
    horiz: Vec<f32>,
    patch: Vec<f32>,
    w1d: Vec<f64>,
}

impl LocalBlurScratch {
    /// Ensures the 1D separable Gaussian kernel matches `sigma`.
    pub(crate) fn prepare_kernel(&mut self, sigma: f64) {
        if self.kernel.is_empty() || self.kernel_sigma.to_bits() != sigma.to_bits() {
            self.kernel.clear();
            self.kernel_sigma = sigma;
            if !sigma.is_finite() || sigma <= 0.0 {
                self.radius = 0;
                self.kernel.push(1.0);
                return;
            }
            let radius = (3.0 * sigma).ceil().max(1.0) as i64;
            self.radius = radius;
            let inv_2s2 = -0.5 / (sigma * sigma);
            let mut sum = 0.0f64;
            let mut raw = Vec::with_capacity((2 * radius + 1) as usize);
            for i in -radius..=radius {
                let v = ((i * i) as f64 * inv_2s2).exp();
                raw.push(v);
                sum += v;
            }
            let inv_sum = 1.0 / sum;
            for v in raw {
                self.kernel.push((v * inv_sum) as f32);
            }
        }
    }

    /// Fills `self.patch` with the blurred `pw x pw` window (`pw = 2 * half + 3`)
    /// covering `[cx - half - 1 ..= cx + half + 1] x [cy - half - 1 ..= cy + half + 1]`,
    /// bit-equivalent to `Gray::from_luma(luma).blur(sigma)` with edge clamping.
    fn fill_patch(&mut self, luma: &BorrowedLuma<'_>, cx: i64, cy: i64, half: i64) -> usize {
        let pw_i = 2 * half + 3;
        let pw = pw_i as usize;
        let w = luma.width() as i64;
        let h = luma.height() as i64;
        let x0 = cx - half - 1;
        let y0 = cy - half - 1;
        let r = self.radius;

        self.patch.resize(pw * pw, 0.0);
        if r == 0 {
            for py in 0..pw {
                let sy = (y0 + py as i64).clamp(0, h - 1) as usize;
                let row = luma.line(sy);
                let dst = &mut self.patch[py * pw..(py + 1) * pw];
                if x0 >= 0 && x0 + pw_i <= w {
                    let x0u = x0 as usize;
                    for px in 0..pw {
                        dst[px] = f32::from(row[x0u + px]);
                    }
                } else {
                    for px in 0..pw {
                        let sx = (x0 + px as i64).clamp(0, w - 1) as usize;
                        dst[px] = f32::from(row[sx]);
                    }
                }
            }
            return pw;
        }

        let ru = r as usize;
        let klen = self.kernel.len();
        let ph = pw + 2 * ru;
        self.horiz.resize(ph * pw, 0.0);
        let kernel = &self.kernel;
        let interior_x = x0 - r >= 0 && x0 + pw_i - 1 + r < w;

        for hy in 0..ph {
            let sy = (y0 - r + hy as i64).clamp(0, h - 1) as usize;
            let row = luma.line(sy);
            let hrow = &mut self.horiz[hy * pw..(hy + 1) * pw];
            if interior_x {
                let base_x = (x0 - r) as usize;
                for px in 0..pw {
                    let mut acc = 0.0f32;
                    let src = &row[base_x + px..base_x + px + klen];
                    for k in 0..klen {
                        acc += kernel[k] * f32::from(src[k]);
                    }
                    hrow[px] = acc;
                }
            } else {
                for px in 0..pw {
                    let mut acc = 0.0f32;
                    let x_start = x0 + px as i64 - r;
                    for k in 0..klen {
                        let sx = (x_start + k as i64).clamp(0, w - 1) as usize;
                        acc += kernel[k] * f32::from(row[sx]);
                    }
                    hrow[px] = acc;
                }
            }
        }

        for py in 0..pw {
            let dst = &mut self.patch[py * pw..(py + 1) * pw];
            for px in 0..pw {
                let mut acc = 0.0f32;
                for k in 0..klen {
                    acc += kernel[k] * self.horiz[(py + k) * pw + px];
                }
                dst[px] = acc;
            }
        }
        pw
    }
}

/// [`refine_corner`] directly on a [`BorrowedLuma`] plane by Gaussian-blurring
/// only the `(2 * half + 3)`-pixel patch around each candidate corner into
/// `scratch`, avoiding any full-frame allocation or full-frame blur.
pub(crate) fn refine_corner_luma(
    luma: &BorrowedLuma<'_>,
    sigma: f64,
    scratch: &mut LocalBlurScratch,
    start_x: f64,
    start_y: f64,
    half: i64,
    max_shift: f64,
    allowed: &dyn Fn(i64, i64) -> bool,
) -> Option<RefinedCorner> {
    if luma.width() < 3 || luma.height() < 3 {
        return None;
    }
    scratch.prepare_kernel(sigma);

    let win_sigma = (half as f64 * 0.5).max(1.0);
    let inv_2s2 = -0.5 / (win_sigma * win_sigma);
    let side = (2 * half + 1) as usize;
    scratch.w1d.clear();
    scratch.w1d.reserve(side);
    for d in -half..=half {
        scratch.w1d.push(((d * d) as f64 * inv_2s2).exp());
    }

    let w = luma.width() as i64;
    let h = luma.height() as i64;
    let mut qx = start_x;
    let mut qy = start_y;
    let mut eigen_ratio = 0.0;
    let mut cached_center: Option<(i64, i64)> = None;
    let mut pw = 0usize;

    for _ in 0..12 {
        let cx = qx.round() as i64;
        let cy = qy.round() as i64;
        if cached_center != Some((cx, cy)) {
            pw = scratch.fill_patch(luma, cx, cy, half);
            cached_center = Some((cx, cy));
        }
        let patch = &scratch.patch;
        let w1d = &scratch.w1d;
        let (mut a11, mut a12, mut a22) = (0.0f64, 0.0f64, 0.0f64);
        let (mut b1, mut b2) = (0.0f64, 0.0f64);
        for dy in -half..=half {
            let py = cy + dy;
            if py < 1 || py >= h - 1 {
                continue;
            }
            let wy_val = w1d[(dy + half) as usize];
            let r = (dy + half + 1) as usize;
            let row_cur = r * pw;
            let row_prev = (r - 1) * pw;
            let row_next = (r + 1) * pw;
            for dx in -half..=half {
                let px = cx + dx;
                if px < 1 || px >= w - 1 || !allowed(px, py) {
                    continue;
                }
                let c = (dx + half + 1) as usize;
                let gx = f64::from(patch[row_cur + c + 1] - patch[row_cur + c - 1]) * 0.5;
                let gy = f64::from(patch[row_next + c] - patch[row_prev + c]) * 0.5;
                let weight = wy_val * w1d[(dx + half) as usize];
                let (wx, wy) = (weight * gx, weight * gy);
                a11 += wx * gx;
                a12 += wx * gy;
                a22 += wy * gy;
                let along = gx * px as f64 + gy * py as f64;
                b1 += wx * along;
                b2 += wy * along;
            }
        }
        let det = a11 * a22 - a12 * a12;
        let trace = a11 + a22;
        if !(det.is_finite() && trace > 1e-9) || det <= 1e-9 * trace * trace {
            return None;
        }
        let nx = (a22 * b1 - a12 * b2) / det;
        let ny = (a11 * b2 - a12 * b1) / det;
        let disc = (trace * trace * 0.25 - det).max(0.0).sqrt();
        let lmax = trace * 0.5 + disc;
        let lmin = trace * 0.5 - disc;
        eigen_ratio = if lmax > 0.0 { lmin / lmax } else { 0.0 };
        let moved = ((nx - qx).powi(2) + (ny - qy).powi(2)).sqrt();
        qx = nx;
        qy = ny;
        if moved < 1e-3 {
            break;
        }
    }
    let shift = ((qx - start_x).powi(2) + (qy - start_y).powi(2)).sqrt();
    if !(qx.is_finite() && qy.is_finite()) || shift > max_shift {
        return None;
    }
    Some(RefinedCorner {
        x: qx,
        y: qy,
        eigen_ratio,
    })
}

/// Dominant grid-edge direction (radians, the edge family mod 90 degrees) of
/// the corner at `(x, y)`, from the gradients inside a disc of `radius`.
/// Doubled-angle averaging over `4 * theta` gives the mod-90 direction.
pub(crate) fn grid_direction(gx: &Gray, gy: &Gray, x: f64, y: f64, radius: f64) -> Option<f64> {
    let r = radius.ceil() as i64;
    let (cx, cy) = (x.round() as i64, y.round() as i64);
    let (mut sum_c, mut sum_s, mut energy) = (0.0f64, 0.0f64, 0.0f64);
    for dy in -r..=r {
        for dx in -r..=r {
            if ((dx * dx + dy * dy) as f64) > radius * radius {
                continue;
            }
            let (px, py) = (cx + dx, cy + dy);
            if px < 0 || py < 0 || px >= gx.width as i64 || py >= gx.height as i64 {
                continue;
            }
            let ix = py as usize * gx.width + px as usize;
            let (ux, uy) = (f64::from(gx.pixels[ix]), f64::from(gy.pixels[ix]));
            let weight = ux * ux + uy * uy;
            if weight <= 0.0 {
                continue;
            }
            let angle = 4.0 * uy.atan2(ux);
            sum_c += weight * angle.cos();
            sum_s += weight * angle.sin();
            energy += weight;
        }
    }
    if energy <= 1e-6 || (sum_c * sum_c + sum_s * sum_s).sqrt() < 0.2 * energy {
        return None;
    }
    // The gradient normal and the edge differ by 90 degrees, which the
    // mod-90 family absorbs; the lattice axes are this direction and its
    // quarter turn.
    Some(sum_s.atan2(sum_c) / 4.0)
}

/// The `p`-th percentile (0..=1) of the positive values, or 0.
pub(crate) fn positive_percentile(values: &[f32], p: f64) -> f32 {
    let mut positive: Vec<f32> = values.iter().copied().filter(|v| *v > 0.0).collect();
    if positive.is_empty() {
        return 0.0;
    }
    let index = ((positive.len() - 1) as f64 * p).round() as usize;
    positive.select_nth_unstable_by(index, |a, b| {
        a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal)
    });
    positive[index]
}

pub(crate) fn median(values: &mut [f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
    Some(values[values.len() / 2])
}
