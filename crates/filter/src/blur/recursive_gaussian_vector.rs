//! Recursive Gaussian vertical pass and output rounding on the vector layer.
//!
//! The horizontal recursion runs along a row, so it stays scalar. The
//! vertical recursion is the same recurrence on whole rows: every column is
//! an independent IIR, so lanes run across columns and each lane performs
//! the scalar operations in the scalar order (`prev + alpha * (cur - prev)`,
//! with no fused multiply-add), which keeps the output bit-identical. The
//! output rounding is the scalar `round().clamp(0, 255)` per lane (see
//! [`crate::lanes::round_to_u8`]).

#[allow(unused_imports)]
use eidos_core::prelude::*;

use crate::lanes::{round_to_u8, vector_route};
use eidos_frame::vector::{F32Of, F32x, I32Of, U8Kernel, U8x, dispatch};
use eidos_frame::window_stats::narrow_quarters;

/// One recurrence step `cur = prev + alpha * (cur - prev)`, the form of both
/// the forward (previous row) and backward (next row) passes.
#[inline(always)]
fn step_scalar(prev: f32, cur: &mut f32, alpha: f32) {
    *cur = prev + alpha * (*cur - prev);
}

#[inline(always)]
fn step_lanes<F: F32x>(prev: F, cur: F, alpha: F) -> F {
    prev.add(alpha.mul(cur.sub(prev)))
}

/// Applies one recurrence step to every column of `cur` given `prev`, on
/// the vector layer when the route is a SIMD backend, and reports whether
/// the vector rows ran.
fn step_row(prev: &[f32], cur: &mut [f32], alpha: f32) {
    let width = cur.len();
    let done = if vector_route(true, false) {
        dispatch(Step {
            prev,
            cur: &mut *cur,
            alpha,
        })
        .0
    } else {
        0
    };
    for x in done..width {
        step_scalar(prev[x], &mut cur[x], alpha);
    }
}

struct Step<'a> {
    prev: &'a [f32],
    cur: &'a mut [f32],
    alpha: f32,
}

impl U8Kernel for Step<'_> {
    /// Columns written by full registers.
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(self) -> usize {
        type F<V> = F32Of<V>;
        let width = self.cur.len();
        let alpha = F::<V>::splat(self.alpha);
        let mut x = 0usize;
        while x + V::LANES <= width {
            let [[p0, p1], [p2, p3]] = V::load_f32_wide(&self.prev[x..]);
            let [[c0, c1], [c2, c3]] = V::load_f32_wide(&self.cur[x..]);
            V::store_f32_wide(
                [
                    [step_lanes(p0, c0, alpha), step_lanes(p1, c1, alpha)],
                    [step_lanes(p2, c2, alpha), step_lanes(p3, c3, alpha)],
                ],
                &mut self.cur[x..],
            );
            x += V::LANES;
        }
        x
    }
}

/// Runs the vertical recursion over `height` rows of `width` values in
/// `temp`: a forward pass top to bottom, then a backward pass.
pub(crate) fn smooth_columns(temp: &mut [f32], width: usize, height: usize, alpha: f32) {
    if width == 0 || height <= 1 {
        return;
    }
    for y in 1..height {
        let (done, rest) = temp.split_at_mut(y * width);
        step_row(&done[(y - 1) * width..], &mut rest[..width], alpha);
    }
    for y in (0..height - 1).rev() {
        let (upto, after) = temp.split_at_mut((y + 1) * width);
        step_row(&after[..width], &mut upto[y * width..], alpha);
    }
}

/// Rounds one row of recursion output to 8-bit luma, returning how many
/// leading columns the vector registers wrote and the backend that ran.
pub(crate) fn round_row(src: &[f32], dst: &mut [u8]) -> Option<(usize, eidos_core::CvBackendKind)> {
    if !vector_route(true, false) {
        return None;
    }
    Some(dispatch(Round { src, dst }))
}

/// Writes the rounded values of `src` with the scalar tail for the rest.
pub(crate) fn round_row_scalar(src: &[f32], dst: &mut [u8], from: usize) {
    for (out, value) in dst.iter_mut().zip(src).skip(from) {
        *out = value.round().clamp(0.0, 255.0) as u8;
    }
}

struct Round<'a> {
    src: &'a [f32],
    dst: &'a mut [u8],
}

impl U8Kernel for Round<'_> {
    /// Columns written by full registers.
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(self) -> usize {
        let width = self.dst.len();
        let mut x = 0usize;
        while x + V::LANES <= width {
            let [[q0, q1], [q2, q3]] = V::load_f32_wide(&self.src[x..]);
            let quarters: [[I32Of<V>; 2]; 2] = [
                [round_to_u8(q0), round_to_u8(q1)],
                [round_to_u8(q2), round_to_u8(q3)],
            ];
            narrow_quarters::<V>(quarters).store(&mut self.dst[x..x + V::LANES]);
            x += V::LANES;
        }
        x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The original scalar recursion, row by row then column by column.
    fn reference(src: &[u8], width: usize, height: usize, alpha: f32) -> Vec<u8> {
        let mut temp = vec![0.0f32; width * height];
        for y in 0..height {
            let mut line: Vec<f32> = src[y * width..][..width]
                .iter()
                .map(|v| f32::from(*v))
                .collect();
            scalar_line(&mut line, alpha);
            temp[y * width..][..width].copy_from_slice(&line);
        }
        for x in 0..width {
            let mut column: Vec<f32> = (0..height).map(|y| temp[y * width + x]).collect();
            scalar_line(&mut column, alpha);
            for (y, value) in column.iter().enumerate() {
                temp[y * width + x] = *value;
            }
        }
        temp.iter()
            .map(|value| value.round().clamp(0.0, 255.0) as u8)
            .collect()
    }

    fn scalar_line(line: &mut [f32], alpha: f32) {
        if line.len() <= 1 {
            return;
        }
        for index in 1..line.len() {
            line[index] = line[index - 1] + alpha * (line[index] - line[index - 1]);
        }
        for index in (0..line.len() - 1).rev() {
            line[index] = line[index + 1] + alpha * (line[index] - line[index + 1]);
        }
    }

    /// The vertical pass and rounding of [`reference`] from the same
    /// horizontal result, on the vector route.
    fn vector_pipeline(src: &[u8], width: usize, height: usize, alpha: f32) -> Vec<u8> {
        let mut temp: Vec<f32> = Vec::with_capacity(width * height);
        for y in 0..height {
            let mut line: Vec<f32> = src[y * width..][..width]
                .iter()
                .map(|v| f32::from(*v))
                .collect();
            scalar_line(&mut line, alpha);
            temp.extend_from_slice(&line);
        }
        smooth_columns(&mut temp, width, height, alpha);
        let mut out = vec![0u8; width * height];
        for y in 0..height {
            let row = &temp[y * width..][..width];
            let dst = &mut out[y * width..][..width];
            let done = dispatch(Round {
                src: row,
                dst: &mut *dst,
            })
            .0;
            round_row_scalar(row, dst, done);
        }
        out
    }

    #[test]
    fn vertical_pass_and_rounding_match_the_scalar_recursion() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.filter.blur_gaussian",
                    daedalus_accel::Backend::Neon32,
                ),
                ("eidos.filter.blur_gaussian", daedalus_accel::Backend::Rvv),
                (
                    "eidos.filter.blur_gaussian",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.filter.blur_gaussian",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.filter.blur_gaussian",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                for (width, height) in [
                    (1, 1),
                    (1, 9),
                    (2, 3),
                    (3, 2),
                    (7, 5),
                    (8, 4),
                    (9, 3),
                    (15, 6),
                    (16, 2),
                    (17, 9),
                    (33, 4),
                    (65, 7),
                    (257, 3),
                    (640, 5),
                ] {
                    for alpha in [0.05f32, 0.4, 0.9] {
                        let src: Vec<u8> = (0..width * height)
                            .map(|i| match i % 11 {
                                0 => 0,
                                1 => 255,
                                _ => ((i * 37 + width) % 256) as u8,
                            })
                            .collect();
                        assert_eq!(
                            vector_pipeline(&src, width, height, alpha),
                            reference(&src, width, height, alpha),
                            "{width}x{height} alpha={alpha}"
                        );
                    }
                }
            },
        );
    }

    #[test]
    fn vector_rounding_matches_round_then_clamp_at_ties_and_bounds() {
        let values: Vec<f32> = (-40..=2100)
            .map(|k| k as f32 * 0.125)
            .chain([0.49999997, 0.5, 1.5, 254.5, 255.49998, -0.5, -0.49999997])
            .collect();
        for width in [1usize, 3, 8, 16, 31, 257] {
            for chunk in values.chunks(width) {
                let mut out = vec![0u8; chunk.len()];
                let done = dispatch(Round {
                    src: chunk,
                    dst: &mut out,
                })
                .0;
                round_row_scalar(chunk, &mut out, done);
                let expected: Vec<u8> = chunk
                    .iter()
                    .map(|v| v.round().clamp(0.0, 255.0) as u8)
                    .collect();
                assert_eq!(out, expected, "width {width}");
            }
        }
    }
}
