#![allow(unsafe_code)]

//! x86_64 AVX2 kernels for the Douglas-Peucker farthest-point scan and the
//! edge-length sum of an open polyline. The scalar references are
//! `farthest_from_line` and `open_path_length` in the parent module.
//!
//! Both read eight `i32` (four points) per 256-bit load. Every float
//! operation is the scalar one in IEEE single precision (round to nearest,
//! separate multiplies and adds, no FMA contraction; x86 keeps subnormals
//! with the default MXCSR), so each lane gives the scalar value: the scan
//! keeps each lane's first maximum with a strict `>` select and the merge
//! takes the largest value at its lowest index, the first index overall;
//! the path length takes eight edge roots at once (`vsqrtps` is exact) and
//! adds them to the running sum one by one in order, as the scalar fold
//! does. `None` on a CPU without AVX2, where the caller runs the scalar
//! code.

use crate::PointI;
use core::arch::x86_64::*;

/// The kernels read a point as two `i32` at offsets 0 and 4.
const _: () = assert!(
    core::mem::size_of::<PointI>() == 8
        && core::mem::offset_of!(PointI, x) == 0
        && core::mem::offset_of!(PointI, y) == 4
);

#[inline]
fn avx2() -> bool {
    // Test builds ask the host CPU: built without `std`, the crate sees
    // only compile-time features and its x86 tests could not reach these
    // kernels (`eidos_accel_conform::host_x86_avx2`).
    #[cfg(test)]
    return crate::accel::host_x86_avx2();
    #[cfg(not(test))]
    eidos_core::x86_feature_detected!("avx2")
}

/// The largest squared numerator `|dy * x - dx * y + line_term|^2` over
/// `points` and its first index (`(0.0, 0)` while none is above zero), as
/// the parent's `farthest_from_line`; `None` without AVX2.
pub(super) fn farthest_from_line(
    points: &[PointI],
    dx: f32,
    dy: f32,
    line_term: f32,
) -> Option<(f32, usize)> {
    if !avx2() {
        return None;
    }
    // SAFETY: AVX2 is present (checked above); the kernel reads only whole
    // groups of eight points inside `points`.
    let (lane_max, lane_index) = unsafe { farthest_scan(points, dx, dy, line_term) };
    let mut max = 0.0f32;
    let mut index = 0usize;
    for lane in 0..8 {
        let at = lane_index[lane] as usize;
        if lane_max[lane] > max || (lane_max[lane] == max && max > 0.0 && at < index) {
            max = lane_max[lane];
            index = at;
        }
    }
    let offset = points.len() / 8 * 8;
    for (i, point) in points[offset..].iter().enumerate() {
        let numerator = ((dy * point.x as f32) - (dx * point.y as f32) + line_term).abs();
        let value = numerator * numerator;
        if value > max {
            max = value;
            index = offset + i;
        }
    }
    Some((max, index))
}

/// Each of eight lanes' largest squared numerator over the first
/// `points.len() / 8 * 8` points and its first index (0 while none is
/// above zero). Lane `k` holds the points whose index within a group of
/// eight is `ORDER[k]`.
#[target_feature(enable = "avx2")]
unsafe fn farthest_scan(
    points: &[PointI],
    dx: f32,
    dy: f32,
    line_term: f32,
) -> ([f32; 8], [u32; 8]) {
    // `shuffle_ps(a, b, 0x88)` of points 0-3 and 4-7 takes x (or, at 0xdd,
    // y) of points 0, 1, 4, 5 | 2, 3, 6, 7.
    const ORDER: [u32; 8] = [0, 1, 4, 5, 2, 3, 6, 7];
    let mut lane_max = [0.0f32; 8];
    let mut lane_index = [0u32; 8];
    unsafe {
        let (dx, dy, term) = (
            _mm256_set1_ps(dx),
            _mm256_set1_ps(dy),
            _mm256_set1_ps(line_term),
        );
        let sign = _mm256_set1_ps(-0.0);
        let mut max = _mm256_setzero_ps();
        let mut best = _mm256_setzero_si256();
        let mut at = _mm256_loadu_si256(ORDER.as_ptr().cast());
        let step = _mm256_set1_epi32(8);
        let base = points.as_ptr().cast::<i32>();
        for group in 0..points.len() / 8 {
            let low = _mm256_castsi256_ps(_mm256_loadu_si256(base.add(group * 16).cast()));
            let high = _mm256_castsi256_ps(_mm256_loadu_si256(base.add(group * 16 + 8).cast()));
            let x = _mm256_cvtepi32_ps(_mm256_castps_si256(_mm256_shuffle_ps::<0x88>(low, high)));
            let y = _mm256_cvtepi32_ps(_mm256_castps_si256(_mm256_shuffle_ps::<0xdd>(low, high)));
            let numerator = _mm256_andnot_ps(
                sign,
                _mm256_add_ps(
                    _mm256_sub_ps(_mm256_mul_ps(dy, x), _mm256_mul_ps(dx, y)),
                    term,
                ),
            );
            let value = _mm256_mul_ps(numerator, numerator);
            let above = _mm256_cmp_ps::<_CMP_GT_OQ>(value, max);
            max = _mm256_blendv_ps(max, value, above);
            best = _mm256_blendv_epi8(best, at, _mm256_castps_si256(above));
            at = _mm256_add_epi32(at, step);
        }
        _mm256_storeu_ps(lane_max.as_mut_ptr(), max);
        _mm256_storeu_si256(lane_index.as_mut_ptr().cast(), best);
    }
    (lane_max, lane_index)
}

/// The sum of the edge lengths of an open polyline, added in order from
/// `0.0`: the scalar fold's sum, bit for bit; `None` without AVX2.
pub(super) fn open_path_length(points: &[PointI]) -> Option<f32> {
    if !avx2() {
        return None;
    }
    // SAFETY: AVX2 is present (checked above); the kernel reads only points
    // inside `points`.
    unsafe { path_scan(points) }
}

/// `None` when a difference leaves `i32` (the scalar loop then takes it
/// in `i64`).
#[target_feature(enable = "avx2")]
unsafe fn path_scan(points: &[PointI]) -> Option<f32> {
    let edges = points.len().saturating_sub(1);
    let groups = edges / 8;
    let mut sum = 0.0f32;
    let mut roots = [0.0f32; 8];
    unsafe {
        let base = points.as_ptr().cast::<i32>();
        let mut overflow = _mm256_setzero_si256();
        for group in 0..groups {
            // Points 8g..8g+8 against 8g+1..8g+9: edges 8g..8g+8, as
            // interleaved (dx, dy) pairs.
            let at = base.add(group * 16);
            let (a_low, b_low) = (
                _mm256_loadu_si256(at.cast()),
                _mm256_loadu_si256(at.add(2).cast()),
            );
            let (a_high, b_high) = (
                _mm256_loadu_si256(at.add(8).cast()),
                _mm256_loadu_si256(at.add(10).cast()),
            );
            let d_low = _mm256_sub_epi32(a_low, b_low);
            let d_high = _mm256_sub_epi32(a_high, b_high);
            // A difference wrapped where the operands' signs differ and the
            // result's sign is not the minuend's.
            overflow = _mm256_or_si256(
                overflow,
                _mm256_or_si256(
                    _mm256_and_si256(
                        _mm256_xor_si256(a_low, b_low),
                        _mm256_xor_si256(a_low, d_low),
                    ),
                    _mm256_and_si256(
                        _mm256_xor_si256(a_high, b_high),
                        _mm256_xor_si256(a_high, d_high),
                    ),
                ),
            );
            let f_low = _mm256_cvtepi32_ps(d_low);
            let f_high = _mm256_cvtepi32_ps(d_high);
            // dx * dx + dy * dy per edge: `hadd` adds each pair's two
            // squares (one IEEE add, either order gives the same sum), as
            // edges 0, 1, 4, 5 | 2, 3, 6, 7.
            let squares =
                _mm256_hadd_ps(_mm256_mul_ps(f_low, f_low), _mm256_mul_ps(f_high, f_high));
            _mm256_storeu_ps(roots.as_mut_ptr(), _mm256_sqrt_ps(squares));
            sum += roots[0];
            sum += roots[1];
            sum += roots[4];
            sum += roots[5];
            sum += roots[2];
            sum += roots[3];
            sum += roots[6];
            sum += roots[7];
        }
        if _mm256_movemask_ps(_mm256_castsi256_ps(overflow)) != 0 {
            return None;
        }
    }
    for pair in points[groups * 8..].windows(2) {
        sum += super::distance(pair[0], pair[1]);
    }
    Some(sum)
}

#[cfg(test)]
mod tests {
    use super::super::{farthest_from_line, open_path_length};
    use crate::PointI;
    use alloc::vec::Vec;

    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }

        fn coord(&mut self, span: u64) -> i32 {
            (self.next() % span) as i32 - (span / 2) as i32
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

    fn lengths() -> impl Iterator<Item = usize> {
        (0..=72).chain([95, 100, 127, 129, 257, 1000, 1001])
    }

    /// The farthest-point scan with the AVX2 lanes (every length to 72, so
    /// each lane group and remainder, then long odd ones) against one
    /// strict-`>` scan, ties included.
    #[test]
    fn x86_farthest_matches_the_scalar_scan() {
        assert!(super::avx2(), "the x86 lane runs on AVX2 hosts");
        crate::accel::conform(
            "eidos.contour.approximate_douglas_peucker",
            daedalus_accel::Backend::X86Avx2,
            || {
                let mut rng = Rng(0x4d59_5dd1_2f0b_7a13);
                for len in lengths().filter(|&len| len > 0) {
                    for round in 0..40 {
                        // Coarse coordinates make ties common.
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
                        let got = farthest_from_line(&points, dx, dy, line_term);
                        assert_eq!(got.0.to_bits(), want.0.to_bits(), "len={len} round={round}");
                        assert_eq!(got.1, want.1, "len={len} round={round}");
                    }
                }
                let zeros = alloc::vec![PointI { x: 0, y: 0 }; 37];
                assert_eq!(farthest_from_line(&zeros, 0.0, 0.0, 0.0), (0.0, 0));
            },
        );
    }

    /// The path length with the AVX2 roots against the edges added in
    /// order.
    #[test]
    fn x86_path_length_matches_the_ordered_scalar_sum() {
        assert!(super::avx2(), "the x86 lane runs on AVX2 hosts");
        crate::accel::conform(
            "eidos.contour.contour_perimeter",
            daedalus_accel::Backend::X86Avx2,
            || {
                let mut rng = Rng(0x0bad_5eed_1234_5679);
                for len in lengths() {
                    for round in 0..30 {
                        let span = if round % 2 == 0 { 40 } else { 60_000 };
                        let points: Vec<PointI> = (0..len)
                            .map(|_| PointI {
                                x: rng.coord(span),
                                y: rng.coord(span),
                            })
                            .collect();
                        let mut want = 0.0f32;
                        for pair in points.windows(2) {
                            let dx = (pair[0].x - pair[1].x) as f32;
                            let dy = (pair[0].y - pair[1].y) as f32;
                            want += (dx * dx + dy * dy).sqrt();
                        }
                        let got = open_path_length(&points);
                        assert_eq!(got.to_bits(), want.to_bits(), "len={len} round={round}");
                    }
                }
            },
        );
    }
}
