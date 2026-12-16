#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! 32-bit ARM NEON kernels for the two passes of `farthest_point_pair`: the
//! eight extremes of x, y, x + y and x - y (saturating, as `saturating_add`
//! and `saturating_sub`), then the first index reaching each. aarch64 gets
//! the same passes vectorised by the compiler; on 32-bit ARM the build has no
//! NEON code generation, so they are inline asm (`.fpu neon`), four points per
//! step (`vld2.32` splits x and y). The caller reduces the lanes and scans the
//! remainder after the last group with the scalar rule.

use crate::PointI;
use core::arch::asm;
use eidos_frame::armv7::available;

/// The kernels read a point as two `i32` at offsets 0 and 4.
const POINT_LAYOUT: bool = core::mem::size_of::<PointI>() == 8
    && core::mem::offset_of!(PointI, x) == 0
    && core::mem::offset_of!(PointI, y) == 4;

/// The first indices of the extremes, in the order `[min x, max x, min y,
/// max y, min x+y, max x+y, min x-y, max x-y]`, or `None` without NEON.
/// `points` is non-empty.
pub(super) fn extreme_indices(points: &[PointI]) -> Option<[u32; 8]> {
    if points.is_empty() || !POINT_LAYOUT || !available() {
        return None;
    }
    let sum = |point: &PointI| point.x.saturating_add(point.y);
    let difference = |point: &PointI| point.x.saturating_sub(point.y);
    let groups = points.len() / 4;
    let tail = &points[groups * 4..];
    let ptr = points.as_ptr().cast::<u8>();

    // Pass 1: lane extremes, `[min, max]` per quantity, four lanes each.
    let mut lanes = [0i32; 32];
    if groups > 0 {
        unsafe { extremes_scan(ptr, groups * 4, lanes.as_mut_ptr()) };
    }
    let mut extremes = [
        i32::MAX,
        i32::MIN,
        i32::MAX,
        i32::MIN,
        i32::MAX,
        i32::MIN,
        i32::MAX,
        i32::MIN,
    ];
    if groups > 0 {
        for (k, extreme) in extremes.iter_mut().enumerate() {
            let lane = &lanes[4 * k..4 * k + 4];
            *extreme = if k % 2 == 0 {
                lane.iter().copied().min().unwrap_or(i32::MAX)
            } else {
                lane.iter().copied().max().unwrap_or(i32::MIN)
            };
        }
    }
    for point in tail {
        let values = [point.x, point.y, sum(point), difference(point)];
        for (k, value) in values.into_iter().enumerate() {
            extremes[2 * k] = extremes[2 * k].min(value);
            extremes[2 * k + 1] = extremes[2 * k + 1].max(value);
        }
    }

    // Pass 2: the lowest index reaching each extreme, in two halves (x and y,
    // then the sum and the difference) so each fits the register file.
    let mut first = [u32::MAX; 8];
    if groups > 0 {
        let mut lane_first = [u32::MAX; 32];
        unsafe {
            first_index_scan::<false>(
                ptr,
                groups * 4,
                extremes[..4].as_ptr(),
                lane_first[..16].as_mut_ptr(),
            );
            first_index_scan::<true>(
                ptr,
                groups * 4,
                extremes[4..].as_ptr(),
                lane_first[16..].as_mut_ptr(),
            );
        }
        for (k, slot) in first.iter_mut().enumerate() {
            *slot = lane_first[4 * k..4 * k + 4]
                .iter()
                .copied()
                .min()
                .unwrap_or(u32::MAX);
        }
    }
    for (i, point) in tail.iter().enumerate() {
        let index = (groups * 4 + i) as u32;
        let values = [
            point.x,
            point.x,
            point.y,
            point.y,
            sum(point),
            sum(point),
            difference(point),
            difference(point),
        ];
        for k in 0..8 {
            if values[k] == extremes[k] {
                first[k] = first[k].min(index);
            }
        }
    }
    Some(first)
}

/// Lane extremes over `n` points (a multiple of 4): `out` receives four
/// lanes each of min x, max x, min y, max y, min x+y, max x+y, min x-y,
/// max x-y.
#[inline(never)]
unsafe fn extremes_scan(points: *const u8, n: usize, out: *mut i32) {
    asm!(
        ".fpu neon",
        "vmvn.i32 q8, #0x80000000",
        "vmov.i32 q9, #0x80000000",
        "vmov q10, q8",
        "vmov q11, q9",
        "vmov q12, q8",
        "vmov q13, q9",
        "vmov q14, q8",
        "vmov q15, q9",
        "2:",
        "vld2.32 {{d0, d1, d2, d3}}, [{p}]!",
        "vqadd.s32 q2, q0, q1",
        "vqsub.s32 q3, q0, q1",
        "vmin.s32 q8, q8, q0",
        "vmax.s32 q9, q9, q0",
        "vmin.s32 q10, q10, q1",
        "vmax.s32 q11, q11, q1",
        "vmin.s32 q12, q12, q2",
        "vmax.s32 q13, q13, q2",
        "vmin.s32 q14, q14, q3",
        "vmax.s32 q15, q15, q3",
        "subs {n}, {n}, #4",
        "bne 2b",
        "vst1.32 {{d16, d17, d18, d19}}, [{out}]!",
        "vst1.32 {{d20, d21, d22, d23}}, [{out}]!",
        "vst1.32 {{d24, d25, d26, d27}}, [{out}]!",
        "vst1.32 {{d28, d29, d30, d31}}, [{out}]",
        n = inout(reg) n => _,
        p = inout(reg) points => _,
        out = inout(reg) out => _,
        out("d0") _, out("d1") _, out("d2") _, out("d3") _, out("d4") _, out("d5") _, out("d6") _, out("d7") _,
        out("d16") _, out("d17") _, out("d18") _, out("d19") _, out("d20") _, out("d21") _, out("d22") _, out("d23") _,
        out("d24") _, out("d25") _, out("d26") _, out("d27") _, out("d28") _, out("d29") _, out("d30") _, out("d31") _,
        options(nostack),
    );
}

/// Lane first indices over `n` points (a multiple of 4) of the four extremes
/// `[low a, high a, low b, high b]` with `(a, b) = (x, y)`, or `(x + y, x - y)`
/// when `DERIVED`: a lane takes `index` where it reaches the extreme and
/// `u32::MAX` elsewhere (`index | !mask`), and keeps the minimum.
#[inline(never)]
unsafe fn first_index_scan<const DERIVED: bool>(
    points: *const u8,
    n: usize,
    extremes: *const i32,
    out: *mut u32,
) {
    macro_rules! scan {
        ($($derive:literal),*) => {
            asm!(
                ".fpu neon",
                "vld1.32 {{d0, d1}}, [{ext}]",
                "vdup.32 q4, d0[0]",
                "vdup.32 q5, d0[1]",
                "vdup.32 q6, d1[0]",
                "vdup.32 q7, d1[1]",
                "vmov.i8 q8, #0xff",
                "vmov q9, q8",
                "vmov q10, q8",
                "vmov q11, q8",
                "vmov.i32 q13, #4",
                "vld1.32 {{d24, d25}}, [{lanes}]",
                "2:",
                "vld2.32 {{d0, d1, d2, d3}}, [{p}]!",
                $($derive,)*
                "vceq.i32 q3, q0, q4",
                "vorn q3, q12, q3",
                "vmin.u32 q8, q8, q3",
                "vceq.i32 q3, q0, q5",
                "vorn q3, q12, q3",
                "vmin.u32 q9, q9, q3",
                "vceq.i32 q3, q1, q6",
                "vorn q3, q12, q3",
                "vmin.u32 q10, q10, q3",
                "vceq.i32 q3, q1, q7",
                "vorn q3, q12, q3",
                "vmin.u32 q11, q11, q3",
                "vadd.i32 q12, q12, q13",
                "subs {n}, {n}, #4",
                "bne 2b",
                "vst1.32 {{d16, d17, d18, d19}}, [{out}]!",
                "vst1.32 {{d20, d21, d22, d23}}, [{out}]",
                n = inout(reg) n => _,
                p = inout(reg) points => _,
                out = inout(reg) out => _,
                ext = in(reg) extremes,
                lanes = in(reg) LANES.as_ptr(),
                out("d0") _, out("d1") _, out("d2") _, out("d3") _, out("d4") _, out("d5") _, out("d6") _, out("d7") _,
                out("d8") _, out("d9") _, out("d10") _, out("d11") _,
                out("d12") _, out("d13") _, out("d14") _, out("d15") _,
                out("d16") _, out("d17") _, out("d18") _, out("d19") _, out("d20") _, out("d21") _, out("d22") _, out("d23") _,
                out("d24") _, out("d25") _, out("d26") _, out("d27") _,
                options(nostack),
            )
        };
    }
    const LANES: [u32; 4] = [0, 1, 2, 3];
    if DERIVED {
        scan!(
            "vqadd.s32 q2, q0, q1",
            "vqsub.s32 q1, q0, q1",
            "vmov q0, q2"
        );
    } else {
        scan!();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extreme_indices_match_the_scalar_passes() {
        crate::accel::conform(
            "eidos.contour.contour_area_and_hull",
            daedalus_accel::Backend::Neon32,
            || {
                let mut state = 0x9e37_79b9_7f4a_7c15u64;
                let mut next = |bound: u64| {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    state % bound
                };
                for case in 0..3000 {
                    let len = 1 + next(80) as usize;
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
                                    next(spread) as i32
                                },
                            }
                        })
                        .collect();
                    let sum = |p: &PointI| p.x.saturating_add(p.y);
                    let diff = |p: &PointI| p.x.saturating_sub(p.y);
                    let keys: [&dyn Fn(&PointI) -> i32; 4] = [&|p| p.x, &|p| p.y, &sum, &diff];
                    let mut want = [0u32; 8];
                    for (k, key) in keys.iter().enumerate() {
                        let low = points.iter().map(key).min().unwrap();
                        let high = points.iter().map(key).max().unwrap();
                        want[2 * k] = points.iter().position(|p| key(p) == low).unwrap() as u32;
                        want[2 * k + 1] =
                            points.iter().position(|p| key(p) == high).unwrap() as u32;
                    }
                    match extreme_indices(&points) {
                        Some(got) => assert_eq!(got, want, "case {case} {points:?}"),
                        None => assert!(!available()),
                    }
                }
            },
        );
    }
}
