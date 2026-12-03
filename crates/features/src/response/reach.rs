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

use super::{
    CornerMeasure, REACH_ABSOLUTE, cov_row, derivative_scale, respond, scan_reach_row,
};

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
    /// Three rows of response values around the active row (`-inf` where ruled
    /// out by the bound).
    values: Vec<f32>,
    /// Columns written on each ring row, for sparse peak checks and sparse
    /// reset without full-row clears.
    pass_cols: [Vec<u32>; 3],
    /// Whether a ring row was written densely (border rows) and needs a full
    /// clear on reuse.
    full_dirty: [bool; 3],
}

impl ReachScratch {
    /// Computes the derivative products of image row `y` into ring `slot` (`0..3`).
    fn compute_cov_row(&mut self, image: &BorrowedLuma<'_>, y: usize, slot: usize, route: Route) {
        let (width, height) = (image.width(), image.height());
        let rows = [
            image.line(reflect101(y as isize - 1, height)),
            image.line(y),
            image.line(reflect101(y as isize + 1, height)),
        ];
        let [cxx, cxy, cyy] = &mut self.cov;
        let span = slot * width..(slot + 1) * width;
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
            sums[c] = (r0[xl] + r0[x] + r0[xr])
                + (r1[xl] + r1[x] + r1[xr])
                + (r2[xl] + r2[x] + r2[xr]);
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
        let bits = chunk[0].to_bits() | chunk[1].to_bits() | chunk[2].to_bits() | chunk[3].to_bits();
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
    for row in scratch.cov.iter_mut() {
        row.resize(3 * width, 0.0);
    }
    for row in scratch.column.iter_mut() {
        row.resize(width, 0.0);
    }
    scratch.bound.resize(width, 0.0);
    scratch.values.resize(3 * rw, f32::NEG_INFINITY);
    scratch.values.fill(f32::NEG_INFINITY);
    for p in scratch.pass_cols.iter_mut() {
        p.clear();
    }
    scratch.full_dirty = [false; 3];

    // Prime the 3-row product ring for rows `ry0 - 1` (slot 0) and `ry0` (slot 1).
    scratch.compute_cov_row(image, reflect101(ry0 as isize - 1, height), 0, route);
    scratch.compute_cov_row(image, ry0, 1, route);

    let level = threshold - REACH_ABSOLUTE;
    let (bx0, bx1) = (rx0.max(1), rx1.min(width - 1));
    let n = bx1.saturating_sub(bx0);

    for (step, y) in (ry0..ry1).enumerate() {
        let s_above = step % 3;
        let s_mid = (step + 1) % 3;
        let s_below = (step + 2) % 3;
        scratch.compute_cov_row(image, reflect101(y as isize + 1, height), s_below, route);

        let v_slot = step % 3;
        scratch.reset_row(v_slot, rw);

        let ReachScratch {
            cov,
            column,
            bound,
            values,
            pass_cols,
            full_dirty,
        } = &mut *scratch;
        let cov_rows: [[&[f32]; 3]; 3] = core::array::from_fn(|c| {
            [
                &cov[c][s_above * width..(s_above + 1) * width],
                &cov[c][s_mid * width..(s_mid + 1) * width],
                &cov[c][s_below * width..(s_below + 1) * width],
            ]
        });
        let out = &mut values[v_slot * rw..(v_slot + 1) * rw];
        if y == 0 || y + 1 == height {
            for (i, value) in out.iter_mut().enumerate() {
                *value = exact_column(cov_rows, rx0 + i, width);
            }
            full_dirty[v_slot] = true;
        } else {
            if n > 0 {
                let cov_slice: [[&[f32]; 3]; 3] = core::array::from_fn(|c| {
                    [
                        &cov_rows[c][0][bx0 - 1..bx0 - 1 + n + 2],
                        &cov_rows[c][1][bx0 - 1..bx0 - 1 + n + 2],
                        &cov_rows[c][2][bx0 - 1..bx0 - 1 + n + 2],
                    ]
                });
                let marks = &mut bound[..n];
                scan_reach_row(route, cov_slice, n, level, column, marks);
                let cols = &mut pass_cols[v_slot];
                for_each_mark(marks, |i| {
                    let x = bx0 + i;
                    let v = exact_interior(cov_rows, x);
                    if v > threshold {
                        let col = x - rx0;
                        out[col] = v;
                        cols.push(col as u32);
                    }
                });
            }
            if rx0 == 0 {
                out[0] = exact_column(cov_rows, 0, width);
            }
            if rx1 == width {
                out[rw - 1] = exact_column(cov_rows, width - 1, width);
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
pub(crate) fn min_eigen_good_features(
    image: &BorrowedLuma<'_>,
    quality_level: f64,
    scratch: &mut ReachScratch,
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
    scratch.values.resize(3 * width, f32::NEG_INFINITY);
    scratch.values.fill(f32::NEG_INFINITY);
    for p in scratch.pass_cols.iter_mut() {
        p.clear();
    }
    scratch.full_dirty = [false; 3];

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
        }
    }

    // Prime rows `-1` (reflected -> 1) and `0`.
    scratch.compute_cov_row(image, reflect101(-1, height), 0, route);
    scratch.compute_cov_row(image, 0, 1, route);

    let mut floor = threshold_of(max_value);
    let mut prune_at = 4096usize;

    for y in 0..height {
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

        if y >= 2 {
            let c = y - 1;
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
