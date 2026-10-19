//! The ORB scale pyramid, with OpenCV `ORB` semantics:
//!
//! - level `l` is `round(size / scale_factor^l)` (both rounded half to
//!   even in `f32`, as `cvRound`), resized from level `l - 1` with OpenCV's
//!   bit-exact bilinear resize (`INTER_LINEAR_EXACT`: 8-bit fixed-point
//!   weights, 16-bit fixed-point accumulation) and reproduced bit for bit;
//! - every level is padded with `border` reflected pixels
//!   (`BORDER_REFLECT_101`), so the detectors and descriptors near a level's
//!   edge read what OpenCV's pyramid buffer holds there;
//! - the descriptor copy of each level is smoothed with a 7x7 Gaussian of
//!   sigma 2 in `f32` (OpenCV's `GaussianBlur` on a pyramid ROI, which takes
//!   the floating-point separable filter): row taps summed left to right,
//!   then the column as `k0 c + k1 (u1 + d1) + ...`, rounded half to even.
//!   The padding stays unsmoothed, as in OpenCV.

use alloc::vec::Vec;

use crate::GreyImage;
use crate::image::{reflect101, round_even};
use crate::route::{self, Route};
use eidos_core::CvBackendKind;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
#[cfg(feature = "simd")]
mod simd;
#[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
mod x86;

/// `getGaussianKernel(7, 2, CV_32F)`, bit for bit.
pub(crate) const GAUSSIAN_7: [f32; 7] = [
    f32::from_bits(0x3d8f_afb1),
    f32::from_bits(0x3e06_387e),
    f32::from_bits(0x3e43_4a39),
    f32::from_bits(0x3e5d_4ae0),
    f32::from_bits(0x3e43_4a39),
    f32::from_bits(0x3e06_387e),
    f32::from_bits(0x3d8f_afb1),
];

/// One level of the padded pyramid buffer.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Level {
    pub(crate) width: usize,
    pub(crate) height: usize,
    /// Start of the padded block in the buffers.
    offset: usize,
    /// Padded row length.
    pub(crate) stride: usize,
    /// `scale_factor^level` as `f32` (OpenCV's `getScale`).
    pub(crate) scale: f32,
}

/// The padded levels, their smoothed copies and the resize and blur buffers.
#[derive(Debug, Default)]
pub(crate) struct Pyramid {
    pub(crate) levels: Vec<Level>,
    pub(crate) border: usize,
    data: Vec<u8>,
    smoothed: Vec<u8>,
    resize: ResizeScratch,
    blur_rows: Vec<f32>,
}

#[derive(Debug, Default)]
struct ResizeScratch {
    x_offsets: Vec<u32>,
    x_weights: Vec<[u16; 2]>,
    y_offsets: Vec<u32>,
    y_weights: Vec<[u16; 2]>,
    /// One source-width row of the vertical pass (8.8 fixed point).
    column: Vec<u16>,
}

impl Pyramid {
    /// Builds `levels` levels of `image` with `border` padding.
    pub(crate) fn build(
        &mut self,
        image: GreyImage<'_>,
        levels: usize,
        scale_factor: f32,
        border: usize,
    ) {
        self.border = border;
        self.levels.clear();
        let mut offset = 0;
        for level in 0..levels {
            let scale = f64::from(scale_factor).powf(level as f64) as f32;
            let inv_scale = 1.0 / scale;
            let width = (image.width() as f32 * inv_scale).round_ties_even() as usize;
            let height = (image.height() as f32 * inv_scale).round_ties_even() as usize;
            let stride = width + 2 * border;
            self.levels.push(Level {
                width,
                height,
                offset,
                stride,
                scale,
            });
            offset += stride * (height + 2 * border);
        }
        self.data.clear();
        self.data.resize(offset, 0);
        for level in 0..levels {
            let info = self.levels[level];
            if info.width == 0 || info.height == 0 {
                continue;
            }
            if level == 0 {
                for y in 0..info.height {
                    let start = info.offset + (y + border) * info.stride + border;
                    self.data[start..start + info.width].copy_from_slice(image.row(y));
                }
            } else {
                let prev = self.levels[level - 1];
                let (before, after) = self.data.split_at_mut(info.offset);
                let src = interior(before, prev, border);
                let dst = &mut after[..info.stride * (info.height + 2 * border)];
                resize_linear_exact(
                    src,
                    dst,
                    border * info.stride + border,
                    info,
                    &mut self.resize,
                );
            }
            pad_reflect(&mut self.data[info.offset..], info, border);
        }
    }

    /// Level `level` without its padding.
    pub(crate) fn level(&self, level: usize) -> GreyImage<'_> {
        interior(&self.data, self.levels[level], self.border)
    }

    /// Level `level` with its padding.
    pub(crate) fn padded(&self, level: usize) -> PaddedView<'_> {
        padded(&self.data, self.levels[level], self.border)
    }

    /// The smoothed level `level` with its (unsmoothed) padding.
    pub(crate) fn smoothed_padded(&self, level: usize) -> PaddedView<'_> {
        padded(&self.smoothed, self.levels[level], self.border)
    }

    /// Smooths every level into the descriptor copy; returns the backend
    /// that wrote most smoothed pixels.
    pub(crate) fn smooth(&mut self, route: Route) -> CvBackendKind {
        // The smoothing writes every interior pixel; only the padding (which
        // stays unsmoothed, as in OpenCV) is copied.
        self.smoothed.resize(self.data.len(), 0);
        let border = self.border;
        for level in &self.levels {
            let (stride, rows) = (level.stride, level.height + 2 * border);
            let block = level.offset..level.offset + stride * rows;
            let (src, dst) = (&self.data[block.clone()], &mut self.smoothed[block]);
            for y in 0..rows {
                let row = y * stride..(y + 1) * stride;
                if y < border || y >= border + level.height || level.width == 0 {
                    dst[row.clone()].copy_from_slice(&src[row]);
                } else {
                    let (left, right) = (
                        row.start..row.start + border,
                        row.start + border + level.width..row.end,
                    );
                    dst[left.clone()].copy_from_slice(&src[left]);
                    dst[right.clone()].copy_from_slice(&src[right]);
                }
            }
        }
        let mut vector = 0usize;
        let mut total = 0usize;
        let mut backend = CvBackendKind::Scalar;
        for index in 0..self.levels.len() {
            let level = self.levels[index];
            if level.width == 0 || level.height == 0 {
                continue;
            }
            let (done, kind) = gaussian_7(
                &self.data[level.offset..],
                &mut self.smoothed[level.offset..],
                level,
                self.border,
                &mut self.blur_rows,
                route,
            );
            if done > 0 {
                backend = kind;
            }
            vector += done;
            total += level.width * level.height;
        }
        route::note(backend, vector);
        route::note(CvBackendKind::Scalar, total - vector);
        if vector * 2 > total {
            backend
        } else {
            CvBackendKind::Scalar
        }
    }
}

/// A padded level read with signed coordinates (the padding is `border`
/// pixels on every side).
#[derive(Clone, Copy, Debug)]
pub(crate) struct PaddedView<'a> {
    data: &'a [u8],
    origin: usize,
    stride: usize,
}

impl PaddedView<'_> {
    #[inline]
    pub(crate) fn at(&self, x: isize, y: isize) -> u8 {
        self.data[(self.origin as isize + y * self.stride as isize + x) as usize]
    }

    /// The offset of `(x, y)` from the origin.
    #[inline]
    pub(crate) fn stride(&self) -> isize {
        self.stride as isize
    }

    /// The pixel `offset` bytes from `(0, 0)`.
    #[inline]
    pub(crate) fn at_offset(&self, offset: isize) -> u8 {
        self.data[(self.origin as isize + offset) as usize]
    }
}

fn padded(data: &[u8], level: Level, border: usize) -> PaddedView<'_> {
    PaddedView {
        data: &data[level.offset..level.offset + level.stride * (level.height + 2 * border)],
        origin: border * level.stride + border,
        stride: level.stride,
    }
}

fn interior(data: &[u8], level: Level, border: usize) -> GreyImage<'_> {
    let start = level.offset + border * level.stride + border;
    let len = (level.height - 1) * level.stride + level.width;
    GreyImage::new(
        &data[start..start + len],
        level.width,
        level.height,
        level.stride,
    )
    .expect("pyramid levels fit their buffer")
}

/// Fills the `border` padding of a level whose interior is written
/// (`copyMakeBorder(..., BORDER_REFLECT_101)`).
fn pad_reflect(block: &mut [u8], level: Level, border: usize) {
    let (width, height, stride) = (level.width, level.height, level.stride);
    for y in 0..height {
        let row = (y + border) * stride;
        for i in 1..=border {
            block[row + border - i] = block[row + border + reflect101(-(i as isize), width)];
            block[row + border + width - 1 + i] =
                block[row + border + reflect101((width - 1 + i) as isize, width)];
        }
    }
    for i in 1..=border {
        let top = reflect101(-(i as isize), height);
        let bottom = reflect101((height - 1 + i) as isize, height);
        block.copy_within(
            (top + border) * stride..(top + border + 1) * stride,
            (border - i) * stride,
        );
        block.copy_within(
            (bottom + border) * stride..(bottom + border + 1) * stride,
            (border + height - 1 + i) * stride,
        );
    }
}

/// OpenCV `interpolationLinear::getCoeffs`: source offset and 8-bit
/// fixed-point weights per destination index, and the first and one past
/// the last index that interpolate (the others replicate an edge).
fn linear_weights(
    src_len: usize,
    dst_len: usize,
    offsets: &mut Vec<u32>,
    weights: &mut Vec<[u16; 2]>,
) -> (usize, usize) {
    offsets.clear();
    offsets.resize(dst_len, 0);
    weights.clear();
    weights.resize(dst_len, [256, 0]);
    let inv_scale = dst_len as f64 / src_len as f64;
    let scale = 1.0 / inv_scale;
    let (mut first, mut end) = (0, dst_len);
    for d in 0..dst_len {
        let fval = scale * (d as f64 + 0.5) - 0.5;
        let ival = fval.floor();
        if ival >= 0.0 && src_len > 1 {
            let i = ival as usize;
            if i < src_len - 1 {
                offsets[d] = i as u32;
                let w1 = ((fval - ival) * 256.0).round_ties_even() as u16;
                weights[d] = [256 - w1, w1];
            } else {
                offsets[d] = (src_len - 1) as u32;
                end = end.min(d);
            }
        } else {
            first = first.max(d + 1);
        }
    }
    (first, end)
}

/// [`resize_linear_exact`] into a tight `width x height` buffer (tests).
#[cfg(test)]
pub(crate) fn resize_exact(src: GreyImage<'_>, width: usize, height: usize) -> Vec<u8> {
    let mut out = alloc::vec![0u8; width * height];
    let level = Level {
        width,
        height,
        offset: 0,
        stride: width,
        scale: 1.0,
    };
    resize_linear_exact(src, &mut out, 0, level, &mut ResizeScratch::default());
    out
}

/// OpenCV `resize(..., INTER_LINEAR_EXACT)` of `src` into the level block
/// `dst` (interior starting at `start`, rows `level.stride` apart).
///
/// OpenCV interpolates each source row horizontally (exact 8.8 fixed
/// point), then the two rows vertically, rounding once:
/// `(h0 c0 + h1 c1 + 2^15) >> 16`. Both passes are exact before that
/// rounding, so they commute: this interpolates the two source rows first
/// (`t = c0 p0 + c1 p1`, contiguous and vectorizable), then horizontally
/// (`(w0 t[o] + w1 t[o + 1] + 2^15) >> 16`), and gets OpenCV's bytes. Rows
/// and columns outside the interpolated range use OpenCV's edge rows and
/// columns with weights 256 and 0, which is OpenCV's `(h + 128) >> 8`.
fn resize_linear_exact(
    src: GreyImage<'_>,
    dst: &mut [u8],
    start: usize,
    level: Level,
    scratch: &mut ResizeScratch,
) {
    let (dst_w, dst_h) = (level.width, level.height);
    let (src_w, src_h) = (src.width(), src.height());
    let (x_first, x_end) =
        linear_weights(src_w, dst_w, &mut scratch.x_offsets, &mut scratch.x_weights);
    let (y_first, y_end) =
        linear_weights(src_h, dst_h, &mut scratch.y_offsets, &mut scratch.y_weights);
    let ResizeScratch {
        x_offsets,
        x_weights,
        y_offsets,
        y_weights,
        column,
    } = scratch;
    column.clear();
    column.resize(src_w, 0);
    let x_first = x_first.min(dst_w);
    let x_end = x_end.max(x_first);
    for y in 0..dst_h {
        let (r0, r1, [c0, c1]) = if y < y_first {
            (0, 0, [256, 0])
        } else if y >= y_end {
            (src_h - 1, src_h - 1, [256, 0])
        } else {
            let row = y_offsets[y] as usize;
            (row, row + 1, y_weights[y])
        };
        for ((t, &a), &b) in column.iter_mut().zip(src.row(r0)).zip(src.row(r1)) {
            *t = c0 * u16::from(a) + c1 * u16::from(b);
        }
        let out = &mut dst[start + y * level.stride..start + y * level.stride + dst_w];
        let edge = |t: u16| ((u32::from(t) + 128) >> 8).min(255) as u8;
        let left = edge(column[0]);
        for o in &mut out[..x_first] {
            *o = left;
        }
        for x in x_first..x_end {
            let i = x_offsets[x] as usize;
            let [w0, w1] = x_weights[x];
            let value =
                u32::from(w0) * u32::from(column[i]) + u32::from(w1) * u32::from(column[i + 1]);
            out[x] = ((value + 32_768) >> 16).min(255) as u8;
        }
        if x_end < dst_w {
            let right = edge(column[x_offsets[dst_w - 1] as usize]);
            for o in &mut out[x_end..] {
                *o = right;
            }
        }
    }
}

/// Smooths the interior of one padded level block from `src` into `dst`;
/// returns the pixels a vector kernel wrote and its backend.
fn gaussian_7(
    src: &[u8],
    dst: &mut [u8],
    level: Level,
    border: usize,
    rows: &mut Vec<f32>,
    route: Route,
) -> (usize, CvBackendKind) {
    let (width, height, stride) = (level.width, level.height, level.stride);
    // A ring of the 7 row-filtered rows y - 3 ..= y + 3.
    rows.clear();
    rows.resize(7 * width, 0.0);
    let filter_row = |rows: &mut [f32], y: isize| -> usize {
        let padded = (y + border as isize) as usize;
        let start = padded * stride + border - 3;
        let slot = (y + 3).rem_euclid(7) as usize;
        let out = &mut rows[slot * width..(slot + 1) * width];
        let src = &src[start..start + width + 6];
        let done = blur_row(src, out, route);
        blur_row_scalar(src, out, done);
        done
    };
    for y in -3..3 {
        filter_row(rows, y);
    }
    let mut vector = 0usize;
    let mut backend = CvBackendKind::Scalar;
    for y in 0..height {
        filter_row(rows, y as isize + 3);
        let ring: [&[f32]; 7] = core::array::from_fn(|k| {
            let slot = (y + k).rem_euclid(7);
            &rows[slot * width..(slot + 1) * width]
        });
        let start = (y + border) * stride + border;
        let out = &mut dst[start..start + width];
        let (done, kind) = blur_column(&ring, out, route);
        blur_column_scalar(&ring, out, done);
        if done > 0 {
            vector += done;
            backend = kind;
        }
    }
    (vector, backend)
}

/// Row taps of `src[x..x + 7]` into `dst[x]` from `start` on: each output
/// is `k0 s0`, then `+ k1 s1` and so on, tap by tap across the row (the
/// same per-pixel order, laid out so the compiler can vectorize it).
pub(crate) fn blur_row_scalar(src: &[u8], dst: &mut [f32], start: usize) {
    let k = GAUSSIAN_7;
    let dst = &mut dst[start..];
    let n = dst.len();
    let src = &src[start..start + n + 6];
    for (d, &v) in dst.iter_mut().zip(&src[..n]) {
        *d = k[0] * f32::from(v);
    }
    for i in 1..7 {
        for (d, &v) in dst.iter_mut().zip(&src[i..i + n]) {
            *d += k[i] * f32::from(v);
        }
    }
}

/// The column taps of the 7 filtered rows (`rows[3]` the centre) into
/// `dst[x]` from `start` on: `k3 c`, then `+ k4 (d1 + u1)` and so on, then
/// rounded half to even and saturated; in blocks of 64 columns.
pub(crate) fn blur_column_scalar(rows: &[&[f32]; 7], dst: &mut [u8], start: usize) {
    const BLOCK: usize = 64;
    let k = GAUSSIAN_7;
    let mut x = start;
    while x < dst.len() {
        let n = BLOCK.min(dst.len() - x);
        let mut sum = [0.0f32; BLOCK];
        for (s, &c) in sum.iter_mut().zip(&rows[3][x..x + n]) {
            *s = k[3] * c;
        }
        for i in 1..4 {
            let (down, up) = (&rows[3 + i][x..x + n], &rows[3 - i][x..x + n]);
            for ((s, &d), &u) in sum.iter_mut().zip(down).zip(up) {
                *s += k[3 + i] * (d + u);
            }
        }
        for (o, &s) in dst[x..x + n].iter_mut().zip(&sum) {
            *o = round_even(s).clamp(0.0, 255.0) as u8;
        }
        x += n;
    }
}

fn blur_row(src: &[u8], dst: &mut [f32], route: Route) -> usize {
    let _ = (&src, &dst);
    match route {
        Route::Scalar => 0,
        #[cfg(feature = "simd")]
        Route::Simd => simd::blur_row(src, dst),
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        Route::X86 => x86::blur_row(src, dst),
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        Route::Neon => neon::blur_row(src, dst),
    }
}

fn blur_column(rows: &[&[f32]; 7], dst: &mut [u8], route: Route) -> (usize, CvBackendKind) {
    let _ = (&rows, &dst);
    match route {
        Route::Scalar => (0, CvBackendKind::Scalar),
        #[cfg(feature = "simd")]
        Route::Simd => (simd::blur_column(rows, dst), route::portable_simd_backend()),
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        Route::X86 => x86::blur_column(rows, dst),
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        Route::Neon => (neon::blur_column(rows, dst), CvBackendKind::Neon),
    }
}
