#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! RVV 1.0 kernel for the Douglas-Peucker farthest-point scan: the squared
//! line numerator `|dy * x - dx * y + line_term|^2` over a run of points,
//! with the first index that reaches the maximum. The scalar reference is
//! `farthest_from_line` in the parent module.
//!
//! Each lane keeps the first maximum of its own indices with a strict `<`
//! select, so a lane holds the first occurrence of its maximum. The final
//! reduction takes the largest value and, among the lanes holding it, the
//! lowest index: the first index of the overall maximum, as the scalar scan.
//! Every numerator is the scalar expression in the scalar order (`dy * x`,
//! `dx * y`, the subtraction, `+ line_term`, the absolute value, the square),
//! all IEEE single operations without fusing, so the values are bit-identical.
//! The strips are strip-mined at e32/m1 with the tail-undisturbed policy, so
//! nothing depends on VLEN.

use crate::PointI;
use core::arch::asm;
use eidos_frame::rvv::available;

/// The largest squared numerator over `points` and its first index, or
/// `None` without V (the caller runs the scalar scan). `points` is non-empty.
pub(crate) fn farthest_from_line(
    points: &[PointI],
    dx: f32,
    dy: f32,
    line_term: f32,
) -> Option<(f32, usize)> {
    if points.is_empty() || !available() {
        return None;
    }
    let (max, index) = unsafe {
        farthest_scan(
            points.as_ptr().cast::<u8>(),
            points.len(),
            dx,
            dy,
            line_term,
        )
    };
    Some((max, index as usize))
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
unsafe fn farthest_scan(
    points: *const u8,
    n: usize,
    dx: f32,
    dy: f32,
    line_term: f32,
) -> (f32, u64) {
    let max: f32;
    let index: u64;
    asm!(
        ".option push",
        ".option arch, +v",
        // Lane accumulators over VLMAX lanes: v8 max, v9 first index,
        // v11 the lane's index in this strip (base + lane).
        "vsetvli {vl}, zero, e32, m1, tu, mu",
        "vmv.v.i v8, 0",
        "vmv.v.i v9, 0",
        "vid.v v11",
        "2:",
        "vsetvli {vl}, {n}, e32, m1, tu, mu",
        "vlse32.v v12, ({p}), {stride}",
        "addi {t}, {p}, 4",
        "vlse32.v v13, ({t}), {stride}",
        "vfcvt.f.x.v v12, v12",
        "vfcvt.f.x.v v13, v13",
        "vfmul.vf v12, v12, {dy}",
        "vfmul.vf v13, v13, {dx}",
        "vfsub.vv v12, v12, v13",
        "vfadd.vf v12, v12, {lt}",
        "vfabs.v v12, v12",
        "vfmul.vv v12, v12, v12",
        "vmflt.vv v0, v8, v12",
        "vmerge.vvm v8, v8, v12, v0",
        "vmerge.vvm v9, v9, v11, v0",
        "vadd.vx v11, v11, {vl}",
        "slli {t}, {vl}, 3",
        "add {p}, {p}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        // Reduce over all VLMAX lanes: the largest value, then the lowest
        // index among the lanes that hold it.
        "vsetvli {vl}, zero, e32, m1, tu, mu",
        "vmv.v.i v12, 0",
        "vfredmax.vs v13, v8, v12",
        "vfmv.f.s {max}, v13",
        "vmfeq.vf v0, v8, {max}",
        "vmv.v.i v14, -1",
        "vmerge.vvm v14, v14, v9, v0",
        "vredminu.vs v15, v14, v14",
        "vmv.x.s {index}, v15",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        p = inout(reg) points => _,
        stride = in(reg) core::mem::size_of::<PointI>(),
        dx = in(freg) dx,
        dy = in(freg) dy,
        lt = in(freg) line_term,
        max = out(freg) max,
        index = out(reg) index,
        options(nostack),
    );
    (max, index)
}

/// The sum of the `points.len() - 1` edge lengths of an open polyline, added
/// in order from `0.0` as the scalar loop adds them. `points` has at least
/// two points. `None` without V.
pub(crate) fn open_path_length(points: &[PointI]) -> Option<f32> {
    if points.len() < 2 || !available() {
        return None;
    }
    Some(unsafe { path_length_scan(points.as_ptr().cast::<u8>(), points.len() - 1) })
}

#[inline(never)]
unsafe fn path_length_scan(points: *const u8, edges: usize) -> f32 {
    let sum: f32;
    asm!(
        ".option push",
        ".option arch, +v",
        // The running sum is element 0 of v16; vfredosum adds each strip's
        // edges to it in element order, so the sum is the scalar left fold.
        "vsetvli {vl}, zero, e32, m1, ta, ma",
        "vmv.v.i v16, 0",
        "2:",
        "vsetvli {vl}, {n}, e32, m2, ta, ma",
        "vlse32.v v8, ({p}), {stride}",
        "addi {t}, {p}, 4",
        "vlse32.v v10, ({t}), {stride}",
        "addi {t}, {p}, 8",
        "vlse32.v v12, ({t}), {stride}",
        "addi {t}, {p}, 12",
        "vlse32.v v14, ({t}), {stride}",
        // |dx| and |dy| as u32 (max less min, exact for any two i32s), then
        // to f32: the squares of the scalar's rounded i64 differences.
        "vmax.vv v18, v8, v12",
        "vmin.vv v8, v8, v12",
        "vsub.vv v8, v18, v8",
        "vmax.vv v20, v10, v14",
        "vmin.vv v10, v10, v14",
        "vsub.vv v10, v20, v10",
        "vfcvt.f.xu.v v8, v8",
        "vfcvt.f.xu.v v10, v10",
        "vfmul.vv v8, v8, v8",
        "vfmul.vv v10, v10, v10",
        "vfadd.vv v8, v8, v10",
        "vfsqrt.v v8, v8",
        "vfredosum.vs v16, v8, v16",
        "slli {t}, {vl}, 3",
        "add {p}, {p}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        "vfmv.f.s {sum}, v16",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) edges => _,
        p = inout(reg) points => _,
        stride = in(reg) core::mem::size_of::<PointI>(),
        sum = out(freg) sum,
        options(nostack),
    );
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }

        fn below(&mut self, n: u64) -> u64 {
            self.next() % n
        }

        fn coord(&mut self, span: u64) -> i32 {
            self.below(span) as i32 - (span / 2) as i32
        }
    }

    /// The scalar one-scan reference: strict `>` keeps the first maximum.
    fn reference(points: &[PointI], dx: f32, dy: f32, line_term: f32) -> (f32, usize) {
        let mut max = 0.0f32;
        let mut index = 0usize;
        for (i, p) in points.iter().enumerate() {
            let numerator = ((dy * p.x as f32) - (dx * p.y as f32) + line_term).abs();
            let value = numerator * numerator;
            if value > max {
                max = value;
                index = i;
            }
        }
        (max, index)
    }

    #[test]
    fn farthest_matches_the_scalar_scan() {
        crate::accel::conform(
            "eidos.contour.approximate_douglas_peucker",
            daedalus_accel::Backend::Rvv,
            || {
                let mut rng = Rng(0x4d59_5dd1_2f0b_7a13);
                for len in [1usize, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 33, 100, 257, 1000] {
                    for round in 0..40 {
                        // Coarse coordinates make equal values (ties) common, which
                        // is where the first-index rule matters.
                        let span = if round % 2 == 0 { 6 } else { 4000 };
                        let points: Vec<PointI> = (0..len)
                            .map(|_| PointI {
                                x: rng.coord(span),
                                y: rng.coord(span),
                            })
                            .collect();
                        let dx = rng.coord(span) as f32;
                        let dy = rng.coord(span) as f32;
                        let line_term = rng.coord(span * 3) as f32;
                        let want = reference(&points, dx, dy, line_term);
                        match farthest_from_line(&points, dx, dy, line_term) {
                            None => assert!(!available()),
                            Some(got) => {
                                assert!(available());
                                assert_eq!(
                                    got.0.to_bits(),
                                    want.0.to_bits(),
                                    "len={len} round={round}"
                                );
                                assert_eq!(got.1, want.1, "len={len} round={round}");
                            }
                        }
                    }
                }
            },
        );
    }

    /// The scalar loop of `polygon_perimeter`: the edges added in order.
    fn path_reference(points: &[PointI]) -> f32 {
        let mut sum = 0.0;
        for pair in points.windows(2) {
            let dx = (pair[0].x - pair[1].x) as f32;
            let dy = (pair[0].y - pair[1].y) as f32;
            sum += (dx * dx + dy * dy).sqrt();
        }
        sum
    }

    #[test]
    fn path_length_matches_the_ordered_scalar_sum() {
        crate::accel::conform(
            "eidos.contour.contour_perimeter",
            daedalus_accel::Backend::Rvv,
            || {
                let mut rng = Rng(0x0bad_5eed_1234_5679);
                for len in [2usize, 3, 4, 5, 7, 8, 9, 15, 16, 17, 33, 100, 257, 1000] {
                    for round in 0..30 {
                        let span = if round % 2 == 0 { 40 } else { 60_000 };
                        let points: Vec<PointI> = (0..len)
                            .map(|_| PointI {
                                x: rng.coord(span),
                                y: rng.coord(span),
                            })
                            .collect();
                        let want = path_reference(&points);
                        match open_path_length(&points) {
                            None => assert!(!available()),
                            Some(got) => {
                                assert!(available());
                                assert_eq!(
                                    got.to_bits(),
                                    want.to_bits(),
                                    "len={len} round={round}"
                                );
                            }
                        }
                    }
                }
            },
        );
    }

    #[test]
    fn all_zero_numerators_report_index_zero() {
        let points = vec![PointI { x: 0, y: 0 }; 37];
        match farthest_from_line(&points, 0.0, 0.0, 0.0) {
            None => assert!(!available()),
            Some(got) => assert_eq!(got, (0.0, 0)),
        }
    }
}
