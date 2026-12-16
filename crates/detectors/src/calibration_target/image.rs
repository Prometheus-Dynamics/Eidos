//! Luma access and the image measurements the calibration target detectors
//! share: a float copy of the luma plane, Gaussian blur, the multi-scale
//! saddle response that marks chessboard corners, gradient images, and
//! sub-pixel corner refinement.

#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::BorrowedLuma;

/// Float luma, row-major and tight.
#[derive(Clone, Debug, Default)]
pub(crate) struct Gray {
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) pixels: Vec<f32>,
}

/// Reusable full-frame scratch buffers for [`super::ChessboardDetector`],
/// avoiding per-frame multi-megabyte `mmap`/`munmap` allocations and page faults.
#[derive(Default)]
pub(crate) struct ChessboardScratch {
    pub(crate) raw: Gray,
    pub(crate) blurred: Gray,
    pub(crate) horiz: Vec<f32>,
    pub(crate) smooth: Vec<f32>,
    pub(crate) response: Vec<f32>,
    pub(crate) positive: Vec<f32>,
}

impl Gray {
    pub(crate) fn fill_from_luma(&mut self, luma: BorrowedLuma<'_>) {
        let width = luma.width();
        let height = luma.height();
        self.width = width;
        self.height = height;
        self.pixels.resize(width * height, 0.0);
        for y in 0..height {
            let src = &luma.line(y)[..width];
            let dst = &mut self.pixels[y * width..(y + 1) * width];
            for (d, &s) in dst.iter_mut().zip(src) {
                *d = f32::from(s);
            }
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

    /// Separable Gaussian blur with edge clamping, writing into reusable
    /// `horiz` and `out` scratch buffers.
    pub(crate) fn blur_into(&self, sigma: f64, horiz: &mut Vec<f32>, out: &mut Vec<f32>) {
        const TILE: usize = 32;
        let w = self.width;
        let h = self.height;
        let len = w * h;
        horiz.resize(len, 0.0);
        out.resize(len, 0.0);
        if w == 0 || h == 0 {
            return;
        }
        let radius = (3.0 * sigma).ceil().max(1.0) as usize;
        let kernel: Vec<f32> = {
            let r_i = radius as i64;
            let raw: Vec<f64> = (-r_i..=r_i)
                .map(|i| (-((i * i) as f64) / (2.0 * sigma * sigma)).exp())
                .collect();
            let sum: f64 = raw.iter().sum();
            raw.into_iter().map(|v| (v / sum) as f32).collect()
        };
        let w_center = kernel[radius];

        // Horizontal pass: border pixels clamp; interior pixels accumulate in
        // 32-float register tiles across symmetric taps and write `dst` once.
        let x_left_end = radius.min(w);
        let x_right_start = w.saturating_sub(radius).max(x_left_end);
        for y in 0..h {
            let src = &self.pixels[y * w..(y + 1) * w];
            let dst = &mut horiz[y * w..(y + 1) * w];
            for x in 0..x_left_end {
                let mut acc = 0.0f32;
                let xi = x as isize;
                let ri = radius as isize;
                let max_x = (w - 1) as isize;
                for (k, &weight) in kernel.iter().enumerate() {
                    let sx = (xi + k as isize - ri).clamp(0, max_x) as usize;
                    acc += weight * src[sx];
                }
                dst[x] = acc;
            }
            let mut x = x_left_end;
            while x + TILE <= x_right_start {
                let mut acc = [0.0f32; TILE];
                let center = &src[x..x + TILE];
                for i in 0..TILE {
                    acc[i] = w_center * center[i];
                }
                for d_tap in 1..=radius {
                    let wt = kernel[radius - d_tap];
                    let left = &src[(x - d_tap)..(x - d_tap + TILE)];
                    let right = &src[(x + d_tap)..(x + d_tap + TILE)];
                    for i in 0..TILE {
                        acc[i] += wt * (left[i] + right[i]);
                    }
                }
                dst[x..x + TILE].copy_from_slice(&acc);
                x += TILE;
            }
            if x < x_right_start {
                let interior = &mut dst[x..x_right_start];
                let center = &src[x..x_right_start];
                for (d, &c) in interior.iter_mut().zip(center) {
                    *d = w_center * c;
                }
                for d_tap in 1..=radius {
                    let wt = kernel[radius - d_tap];
                    let left = &src[(x - d_tap)..(x_right_start - d_tap)];
                    let right = &src[(x + d_tap)..(x_right_start + d_tap)];
                    for ((d, &l), &r) in interior.iter_mut().zip(left).zip(right) {
                        *d += wt * (l + r);
                    }
                }
            }
            for x in x_right_start..w {
                let mut acc = 0.0f32;
                let xi = x as isize;
                let ri = radius as isize;
                let max_x = (w - 1) as isize;
                for (k, &weight) in kernel.iter().enumerate() {
                    let sx = (xi + k as isize - ri).clamp(0, max_x) as usize;
                    acc += weight * src[sx];
                }
                dst[x] = acc;
            }
        }

        // Vertical pass: 32-float horizontal tiling keeps all (2*radius+1) row
        // slices hot in L1D cache and writes each output pixel once.
        let max_y = (h - 1) as isize;
        let mut row_pairs: Vec<(usize, usize, f32)> = Vec::with_capacity(radius);
        for y in 0..h {
            let yi = y as isize;
            row_pairs.clear();
            for d_tap in 1..=radius {
                let y_up = (yi - d_tap as isize).clamp(0, max_y) as usize;
                let y_dn = (yi + d_tap as isize).clamp(0, max_y) as usize;
                row_pairs.push((y_up * w, y_dn * w, kernel[radius - d_tap]));
            }
            let dst = &mut out[y * w..(y + 1) * w];
            let center_off = y * w;
            let mut x = 0usize;
            while x + TILE <= w {
                let mut acc = [0.0f32; TILE];
                let center = &horiz[center_off + x..center_off + x + TILE];
                for i in 0..TILE {
                    acc[i] = w_center * center[i];
                }
                for &(up_off, dn_off, wt) in &row_pairs {
                    let up = &horiz[up_off + x..up_off + x + TILE];
                    let dn = &horiz[dn_off + x..dn_off + x + TILE];
                    for i in 0..TILE {
                        acc[i] += wt * (up[i] + dn[i]);
                    }
                }
                dst[x..x + TILE].copy_from_slice(&acc);
                x += TILE;
            }
            if x < w {
                let rem = &mut dst[x..w];
                let center = &horiz[center_off + x..center_off + w];
                for (d, &c) in rem.iter_mut().zip(center) {
                    *d = w_center * c;
                }
                for &(up_off, dn_off, wt) in &row_pairs {
                    let up = &horiz[up_off + x..up_off + w];
                    let dn = &horiz[dn_off + x..dn_off + w];
                    for ((d, &u), &v) in rem.iter_mut().zip(up).zip(dn) {
                        *d += wt * (u + v);
                    }
                }
            }
        }
    }
}

/// Scale-normalised saddle response, `-det(Hessian)` of the smoothed image,
/// maximised over `sigmas`, reusing caller-provided scratch buffers.
pub(crate) fn saddle_response_into(
    gray: &Gray,
    sigmas: &[f64],
    horiz: &mut Vec<f32>,
    smooth: &mut Vec<f32>,
    best: &mut Vec<f32>,
) {
    let w = gray.width;
    let h = gray.height;
    best.clear();
    best.resize(w * h, f32::MIN);
    if w == 0 || h == 0 {
        return;
    }
    let max_x = w - 1;
    let max_y = h - 1;
    for &sigma in sigmas {
        gray.blur_into(sigma, horiz, smooth);
        let scale = (sigma * sigma * sigma * sigma) as f32;
        for y in 0..h {
            let y_prev = y.saturating_sub(1);
            let y_next = (y + 1).min(max_y);
            let prev = &smooth[y_prev * w..(y_prev + 1) * w];
            let curr = &smooth[y * w..(y + 1) * w];
            let next = &smooth[y_next * w..(y_next + 1) * w];
            let best_row = &mut best[y * w..(y + 1) * w];

            // Left border x = 0
            {
                let x_r = 1.min(max_x);
                let c = curr[0];
                let lxx = curr[x_r] - 2.0 * c + c;
                let lyy = next[0] - 2.0 * c + prev[0];
                let lxy = 0.25 * (next[x_r] - prev[x_r] - next[0] + prev[0]);
                let response = (lxy * lxy - lxx * lyy) * scale;
                if response > best_row[0] {
                    best_row[0] = response;
                }
            }
            // Interior x = 1..w-1 (slice-indexed, auto-vectorizable)
            if w > 2 {
                for x in 1..max_x {
                    let c = curr[x];
                    let lxx = curr[x + 1] - 2.0 * c + curr[x - 1];
                    let lyy = next[x] - 2.0 * c + prev[x];
                    let lxy = 0.25 * (next[x + 1] - prev[x + 1] - next[x - 1] + prev[x - 1]);
                    let response = (lxy * lxy - lxx * lyy) * scale;
                    if response > best_row[x] {
                        best_row[x] = response;
                    }
                }
            }
            // Right border x = w - 1
            if max_x > 0 {
                let x_l = max_x - 1;
                let c = curr[max_x];
                let lxx = c - 2.0 * c + curr[x_l];
                let lyy = next[max_x] - 2.0 * c + prev[max_x];
                let lxy = 0.25 * (next[max_x] - prev[max_x] - next[x_l] + prev[x_l]);
                let response = (lxy * lxy - lxx * lyy) * scale;
                if response > best_row[max_x] {
                    best_row[max_x] = response;
                }
            }
        }
    }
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
    let inv_2s2 = -0.5 / (sigma * sigma);
    let half_u = half.max(0) as usize;
    let mut w1d = [0.0f64; 32];
    let use_lut = half_u < w1d.len();
    if use_lut {
        for (d, slot) in w1d[..=half_u].iter_mut().enumerate() {
            *slot = ((d * d) as f64 * inv_2s2).exp();
        }
    }
    let w = gray.width;
    let h = gray.height;
    let w_lim = w as i64 - 1;
    let h_lim = h as i64 - 1;
    let mut qx = start_x;
    let mut qy = start_y;
    let mut eigen_ratio = 0.0;
    for _ in 0..12 {
        let cx = qx.round() as i64;
        let cy = qy.round() as i64;
        let (mut a11, mut a12, mut a22) = (0.0f64, 0.0f64, 0.0f64);
        let (mut b1, mut b2) = (0.0f64, 0.0f64);
        let dy_lo = (-half).max(1 - cy);
        let dy_hi = half.min(h_lim - 1 - cy);
        let dx_lo = (-half).max(1 - cx);
        let dx_hi = half.min(w_lim - 1 - cx);
        for dy in dy_lo..=dy_hi {
            let py = cy + dy;
            let py_u = py as usize;
            let wy_1d = if use_lut {
                w1d[dy.unsigned_abs() as usize]
            } else {
                ((dy * dy) as f64 * inv_2s2).exp()
            };
            let prev = &gray.pixels[(py_u - 1) * w..py_u * w];
            let curr = &gray.pixels[py_u * w..(py_u + 1) * w];
            let next = &gray.pixels[(py_u + 1) * w..(py_u + 2) * w];
            let py_f = py as f64;
            for dx in dx_lo..=dx_hi {
                let px = cx + dx;
                if !allowed(px, py) {
                    continue;
                }
                let px_u = px as usize;
                let gx = f64::from(curr[px_u + 1] - curr[px_u - 1]) * 0.5;
                let gy = f64::from(next[px_u] - prev[px_u]) * 0.5;
                let wx_1d = if use_lut {
                    w1d[dx.unsigned_abs() as usize]
                } else {
                    ((dx * dx) as f64 * inv_2s2).exp()
                };
                let weight = wx_1d * wy_1d;
                let (wx, wy) = (weight * gx, weight * gy);
                a11 += wx * gx;
                a12 += wx * gy;
                a22 += wy * gy;
                let along = gx * px as f64 + gy * py_f;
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
/// the corner at `(x, y)`, from central-difference gradients of `gray` inside
/// a disc of `radius` (no full-frame `(gx, gy)` buffers needed).
/// Doubled-angle averaging over `4 * theta` gives the mod-90 direction.
pub(crate) fn grid_direction_gray(gray: &Gray, x: f64, y: f64, radius: f64) -> Option<f64> {
    let w = gray.width;
    let h = gray.height;
    if w == 0 || h == 0 {
        return None;
    }
    let w_i = w as i64;
    let h_i = h as i64;
    let max_x = w - 1;
    let max_y = h - 1;
    let r = radius.ceil() as i64;
    let r2 = radius * radius;
    let (cx, cy) = (x.round() as i64, y.round() as i64);
    let (mut sum_c, mut sum_s, mut energy) = (0.0f64, 0.0f64, 0.0f64);
    let dy_lo = (-r).max(-cy);
    let dy_hi = r.min(h_i - 1 - cy);
    for dy in dy_lo..=dy_hi {
        let py = (cy + dy) as usize;
        let prev = &gray.pixels[py.saturating_sub(1) * w..(py.saturating_sub(1) + 1) * w];
        let curr = &gray.pixels[py * w..(py + 1) * w];
        let next = &gray.pixels[(py + 1).min(max_y) * w..((py + 1).min(max_y) + 1) * w];
        let rem_x = ((r2 - (dy * dy) as f64).max(0.0)).sqrt().floor() as i64;
        let dx_lo = (-rem_x).max(-cx);
        let dx_hi = rem_x.min(w_i - 1 - cx);
        for dx in dx_lo..=dx_hi {
            if ((dx * dx + dy * dy) as f64) > r2 {
                continue;
            }
            let px = (cx + dx) as usize;
            let ux = 0.5 * f64::from(curr[(px + 1).min(max_x)] - curr[px.saturating_sub(1)]);
            let uy = 0.5 * f64::from(next[px] - prev[px]);
            let ux2 = ux * ux;
            let uy2 = uy * uy;
            let weight = ux2 + uy2;
            if weight <= 0.0 {
                continue;
            }
            // Algebraic quadruple-angle: weight * cos(4*atan2(uy, ux)) and
            // weight * sin(4*atan2(uy, ux)) without per-pixel atan2/cos/sin.
            let diff = ux2 - uy2;
            let inv_w = 1.0 / weight;
            sum_c += (diff * diff - 4.0 * ux2 * uy2) * inv_w;
            sum_s += (4.0 * ux * uy * diff) * inv_w;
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

/// The `p`-th percentile (0..=1) of the positive values, or 0, reusing `positive`.
pub(crate) fn positive_percentile_into(values: &[f32], p: f64, positive: &mut Vec<f32>) -> f32 {
    positive.clear();
    positive.extend(values.iter().copied().filter(|v| *v > 0.0));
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
