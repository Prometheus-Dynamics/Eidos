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
use crate::route::{self, Route};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{CvBackendKind, EidosError};

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
#[cfg(feature = "simd")]
mod simd;
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
mod x86;

/// Largest block size: keeps the `f64` box sums exact.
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

/// `cornerMinEigenVal(image, block_size, 3)` into `out` (row-major,
/// `width * height`).
pub fn corner_min_eigen_val(
    image: BorrowedLuma<'_>,
    block_size: u32,
    out: &mut Vec<f32>,
) -> EidosResult<()> {
    let mut scratch = ResponseScratch::default();
    response_map(
        image,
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
        image,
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
pub(crate) fn response_map(
    image: BorrowedLuma<'_>,
    block_size: u32,
    measure: CornerMeasure,
    scratch: &mut ResponseScratch,
    route: Route,
    out: &mut Vec<f32>,
) -> EidosResult<CvBackendKind> {
    validate_block_size(block_size)?;
    let (width, height) = (image.width(), image.height());
    let bs = block_size as usize;
    let radius = bs / 2;
    let scale = (1.0 / (4.0 * f64::from(block_size) * 255.0)) as f32;
    out.clear();
    out.resize(width * height, 0.0);
    let ext = width + 2 * radius;
    for channel in 0..3 {
        scratch.cov[channel].clear();
        scratch.cov[channel].resize(ext, 0.0);
        scratch.row_sums[channel].clear();
        scratch.row_sums[channel].resize(bs * width, 0.0);
        scratch.column_sums[channel].clear();
        scratch.column_sums[channel].resize(width, 0.0);
    }
    // Rows -radius .. bs - 1 - radius prime the column sums (OpenCV's
    // `ColumnSum` adds the first `ksize - 1` rows before any output).
    for i in 0..bs - 1 {
        sum_cov_row(
            image,
            i as isize - radius as isize,
            i,
            scale,
            radius,
            scratch,
            route,
        );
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
    let mut output_vector = 0usize;
    let mut output_backend = CvBackendKind::Scalar;
    for y in 0..height {
        // The ring holds rows y - radius ..= y + radius; y + radius is new
        // (sequence index y + bs - 1), y - radius (index y) leaves after.
        let slot = (y + bs - 1) % bs;
        sum_cov_row(
            image,
            (y + radius) as isize,
            slot,
            scale,
            radius,
            scratch,
            route,
        );
        let oldest = y % bs;
        let ResponseScratch {
            row_sums,
            column_sums,
            ..
        } = scratch;
        let added = [0, 1, 2].map(|c| &row_sums[c][slot * width..(slot + 1) * width]);
        let removed = [0, 1, 2].map(|c| &row_sums[c][oldest * width..(oldest + 1) * width]);
        let [s0, s1, s2] = column_sums;
        let dst = &mut out[y * width..(y + 1) * width];
        let (done, kind) = column_response(
            [&mut s0[..], &mut s1[..], &mut s2[..]],
            added,
            removed,
            measure,
            dst,
            route,
        );
        if done > 0 {
            output_vector += done;
            output_backend = kind;
        }
    }
    let pixels = width * height;
    route::note(output_backend, output_vector);
    route::note(CvBackendKind::Scalar, pixels - output_vector);
    Ok(if output_vector * 2 > pixels {
        output_backend
    } else {
        CvBackendKind::Scalar
    })
}

/// The products of cov row `cov_y` (reflected into the image) summed along
/// the row into ring slot `slot`.
fn sum_cov_row(
    image: BorrowedLuma<'_>,
    cov_y: isize,
    slot: usize,
    scale: f32,
    radius: usize,
    scratch: &mut ResponseScratch,
    route: Route,
) {
    let (width, height) = (image.width(), image.height());
    let y = reflect101(cov_y, height);
    let rows = [
        image.line(reflect101(y as isize - 1, height)),
        image.line(y),
        image.line(reflect101(y as isize + 1, height)),
    ];
    let ResponseScratch { cov, row_sums, .. } = scratch;
    {
        let [cxx, cxy, cyy] = cov;
        cov_row(
            rows,
            scale,
            [
                &mut cxx[radius..radius + width],
                &mut cxy[radius..radius + width],
                &mut cyy[radius..radius + width],
            ],
            route,
        );
    }
    let bs = 2 * radius + 1;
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
fn reflect_borders(row: &mut [f32], width: usize, radius: usize) {
    for i in 1..=radius {
        row[radius - i] = row[radius + reflect101(-(i as isize), width)];
        row[radius + width - 1 + i] = row[radius + reflect101((width - 1 + i) as isize, width)];
    }
}

/// OpenCV's `RowSum<float, double>` of the three product rows: a running
/// sum along each row. Each sum is one dependent chain of `f64` adds, kept
/// in OpenCV's order; the three run in one loop so their chains overlap.
fn row_sums3(ext: [&[f32]; 3], bs: usize, dst: [&mut [f64]; 3]) {
    let [d0, d1, d2] = dst;
    let n = d0.len().min(d1.len()).min(d2.len());
    let [e0, e1, e2] = ext;
    let mut s = [0.0f64; 3];
    for i in 0..bs {
        s[0] += f64::from(e0[i]);
        s[1] += f64::from(e1[i]);
        s[2] += f64::from(e2[i]);
    }
    d0[0] = s[0];
    d1[0] = s[1];
    d2[0] = s[2];
    let (e0, e1, e2) = (&e0[..n - 1 + bs], &e1[..n - 1 + bs], &e2[..n - 1 + bs]);
    for x in 0..n - 1 {
        s[0] += f64::from(e0[x + bs]) - f64::from(e0[x]);
        s[1] += f64::from(e1[x + bs]) - f64::from(e1[x]);
        s[2] += f64::from(e2[x + bs]) - f64::from(e2[x]);
        d0[x + 1] = s[0];
        d1[x + 1] = s[1];
        d2[x + 1] = s[2];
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
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        Route::X86 => x86::cov_row(rows, scale, [&mut *cxx, &mut *cxy, &mut *cyy]),
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        Route::Neon => neon::cov_row(rows, scale, [&mut *cxx, &mut *cxy, &mut *cyy]),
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
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        Route::X86 => {
            x86::column_response([&mut *s0, &mut *s1, &mut *s2], added, removed, measure, dst)
        }
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        Route::Neon => (
            neon::column_response([&mut *s0, &mut *s1, &mut *s2], added, removed, measure, dst),
            CvBackendKind::Neon,
        ),
    };
    column_response_scalar([s0, s1, s2], added, removed, measure, dst, done);
    (done, backend)
}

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
