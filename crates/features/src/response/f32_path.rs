//! Pure integer-box-sum + `f32` corner response path for 32-bit targets
//! without hardware `f64` (e.g. RV32IMAFC / Cortex-M4F / Xtensa).
//!
//! Sobel 3x3 derivatives on `u8` pixels are exact integers in `-1020..=1020`,
//! so their products lie in `-1_040_400..=1_040_400`. Over any block up to
//! [`super::MAX_BLOCK_SIZE`] (`31 x 31 = 961` pixels), the exact box sum is at
//! most `999_824_400 < i32::MAX / 2`. Running sums in `i32` therefore have
//! zero rounding drift, half the scratch RAM of `f64`, and zero soft-float
//! overhead; only the final scaled response uses hardware `f32`.

use alloc::vec::Vec;
use eidos_core::CvBackendKind;
use eidos_frame::BorrowedLuma;

use super::{CornerMeasure, respond};
use crate::image::reflect101;

#[derive(Debug, Default)]
pub(crate) struct F32ResponseScratch {
    cov: [Vec<i32>; 3],
    row_sums: [Vec<i32>; 3],
    column_sums: [Vec<i32>; 3],
}

/// Pure `i32`/`f32` equivalent of [`super::response_map`] into `out`.
#[cfg(any(test, all(target_pointer_width = "32", not(target_os = "linux"))))]
pub(crate) fn response_map_f32(
    image: &BorrowedLuma<'_>,
    block_size: u32,
    measure: CornerMeasure,
    scratch: &mut F32ResponseScratch,
    out: &mut Vec<f32>,
) -> CvBackendKind {
    let (width, height) = (image.width(), image.height());
    out.clear();
    out.resize(width * height, 0.0);
    response_ring_f32(
        image,
        block_size,
        measure,
        scratch,
        (out, height),
        |_, _| {},
    )
}

/// Pure `i32`/`f32` equivalent of [`super::response_map_rows`], streaming into
/// a ring buffer of `ring_rows` rows.
pub(crate) fn response_ring_f32(
    image: &BorrowedLuma<'_>,
    block_size: u32,
    measure: CornerMeasure,
    scratch: &mut F32ResponseScratch,
    (out, ring_rows): (&mut [f32], usize),
    mut on_row: impl FnMut(usize, &[f32]),
) -> CvBackendKind {
    let (width, height) = (image.width(), image.height());
    let bs = block_size as usize;
    let radius = bs / 2;
    let ext = width + 2 * radius;
    let scale = 1.0f32 / (4.0 * (block_size * 255) as f32);
    let scale_sq = scale * scale;

    for channel in 0..3 {
        scratch.cov[channel].clear();
        scratch.cov[channel].resize(ext, 0);
        scratch.row_sums[channel].clear();
        scratch.row_sums[channel].resize(bs * width, 0);
        if bs != 3 {
            scratch.column_sums[channel].clear();
            scratch.column_sums[channel].resize(width, 0);
        }
    }

    for i in 0..bs - 1 {
        let y = reflect101(i as isize - radius as isize, height);
        sum_cov_row_i32(image, y, i, width, bs, radius, scratch);
        if bs != 3 {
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

    for y in 0..height {
        let slot = (y + bs - 1) % bs;
        let cov_y = reflect101((y + bs - 1) as isize - radius as isize, height);
        sum_cov_row_i32(image, cov_y, slot, width, bs, radius, scratch);
        let ring_y = y % ring_rows;
        let dst = &mut out[ring_y * width..(ring_y + 1) * width];
        if bs == 3 {
            let s0 = y % 3;
            let s1 = (y + 1) % 3;
            let s2 = (y + 2) % 3;
            let rs = &scratch.row_sums;
            let r0 = [0, 1, 2].map(|c| &rs[c][s0 * width..(s0 + 1) * width]);
            let r1 = [0, 1, 2].map(|c| &rs[c][s1 * width..(s1 + 1) * width]);
            let r2 = [0, 1, 2].map(|c| &rs[c][s2 * width..(s2 + 1) * width]);
            for x in 0..width {
                let a = (r0[0][x] + r1[0][x] + r2[0][x]) as f32 * scale_sq;
                let b = (r0[1][x] + r1[1][x] + r2[1][x]) as f32 * scale_sq;
                let c = (r0[2][x] + r1[2][x] + r2[2][x]) as f32 * scale_sq;
                dst[x] = respond(a, b, c, measure);
            }
        } else {
            let oldest = y % bs;
            let F32ResponseScratch {
                row_sums,
                column_sums,
                ..
            } = scratch;
            let added = [0, 1, 2].map(|c| &row_sums[c][slot * width..(slot + 1) * width]);
            let removed = [0, 1, 2].map(|c| &row_sums[c][oldest * width..(oldest + 1) * width]);
            let [sxx, sxy, syy] = column_sums;
            for x in 0..width {
                let a_i = sxx[x] + added[0][x];
                let b_i = sxy[x] + added[1][x];
                let c_i = syy[x] + added[2][x];
                dst[x] = respond(
                    a_i as f32 * scale_sq,
                    b_i as f32 * scale_sq,
                    c_i as f32 * scale_sq,
                    measure,
                );
                sxx[x] = a_i - removed[0][x];
                sxy[x] = b_i - removed[1][x];
                syy[x] = c_i - removed[2][x];
            }
        }
        on_row(y, out);
    }
    CvBackendKind::Scalar
}

fn sum_cov_row_i32(
    image: &BorrowedLuma<'_>,
    y: usize,
    slot: usize,
    width: usize,
    bs: usize,
    radius: usize,
    scratch: &mut F32ResponseScratch,
) {
    let height = image.height();
    let rows = [
        image.line(reflect101(y as isize - 1, height)),
        image.line(y),
        image.line(reflect101(y as isize + 1, height)),
    ];
    let F32ResponseScratch { cov, row_sums, .. } = scratch;
    {
        let [cxx, cxy, cyy] = cov;
        cov_row_i32(
            rows,
            [
                &mut cxx[radius..radius + width],
                &mut cxy[radius..radius + width],
                &mut cyy[radius..radius + width],
            ],
        );
    }
    for row in cov.iter_mut() {
        for i in 1..=radius {
            row[radius - i] = row[radius + reflect101(-(i as isize), width)];
            row[radius + width - 1 + i] = row[radius + reflect101((width - 1 + i) as isize, width)];
        }
    }
    let [sxx, sxy, syy] = row_sums;
    let range = slot * width..(slot + 1) * width;
    row_sums3_i32(
        [&cov[0], &cov[1], &cov[2]],
        bs,
        [
            &mut sxx[range.clone()],
            &mut sxy[range.clone()],
            &mut syy[range],
        ],
    );
}

fn cov_row_i32(rows: [&[u8]; 3], outputs: [&mut [i32]; 3]) {
    let width = rows[1].len();
    let [cxx, cxy, cyy] = outputs;
    if width >= 3 {
        let n = width - 2;
        let (a0, a1, a2) = (&rows[0][..n], &rows[0][1..n + 1], &rows[0][2..n + 2]);
        let (m0, m2) = (&rows[1][..n], &rows[1][2..n + 2]);
        let (b0, b1, b2) = (&rows[2][..n], &rows[2][1..n + 1], &rows[2][2..n + 2]);
        let (oxx, oxy, oyy) = (
            &mut cxx[1..width - 1],
            &mut cxy[1..width - 1],
            &mut cyy[1..width - 1],
        );
        for i in 0..n {
            let da = i32::from(a2[i]) - i32::from(a0[i]);
            let dm = i32::from(m2[i]) - i32::from(m0[i]);
            let db = i32::from(b2[i]) - i32::from(b0[i]);
            let dx = da + db + 2 * dm;
            let sa = i32::from(a0[i]) + 2 * i32::from(a1[i]) + i32::from(a2[i]);
            let sb = i32::from(b0[i]) + 2 * i32::from(b1[i]) + i32::from(b2[i]);
            let dy = sb - sa;
            oxx[i] = dx * dx;
            oxy[i] = dx * dy;
            oyy[i] = dy * dy;
        }
    }
    let borders = if width <= 1 {
        &[0usize][..width]
    } else {
        &[0usize, width - 1][..]
    };
    for &x in borders {
        let l = reflect101(x as isize - 1, width);
        let r = reflect101(x as isize + 1, width);
        let diff = |row: &[u8]| i32::from(row[r]) - i32::from(row[l]);
        let smooth = |row: &[u8]| i32::from(row[l]) + 2 * i32::from(row[x]) + i32::from(row[r]);
        let dx = diff(rows[0]) + diff(rows[2]) + 2 * diff(rows[1]);
        let dy = smooth(rows[2]) - smooth(rows[0]);
        cxx[x] = dx * dx;
        cxy[x] = dx * dy;
        cyy[x] = dy * dy;
    }
}

fn row_sums3_i32(ext: [&[i32]; 3], bs: usize, dst: [&mut [i32]; 3]) {
    let [d0, d1, d2] = dst;
    let n = d0.len().min(d1.len()).min(d2.len());
    let (d0, d1, d2) = (&mut d0[..n], &mut d1[..n], &mut d2[..n]);
    if bs == 3 {
        for (e, d) in ext.iter().zip([d0, d1, d2]) {
            for i in 0..n {
                d[i] = e[i] + e[i + 1] + e[i + 2];
            }
        }
        return;
    }
    for (e, d) in ext.iter().zip([d0, d1, d2]) {
        let mut s = 0i32;
        for &v in &e[..bs] {
            s += v;
        }
        d[0] = s;
        for x in 1..n {
            s += e[x - 1 + bs] - e[x - 1];
            d[x] = s;
        }
    }
}
