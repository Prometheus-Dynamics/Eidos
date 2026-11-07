#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The corner response's box sums and reach scan on 32-bit ARM (inline
//! assembly on the VFP and NEON; on by `eidos_frame::armv7`'s detection, so `EIDOS_ARMV7_NEON=0`
//! keeps the scalar sums for A/B runs). Written, untested on board.
//!
//! NEON has no `f64` lanes, and integer sums do not reproduce the `f64`
//! sums (the products are no multiples of one step), so the row sums run on
//! the VFP's `f64` unit: per column the entering and leaving products are
//! widened (`vcvt.f64.f32`), subtracted (`vsub.f64`) and added to the
//! running sum (`vadd.f64`), the scalar operations in the scalar order, so
//! the sums are the scalar sums bit for bit. The three products' chains run
//! in one loop, interleaved, and the differences go straight into the
//! chain instead of through memory.
//!
//! The reach scan's rows run on NEON's `f32` lanes, four pixels a step,
//! with a guard against NEON's flush-to-zero (see [`reach_row`]), so its
//! flags are the scalar flags too.

use core::arch::asm;

pub(super) use eidos_frame::armv7::available;

/// [`super::row_sums3`]'s running sums after the first column: `dst[c][x]`
/// for `x` in `1..n` from `dst[c][0]` (already written), adding
/// `ext[c][x - 1 + bs] - ext[c][x - 1]` widened. Returns false (writing
/// nothing) when the kernel is off.
pub(super) fn row_sums3(ext: [&[f32]; 3], bs: usize, dst: [&mut [f64]; 3]) -> bool {
    if !available() {
        return false;
    }
    let [d0, d1, d2] = dst;
    let n = d0.len();
    assert!(d1.len() == n && d2.len() == n && n >= 1 && bs >= 1);
    assert!(ext.iter().all(|e| e.len() + 1 >= n + bs));
    if n == 1 {
        return true;
    }
    // SAFETY: the VFP's `f64` registers d0-d15 are part of this target's
    // baseline (`+vfp3,-d32`). Column `x` in `1..n` reads `ext[c][x - 1]`
    // and `ext[c][x - 1 + bs]` (inside, since `n - 2 + bs < len`) and writes
    // `dst[c][x]` (inside, `x < n`).
    unsafe {
        asm!(
            "vldr d0, [{o0}]",
            "vldr d1, [{o1}]",
            "vldr d2, [{o2}]",
            "add {o0}, {o0}, #8",
            "add {o1}, {o1}, #8",
            "add {o2}, {o2}, #8",
            "2:",
            "vldmia {l0}!, {{s16}}",
            "vldmia {r0}!, {{s17}}",
            "vldmia {l1}!, {{s18}}",
            "vldmia {r1}!, {{s19}}",
            "vldmia {l2}!, {{s20}}",
            "vldmia {r2}!, {{s21}}",
            "vcvt.f64.f32 d3, s16",
            "vcvt.f64.f32 d4, s17",
            "vcvt.f64.f32 d5, s18",
            "vcvt.f64.f32 d6, s19",
            "vcvt.f64.f32 d7, s20",
            "vcvt.f64.f32 d11, s21",
            // The difference, entering less leaving, then the chain.
            "vsub.f64 d3, d4, d3",
            "vsub.f64 d5, d6, d5",
            "vsub.f64 d7, d11, d7",
            "vadd.f64 d0, d0, d3",
            "vadd.f64 d1, d1, d5",
            "vadd.f64 d2, d2, d7",
            "vstmia {o0}!, {{d0}}",
            "vstmia {o1}!, {{d1}}",
            "vstmia {o2}!, {{d2}}",
            "subs {k}, {k}, #1",
            "bne 2b",
            l0 = inout(reg) ext[0].as_ptr() => _,
            l1 = inout(reg) ext[1].as_ptr() => _,
            l2 = inout(reg) ext[2].as_ptr() => _,
            r0 = inout(reg) ext[0].as_ptr().add(bs) => _,
            r1 = inout(reg) ext[1].as_ptr().add(bs) => _,
            r2 = inout(reg) ext[2].as_ptr().add(bs) => _,
            o0 = inout(reg) d0.as_mut_ptr() => _,
            o1 = inout(reg) d1.as_mut_ptr() => _,
            o2 = inout(reg) d2.as_mut_ptr() => _,
            k = inout(reg) n - 1 => _,
            out("d0") _, out("d1") _, out("d2") _, out("d3") _, out("d4") _, out("d5") _,
            out("d6") _, out("d7") _, out("d8") _, out("d9") _, out("d10") _, out("d11") _,
            options(nostack),
        );
    }
    true
}

/// `bits << 1` (sign dropped) of `2^-100` and of `2^-63`: an operand of a
/// sum at or above `2^-100` in magnitude (or zero) and of a product at or
/// above `2^-63` (or zero) keeps every result normal or zero.
const SUM_FLOOR: u32 = (127 - 100) << 24;
const PRODUCT_FLOOR: u32 = (127 - 63) << 24;
/// The smallest nonzero trace margin the guard covers: a scaled trace from a
/// sum at or above `2^-63` is then at least `2^-100`.
const TRACE_FLOOR: f32 = 1.0 / 137_438_953_472.0;

/// Whether `v` is nonzero and below the floor (`bits << 1` compared).
fn below(v: f32, floor: u32) -> bool {
    (v.to_bits() << 1).wrapping_sub(2) < floor - 2
}

/// The reach scan's test of pixel `i` from the vertical sums `column`, the
/// scalar code's `f32` operations in its order (on the VFP, which keeps
/// subnormals).
fn reach_lane(column: [&[f32]; 3], i: usize, level: f32, trace: f32) -> bool {
    let [xx, xy, yy] = column;
    let a = (xx[i] + xx[i + 1]) + xx[i + 2];
    let b = (xy[i] + xy[i + 1]) + xy[i + 2];
    let c = (yy[i] + yy[i + 1]) + yy[i + 2];
    let t = level - (a + c) * trace;
    let (p, q) = (a - t, c - t);
    (p > 0.0) & (q > 0.0) & (p * q * (1.0 + trace) >= b * b)
}

/// One row of the reach scan (as `rvv::reach_row`): the vertical 3-sums of
/// the product planes `cov` (rows `width` apart) at row `y`, columns
/// `x0 - 1 ..= x0 + n`, into `column`, then the bound of each of the `n`
/// pixels; the last pixel that passes, `None` when none does. `Err(())`
/// when the kernel is off, or when an input of the row is subnormal or
/// below `2^-100` (the scalar code runs).
///
/// NEON flushes subnormal inputs and results to zero, the VFP does not.
/// With every input zero or at least `2^-100`, every sum of them is a
/// multiple of `2^-123`, so zero or normal: NEON's sums are the scalar
/// sums. A lane whose `a + c`, `p`, `q` or `b` is nonzero and below
/// `2^-63` (where a product, or `level` less the scaled trace, could come
/// out subnormal) is tested again on the VFP. `level` itself must be zero
/// or at least `2^-63`, and `trace` zero or in `2^-37..=1`. So every flag
/// is the scalar flag.
#[allow(clippy::too_many_arguments)]
pub(super) fn reach_row(
    cov: [&[f32]; 3],
    width: usize,
    x0: usize,
    y: usize,
    n: usize,
    level: f32,
    trace: f32,
    column: [&mut [f32]; 3],
    bound: &mut [f32],
) -> Result<Option<usize>, ()> {
    let trace_covered = trace == 0.0 || (TRACE_FLOOR..=1.0).contains(&trace);
    if n == 0 || !available() || below(level, PRODUCT_FLOOR) || !trace_covered {
        return Err(());
    }
    let [c0, c1, c2] = column;
    let (c0, c1, c2) = (&mut c0[..n + 2], &mut c1[..n + 2], &mut c2[..n + 2]);
    let blocks = (n + 2) / 4;
    let mut bad = 0u32;
    for (c, out) in [&mut *c0, &mut *c1, &mut *c2].into_iter().enumerate() {
        let at = |r: usize| &cov[c][r * width + x0 - 1..][..n + 2];
        let (a, m, b) = (at(y - 1), at(y), at(y + 1));
        if blocks > 0 {
            let flag: u32;
            // SAFETY: NEON is present; `a`, `m`, `b` and `out` hold `n + 2`
            // values, and the blocks cover `4 * blocks <= n + 2`.
            unsafe {
                asm!(
                    ".fpu neon",
                    "vdup.32 q15, {floor}",
                    "vmvn.i32 q14, #1",
                    "vmov.i32 q13, #0",
                    "2:",
                    "vld1.32 {{d0, d1}}, [{a}]!",
                    "vld1.32 {{d2, d3}}, [{m}]!",
                    "vld1.32 {{d4, d5}}, [{b}]!",
                    "vadd.f32 q3, q0, q1",
                    "vadd.f32 q3, q3, q2",
                    "vst1.32 {{d6, d7}}, [{o}]!",
                    // Nonzero inputs below 2^-100: (bits << 1) - 2 < floor - 2.
                    "vshl.i32 q0, q0, #1",
                    "vshl.i32 q1, q1, #1",
                    "vshl.i32 q2, q2, #1",
                    "vadd.i32 q0, q0, q14",
                    "vadd.i32 q1, q1, q14",
                    "vadd.i32 q2, q2, q14",
                    "vcgt.u32 q0, q15, q0",
                    "vcgt.u32 q1, q15, q1",
                    "vcgt.u32 q2, q15, q2",
                    "vorr q0, q0, q1",
                    "vorr q13, q13, q2",
                    "vorr q13, q13, q0",
                    "subs {k}, {k}, #1",
                    "bne 2b",
                    "vorr d26, d26, d27",
                    "vmov {floor}, {k}, d26",
                    "orr {floor}, {floor}, {k}",
                    a = inout(reg) a.as_ptr() => _,
                    m = inout(reg) m.as_ptr() => _,
                    b = inout(reg) b.as_ptr() => _,
                    o = inout(reg) out.as_mut_ptr() => _,
                    k = inout(reg) blocks => _,
                    floor = inout(reg) SUM_FLOOR - 2 => flag,
                    out("d0") _, out("d1") _, out("d2") _, out("d3") _, out("d4") _,
                    out("d5") _, out("d6") _, out("d7") _, out("d26") _, out("d27") _,
                    out("d28") _, out("d29") _, out("d30") _, out("d31") _,
                    options(nostack),
                );
            }
            bad |= flag;
        }
        for i in 4 * blocks..n + 2 {
            out[i] = (a[i] + m[i]) + b[i];
        }
        let mut tail = a[4 * blocks..]
            .iter()
            .chain(&m[4 * blocks..])
            .chain(&b[4 * blocks..]);
        if tail.any(|&v| below(v, SUM_FLOOR)) {
            bad = 1;
        }
    }
    if bad != 0 {
        return Err(());
    }
    let column = [&c0[..], &c1[..], &c2[..]];
    let bound = &mut bound[..n];
    let blocks = n / 4;
    if blocks > 0 {
        // SAFETY: NEON is present; block `i` reads `column[_][4i..4i + 6]`
        // (inside `n + 2` since `4 * blocks <= n`) and writes
        // `bound[4i..4i + 4]`.
        unsafe {
            asm!(
                ".fpu neon",
                "vdup.32 q12, {level}",
                "vdup.32 q13, {trace}",
                "vdup.32 q14, {grow}",
                "vdup.32 q15, {floor}",
                "vmvn.i32 q11, #1",
                "2:",
                "add {t}, {xx}, #4",
                "vld1.32 {{d2, d3}}, [{t}]",
                "add {t}, {xx}, #8",
                "vld1.32 {{d4, d5}}, [{t}]",
                "vld1.32 {{d0, d1}}, [{xx}]!",
                "vadd.f32 q0, q0, q1",
                "vadd.f32 q0, q0, q2",
                "add {t}, {xy}, #4",
                "vld1.32 {{d4, d5}}, [{t}]",
                "add {t}, {xy}, #8",
                "vld1.32 {{d6, d7}}, [{t}]",
                "vld1.32 {{d2, d3}}, [{xy}]!",
                "vadd.f32 q1, q1, q2",
                "vadd.f32 q1, q1, q3",
                "add {t}, {yy}, #4",
                "vld1.32 {{d6, d7}}, [{t}]",
                "add {t}, {yy}, #8",
                "vld1.32 {{d8, d9}}, [{t}]",
                "vld1.32 {{d4, d5}}, [{yy}]!",
                "vadd.f32 q2, q2, q3",
                "vadd.f32 q2, q2, q4",
                // a in q0, b in q1, c in q2; s = a + c, t = level - s * trace.
                "vadd.f32 q3, q0, q2",
                "vmul.f32 q4, q3, q13",
                "vsub.f32 q4, q12, q4",
                "vsub.f32 q5, q0, q4",
                "vsub.f32 q6, q2, q4",
                "vmul.f32 q7, q5, q6",
                "vmul.f32 q7, q7, q14",
                "vmul.f32 q8, q1, q1",
                "vcgt.f32 q9, q5, #0",
                "vcgt.f32 q10, q6, #0",
                "vand q9, q9, q10",
                "vcge.f32 q10, q7, q8",
                "vand q9, q9, q10",
                // The guard: s, p, q or b nonzero and below 2^-63.
                "vshl.i32 q3, q3, #1",
                "vshl.i32 q5, q5, #1",
                "vshl.i32 q6, q6, #1",
                "vshl.i32 q1, q1, #1",
                "vadd.i32 q3, q3, q11",
                "vadd.i32 q5, q5, q11",
                "vadd.i32 q6, q6, q11",
                "vadd.i32 q1, q1, q11",
                "vcgt.u32 q3, q15, q3",
                "vcgt.u32 q5, q15, q5",
                "vcgt.u32 q6, q15, q6",
                "vcgt.u32 q1, q15, q1",
                "vorr q3, q3, q5",
                "vorr q6, q6, q1",
                "vorr q3, q3, q6",
                // Flags: 1 passes, 3 (guard) retests on the VFP.
                "vshr.u32 q9, q9, #31",
                "vshr.u32 q3, q3, #30",
                "vorr q9, q9, q3",
                "vcvt.f32.u32 q9, q9",
                "vst1.32 {{d18, d19}}, [{o}]!",
                "subs {k}, {k}, #1",
                "bne 2b",
                xx = inout(reg) column[0].as_ptr() => _,
                xy = inout(reg) column[1].as_ptr() => _,
                yy = inout(reg) column[2].as_ptr() => _,
                o = inout(reg) bound.as_mut_ptr() => _,
                k = inout(reg) blocks => _,
                t = out(reg) _,
                level = in(reg) level.to_bits(),
                trace = in(reg) trace.to_bits(),
                grow = in(reg) (1.0 + trace).to_bits(),
                floor = in(reg) PRODUCT_FLOOR - 2,
                out("d0") _, out("d1") _, out("d2") _, out("d3") _, out("d4") _, out("d5") _,
                out("d6") _, out("d7") _, out("d8") _, out("d9") _, out("d10") _, out("d11") _,
                out("d12") _, out("d13") _, out("d14") _, out("d15") _, out("d16") _,
                out("d17") _, out("d18") _, out("d19") _, out("d20") _, out("d21") _,
                out("d22") _, out("d23") _, out("d24") _, out("d25") _, out("d26") _,
                out("d27") _, out("d28") _, out("d29") _, out("d30") _, out("d31") _,
                options(nostack),
            );
        }
    }
    for (i, v) in bound.iter_mut().enumerate() {
        if i >= 4 * blocks || *v > 1.0 {
            *v = f32::from(u8::from(reach_lane(column, i, level, trace)));
        }
    }
    Ok(bound.iter().rposition(|&v| v != 0.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use alloc::vec::Vec;

    /// Products as the response makes them: both signs, zeros of both
    /// signs, magnitudes from about 2^-60 to 2^-3.
    fn products(len: usize, seed: u64) -> Vec<f32> {
        let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
        (0..len)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                match state % 23 {
                    0 => 0.0,
                    1 => -0.0,
                    _ => {
                        let m = 1.0 + (state >> 40) as f32 / (1u64 << 24) as f32;
                        let e = -(((state >> 8) % 58) as i32) - 3;
                        let v = m * 2f32.powi(e);
                        if state & 0x10 != 0 { -v } else { v }
                    }
                }
            })
            .collect()
    }

    /// The VFP box sums equal the scalar row sums bit for bit at every width
    /// up to 70 and every odd block size, and write nothing when off.
    #[test]
    fn armv7_row_sums_match_scalar_bit_for_bit() {
        crate::accel::conform(
            "eidos.features.response_box_sums",
            daedalus_accel::Backend::Neon32,
            || {
                for bs in (1..=31).step_by(2) {
                    for n in 1..=70usize {
                        let ext: [Vec<f32>; 3] = core::array::from_fn(|c| {
                            products(n - 1 + bs, (bs * 97 + n * 3 + c) as u64)
                        });
                        let refs = [&ext[0][..], &ext[1][..], &ext[2][..]];
                        let mut want: [Vec<f64>; 3] = core::array::from_fn(|_| vec![0f64; n]);
                        let [w0, w1, w2] = &mut want;
                        super::super::row_sums3(
                            refs,
                            bs,
                            [w0, w1, w2],
                            crate::route::Route::Scalar,
                        );
                        let mut got: [Vec<f64>; 3] = core::array::from_fn(|_| vec![f64::NAN; n]);
                        for c in 0..3 {
                            got[c][0] = want[c][0];
                        }
                        let [g0, g1, g2] = &mut got;
                        let done = row_sums3(refs, bs, [g0, g1, g2]);
                        assert_eq!(done, available(), "bs {bs} n {n}");
                        if !done {
                            continue;
                        }
                        for c in 0..3 {
                            let bits =
                                |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
                            assert_eq!(bits(&got[c]), bits(&want[c]), "bs {bs} n {n} product {c}");
                        }
                    }
                }
            },
        );
    }

    /// The scalar reach row: vertical sums, then the bound per pixel.
    fn reach_reference(
        cov: [&[f32]; 3],
        width: usize,
        n: usize,
        level: f32,
        trace: f32,
    ) -> Option<usize> {
        let column: [Vec<f32>; 3] = core::array::from_fn(|c| {
            (0..n + 2)
                .map(|i| (cov[c][i] + cov[c][width + i]) + cov[c][2 * width + i])
                .collect()
        });
        (0..n).rev().find(|&i| {
            let s = |c: usize| (column[c][i] + column[c][i + 1]) + column[c][i + 2];
            let (a, b, c) = (s(0), s(1), s(2));
            let t = level - (a + c) * trace;
            let (p, q) = (a - t, c - t);
            (p > 0.0) & (q > 0.0) & (p * q * (1.0 + trace) >= b * b)
        })
    }

    /// The NEON reach rows give the scalar flags on planes with subnormal
    /// inputs, tiny normals where products and differences come out
    /// subnormal, zeros of both signs and ordinary products; rows the guard
    /// sends back return `Err`, and the NEON lanes run on most rows.
    #[test]
    fn armv7_reach_rows_match_scalar_with_subnormals() {
        crate::accel::conform(
            "eidos.features.response_reach_scan",
            daedalus_accel::Backend::Neon32,
            || {
                const TRACE: f32 = 1.0 / 65536.0;
                // A lane whose products are subnormal: p = q ~ 2^-68,
                // b ~ 2^-67 per pixel, so b * b > p * q in IEEE but both
                // flush to zero on NEON (where the unguarded test passes).
                let (w, n) = (9usize, 7usize);
                let tiny = 2f32.powi(-70) / 9.0;
                let mut planes: [Vec<f32>; 3] = core::array::from_fn(|_| vec![tiny; 3 * w]);
                planes[1].fill(2f32.powi(-67) / 9.0);
                let cov = [&planes[0][..], &planes[1][..], &planes[2][..]];
                let mut column: [Vec<f32>; 3] = core::array::from_fn(|_| vec![0.0; w]);
                let mut bound = vec![0.0; w];
                let want = reach_reference(cov, w, n, 0.0, TRACE);
                assert_eq!(want, None);
                let [c0, c1, c2] = &mut column;
                let got = reach_row(cov, w, 1, 1, n, 0.0, TRACE, [c0, c1, c2], &mut bound);
                assert_eq!(got, if available() { Ok(want) } else { Err(()) });

                let mut state = 0x2545_f491_4f6c_dd1du64;
                let mut next = move || {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    state
                };
                let (mut ran, mut found) = (0usize, 0usize);
                for round in 0..1200 {
                    let w = 3 + round % 41;
                    let n = w - 2;
                    // Each plane draws from one magnitude band per round, so
                    // some rows are clean (NEON) and some carry subnormals.
                    let planes: [Vec<f32>; 3] = core::array::from_fn(|_| {
                        // Bands 0 and 1 (below 2^-100) are rarer.
                        let band = [0, 1, 2, 2, 3, 3, 4, 4, 4, 4][(next() % 10) as usize];
                        (0..3 * w)
                            .map(|_| {
                                let r = next();
                                let m = 1.0 + (r >> 40) as f32 / (1u64 << 24) as f32;
                                let v = match (band, r % 13) {
                                    (_, 0) => 0.0,
                                    (_, 1) => -0.0,
                                    (0, 2) => f32::from_bits((r >> 9) as u32 & 0x007f_ffff),
                                    (0 | 1, _) => m * 2f32.powi(-(100 + (r >> 20) as i32 % 26)),
                                    (2, _) => m * 2f32.powi(-(64 + (r >> 20) as i32 % 36)),
                                    (3, _) => m * 2f32.powi(-(30 + (r >> 20) as i32 % 40)),
                                    _ => m * 2f32.powi(-(3 + (r >> 20) as i32 % 20)),
                                };
                                if r & 0x100 != 0 && band != 4 { -v } else { v }
                            })
                            .collect()
                    });
                    let cov = [&planes[0][..], &planes[1][..], &planes[2][..]];
                    let levels = [
                        0.0f32,
                        -2f32.powi(-30),
                        1e-4,
                        0.01,
                        2f32.powi(-70),
                        2f32.powi(-62),
                    ];
                    let level = levels[round % levels.len()];
                    let want = reach_reference(cov, w, n, level, TRACE);
                    let mut column: [Vec<f32>; 3] = core::array::from_fn(|_| vec![f32::NAN; w]);
                    let mut bound = vec![f32::NAN; w];
                    let [c0, c1, c2] = &mut column;
                    let got = reach_row(cov, w, 1, 1, n, level, TRACE, [c0, c1, c2], &mut bound);
                    if let Ok(got) = got {
                        assert_eq!(got, want, "round {round} width {w} level {level:e}");
                        ran += 1;
                        found += usize::from(want.is_some());
                    }
                }
                if available() {
                    assert!(
                        ran > 100 && found > 20,
                        "{ran} rows on NEON, {found} with a reach"
                    );
                } else {
                    assert_eq!(ran, 0);
                }
            },
        );
    }
}
