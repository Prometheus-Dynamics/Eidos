#![allow(unsafe_code)]
//! The 7-tap Gaussian passes on NEON (8 outputs a step, two 4-lane
//! vectors), with the scalar pass's operation order (separate multiplies
//! and adds, never `vfma`), and the vertical resize pass (integer, exact).

use core::arch::aarch64::{
    float32x4_t, uint8x8_t, uint8x16x2_t, uint16x8_t, uint16x8x2_t, vaddq_f32, vaddq_u16,
    vaddq_u32, vcombine_u16, vcvtnq_s32_f32, vcvtq_f32_u32, vdupq_n_f32, vdupq_n_u16, vdupq_n_u32,
    vextq_f32, vget_high_u8, vget_high_u16, vget_low_u8, vget_low_u16, vld1_u8, vld1q_f32,
    vld1q_u8, vld2q_u16, vmlal_u16, vmovl_u8, vmovl_u16, vmull_u16, vmulq_f32, vmulq_u16,
    vqmovn_u16, vqmovn_u32, vqmovun_s32, vqtbl2q_u8, vreinterpretq_u16_u8, vshrq_n_u32, vst1_u8,
    vst1q_f32, vst1q_u16,
};

use super::GAUSSIAN_7;

pub(crate) fn blur_row(src: &[u8], dst: &mut [f32]) -> usize {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { blur_row_neon(src, dst) }
}

pub(crate) fn blur_column(rows: &[&[f32]; 7], dst: &mut [u8]) -> usize {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { blur_column_neon(rows, dst) }
}

/// 8 bytes widened to two `f32` vectors.
#[inline]
#[target_feature(enable = "neon")]
fn widen8(v: uint8x8_t) -> [float32x4_t; 2] {
    let w = vmovl_u8(v);
    [
        vcvtq_f32_u32(vmovl_u16(vget_low_u16(w))),
        vcvtq_f32_u32(vmovl_u16(vget_high_u16(w))),
    ]
}

/// Eight outputs a step from a sliding 16-byte window (carrying the upper 8
/// widened floats into the next iteration, so each byte is loaded and widened
/// once instead of twice). Each output is `k0 s0`, then `+ k1 s1` and so on,
/// matching the scalar pass bit for bit.
#[target_feature(enable = "neon")]
unsafe fn blur_row_neon(src: &[u8], dst: &mut [f32]) -> usize {
    let k = GAUSSIAN_7.map(|v| vdupq_n_f32(v));
    let n = dst.len().min(src.len().saturating_sub(8));
    if n < 8 {
        return 0;
    }
    let sp = src.as_ptr();
    let dp = dst.as_mut_ptr();
    // SAFETY: `n >= 8`, so `src.len() >= 16`.
    let [mut f0, mut f1] = widen8(unsafe { vld1_u8(sp) });
    let mut x = 0;
    while x + 8 <= n {
        // SAFETY: `x + 16 <= n + 8 <= src.len()`.
        let [f2, f3] = widen8(unsafe { vld1_u8(sp.add(x + 8)) });
        // Each tap's window, sources `x + t .. x + t + 8`, in two vectors.
        let (mut lo, mut hi) = (vmulq_f32(k[0], f0), vmulq_f32(k[0], f1));
        let (a, b) = (vextq_f32::<1>(f0, f1), vextq_f32::<1>(f1, f2));
        lo = vaddq_f32(lo, vmulq_f32(k[1], a));
        hi = vaddq_f32(hi, vmulq_f32(k[1], b));
        let (a, b) = (vextq_f32::<2>(f0, f1), vextq_f32::<2>(f1, f2));
        lo = vaddq_f32(lo, vmulq_f32(k[2], a));
        hi = vaddq_f32(hi, vmulq_f32(k[2], b));
        let (a, b) = (vextq_f32::<3>(f0, f1), vextq_f32::<3>(f1, f2));
        lo = vaddq_f32(lo, vmulq_f32(k[3], a));
        hi = vaddq_f32(hi, vmulq_f32(k[3], b));
        // Taps 4..6 start in the second vector.
        lo = vaddq_f32(lo, vmulq_f32(k[4], f1));
        hi = vaddq_f32(hi, vmulq_f32(k[4], f2));
        let (a, b) = (vextq_f32::<1>(f1, f2), vextq_f32::<1>(f2, f3));
        lo = vaddq_f32(lo, vmulq_f32(k[5], a));
        hi = vaddq_f32(hi, vmulq_f32(k[5], b));
        let (a, b) = (vextq_f32::<2>(f1, f2), vextq_f32::<2>(f2, f3));
        lo = vaddq_f32(lo, vmulq_f32(k[6], a));
        hi = vaddq_f32(hi, vmulq_f32(k[6], b));
        // SAFETY: `x + 8 <= n <= dst.len()`.
        unsafe {
            vst1q_f32(dp.add(x), lo);
            vst1q_f32(dp.add(x + 4), hi);
        }
        f0 = f2;
        f1 = f3;
        x += 8;
    }
    x
}

#[target_feature(enable = "neon")]
unsafe fn blur_column_neon(rows: &[&[f32]; 7], dst: &mut [u8]) -> usize {
    let k = GAUSSIAN_7.map(|v| vdupq_n_f32(v));
    let n = dst.len();
    // Every row holds `n` columns, checked here rather than per load.
    let rows = rows.map(|row| &row[..n]);
    let load = |row: &[f32], x: usize| {
        debug_assert!(x + 4 <= row.len());
        // SAFETY: the loop below keeps `x + 4 <= n`, the length of `row`.
        unsafe { vld1q_f32(row.as_ptr().add(x)) }
    };
    let sum4 = |x: usize| {
        let mut sum = vmulq_f32(k[3], load(rows[3], x));
        for i in 1..4 {
            sum = vaddq_f32(
                sum,
                vmulq_f32(
                    k[3 + i],
                    vaddq_f32(load(rows[3 + i], x), load(rows[3 - i], x)),
                ),
            );
        }
        // Round half to even, then saturate to 16 bits (and below to u8).
        vqmovun_s32(vcvtnq_s32_f32(sum))
    };
    let mut x = 0;
    while x + 8 <= n {
        let bytes = vqmovn_u16(vcombine_u16(sum4(x), sum4(x + 4)));
        let out = &mut dst[x..x + 8];
        // SAFETY: `out` holds 8 bytes.
        unsafe { vst1_u8(out.as_mut_ptr(), bytes) };
        x += 8;
    }
    x
}

/// `column[i] = c0 a[i] + c1 b[i]` (no overflow: `c0 + c1 = 256`) for the
/// first whole blocks of 16; returns how many it wrote.
pub(crate) fn resize_column(a: &[u8], b: &[u8], c0: u16, c1: u16, column: &mut [u16]) -> usize {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { resize_column_neon(a, b, c0, c1, column) }
}

#[target_feature(enable = "neon")]
fn resize_column_neon(a: &[u8], b: &[u8], c0: u16, c1: u16, column: &mut [u16]) -> usize {
    let (w0, w1) = (vdupq_n_u16(c0), vdupq_n_u16(c1));
    let n = column.len().min(a.len()).min(b.len());
    let mut x = 0;
    while x + 16 <= n {
        let (a, b) = (&a[x..x + 16], &b[x..x + 16]);
        // SAFETY: `a` and `b` hold 16 bytes.
        let (a, b) = unsafe { (vld1q_u8(a.as_ptr()), vld1q_u8(b.as_ptr())) };
        let lo = vaddq_u16(
            vmulq_u16(vmovl_u8(vget_low_u8(a)), w0),
            vmulq_u16(vmovl_u8(vget_low_u8(b)), w1),
        );
        let hi = vaddq_u16(
            vmulq_u16(vmovl_u8(vget_high_u8(a)), w0),
            vmulq_u16(vmovl_u8(vget_high_u8(b)), w1),
        );
        let out = &mut column[x..x + 16];
        // SAFETY: `out` holds 16 words.
        unsafe {
            vst1q_u16(out.as_mut_ptr(), lo);
            vst1q_u16(out.as_mut_ptr().add(8), hi);
        }
        x += 16;
    }
    x
}

/// The horizontal pass of 8 outputs of a level: `base`, the first source
/// column, and per output lane the byte indices (into the 16 source
/// columns from `base`, as 32 bytes) of its two columns' halfwords;
/// `base == u32::MAX` when the block spans more than 16 columns.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RowBlock {
    base: u32,
    left: [u8; 16],
    right: [u8; 16],
}

/// The blocks of 8 outputs over `offsets` (each output's left source
/// column); a partial last block is left to the scalar pass.
pub(crate) fn plan_row(offsets: &[u32], plan: &mut alloc::vec::Vec<RowBlock>) {
    plan.clear();
    for block in offsets.chunks_exact(8) {
        let base = block[0];
        let span = block
            .iter()
            .map(|&o| o.wrapping_sub(base))
            .max()
            .unwrap_or(0);
        if block.iter().any(|&o| o < base) || span > 14 {
            plan.push(RowBlock {
                base: u32::MAX,
                left: [0; 16],
                right: [0; 16],
            });
            continue;
        }
        let mut left = [0u8; 16];
        let mut right = [0u8; 16];
        for (j, &o) in block.iter().enumerate() {
            let i = (o - base) as u8;
            left[2 * j] = 2 * i;
            left[2 * j + 1] = 2 * i + 1;
            right[2 * j] = 2 * i + 2;
            right[2 * j + 1] = 2 * i + 3;
        }
        plan.push(RowBlock { base, left, right });
    }
}

/// `out[x] = (w0 column[o] + w1 column[o + 1] + 2^15) >> 16`, saturated to
/// u8 (`[w0, w1] = weights[x]`, `o` the planned offsets) for the planned
/// blocks; returns the outputs it wrote (the first unplanned block ends
/// the run).
pub(crate) fn resize_row(
    column: &[u16],
    weights: &[[u16; 2]],
    plan: &[RowBlock],
    out: &mut [u8],
) -> usize {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { resize_row_neon(column, weights, plan, out) }
}

/// One planned block's two source halfword vectors and its de-interleaved
/// weights, or `None` where the run ends (an unplanned block, or the window,
/// the outputs or the weights would run past their slices).
#[inline(always)]
fn load_block(
    column: &[u16],
    weights: &[[u16; 2]],
    block: &RowBlock,
    x: usize,
    out_len: usize,
) -> Option<(uint16x8_t, uint16x8_t, uint16x8x2_t)> {
    let base = block.base as usize;
    if block.base == u32::MAX
        || base + 16 > column.len()
        || x + 8 > out_len
        || x + 8 > weights.len()
    {
        return None;
    }
    let window = &column[base..base + 16];
    let w = &weights[x..x + 8];
    // SAFETY: `window` holds 16 halfwords (32 bytes), `w` 8 weight pairs and
    // the plan's indices are below 32; NEON is part of the AArch64 baseline.
    unsafe {
        let bytes = window.as_ptr() as *const u8;
        let table = uint8x16x2_t(vld1q_u8(bytes), vld1q_u8(bytes.add(16)));
        Some((
            vreinterpretq_u16_u8(vqtbl2q_u8(table, vld1q_u8(block.left.as_ptr()))),
            vreinterpretq_u16_u8(vqtbl2q_u8(table, vld1q_u8(block.right.as_ptr()))),
            vld2q_u16(w.as_ptr() as *const u16),
        ))
    }
}

/// The 8 outputs of a loaded block: `w.0` the left weights, `w.1` the right
/// ones (de-interleaved).
#[inline(always)]
fn finish_block((left, right, w): (uint16x8_t, uint16x8_t, uint16x8x2_t)) -> uint8x8_t {
    // SAFETY: NEON is part of the AArch64 baseline; register-only intrinsics.
    unsafe {
        let round = vdupq_n_u32(1 << 15);
        let lo = vshrq_n_u32::<16>(vaddq_u32(
            vmlal_u16(
                vmull_u16(vget_low_u16(w.0), vget_low_u16(left)),
                vget_low_u16(w.1),
                vget_low_u16(right),
            ),
            round,
        ));
        let hi = vshrq_n_u32::<16>(vaddq_u32(
            vmlal_u16(
                vmull_u16(vget_high_u16(w.0), vget_high_u16(left)),
                vget_high_u16(w.1),
                vget_high_u16(right),
            ),
            round,
        ));
        vqmovn_u16(vcombine_u16(vqmovn_u32(lo), vqmovn_u32(hi)))
    }
}

/// Two blocks a step: both blocks' loads (each a dependent chain from the
/// planned base through the window to the table lookups) are issued before
/// either block's arithmetic, so one block's load latency hides behind the
/// other's work. That pays on every core class: llvm-mca cycles per 8
/// outputs against one block a step, 2026-11-11: Cortex-A55 59 -> 50.5,
/// A53 75 -> 57, A76 31.1 -> 16.5 (four blocks a step: 46, 46, 16.5; not
/// kept). Written, untested on board.
#[target_feature(enable = "neon")]
fn resize_row_neon(
    column: &[u16],
    weights: &[[u16; 2]],
    plan: &[RowBlock],
    out: &mut [u8],
) -> usize {
    let (mut x, mut i) = (0, 0);
    while i < plan.len() {
        let Some(first) = load_block(column, weights, &plan[i], x, out.len()) else {
            break;
        };
        if let Some(second) = plan
            .get(i + 1)
            .and_then(|block| load_block(column, weights, block, x + 8, out.len()))
        {
            let (a, b) = (finish_block(first), finish_block(second));
            // SAFETY: `load_block` checked `x + 16 <= out.len()` (the second block's end).
            unsafe {
                vst1_u8(out.as_mut_ptr().add(x), a);
                vst1_u8(out.as_mut_ptr().add(x + 8), b);
            }
            x += 16;
            i += 2;
            continue;
        }
        // SAFETY: `load_block` checked `x + 8 <= out.len()`.
        unsafe { vst1_u8(out.as_mut_ptr().add(x), finish_block(first)) };
        x += 8;
        break;
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pyramid::{Pyramid, blur_column_scalar, blur_row_scalar};
    use crate::route::Route;
    use eidos_frame::BorrowedLuma;

    fn bytes(n: usize, seed: u64) -> Vec<u8> {
        let mut state = seed | 1;
        (0..n)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state as u8
            })
            .collect()
    }

    /// Multiples of a quarter in `[-40, 330)`: ties to round, and values
    /// past both ends of `u8` to saturate.
    fn floats(n: usize, seed: u64) -> Vec<f32> {
        bytes(n * 2, seed)
            .chunks_exact(2)
            .map(|p| f32::from(u16::from_le_bytes([p[0], p[1]]) % 1480) * 0.25 - 40.0)
            .collect()
    }

    /// The row kernel writes `..done`; the scalar pass finishes the row, and
    /// the whole row equals the scalar row. Returns the columns written.
    #[test]
    fn neon_feature_pyramid_matches_scalar_blur_row() {
        crate::accel::conform(
            "eidos.features.feature_pyramid",
            daedalus_accel::Backend::Neon64,
            || {
                let mut covered = 0;
                for n in [7usize, 9, 16, 17, 31, 33, 65, 70, 130] {
                    for seed in 1..4u64 {
                        let src = bytes(n + 6, seed * 7 + n as u64);
                        let mut want = vec![0f32; n];
                        blur_row_scalar(&src, &mut want, 0);
                        let mut got = vec![-1f32; n];
                        let done = blur_row(&src, &mut got);
                        assert!(done <= n, "n {n}");
                        covered += done;
                        blur_row_scalar(&src, &mut got, done);
                        assert_eq!(got, want, "n {n} seed {seed} done {done}");
                    }
                }
                assert!(covered > 0, "the NEON row kernel covered no columns");
            },
        );
    }

    #[test]
    fn neon_feature_pyramid_matches_scalar_blur_column() {
        crate::accel::conform(
            "eidos.features.feature_pyramid",
            daedalus_accel::Backend::Neon64,
            || {
                let mut covered = 0;
                for n in [7usize, 9, 16, 17, 31, 33, 65, 70, 130] {
                    for seed in 1..4u64 {
                        let data: Vec<Vec<f32>> = (0..7)
                            .map(|i| floats(n, seed * 11 + i as u64 + n as u64))
                            .collect();
                        let rows: [&[f32]; 7] = core::array::from_fn(|i| &data[i][..]);
                        let mut want = vec![0u8; n];
                        blur_column_scalar(&rows, &mut want, 0);
                        let mut got = vec![0u8; n];
                        let done = blur_column(&rows, &mut got);
                        assert!(done <= n, "n {n}");
                        covered += done;
                        blur_column_scalar(&rows, &mut got, done);
                        assert_eq!(got, want, "n {n} seed {seed} done {done}");
                    }
                }
                assert!(covered > 0, "the NEON column kernel covered no columns");
            },
        );
    }

    /// The NEON resize passes (`resize_column`, and `resize_row` over the
    /// planned blocks) inside `Pyramid::build`: every level's pixels equal
    /// the scalar build's, at odd widths whose blocks stop early.
    #[test]
    fn neon_feature_pyramid_matches_scalar_resize_levels() {
        crate::accel::conform(
            "eidos.features.feature_pyramid",
            daedalus_accel::Backend::Neon64,
            || {
                for (w, h) in [
                    (7usize, 9usize),
                    (9, 11),
                    (17, 13),
                    (31, 12),
                    (33, 20),
                    (65, 17),
                    (97, 23),
                ] {
                    let pixels = bytes(w * h, (w * 31 + h) as u64);
                    let image = BorrowedLuma::tight_grey(&pixels, w, h).expect("image");
                    for scale in [1.2f32, 1.5, 2.0] {
                        let mut want = Pyramid::default();
                        want.build(&image, 4, scale, 5, Route::Scalar);
                        let mut got = Pyramid::default();
                        got.build(&image, 4, scale, 5, Route::Neon);
                        for level in 0..4 {
                            let info = want.levels[level];
                            if info.width == 0 || info.height == 0 {
                                continue;
                            }
                            let (a, b) = (got.padded(level), want.padded(level));
                            for y in -5..info.height as isize + 5 {
                                for x in -5..info.width as isize + 5 {
                                    assert_eq!(
                                        a.at(x, y),
                                        b.at(x, y),
                                        "{w}x{h} scale {scale} level {level} ({x}, {y})"
                                    );
                                }
                            }
                        }
                    }
                }
            },
        );
    }
}
