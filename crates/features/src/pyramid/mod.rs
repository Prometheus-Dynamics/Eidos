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
//!   The padding stays unsmoothed, as in OpenCV. Each smoothed pixel
//!   depends on its 7x7 neighbourhood only, so the descriptors' smoothing
//!   computes just the pixels around the keypoints (in runs of 8 columns),
//!   with the same bytes there.

use alloc::vec::Vec;
use core::ops::Range;
use eidos_frame::BorrowedLuma;

use crate::KeyPoint;
use crate::image::{reflect101, round_even};
use crate::route::{self, Route};
use eidos_core::CvBackendKind;
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
mod armv7;
#[cfg(all(feature = "neon", target_arch = "aarch64"))]
mod neon;
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
mod rvv;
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
    /// `1.0 / scale`, precomputed once per level.
    pub(crate) inv_scale: f32,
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
    #[cfg(feature = "rayon")]
    par_blur_rows: Vec<Vec<f32>>,
    #[cfg(feature = "rayon")]
    par_edge_rows: Vec<Vec<u8>>,
    /// Temporary padded row slice for border-touching spans in [`smooth_level0_around`].
    edge_row: Vec<u8>,
    /// The interior columns each left and right padding column copies.
    pad_columns: Vec<u32>,
    /// Which 8-column runs of each row to smooth (`output`) and to filter
    /// horizontally (`filter`, rows `-3..height + 3`), one bit per run.
    output_mask: Vec<u64>,
    filter_mask: Vec<u64>,
}

/// Columns per bit of the smoothing masks.
const RUN: usize = 8;

/// The words of one mask row of a `width`-pixel level.
fn mask_words(width: usize) -> usize {
    width.div_ceil(RUN).div_ceil(64)
}

/// Sets bits `lo..=hi` of a mask row.
#[inline(always)]
fn set_bits(row: &mut [u64], lo: usize, hi: usize) {
    let w0 = lo / 64;
    let w1 = hi / 64;
    if w0 == w1 {
        row[w0] |= (u64::MAX >> (63 - (hi % 64))) & (u64::MAX << (lo % 64));
        return;
    }
    row[w0] |= u64::MAX << (lo % 64);
    for word in &mut row[w0 + 1..w1] {
        *word = u64::MAX;
    }
    row[w1] |= u64::MAX >> (63 - (hi % 64));
}

/// The first set bit at or after `from` (`None` past the row), or with
/// `set` false the first clear bit (`bits` past the row).
fn next_bit(row: &[u64], from: usize, bits: usize, set: bool) -> Option<usize> {
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if eidos_frame::rvv::zbb() {
        // SAFETY: the core implements Zbb (checked).
        #[allow(unsafe_code)]
        return unsafe { next_bit_zbb(row, from, bits, set) };
    }
    next_bit_words(row, from, bits, set)
}

/// [`next_bit`] with Zbb's `ctz` (one instruction where the base ISA needs
/// about a dozen). Written, untested on board.
///
/// # Safety
/// The core implements Zbb.
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
#[allow(unsafe_code)]
#[target_feature(enable = "zbb")]
unsafe fn next_bit_zbb(row: &[u64], from: usize, bits: usize, set: bool) -> Option<usize> {
    next_bit_words(row, from, bits, set)
}

#[inline(always)]
fn next_bit_words(row: &[u64], from: usize, bits: usize, set: bool) -> Option<usize> {
    let mut i = from;
    while i < bits {
        let word = if set { row[i / 64] } else { !row[i / 64] } >> (i % 64);
        if word != 0 {
            let found = i + word.trailing_zeros() as usize;
            return (found < bits).then_some(found);
        }
        i = (i / 64 + 1) * 64;
    }
    None
}

/// The masked runs of a mask row of `bits` bits, as column ranges of a
/// `width`-pixel row.
fn mask_runs(row: &[u64], bits: usize, width: usize) -> impl Iterator<Item = Range<usize>> + '_ {
    let mut at = 0;
    core::iter::from_fn(move || {
        let first = next_bit(row, at, bits, true)?;
        let end = next_bit(row, first, bits, false).unwrap_or(bits);
        at = end;
        Some(first * RUN..(end * RUN).min(width))
    })
}

/// The pixel `keypoint` is described around on `level` (the descriptor's
/// rounding of the scaled coordinates).
#[inline]
pub(crate) fn level_centre(keypoint: &KeyPoint, level: Level) -> (isize, isize) {
    let scale = level.inv_scale;
    (
        (keypoint.x * scale).round_ties_even() as isize,
        (keypoint.y * scale).round_ties_even() as isize,
    )
}

#[derive(Debug, Default)]
struct ResizeScratch {
    x_offsets: Vec<u32>,
    x_weights: Vec<[u16; 2]>,
    y_offsets: Vec<u32>,
    y_weights: Vec<[u16; 2]>,
    /// One source-width row of the vertical pass (8.8 fixed point).
    column: Vec<u16>,
    /// The NEON horizontal pass's table lookups per block of 8 outputs
    /// (the same for every row of a level).
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    row_plan: Vec<neon::RowBlock>,
    /// The AVX2 horizontal pass's `vpshufb` plans per block of 8 outputs.
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    row_plan: Vec<x86::RowBlock>,
}

impl Pyramid {
    /// Builds `levels` levels of `image` with `border` padding, resizing
    /// with `route`'s kernels.
    pub(crate) fn build(
        &mut self,
        image: &BorrowedLuma<'_>,
        levels: usize,
        scale_factor: f32,
        border: usize,
        route: Route,
    ) {
        self.border = border;
        self.levels.clear();
        let mut offset = 0;
        for level in 0..levels {
            let (width, height, scale) =
                orb_level_shape(image.width(), image.height(), scale_factor, level);
            let stride = width + 2 * border;
            self.levels.push(Level {
                width,
                height,
                offset,
                stride,
                scale,
                inv_scale: 1.0 / scale,
            });
            offset += stride * (height + 2 * border);
        }
        // Every byte of a non-empty level is written below, so only the
        // blocks of empty levels are cleared.
        self.data.resize(offset, 0);
        for level in 0..levels {
            let info = self.levels[level];
            if info.width == 0 || info.height == 0 {
                let block = info.offset..info.offset + info.stride * (info.height + 2 * border);
                self.data[block].fill(0);
                continue;
            }
            if level == 0 {
                for y in 0..info.height {
                    let start = info.offset + (y + border) * info.stride + border;
                    self.data[start..start + info.width].copy_from_slice(image.line(y));
                }
            } else {
                let prev = self.levels[level - 1];
                let (before, after) = self.data.split_at_mut(info.offset);
                let src = interior(before, prev, border);
                let dst = &mut after[..info.stride * (info.height + 2 * border)];
                resize_linear_exact(
                    &src,
                    dst,
                    border * info.stride + border,
                    info,
                    &mut self.resize,
                    route,
                );
            }
            pad_reflect(
                &mut self.data[info.offset..],
                info,
                border,
                &mut self.pad_columns,
            );
        }
    }

    /// Level `level` without its padding.
    pub(crate) fn level(&self, level: usize) -> BorrowedLuma<'_> {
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
        self.clear_masks();
        let (output, filter) = (&mut self.output_mask, &mut self.filter_mask);
        let mut at = 0;
        for level in &self.levels {
            let words = mask_words(level.width);
            let rows = 2 * level.height + 6;
            if level.width > 0 {
                for row in 0..rows {
                    let mask = if row < level.height {
                        &mut output[at + row * words..]
                    } else {
                        &mut filter[at + (row - level.height) * words..]
                    };
                    set_bits(mask, 0, (level.width - 1) / RUN);
                }
            }
            at += words * (level.height + 6);
        }
        self.smooth_masked(route)
    }

    /// Smooths, on each keypoint's level (level 0 when not `steered`), the
    /// pixels within `reach` (Chebyshev distance) of its described pixel
    /// (see [`level_centre`]); the descriptor reads no other smoothed pixel.
    /// Returns the backend that wrote most smoothed pixels.
    pub(crate) fn smooth_around(
        &mut self,
        route: Route,
        keypoints: &[KeyPoint],
        steered: bool,
        reach: usize,
    ) -> CvBackendKind {
        self.clear_masks();
        // Mask rows start at these words: the output rows, then the filter
        // rows, per level.
        let (output, filter) = (&mut self.output_mask, &mut self.filter_mask);
        let r = reach as isize;
        for keypoint in keypoints {
            let index = if steered { keypoint.octave as usize } else { 0 };
            let level = self.levels[index];
            let (width, height) = (level.width as isize, level.height as isize);
            let (cx, cy) = level_centre(keypoint, level);
            let (x0, x1) = ((cx - r).max(0), (cx + r).min(width - 1));
            if x0 > x1 || width == 0 {
                continue;
            }
            let words = mask_words(level.width);
            let at = self.levels[..index]
                .iter()
                .map(|l| mask_words(l.width) * (l.height + 6))
                .sum::<usize>();
            let (lo, hi) = (x0 as usize / RUN, x1 as usize / RUN);
            for y in (cy - r).max(0)..=(cy + r).min(height - 1) {
                let row = at + y as usize * words;
                set_bits(&mut output[row..row + words], lo, hi);
            }
            for y in (cy - r - 3).max(-3)..=(cy + r + 3).min(height + 2) {
                let row = at + (y + 3) as usize * words;
                set_bits(&mut filter[row..row + words], lo, hi);
            }
        }
        self.smooth_masked(route)
    }

    /// Direct level-0 smoothing around `keypoints` from `image` without copying
    /// or border-padding untouched pixels of the full frame (`Brief` path).
    /// Produces the exact same smoothed interior pixels as [`build`] followed
    /// by [`smooth_around`].
    pub(crate) fn smooth_level0_around(
        &mut self,
        image: &BorrowedLuma<'_>,
        border: usize,
        keypoints: &[KeyPoint],
        reach: usize,
        route: Route,
    ) -> CvBackendKind {
        let (width, height) = (image.width(), image.height());
        let stride = width + 2 * border;
        self.border = border;
        self.levels.clear();
        let level = Level {
            width,
            height,
            offset: 0,
            stride,
            scale: 1.0,
            inv_scale: 1.0,
        };
        self.levels.push(level);
        if width == 0 || height == 0 || keypoints.is_empty() {
            return CvBackendKind::Scalar;
        }
        let smoothed_len = stride * (height + 2 * border);
        if self.smoothed.len() < smoothed_len {
            self.smoothed.resize(smoothed_len, 0);
        }
        if self.edge_row.capacity() < stride {
            self.edge_row.reserve(stride - self.edge_row.len());
        }
        self.clear_masks();
        let (words, bits) = (mask_words(width), width.div_ceil(RUN));
        let r = reach as isize;
        let (w_i, h_i) = (width as isize, height as isize);
        let mut y_min = height as isize + 3;
        let mut y_max = -4isize;
        for keypoint in keypoints {
            let (cx, cy) = level_centre(keypoint, level);
            let (x0, x1) = ((cx - r).max(0), (cx + r).min(w_i - 1));
            if x0 > x1 {
                continue;
            }
            let (lo, hi) = (x0 as usize / RUN, x1 as usize / RUN);
            let oy0 = (cy - r).max(0);
            let oy1 = (cy + r).min(h_i - 1);
            for y in oy0..=oy1 {
                let row = y as usize * words;
                set_bits(&mut self.output_mask[row..row + words], lo, hi);
            }
            let fy0 = (cy - r - 3).max(-3);
            let fy1 = (cy + r + 3).min(h_i + 2);
            y_min = y_min.min(fy0);
            y_max = y_max.max(fy1);
            for y in fy0..=fy1 {
                let row = (y + 3) as usize * words;
                set_bits(&mut self.filter_mask[row..row + words], lo, hi);
            }
        }
        if y_min > y_max {
            return CvBackendKind::Scalar;
        }
        let needed_rows = 7 * width;
        let (output, filter) = (&self.output_mask[..], &self.filter_mask[..]);
        let dst = &mut self.smoothed[..smoothed_len];
        let mut vector = 0usize;
        let mut written = 0usize;
        let mut backend = CvBackendKind::Scalar;

        #[cfg(feature = "rayon")]
        let ran_par = if width * height >= 100_000 && rayon::current_num_threads() > 1 {
            use rayon::prelude::*;
            let num_bands = (rayon::current_num_threads() * 2).min(height.div_ceil(32));
            if num_bands >= 2 {
                let band_h = height.div_ceil(num_bands);
                if self.par_blur_rows.len() < num_bands {
                    self.par_blur_rows.resize_with(num_bands, Vec::new);
                }
                if self.par_edge_rows.len() < num_bands {
                    self.par_edge_rows.resize_with(num_bands, Vec::new);
                }
                for b in 0..num_bands {
                    if self.par_blur_rows[b].len() < needed_rows {
                        self.par_blur_rows[b].resize(needed_rows, 0.0);
                    }
                    if self.par_edge_rows[b].capacity() < stride {
                        let extra = stride - self.par_edge_rows[b].len();
                        self.par_edge_rows[b].reserve(extra);
                    }
                }
                let inner_dst = &mut dst[border * stride..(border + height) * stride];
                let (v_sum, w_sum, kind_opt) = inner_dst
                    .par_chunks_mut(band_h * stride)
                    .zip(self.par_blur_rows[..num_bands].par_iter_mut())
                    .zip(self.par_edge_rows[..num_bands].par_iter_mut())
                    .enumerate()
                    .map(|(bi, ((dst_band, rows_buf), edge_row))| {
                        let oy_start = bi * band_h;
                        let oy_end = (oy_start + band_h).min(height);
                        let fy_start = (oy_start as isize - 3).max(y_min);
                        let fy_end = (oy_end as isize + 2).min(y_max);
                        if fy_start > fy_end {
                            return (0usize, 0usize, None);
                        }
                        let rows = &mut rows_buf[..needed_rows];
                        let runs = |row| mask_runs(row, bits, width);
                        let mut lv = 0usize;
                        let mut lw = 0usize;
                        let mut lb = None;
                        // Prime halo rows [oy_start - 3 .. oy_start + 3) and sweep band.
                        let loop_end = (oy_end as isize + 2).min(height as isize + 2);
                        for y in (oy_start as isize - 3)..=loop_end {
                            if y >= fy_start && y <= fy_end {
                                let slot = (y + 3).rem_euclid(7) as usize;
                                let mask = (y + 3) as usize * words;
                                let mask_slice = &filter[mask..mask + words];
                                if mask_slice.iter().any(|&w| w != 0) {
                                    let line = image.line(reflect101(y, height));
                                    for span in runs(mask_slice) {
                                        let out = &mut rows
                                            [slot * width + span.start..slot * width + span.end];
                                        let src: &[u8] = if span.start >= 3 && span.end + 3 <= width
                                        {
                                            &line[span.start - 3..span.end + 3]
                                        } else {
                                            edge_row.clear();
                                            for col in
                                                span.start as isize - 3..span.end as isize + 3
                                            {
                                                edge_row.push(line[reflect101(col, width)]);
                                            }
                                            edge_row.as_slice()
                                        };
                                        let done = blur_row(src, out, route);
                                        blur_row_scalar(src, out, done);
                                    }
                                }
                            }
                            let Ok(oy) = usize::try_from(y - 3) else {
                                continue;
                            };
                            if oy < oy_start || oy >= oy_end {
                                continue;
                            }
                            let mask = oy * words;
                            let mask_slice = &output[mask..mask + words];
                            if mask_slice.iter().any(|&w| w != 0) {
                                let dst_row = (oy - oy_start) * stride + border;
                                for span in runs(mask_slice) {
                                    let ring: [&[f32]; 7] = core::array::from_fn(|k| {
                                        let slot = (oy + k).rem_euclid(7);
                                        &rows[slot * width + span.start..slot * width + span.end]
                                    });
                                    let out =
                                        &mut dst_band[dst_row + span.start..dst_row + span.end];
                                    let (done, kind) = blur_column(&ring, out, route);
                                    blur_column_scalar(&ring, out, done);
                                    lw += out.len();
                                    if done > 0 {
                                        lv += done;
                                        lb = Some(kind);
                                    }
                                }
                            }
                        }
                        (lv, lw, lb)
                    })
                    .reduce(
                        || (0usize, 0usize, None),
                        |(v1, w1, b1), (v2, w2, b2)| (v1 + v2, w1 + w2, b2.or(b1)),
                    );
                vector = v_sum;
                written = w_sum;
                if let Some(k) = kind_opt {
                    backend = k;
                }
                true
            } else {
                false
            }
        } else {
            false
        };
        #[cfg(not(feature = "rayon"))]
        let ran_par = false;

        if !ran_par {
            if self.blur_rows.len() < needed_rows {
                self.blur_rows.resize(needed_rows, 0.0);
            }
            let rows = &mut self.blur_rows[..needed_rows];
            let edge_row = &mut self.edge_row;
            let runs = |row| mask_runs(row, bits, width);
            let y_end = (y_max + 3).min(height as isize + 2);
            for y in y_min..=y_end {
                if y <= y_max {
                    let slot = (y + 3).rem_euclid(7) as usize;
                    let mask = (y + 3) as usize * words;
                    let mask_slice = &filter[mask..mask + words];
                    if mask_slice.iter().any(|&w| w != 0) {
                        let line = image.line(reflect101(y, height));
                        for span in runs(mask_slice) {
                            let out = &mut rows[slot * width + span.start..slot * width + span.end];
                            let src: &[u8] = if span.start >= 3 && span.end + 3 <= width {
                                &line[span.start - 3..span.end + 3]
                            } else {
                                let len = span.len() + 6;
                                edge_row.clear();
                                edge_row.reserve(len);
                                for col in span.start as isize - 3..span.end as isize + 3 {
                                    edge_row.push(line[reflect101(col, width)]);
                                }
                                edge_row.as_slice()
                            };
                            let done = blur_row(src, out, route);
                            blur_row_scalar(src, out, done);
                        }
                    }
                }
                let Ok(oy) = usize::try_from(y - 3) else {
                    continue;
                };
                if oy >= height {
                    continue;
                }
                let mask = oy * words;
                let mask_slice = &output[mask..mask + words];
                if mask_slice.iter().any(|&w| w != 0) {
                    for span in runs(mask_slice) {
                        let ring: [&[f32]; 7] = core::array::from_fn(|k| {
                            let slot = (oy + k).rem_euclid(7);
                            &rows[slot * width + span.start..slot * width + span.end]
                        });
                        let start = (oy + border) * stride + border;
                        let out = &mut dst[start + span.start..start + span.end];
                        let (done, kind) = blur_column(&ring, out, route);
                        blur_column_scalar(&ring, out, done);
                        written += out.len();
                        if done > 0 {
                            vector += done;
                            backend = kind;
                        }
                    }
                }
            }
        }
        route::note(backend, vector);
        route::note(CvBackendKind::Scalar, written - vector);
        if vector * 2 > written {
            backend
        } else {
            CvBackendKind::Scalar
        }
    }

    /// Clears (and sizes) both masks for the current levels.
    fn clear_masks(&mut self) {
        let words = self
            .levels
            .iter()
            .map(|l| mask_words(l.width) * (l.height + 6))
            .sum::<usize>();
        for mask in [&mut self.output_mask, &mut self.filter_mask] {
            mask.clear();
            mask.resize(words, 0);
        }
    }

    /// Smooths the masked runs of every level into the descriptor copy.
    fn smooth_masked(&mut self, route: Route) -> CvBackendKind {
        // The smoothing writes the masked interior pixels; the padding (which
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
        let mut at = 0;
        for index in 0..self.levels.len() {
            let level = self.levels[index];
            let words = mask_words(level.width);
            let masks = (
                &self.output_mask[at..at + words * level.height],
                &self.filter_mask[at..at + words * (level.height + 6)],
            );
            at += words * (level.height + 6);
            if level.width == 0 || level.height == 0 {
                continue;
            }
            let (done, written, kind) = gaussian_7(
                &self.data[level.offset..],
                &mut self.smoothed[level.offset..],
                level,
                self.border,
                masks,
                &mut self.blur_rows,
                #[cfg(feature = "rayon")]
                &mut self.par_blur_rows,
                route,
            );
            if done > 0 {
                backend = kind;
            }
            vector += done;
            total += written;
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

/// One level of [`orb_pyramid`]: its size, its padded block (`height + 2
/// border` rows of `width + 2 border` bytes) and the block's smoothed copy
/// (the padding unsmoothed).
#[doc(hidden)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PyramidLevel {
    pub width: usize,
    pub height: usize,
    pub padded: Vec<u8>,
    pub smoothed: Vec<u8>,
}

/// The ORB scale pyramid of `image` (`levels` levels, `scale_factor`
/// apart, `border` reflected pixels of padding), every level smoothed
/// whole: the reference the GPU pyramid is held to (eidos-daedalus
/// `backend_conformance`).
#[doc(hidden)]
pub fn orb_pyramid(
    image: BorrowedLuma<'_>,
    levels: usize,
    scale_factor: f32,
    border: usize,
) -> Vec<PyramidLevel> {
    let mut pyramid = Pyramid::default();
    pyramid.build(&image, levels, scale_factor, border, Route::best());
    pyramid.smooth(Route::best());
    pyramid
        .levels
        .iter()
        .map(|level| {
            let block = level.offset..level.offset + level.stride * (level.height + 2 * border);
            PyramidLevel {
                width: level.width,
                height: level.height,
                padded: pyramid.data[block.clone()].to_vec(),
                smoothed: pyramid.smoothed[block].to_vec(),
            }
        })
        .collect()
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
    /// The pixel at `(x, y)`, for the tests (the kernels read rows).
    #[cfg(test)]
    #[inline]
    pub(crate) fn at(&self, x: isize, y: isize) -> u8 {
        self.data[(self.origin as isize + y * self.stride as isize + x) as usize]
    }

    /// The offset of `(x, y)` from the origin.
    #[inline]
    pub(crate) fn stride(&self) -> isize {
        self.stride as isize
    }

    /// The padded block, the index of `(0, 0)` in it and the row stride.
    #[allow(dead_code)]
    #[inline]
    pub(crate) fn raw(&self) -> (&[u8], usize, usize) {
        (self.data, self.origin, self.stride)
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

fn interior(data: &[u8], level: Level, border: usize) -> BorrowedLuma<'_> {
    let start = level.offset + border * level.stride + border;
    let len = (level.height - 1) * level.stride + level.width;
    BorrowedLuma::grey(
        &data[start..start + len],
        level.width,
        level.height,
        level.stride,
    )
    .expect("pyramid levels fit their buffer")
}

/// Fills the `border` padding of a level whose interior is written
/// (`copyMakeBorder(..., BORDER_REFLECT_101)`).
fn pad_reflect(block: &mut [u8], level: Level, border: usize, columns: &mut Vec<u32>) {
    let (width, height, stride) = (level.width, level.height, level.stride);
    // Padding column `border - i` copies interior column `left[i - 1]`,
    // and `border + width - 1 + i` copies `right[i - 1]`.
    columns.clear();
    columns.extend((1..=border).map(|i| reflect101(-(i as isize), width) as u32));
    columns.extend((1..=border).map(|i| reflect101((width - 1 + i) as isize, width) as u32));
    let (left, right) = columns.split_at(border);
    for y in 0..height {
        let row = &mut block[(y + border) * stride..(y + border + 1) * stride];
        let (pad_left, rest) = row.split_at_mut(border);
        let (interior, pad_right) = rest.split_at_mut(width);
        for (p, &c) in pad_left.iter_mut().rev().zip(left) {
            *p = interior[c as usize];
        }
        for (p, &c) in pad_right.iter_mut().zip(right) {
            *p = interior[c as usize];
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

/// Level `level` of the pyramid of a `width x height` image: its width,
/// height and scale (`scale_factor^level`), as OpenCV's ORB sizes them. The
/// GPU pyramid sizes its levels with it, so both stay the same.
#[doc(hidden)]
pub fn orb_level_shape(
    width: usize,
    height: usize,
    scale_factor: f32,
    level: usize,
) -> (usize, usize, f32) {
    let scale = f64::from(scale_factor).powf(level as f64) as f32;
    let inv_scale = 1.0 / scale;
    (
        (width as f32 * inv_scale).round_ties_even() as usize,
        (height as f32 * inv_scale).round_ties_even() as usize,
        scale,
    )
}

/// OpenCV `interpolationLinear::getCoeffs`: source offset and 8-bit
/// fixed-point weights per destination index, and the first and one past
/// the last index that interpolate (the others replicate an edge). The GPU
/// pyramid builds its tables with it.
#[doc(hidden)]
pub fn orb_linear_weights(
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
pub(crate) fn resize_exact(src: &BorrowedLuma<'_>, width: usize, height: usize) -> Vec<u8> {
    let mut out = alloc::vec![0u8; width * height];
    let level = Level {
        width,
        height,
        offset: 0,
        stride: width,
        scale: 1.0,
        inv_scale: 1.0,
    };
    resize_linear_exact(
        src,
        &mut out,
        0,
        level,
        &mut ResizeScratch::default(),
        Route::Scalar,
    );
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
/// Both passes are integer, so `route`'s kernels give the same bytes.
fn resize_linear_exact(
    src: &BorrowedLuma<'_>,
    dst: &mut [u8],
    start: usize,
    level: Level,
    scratch: &mut ResizeScratch,
    route: Route,
) {
    let (dst_w, dst_h) = (level.width, level.height);
    let (src_w, src_h) = (src.width(), src.height());
    let (x_first, x_end) =
        orb_linear_weights(src_w, dst_w, &mut scratch.x_offsets, &mut scratch.x_weights);
    let (y_first, y_end) =
        orb_linear_weights(src_h, dst_h, &mut scratch.y_offsets, &mut scratch.y_weights);
    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
    if route == Route::Neon {
        let (first, end) = (x_first.min(dst_w), x_end.max(x_first.min(dst_w)));
        neon::plan_row(&scratch.x_offsets[first..end], &mut scratch.row_plan);
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    if route == Route::X86 {
        let (first, end) = (x_first.min(dst_w), x_end.max(x_first.min(dst_w)));
        x86::plan_row(&scratch.x_offsets[first..end], &mut scratch.row_plan);
    }
    let ResizeScratch {
        x_offsets,
        x_weights,
        y_offsets,
        y_weights,
        column,
        ..
    } = scratch;
    let x_first = x_first.min(dst_w);
    let x_end = x_end.max(x_first);
    #[cfg(feature = "rayon")]
    if dst_w * dst_h >= 100_000 && src_w <= 4096 && rayon::current_num_threads() > 1 {
        use rayon::prelude::*;
        let x_offsets_s = &x_offsets[..];
        let x_weights_s = &x_weights[..];
        let y_offsets_s = &y_offsets[..];
        let y_weights_s = &y_weights[..];
        #[cfg(any(
            all(feature = "neon", target_arch = "aarch64"),
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
        ))]
        let row_plan = &scratch.row_plan;
        let band_h = dst_h.div_ceil(rayon::current_num_threads() * 2).max(16);
        let dst_block = &mut dst[start..start + dst_h * level.stride];
        dst_block
            .par_chunks_mut(band_h * level.stride)
            .enumerate()
            .for_each(|(bi, band)| {
                let mut col_stack = [0u16; 4096];
                let col_buf = &mut col_stack[..src_w];
                let y0 = bi * band_h;
                let rows_in_band = band.len() / level.stride;
                for dy in 0..rows_in_band {
                    let y = y0 + dy;
                    let (r0, r1, [c0, c1]) = if y < y_first {
                        (0, 0, [256, 0])
                    } else if y >= y_end {
                        (src_h - 1, src_h - 1, [256, 0])
                    } else {
                        let row = y_offsets_s[y] as usize;
                        (row, row + 1, y_weights_s[y])
                    };
                    let (a, b) = (src.line(r0), src.line(r1));
                    let done = resize_column(a, b, c0, c1, col_buf, route);
                    for ((t, &a), &b) in col_buf[done..].iter_mut().zip(&a[done..]).zip(&b[done..])
                    {
                        *t = c0 * u16::from(a) + c1 * u16::from(b);
                    }
                    let out = &mut band[dy * level.stride..dy * level.stride + dst_w];
                    let edge = |t: u16| ((u32::from(t) + 128) >> 8).min(255) as u8;
                    let left = edge(col_buf[0]);
                    for o in &mut out[..x_first] {
                        *o = left;
                    }
                    let (offsets, weights, row_out) = (
                        &x_offsets_s[x_first..x_end],
                        &x_weights_s[x_first..x_end],
                        &mut out[x_first..x_end],
                    );
                    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
                    let done = x_first
                        + if route == Route::Neon {
                            neon::resize_row(col_buf, weights, row_plan, row_out)
                        } else {
                            resize_row(col_buf, offsets, weights, row_out, route)
                        };
                    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
                    let done = x_first
                        + if route == Route::X86 {
                            x86::resize_row_planned(col_buf, offsets, weights, row_plan, row_out)
                        } else {
                            resize_row(col_buf, offsets, weights, row_out, route)
                        };
                    #[cfg(not(any(
                        all(feature = "neon", target_arch = "aarch64"),
                        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
                    )))]
                    let done = x_first + resize_row(col_buf, offsets, weights, row_out, route);
                    for x in done..x_end {
                        let i = x_offsets_s[x] as usize;
                        let [w0, w1] = x_weights_s[x];
                        let value = u32::from(w0) * u32::from(col_buf[i])
                            + u32::from(w1) * u32::from(col_buf[i + 1]);
                        out[x] = ((value + 32_768) >> 16).min(255) as u8;
                    }
                    if x_end < dst_w {
                        let right = edge(col_buf[x_offsets_s[dst_w - 1] as usize]);
                        for o in &mut out[x_end..] {
                            *o = right;
                        }
                    }
                }
            });
        return;
    }
    column.clear();
    column.resize(src_w, 0);
    for y in 0..dst_h {
        let (r0, r1, [c0, c1]) = if y < y_first {
            (0, 0, [256, 0])
        } else if y >= y_end {
            (src_h - 1, src_h - 1, [256, 0])
        } else {
            let row = y_offsets[y] as usize;
            (row, row + 1, y_weights[y])
        };
        let (a, b) = (src.line(r0), src.line(r1));
        let done = resize_column(a, b, c0, c1, column, route);
        for ((t, &a), &b) in column[done..].iter_mut().zip(&a[done..]).zip(&b[done..]) {
            *t = c0 * u16::from(a) + c1 * u16::from(b);
        }
        let out = &mut dst[start + y * level.stride..start + y * level.stride + dst_w];
        let edge = |t: u16| ((u32::from(t) + 128) >> 8).min(255) as u8;
        let left = edge(column[0]);
        for o in &mut out[..x_first] {
            *o = left;
        }
        let (offsets, weights, row_out) = (
            &x_offsets[x_first..x_end],
            &x_weights[x_first..x_end],
            &mut out[x_first..x_end],
        );
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        let done = x_first
            + if route == Route::Neon {
                neon::resize_row(column, weights, &scratch.row_plan, row_out)
            } else {
                resize_row(column, offsets, weights, row_out, route)
            };
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        let done = x_first
            + if route == Route::X86 {
                x86::resize_row_planned(column, offsets, weights, &scratch.row_plan, row_out)
            } else {
                resize_row(column, offsets, weights, row_out, route)
            };
        #[cfg(not(any(
            all(feature = "neon", target_arch = "aarch64"),
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
        )))]
        let done = x_first + resize_row(column, offsets, weights, row_out, route);
        for x in done..x_end {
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

/// Smooths the masked runs of one padded level block from `src` into
/// `dst` (`masks`: the output rows' and the filter rows' bits); returns the
/// pixels a vector kernel wrote, all pixels written and the backend.
fn gaussian_7(
    src: &[u8],
    dst: &mut [u8],
    level: Level,
    border: usize,
    (output, filter): (&[u64], &[u64]),
    rows: &mut Vec<f32>,
    #[cfg(feature = "rayon")] par_rows: &mut Vec<Vec<f32>>,
    route: Route,
) -> (usize, usize, CvBackendKind) {
    let (width, height, stride) = (level.width, level.height, level.stride);
    let (words, bits) = (mask_words(width), width.div_ceil(RUN));
    let runs = |row| mask_runs(row, bits, width);

    #[cfg(feature = "rayon")]
    if width * height >= 100_000 && rayon::current_num_threads() > 1 {
        use rayon::prelude::*;
        let num_bands = (rayon::current_num_threads() * 2).min(height.div_ceil(32));
        if num_bands >= 2 {
            let band_h = height.div_ceil(num_bands);
            let needed = 7 * width;
            if par_rows.len() < num_bands {
                par_rows.resize_with(num_bands, Vec::new);
            }
            for buf in &mut par_rows[..num_bands] {
                if buf.len() < needed {
                    buf.resize(needed, 0.0);
                }
            }
            let inner_dst = &mut dst[border * stride..(border + height) * stride];
            let (v_sum, w_sum, kind_opt) = inner_dst
                .par_chunks_mut(band_h * stride)
                .zip(par_rows[..num_bands].par_iter_mut())
                .enumerate()
                .map(|(bi, (dst_band, rows_buf))| {
                    let oy_start = bi * band_h;
                    let oy_end = (oy_start + band_h).min(height);
                    let rows_local = &mut rows_buf[..needed];
                    let mut lv = 0usize;
                    let mut lw = 0usize;
                    let mut lb = None;
                    for y in (oy_start as isize - 3)..(oy_end as isize + 3) {
                        let padded = (y + border as isize) as usize;
                        let slot = (y + 3).rem_euclid(7) as usize;
                        let mask = (y + 3) as usize * words;
                        for span in runs(&filter[mask..mask + words]) {
                            let start = padded * stride + border - 3 + span.start;
                            let out =
                                &mut rows_local[slot * width + span.start..slot * width + span.end];
                            let s = &src[start..start + span.len() + 6];
                            let done = blur_row(s, out, route);
                            blur_row_scalar(s, out, done);
                        }
                        let Ok(oy) = usize::try_from(y - 3) else {
                            continue;
                        };
                        if oy < oy_start || oy >= oy_end {
                            continue;
                        }
                        let mask = oy * words;
                        let dst_row = (oy - oy_start) * stride + border;
                        for span in runs(&output[mask..mask + words]) {
                            let ring: [&[f32]; 7] = core::array::from_fn(|k| {
                                let slot = (oy + k).rem_euclid(7);
                                &rows_local[slot * width + span.start..slot * width + span.end]
                            });
                            let out = &mut dst_band[dst_row + span.start..dst_row + span.end];
                            let (done, kind) = blur_column(&ring, out, route);
                            blur_column_scalar(&ring, out, done);
                            lw += out.len();
                            if done > 0 {
                                lv += done;
                                lb = Some(kind);
                            }
                        }
                    }
                    (lv, lw, lb)
                })
                .reduce(
                    || (0usize, 0usize, None),
                    |(v1, w1, b1), (v2, w2, b2)| (v1 + v2, w1 + w2, b2.or(b1)),
                );
            return (v_sum, w_sum, kind_opt.unwrap_or(CvBackendKind::Scalar));
        }
    }

    // A ring of the 7 row-filtered rows y - 3 ..= y + 3.
    rows.clear();
    rows.resize(7 * width, 0.0);
    let mut vector = 0usize;
    let mut written = 0usize;
    let mut backend = CvBackendKind::Scalar;
    for y in -3..height as isize + 3 {
        let padded = (y + border as isize) as usize;
        let slot = (y + 3).rem_euclid(7) as usize;
        let mask = (y + 3) as usize * words;
        for span in runs(&filter[mask..mask + words]) {
            let start = padded * stride + border - 3 + span.start;
            let out = &mut rows[slot * width + span.start..slot * width + span.end];
            let src = &src[start..start + span.len() + 6];
            let done = blur_row(src, out, route);
            blur_row_scalar(src, out, done);
        }
        let Ok(y) = usize::try_from(y - 3) else {
            continue;
        };
        let mask = y * words;
        for span in runs(&output[mask..mask + words]) {
            let ring: [&[f32]; 7] = core::array::from_fn(|k| {
                let slot = (y + k).rem_euclid(7);
                &rows[slot * width + span.start..slot * width + span.end]
            });
            let start = (y + border) * stride + border;
            let out = &mut dst[start + span.start..start + span.end];
            let (done, kind) = blur_column(&ring, out, route);
            blur_column_scalar(&ring, out, done);
            written += out.len();
            if done > 0 {
                vector += done;
                backend = kind;
            }
        }
    }
    (vector, written, backend)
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

/// The vertical resize pass through `route`'s kernel; returns the columns
/// it wrote.
fn resize_column(a: &[u8], b: &[u8], c0: u16, c1: u16, column: &mut [u16], route: Route) -> usize {
    let _ = (&a, &b, c0, c1, &column);
    match route {
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        Route::X86 => x86::resize_column(a, b, c0, c1, column),
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        Route::Neon => neon::resize_column(a, b, c0, c1, column),
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        Route::Rvv => rvv::resize_column(a, b, c0, c1, column),
        _ => 0,
    }
}

/// The horizontal resize pass through `route`'s kernel over the
/// interpolated columns; returns the outputs it wrote.
fn resize_row(
    column: &[u16],
    offsets: &[u32],
    weights: &[[u16; 2]],
    out: &mut [u8],
    route: Route,
) -> usize {
    let _ = (&column, &offsets, &weights, &out);
    match route {
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        Route::X86 => x86::resize_row(column, offsets, weights, out),
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        Route::Rvv => rvv::resize_row(column, offsets, weights, out),
        _ => 0,
    }
}

fn blur_row(src: &[u8], dst: &mut [f32], route: Route) -> usize {
    let _ = (&src, &dst);
    match route {
        Route::Scalar => 0,
        #[cfg(feature = "simd")]
        Route::Simd => simd::blur_row(src, dst),
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        Route::Rvv => rvv::blur_row(src, dst),
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        Route::X86 => x86::blur_row(src, dst),
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        Route::Neon => neon::blur_row(src, dst),
        #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
        Route::Armv7 if armv7::available() => armv7::blur_row(src, dst),
        #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
        Route::Armv7 => blur_row(src, dst, Route::armv7_fallback()),
    }
}

fn blur_column(rows: &[&[f32]; 7], dst: &mut [u8], route: Route) -> (usize, CvBackendKind) {
    let _ = (&rows, &dst);
    match route {
        Route::Scalar => (0, CvBackendKind::Scalar),
        #[cfg(feature = "simd")]
        Route::Simd => (simd::blur_column(rows, dst), route::portable_simd_backend()),
        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        Route::Rvv => (rvv::blur_column(rows, dst), CvBackendKind::Rvv),
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        Route::X86 => x86::blur_column(rows, dst),
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        Route::Neon => (neon::blur_column(rows, dst), CvBackendKind::Neon),
        #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
        Route::Armv7 if armv7::available() => {
            (armv7::blur_column(rows, dst), CvBackendKind::NeonArmv7)
        }
        #[cfg(all(feature = "neon", target_arch = "arm", target_os = "linux"))]
        Route::Armv7 => blur_column(rows, dst, Route::armv7_fallback()),
    }
}

#[cfg(all(test, feature = "rvv", target_arch = "riscv64"))]
mod zbb_tests {
    use super::*;

    /// The Zbb bit scan against the plain one on rows of every density,
    /// from every start (recorded as the `rvv+zbb` evidence).
    #[test]
    fn zbb_next_bit_matches_the_plain_scan() {
        let zbb = eidos_frame::rvv::zbb();
        crate::accel::conform_variant(
            "eidos.features.feature_pyramid",
            daedalus_accel::Backend::Rvv,
            "zbb",
            &[daedalus_accel::Ext::Zbb],
            zbb && eidos_frame::rvv::available(),
            || {
                if !zbb {
                    return;
                }
                let mut seed = 0x1234_5678_9abc_def1u64;
                for bits in [1usize, 7, 63, 64, 65, 130, 640] {
                    for density in [0u64, 1, 8, 32, 63] {
                        let row: Vec<u64> = (0..bits.div_ceil(64))
                            .map(|_| {
                                let mut word = 0u64;
                                for b in 0..64 {
                                    seed ^= seed << 13;
                                    seed ^= seed >> 7;
                                    seed ^= seed << 17;
                                    if seed % 64 < density {
                                        word |= 1 << b;
                                    }
                                }
                                word
                            })
                            .collect();
                        for from in 0..=bits {
                            for set in [true, false] {
                                // SAFETY: Zbb is present (checked above).
                                #[allow(unsafe_code)]
                                let lanes = unsafe { next_bit_zbb(&row, from, bits, set) };
                                assert_eq!(lanes, next_bit_words(&row, from, bits, set));
                            }
                        }
                    }
                }
            },
        );
    }
}
