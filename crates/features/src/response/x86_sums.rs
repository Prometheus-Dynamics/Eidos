#![allow(unsafe_code)]
//! The response's box-sum differences and its reach rows on x86_64 AVX2,
//! in the scalar order of operations (x86 keeps subnormals with the
//! default MXCSR, so every `f32` lane is the scalar value).
//!
//! - `widen_differences`: the entering product less the leaving one, both
//!   widened to `f64` (exact conversions, one IEEE subtraction), four a
//!   step; the dependent sum chains stay in the scalar loop.
//! - `reach_row`: one row of the bounded reach scan: the three column sums
//!   `(above + centre) + below`, their row 3-sums and the corner test,
//!   eight columns a step; a mark per pixel. `Err` without AVX2, where the
//!   scalar loop runs.

use core::arch::x86_64::*;

#[inline]
fn avx2() -> bool {
    eidos_core::x86_feature_detected!("avx2")
}

/// `out[i] = (f64(ext[i]) + f64(ext[i + 1])) + f64(ext[i + 2])` for every
/// `i < out.len()`; returns how many values it wrote (0 without AVX2 or with
/// short inputs).
pub(super) fn row_sums_bs3(ext: &[f32], out: &mut [f64]) -> usize {
    let n = out.len();
    if n == 0 || ext.len() < n + 2 || !avx2() {
        return 0;
    }
    // SAFETY: AVX2 is present (checked above); `ext` holds `n + 2` values.
    unsafe { row_sums_bs3_avx2(ext, out) }
}

#[target_feature(enable = "avx2")]
unsafe fn row_sums_bs3_avx2(ext: &[f32], out: &mut [f64]) -> usize {
    let n = out.len();
    let k = n / 4 * 4;
    let ep = ext.as_ptr();
    let dp = out.as_mut_ptr();
    let mut i = 0;
    while i < k {
        // SAFETY: `i + 4 <= k <= n`, so `i + 6 <= n + 2 <= ext.len()`.
        unsafe {
            let a = _mm256_cvtps_pd(_mm_loadu_ps(ep.add(i)));
            let b = _mm256_cvtps_pd(_mm_loadu_ps(ep.add(i + 1)));
            let c = _mm256_cvtps_pd(_mm_loadu_ps(ep.add(i + 2)));
            _mm256_storeu_pd(dp.add(i), _mm256_add_pd(_mm256_add_pd(a, b), c));
        }
        i += 4;
    }
    for i in k..n {
        out[i] = (f64::from(ext[i]) + f64::from(ext[i + 1])) + f64::from(ext[i + 2]);
    }
    n
}

/// `out[i] = f64(entering[i]) - f64(leaving[i])` for every `i < out.len()`;
/// returns how many values it wrote (0 without AVX2 or with short inputs).
pub(super) fn widen_differences(leaving: &[f32], entering: &[f32], out: &mut [f64]) -> usize {
    let n = out.len();
    if n == 0 || leaving.len() < n || entering.len() < n || !avx2() {
        return 0;
    }
    // SAFETY: AVX2 is present (checked above); the inputs hold `n` values.
    unsafe { widen(leaving, entering, out) }
}

#[target_feature(enable = "avx2")]
unsafe fn widen(leaving: &[f32], entering: &[f32], out: &mut [f64]) -> usize {
    let n = out.len() / 4 * 4;
    for i in (0..n).step_by(4) {
        // SAFETY: `i + 4 <= n`, inside every slice.
        unsafe {
            let l = _mm256_cvtps_pd(_mm_loadu_ps(leaving.as_ptr().add(i)));
            let r = _mm256_cvtps_pd(_mm_loadu_ps(entering.as_ptr().add(i)));
            _mm256_storeu_pd(out.as_mut_ptr().add(i), _mm256_sub_pd(r, l));
        }
    }
    for i in n..out.len() {
        out[i] = f64::from(entering[i]) - f64::from(leaving[i]);
    }
    out.len()
}

/// One row of the reach scan (see `reach_marks` in the response module):
/// the column sums of the products in `cov` (rows `y - 1 ..= y + 1`,
/// columns `x0 - 1 ..= x0 + n`) into `column`, then the bound of each of
/// the `n` pixels from `x0` into `marks[..n]` (1 passes, 0 fails).
#[allow(clippy::too_many_arguments, dead_code)]
pub(super) fn reach_row(
    cov: [&[f32]; 3],
    width: usize,
    x0: usize,
    y: usize,
    n: usize,
    level: f32,
    trace: f32,
    column: [&mut [f32]; 3],
    marks: &mut [f32],
) -> Result<(), ()> {
    let rows = core::array::from_fn(|c| {
        let at = |r: usize| &cov[c][r * width + x0 - 1..][..n + 2];
        [at(y - 1), at(y), at(y + 1)]
    });
    reach_row_slices(rows, n, level, trace, column, marks)
}

/// [`reach_row`] over three already-sliced rows `[above, centre, below]` per
/// channel, each holding `n + 2` elements starting at column `x0 - 1`.
#[allow(clippy::too_many_arguments)]
pub(super) fn reach_row_slices(
    rows: [[&[f32]; 3]; 3],
    n: usize,
    level: f32,
    trace: f32,
    mut column: [&mut [f32]; 3],
    marks: &mut [f32],
) -> Result<(), ()> {
    if n == 0 || marks.len() < n || !avx2() {
        return Err(());
    }
    for (c, out) in column.iter_mut().enumerate() {
        let out = &mut out[..n + 2];
        let [a, m, b] = rows[c];
        // SAFETY: AVX2 is present (checked above); the rows hold `n + 2`
        // values, as `out`.
        unsafe { column_sums(&a[..n + 2], &m[..n + 2], &b[..n + 2], out) };
    }
    let [xx, xy, yy] = column.map(|c| &c[..n + 2]);
    // SAFETY: AVX2 is present; every column row holds `n + 2` values.
    unsafe { pass_marks(xx, xy, yy, level, trace, &mut marks[..n]) };
    Ok(())
}

#[target_feature(enable = "avx2")]
unsafe fn column_sums(a: &[f32], m: &[f32], b: &[f32], out: &mut [f32]) {
    let k = out.len() / 8 * 8;
    for i in (0..k).step_by(8) {
        // SAFETY: `i + 8 <= k`, inside every slice.
        unsafe {
            let sum = _mm256_add_ps(
                _mm256_add_ps(
                    _mm256_loadu_ps(a.as_ptr().add(i)),
                    _mm256_loadu_ps(m.as_ptr().add(i)),
                ),
                _mm256_loadu_ps(b.as_ptr().add(i)),
            );
            _mm256_storeu_ps(out.as_mut_ptr().add(i), sum);
        }
    }
    for i in k..out.len() {
        out[i] = (a[i] + m[i]) + b[i];
    }
}

/// The 3-sum of `v` at `i`: `(v[i] + v[i + 1]) + v[i + 2]`, eight lanes.
///
/// # Safety
/// `v` holds `i + 10` values.
#[inline]
#[target_feature(enable = "avx2")]
unsafe fn three(v: &[f32], i: usize) -> __m256 {
    // SAFETY: the caller's `i + 10 <= v.len()`.
    unsafe {
        let p = v.as_ptr().add(i);
        _mm256_add_ps(
            _mm256_add_ps(_mm256_loadu_ps(p), _mm256_loadu_ps(p.add(1))),
            _mm256_loadu_ps(p.add(2)),
        )
    }
}

#[target_feature(enable = "avx2")]
unsafe fn pass_marks(xx: &[f32], xy: &[f32], yy: &[f32], level: f32, trace: f32, out: &mut [f32]) {
    let n = out.len();
    let k = n / 8 * 8;
    let (level_v, trace_v, grow, zero, one) = (
        _mm256_set1_ps(level),
        _mm256_set1_ps(trace),
        _mm256_set1_ps(1.0 + trace),
        _mm256_setzero_ps(),
        _mm256_set1_ps(1.0),
    );
    for i in (0..k).step_by(8) {
        // SAFETY: `i + 8 <= k <= n`, so `i + 10 <= n + 2`.
        let (a, b, c) = unsafe { (three(xx, i), three(xy, i), three(yy, i)) };
        let t = _mm256_sub_ps(level_v, _mm256_mul_ps(_mm256_add_ps(a, c), trace_v));
        let (p, q) = (_mm256_sub_ps(a, t), _mm256_sub_ps(c, t));
        let pass = _mm256_and_ps(
            _mm256_and_ps(
                _mm256_cmp_ps::<_CMP_GT_OQ>(p, zero),
                _mm256_cmp_ps::<_CMP_GT_OQ>(q, zero),
            ),
            _mm256_cmp_ps::<_CMP_GE_OQ>(
                _mm256_mul_ps(_mm256_mul_ps(p, q), grow),
                _mm256_mul_ps(b, b),
            ),
        );
        // SAFETY: `i + 8 <= n`, inside `out`.
        unsafe { _mm256_storeu_ps(out.as_mut_ptr().add(i), _mm256_and_ps(pass, one)) };
    }
    for i in k..n {
        let a = (xx[i] + xx[i + 1]) + xx[i + 2];
        let b = (xy[i] + xy[i + 1]) + xy[i + 2];
        let c = (yy[i] + yy[i + 1]) + yy[i + 2];
        let t = level - (a + c) * trace;
        let (p, q) = (a - t, c - t);
        out[i] = f32::from(u8::from(
            (p > 0.0) & (q > 0.0) & (p * q * (1.0 + trace) >= b * b),
        ));
    }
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

        /// Products-like values: mostly small, some subnormal, some large.
        fn value(&mut self) -> f32 {
            let r = self.next();
            match r % 8 {
                0 => f32::from_bits((r >> 8) as u32 & 0x007f_ffff),
                1 => 0.0,
                _ => ((r >> 16) % 2_000_000) as f32 / 1000.0 - 200.0,
            }
        }
    }

    /// The differences against the scalar widening, every length to 72.
    #[test]
    fn x86_differences_match_scalar_bit_for_bit() {
        assert!(avx2(), "the x86 lane runs on AVX2 hosts");
        crate::accel::conform(
            "eidos.features.response_box_sums",
            daedalus_accel::Backend::X86Avx2,
            || {
                let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
                for n in (1..=72).chain([95, 257, 641]) {
                    for _ in 0..20 {
                        let leaving: Vec<f32> = (0..n).map(|_| rng.value()).collect();
                        let entering: Vec<f32> = (0..n).map(|_| rng.value()).collect();
                        let mut got = vec![0.0f64; n];
                        assert_eq!(widen_differences(&leaving, &entering, &mut got), n);
                        for i in 0..n {
                            let want = f64::from(entering[i]) - f64::from(leaving[i]);
                            assert_eq!(got[i].to_bits(), want.to_bits(), "n {n} i {i}");
                        }
                    }
                }
            },
        );
    }

    /// Reach rows against the scalar row (column sums and corner test),
    /// every row width to 72 and odd ones, levels around the responses so
    /// columns pass and fail, subnormal products included.
    #[test]
    fn x86_reach_rows_match_scalar_with_subnormals() {
        assert!(avx2(), "the x86 lane runs on AVX2 hosts");
        crate::accel::conform(
            "eidos.features.response_reach_scan",
            daedalus_accel::Backend::X86Avx2,
            || {
                let mut rng = Rng(0x2545_f491_4f6c_dd1d);
                let trace = 1.0 / 65536.0;
                for n in (1..=72).chain([95, 129, 300]) {
                    for round in 0..12 {
                        let width = n + 2 + (rng.next() % 5) as usize;
                        let x0 = 1 + (rng.next() % (width - n - 1) as u64) as usize;
                        let cov: [Vec<f32>; 3] =
                            core::array::from_fn(|_| (0..3 * width).map(|_| rng.value()).collect());
                        let level = match round % 3 {
                            0 => -1.0e9,
                            1 => 1.0e-40,
                            _ => rng.value(),
                        };
                        let mut column: [Vec<f32>; 3] = core::array::from_fn(|_| vec![0.0; width]);
                        let rows = [&cov[0][..], &cov[1][..], &cov[2][..]];
                        let [c0, c1, c2] = &mut column;
                        let mut marks = vec![f32::NAN; n];
                        let got = reach_row(
                            rows,
                            width,
                            x0,
                            1,
                            n,
                            level,
                            trace,
                            [c0, c1, c2],
                            &mut marks,
                        );
                        // The scalar row.
                        let mut want_column: [Vec<f32>; 3] =
                            core::array::from_fn(|_| vec![0.0; n + 2]);
                        for c in 0..3 {
                            let at = |r: usize| &cov[c][r * width + x0 - 1..][..n + 2];
                            let (a, m, b) = (at(0), at(1), at(2));
                            for i in 0..n + 2 {
                                want_column[c][i] = (a[i] + m[i]) + b[i];
                            }
                        }
                        let v = &want_column;
                        let want: Vec<f32> = (0..n)
                            .map(|i| {
                                let a = (v[0][i] + v[0][i + 1]) + v[0][i + 2];
                                let b = (v[1][i] + v[1][i + 1]) + v[1][i + 2];
                                let c = (v[2][i] + v[2][i + 1]) + v[2][i + 2];
                                let t = level - (a + c) * trace;
                                let (p, q) = (a - t, c - t);
                                let pass = (p > 0.0) & (q > 0.0) & (p * q * (1.0 + trace) >= b * b);
                                f32::from(u8::from(pass))
                            })
                            .collect();
                        assert_eq!(got, Ok(()), "n {n} round {round}");
                        let bits = |s: &[f32]| s.iter().map(|f| f.to_bits()).collect::<Vec<_>>();
                        assert_eq!(bits(&marks), bits(&want), "n {n} round {round}");
                        for c in 0..3 {
                            let bits =
                                |s: &[f32]| s.iter().map(|f| f.to_bits()).collect::<Vec<_>>();
                            assert_eq!(
                                bits(&column[c][..n + 2]),
                                bits(&want_column[c]),
                                "n {n} column {c}"
                            );
                        }
                    }
                }
            },
        );
    }
}
