#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! ORB's per-keypoint kernels in RVV 1.0 (inline assembly in
//! `.option arch, +v`, the V bit read from `AT_HWCAP` by
//! `eidos_frame::rvv`): the Harris sums and the intensity-centroid moments
//! in integers (exact), and the steered BRIEF tests, whose rotated offsets
//! are separate `f32` multiplies and adds rounded half to even (`vfcvt`
//! under round-to-nearest-even), as the scalar loop computes them. Nothing
//! depends on VLEN.

use core::arch::asm;

use crate::pyramid::PaddedView;
use eidos_frame::rvv::available;

/// `super::harris_sums` (the 7x7 block's Sobel sums): per padded row `d =
/// p(x + 1) - p(x - 1)` and `s = p(x - 1) + 2 p(x) + p(x + 1)` over the
/// block's 7 columns, then `ix = d(y - 1) + 2 d(y) + d(y + 1)` and `iy =
/// s(y + 1) - s(y - 1)` accumulated in 32-bit lanes. `None` without V or
/// when the neighbourhood leaves the padded level.
pub(crate) fn harris_sums(image: PaddedView<'_>, x0: isize, y0: isize) -> Option<(i32, i32, i32)> {
    if !available() {
        return None;
    }
    let (data, origin, stride) = image.raw();
    let s = stride as isize;
    let first = origin as isize + (y0 - 4) * s + x0 - 4;
    let last = origin as isize + (y0 + 4) * s + x0 + 5;
    if first < 0 || last > data.len() as isize {
        return None;
    }
    let (mut a, mut b, mut c) = (0usize, 0usize, 0usize);
    // SAFETY: V is present; the 9 rows of 9 bytes from `first` are inside
    // `data` (checked above).
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "vsetivli zero, 7, e32, m4, ta, ma",
            "vmv.v.i v20, 0",
            "vmv.v.i v24, 0",
            "vmv.v.i v28, 0",
            "li {k}, 9",
            "1:",
            "vsetivli zero, 7, e8, m1, ta, ma",
            "vle8.v v1, ({p})",
            "addi {t}, {p}, 1",
            "vle8.v v2, ({t})",
            "addi {t}, {p}, 2",
            "vle8.v v3, ({t})",
            // The previous rows' d and s move down: d in v8, v10, v12 and
            // s in v14, v16, v18 (oldest first).
            "vsetivli zero, 7, e16, m2, ta, ma",
            "vmv.v.v v8, v10",
            "vmv.v.v v10, v12",
            "vmv.v.v v14, v16",
            "vmv.v.v v16, v18",
            "vsetivli zero, 7, e8, m1, ta, ma",
            "vwsubu.vv v12, v3, v1",
            "vwaddu.vv v18, v1, v3",
            "vwaddu.wv v18, v18, v2",
            "vwaddu.wv v18, v18, v2",
            "addi {k}, {k}, -1",
            "add {p}, {p}, {stride}",
            // From the third row on, the middle row is a block row.
            "li {t}, 6",
            "bgtu {k}, {t}, 1b",
            "vsetivli zero, 7, e16, m2, ta, ma",
            "vadd.vv v4, v8, v12",
            "vadd.vv v4, v4, v10",
            "vadd.vv v4, v4, v10",
            "vsub.vv v6, v18, v14",
            "vwmacc.vv v20, v4, v4",
            "vwmacc.vv v24, v6, v6",
            "vwmacc.vv v28, v4, v6",
            "bnez {k}, 1b",
            "vsetivli zero, 1, e32, m1, ta, ma",
            "vmv.s.x v1, zero",
            "vsetivli zero, 7, e32, m4, ta, ma",
            "vredsum.vs v2, v20, v1",
            "vredsum.vs v3, v24, v1",
            "vredsum.vs v5, v28, v1",
            "vsetivli zero, 1, e32, m1, ta, ma",
            "vmv.x.s {a}, v2",
            "vmv.x.s {b}, v3",
            "vmv.x.s {c}, v5",
            ".option pop",
            p = inout(reg) data.as_ptr().add(first as usize) => _,
            stride = in(reg) stride,
            k = out(reg) _,
            t = out(reg) _,
            a = out(reg) a,
            b = out(reg) b,
            c = out(reg) c,
            out("v1") _, out("v2") _, out("v3") _, out("v4") _, out("v5") _, out("v6") _,
            out("v7") _, out("v8") _, out("v9") _, out("v10") _, out("v11") _, out("v12") _,
            out("v13") _, out("v14") _, out("v15") _, out("v16") _, out("v17") _, out("v18") _,
            out("v19") _, out("v20") _, out("v21") _, out("v22") _, out("v23") _, out("v24") _,
            out("v25") _, out("v26") _, out("v27") _, out("v28") _, out("v29") _, out("v30") _,
            out("v31") _,
            options(nostack, readonly),
        );
    }
    Some((a as i32, b as i32, c as i32))
}

/// Zero bytes standing in for the row a centre line pairs with.
static ZEROS: [u8; 64] = [0; 64];

/// `super::ic_moments` for patches up to 63 wide: each row pair's
/// `sum (p - m)` and `sum u (p + m)` (the centre row with zeros as its pair) in
/// widened integer lanes. `None` without V, for wider patches or when the
/// patch leaves the padded level.
pub(crate) fn ic_moments(
    image: PaddedView<'_>,
    x: isize,
    y: isize,
    umax: &[i32],
    half_patch: usize,
) -> Option<(i32, i32)> {
    if !available() || half_patch > 31 || umax.len() <= half_patch {
        return None;
    }
    let (data, origin, stride) = image.raw();
    let (s, h) = (stride as isize, half_patch as isize);
    let centre = origin as isize + y * s + x;
    if centre - h * s - h < 0 || centre + h * s + h + 1 > data.len() as isize {
        return None;
    }
    let at = |offset: isize| data.as_ptr().wrapping_offset(centre + offset);
    // SAFETY (each call): V is present; rows `y - h ..= y + h` hold the
    // `2 d + 1` bytes around column `x` (`d <= h`, checked above), and
    // `ZEROS` holds at least `2 h + 1` bytes.
    let (_, mut m10) = unsafe { row_moments(at(-h), ZEROS.as_ptr(), 2 * half_patch + 1, -h) };
    let mut m01 = 0i32;
    for v in 1..=h {
        let d = umax[v as usize] as isize;
        let (v_sum, weighted) =
            unsafe { row_moments(at(v * s - d), at(-v * s - d), (2 * d + 1) as usize, -d) };
        m10 += weighted;
        m01 += v as i32 * v_sum;
    }
    Some((m01, m10))
}

/// `(sum (p - m), sum u (p + m))` over `n` bytes of `p` and `m`, `u`
/// counting from `u0`.
#[inline(never)]
unsafe fn row_moments(p: *const u8, m: *const u8, n: usize, u0: isize) -> (i32, i32) {
    let (diff, weighted): (usize, usize);
    asm!(
        ".option push",
        ".option arch, +v",
        "vsetivli zero, 1, e32, m1, ta, ma",
        "vmv.s.x v24, zero",
        "vmv.s.x v25, zero",
        "1:",
        "vsetvli {vl}, {n}, e8, m1, ta, ma",
        "vle8.v v1, ({p})",
        "vle8.v v2, ({m})",
        "vwaddu.vv v4, v1, v2",
        "vwsubu.vv v6, v1, v2",
        "vsetvli zero, {vl}, e16, m2, ta, ma",
        "vid.v v8",
        "vadd.vx v8, v8, {u}",
        "vwredsum.vs v25, v6, v25",
        "vwmul.vv v12, v8, v4",
        "vsetvli zero, {vl}, e32, m4, ta, ma",
        "vredsum.vs v24, v12, v24",
        "add {p}, {p}, {vl}",
        "add {m}, {m}, {vl}",
        "add {u}, {u}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 1b",
        "vsetivli zero, 1, e32, m1, ta, ma",
        "vmv.x.s {diff}, v25",
        "vmv.x.s {weighted}, v24",
        ".option pop",
        vl = out(reg) _,
        n = inout(reg) n => _,
        p = inout(reg) p => _,
        m = inout(reg) m => _,
        u = inout(reg) u0 => _,
        diff = out(reg) diff,
        weighted = out(reg) weighted,
        out("v1") _, out("v2") _, out("v4") _, out("v5") _, out("v6") _, out("v7") _,
        out("v8") _, out("v9") _, out("v12") _, out("v13") _, out("v14") _, out("v15") _,
        out("v24") _, out("v25") _,
        options(nostack, readonly),
    );
    (diff as i32, weighted as i32)
}

/// The steered tests of one keypoint into `words` (256 tests, bit `t` of
/// the descriptor test `t`): `sides` holds `[first x, first y, second x,
/// second y]`. `false` (nothing written) without V or when a test point may
/// leave the padded level.
#[allow(clippy::too_many_arguments)]
pub(crate) fn describe(
    image: PaddedView<'_>,
    cx: isize,
    cy: isize,
    a: f32,
    b: f32,
    sides: &[alloc::vec::Vec<f32>; 4],
    reach: usize,
    words: &mut [u64],
) -> bool {
    if !available() {
        return false;
    }
    let (data, origin, stride) = image.raw();
    let (r, s) = (reach as isize, stride as isize);
    let centre = origin as isize + cy * s + cx;
    // Every point is at most `reach` rows and columns from the centre; the
    // offsets are biased by `bias` so the gathers' unsigned indices hold.
    let bias = r * s + r;
    let fits =
        centre - bias >= 0 && centre + bias < data.len() as isize && 2 * bias < i32::MAX as isize;
    if !fits || words.len() < 4 || sides.iter().any(|side| side.len() < 256) {
        return false;
    }
    // SAFETY: V is present; every gather reads a byte `bias + offset`
    // (offset within `-bias ..= bias`) from `centre - bias`, inside `data`
    // (checked above); `sides` hold 256 values and `words` 32 bytes.
    unsafe {
        tests(
            data.as_ptr().add((centre - bias) as usize),
            [
                sides[0].as_ptr(),
                sides[1].as_ptr(),
                sides[2].as_ptr(),
                sides[3].as_ptr(),
            ],
            a,
            b,
            stride,
            reach,
            bias as usize,
            words.as_mut_ptr().cast(),
        )
    };
    true
}

#[allow(clippy::too_many_arguments)]
#[inline(never)]
unsafe fn tests(
    base: *const u8,
    sides: [*const f32; 4],
    a: f32,
    b: f32,
    row: usize,
    reach: usize,
    bias: usize,
    out: *mut u8,
) {
    asm!(
        ".option push",
        ".option arch, +v",
        // Round to nearest, ties to even, for the conversions.
        "fsrmi {frm}, 0",
        "li {n}, 16",
        "1:",
        // 16 tests a strip: an AVL at most VLMAX (VLEN >= 128) gives
        // `vl = 16` exactly, so each strip stores two whole mask bytes.
        "vsetivli zero, 16, e32, m4, ta, ma",
        // The first points: x = px a - py b, y = px b + py a.
        "vle32.v v4, ({fx})",
        "vle32.v v8, ({fy})",
        "vfmul.vf v12, v4, {a}",
        "vfmul.vf v16, v8, {b}",
        "vfsub.vv v12, v12, v16",
        "vfmul.vf v16, v4, {b}",
        "vfmul.vf v20, v8, {a}",
        "vfadd.vv v16, v16, v20",
        "vfcvt.x.f.v v12, v12",
        "vfcvt.x.f.v v16, v16",
        // Clamped to the reach, which holds already (as on x86: the clamp
        // keeps the reads in bounds whatever the rotation).
        "vmax.vx v12, v12, {lo}",
        "vmin.vx v12, v12, {r}",
        "vmax.vx v16, v16, {lo}",
        "vmin.vx v16, v16, {r}",
        "vmul.vx v16, v16, {row}",
        "vadd.vv v16, v16, v12",
        "vadd.vx v24, v16, {bias}",
        // The second points.
        "vle32.v v4, ({sx})",
        "vle32.v v8, ({sy})",
        "vfmul.vf v12, v4, {a}",
        "vfmul.vf v16, v8, {b}",
        "vfsub.vv v12, v12, v16",
        "vfmul.vf v16, v4, {b}",
        "vfmul.vf v20, v8, {a}",
        "vfadd.vv v16, v16, v20",
        "vfcvt.x.f.v v12, v12",
        "vfcvt.x.f.v v16, v16",
        // Clamped to the reach, which holds already (as on x86: the clamp
        // keeps the reads in bounds whatever the rotation).
        "vmax.vx v12, v12, {lo}",
        "vmin.vx v12, v12, {r}",
        "vmax.vx v16, v16, {lo}",
        "vmin.vx v16, v16, {r}",
        "vmul.vx v16, v16, {row}",
        "vadd.vv v16, v16, v12",
        "vadd.vx v28, v16, {bias}",
        // The tests: first < second, one mask bit per test.
        "vsetivli zero, 16, e8, m1, ta, ma",
        "vluxei32.v v1, ({base}), v24",
        "vluxei32.v v2, ({base}), v28",
        "vmsltu.vv v3, v1, v2",
        "vsm.v v3, ({out})",
        "addi {fx}, {fx}, 64",
        "addi {fy}, {fy}, 64",
        "addi {sx}, {sx}, 64",
        "addi {sy}, {sy}, 64",
        "addi {out}, {out}, 2",
        "addi {n}, {n}, -1",
        "bnez {n}, 1b",
        "fsrm {frm}",
        ".option pop",
        frm = out(reg) _,
        n = out(reg) _,
        fx = inout(reg) sides[0] => _,
        fy = inout(reg) sides[1] => _,
        sx = inout(reg) sides[2] => _,
        sy = inout(reg) sides[3] => _,
        a = in(freg) a,
        b = in(freg) b,
        row = in(reg) row,
        bias = in(reg) bias,
        lo = in(reg) -(reach as isize),
        r = in(reg) reach,
        base = in(reg) base,
        out = inout(reg) out => _,
        out("v1") _, out("v2") _, out("v3") _, out("v4") _, out("v5") _, out("v6") _,
        out("v7") _, out("v8") _, out("v9") _, out("v10") _, out("v11") _, out("v12") _,
        out("v13") _, out("v14") _, out("v15") _, out("v16") _, out("v17") _, out("v18") _,
        out("v19") _, out("v20") _, out("v21") _, out("v22") _, out("v23") _, out("v24") _,
        out("v25") _, out("v26") _, out("v27") _, out("v28") _, out("v29") _, out("v30") _,
        out("v31") _,
        options(nostack),
    );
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

    /// Random pixels, one level, padded by `BORDER`, smoothed.
    fn padded_level(width: usize, height: usize, seed: u64) -> Pyramid {
        let mut state = seed | 1;
        let pixels: Vec<u8> = (0..width * height)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state as u8
            })
            .collect();
        let image = BorrowedLuma::tight_grey(&pixels, width, height).expect("image");
        let mut pyramid = Pyramid::default();
        pyramid.build(&image, 1, 1.0, BORDER, Route::Scalar);
        pyramid.smooth(Route::Scalar);
        pyramid
    }

    /// The RVV Harris sums equal the scalar sums wherever the kernel reads
    /// in bounds (including the padding), and it reads there at all.
    #[test]
    fn rvv_orb_matches_scalar_harris_sums() {
        crate::accel::conform("eidos.features.orb", daedalus_accel::Backend::Rvv, || {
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
            assert_eq!(
                reached > 0,
                available(),
                "the RVV Harris kernel runs in bounds with V only"
            );
        });
    }

    /// The RVV intensity moments equal the scalar moments for every patch
    /// half-width the kernel takes (up to 31), on and beside the image.
    #[test]
    fn rvv_orb_matches_scalar_ic_moments() {
        crate::accel::conform("eidos.features.orb", daedalus_accel::Backend::Rvv, || {
            let mut reached = 0;
            for half in [1usize, 2, 3, 5, 7, 9, 12, 15, 16, 22, 31] {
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
            assert_eq!(
                reached > 0,
                available(),
                "the RVV moments kernel runs in bounds with V only"
            );
        });
    }

    /// The RVV descriptor kernel writes the four words of the scalar
    /// descriptor (`Sampler::describe` on `Route::Scalar`) for upright (BRIEF)
    /// and rotated (ORB) tests, on several patch sizes.
    #[test]
    fn rvv_brief_matches_scalar_words() {
        crate::accel::conform("eidos.features.brief", daedalus_accel::Backend::Rvv, || {
            let pyramid = padded_level(96, 80, 5);
            let view = pyramid.smoothed_padded(0);
            let mut described = 0;
            for patch in [31u32, 15, 9] {
                for steered in [false, true] {
                    let mut sampler = Sampler::new(patch);
                    let reach = sampler.reach(steered);
                    let mut k = 0usize;
                    for x in (20..70).step_by(7) {
                        for y in (16..60).step_by(9) {
                            k += 1;
                            let angle = (k * 37 % 360) as f32;
                            let keypoint = KeyPoint {
                                angle,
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
                            let (a, b) = if steered {
                                let rad = angle * (core::f64::consts::PI / 180.0) as f32;
                                (f64::from(rad).cos() as f32, f64::from(rad).sin() as f32)
                            } else {
                                (1.0, 0.0)
                            };
                            let mut words = [0u64; 4];
                            let (cx, cy) = (x as isize, y as isize);
                            let took =
                                describe(view, cx, cy, a, b, &sampler.sides, reach, &mut words);
                            assert_eq!(
                                took,
                                available(),
                                "the RVV descriptor kernel runs with V only (patch {patch} at ({x}, {y}))"
                            );
                            if !took {
                                continue;
                            }
                            assert_eq!(
                                &words[..],
                                scalar.row(0),
                                "patch {patch} steered {steered} at ({x}, {y})"
                            );
                            described += 1;
                        }
                    }
                }
            }
            assert_eq!(described > 0, available());
        });
    }
}
