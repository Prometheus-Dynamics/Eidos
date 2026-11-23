#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! ORB's per-keypoint sums on 32-bit ARM NEON (inline assembly, `.fpu
//! neon`; NEON detected at run time by `eidos_frame::armv7`, the scalar code
//! without it). Written, untested on board.
//!
//! The Harris block's Sobel sums and the centroid moments run in integer
//! lanes (exact). The descriptor tests' rotated points run in `f32` lanes
//! with the scalar code's operations (separate multiplies and adds,
//! rounding half to even through `2^23`), behind a guard against NEON's
//! flush-to-zero (see [`rotated_offsets`]).

use core::arch::asm;

use crate::pyramid::PaddedView;
pub(super) use eidos_frame::armv7::available;

/// One padded row's differences `d = p(x + 1) - p(x - 1)` (into `q8`) and
/// sums `s = p(x - 1) + 2 p(x) + p(x + 1)` (into `q9`), eight lanes from
/// `{p}`, which moves on a row.
macro_rules! harris_row {
    () => {
        concat!(
            "vld1.8 {{d0}}, [{p}]\n",
            "add {t}, {p}, #1\n",
            "vld1.8 {{d1}}, [{t}]\n",
            "add {t}, {p}, #2\n",
            "vld1.8 {{d2}}, [{t}]\n",
            "add {p}, {p}, {s}\n",
            "vsubl.u8 q8, d2, d0\n",
            "vaddl.u8 q9, d0, d2\n",
            "vshll.u8 q10, d1, #1\n",
            "vadd.i16 q9, q9, q10\n",
        )
    };
}

/// `super::harris_sums` with 8-lane `i16` rows (the eighth lane masked off),
/// as the NEON64 kernel: `ix = d(y - 1) + 2 d(y) + d(y + 1)` and
/// `iy = s(y + 1) - s(y - 1)`, the same integers. `None` without NEON or when the
/// block's neighbourhood leaves the padded level.
pub(super) fn harris_sums(image: PaddedView<'_>, x0: isize, y0: isize) -> Option<(i32, i32, i32)> {
    if !available() {
        return None;
    }
    let (data, origin, stride) = image.raw();
    let s = stride as isize;
    let first = origin as isize + (y0 - 4) * s + x0 - 4;
    let last = origin as isize + (y0 + 4) * s + x0 + 6;
    if first < 0 || last > data.len() as isize {
        return None;
    }
    let keep: [i16; 8] = [-1, -1, -1, -1, -1, -1, -1, 0];
    let (a, b, c): (i32, i32, i32);
    // SAFETY: NEON is present; the nine rows read `first + r * stride ..
    // first + r * stride + 10`, the last ending at `last`, inside `data`.
    unsafe {
        asm!(
            ".fpu neon",
            "vld1.16 {{d24, d25}}, [{keep}]",
            "vmov.i32 q13, #0",
            "vmov.i32 q14, #0",
            "vmov.i32 q15, #0",
            // Rows 0 and 1 into (q4, q5) and (q6, q7).
            harris_row!(),
            "vmov q4, q8",
            "vmov q5, q9",
            harris_row!(),
            "vmov q6, q8",
            "vmov q7, q9",
            "2:",
            harris_row!(),
            "vadd.i16 q10, q4, q8",
            "vshl.i16 q11, q6, #1",
            "vadd.i16 q10, q10, q11",
            "vsub.i16 q11, q9, q5",
            "vand q10, q10, q12",
            "vand q11, q11, q12",
            "vmlal.s16 q13, d20, d20",
            "vmlal.s16 q13, d21, d21",
            "vmlal.s16 q14, d22, d22",
            "vmlal.s16 q14, d23, d23",
            "vmlal.s16 q15, d20, d22",
            "vmlal.s16 q15, d21, d23",
            "vmov q4, q6",
            "vmov q5, q7",
            "vmov q6, q8",
            "vmov q7, q9",
            "subs {k}, {k}, #1",
            "bne 2b",
            "vpadd.i32 d26, d26, d27",
            "vpadd.i32 d28, d28, d29",
            "vpadd.i32 d30, d30, d31",
            "vpadd.i32 d26, d26, d26",
            "vpadd.i32 d28, d28, d28",
            "vpadd.i32 d30, d30, d30",
            "vmov.32 {a}, d26[0]",
            "vmov.32 {b}, d28[0]",
            "vmov.32 {c}, d30[0]",
            p = inout(reg) data.as_ptr().add(first as usize) => _,
            s = in(reg) stride,
            t = out(reg) _,
            k = inout(reg) 7usize => _,
            keep = in(reg) keep.as_ptr(),
            a = out(reg) a,
            b = out(reg) b,
            c = out(reg) c,
            out("d0") _, out("d1") _, out("d2") _,
            out("d8") _, out("d9") _, out("d10") _, out("d11") _, out("d12") _,
            out("d13") _, out("d14") _, out("d15") _, out("d16") _, out("d17") _,
            out("d18") _, out("d19") _, out("d20") _, out("d21") _, out("d22") _,
            out("d23") _, out("d24") _, out("d25") _, out("d26") _, out("d27") _,
            out("d28") _, out("d29") _, out("d30") _, out("d31") _,
            options(nostack, readonly),
        );
    }
    Some((a, b, c))
}

/// The weights and reaches of the 32 columns `u = -15 ..= 16`, interleaved
/// per 8 lanes: `u` of lanes `8q..8q + 8`, then `|u|` of the same lanes.
const MOMENT_TABLE: [i16; 64] = {
    let mut table = [0i16; 64];
    let mut i = 0;
    while i < 32 {
        let u = i as i16 - 15;
        table[(i / 8) * 16 + i % 8] = u;
        table[(i / 8) * 16 + 8 + i % 8] = if u < 0 { -u } else { u };
        i += 1;
    }
    table
};

/// `super::ic_moments` for patches up to 31 wide, as the NEON64 kernel: 32
/// columns a row (`u = -15 ..= 16`) widened to `i16`, weighted by `u` where
/// `|u|` is within the row's half-width; the centre row in scalar code.
/// `None` without NEON, for wider patches or when the patch leaves the
/// padded level.
pub(super) fn ic_moments(
    image: PaddedView<'_>,
    x: isize,
    y: isize,
    umax: &[i32],
    half_patch: usize,
) -> Option<(i32, i32)> {
    if !available() || half_patch > 15 || half_patch == 0 || umax.len() <= half_patch {
        return None;
    }
    if umax[1..=half_patch].iter().any(|&d| !(0..=15).contains(&d)) {
        return None;
    }
    let (data, origin, stride) = image.raw();
    let (s, h) = (stride as isize, half_patch as isize);
    let centre = origin as isize + y * s + x;
    if centre - h * s - 15 < 0 || centre + h * s + 17 > data.len() as isize {
        return None;
    }
    let centre = centre as usize;
    let mut m10 = 0i32;
    for (i, &p) in data[centre - half_patch..=centre + half_patch]
        .iter()
        .enumerate()
    {
        m10 += (i as i32 - h as i32) * i32::from(p);
    }
    let (rows10, m01): (i32, i32);
    // SAFETY: NEON is present; row `v` in `1..=half_patch` reads the 32
    // bytes from `centre +- v * stride - 15`, inside `data` by the check
    // above; `umax[1..=half_patch]` and the table are read in bounds.
    unsafe {
        asm!(
            ".fpu neon",
            "vmov.i32 q2, #0",
            "vmov.i32 q3, #0",
            "2:",
            "ldr {t}, [{um}], #4",
            "vdup.16 q14, {t}",
            "vld1.8 {{d0, d1, d2, d3}}, [{p}]",
            "add {p}, {p}, {s}",
            "vmovl.u8 q4, d0",
            "vmovl.u8 q5, d1",
            "vmovl.u8 q6, d2",
            "vmovl.u8 q7, d3",
            "vld1.8 {{d0, d1, d2, d3}}, [{m}]",
            "sub {m}, {m}, {s}",
            "vmovl.u8 q8, d0",
            "vmovl.u8 q9, d1",
            "vmovl.u8 q10, d2",
            "vmovl.u8 q11, d3",
            // diff = p - m (into q8-q11), sum = 2 p - diff (into q4-q7).
            "vsub.i16 q8, q4, q8",
            "vsub.i16 q9, q5, q9",
            "vsub.i16 q10, q6, q10",
            "vsub.i16 q11, q7, q11",
            "vshl.i16 q4, q4, #1",
            "vshl.i16 q5, q5, #1",
            "vshl.i16 q6, q6, #1",
            "vshl.i16 q7, q7, #1",
            "vsub.i16 q4, q4, q8",
            "vsub.i16 q5, q5, q9",
            "vsub.i16 q6, q6, q10",
            "vsub.i16 q7, q7, q11",
            "vmov.i16 q15, #0",
            "mov {t}, {tb}",
            "vld1.16 {{d26, d27}}, [{t}]!",
            "vld1.16 {{d24, d25}}, [{t}]!",
            "vcge.s16 q12, q14, q12",
            "vand q13, q13, q12",
            "vmlal.s16 q2, d26, d8",
            "vmlal.s16 q2, d27, d9",
            "vand q12, q8, q12",
            "vadd.i16 q15, q15, q12",
            "vld1.16 {{d26, d27}}, [{t}]!",
            "vld1.16 {{d24, d25}}, [{t}]!",
            "vcge.s16 q12, q14, q12",
            "vand q13, q13, q12",
            "vmlal.s16 q2, d26, d10",
            "vmlal.s16 q2, d27, d11",
            "vand q12, q9, q12",
            "vadd.i16 q15, q15, q12",
            "vld1.16 {{d26, d27}}, [{t}]!",
            "vld1.16 {{d24, d25}}, [{t}]!",
            "vcge.s16 q12, q14, q12",
            "vand q13, q13, q12",
            "vmlal.s16 q2, d26, d12",
            "vmlal.s16 q2, d27, d13",
            "vand q12, q10, q12",
            "vadd.i16 q15, q15, q12",
            "vld1.16 {{d26, d27}}, [{t}]!",
            "vld1.16 {{d24, d25}}, [{t}]",
            "vcge.s16 q12, q14, q12",
            "vand q13, q13, q12",
            "vmlal.s16 q2, d26, d14",
            "vmlal.s16 q2, d27, d15",
            "vand q12, q11, q12",
            "vadd.i16 q15, q15, q12",
            // m01 += v * (the row's masked differences).
            "vdup.16 d0, {v}",
            "vmlal.s16 q3, d30, d0",
            "vmlal.s16 q3, d31, d0",
            "add {v}, {v}, #1",
            "cmp {v}, {end}",
            "ble 2b",
            "vpadd.i32 d4, d4, d5",
            "vpadd.i32 d6, d6, d7",
            "vpadd.i32 d4, d4, d4",
            "vpadd.i32 d6, d6, d6",
            "vmov.32 {t}, d4[0]",
            "vmov.32 {end}, d6[0]",
            um = inout(reg) umax.as_ptr().add(1) => _,
            t = out(reg) rows10,
            p = inout(reg) data.as_ptr().add(centre + stride - 15) => _,
            m = inout(reg) data.as_ptr().add(centre - stride - 15) => _,
            s = in(reg) stride,
            tb = in(reg) MOMENT_TABLE.as_ptr(),
            v = inout(reg) 1usize => _,
            end = inout(reg) half_patch => m01,
            out("d0") _, out("d1") _, out("d2") _, out("d3") _, out("d4") _, out("d5") _,
            out("d6") _, out("d7") _, out("d8") _, out("d9") _, out("d10") _, out("d11") _,
            out("d12") _, out("d13") _, out("d14") _, out("d15") _, out("d16") _,
            out("d17") _, out("d18") _, out("d19") _, out("d20") _, out("d21") _,
            out("d22") _, out("d23") _, out("d24") _, out("d25") _, out("d26") _,
            out("d27") _, out("d28") _, out("d29") _, out("d30") _, out("d31") _,
            options(nostack, readonly),
        );
    }
    Some((m01, m10 + rows10))
}

/// `bits << 1` (sign dropped) of `2^-20`: a nonzero point coordinate below
/// it sends the call to the scalar code.
const SIDE_FLOOR: u32 = (127 - 20) << 24;

/// The tests' rotated, rounded point offsets from the keypoint's pixel
/// (`y * row + x` with `x = px a - py b`, `y = px b + py a`, separate
/// multiplies and adds, each rounded half to even), four tests a step;
/// `sides` is `[first x, first y, second x, second y]`. Returns false
/// (the scalar code runs; what was written is rewritten) without NEON, when
/// `a` or `b` is nonzero and below `2^-40` in magnitude, or when a point
/// coordinate is nonzero and below `2^-20`. Inside those bounds every
/// product is zero or at least `2^-60` and a multiple of `2^-83`, so every
/// sum is zero or normal: NEON's flush-to-zero never acts. The scalar code
/// writes the tail past a multiple of four.
pub(super) fn rotated_offsets(
    sides: &[alloc::vec::Vec<f32>; 4],
    a: f32,
    b: f32,
    row: i32,
    first: &mut [i32],
    second: &mut [i32],
) -> bool {
    let tiny = |v: f32| (v.to_bits() << 1).wrapping_sub(2) < ((127 - 40) << 24) - 2;
    if !available() || tiny(a) || tiny(b) {
        return false;
    }
    let n = first
        .len()
        .min(second.len())
        .min(sides.iter().map(|s| s.len()).min().unwrap_or(0));
    let blocks = n / 4;
    let consts: [u32; 6] = [
        a.to_bits(),
        b.to_bits(),
        row as u32,
        8_388_608f32.to_bits(),
        0x8000_0000,
        SIDE_FLOOR - 2,
    ];
    for (xs, ys, out) in [
        (&sides[0], &sides[1], &mut *first),
        (&sides[2], &sides[3], &mut *second),
    ] {
        if blocks == 0 {
            break;
        }
        let bad: u32;
        // SAFETY: NEON is present; block `i` reads `xs[4i..4i + 4]` and
        // `ys[4i..4i + 4]` and writes `out[4i..4i + 4]`, inside all three
        // since `4 * blocks <= n`.
        unsafe {
            asm!(
                ".fpu neon",
                "vld1.32 {{d24[], d25[]}}, [{c}]!",
                "vld1.32 {{d26[], d27[]}}, [{c}]!",
                "vld1.32 {{d28[], d29[]}}, [{c}]!",
                "vld1.32 {{d30[], d31[]}}, [{c}]!",
                "vld1.32 {{d20[], d21[]}}, [{c}]!",
                "vld1.32 {{d22[], d23[]}}, [{c}]",
                "vmvn.i32 q9, #1",
                "vmov.i32 q8, #0",
                "2:",
                "vld1.32 {{d0, d1}}, [{xs}]!",
                "vld1.32 {{d2, d3}}, [{ys}]!",
                // The guard: nonzero coordinates below 2^-20.
                "vshl.i32 q2, q0, #1",
                "vshl.i32 q3, q1, #1",
                "vadd.i32 q2, q2, q9",
                "vadd.i32 q3, q3, q9",
                "vcgt.u32 q2, q11, q2",
                "vcgt.u32 q3, q11, q3",
                "vorr q8, q8, q2",
                "vorr q8, q8, q3",
                // x = px a - py b, y = px b + py a.
                "vmul.f32 q2, q0, q12",
                "vmul.f32 q3, q1, q13",
                "vsub.f32 q2, q2, q3",
                "vmul.f32 q3, q0, q13",
                "vmul.f32 q4, q1, q12",
                "vadd.f32 q3, q3, q4",
                // Half to even: ((|v| + 2^23) - 2^23) with v's sign.
                "vabs.f32 q4, q2",
                "vabs.f32 q5, q3",
                "vadd.f32 q4, q4, q15",
                "vadd.f32 q5, q5, q15",
                "vsub.f32 q4, q4, q15",
                "vsub.f32 q5, q5, q15",
                "vbit q4, q2, q10",
                "vbit q5, q3, q10",
                "vcvt.s32.f32 q4, q4",
                "vcvt.s32.f32 q5, q5",
                "vmul.i32 q5, q5, q14",
                "vadd.i32 q5, q5, q4",
                "vst1.32 {{d10, d11}}, [{o}]!",
                "subs {k}, {k}, #1",
                "bne 2b",
                "vorr d16, d16, d17",
                "vmov {k}, {t}, d16",
                "orr {k}, {k}, {t}",
                xs = inout(reg) xs.as_ptr() => _,
                ys = inout(reg) ys.as_ptr() => _,
                o = inout(reg) out.as_mut_ptr() => _,
                k = inout(reg) blocks => bad,
                t = out(reg) _,
                c = inout(reg) consts.as_ptr() => _,
                out("d0") _, out("d1") _, out("d2") _, out("d3") _, out("d4") _, out("d5") _,
                out("d6") _, out("d7") _, out("d8") _, out("d9") _, out("d10") _, out("d11") _,
                out("d16") _, out("d17") _, out("d18") _, out("d19") _, out("d20") _,
                out("d21") _, out("d22") _, out("d23") _, out("d24") _, out("d25") _,
                out("d26") _, out("d27") _, out("d28") _, out("d29") _, out("d30") _,
                out("d31") _,
                options(nostack),
            );
        }
        if bad != 0 {
            return false;
        }
    }
    for t in 4 * blocks..n {
        let round = |v: f32| crate::image::round_even(v) as i32;
        let (px, py) = (sides[0][t], sides[1][t]);
        first[t] = round(px * b + py * a) * row + round(px * a - py * b);
        let (px, py) = (sides[2][t], sides[3][t]);
        second[t] = round(px * b + py * a) * row + round(px * a - py * b);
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
    use alloc::vec;
    use alloc::vec::Vec;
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

    /// The Harris sums equal the scalar sums wherever the kernel runs, and
    /// it runs exactly when NEON is on.
    #[test]
    fn armv7_orb_matches_scalar_harris_sums() {
        crate::accel::conform(
            "eidos.features.orb",
            daedalus_accel::Backend::Neon32,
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
                assert_eq!(reached > 0, available(), "kernel calls: {reached}");
            },
        );
    }

    #[test]
    fn armv7_orb_matches_scalar_ic_moments() {
        crate::accel::conform(
            "eidos.features.orb",
            daedalus_accel::Backend::Neon32,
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
                assert_eq!(reached > 0, available(), "kernel calls: {reached}");
            },
        );
    }

    /// The rotated offsets equal the scalar offsets, on lengths with and
    /// without a tail, on fractional coordinates; a subnormal sine or a
    /// coordinate below 2^-20 hands the call to the scalar code.
    #[test]
    fn armv7_orb_matches_scalar_rotated_offsets() {
        crate::accel::conform(
            "eidos.features.orb",
            daedalus_accel::Backend::Neon32,
            || {
                let row = 97i32;
                let mut ran = 0;
                for n in [3usize, 4, 17, 255, 256] {
                    for deg in [0.0f32, 37.0, 90.0, 180.0, 291.5, -1.0] {
                        let (a, b) = if deg < 0.0 {
                            (1.0, f32::from_bits(3))
                        } else {
                            let angle = deg * (core::f64::consts::PI / 180.0) as f32;
                            (f64::from(angle).cos() as f32, f64::from(angle).sin() as f32)
                        };
                        for tiny_side in [false, true] {
                            let mut sides: [Vec<f32>; 4] = core::array::from_fn(|i| {
                                random(n, n as u64 * 4 + i as u64)
                                    .iter()
                                    .map(|&v| (v % 3300) as f32 / 100.0 - 16.5)
                                    .collect()
                            });
                            if tiny_side {
                                sides[1][n / 2] = 1e-9;
                            }
                            let (mut first, mut second) = (vec![i32::MIN; n], vec![i32::MIN; n]);
                            if !rotated_offsets(&sides, a, b, row, &mut first, &mut second) {
                                assert!(!available() || deg < 0.0 || (tiny_side && n >= 4));
                                continue;
                            }
                            ran += 1;
                            for t in 0..n {
                                let round = |v: f32| crate::image::round_even(v) as i32;
                                let (px, py) = (sides[0][t], sides[1][t]);
                                let want = round(px * b + py * a) * row + round(px * a - py * b);
                                assert_eq!(first[t], want, "first {t} of {n} at {deg}");
                                let (px, py) = (sides[2][t], sides[3][t]);
                                let want = round(px * b + py * a) * row + round(px * a - py * b);
                                assert_eq!(second[t], want, "second {t} of {n} at {deg}");
                            }
                        }
                    }
                }
                assert_eq!(ran > 0, available(), "kernel calls: {ran}");
            },
        );
    }

    /// The ARMv7 descriptor path (rotated offsets and the bit tests) writes
    /// the scalar descriptor words, upright (BRIEF) and rotated (ORB), on
    /// several patch sizes.
    #[test]
    fn armv7_brief_matches_scalar_words() {
        crate::accel::conform(
            "eidos.features.brief",
            daedalus_accel::Backend::Neon32,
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
                                let mut armv7 = BinaryDescriptors::new(32);
                                sampler.describe(
                                    &pyramid,
                                    &[keypoint],
                                    &mut armv7,
                                    steered,
                                    Route::Armv7,
                                );
                                assert_eq!(
                                    armv7.row(0),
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
