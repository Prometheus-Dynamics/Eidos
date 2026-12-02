#![allow(unsafe_code)]
//! ORB's per-keypoint sums on NEON: the Harris block's Sobel sums and the
//! centroid moments in integer lanes (exact), and the descriptor tests'
//! rotated points in `f32` lanes with the scalar code's operations
//! (separate multiplies and adds, rounding half to even).

use core::arch::aarch64::{
    int16x8_t, int32x4_t, vaddq_f32, vaddq_s16, vaddvq_s32, vandq_s16, vcleq_s16, vcvtnq_s32_f32,
    vdupq_n_f32, vdupq_n_s16, vdupq_n_s32, vget_high_s16, vget_high_u8, vget_low_s16, vget_low_u8,
    vld1_u8, vld1q_f32, vld1q_s16, vld1q_u8, vmlal_n_s16, vmlal_s16, vmlaq_s32, vmovl_u8,
    vmulq_f32, vreinterpretq_s16_u16, vshlq_n_s16, vst1q_s32, vsubq_f32, vsubq_s16,
};

use crate::pyramid::PaddedView;

/// Bytes widened to `i16` lanes (8 from a 64-bit load).
#[target_feature(enable = "neon")]
fn widen8(bytes: &[u8]) -> int16x8_t {
    let lanes = &bytes[..8];
    // SAFETY: `lanes` holds 8 bytes.
    vreinterpretq_s16_u16(vmovl_u8(unsafe { vld1_u8(lanes.as_ptr()) }))
}

/// `super::harris_sums` with 8-lane `i16` rows (the eighth lane masked
/// off): per padded row `d = p(x + 1) - p(x - 1)` and `s = p(x - 1) +
/// 2 p(x) + p(x + 1)`, then `ix = d(y - 1) + 2 d(y) + d(y + 1)` and `iy =
/// s(y + 1) - s(y - 1)`, the same integers. `None` when the block's
/// neighbourhood leaves the padded level.
pub(crate) fn harris_sums(image: PaddedView<'_>, x0: isize, y0: isize) -> Option<(i32, i32, i32)> {
    let (data, origin, stride) = image.raw();
    let s = stride as isize;
    let first = origin as isize + (y0 - 4) * s + x0 - 4;
    let last = origin as isize + (y0 + 4) * s + x0 + 6;
    if first < 0 || last > data.len() as isize {
        return None;
    }
    // SAFETY: NEON is part of the AArch64 baseline.
    Some(unsafe { harris_sums_neon(data, first as usize, stride) })
}

#[target_feature(enable = "neon")]
fn harris_sums_neon(data: &[u8], first: usize, stride: usize) -> (i32, i32, i32) {
    let rows: [(int16x8_t, int16x8_t); 9] = core::array::from_fn(|r| {
        let at = first + r * stride;
        let (l, c, rr) = (
            widen8(&data[at..]),
            widen8(&data[at + 1..]),
            widen8(&data[at + 2..]),
        );
        (
            vsubq_s16(rr, l),
            vaddq_s16(vaddq_s16(l, rr), vshlq_n_s16::<1>(c)),
        )
    });
    let keep_lanes: [i16; 8] = [-1, -1, -1, -1, -1, -1, -1, 0];
    // SAFETY: `keep_lanes` holds 8 halfwords.
    let keep = unsafe { vld1q_s16(keep_lanes.as_ptr()) };
    let zero = vdupq_n_s32(0);
    let (mut a, mut b, mut c) = (zero, zero, zero);
    for y in 1..8 {
        let ix = vaddq_s16(
            vaddq_s16(rows[y - 1].0, rows[y + 1].0),
            vshlq_n_s16::<1>(rows[y].0),
        );
        let iy = vsubq_s16(rows[y + 1].1, rows[y - 1].1);
        let (ix, iy) = (vandq_s16(ix, keep), vandq_s16(iy, keep));
        let (xl, xh, yl, yh) = (
            vget_low_s16(ix),
            vget_high_s16(ix),
            vget_low_s16(iy),
            vget_high_s16(iy),
        );
        a = vmlal_s16(vmlal_s16(a, xl, xl), xh, xh);
        b = vmlal_s16(vmlal_s16(b, yl, yl), yh, yh);
        c = vmlal_s16(vmlal_s16(c, xl, yl), xh, yh);
    }
    (vaddvq_s32(a), vaddvq_s32(b), vaddvq_s32(c))
}

/// `super::ic_moments` for patches up to 31 wide: 32 columns a row (`u =
/// -15 ..= 16`), widened to `i16`, with weights `u` where `|u|` is within
/// the row's half-width and 0 elsewhere. `None` for wider patches or when
/// the patch leaves the padded level.
pub(crate) fn ic_moments(
    image: PaddedView<'_>,
    x: isize,
    y: isize,
    umax: &[i32],
    half_patch: usize,
) -> Option<(i32, i32)> {
    if half_patch > 15 || umax.len() <= half_patch {
        return None;
    }
    let (data, origin, stride) = image.raw();
    let (s, h) = (stride as isize, half_patch as isize);
    let centre = origin as isize + y * s + x;
    if centre - h * s - 15 < 0 || centre + h * s + 17 > data.len() as isize {
        return None;
    }
    // SAFETY: NEON is part of the AArch64 baseline.
    Some(unsafe { ic_moments_neon(data, centre as usize, stride, umax, half_patch) })
}

#[target_feature(enable = "neon")]
fn ic_moments_neon(
    data: &[u8],
    centre: usize,
    stride: usize,
    umax: &[i32],
    half_patch: usize,
) -> (i32, i32) {
    // Lane `i` of vector `q` is column `u = 8 q + i - 15`.
    let columns: [[i16; 8]; 4] =
        core::array::from_fn(|q| core::array::from_fn(|i| (8 * q + i) as i16 - 15));
    // SAFETY: every row of `columns` holds 8 halfwords.
    let u: [int16x8_t; 4] = core::array::from_fn(|q| unsafe { vld1q_s16(columns[q].as_ptr()) });
    let distance: [[i16; 8]; 4] = columns.map(|row| row.map(i16::abs));
    // SAFETY: as above.
    let reach: [int16x8_t; 4] =
        core::array::from_fn(|q| unsafe { vld1q_s16(distance[q].as_ptr()) });
    // The row's 32 pixels from column -15, widened.
    let load = |at: usize| -> [int16x8_t; 4] {
        let bytes = &data[at - 15..at + 17];
        // SAFETY: `bytes` holds 32 bytes.
        let (lo, hi) = unsafe { (vld1q_u8(bytes.as_ptr()), vld1q_u8(bytes.as_ptr().add(16))) };
        [
            vreinterpretq_s16_u16(vmovl_u8(vget_low_u8(lo))),
            vreinterpretq_s16_u16(vmovl_u8(vget_high_u8(lo))),
            vreinterpretq_s16_u16(vmovl_u8(vget_low_u8(hi))),
            vreinterpretq_s16_u16(vmovl_u8(vget_high_u8(hi))),
        ]
    };
    // Weights `u` within half-width `d`, else 0; and the matching mask.
    let within = |d: i32| -> ([int16x8_t; 4], [int16x8_t; 4]) {
        let limit = vdupq_n_s16(d as i16);
        let mask: [int16x8_t; 4] =
            core::array::from_fn(|q| vreinterpretq_s16_u16(vcleq_s16(reach[q], limit)));
        (core::array::from_fn(|q| vandq_s16(u[q], mask[q])), mask)
    };
    let zero = vdupq_n_s32(0);
    let mut m10 = zero;
    let mut m01 = zero;
    // `acc += w . p` over the four vectors, in `i32` lanes.
    let dot = |acc: int32x4_t, w: &[int16x8_t; 4], p: &[int16x8_t; 4]| {
        let mut acc = acc;
        for q in 0..4 {
            acc = vmlal_s16(acc, vget_low_s16(w[q]), vget_low_s16(p[q]));
            acc = vmlal_s16(acc, vget_high_s16(w[q]), vget_high_s16(p[q]));
        }
        acc
    };
    let (w0, _) = within(half_patch as i32);
    m10 = dot(m10, &w0, &load(centre));
    for v in 1..=half_patch {
        let (w, mask) = within(umax[v]);
        let (p, m) = (load(centre + v * stride), load(centre - v * stride));
        // `p + m` (at most 510) weighted by `u`; `p - m` summed over the
        // row's columns (at most 4 x 255 a lane) and weighted by `v`.
        let sum: [int16x8_t; 4] = core::array::from_fn(|q| vaddq_s16(p[q], m[q]));
        m10 = dot(m10, &w, &sum);
        let mut diff = vdupq_n_s16(0);
        for q in 0..4 {
            diff = vaddq_s16(diff, vandq_s16(vsubq_s16(p[q], m[q]), mask[q]));
        }
        m01 = vmlal_n_s16(m01, vget_low_s16(diff), v as i16);
        m01 = vmlal_n_s16(m01, vget_high_s16(diff), v as i16);
    }
    (vaddvq_s32(m01), vaddvq_s32(m10))
}

/// The tests' rotated, rounded point offsets from the keypoint's pixel
/// (`y * row + x`), four tests at a time: `x = px a - py b` and `y = px b +
/// py a` with separate multiplies and adds, rounded half to even
/// (`vcvtn`), as the scalar loop. `sides` is `[first x, first y, second x,
/// second y]`; writes `first` and `second`.
pub(crate) fn rotated_offsets(
    sides: &[alloc::vec::Vec<f32>; 4],
    a: f32,
    b: f32,
    row: i32,
    first: &mut [i32],
    second: &mut [i32],
) {
    // SAFETY: NEON is part of the AArch64 baseline.
    unsafe { rotated_offsets_neon(sides, a, b, row, first, second) }
}

#[target_feature(enable = "neon")]
fn rotated_offsets_neon(
    sides: &[alloc::vec::Vec<f32>; 4],
    a: f32,
    b: f32,
    row: i32,
    first: &mut [i32],
    second: &mut [i32],
) {
    let (va, vb, vrow) = (vdupq_n_f32(a), vdupq_n_f32(b), vdupq_n_s32(row));
    let n = first
        .len()
        .min(second.len())
        .min(sides.iter().map(|s| s.len()).min().unwrap_or(0));
    let load = |values: &[f32], t: usize| {
        let lanes = &values[t..t + 4];
        // SAFETY: `lanes` holds 4 floats.
        unsafe { vld1q_f32(lanes.as_ptr()) }
    };
    let offsets = |xs: &[f32], ys: &[f32], t: usize| {
        let (px, py) = (load(xs, t), load(ys, t));
        let x = vsubq_f32(vmulq_f32(px, va), vmulq_f32(py, vb));
        let y = vaddq_f32(vmulq_f32(px, vb), vmulq_f32(py, va));
        vmlaq_s32(vcvtnq_s32_f32(x), vcvtnq_s32_f32(y), vrow)
    };
    let mut t = 0;
    while t + 4 <= n {
        let (f, s) = (
            offsets(&sides[0], &sides[1], t),
            offsets(&sides[2], &sides[3], t),
        );
        let (fo, so) = (&mut first[t..t + 4], &mut second[t..t + 4]);
        // SAFETY: `fo` and `so` hold 4 words each.
        unsafe {
            vst1q_s32(fo.as_mut_ptr(), f);
            vst1q_s32(so.as_mut_ptr(), s);
        }
        t += 4;
    }
    for t in t..n {
        let round = |v: f32| crate::image::round_even(v) as i32;
        let (px, py) = (sides[0][t], sides[1][t]);
        first[t] = round(px * b + py * a) * row + round(px * a - py * b);
        let (px, py) = (sides[2][t], sides[3][t]);
        second[t] = round(px * b + py * a) * row + round(px * a - py * b);
    }
}

/// Evaluates the 256 descriptor bit tests from precomputed byte offsets
/// `(first, second)` relative to `(cx, cy)` of `image` (every offset within
/// `±(reach * stride + reach)`). Returns `false` if the patch could leave
/// `image`'s buffer (caller falls back to checked indexing).
pub(crate) fn describe_offsets(
    image: PaddedView<'_>,
    cx: isize,
    cy: isize,
    reach: usize,
    first: &[i32],
    second: &[i32],
    words: &mut [u64],
) -> bool {
    let (data, origin, stride) = image.raw();
    let (r, s) = (reach as isize, stride as isize);
    let centre = origin as isize + cy * s + cx;
    let margin = r * s + r;
    if centre - margin < 0
        || centre + margin >= data.len() as isize
        || first.len() < 256
        || second.len() < 256
        || words.len() < 4
    {
        return false;
    }
    // SAFETY: `centre ± margin` is inside `data` and every offset in `first`
    // and `second` lies within `±margin`.
    unsafe {
        let base = data.as_ptr().offset(centre);
        for w in 0..4 {
            let f = &first[w * 64..(w + 1) * 64];
            let sec = &second[w * 64..(w + 1) * 64];
            let mut bits = 0u64;
            for bit in 0..64 {
                let a = *base.offset(*f.get_unchecked(bit) as isize);
                let b = *base.offset(*sec.get_unchecked(bit) as isize);
                bits |= u64::from(a < b) << bit;
            }
            words[w] = bits;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pyramid::Pyramid;
    use crate::route::Route;
    use crate::types::BinaryDescriptors;
    use crate::{KeyPoint, orb::Sampler};
    use eidos_frame::BorrowedLuma;

    const BORDER: usize = 32;

    fn random(n: usize, seed: u64) -> Vec<u64> {
        let mut state = seed | 1;
        (0..n)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state
            })
            .collect()
    }

    /// Random pixels, one level, padded by `BORDER`, smoothed.
    fn padded_level(width: usize, height: usize, seed: u64) -> Pyramid {
        let pixels: Vec<u8> = random(width * height, seed)
            .iter()
            .map(|&v| v as u8)
            .collect();
        let image = BorrowedLuma::tight_grey(&pixels, width, height).expect("image");
        let mut pyramid = Pyramid::default();
        pyramid.build(&image, 1, 1.0, BORDER, Route::Scalar);
        pyramid.smooth(Route::Scalar);
        pyramid
    }

    #[test]
    fn neon_orb_matches_scalar_harris_sums() {
        crate::accel::conform(
            "eidos.features.orb",
            daedalus_accel::Backend::Neon64,
            || {
                let mut reached = 0;
                for (width, height) in [(37usize, 21usize), (45, 33), (67, 17)] {
                    for seed in 1..4u64 {
                        let pyramid = padded_level(width, height, seed * 13 + width as u64);
                        let view = pyramid.padded(0);
                        for y0 in 0..height as isize {
                            for x0 in 0..width as isize {
                                if let Some(got) = harris_sums(view, x0, y0) {
                                    let want = super::super::harris_sums(view, x0, y0);
                                    assert_eq!(got, want, "{width}x{height} at ({x0}, {y0})");
                                    reached += 1;
                                }
                            }
                        }
                    }
                }
                assert!(reached > 0, "the NEON Harris kernel never ran in bounds");
            },
        );
    }

    #[test]
    fn neon_orb_matches_scalar_ic_moments() {
        crate::accel::conform(
            "eidos.features.orb",
            daedalus_accel::Backend::Neon64,
            || {
                let mut reached = 0;
                for half in [1usize, 2, 3, 5, 7, 9, 12, 15] {
                    let umax = super::super::circle_rows(half);
                    for (width, height) in [(41usize, 27usize), (33, 35)] {
                        let pyramid = padded_level(width, height, 97 + half as u64);
                        let view = pyramid.padded(0);
                        for y in -(half as isize)..(height + half) as isize {
                            for x in -(half as isize)..(width + half) as isize {
                                if let Some(got) = ic_moments(view, x, y, &umax, half) {
                                    let want = super::super::ic_moments(view, x, y, &umax, half);
                                    assert_eq!(got, want, "half {half} at ({x}, {y})");
                                    reached += 1;
                                }
                            }
                        }
                    }
                }
                assert!(reached > 0, "the NEON moments kernel never ran in bounds");
            },
        );
    }

    /// The rotated offsets (four tests a step, rounding half to even) equal
    /// the scalar offsets, on lengths with and without a tail.
    #[test]
    fn neon_orb_matches_scalar_rotated_offsets() {
        crate::accel::conform(
            "eidos.features.orb",
            daedalus_accel::Backend::Neon64,
            || {
                let row = 97i32;
                for n in [3usize, 4, 17, 255, 256] {
                    for deg in [0.0f32, 37.0, 180.0, 291.5] {
                        let angle = deg * (core::f64::consts::PI / 180.0) as f32;
                        let (a, b) = (f64::from(angle).cos() as f32, f64::from(angle).sin() as f32);
                        let sides: [Vec<f32>; 4] = core::array::from_fn(|i| {
                            random(n, n as u64 * 4 + i as u64)
                                .iter()
                                .map(|&v| (v % 3300) as f32 / 100.0 - 16.5)
                                .collect()
                        });
                        let (mut first, mut second) = (vec![i32::MIN; n], vec![i32::MIN; n]);
                        rotated_offsets(&sides, a, b, row, &mut first, &mut second);
                        for t in 0..n {
                            let round = |v: f32| crate::image::round_even(v) as i32;
                            let (px, py) = (sides[0][t], sides[1][t]);
                            assert_eq!(
                                first[t],
                                round(px * b + py * a) * row + round(px * a - py * b),
                                "first {t} of {n}"
                            );
                            let (px, py) = (sides[2][t], sides[3][t]);
                            assert_eq!(
                                second[t],
                                round(px * b + py * a) * row + round(px * a - py * b),
                                "second {t} of {n}"
                            );
                        }
                    }
                }
            },
        );
    }

    /// The NEON descriptor path (rotated offsets and the bit tests) writes
    /// the scalar descriptor words, upright (BRIEF) and rotated (ORB), on
    /// several patch sizes.
    #[test]
    fn neon_brief_matches_scalar_words() {
        crate::accel::conform(
            "eidos.features.brief",
            daedalus_accel::Backend::Neon64,
            || {
                let pyramid = padded_level(96, 80, 5);
                let mut described = 0;
                for patch in [31u32, 15, 9] {
                    for steered in [false, true] {
                        let mut sampler = Sampler::new(patch);
                        let mut k = 0usize;
                        for x in (20..70).step_by(7) {
                            for y in (16..60).step_by(9) {
                                k += 1;
                                let keypoint = KeyPoint {
                                    angle: (k * 37 % 360) as f32,
                                    ..KeyPoint::new(x as f32, y as f32, 7.0)
                                };
                                let mut scalar = BinaryDescriptors::new(32);
                                sampler.describe(
                                    &pyramid,
                                    &[keypoint],
                                    &mut scalar,
                                    steered,
                                    Route::Scalar,
                                );
                                let mut neon = BinaryDescriptors::new(32);
                                sampler.describe(
                                    &pyramid,
                                    &[keypoint],
                                    &mut neon,
                                    steered,
                                    Route::Neon,
                                );
                                assert_eq!(
                                    neon.row(0),
                                    scalar.row(0),
                                    "patch {patch} steered {steered} at ({x}, {y})"
                                );
                                described += 1;
                            }
                        }
                    }
                }
                assert!(described > 0);
            },
        );
    }
}
