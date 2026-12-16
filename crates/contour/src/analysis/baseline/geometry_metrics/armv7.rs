#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! 32-bit ARM NEON kernels for the Douglas-Peucker farthest-point scan and
//! the edge-length sum of an open polyline. The scalar references are
//! `farthest_from_line` and `open_path_length` in the parent module.
//!
//! Each kernel is one inline asm block (`.fpu neon`) over groups of four
//! points (`vld2.32` splits x and y), with the NEON registers it uses declared
//! as clobbers; the caller finishes the remainder with the scalar code.
//! NEON arithmetic flushes subnormals to zero, but every value here comes
//! from integer coordinates: products and differences of integer-valued
//! floats are zero or at least 1 in magnitude, so no subnormal arises and
//! each NEON operation (round to nearest, no fusing) gives the scalar value.
//! The square root has no exact NEON form, so the path length takes each
//! lane's root with the VFP `vsqrt.f32` and adds the edges to the running sum
//! one by one in order, as the scalar fold does.

use crate::PointI;
use core::arch::asm;
use eidos_frame::armv7::available;

/// The kernels read a point as two `i32` at offsets 0 and 4.
const POINT_LAYOUT: bool = core::mem::size_of::<PointI>() == 8
    && core::mem::offset_of!(PointI, x) == 0
    && core::mem::offset_of!(PointI, y) == 4;

/// The largest squared numerator `|dy * x - dx * y + line_term|^2` over
/// `points` and its first index (0 when none is above zero), or `None`
/// without NEON (the caller runs the scalar scan).
///
/// Four lanes each keep the first maximum of their own points with a strict
/// `>` select; the lowest index among the lanes holding the overall maximum
/// is its first index, and the remainder after the last group is scanned
/// after them with a strict `>`, as the scalar lanes do.
pub(crate) fn farthest_from_line(
    points: &[PointI],
    dx: f32,
    dy: f32,
    line_term: f32,
) -> Option<(f32, usize)> {
    if !POINT_LAYOUT || !available() {
        return None;
    }
    let groups = points.len() / 4;
    let mut lanes = [0u32; 8];
    if groups > 0 {
        let params = [
            dy.to_bits(),
            dx.to_bits(),
            line_term.to_bits(),
            0,
            0,
            1,
            2,
            3,
        ];
        unsafe {
            farthest_scan(
                points.as_ptr().cast::<u8>(),
                groups * 4,
                params.as_ptr(),
                lanes.as_mut_ptr(),
            )
        };
    }
    let mut max = 0.0f32;
    let mut index = 0usize;
    for lane in 0..4 {
        let value = f32::from_bits(lanes[lane]);
        let at = lanes[4 + lane] as usize;
        if value > max || (value == max && max > 0.0 && at < index) {
            max = value;
            index = at;
        }
    }
    for (i, point) in points.iter().enumerate().skip(groups * 4) {
        let numerator = ((dy * point.x as f32) - (dx * point.y as f32) + line_term).abs();
        let value = numerator * numerator;
        if value > max {
            max = value;
            index = i;
        }
    }
    Some((max, index))
}

/// `params` is `[dy, dx, line_term, 0, 0, 1, 2, 3]` (f32 bits, then the lane
/// indices); `out` receives the four lane maxima then their four indices.
#[inline(never)]
unsafe fn farthest_scan(points: *const u8, n: usize, params: *const u32, out: *mut u32) {
    asm!(
        ".fpu neon",
        "vld1.32 {{d24, d25, d26, d27}}, [{params}]",
        "vdup.32 q14, d24[0]",
        "vdup.32 q15, d24[1]",
        "vmov q10, q13",
        "vdup.32 q12, d25[0]",
        "vmov.i32 q8, #0",
        "vmov.i32 q9, #0",
        "vmov.i32 q11, #4",
        "2:",
        "vld2.32 {{d0, d1, d2, d3}}, [{p}]!",
        "vcvt.f32.s32 q0, q0",
        "vcvt.f32.s32 q1, q1",
        "vmul.f32 q0, q0, q14",
        "vmul.f32 q1, q1, q15",
        "vsub.f32 q0, q0, q1",
        "vadd.f32 q0, q0, q12",
        "vabs.f32 q0, q0",
        "vmul.f32 q0, q0, q0",
        "vcgt.f32 q1, q0, q8",
        "vbit q8, q0, q1",
        "vbit q9, q10, q1",
        "vadd.i32 q10, q10, q11",
        "subs {n}, {n}, #4",
        "bne 2b",
        "vst1.32 {{d16, d17, d18, d19}}, [{out}]",
        n = inout(reg) n => _,
        p = inout(reg) points => _,
        params = in(reg) params,
        out = in(reg) out,
        out("d0") _, out("d1") _, out("d2") _, out("d3") _, out("d16") _, out("d17") _, out("d18") _, out("d19") _, out("d20") _, out("d21") _, out("d22") _, out("d23") _,
        out("d24") _, out("d25") _, out("d26") _, out("d27") _, out("d28") _, out("d29") _, out("d30") _, out("d31") _,
        options(nostack),
    );
}

/// The sum of the `points.len() - 1` edge lengths of an open polyline, added
/// in order from `0.0` as the scalar loop adds them. `None` without NEON or
/// with fewer than two points.
pub(crate) fn open_path_length(points: &[PointI]) -> Option<f32> {
    if points.len() < 2 || !POINT_LAYOUT || !available() {
        return None;
    }
    let edges = points.len() - 1;
    let groups = edges / 4;
    let mut sum = if groups > 0 {
        f32::from_bits(unsafe { path_length_scan(points.as_ptr().cast::<u8>(), groups) })
    } else {
        0.0
    };
    for pair in points[groups * 4..].windows(2) {
        sum += super::distance(pair[0], pair[1]);
    }
    Some(sum)
}

/// Four edges per step: points `i..i + 4` against `i + 1..i + 5`, the
/// squared lengths in NEON from the differences' magnitudes, then each lane's root and its addition to the
/// running sum (`s8`) in VFP, lane 0 first. Returns the sum's bits.
#[inline(never)]
unsafe fn path_length_scan(points: *const u8, groups: usize) -> u32 {
    let sum: u32;
    asm!(
        ".fpu neon",
        "vmov.i32 d4, #0",
        "2:",
        "vld2.32 {{d0, d1, d2, d3}}, [{p}]",
        "add {t}, {p}, #8",
        "vld2.32 {{d16, d17, d18, d19}}, [{t}]",
        // |dx| and |dy| as u32 (exact for any two i32s), then to f32:
        // the squares of the scalar's rounded i64 differences.
        "vabd.s32 q0, q0, q8",
        "vabd.s32 q1, q1, q9",
        "vcvt.f32.u32 q0, q0",
        "vcvt.f32.u32 q1, q1",
        "vmul.f32 q0, q0, q0",
        "vmul.f32 q1, q1, q1",
        "vadd.f32 q0, q0, q1",
        "vsqrt.f32 s0, s0",
        "vsqrt.f32 s1, s1",
        "vsqrt.f32 s2, s2",
        "vsqrt.f32 s3, s3",
        "vadd.f32 s8, s8, s0",
        "vadd.f32 s8, s8, s1",
        "vadd.f32 s8, s8, s2",
        "vadd.f32 s8, s8, s3",
        "add {p}, {p}, #32",
        "subs {n}, {n}, #1",
        "bne 2b",
        "vmov {sum}, s8",
        n = inout(reg) groups => _,
        p = inout(reg) points => _,
        t = out(reg) _,
        sum = out(reg) sum,
        out("d0") _, out("d1") _, out("d2") _, out("d3") _, out("d4") _, out("d5") _, out("d16") _, out("d17") _, out("d18") _, out("d19") _,
        options(nostack, readonly),
    );
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Rng(u64);

    impl Rng {
        fn below(&mut self, n: u32) -> i32 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 % u64::from(n)) as i32
        }
    }

    /// The lane says whether NEON is on (`ARM_EXPECT_NEON`, set by the qemu
    /// lanes), so the kernel tests cannot pass by skipping.
    #[test]
    fn lane_neon_state_is_the_expected_one() {
        extern crate std;
        let Ok(expect) = std::env::var("ARM_EXPECT_NEON") else {
            return;
        };
        assert_eq!(available(), expect == "1");
    }

    #[test]
    fn path_length_matches_ordered_scalar_sum() {
        crate::accel::conform(
            "eidos.contour.contour_perimeter",
            daedalus_accel::Backend::Neon32,
            || {
                let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
                for len in (0..40).chain([63, 64, 65, 200, 1001]) {
                    for spread in [3u32, 50, 4000] {
                        let points: Vec<PointI> = (0..len)
                            .map(|_| PointI {
                                x: rng.below(spread) - (spread / 2) as i32,
                                y: rng.below(spread),
                            })
                            .collect();
                        let mut want = 0.0f32;
                        for pair in points.windows(2) {
                            let dx = (pair[0].x - pair[1].x) as f32;
                            let dy = (pair[0].y - pair[1].y) as f32;
                            want += (dx * dx + dy * dy).sqrt();
                        }
                        match open_path_length(&points) {
                            Some(got) => assert_eq!(got.to_bits(), want.to_bits(), "len={len}"),
                            None => assert!(len < 2 || !available()),
                        }
                    }
                }
            },
        );
    }

    #[test]
    fn farthest_scan_matches_strict_scan() {
        crate::accel::conform(
            "eidos.contour.approximate_douglas_peucker",
            daedalus_accel::Backend::Neon32,
            || {
                let mut rng = Rng(0x2545_f491_4f6c_dd1d);
                for case in 0..3000 {
                    let len = 1 + rng.below(70) as usize;
                    let spread = if case % 2 == 0 { 4 } else { 3000 };
                    let points: Vec<PointI> = (0..len)
                        .map(|_| PointI {
                            x: rng.below(spread),
                            y: rng.below(spread),
                        })
                        .collect();
                    let (dx, dy) = (rng.below(spread) as f32 - 7.0, rng.below(spread) as f32);
                    let line_term = rng.below(spread) as f32 * 3.0 - 11.0;
                    let (mut max, mut index) = (0.0f32, 0usize);
                    for (i, point) in points.iter().enumerate() {
                        let numerator =
                            ((dy * point.x as f32) - (dx * point.y as f32) + line_term).abs();
                        if numerator * numerator > max {
                            max = numerator * numerator;
                            index = i;
                        }
                    }
                    match farthest_from_line(&points, dx, dy, line_term) {
                        Some((got, at)) => {
                            assert_eq!(got.to_bits(), max.to_bits(), "case {case}");
                            assert_eq!(at, index, "case {case}");
                        }
                        None => assert!(!available()),
                    }
                }
            },
        );
    }
}
