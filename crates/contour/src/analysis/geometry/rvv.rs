#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! RVV 1.0 kernels for the two passes of `farthest_point_pair`: the eight
//! extremes of x, y, x + y and x - y (saturating, as `saturating_add` and
//! `saturating_sub`), then the first index reaching each. The scalar
//! reference is `extreme_indices_scalar` in the parent module, and the 28
//! pairs over the eight indices stay scalar there.
//!
//! Each pass is one inline asm block inside `.option arch, +v`, strip-mined
//! at e32/m1 with the tail- and mask-undisturbed policy: `vlseg2e32.v` splits
//! a strip of points into x and y, the lane accumulators keep their values
//! in lanes past a short last strip, and a final reduction over all VLMAX
//! lanes gives the result. Pass 2 keeps, per extreme, the lowest index of a
//! lane that reaches it (a masked `vminu` of the running index), so the
//! reduction's minimum is the first index overall. Nothing depends on VLEN.

use crate::PointI;
use core::arch::asm;
use eidos_frame::rvv::available;

/// The kernels read a point as two `i32` at offsets 0 and 4.
const POINT_LAYOUT: bool = core::mem::size_of::<PointI>() == 8
    && core::mem::offset_of!(PointI, x) == 0
    && core::mem::offset_of!(PointI, y) == 4;

/// The first indices of the extremes, in the order `[min x, max x, min y,
/// max y, min x+y, max x+y, min x-y, max x-y]`, or `None` without V.
/// `points` is non-empty and shorter than `u32::MAX` points.
pub(super) fn extreme_indices(points: &[PointI]) -> Option<[u32; 8]> {
    if points.is_empty() || points.len() >= u32::MAX as usize || !POINT_LAYOUT || !available() {
        return None;
    }
    let ptr = points.as_ptr().cast::<u8>();
    let mut extremes = [0i32; 8];
    let mut first = [u32::MAX; 8];
    unsafe {
        extremes_scan(ptr, points.len(), extremes.as_mut_ptr());
        first_index_scan(ptr, points.len(), extremes.as_ptr(), first.as_mut_ptr());
    }
    Some(first)
}

/// The eight extremes over `n > 0` points, stored to `out` in the order of
/// [`extreme_indices`].
#[inline(never)]
unsafe fn extremes_scan(points: *const u8, n: usize, out: *mut i32) {
    asm!(
        ".option push",
        ".option arch, +v",
        // Lane accumulators over all VLMAX lanes: v16/v17 min/max x,
        // v18/v19 y, v20/v21 x + y, v22/v23 x - y.
        "vsetvli {vl}, zero, e32, m1, tu, mu",
        "vmv.v.x v16, {imax}",
        "vmv.v.x v17, {imin}",
        "vmv.v.v v18, v16",
        "vmv.v.v v19, v17",
        "vmv.v.v v20, v16",
        "vmv.v.v v21, v17",
        "vmv.v.v v22, v16",
        "vmv.v.v v23, v17",
        "2:",
        "vsetvli {vl}, {n}, e32, m1, tu, mu",
        "vlseg2e32.v v8, ({p})",
        "vsadd.vv v10, v8, v9",
        "vssub.vv v11, v8, v9",
        "vmin.vv v16, v16, v8",
        "vmax.vv v17, v17, v8",
        "vmin.vv v18, v18, v9",
        "vmax.vv v19, v19, v9",
        "vmin.vv v20, v20, v10",
        "vmax.vv v21, v21, v10",
        "vmin.vv v22, v22, v11",
        "vmax.vv v23, v23, v11",
        "slli {t}, {vl}, 3",
        "add {p}, {p}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        "vsetvli {vl}, zero, e32, m1, tu, mu",
        "vredmin.vs v24, v16, v16",
        "vmv.x.s {t}, v24",
        "sw {t}, 0({out})",
        "vredmax.vs v24, v17, v17",
        "vmv.x.s {t}, v24",
        "sw {t}, 4({out})",
        "vredmin.vs v24, v18, v18",
        "vmv.x.s {t}, v24",
        "sw {t}, 8({out})",
        "vredmax.vs v24, v19, v19",
        "vmv.x.s {t}, v24",
        "sw {t}, 12({out})",
        "vredmin.vs v24, v20, v20",
        "vmv.x.s {t}, v24",
        "sw {t}, 16({out})",
        "vredmax.vs v24, v21, v21",
        "vmv.x.s {t}, v24",
        "sw {t}, 20({out})",
        "vredmin.vs v24, v22, v22",
        "vmv.x.s {t}, v24",
        "sw {t}, 24({out})",
        "vredmax.vs v24, v23, v23",
        "vmv.x.s {t}, v24",
        "sw {t}, 28({out})",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        p = inout(reg) points => _,
        out = in(reg) out,
        imax = in(reg) i64::from(i32::MAX),
        imin = in(reg) i64::from(i32::MIN),
        out("v8") _, out("v9") _, out("v10") _, out("v11") _,
        out("v16") _, out("v17") _, out("v18") _, out("v19") _,
        out("v20") _, out("v21") _, out("v22") _, out("v23") _, out("v24") _,
        options(nostack),
    );
}

/// The first index over `n > 0` points reaching each of the eight
/// `extremes` (the order of [`extreme_indices`]), `u32::MAX` where none
/// does, stored to `out`.
#[inline(never)]
unsafe fn first_index_scan(points: *const u8, n: usize, extremes: *const i32, out: *mut u32) {
    asm!(
        ".option push",
        ".option arch, +v",
        "lw {e0}, 0({ext})",
        "lw {e1}, 4({ext})",
        "lw {e2}, 8({ext})",
        "lw {e3}, 12({ext})",
        "lw {e4}, 16({ext})",
        "lw {e5}, 20({ext})",
        "lw {e6}, 24({ext})",
        "lw {e7}, 28({ext})",
        // v16..v23 the lanes' first indices (all ones where none yet),
        // v12 each lane's point index (base + lane).
        "vsetvli {vl}, zero, e32, m1, tu, mu",
        "vmv.v.i v16, -1",
        "vmv.v.i v17, -1",
        "vmv.v.i v18, -1",
        "vmv.v.i v19, -1",
        "vmv.v.i v20, -1",
        "vmv.v.i v21, -1",
        "vmv.v.i v22, -1",
        "vmv.v.i v23, -1",
        "vid.v v12",
        "2:",
        "vsetvli {vl}, {n}, e32, m1, tu, mu",
        "vlseg2e32.v v8, ({p})",
        "vsadd.vv v10, v8, v9",
        "vssub.vv v11, v8, v9",
        "vmseq.vx v0, v8, {e0}",
        "vminu.vv v16, v16, v12, v0.t",
        "vmseq.vx v0, v8, {e1}",
        "vminu.vv v17, v17, v12, v0.t",
        "vmseq.vx v0, v9, {e2}",
        "vminu.vv v18, v18, v12, v0.t",
        "vmseq.vx v0, v9, {e3}",
        "vminu.vv v19, v19, v12, v0.t",
        "vmseq.vx v0, v10, {e4}",
        "vminu.vv v20, v20, v12, v0.t",
        "vmseq.vx v0, v10, {e5}",
        "vminu.vv v21, v21, v12, v0.t",
        "vmseq.vx v0, v11, {e6}",
        "vminu.vv v22, v22, v12, v0.t",
        "vmseq.vx v0, v11, {e7}",
        "vminu.vv v23, v23, v12, v0.t",
        "vadd.vx v12, v12, {vl}",
        "slli {t}, {vl}, 3",
        "add {p}, {p}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        "vsetvli {vl}, zero, e32, m1, tu, mu",
        "vredminu.vs v24, v16, v16",
        "vmv.x.s {t}, v24",
        "sw {t}, 0({out})",
        "vredminu.vs v24, v17, v17",
        "vmv.x.s {t}, v24",
        "sw {t}, 4({out})",
        "vredminu.vs v24, v18, v18",
        "vmv.x.s {t}, v24",
        "sw {t}, 8({out})",
        "vredminu.vs v24, v19, v19",
        "vmv.x.s {t}, v24",
        "sw {t}, 12({out})",
        "vredminu.vs v24, v20, v20",
        "vmv.x.s {t}, v24",
        "sw {t}, 16({out})",
        "vredminu.vs v24, v21, v21",
        "vmv.x.s {t}, v24",
        "sw {t}, 20({out})",
        "vredminu.vs v24, v22, v22",
        "vmv.x.s {t}, v24",
        "sw {t}, 24({out})",
        "vredminu.vs v24, v23, v23",
        "vmv.x.s {t}, v24",
        "sw {t}, 28({out})",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        p = inout(reg) points => _,
        ext = in(reg) extremes,
        out = in(reg) out,
        e0 = out(reg) _,
        e1 = out(reg) _,
        e2 = out(reg) _,
        e3 = out(reg) _,
        e4 = out(reg) _,
        e5 = out(reg) _,
        e6 = out(reg) _,
        e7 = out(reg) _,
        out("v0") _, out("v8") _, out("v9") _, out("v10") _, out("v11") _, out("v12") _,
        out("v16") _, out("v17") _, out("v18") _, out("v19") _,
        out("v20") _, out("v21") _, out("v22") _, out("v23") _, out("v24") _,
        options(nostack),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lane says whether V is present (`RVV_EXPECT_V`, set by the qemu
    /// lanes), so the kernel test below cannot pass by skipping.
    #[test]
    fn lane_v_state_is_the_expected_one() {
        extern crate std;
        let Ok(expect) = std::env::var("RVV_EXPECT_V") else {
            return;
        };
        assert_eq!(available(), expect == "1");
    }

    #[test]
    fn extreme_indices_match_the_scalar_passes() {
        crate::accel::conform(
            "eidos.contour.contour_area_and_hull",
            daedalus_accel::Backend::Rvv,
            || {
                let mut state = 0x9e37_79b9_7f4a_7c15u64;
                let mut next = |bound: u64| {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    state % bound
                };
                for case in 0..3000 {
                    // Every length up to 80 (short strips and every tail at
                    // VLEN 128 to 512), then a few long contours.
                    let len = if case < 240 {
                        1 + case % 80
                    } else {
                        1 + next(600) as usize
                    };
                    let points: Vec<PointI> = (0..len)
                        .map(|_| {
                            // Small spreads for ties; a few saturating extremes.
                            let spread = if case % 3 == 0 { 5 } else { 2000 };
                            let wide = case % 17 == 0 && next(4) == 0;
                            PointI {
                                x: if wide {
                                    i32::MAX - next(3) as i32
                                } else {
                                    next(spread) as i32 - 1000
                                },
                                y: if wide {
                                    i32::MIN + next(3) as i32
                                } else {
                                    next(spread) as i32 - 1000
                                },
                            }
                        })
                        .collect();
                    let want = super::super::extreme_indices_scalar(&points);
                    match extreme_indices(&points) {
                        Some(got) => assert_eq!(got, want, "case {case} len {len}"),
                        None => assert!(!available()),
                    }
                }
            },
        );
    }
}
