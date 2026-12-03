//! Corner response maps with OpenCV `cornerMinEigenVal` and `cornerHarris`
//! semantics (3x3 Sobel aperture, `BORDER_REFLECT_101`).
//!
//! The steps and their arithmetic follow OpenCV's generic code exactly,
//! with IEEE `f32` operations in the same order and no fused
//! multiply-add (OpenCV's own result on builds without FMA):
//!
//! - derivatives at OpenCV's scale `s = 1 / (4 * block_size * 255)`:
//!   `dx = (d(y-1) + d(y+1)) * s + d(y) * 2s` over the row differences
//!   `d = I(x+1) - I(x-1)`, and `dy = R(y+1) - R(y-1)` over the scaled rows
//!   `R = (I(x-1) * s + I(x) * 2s) + I(x+1) * s`;
//! - the products `dx dx`, `dx dy`, `dy dy` in `f32`, summed over the
//!   `block_size` square in `f64` (OpenCV's `boxFilter` running sums: along
//!   the row, then down the columns), then rounded to `f32`;
//! - min eigenvalue `(a + c) - sqrt((a - c)^2 + b^2)` with `a`, `c` the
//!   halved diagonal sums; Harris `(a c - b^2) - (k (a + c)) (a + c)`.
//!
//! On hosts where OpenCV fuses multiply-adds (AVX2, NEON) its values differ
//! from these by a few ulps.

use alloc::vec::Vec;
use eidos_frame::BorrowedLuma;

use crate::EidosResult;
use crate::image::reflect101;
#[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
use crate::route;
use crate::route::Route;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{CvBackendKind, EidosError};

#[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
mod armv7;
#[cfg(any(test, all(target_pointer_width = "32", not(target_os = "linux"))))]
pub(crate) mod f32_path;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
#[cfg(feature = "simd")]
mod simd;
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
mod x86;
#[cfg(all(feature = "x86", target_arch = "x86_64"))]
mod x86_sums;

/// Largest block size: keeps both the `f64` and `i32` box sums exact.
pub const MAX_BLOCK_SIZE: u32 = 31;

/// The response a corner map holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CornerMeasure {
    /// The smaller eigenvalue of the gradient matrix (Shi-Tomasi).
    MinEigenValue,
    /// Harris `det - k trace^2` with this `k` (OpenCV's default is 0.04).
    Harris { k: f32 },
}

/// Row buffers of one response map.
#[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
#[derive(Debug, Default)]
pub(crate) struct ResponseScratch {
    /// Gradient products of one row, `width + 2 * radius` each (borders
    /// reflected): `dx dx`, `dx dy`, `dy dy`.
    cov: [Vec<f32>; 3],
    /// Row sums of the last `block_size` rows, ring-indexed, per product.
    row_sums: [Vec<f64>; 3],
    /// The column running sums per product.
    column_sums: [Vec<f64>; 3],
}

/// Row buffers of one response map on 32-bit targets without hardware `f64`.
#[cfg(all(target_pointer_width = "32", not(target_os = "linux")))]
#[derive(Debug, Default)]
pub(crate) struct ResponseScratch {
    f32: f32_path::F32ResponseScratch,
}

/// Buffers of [`min_eigen_peaks`]: the derivative products of the image's
/// rows it computed, which [`min_eigen_map`] then reuses.
#[derive(Debug, Default)]
pub(crate) struct ReachScratch {
    /// The products of every row, row-major per product; a row is valid
    /// once `done` says so.
    cov: [Vec<f32>; 3],
    done: Vec<bool>,
    /// One row's vertical 3-sums per product.
    column: [Vec<f32>; 3],
    /// One row's bounds.
    bound: Vec<f32>,
    /// [`min_eigen_peaks`]' responses around its window, row-major
    /// (`-inf` where the bound rules a pixel out).
    values: Vec<f32>,
}

impl ReachScratch {
    /// Products of row `y` of `image` (the image the buffers were last
    /// sized for), computed once.
    fn products(&mut self, image: &BorrowedLuma<'_>, y: usize, route: Route) {
        if self.done[y] {
            return;
        }
        let (width, height) = (image.width(), image.height());
        let rows = [
            image.line(reflect101(y as isize - 1, height)),
            image.line(y),
            image.line(reflect101(y as isize + 1, height)),
        ];
        let [cxx, cxy, cyy] = &mut self.cov;
        let span = y * width..(y + 1) * width;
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
        self.done[y] = true;
    }
}

/// The margin the reach bound ([`reach_pass`]) adds to its `f32` responses, as a
/// fraction of the trace and as an absolute term. The `f32` box sums and
/// eigenvalue differ from the exact path's (`f64` running sums rounded to
/// `f32`, then the same eigenvalue) by under `16 * 2^-24` of the trace
/// (each of `a`, `|b|`, `c` within a few ulps of the trace, and the
/// eigenvalue moves by at most their sum), and the running sums' own
/// rounding is below `1e-12` absolute (products are at most 1/9, rows and
/// columns a few thousand long): `2^-16` and `2^-30` cover both many times.
const REACH_TRACE: f32 = 1.0 / 65536.0;
const REACH_ABSOLUTE: f32 = 1.0 / 1_073_741_824.0;

/// Whether the response of a pixel with `f32` box sums `a`, `b`, `c` can
/// exceed `level + REACH_ABSOLUTE`, `level` being the threshold less
/// `REACH_ABSOLUTE`. The sums and the test are `f32` from the same
/// derivative products as [`response_map`] (whose values are its own `f64`
/// sums, which the margins cover), so a pixel that fails has a response of
/// at most the threshold there.
#[inline(always)]
fn reach_pass(a: f32, b: f32, c: f32, level: f32) -> bool {
    let t = level - (a + c) * REACH_TRACE;
    let (p, q) = (a - t, c - t);
    (p > 0.0) & (q > 0.0) & (p * q * (1.0 + REACH_TRACE) >= b * b)
}

/// The reach bound of one row of the region search: `marks[i]` is 1 when
/// the pixel whose column sums start at `column[..][i]` (each row of
/// `column` holds `marks.len() + 2` vertical sums) can exceed
/// `level + REACH_ABSOLUTE` (see [`reach_pass`]), else 0. The scalar form of
/// `eidos.features.response_reach_scan`, whose RVV, ARMv7 and AVX2 kernels
/// (`reach_row`) give the same marks bit for bit; its neon64 kernel is this
/// loop as LLVM vectorizes it (`fadd`/`fmul`/`fcmgt`/`fcmge` on `.4s`
/// lanes), kept out of line so the asm check finds it.
#[inline(never)]
fn reach_marks(column: [&[f32]; 3], level: f32, marks: &mut [f32]) {
    let n = marks.len();
    let [xx, xy, yy] = column.map(|v| (&v[..n], &v[1..][..n], &v[2..][..n]));
    for i in 0..n {
        let a = (xx.0[i] + xx.1[i]) + xx.2[i];
        let b = (xy.0[i] + xy.1[i]) + xy.2[i];
        let c = (yy.0[i] + yy.1[i]) + yy.2[i];
        marks[i] = f32::from(u8::from(reach_pass(a, b, c, level)));
    }
}

/// The route's reach-row kernel: the vertical 3-sums of `cov` at row `y`,
/// columns `x0 - 1 ..= x0 + n`, into `column`, and the [`reach_marks`] of
/// the `n` pixels from `x0` into `marks`. False when the route has none or
/// declines the row (the scalar loops run).
#[allow(clippy::too_many_arguments, unused_variables)]
fn reach_row(
    route: Route,
    cov: &[Vec<f32>; 3],
    width: usize,
    x0: usize,
    y: usize,
    n: usize,
    level: f32,
    column: &mut [Vec<f32>; 3],
    marks: &mut [f32],
) -> bool {
    let rows = [&cov[0][..], &cov[1][..], &cov[2][..]];
    let [c0, c1, c2] = column;
    let lanes = [&mut c0[..], &mut c1[..], &mut c2[..]];
    match route {
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        Route::Rvv => {
            rvv::reach_row(rows, width, x0, y, n, level, REACH_TRACE, lanes, marks).is_ok()
        }
        #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
        Route::Armv7 => {
            armv7::reach_row(rows, width, x0, y, n, level, REACH_TRACE, lanes, marks).is_ok()
        }
        #[cfg(all(feature = "x86", target_arch = "x86_64"))]
        Route::X86 => {
            x86_sums::reach_row(rows, width, x0, y, n, level, REACH_TRACE, lanes, marks).is_ok()
        }
        #[allow(unreachable_patterns)]
        _ => false,
    }
}

/// The 3x3 local maxima of the minimum-eigenvalue map (block size 3) of
/// `image` inside `window` (`(x0, y0, x1, y1)`, ends exclusive, one pixel in
/// from every border) whose response exceeds `threshold`, in row-major
/// order, as `emit(x, y, response)`: the pixels [`response_map`] and a 3x3
/// peak test find, with its values.
///
/// Only the pixels the bound ([`reach_pass`]) lets through get their
/// exact response, the rest being at most `threshold` there: a pixel above
/// the threshold is a peak exactly when no such pixel around it is larger,
/// since every pixel the bound rules out is below it. The exact response
/// is the box sum of the nine products in `f64`, as `response_map`'s
/// running sums: every product is an `f32` of magnitude at most 1/9 and
/// (when not zero) at least the squared derivative scale, so all are
/// multiples of `2^-47` below 1 and every sum of them is exact in `f64`,
/// whatever its order. Pixels on the image border (whose bound would read
/// reflected sums) always get the exact response.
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
    for row in scratch.cov.iter_mut() {
        row.resize(width * height, 0.0);
    }
    scratch.done.clear();
    scratch.done.resize(height, false);
    // The window and the ring of pixels around it the peak test reads.
    let (rx0, ry0, rx1, ry1) = (x0 - 1, y0 - 1, x1 + 1, y1 + 1);
    let rw = rx1 - rx0;
    // Products of every row a ring pixel's box reads.
    for y in ry0 as isize - 1..=ry1 as isize {
        scratch.products(image, reflect101(y, height), route);
    }
    for row in scratch.column.iter_mut() {
        row.resize(width, 0.0);
    }
    scratch.bound.resize(width, 0.0);
    scratch.values.clear();
    scratch.values.resize(rw * (ry1 - ry0), f32::NEG_INFINITY);
    let level = threshold - REACH_ABSOLUTE;
    let ReachScratch {
        cov,
        column,
        bound,
        values,
        ..
    } = &mut *scratch;
    let exact = |x: usize, y: usize| {
        #[cfg(all(target_pointer_width = "32", not(target_os = "linux")))]
        {
            let mut sums = [0.0f32; 3];
            for dy in -1..=1isize {
                let r = reflect101(y as isize + dy, height) * width;
                for dx in -1..=1isize {
                    let k = r + reflect101(x as isize + dx, width);
                    for (sum, c) in sums.iter_mut().zip(cov.iter()) {
                        *sum += c[k];
                    }
                }
            }
            respond(sums[0], sums[1], sums[2], CornerMeasure::MinEigenValue)
        }
        #[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
        {
            let mut sums = [0.0f64; 3];
            for dy in -1..=1isize {
                let r = reflect101(y as isize + dy, height) * width;
                for dx in -1..=1isize {
                    let k = r + reflect101(x as isize + dx, width);
                    for (sum, c) in sums.iter_mut().zip(cov.iter()) {
                        *sum += f64::from(c[k]);
                    }
                }
            }
            respond(
                sums[0] as f32,
                sums[1] as f32,
                sums[2] as f32,
                CornerMeasure::MinEigenValue,
            )
        }
    };
    // The interior columns of the ring, where the bound reads no reflected
    // sum.
    let (bx0, bx1) = (rx0.max(1), rx1.min(width - 1));
    for y in ry0..ry1 {
        let out = &mut values[(y - ry0) * rw..][..rw];
        if y == 0 || y + 1 == height {
            for (i, value) in out.iter_mut().enumerate() {
                *value = exact(rx0 + i, y);
            }
            continue;
        }
        let n = bx1 - bx0;
        let marks = &mut bound[..n];
        if !reach_row(route, cov, width, bx0, y, n, level, column, marks) {
            // Vertical sums of the columns `bx0 - 1 ..= bx1`, at 0 ..= n + 1.
            for c in 0..3 {
                let col = &mut column[c][..n + 2];
                let at = |r: usize| &cov[c][r * width + bx0 - 1..][..n + 2];
                let (a, m, b) = (at(y - 1), at(y), at(y + 1));
                for i in 0..n + 2 {
                    col[i] = (a[i] + m[i]) + b[i];
                }
            }
            reach_marks(
                [&column[0][..], &column[1][..], &column[2][..]],
                level,
                marks,
            );
        }
        for (i, &mark) in marks.iter().enumerate() {
            if mark != 0.0 {
                out[bx0 + i - rx0] = exact(bx0 + i, y);
            }
        }
        // Ring pixels on the left or right image border.
        if rx0 == 0 {
            out[0] = exact(0, y);
        }
        if rx1 == width {
            out[rw - 1] = exact(width - 1, y);
        }
    }
    for y in y0..y1 {
        let r = y - ry0;
        for x in x0..x1 {
            let c = x - rx0;
            let value = values[r * rw + c];
            if value <= threshold {
                continue;
            }
            let is_max = (r - 1..=r + 1).all(|rr| {
                values[rr * rw + c - 1..=rr * rw + c + 1]
                    .iter()
                    .all(|&v| v <= value)
            });
            if is_max {
                emit(x, y, value);
            }
        }
    }
}

/// The derivative scale of [`response_map`] for `block_size`.
fn derivative_scale(block_size: u32) -> f32 {
    1.0f32 / (4.0 * (block_size * 255) as f32)
}

/// `cornerMinEigenVal(image, block_size, 3)` into `out` (row-major,
/// `width * height`).
pub fn corner_min_eigen_val(
    image: BorrowedLuma<'_>,
    block_size: u32,
    out: &mut Vec<f32>,
) -> EidosResult<()> {
    let mut scratch = ResponseScratch::default();
    response_map(
        &image,
        block_size,
        CornerMeasure::MinEigenValue,
        &mut scratch,
        Route::best(),
        out,
    )
    .map(|_| ())
}

/// `cornerHarris(image, block_size, 3, k)` into `out` (row-major).
pub fn corner_harris(
    image: BorrowedLuma<'_>,
    block_size: u32,
    k: f32,
    out: &mut Vec<f32>,
) -> EidosResult<()> {
    let mut scratch = ResponseScratch::default();
    response_map(
        &image,
        block_size,
        CornerMeasure::Harris { k },
        &mut scratch,
        Route::best(),
        out,
    )
    .map(|_| ())
}

pub(crate) fn validate_block_size(block_size: u32) -> EidosResult<()> {
    if block_size == 0 || block_size > MAX_BLOCK_SIZE {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "corner block size must be in 1..=31",
        });
    }
    Ok(())
}

/// The response map of `image` into `out`; returns the backend that wrote
/// most of it.
#[allow(unused_variables)]
pub(crate) fn response_map(
    image: &BorrowedLuma<'_>,
    block_size: u32,
    measure: CornerMeasure,
    scratch: &mut ResponseScratch,
    route: Route,
    out: &mut Vec<f32>,
) -> EidosResult<CvBackendKind> {
    validate_block_size(block_size)?;
    #[cfg(all(target_pointer_width = "32", not(target_os = "linux")))]
    {
        return Ok(f32_path::response_map_f32(
            image,
            block_size,
            measure,
            &mut scratch.f32,
            out,
        ));
    }
    #[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
    {
        let scale = derivative_scale(block_size);
        let height = image.height();
        let products = |y: usize, out: [&mut [f32]; 3]| {
            let rows = [
                image.line(reflect101(y as isize - 1, height)),
                image.line(y),
                image.line(reflect101(y as isize + 1, height)),
            ];
            cov_row(rows, scale, out, route);
        };
        Ok(response_rows(
            (image.width(), height),
            block_size,
            measure,
            scratch,
            route,
            out,
            products,
        ))
    }
}

/// The response map of `image` streamed a row at a time: row `y` goes into
/// slot `y % ring_rows` of `ring` (`ring_rows` rows of the image's width),
/// and `on_row(y, ring)` runs after it is written. The values are
/// [`response_map`]'s, bit for bit; a caller that needs only a few rows at a
/// time holds those instead of the whole map.
#[allow(unused_variables)]
pub(crate) fn response_map_rows(
    image: &BorrowedLuma<'_>,
    block_size: u32,
    measure: CornerMeasure,
    scratch: &mut ResponseScratch,
    route: Route,
    (ring, ring_rows): (&mut [f32], usize),
    on_row: impl FnMut(usize, &[f32]),
) -> EidosResult<CvBackendKind> {
    validate_block_size(block_size)?;
    #[cfg(all(target_pointer_width = "32", not(target_os = "linux")))]
    {
        return Ok(f32_path::response_ring_f32(
            image,
            block_size,
            measure,
            &mut scratch.f32,
            (ring, ring_rows),
            on_row,
        ));
    }
    #[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
    {
        let scale = derivative_scale(block_size);
        let height = image.height();
        let products = |y: usize, out: [&mut [f32]; 3]| {
            let rows = [
                image.line(reflect101(y as isize - 1, height)),
                image.line(y),
                image.line(reflect101(y as isize + 1, height)),
            ];
            cov_row(rows, scale, out, route);
        };
        Ok(response_ring(
            (image.width(), height),
            block_size,
            measure,
            scratch,
            route,
            (ring, ring_rows),
            products,
            on_row,
        ))
    }
}

/// The response map of the image whose derivative products are
/// `products(y, out)` (row `y` into `out`'s three slices of the image's
/// width), into `out`.
#[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
fn response_rows(
    (width, height): (usize, usize),
    block_size: u32,
    measure: CornerMeasure,
    scratch: &mut ResponseScratch,
    route: Route,
    out: &mut Vec<f32>,
    products: impl FnMut(usize, [&mut [f32]; 3]),
) -> CvBackendKind {
    out.clear();
    out.resize(width * height, 0.0);
    response_ring(
        (width, height),
        block_size,
        measure,
        scratch,
        route,
        (out, height),
        products,
        |_, _| {},
    )
}

/// [`response_rows`] into a ring of `ring_rows` rows (row `y` in slot
/// `y % ring_rows`), calling `on_row(y, ring)` after each row.
#[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
#[allow(clippy::too_many_arguments)]
fn response_ring(
    (width, height): (usize, usize),
    block_size: u32,
    measure: CornerMeasure,
    scratch: &mut ResponseScratch,
    route: Route,
    (out, ring_rows): (&mut [f32], usize),
    mut products: impl FnMut(usize, [&mut [f32]; 3]),
    mut on_row: impl FnMut(usize, &[f32]),
) -> CvBackendKind {
    let bs = block_size as usize;
    let radius = bs / 2;
    let ext = width + 2 * radius;
    let direct_bs3 = bs == 3 && has_direct_bs3(route);
    for channel in 0..3 {
        scratch.cov[channel].clear();
        scratch.cov[channel].resize(ext, 0.0);
        scratch.row_sums[channel].clear();
        scratch.row_sums[channel].resize(bs * width, 0.0);
        if !direct_bs3 {
            scratch.column_sums[channel].clear();
            scratch.column_sums[channel].resize(width, 0.0);
        }
    }
    // Sequence index `i` is image row `i - radius` (OpenCV's anchor
    // `ksize / 2`): rows -radius .. bs - 1 - radius prime the column sums
    // (OpenCV's `ColumnSum` adds the first `ksize - 1` rows before any
    // output).
    for i in 0..bs - 1 {
        let y = reflect101(i as isize - radius as isize, height);
        sum_cov_row(y, i, width, bs, radius, scratch, &mut products);
        if !direct_bs3 {
            for channel in 0..3 {
                let (sums, rows) = (
                    &mut scratch.column_sums[channel],
                    &scratch.row_sums[channel],
                );
                for (sum, &value) in sums.iter_mut().zip(&rows[i * width..(i + 1) * width]) {
                    *sum += value;
                }
            }
        }
    }
    let mut output_vector = 0usize;
    let mut output_backend = CvBackendKind::Scalar;
    for y in 0..height {
        // The ring holds rows y - radius ..= y + bs - 1 - radius; the last
        // is new (sequence index y + bs - 1), y - radius (index y) leaves
        // after.
        let slot = (y + bs - 1) % bs;
        let cov_y = reflect101((y + bs - 1) as isize - radius as isize, height);
        sum_cov_row(cov_y, slot, width, bs, radius, scratch, &mut products);
        let ring_y = y % ring_rows;
        let dst = &mut out[ring_y * width..(ring_y + 1) * width];
        let (done, kind) = if direct_bs3 {
            let s0 = y % 3;
            let s1 = (y + 1) % 3;
            let s2 = (y + 2) % 3;
            let row_sums = &scratch.row_sums;
            let r0 = [0, 1, 2].map(|c| &row_sums[c][s0 * width..(s0 + 1) * width]);
            let r1 = [0, 1, 2].map(|c| &row_sums[c][s1 * width..(s1 + 1) * width]);
            let r2 = [0, 1, 2].map(|c| &row_sums[c][s2 * width..(s2 + 1) * width]);
            column_response_bs3(r0, r1, r2, measure, dst, route)
        } else {
            let oldest = y % bs;
            let ResponseScratch {
                row_sums,
                column_sums,
                ..
            } = scratch;
            let added = [0, 1, 2].map(|c| &row_sums[c][slot * width..(slot + 1) * width]);
            let removed = [0, 1, 2].map(|c| &row_sums[c][oldest * width..(oldest + 1) * width]);
            let [s0, s1, s2] = column_sums;
            column_response(
                [&mut s0[..], &mut s1[..], &mut s2[..]],
                added,
                removed,
                measure,
                dst,
                route,
            )
        };
        if done > 0 {
            output_vector += done;
            output_backend = kind;
        }
        on_row(y, out);
    }
    let pixels = width * height;
    route::note(output_backend, output_vector);
    route::note(CvBackendKind::Scalar, pixels - output_vector);
    if output_vector * 2 > pixels {
        output_backend
    } else {
        CvBackendKind::Scalar
    }
}

/// The products of image row `y` summed along the row into ring slot
/// `slot`: columns `x - radius ..= x - radius + bs - 1`, as the rows.
#[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
fn sum_cov_row(
    y: usize,
    slot: usize,
    width: usize,
    bs: usize,
    radius: usize,
    scratch: &mut ResponseScratch,
    products: &mut impl FnMut(usize, [&mut [f32]; 3]),
) {
    let ResponseScratch { cov, row_sums, .. } = scratch;
    {
        let [cxx, cxy, cyy] = cov;
        products(
            y,
            [
                &mut cxx[radius..radius + width],
                &mut cxy[radius..radius + width],
                &mut cyy[radius..radius + width],
            ],
        );
    }
    for row in cov.iter_mut() {
        reflect_borders(row, width, radius);
    }
    let [sxx, sxy, syy] = row_sums;
    let range = slot * width..(slot + 1) * width;
    row_sums3(
        [&cov[0], &cov[1], &cov[2]],
        bs,
        [
            &mut sxx[range.clone()],
            &mut sxy[range.clone()],
            &mut syy[range],
        ],
    );
}

/// Fills the `radius` reflected columns on both sides of a cov row whose
/// interior `radius..radius + width` is written.
#[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
fn reflect_borders(row: &mut [f32], width: usize, radius: usize) {
    for i in 1..=radius {
        row[radius - i] = row[radius + reflect101(-(i as isize), width)];
        row[radius + width - 1 + i] = row[radius + reflect101((width - 1 + i) as isize, width)];
    }
}

#[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
fn has_direct_bs3(route: Route) -> bool {
    match route {
        Route::Scalar => true,
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        Route::X86 => true,
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        Route::Neon => true,
        #[allow(unreachable_patterns)]
        _ => false,
    }
}

/// OpenCV's `RowSum<float, double>` of the three product rows: a running
/// sum along each row. For `bs == 3` every 3-tap sum of Sobel products is
/// exact in `f64` regardless of order, so the row computes `(e[x] + e[x+1]) + e[x+2]`
/// directly in a single data-parallel pass with no serial dependency chain.
/// For larger blocks, each sum is kept as one dependent chain of `f64` adds
/// in OpenCV's order with vectorized entering-minus-leaving differences.
#[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
fn row_sums3(ext: [&[f32]; 3], bs: usize, dst: [&mut [f64]; 3]) {
    let [d0, d1, d2] = dst;
    let n = d0.len().min(d1.len()).min(d2.len());
    let (d0, d1, d2) = (&mut d0[..n], &mut d1[..n], &mut d2[..n]);
    if bs == 3 {
        for (e, d) in ext.iter().zip([d0, d1, d2]) {
            #[cfg(all(feature = "x86", target_arch = "x86_64"))]
            let done = x86_sums::row_sums_bs3(e, d);
            #[cfg(all(feature = "neon", target_arch = "aarch64"))]
            let done = neon::row_sums_bs3(e, d);
            #[cfg(not(any(
                all(feature = "x86", target_arch = "x86_64"),
                all(feature = "neon", target_arch = "aarch64")
            )))]
            let done = 0;
            for i in done..n {
                d[i] = (f64::from(e[i]) + f64::from(e[i + 1])) + f64::from(e[i + 2]);
            }
        }
        return;
    }
    // On ARMv7 with NEON detected (`EIDOS_ARMV7_NEON=0` keeps this code),
    // the VFP kernel runs the same chains with the differences fused in.
    #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
    if armv7::row_sums3(ext, bs, [&mut *d0, &mut *d1, &mut *d2]) {
        return;
    }
    for (e, d) in ext.iter().zip([&mut *d0, &mut *d1, &mut *d2]) {
        let mut s = 0.0f64;
        for &v in &e[..bs] {
            s += f64::from(v);
        }
        d[0] = s;
        let (leaving, entering) = (&e[..n - 1], &e[bs..n - 1 + bs]);
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        let done = rvv::widen_differences(leaving, entering, &mut d[1..]);
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        let done = neon::widen_differences(leaving, entering, &mut d[1..]);
        #[cfg(not(any(
            all(feature = "rvv", target_arch = "riscv64"),
            all(feature = "neon", target_arch = "aarch64")
        )))]
        let done = 0;
        #[cfg(all(feature = "x86", target_arch = "x86_64"))]
        let done = done + x86_sums::widen_differences(leaving, entering, &mut d[1 + done..]);
        let (leaving, entering) = (&leaving[done..], &entering[done..]);
        for ((d, &l), &r) in d[1 + done..].iter_mut().zip(leaving).zip(entering) {
            *d = f64::from(r) - f64::from(l);
        }
    }
    let mut s = [d0[0], d1[0], d2[0]];
    for x in 1..n {
        s[0] += d0[x];
        s[1] += d1[x];
        s[2] += d2[x];
        d0[x] = s[0];
        d1[x] = s[1];
        d2[x] = s[2];
    }
}

/// Derivative products of the centre row of `rows` (above, centre, below;
/// already reflected) through `route`'s kernel: the vector kernels write
/// the interior columns `1..end`, the scalar kernel the rest.
fn cov_row(rows: [&[u8]; 3], scale: f32, outputs: [&mut [f32]; 3], route: Route) {
    let [cxx, cxy, cyy] = outputs;
    let end = match route {
        Route::Scalar => 1,
        #[cfg(feature = "simd")]
        Route::Simd => simd::cov_row(rows, scale, [&mut *cxx, &mut *cxy, &mut *cyy]),
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        Route::Rvv => rvv::cov_row(rows, scale, [&mut *cxx, &mut *cxy, &mut *cyy]),
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        Route::X86 => x86::cov_row(rows, scale, [&mut *cxx, &mut *cxy, &mut *cyy]),
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        Route::Neon => neon::cov_row(rows, scale, [&mut *cxx, &mut *cxy, &mut *cyy]),
        #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
        Route::Armv7 if armv7::available() => {
            armv7::cov_row(rows, scale, [&mut *cxx, &mut *cxy, &mut *cyy])
        }
        #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
        Route::Armv7 => {
            return cov_row(rows, scale, [cxx, cxy, cyy], Route::armv7_fallback());
        }
    };
    cov_row_scalar(rows, scale, 0..1, [&mut *cxx, &mut *cxy, &mut *cyy]);
    cov_row_scalar(rows, scale, end.max(1)..rows[1].len(), [cxx, cxy, cyy]);
}

/// The derivative products of the pixels `columns` of the centre row.
pub(crate) fn cov_row_scalar(
    rows: [&[u8]; 3],
    scale: f32,
    columns: core::ops::Range<usize>,
    outputs: [&mut [f32]; 3],
) {
    let width = rows[1].len();
    let s1 = scale;
    let s2 = scale * 2.0;
    let [cxx, cxy, cyy] = outputs;
    // The interior columns (both neighbours inside the row) as one
    // straight-line loop the compiler can vectorize; the same arithmetic.
    let (lo, hi) = (
        columns.start.max(1),
        columns.end.min(width.saturating_sub(1)),
    );
    if lo < hi {
        let n = hi - lo;
        fn window(row: &[u8], lo: usize, hi: usize) -> (&[u8], &[u8], &[u8]) {
            (&row[lo - 1..hi - 1], &row[lo..hi], &row[lo + 1..hi + 1])
        }
        let (above, centre, below) = (
            window(rows[0], lo, hi),
            window(rows[1], lo, hi),
            window(rows[2], lo, hi),
        );
        let (cxx, cxy, cyy) = (&mut cxx[lo..hi], &mut cxy[lo..hi], &mut cyy[lo..hi]);
        for i in 0..n {
            let diff = |row: (&[u8], &[u8], &[u8])| i32::from(row.2[i]) - i32::from(row.0[i]);
            let scaled = |row: (&[u8], &[u8], &[u8])| {
                (f32::from(row.0[i]) * s1 + f32::from(row.1[i]) * s2) + f32::from(row.2[i]) * s1
            };
            let dx = (diff(above) + diff(below)) as f32 * s1 + diff(centre) as f32 * s2;
            let dy = scaled(below) - scaled(above);
            cxx[i] = dx * dx;
            cxy[i] = dx * dy;
            cyy[i] = dy * dy;
        }
    }
    for x in columns.filter(|&x| x < lo || x >= hi) {
        let (l, r) = if x > 0 && x + 1 < width {
            (x - 1, x + 1)
        } else {
            (
                reflect101(x as isize - 1, width),
                reflect101(x as isize + 1, width),
            )
        };
        let diff = |row: &[u8]| i32::from(row[r]) - i32::from(row[l]);
        let scaled =
            |row: &[u8]| (f32::from(row[l]) * s1 + f32::from(row[x]) * s2) + f32::from(row[r]) * s1;
        let dx = (diff(rows[0]) + diff(rows[2])) as f32 * s1 + diff(rows[1]) as f32 * s2;
        let dy = scaled(rows[2]) - scaled(rows[0]);
        cxx[x] = dx * dx;
        cxy[x] = dx * dy;
        cyy[x] = dy * dy;
    }
}

/// One output row: the column sums gain the newest row sums, give the
/// response, then lose the oldest (OpenCV's `ColumnSum` order).
#[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
fn column_response(
    sums: [&mut [f64]; 3],
    added: [&[f64]; 3],
    removed: [&[f64]; 3],
    measure: CornerMeasure,
    dst: &mut [f32],
    route: Route,
) -> (usize, CvBackendKind) {
    let [s0, s1, s2] = sums;
    let (done, backend) = match route {
        Route::Scalar => (0, CvBackendKind::Scalar),
        #[cfg(feature = "simd")]
        Route::Simd => (
            simd::column_response([&mut *s0, &mut *s1, &mut *s2], added, removed, measure, dst),
            route::portable_simd_backend(),
        ),
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        Route::Rvv => (
            rvv::column_response([&mut *s0, &mut *s1, &mut *s2], added, removed, measure, dst),
            CvBackendKind::Rvv,
        ),
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        Route::X86 => {
            x86::column_response([&mut *s0, &mut *s1, &mut *s2], added, removed, measure, dst)
        }
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        Route::Neon => (
            neon::column_response([&mut *s0, &mut *s1, &mut *s2], added, removed, measure, dst),
            CvBackendKind::Neon,
        ),
        #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
        Route::Armv7 if armv7::available() => (
            armv7::column_response([&mut *s0, &mut *s1, &mut *s2], added, removed, measure, dst),
            CvBackendKind::NeonArmv7,
        ),
        #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
        Route::Armv7 => {
            return column_response(
                [s0, s1, s2],
                added,
                removed,
                measure,
                dst,
                Route::armv7_fallback(),
            );
        }
    };
    column_response_scalar([s0, s1, s2], added, removed, measure, dst, done);
    (done, backend)
}

#[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
pub(crate) fn column_response_scalar(
    sums: [&mut [f64]; 3],
    added: [&[f64]; 3],
    removed: [&[f64]; 3],
    measure: CornerMeasure,
    dst: &mut [f32],
    start: usize,
) {
    let [sxx, sxy, syy] = sums;
    for x in start..dst.len() {
        let a = sxx[x] + added[0][x];
        let b = sxy[x] + added[1][x];
        let c = syy[x] + added[2][x];
        dst[x] = respond(a as f32, b as f32, c as f32, measure);
        sxx[x] = a - removed[0][x];
        sxy[x] = b - removed[1][x];
        syy[x] = c - removed[2][x];
    }
}

/// Direct 3-row vertical sum and response for `block_size == 3`.
#[cfg(not(all(target_pointer_width = "32", not(target_os = "linux"))))]
fn column_response_bs3(
    r0: [&[f64]; 3],
    r1: [&[f64]; 3],
    r2: [&[f64]; 3],
    measure: CornerMeasure,
    dst: &mut [f32],
    route: Route,
) -> (usize, CvBackendKind) {
    let (done, backend) = match route {
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        Route::X86 => x86::column_response_bs3(r0, r1, r2, measure, dst),
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        Route::Neon => (
            neon::column_response_bs3(r0, r1, r2, measure, dst),
            CvBackendKind::Neon,
        ),
        _ => (0, CvBackendKind::Scalar),
    };
    for x in done..dst.len() {
        let a = (r0[0][x] + r1[0][x]) + r2[0][x];
        let b = (r0[1][x] + r1[1][x]) + r2[1][x];
        let c = (r0[2][x] + r1[2][x]) + r2[2][x];
        dst[x] = respond(a as f32, b as f32, c as f32, measure);
    }
    (done, backend)
}

/// [`respond`] on 4 lanes (the vector kernels' tail of `f64` sums).
#[allow(dead_code)]
#[inline]
pub(crate) fn respond_lanes(
    a: [f32; 4],
    b: [f32; 4],
    c: [f32; 4],
    measure: CornerMeasure,
) -> [f32; 4] {
    core::array::from_fn(|i| respond(a[i], b[i], c[i], measure))
}

#[inline]
pub(crate) fn respond(a: f32, b: f32, c: f32, measure: CornerMeasure) -> f32 {
    match measure {
        CornerMeasure::MinEigenValue => {
            let a = a * 0.5;
            let c = c * 0.5;
            let t = a - c;
            (a + c) - (t * t + b * b).sqrt()
        }
        CornerMeasure::Harris { k } => {
            let ac = a + c;
            (a * c - b * b) - k * ac * ac
        }
    }
}
