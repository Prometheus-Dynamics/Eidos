//! Streaming 3-row ring peak search for block-3 minimum eigenvalue corners.
//!
//! Both [`min_eigen_peaks`] (bounded rectangle search) and
//! [`min_eigen_good_features`] (full-frame Shi-Tomasi) keep only three rows of
//! derivative products (`cov`) and three rows of response values (`values`) in
//! L1-resident ring buffers, using the `f32` reach bound (`scan_reach_row`) so
//! exact `f64` box sums and `sqrt` run only on pixels that can exceed the
//! current threshold.

use alloc::vec::Vec;
#[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
use eidos_core::CvBackendKind;
use eidos_frame::BorrowedLuma;

use crate::image::reflect101;
use crate::route::Route;

use super::{CornerMeasure, REACH_ABSOLUTE, cov_row, derivative_scale, respond, scan_reach_row};

/// Buffers of [`min_eigen_peaks`] and [`min_eigen_good_features`]: three-row
/// ring buffers for the derivative products and responses, plus one row of
/// vertical 3-sums and reach marks.
#[derive(Debug, Default)]
pub(crate) struct ReachScratch {
    /// Three rows of derivative products per channel (`3 * width` each).
    cov: [Vec<f32>; 3],
    /// One row's vertical 3-sums per product.
    column: [Vec<f32>; 3],
    /// One row's reach marks (`0.0` or `1.0`).
    bound: Vec<f32>,
    /// Three rows of exact `i16` Sobel derivatives `(dx, dy)` and fused
    /// saturating `u16` horizontal 3-sums `(hx, hy)` (`3 * width` each) for
    /// the NEON `u16`-prefiltered `min_eigen_peaks` fast path.
    #[cfg(any(test, all(feature = "neon", target_arch = "aarch64")))]
    int_dx: Vec<i16>,
    #[cfg(any(test, all(feature = "neon", target_arch = "aarch64")))]
    int_dy: Vec<i16>,
    #[cfg(any(test, all(feature = "neon", target_arch = "aarch64")))]
    int_hx: Vec<u16>,
    #[cfg(any(test, all(feature = "neon", target_arch = "aarch64")))]
    int_hy: Vec<u16>,
    /// Reusable candidate `(column, approx_response)` scratch for one row of
    /// the `u16` prefiltered scan.
    #[cfg(any(test, all(feature = "neon", target_arch = "aarch64")))]
    int_cands: Vec<(u32, f32)>,
    /// Three rows of response values around the active row (`-inf` where ruled
    /// out by the bound).
    values: Vec<f32>,
    /// Columns written on each ring row, for sparse peak checks and sparse
    /// reset without full-row clears.
    pass_cols: [Vec<u32>; 3],
    /// Whether a ring row was written densely (border rows) and needs a full
    /// clear on reuse.
    full_dirty: [bool; 3],
    /// Whether `values` is currently clean (`f32::NEG_INFINITY` everywhere) so
    /// the next `min_eigen_peaks_u16` call can skip a full-buffer fill.
    #[cfg(any(test, all(feature = "neon", target_arch = "aarch64")))]
    values_clean: bool,
}

impl ReachScratch {
    /// Computes the derivative products of image row `y` on columns `sx0..sx1`
    /// into ring `slot` (`0..3`), packed at stride `sw = sx1 - sx0`.
    fn compute_cov_row_slice(
        &mut self,
        image: &BorrowedLuma<'_>,
        y: usize,
        sx0: usize,
        sx1: usize,
        slot: usize,
        route: Route,
    ) {
        let height = image.height();
        let sw = sx1 - sx0;
        let rows = [
            &image.line(reflect101(y as isize - 1, height))[sx0..sx1],
            &image.line(y)[sx0..sx1],
            &image.line(reflect101(y as isize + 1, height))[sx0..sx1],
        ];
        let [cxx, cxy, cyy] = &mut self.cov;
        let span = slot * sw..(slot + 1) * sw;
        cov_row(
            rows,
            derivative_scale(3),
            [
                &mut cxx[span.clone()],
                &mut cxy[span.clone()],
                &mut cyy[span],
            ],
            route,
        );
    }

    /// Computes the derivative products of image row `y` into ring `slot` (`0..3`).
    /// Under the cfg of its one caller, [`min_eigen_good_features`].
    #[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
    fn compute_cov_row(&mut self, image: &BorrowedLuma<'_>, y: usize, slot: usize, route: Route) {
        self.compute_cov_row_slice(image, y, 0, image.width(), slot, route);
    }

    /// Computes `i16` Sobel `(dx, dy)` and fused saturating `u16` horizontal
    /// 3-sums `(hx, hy)` of image row `y` on columns `sx0..sx1` into ring
    /// `slot` (`0..3`), packed at stride `sw = sx1 - sx0`.
    #[cfg(any(test, all(feature = "neon", target_arch = "aarch64")))]
    #[allow(clippy::too_many_arguments)]
    fn compute_int_row_slice(
        &mut self,
        image: &BorrowedLuma<'_>,
        y: usize,
        sx0: usize,
        sx1: usize,
        slot: usize,
        shift: bool,
        route: Route,
    ) {
        let height = image.height();
        let sw = sx1 - sx0;
        let rows = [
            &image.line(reflect101(y as isize - 1, height))[sx0..sx1],
            &image.line(y)[sx0..sx1],
            &image.line(reflect101(y as isize + 1, height))[sx0..sx1],
        ];
        let span = slot * sw..(slot + 1) * sw;
        let dx = &mut self.int_dx[span.clone()];
        let dy = &mut self.int_dy[span.clone()];
        let hx = &mut self.int_hx[span.clone()];
        let hy = &mut self.int_hy[span];
        int_sobel_u16_row(rows, dx, dy, hx, hy, shift, route);
    }

    fn reset_row(&mut self, slot: usize, rw: usize) {
        let out = &mut self.values[slot * rw..(slot + 1) * rw];
        if self.full_dirty[slot] {
            out.fill(f32::NEG_INFINITY);
            self.full_dirty[slot] = false;
        } else {
            for &col in &self.pass_cols[slot] {
                out[col as usize] = f32::NEG_INFINITY;
            }
            if !out.is_empty() {
                out[0] = f32::NEG_INFINITY;
                out[rw - 1] = f32::NEG_INFINITY;
            }
        }
        self.pass_cols[slot].clear();
    }
}

/// Exact 3x3 box sum and min-eigenvalue at interior column `x` (`1 <= x < width - 1`)
/// from the three product rows `[above, centre, below]` per channel.
#[inline(always)]
fn exact_interior(cov_rows: [[&[f32]; 3]; 3], x: usize) -> f32 {
    #[cfg(all(target_pointer_width = "32", not(target_os = "linux")))]
    {
        let mut sums = [0.0f32; 3];
        for c in 0..3 {
            let [r0, r1, r2] = cov_rows[c];
            sums[c] = (r0[x - 1] + r0[x] + r0[x + 1])
                + (r1[x - 1] + r1[x] + r1[x + 1])
                + (r2[x - 1] + r2[x] + r2[x + 1]);
        }
        respond(sums[0], sums[1], sums[2], CornerMeasure::MinEigenValue)
    }
    #[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
    {
        let mut sums = [0.0f64; 3];
        for c in 0..3 {
            let [r0, r1, r2] = cov_rows[c];
            sums[c] = ((f64::from(r0[x - 1]) + f64::from(r0[x])) + f64::from(r0[x + 1]))
                + ((f64::from(r1[x - 1]) + f64::from(r1[x])) + f64::from(r1[x + 1]))
                + ((f64::from(r2[x - 1]) + f64::from(r2[x])) + f64::from(r2[x + 1]));
        }
        respond(
            sums[0] as f32,
            sums[1] as f32,
            sums[2] as f32,
            CornerMeasure::MinEigenValue,
        )
    }
}

/// Exact 3x3 box sum and min-eigenvalue at any column `x` (with `reflect101`
/// along `x`).
#[inline(always)]
fn exact_column(cov_rows: [[&[f32]; 3]; 3], x: usize, width: usize) -> f32 {
    if x > 0 && x + 1 < width {
        return exact_interior(cov_rows, x);
    }
    let xl = reflect101(x as isize - 1, width);
    let xr = reflect101(x as isize + 1, width);
    #[cfg(all(target_pointer_width = "32", not(target_os = "linux")))]
    {
        let mut sums = [0.0f32; 3];
        for c in 0..3 {
            let [r0, r1, r2] = cov_rows[c];
            sums[c] =
                (r0[xl] + r0[x] + r0[xr]) + (r1[xl] + r1[x] + r1[xr]) + (r2[xl] + r2[x] + r2[xr]);
        }
        respond(sums[0], sums[1], sums[2], CornerMeasure::MinEigenValue)
    }
    #[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
    {
        let mut sums = [0.0f64; 3];
        for c in 0..3 {
            let [r0, r1, r2] = cov_rows[c];
            sums[c] = ((f64::from(r0[xl]) + f64::from(r0[x])) + f64::from(r0[xr]))
                + ((f64::from(r1[xl]) + f64::from(r1[x])) + f64::from(r1[xr]))
                + ((f64::from(r2[xl]) + f64::from(r2[x])) + f64::from(r2[xr]));
        }
        respond(
            sums[0] as f32,
            sums[1] as f32,
            sums[2] as f32,
            CornerMeasure::MinEigenValue,
        )
    }
}

/// Visits every index `i` in `0..marks.len()` where `marks[i] != 0.0`,
/// skipping four zero marks per check.
#[inline(always)]
fn for_each_mark(marks: &[f32], mut f: impl FnMut(usize)) {
    let mut i = 0;
    let chunks = marks.chunks_exact(4);
    let rem = chunks.remainder();
    for chunk in chunks {
        let bits =
            chunk[0].to_bits() | chunk[1].to_bits() | chunk[2].to_bits() | chunk[3].to_bits();
        if bits != 0 {
            for (k, &m) in chunk.iter().enumerate() {
                if m != 0.0 {
                    f(i + k);
                }
            }
        }
        i += 4;
    }
    for (k, &m) in rem.iter().enumerate() {
        if m != 0.0 {
            f(i + k);
        }
    }
}

/// Exact Sobel derivative products `[dx^2, dx*dy, dy^2]` at `(x, y)` in the
/// exact scalar `f32` evaluation order of `cov_row_scalar`.
#[cfg(any(test, all(feature = "neon", target_arch = "aarch64")))]
#[inline(always)]
fn exact_cov_at(image: &BorrowedLuma<'_>, x: usize, y: usize, s1: f32, s2: f32) -> [f32; 3] {
    let (width, height) = (image.width(), image.height());
    let (y0, y2) = if y > 0 && y + 1 < height {
        (y - 1, y + 1)
    } else {
        (
            reflect101(y as isize - 1, height),
            reflect101(y as isize + 1, height),
        )
    };
    let (xl, xr) = if x > 0 && x + 1 < width {
        (x - 1, x + 1)
    } else {
        (
            reflect101(x as isize - 1, width),
            reflect101(x as isize + 1, width),
        )
    };
    let r0 = image.line(y0);
    let r1 = image.line(y);
    let r2 = image.line(y2);
    let d0 = i32::from(r0[xr]) - i32::from(r0[xl]);
    let d1 = i32::from(r1[xr]) - i32::from(r1[xl]);
    let d2 = i32::from(r2[xr]) - i32::from(r2[xl]);
    let dx = (d0 + d2) as f32 * s1 + d1 as f32 * s2;
    let s_above = (f32::from(r0[xl]) * s1 + f32::from(r0[x]) * s2) + f32::from(r0[xr]) * s1;
    let s_below = (f32::from(r2[xl]) * s1 + f32::from(r2[x]) * s2) + f32::from(r2[xr]) * s1;
    let dy = s_below - s_above;
    [dx * dx, dx * dy, dy * dy]
}

#[cfg(any(test, all(feature = "neon", target_arch = "aarch64")))]
#[inline(always)]
fn exact_cov_rows(r0: &[u8], r1: &[u8], r2: &[u8], x: usize, s1: f32, s2: f32) -> [f32; 3] {
    let xl = x - 1;
    let xr = x + 1;
    let d0 = i32::from(r0[xr]) - i32::from(r0[xl]);
    let d1 = i32::from(r1[xr]) - i32::from(r1[xl]);
    let d2 = i32::from(r2[xr]) - i32::from(r2[xl]);
    let dx = (d0 + d2) as f32 * s1 + d1 as f32 * s2;
    let s_above = (f32::from(r0[xl]) * s1 + f32::from(r0[x]) * s2) + f32::from(r0[xr]) * s1;
    let s_below = (f32::from(r2[xl]) * s1 + f32::from(r2[x]) * s2) + f32::from(r2[xr]) * s1;
    let dy = s_below - s_above;
    [dx * dx, dx * dy, dy * dy]
}

/// Exact 3x3 block-3 minimum-eigenvalue response at `(x, y)` computed directly
/// from the 5x5 image neighbourhood, bit-identical to `cov_row` + `exact_column`.
#[cfg(any(test, all(feature = "neon", target_arch = "aarch64")))]
#[inline(always)]
fn exact_response_at(image: &BorrowedLuma<'_>, x: usize, y: usize, s1: f32) -> f32 {
    let (width, height) = (image.width(), image.height());
    let s2 = s1 * 2.0;
    #[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
    if x >= 2 && x + 2 < width && y >= 2 && y + 2 < height {
        let rows = [
            image.line(y - 2),
            image.line(y - 1),
            image.line(y),
            image.line(y + 1),
            image.line(y + 2),
        ];
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        if x + 6 <= width {
            let sums = super::neon::exact_interior_sums(rows, x, s1);
            return respond(sums[0], sums[1], sums[2], CornerMeasure::MinEigenValue);
        }
        let mut row_sums = [[0.0f64; 3]; 3];
        for ri in 0..3 {
            let (ra, rm, rb) = (rows[ri], rows[ri + 1], rows[ri + 2]);
            let p0 = exact_cov_rows(ra, rm, rb, x - 1, s1, s2);
            let p1 = exact_cov_rows(ra, rm, rb, x, s1, s2);
            let p2 = exact_cov_rows(ra, rm, rb, x + 1, s1, s2);
            for c in 0..3 {
                row_sums[c][ri] = (f64::from(p0[c]) + f64::from(p1[c])) + f64::from(p2[c]);
            }
        }
        let sums = core::array::from_fn::<f32, 3, _>(|c| {
            ((row_sums[c][0] + row_sums[c][1]) + row_sums[c][2]) as f32
        });
        return respond(sums[0], sums[1], sums[2], CornerMeasure::MinEigenValue);
    }
    let ys = if y > 0 && y + 1 < height {
        [y - 1, y, y + 1]
    } else {
        [
            reflect101(y as isize - 1, height),
            y,
            reflect101(y as isize + 1, height),
        ]
    };
    let xs = if x > 0 && x + 1 < width {
        [x - 1, x, x + 1]
    } else {
        [
            reflect101(x as isize - 1, width),
            x,
            reflect101(x as isize + 1, width),
        ]
    };
    #[cfg(all(target_pointer_width = "32", not(target_os = "linux")))]
    {
        let mut sums = [0.0f32; 3];
        for &yy in &ys {
            let p0 = exact_cov_at(image, xs[0], yy, s1, s2);
            let p1 = exact_cov_at(image, xs[1], yy, s1, s2);
            let p2 = exact_cov_at(image, xs[2], yy, s1, s2);
            for c in 0..3 {
                sums[c] += (p0[c] + p1[c]) + p2[c];
            }
        }
        respond(sums[0], sums[1], sums[2], CornerMeasure::MinEigenValue)
    }
    #[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
    {
        let mut row_sums = [[0.0f64; 3]; 3];
        for (ri, &yy) in ys.iter().enumerate() {
            let p0 = exact_cov_at(image, xs[0], yy, s1, s2);
            let p1 = exact_cov_at(image, xs[1], yy, s1, s2);
            let p2 = exact_cov_at(image, xs[2], yy, s1, s2);
            for c in 0..3 {
                row_sums[c][ri] = (f64::from(p0[c]) + f64::from(p1[c])) + f64::from(p2[c]);
            }
        }
        let sums = core::array::from_fn::<f32, 3, _>(|c| {
            ((row_sums[c][0] + row_sums[c][1]) + row_sums[c][2]) as f32
        });
        respond(sums[0], sums[1], sums[2], CornerMeasure::MinEigenValue)
    }
}

#[cfg(any(test, all(feature = "neon", target_arch = "aarch64")))]
#[inline(always)]
fn sat_sq_u16(d: i16, shift: bool) -> u16 {
    let a = if shift {
        (d.unsigned_abs() + 3) >> 2
    } else {
        d.unsigned_abs().min(255)
    };
    a * a
}

#[cfg(any(test, all(feature = "neon", target_arch = "aarch64")))]
fn int_sobel_u16_row(
    rows: [&[u8]; 3],
    dx: &mut [i16],
    dy: &mut [i16],
    hx: &mut [u16],
    hy: &mut [u16],
    shift: bool,
    #[allow(unused_variables)] route: Route,
) {
    let width = rows[1].len();
    if width == 0 {
        return;
    }
    // Compute column 0 first so the NEON horizontal 3-sum has `xx0`/`yy0`.
    {
        let xl = reflect101(-1, width);
        let xr = reflect101(1, width);
        let d0 = i32::from(rows[0][xr]) - i32::from(rows[0][xl]);
        let d1 = i32::from(rows[1][xr]) - i32::from(rows[1][xl]);
        let d2 = i32::from(rows[2][xr]) - i32::from(rows[2][xl]);
        let gx = (d0 + d2 + 2 * d1) as i16;
        let above = i32::from(rows[0][xl]) + 2 * i32::from(rows[0][0]) + i32::from(rows[0][xr]);
        let below = i32::from(rows[2][xl]) + 2 * i32::from(rows[2][0]) + i32::from(rows[2][xr]);
        let gy = (below - above) as i16;
        dx[0] = gx;
        dy[0] = gy;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    let (xx0, yy0) = (sat_sq_u16(dx[0], shift), sat_sq_u16(dy[0], shift));
    let (done, hx_done) = match route {
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        Route::Neon => super::neon::int_sobel_u16_row(rows, dx, dy, hx, hy, xx0, yy0, shift),
        _ => (1, 1),
    };
    let (lo, hi) = (done.max(1), width.saturating_sub(1));
    if lo < hi {
        let r0 = rows[0];
        let r1 = rows[1];
        let r2 = rows[2];
        for x in lo..hi {
            let d0 = i32::from(r0[x + 1]) - i32::from(r0[x - 1]);
            let d1 = i32::from(r1[x + 1]) - i32::from(r1[x - 1]);
            let d2 = i32::from(r2[x + 1]) - i32::from(r2[x - 1]);
            dx[x] = (d0 + d2 + 2 * d1) as i16;
            let above = i32::from(r0[x - 1]) + 2 * i32::from(r0[x]) + i32::from(r0[x + 1]);
            let below = i32::from(r2[x - 1]) + 2 * i32::from(r2[x]) + i32::from(r2[x + 1]);
            dy[x] = (below - above) as i16;
        }
    }
    if width > 1 {
        let x = width - 1;
        let xl = reflect101(x as isize - 1, width);
        let xr = reflect101(x as isize + 1, width);
        let d0 = i32::from(rows[0][xr]) - i32::from(rows[0][xl]);
        let d1 = i32::from(rows[1][xr]) - i32::from(rows[1][xl]);
        let d2 = i32::from(rows[2][xr]) - i32::from(rows[2][xl]);
        dx[x] = (d0 + d2 + 2 * d1) as i16;
        let above = i32::from(rows[0][xl]) + 2 * i32::from(rows[0][x]) + i32::from(rows[0][xr]);
        let below = i32::from(rows[2][xl]) + 2 * i32::from(rows[2][x]) + i32::from(rows[2][xr]);
        dy[x] = (below - above) as i16;
    }
    let h_lo = hx_done.max(1);
    for x in h_lo..hi {
        hx[x] = sat_sq_u16(dx[x - 1], shift)
            .saturating_add(sat_sq_u16(dx[x], shift))
            .saturating_add(sat_sq_u16(dx[x + 1], shift));
        hy[x] = sat_sq_u16(dy[x - 1], shift)
            .saturating_add(sat_sq_u16(dy[x], shift))
            .saturating_add(sat_sq_u16(dy[x + 1], shift));
    }
}

#[cfg(any(test, all(feature = "neon", target_arch = "aarch64")))]
#[allow(clippy::too_many_arguments)]
fn scan_int_reach_u16_row(
    #[allow(unused_variables)] route: Route,
    hx: [&[u16]; 3],
    hy: [&[u16]; 3],
    dx: [&[i16]; 3],
    dy: [&[i16]; 3],
    bx0: usize,
    n: usize,
    t_u16: u16,
    t_f_int: f32,
    s2: f32,
    approx_thresh: f32,
    #[allow(unused_variables)] shift: bool,
    out_cands: &mut Vec<(u32, f32)>,
) {
    let done = match route {
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        Route::Neon => super::neon::int_reach_scan_u16_row(
            hx,
            hy,
            dx,
            dy,
            bx0,
            n,
            t_u16,
            t_f_int,
            s2,
            approx_thresh,
            shift,
            out_cands,
        ),
        _ => 0,
    };
    if done < n {
        let [x0, x1, x2] = hx;
        let [y0, y1, y2] = hy;
        for x in (bx0 + done)..(bx0 + n) {
            let ax = x0[x].saturating_add(x1[x]).saturating_add(x2[x]);
            let cy = y0[x].saturating_add(y1[x]).saturating_add(y2[x]);
            if ax >= t_u16 && cy >= t_u16 {
                let mut a_int: i32 = 0;
                let mut b_int: i32 = 0;
                let mut c_int: i32 = 0;
                for r in 0..3 {
                    let rx = dx[r];
                    let ry = dy[r];
                    for ox in [x - 1, x, x + 1] {
                        let gx = i32::from(rx[ox]);
                        let gy = i32::from(ry[ox]);
                        a_int += gx * gx;
                        b_int += gx * gy;
                        c_int += gy * gy;
                    }
                }
                let (af, bf, cf) = (a_int as f32, b_int as f32, c_int as f32);
                let eps = (af + cf) * 2e-3 + 256.0;
                let t_lo = t_f_int - eps;
                let (p, q) = (af - t_lo, cf - t_lo);
                if p > 0.0 && q > 0.0 && p * q * 1.004 >= bf * bf {
                    let approx = respond(af * s2, bf * s2, cf * s2, CornerMeasure::MinEigenValue);
                    if approx > approx_thresh {
                        out_cands.push((x as u32, approx));
                    }
                }
            }
        }
    }
}

/// The 3x3 local maxima of the minimum-eigenvalue map (block size 3) of
/// `image` inside `window` (`(x0, y0, x1, y1)`, ends exclusive, one pixel in
/// from every border) whose response exceeds `threshold`, in row-major
/// order, as `emit(x, y, response)`.
pub(crate) fn min_eigen_peaks(
    image: &BorrowedLuma<'_>,
    window: (usize, usize, usize, usize),
    threshold: f32,
    scratch: &mut ReachScratch,
    route: Route,
    emit: impl FnMut(usize, usize, f32),
) {
    let (x0, y0, x1, y1) = window;
    debug_assert!(x0 >= 1 && y0 >= 1 && x1 < image.width() && y1 < image.height());
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if matches!(route, Route::Neon) && threshold > 0.0 {
        let s = derivative_scale(3);
        let t_f = f64::from(threshold) / (f64::from(s) * f64::from(s));
        // Maximum possible 3x3 sum of dx^2 or dy^2 for 8-bit luma is 9 * 1020^2.
        if t_f > 9_363_600.0 + 256.0 {
            return;
        }
        let shift = t_f > 65_025.0;
        let margin = if shift {
            (t_f * 1e-3).max(256.0)
        } else {
            (t_f * 1e-4).max(2.0)
        };
        let t_int = if t_f > margin {
            (t_f - margin) as i32
        } else {
            0
        };
        if (16..=1_040_400).contains(&t_int) {
            let t_u16 = if shift {
                (t_int >> 4).min(65_025) as u16
            } else {
                t_int.min(65_025) as u16
            };
            min_eigen_peaks_u16(
                image, window, threshold, t_u16, t_f as f32, s, shift, scratch, route, emit,
            );
            return;
        }
    }
    min_eigen_peaks_f32(image, window, threshold, scratch, route, emit);
}

#[cfg(any(test, all(feature = "neon", target_arch = "aarch64")))]
#[allow(clippy::too_many_arguments)]
fn min_eigen_peaks_u16(
    image: &BorrowedLuma<'_>,
    window: (usize, usize, usize, usize),
    threshold: f32,
    t_u16: u16,
    t_f_int: f32,
    scale: f32,
    shift: bool,
    scratch: &mut ReachScratch,
    route: Route,
    mut emit: impl FnMut(usize, usize, f32),
) {
    let (width, height) = (image.width(), image.height());
    let (x0, y0, x1, y1) = window;
    let (rx0, ry0, rx1, ry1) = (x0 - 1, y0 - 1, x1 + 1, y1 + 1);
    let rw = rx1 - rx0;
    let (sx0, sx1) = (rx0.saturating_sub(2), (rx1 + 2).min(width));
    let sw = sx1 - sx0;
    if scratch.int_dx.len() < 3 * width {
        scratch.int_dx.resize(3 * width, 0);
        scratch.int_dy.resize(3 * width, 0);
        scratch.int_hx.resize(3 * width, 0);
        scratch.int_hy.resize(3 * width, 0);
    }
    if scratch.int_cands.capacity() < width {
        scratch
            .int_cands
            .reserve(width - scratch.int_cands.capacity());
    }
    if !scratch.values_clean {
        scratch.values.fill(f32::NEG_INFINITY);
        scratch.values_clean = true;
    }
    if scratch.values.len() < 3 * rw {
        scratch.values.resize(3 * rw, f32::NEG_INFINITY);
    }
    for p in scratch.pass_cols.iter_mut() {
        p.clear();
    }
    scratch.full_dirty = [false; 3];

    // Prime the 3-row integer Sobel ring for rows `ry0 - 1` (slot 0) and `ry0` (slot 1),
    // restricted to the window's horizontal halo `sx0..sx1`.
    scratch.compute_int_row_slice(
        image,
        reflect101(ry0 as isize - 1, height),
        sx0,
        sx1,
        0,
        shift,
        route,
    );
    scratch.compute_int_row_slice(image, ry0, sx0, sx1, 1, shift, route);

    let (bx0, bx1) = (rx0.max(1), rx1.min(width - 1));
    let local_bx0 = bx0 - sx0;
    let n = bx1.saturating_sub(bx0);
    let s2 = scale * scale;
    // Conservative lower threshold for the fast `i32`-summed `f32` approximation
    // so every pixel whose exact `f64`-summed response exceeds `threshold` is
    // kept for 3x3 NMS, while `exact_response_at` only runs on local maxima.
    const APPROX_REL: f32 = 1e-4;
    const APPROX_ABS: f32 = 1e-7;
    let approx_thresh = threshold * (1.0 - APPROX_REL) - APPROX_ABS;

    for (step, y) in (ry0..ry1).enumerate() {
        let s_above = step % 3;
        let s_mid = (step + 1) % 3;
        let s_below = (step + 2) % 3;
        scratch.compute_int_row_slice(
            image,
            reflect101(y as isize + 1, height),
            sx0,
            sx1,
            s_below,
            shift,
            route,
        );

        let v_slot = step % 3;
        scratch.reset_row(v_slot, rw);

        let ReachScratch {
            int_dx,
            int_dy,
            int_hx,
            int_hy,
            int_cands,
            values,
            pass_cols,
            full_dirty,
            ..
        } = &mut *scratch;
        let out = &mut values[v_slot * rw..(v_slot + 1) * rw];
        if y == 0 || y + 1 == height {
            for (i, value) in out.iter_mut().enumerate() {
                *value = exact_response_at(image, rx0 + i, y, scale);
            }
            full_dirty[v_slot] = true;
        } else {
            if n > 0 {
                let hx_rows = [
                    &int_hx[s_above * sw..(s_above + 1) * sw],
                    &int_hx[s_mid * sw..(s_mid + 1) * sw],
                    &int_hx[s_below * sw..(s_below + 1) * sw],
                ];
                let hy_rows = [
                    &int_hy[s_above * sw..(s_above + 1) * sw],
                    &int_hy[s_mid * sw..(s_mid + 1) * sw],
                    &int_hy[s_below * sw..(s_below + 1) * sw],
                ];
                let dx_rows = [
                    &int_dx[s_above * sw..(s_above + 1) * sw],
                    &int_dx[s_mid * sw..(s_mid + 1) * sw],
                    &int_dx[s_below * sw..(s_below + 1) * sw],
                ];
                let dy_rows = [
                    &int_dy[s_above * sw..(s_above + 1) * sw],
                    &int_dy[s_mid * sw..(s_mid + 1) * sw],
                    &int_dy[s_below * sw..(s_below + 1) * sw],
                ];
                int_cands.clear();
                scan_int_reach_u16_row(
                    route,
                    hx_rows,
                    hy_rows,
                    dx_rows,
                    dy_rows,
                    local_bx0,
                    n,
                    t_u16,
                    t_f_int,
                    s2,
                    approx_thresh,
                    shift,
                    int_cands,
                );
                let cols = &mut pass_cols[v_slot];
                for &(local_xu, approx) in int_cands.iter() {
                    let col = sx0 + local_xu as usize - rx0;
                    out[col] = approx;
                    cols.push(col as u32);
                }
            }
            if rx0 == 0 {
                out[0] = exact_response_at(image, 0, y, scale);
            }
            if rx1 == width {
                out[rw - 1] = exact_response_at(image, width - 1, y, scale);
            }
        }

        if step >= 2 {
            let cy = y - 1;
            let above = &values[((step - 2) % 3) * rw..][..rw];
            let mid = &values[((step - 1) % 3) * rw..][..rw];
            let below = &values[v_slot * rw..][..rw];
            let c_slot = (step - 1) % 3;
            for &col_u in &pass_cols[c_slot] {
                let c = col_u as usize;
                let x = rx0 + c;
                if x < x0 || x >= x1 {
                    continue;
                }
                let approx = mid[c];
                // Quick approximate 3x3 peak rejection (upper bound on `exact`
                // of `mid` vs lower bound on `exact` of each neighbour).
                let hi = approx * (1.0 + APPROX_REL) + APPROX_ABS;
                let nbs = [
                    (above[c - 1], x - 1, cy - 1),
                    (above[c], x, cy - 1),
                    (above[c + 1], x + 1, cy - 1),
                    (mid[c - 1], x - 1, cy),
                    (mid[c + 1], x + 1, cy),
                    (below[c - 1], x - 1, cy + 1),
                    (below[c], x, cy + 1),
                    (below[c + 1], x + 1, cy + 1),
                ];
                let mut ruled_out = false;
                for &(nv, _, _) in &nbs {
                    if nv > hi {
                        ruled_out = true;
                        break;
                    }
                }
                if ruled_out {
                    continue;
                }
                let value = exact_response_at(image, x, cy, scale);
                if value <= threshold {
                    continue;
                }
                let lo = approx * (1.0 - APPROX_REL) - APPROX_ABS;
                let mut is_max = true;
                for &(nv, nx, ny) in &nbs {
                    // Only neighbours whose approximate response could reach
                    // `value` need an exact check.
                    if nv >= lo && exact_response_at(image, nx, ny, scale) > value {
                        is_max = false;
                        break;
                    }
                }
                if is_max {
                    emit(x, cy, value);
                }
            }
        }
    }
    for slot in 0..3 {
        scratch.reset_row(slot, rw);
    }
}

fn min_eigen_peaks_f32(
    image: &BorrowedLuma<'_>,
    window: (usize, usize, usize, usize),
    threshold: f32,
    scratch: &mut ReachScratch,
    route: Route,
    mut emit: impl FnMut(usize, usize, f32),
) {
    let (width, height) = (image.width(), image.height());
    let (x0, y0, x1, y1) = window;
    debug_assert!(x0 >= 1 && y0 >= 1 && x1 < width && y1 < height);
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let (rx0, ry0, rx1, ry1) = (x0 - 1, y0 - 1, x1 + 1, y1 + 1);
    let rw = rx1 - rx0;
    let (sx0, sx1) = (rx0.saturating_sub(2), (rx1 + 2).min(width));
    let sw = sx1 - sx0;
    for row in scratch.cov.iter_mut() {
        if row.len() < 3 * width {
            row.resize(3 * width, 0.0);
        }
    }
    for row in scratch.column.iter_mut() {
        if row.len() < width {
            row.resize(width, 0.0);
        }
    }
    if scratch.bound.len() < width {
        scratch.bound.resize(width, 0.0);
    }
    #[cfg(any(test, all(feature = "neon", target_arch = "aarch64")))]
    {
        scratch.values_clean = false;
    }
    scratch.values.resize(3 * rw, f32::NEG_INFINITY);
    scratch.values.fill(f32::NEG_INFINITY);
    for p in scratch.pass_cols.iter_mut() {
        p.clear();
    }
    scratch.full_dirty = [false; 3];

    // Prime the 3-row product ring for rows `ry0 - 1` (slot 0) and `ry0` (slot 1),
    // restricted to the window's horizontal halo `sx0..sx1`.
    scratch.compute_cov_row_slice(
        image,
        reflect101(ry0 as isize - 1, height),
        sx0,
        sx1,
        0,
        route,
    );
    scratch.compute_cov_row_slice(image, ry0, sx0, sx1, 1, route);

    let level = threshold - REACH_ABSOLUTE;
    let (bx0, bx1) = (rx0.max(1), rx1.min(width - 1));
    let local_bx0 = bx0 - sx0;
    let n = bx1.saturating_sub(bx0);

    for (step, y) in (ry0..ry1).enumerate() {
        let s_above = step % 3;
        let s_mid = (step + 1) % 3;
        let s_below = (step + 2) % 3;
        scratch.compute_cov_row_slice(
            image,
            reflect101(y as isize + 1, height),
            sx0,
            sx1,
            s_below,
            route,
        );

        let v_slot = step % 3;
        scratch.reset_row(v_slot, rw);

        let ReachScratch {
            cov,
            column,
            bound,
            values,
            pass_cols,
            full_dirty,
            ..
        } = &mut *scratch;
        let cov_rows: [[&[f32]; 3]; 3] = core::array::from_fn(|c| {
            [
                &cov[c][s_above * sw..(s_above + 1) * sw],
                &cov[c][s_mid * sw..(s_mid + 1) * sw],
                &cov[c][s_below * sw..(s_below + 1) * sw],
            ]
        });
        let out = &mut values[v_slot * rw..(v_slot + 1) * rw];
        if y == 0 || y + 1 == height {
            for (i, value) in out.iter_mut().enumerate() {
                *value = exact_column(cov_rows, rx0 + i - sx0, sw);
            }
            full_dirty[v_slot] = true;
        } else {
            if n > 0 {
                let cov_slice: [[&[f32]; 3]; 3] = core::array::from_fn(|c| {
                    [
                        &cov_rows[c][0][local_bx0 - 1..local_bx0 - 1 + n + 2],
                        &cov_rows[c][1][local_bx0 - 1..local_bx0 - 1 + n + 2],
                        &cov_rows[c][2][local_bx0 - 1..local_bx0 - 1 + n + 2],
                    ]
                });
                let marks = &mut bound[..n];
                scan_reach_row(route, cov_slice, n, level, column, marks);
                let cols = &mut pass_cols[v_slot];
                for_each_mark(marks, |i| {
                    let v = exact_interior(cov_rows, local_bx0 + i);
                    if v > threshold {
                        let col = (bx0 + i) - rx0;
                        out[col] = v;
                        cols.push(col as u32);
                    }
                });
            }
            if rx0 == 0 {
                out[0] = exact_column(cov_rows, 0, sw);
            }
            if rx1 == width {
                out[rw - 1] = exact_column(cov_rows, sw - 1, sw);
            }
        }

        // Row `cy = y - 1` has all three response rows ready once `step >= 2`.
        if step >= 2 {
            let cy = y - 1;
            let above = &values[((step - 2) % 3) * rw..][..rw];
            let mid = &values[((step - 1) % 3) * rw..][..rw];
            let below = &values[v_slot * rw..][..rw];
            let c_slot = (step - 1) % 3;
            for &col_u in &pass_cols[c_slot] {
                let c = col_u as usize;
                let x = rx0 + c;
                if x < x0 || x >= x1 {
                    continue;
                }
                let value = mid[c];
                if value <= threshold {
                    continue;
                }
                if value >= above[c - 1]
                    && value >= above[c]
                    && value >= above[c + 1]
                    && value >= mid[c - 1]
                    && value >= mid[c + 1]
                    && value >= below[c - 1]
                    && value >= below[c]
                    && value >= below[c + 1]
                {
                    emit(x, cy, value);
                }
            }
        }
    }
}

/// Full-frame Shi-Tomasi (`block_size == 3`, `MinEigenValue`, `quality_level < 1.0`)
/// candidate peak collection using the streaming 3-row ring and dynamic
/// `reach_row` bound. Returns `None` when the sampled rows show a high density
/// of above-threshold pixels (where the dense SIMD `response_map_rows` pass is
/// faster than per-pixel exact evaluation). When it returns `Some`, the
/// candidates and final threshold are bit-identical to `response_map_rows`.
#[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
#[allow(clippy::too_many_arguments)]
pub(crate) fn min_eigen_good_features(
    image: &BorrowedLuma<'_>,
    quality_level: f64,
    scratch: &mut ReachScratch,
    #[cfg(feature = "rayon")] par_workers: &mut Vec<(ReachScratch, Vec<u64>)>,
    route: Route,
    candidates: &mut Vec<u64>,
    sort_key: fn(f32, u32) -> u64,
    key_value: fn(u64) -> f32,
) -> Option<(f32, CvBackendKind)> {
    let (width, height) = (image.width(), image.height());
    debug_assert!(width >= 3 && height >= 3);
    let threshold_of = |max: f32| (f64::from(max) * quality_level) as f32;

    for row in scratch.cov.iter_mut() {
        row.resize(3 * width, 0.0);
    }
    for row in scratch.column.iter_mut() {
        row.resize(width, 0.0);
    }
    scratch.bound.resize(width, 0.0);

    let mut max_value = f32::MIN;
    let n = width - 2;

    // Seed `max_value` from up to 7 interior sample rows before streaming
    // `0..height`. Because every sampled value is an exact pixel response from
    // the image, `max_value <= true_max` always holds (output is bit-identical),
    // while `floor = threshold_of(max_value)` starts near the final threshold
    // even when the top of the frame is dark or flat (e.g. fisheye vignettes).
    if height >= 16 {
        let mut last_sy = 0usize;
        for num in [4usize, 2, 6, 1, 3, 5, 7] {
            let sy = (num * height) / 8;
            if sy == 0 || sy + 1 >= height {
                continue;
            }
            last_sy = sy;
            scratch.compute_cov_row(image, sy - 1, 0, route);
            scratch.compute_cov_row(image, sy, 1, route);
            scratch.compute_cov_row(image, sy + 1, 2, route);
            let ReachScratch {
                cov, column, bound, ..
            } = &mut *scratch;
            let cov_rows: [[&[f32]; 3]; 3] = core::array::from_fn(|c| {
                [
                    &cov[c][0..width],
                    &cov[c][width..2 * width],
                    &cov[c][2 * width..3 * width],
                ]
            });
            if max_value <= 0.0 {
                let mut best_x = 1;
                let mut best_approx = 0.0f32;
                let [xx1, xy1, yy1] = [cov_rows[0][1], cov_rows[1][1], cov_rows[2][1]];
                for x in 1..width - 1 {
                    let approx = xx1[x].min(yy1[x]);
                    if approx > best_approx && approx * approx > xy1[x] * xy1[x] * 0.5 {
                        best_approx = approx;
                        best_x = x;
                    }
                }
                let v = exact_interior(cov_rows, best_x);
                if v > max_value {
                    max_value = v;
                }
            }
            let level = if max_value <= 0.0 {
                0.0
            } else {
                max_value - REACH_ABSOLUTE
            };
            let cov_slice: [[&[f32]; 3]; 3] = core::array::from_fn(|c| {
                [
                    &cov_rows[c][0][..n + 2],
                    &cov_rows[c][1][..n + 2],
                    &cov_rows[c][2][..n + 2],
                ]
            });
            let marks = &mut bound[..n];
            scan_reach_row(route, cov_slice, n, level, column, marks);
            for_each_mark(marks, |i| {
                let v = exact_interior(cov_rows, 1 + i);
                if v > max_value {
                    max_value = v;
                }
            });
        }
        // Check the fraction of pixels passing `reach_row` at the seeded
        // `floor` on two interior rows (`last_sy`, already in `cov`, plus
        // `height / 2`): if too many pixels pass (> 10%), the dense SIMD
        // `response_map_rows` pass beats per-pixel scalar exact evaluation.
        if max_value > 0.0 && last_sy > 0 {
            let seeded_floor = threshold_of(max_value);
            let test_level = if seeded_floor == 0.0 {
                0.0
            } else {
                seeded_floor - REACH_ABSOLUTE
            };
            let mut passed = 0usize;
            let mut total = 0usize;
            for check_idx in 0..2 {
                if check_idx == 1 {
                    let sy = height / 2;
                    scratch.compute_cov_row(image, sy - 1, 0, route);
                    scratch.compute_cov_row(image, sy, 1, route);
                    scratch.compute_cov_row(image, sy + 1, 2, route);
                }
                let ReachScratch {
                    cov, column, bound, ..
                } = &mut *scratch;
                let cov_slice: [[&[f32]; 3]; 3] = core::array::from_fn(|c| {
                    [
                        &cov[c][0..n + 2],
                        &cov[c][width..width + n + 2],
                        &cov[c][2 * width..2 * width + n + 2],
                    ]
                });
                let marks = &mut bound[..n];
                scan_reach_row(route, cov_slice, n, test_level, column, marks);
                for_each_mark(marks, |_| passed += 1);
                total += n;
            }
            if passed * 10 > total {
                return None;
            }
            #[cfg(all(feature = "neon", target_arch = "aarch64"))]
            if matches!(route, Route::Neon) {
                let s = derivative_scale(3);
                let t_f = f64::from(seeded_floor) / (f64::from(s) * f64::from(s));
                let margin = (t_f * 1e-3).max(256.0);
                let t_int = if t_f > margin {
                    (t_f - margin) as i32
                } else {
                    0
                };
                if (16..=1_040_400).contains(&t_int) {
                    return Some(min_eigen_good_features_u16(
                        image,
                        quality_level,
                        max_value,
                        scratch,
                        #[cfg(feature = "rayon")]
                        par_workers,
                        route,
                        candidates,
                        sort_key,
                        key_value,
                    ));
                }
            }
        }
    }

    #[cfg(feature = "rayon")]
    let max_value = {
        let threads = rayon::current_num_threads();
        let workers = if width * height >= 65_536 && height >= 64 && threads > 1 {
            threads.min(height / 32).max(1)
        } else {
            1
        };
        if workers > 1 {
            use rayon::prelude::*;
            if par_workers.len() < workers {
                par_workers.resize_with(workers, || {
                    (ReachScratch::default(), Vec::with_capacity(4096))
                });
            }
            let band_rows = height.div_ceil(workers);
            let seeded = max_value;
            let global_max = par_workers[..workers]
                .par_iter_mut()
                .enumerate()
                .map(|(w_idx, (w_scratch, w_cands))| {
                    w_cands.clear();
                    let y_start = w_idx * band_rows;
                    let y_end = (y_start + band_rows).min(height);
                    if y_start >= y_end {
                        return seeded;
                    }
                    min_eigen_good_features_band(
                        image,
                        y_start,
                        y_end,
                        seeded,
                        quality_level,
                        w_scratch,
                        route,
                        w_cands,
                        sort_key,
                        key_value,
                    )
                })
                .reduce(|| seeded, f32::max);
            let final_floor = threshold_of(global_max);
            for (_, w_cands) in &par_workers[..workers] {
                candidates.extend(
                    w_cands
                        .iter()
                        .copied()
                        .filter(|&k| key_value(k) > final_floor),
                );
            }
            global_max
        } else {
            min_eigen_good_features_band(
                image,
                0,
                height,
                max_value,
                quality_level,
                scratch,
                route,
                candidates,
                sort_key,
                key_value,
            )
        }
    };
    #[cfg(not(feature = "rayon"))]
    let max_value = min_eigen_good_features_band(
        image,
        0,
        height,
        max_value,
        quality_level,
        scratch,
        route,
        candidates,
        sort_key,
        key_value,
    );

    let backend = match route {
        Route::Scalar => CvBackendKind::Scalar,
        #[cfg(feature = "simd")]
        Route::Simd => crate::route::portable_simd_backend(),
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        Route::Rvv => CvBackendKind::Rvv,
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        Route::X86 => {
            if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) {
                CvBackendKind::X86Avx2
            } else if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
                CvBackendKind::X86Sse2
            } else {
                CvBackendKind::Scalar
            }
        }
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        Route::Neon => CvBackendKind::Neon,
        #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
        Route::Armv7 => {
            if super::armv7::available() {
                CvBackendKind::NeonArmv7
            } else {
                CvBackendKind::Scalar
            }
        }
    };
    crate::route::note(backend, width * height);
    Some((threshold_of(max_value), backend))
}

#[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
#[allow(clippy::too_many_arguments)]
fn min_eigen_good_features_band(
    image: &BorrowedLuma<'_>,
    y_start: usize,
    y_end: usize,
    seeded_max: f32,
    quality_level: f64,
    scratch: &mut ReachScratch,
    route: Route,
    candidates: &mut Vec<u64>,
    sort_key: fn(f32, u32) -> u64,
    key_value: fn(u64) -> f32,
) -> f32 {
    let (width, height) = (image.width(), image.height());
    let threshold_of = |max: f32| (f64::from(max) * quality_level) as f32;
    let n = width - 2;

    for row in scratch.cov.iter_mut() {
        row.resize(3 * width, 0.0);
    }
    for row in scratch.column.iter_mut() {
        row.resize(width, 0.0);
    }
    scratch.bound.resize(width, 0.0);
    #[cfg(any(test, all(feature = "neon", target_arch = "aarch64")))]
    {
        scratch.values_clean = false;
    }
    scratch.values.resize(3 * width, f32::NEG_INFINITY);
    scratch.values.fill(f32::NEG_INFINITY);
    for p in scratch.pass_cols.iter_mut() {
        p.clear();
    }
    scratch.full_dirty = [false; 3];

    let y_stream_start = y_start.saturating_sub(1);
    let y_stream_end = (y_end + 1).min(height);
    let peak_lo = y_start.max(1);
    let peak_hi = y_end.min(height - 1);

    // Prime rows `y_stream_start - 1` and `y_stream_start` into ring slots
    // `y_stream_start % 3` and `(y_stream_start + 1) % 3`.
    scratch.compute_cov_row(
        image,
        reflect101(y_stream_start as isize - 1, height),
        y_stream_start % 3,
        route,
    );
    scratch.compute_cov_row(image, y_stream_start, (y_stream_start + 1) % 3, route);

    let mut max_value = seeded_max;
    let mut floor = threshold_of(max_value);
    let mut prune_at = 4096usize;

    for y in y_stream_start..y_stream_end {
        let s_above = y % 3;
        let s_mid = (y + 1) % 3;
        let s_below = (y + 2) % 3;
        scratch.compute_cov_row(image, reflect101(y as isize + 1, height), s_below, route);

        let v_slot = y % 3;
        scratch.reset_row(v_slot, width);

        let ReachScratch {
            cov,
            column,
            bound,
            values,
            pass_cols,
            full_dirty,
            ..
        } = &mut *scratch;
        let cov_rows: [[&[f32]; 3]; 3] = core::array::from_fn(|c| {
            [
                &cov[c][s_above * width..(s_above + 1) * width],
                &cov[c][s_mid * width..(s_mid + 1) * width],
                &cov[c][s_below * width..(s_below + 1) * width],
            ]
        });
        let out = &mut values[v_slot * width..(v_slot + 1) * width];
        if y == 0 || y + 1 == height || max_value < 0.0 {
            let interior_row = y > 0 && y + 1 < height;
            let cols = &mut pass_cols[v_slot];
            for (x, slot) in out.iter_mut().enumerate() {
                let v = exact_column(cov_rows, x, width);
                *slot = v;
                if v > max_value {
                    max_value = v;
                    floor = threshold_of(max_value);
                }
                if interior_row && x > 0 && x + 1 < width && v > floor {
                    cols.push(x as u32);
                }
            }
            full_dirty[v_slot] = true;
        } else {
            let v0 = exact_column(cov_rows, 0, width);
            out[0] = v0;
            if v0 > max_value {
                max_value = v0;
                floor = threshold_of(max_value);
            }
            let vr = exact_column(cov_rows, width - 1, width);
            out[width - 1] = vr;
            if vr > max_value {
                max_value = vr;
                floor = threshold_of(max_value);
            }
            let level = if floor == 0.0 {
                0.0
            } else {
                floor - REACH_ABSOLUTE
            };
            let cov_slice: [[&[f32]; 3]; 3] = core::array::from_fn(|c| {
                [
                    &cov_rows[c][0][..n + 2],
                    &cov_rows[c][1][..n + 2],
                    &cov_rows[c][2][..n + 2],
                ]
            });
            let marks = &mut bound[..n];
            scan_reach_row(route, cov_slice, n, level, column, marks);
            let cols = &mut pass_cols[v_slot];
            for_each_mark(marks, |i| {
                let x = 1 + i;
                let v = exact_interior(cov_rows, x);
                if v > max_value {
                    max_value = v;
                    floor = threshold_of(max_value);
                }
                if v > floor {
                    out[x] = v;
                    cols.push(x as u32);
                }
            });
        }

        if y >= y_stream_start + 2 {
            let c = y - 1;
            if c >= peak_lo && c < peak_hi {
                let c_slot = c % 3;
                let above = &values[((c - 1) % 3) * width..][..width];
                let mid = &values[c_slot * width..][..width];
                let below = &values[v_slot * width..][..width];
                let base = c * width;
                for &xu in &pass_cols[c_slot] {
                    let x = xu as usize;
                    let value = mid[x];
                    if value <= floor {
                        continue;
                    }
                    if value >= above[x - 1]
                        && value >= above[x]
                        && value >= above[x + 1]
                        && value >= mid[x - 1]
                        && value >= mid[x + 1]
                        && value >= below[x - 1]
                        && value >= below[x]
                        && value >= below[x + 1]
                    {
                        candidates.push(sort_key(value, (base + x) as u32));
                    }
                }
                if candidates.len() >= prune_at {
                    candidates.retain(|&key| key_value(key) > floor);
                    prune_at = (2 * candidates.len()).max(4096);
                }
            }
        }
    }

    max_value
}

#[cfg(all(
    not(all(target_pointer_width = "32", not(target_os = "linux"))),
    any(test, all(feature = "neon", target_arch = "aarch64"))
))]
#[allow(clippy::too_many_arguments)]
fn min_eigen_good_features_u16(
    image: &BorrowedLuma<'_>,
    quality_level: f64,
    seeded_max: f32,
    scratch: &mut ReachScratch,
    #[cfg(feature = "rayon")] par_workers: &mut Vec<(ReachScratch, Vec<u64>)>,
    route: Route,
    candidates: &mut Vec<u64>,
    sort_key: fn(f32, u32) -> u64,
    key_value: fn(u64) -> f32,
) -> (f32, CvBackendKind) {
    let (width, height) = (image.width(), image.height());
    let threshold_of = |max: f32| (f64::from(max) * quality_level) as f32;
    let s = derivative_scale(3);
    let initial_t_f = f64::from(threshold_of(seeded_max)) / (f64::from(s) * f64::from(s));
    let initial_margin = (initial_t_f * 1e-3).max(256.0);
    let initial_t_int = if initial_t_f > initial_margin {
        (initial_t_f - initial_margin) as i32
    } else {
        0
    };
    let shift = initial_t_int > 65_025;

    #[cfg(feature = "rayon")]
    let max_value = {
        let threads = rayon::current_num_threads();
        let workers = if width * height >= 65_536 && height >= 64 && threads > 1 {
            threads.min(height / 32).max(1)
        } else {
            1
        };
        if workers > 1 {
            use rayon::prelude::*;
            if par_workers.len() < workers {
                par_workers.resize_with(workers, || {
                    (ReachScratch::default(), Vec::with_capacity(4096))
                });
            }
            let band_rows = height.div_ceil(workers);
            let global_max = par_workers[..workers]
                .par_iter_mut()
                .enumerate()
                .map(|(w_idx, (w_scratch, w_cands))| {
                    w_cands.clear();
                    let y_start = w_idx * band_rows;
                    let y_end = (y_start + band_rows).min(height);
                    if y_start >= y_end {
                        return seeded_max;
                    }
                    min_eigen_good_features_u16_band(
                        image,
                        y_start,
                        y_end,
                        quality_level,
                        seeded_max,
                        shift,
                        w_scratch,
                        route,
                        w_cands,
                        sort_key,
                        key_value,
                    )
                })
                .reduce(|| seeded_max, f32::max);
            let final_floor = threshold_of(global_max);
            for (_, w_cands) in &par_workers[..workers] {
                candidates.extend(
                    w_cands
                        .iter()
                        .copied()
                        .filter(|&k| key_value(k) > final_floor),
                );
            }
            global_max
        } else {
            min_eigen_good_features_u16_band(
                image,
                0,
                height,
                quality_level,
                seeded_max,
                shift,
                scratch,
                route,
                candidates,
                sort_key,
                key_value,
            )
        }
    };
    #[cfg(not(feature = "rayon"))]
    let max_value = min_eigen_good_features_u16_band(
        image,
        0,
        height,
        quality_level,
        seeded_max,
        shift,
        scratch,
        route,
        candidates,
        sort_key,
        key_value,
    );

    let final_floor = threshold_of(max_value);
    candidates.retain(|&key| key_value(key) > final_floor);
    let backend = match route {
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        Route::Neon => CvBackendKind::Neon,
        _ => CvBackendKind::Scalar,
    };
    crate::route::note(backend, width * height);
    (final_floor, backend)
}

#[cfg(all(
    not(all(target_pointer_width = "32", not(target_os = "linux"))),
    any(test, all(feature = "neon", target_arch = "aarch64"))
))]
#[allow(clippy::too_many_arguments)]
fn min_eigen_good_features_u16_band(
    image: &BorrowedLuma<'_>,
    y_start: usize,
    y_end: usize,
    quality_level: f64,
    seeded_max: f32,
    shift: bool,
    scratch: &mut ReachScratch,
    route: Route,
    candidates: &mut Vec<u64>,
    sort_key: fn(f32, u32) -> u64,
    key_value: fn(u64) -> f32,
) -> f32 {
    let (width, height) = (image.width(), image.height());
    let threshold_of = |max: f32| (f64::from(max) * quality_level) as f32;
    let s = derivative_scale(3);
    let s2 = s * s;
    const APPROX_REL: f32 = 1e-4;
    const APPROX_ABS: f32 = 1e-7;

    if scratch.int_dx.len() < 3 * width {
        scratch.int_dx.resize(3 * width, 0);
        scratch.int_dy.resize(3 * width, 0);
        scratch.int_hx.resize(3 * width, 0);
        scratch.int_hy.resize(3 * width, 0);
    }
    if scratch.int_cands.capacity() < width {
        scratch
            .int_cands
            .reserve(width - scratch.int_cands.capacity());
    }
    #[cfg(any(test, all(feature = "neon", target_arch = "aarch64")))]
    {
        scratch.values_clean = false;
    }
    scratch.values.resize(3 * width, f32::NEG_INFINITY);
    scratch.values.fill(f32::NEG_INFINITY);
    for p in scratch.pass_cols.iter_mut() {
        p.clear();
    }
    scratch.full_dirty = [false; 3];

    let mut max_value = seeded_max;
    let mut floor = threshold_of(max_value);
    let params = |fl: f32| -> (u16, f32, f32) {
        let t_f = f64::from(fl) / (f64::from(s) * f64::from(s));
        let margin = (t_f * 1e-3).max(256.0);
        let t_int = if t_f > margin {
            (t_f - margin) as i32
        } else {
            0
        };
        let t_u16 = if shift {
            (t_int >> 4).min(65_025) as u16
        } else {
            t_int.min(65_025) as u16
        };
        let approx_thresh = fl * (1.0 - APPROX_REL) - APPROX_ABS;
        (t_u16, t_f as f32, approx_thresh)
    };
    let (mut t_u16, mut t_f_int, mut approx_thresh) = params(floor);

    let y_stream_start = y_start.saturating_sub(1);
    let y_stream_end = (y_end + 1).min(height);
    let peak_lo = y_start.max(1);
    let peak_hi = y_end.min(height - 1);

    scratch.compute_int_row_slice(
        image,
        reflect101(y_stream_start as isize - 1, height),
        0,
        width,
        y_stream_start % 3,
        shift,
        route,
    );
    scratch.compute_int_row_slice(
        image,
        y_stream_start,
        0,
        width,
        (y_stream_start + 1) % 3,
        shift,
        route,
    );

    let n = width - 2;
    let mut prune_at = 4096usize;

    for y in y_stream_start..y_stream_end {
        let s_above = y % 3;
        let s_mid = (y + 1) % 3;
        let s_below = (y + 2) % 3;
        scratch.compute_int_row_slice(
            image,
            reflect101(y as isize + 1, height),
            0,
            width,
            s_below,
            shift,
            route,
        );

        let v_slot = y % 3;
        scratch.reset_row(v_slot, width);

        let ReachScratch {
            int_dx,
            int_dy,
            int_hx,
            int_hy,
            int_cands,
            values,
            pass_cols,
            full_dirty,
            ..
        } = &mut *scratch;
        let out = &mut values[v_slot * width..(v_slot + 1) * width];
        if y == 0 || y + 1 == height {
            for (x, slot) in out.iter_mut().enumerate() {
                let v = exact_response_at(image, x, y, s);
                *slot = v;
                if v > max_value {
                    max_value = v;
                    floor = threshold_of(max_value);
                    (t_u16, t_f_int, approx_thresh) = params(floor);
                }
            }
            full_dirty[v_slot] = true;
        } else {
            let v0 = exact_response_at(image, 0, y, s);
            out[0] = v0;
            if v0 > max_value {
                max_value = v0;
                floor = threshold_of(max_value);
                (t_u16, t_f_int, approx_thresh) = params(floor);
            }
            let vr = exact_response_at(image, width - 1, y, s);
            out[width - 1] = vr;
            if vr > max_value {
                max_value = vr;
                floor = threshold_of(max_value);
                (t_u16, t_f_int, approx_thresh) = params(floor);
            }
            let hx_rows = [
                &int_hx[s_above * width..(s_above + 1) * width],
                &int_hx[s_mid * width..(s_mid + 1) * width],
                &int_hx[s_below * width..(s_below + 1) * width],
            ];
            let hy_rows = [
                &int_hy[s_above * width..(s_above + 1) * width],
                &int_hy[s_mid * width..(s_mid + 1) * width],
                &int_hy[s_below * width..(s_below + 1) * width],
            ];
            let dx_rows = [
                &int_dx[s_above * width..(s_above + 1) * width],
                &int_dx[s_mid * width..(s_mid + 1) * width],
                &int_dx[s_below * width..(s_below + 1) * width],
            ];
            let dy_rows = [
                &int_dy[s_above * width..(s_above + 1) * width],
                &int_dy[s_mid * width..(s_mid + 1) * width],
                &int_dy[s_below * width..(s_below + 1) * width],
            ];
            int_cands.clear();
            scan_int_reach_u16_row(
                route,
                hx_rows,
                hy_rows,
                dx_rows,
                dy_rows,
                1,
                n,
                t_u16,
                t_f_int,
                s2,
                approx_thresh,
                shift,
                int_cands,
            );
            let cols = &mut pass_cols[v_slot];
            for &(xu, approx) in int_cands.iter() {
                out[xu as usize] = approx;
                cols.push(xu);
            }
        }

        if y >= y_stream_start + 2 {
            let cy = y - 1;
            if cy >= peak_lo && cy < peak_hi {
                let c_slot = cy % 3;
                let above = &values[((cy - 1) % 3) * width..][..width];
                let mid = &values[c_slot * width..][..width];
                let below = &values[v_slot * width..][..width];
                let base = cy * width;
                for &xu in &pass_cols[c_slot] {
                    let x = xu as usize;
                    let approx = mid[x];
                    let hi = approx * (1.0 + APPROX_REL) + APPROX_ABS;
                    let nbs = [
                        (above[x - 1], x - 1, cy - 1),
                        (above[x], x, cy - 1),
                        (above[x + 1], x + 1, cy - 1),
                        (mid[x - 1], x - 1, cy),
                        (mid[x + 1], x + 1, cy),
                        (below[x - 1], x - 1, cy + 1),
                        (below[x], x, cy + 1),
                        (below[x + 1], x + 1, cy + 1),
                    ];
                    let mut ruled_out = false;
                    for &(nv, _, _) in &nbs {
                        if nv > hi {
                            ruled_out = true;
                            break;
                        }
                    }
                    if ruled_out {
                        continue;
                    }
                    let value = exact_response_at(image, x, cy, s);
                    if value > max_value {
                        max_value = value;
                        floor = threshold_of(max_value);
                        (t_u16, t_f_int, approx_thresh) = params(floor);
                    }
                    if value <= floor {
                        continue;
                    }
                    let lo = approx * (1.0 - APPROX_REL) - APPROX_ABS;
                    let mut is_max = true;
                    for &(nv, nx, ny) in &nbs {
                        if nv >= lo && exact_response_at(image, nx, ny, s) > value {
                            is_max = false;
                            break;
                        }
                    }
                    if is_max {
                        candidates.push(sort_key(value, (base + x) as u32));
                    }
                }
                if candidates.len() >= prune_at {
                    candidates.retain(|&key| key_value(key) > floor);
                    prune_at = (2 * candidates.len()).max(4096);
                }
            }
        }
    }

    max_value
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    fn make_image(w: usize, h: usize, seed: u64) -> Vec<u8> {
        let mut s = seed | 1;
        let mut out = vec![0u8; w * h];
        for y in 0..h {
            for x in 0..w {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                // Mix checkerboards, diagonal edges, smooth ramps, and noise.
                let v = match seed % 4 {
                    0 => (s >> 24) as u8,
                    1 => if ((x / 5) ^ (y / 5)) & 1 == 0 {
                        220u8
                    } else {
                        30u8
                    }
                    .saturating_add(((s >> 28) & 15) as u8),
                    2 => if x + y > (w + h) / 2 { 210u8 } else { 40u8 }
                        .saturating_add(((s >> 29) & 7) as u8),
                    _ => ((x * 3 + y * 5) & 255) as u8,
                };
                out[y * w + x] = v;
            }
        }
        out
    }

    #[test]
    fn min_eigen_peaks_int_matches_f32_bit_for_bit() {
        let mut scratch_int = ReachScratch::default();
        let mut scratch_f32 = ReachScratch::default();
        for &(w, h) in &[(17usize, 13usize), (40, 29), (128, 64), (131, 47)] {
            for seed in 0..8u64 {
                let data = make_image(w, h, seed);
                let img = BorrowedLuma::tight_grey(&data, w, h).expect("luma");
                let windows = [
                    (1, 1, w - 1, h - 1),
                    (2, 2, w - 2, h - 2),
                    (4, 3, w - 5, h - 4),
                    (1, 4, w - 1, h - 4),
                ];
                for &win in &windows {
                    for &threshold in &[1e-5f32, 1e-4, 5e-4, 2e-3, 1e-2, 5e-2, 0.25, 2.0] {
                        let mut got = Vec::new();
                        let mut want = Vec::new();
                        let s = derivative_scale(3);
                        let t_f = f64::from(threshold) / (f64::from(s) * f64::from(s));
                        let margin = (t_f * 1e-3).max(256.0);
                        let t_int = if t_f > margin {
                            (t_f - margin) as i32
                        } else {
                            0
                        };
                        if (16..=1_040_400).contains(&t_int) {
                            let shift = t_int > 65_025;
                            let t_u16 = if shift {
                                (t_int >> 4) as u16
                            } else {
                                t_int as u16
                            };
                            min_eigen_peaks_u16(
                                &img,
                                win,
                                threshold,
                                t_u16,
                                t_f as f32,
                                s,
                                shift,
                                &mut scratch_int,
                                Route::best(),
                                |x, y, v| got.push((x, y, v.to_bits())),
                            );
                        } else {
                            min_eigen_peaks(
                                &img,
                                win,
                                threshold,
                                &mut scratch_int,
                                Route::best(),
                                |x, y, v| got.push((x, y, v.to_bits())),
                            );
                        }
                        min_eigen_peaks_f32(
                            &img,
                            win,
                            threshold,
                            &mut scratch_f32,
                            Route::best(),
                            |x, y, v| {
                                want.push((x, y, v.to_bits()));
                            },
                        );
                        assert_eq!(
                            got, want,
                            "mismatch w={w} h={h} seed={seed} win={win:?} thresh={threshold}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn min_eigen_good_features_u16_matches_f32_bit_for_bit() {
        let sort_key = |v: f32, idx: u32| (u64::from(v.to_bits()) << 32) | u64::from(idx);
        let key_value = |k: u64| f32::from_bits((k >> 32) as u32);
        let mut scratch_u16 = ReachScratch::default();
        let mut scratch_f32 = ReachScratch::default();
        #[cfg(feature = "rayon")]
        let mut par_u16 = Vec::new();
        #[cfg(feature = "rayon")]
        let mut par_f32 = Vec::new();
        for &(w, h) in &[(40usize, 29usize), (128, 64), (131, 47)] {
            for seed in 0..8u64 {
                let data = make_image(w, h, seed);
                let img = BorrowedLuma::tight_grey(&data, w, h).expect("luma");
                for &q in &[0.01f64, 0.05, 0.2] {
                    let mut want = Vec::new();
                    let Some((want_floor, _)) = min_eigen_good_features(
                        &img,
                        q,
                        &mut scratch_f32,
                        #[cfg(feature = "rayon")]
                        &mut par_f32,
                        Route::Scalar,
                        &mut want,
                        sort_key,
                        key_value,
                    ) else {
                        continue;
                    };
                    if want_floor <= 0.0 {
                        continue;
                    }
                    // Seed with a strictly smaller max (half the true max) to exercise
                    // dynamic floor raising during the full-frame scan.
                    let seeded_max = ((f64::from(want_floor) / q) * 0.5) as f32;
                    let mut got = Vec::new();
                    let (got_floor, _) = min_eigen_good_features_u16(
                        &img,
                        q,
                        seeded_max,
                        &mut scratch_u16,
                        #[cfg(feature = "rayon")]
                        &mut par_u16,
                        Route::best(),
                        &mut got,
                        sort_key,
                        key_value,
                    );
                    assert_eq!(got_floor.to_bits(), want_floor.to_bits());
                    want.retain(|&k| key_value(k) > want_floor);
                    assert_eq!(got, want, "mismatch w={w} h={h} seed={seed} q={q}");
                }
            }
        }
    }
}
