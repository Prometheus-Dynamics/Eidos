#![allow(unsafe_code)]
//! x86_64 AVX2 forms of the guided template's loops (`guided.rs`): the
//! warped template rows, the alignment window's bilinear rows with their
//! column sums, and each step's `gx e`, `gy e` lane sums. Every lane takes
//! the scalar code's `f32` operations in their order (separate multiplies
//! and adds), so the results are the scalar ones bit for bit. A window row
//! is eight samples, one register; a template row of ten takes two
//! overlapping steps. Each kernel returns false without AVX2, where the
//! caller runs the scalar code.

use core::arch::x86_64::*;

use super::{REF_SIDE, SIDE, TSIDE};

#[inline]
pub(super) fn available() -> bool {
    eidos_core::x86_feature_detected!("avx2")
}

/// One template row (see `sample_rows_scalar`): the samples at
/// `(x + a dx + b, y + c dx + d)` for the row's `dx`, eight at a step (the
/// second step overlaps the first); false where one leaves the grid.
#[allow(clippy::too_many_arguments)]
pub(super) fn template_row(
    px: &[u8; REF_SIDE * REF_SIDE],
    dx: &[f32; TSIDE],
    (x, a, b): (f32, f32, f32),
    (y, c, d): (f32, f32, f32),
    out: &mut [f32; TSIDE],
) -> bool {
    // SAFETY: AVX2 is present (the caller checked `available`).
    unsafe { template_row_avx2(px, dx, (x, a, b), (y, c, d), out) }
}

#[target_feature(enable = "avx2")]
fn template_row_avx2(
    px: &[u8; REF_SIDE * REF_SIDE],
    dx: &[f32; TSIDE],
    (x, a, b): (f32, f32, f32),
    (y, c, d): (f32, f32, f32),
    out: &mut [f32; TSIDE],
) -> bool {
    let (xs, as_, bs) = (_mm256_set1_ps(x), _mm256_set1_ps(a), _mm256_set1_ps(b));
    let (ys, cs, ds) = (_mm256_set1_ps(y), _mm256_set1_ps(c), _mm256_set1_ps(d));
    let (zero, one, last) = (
        _mm256_setzero_ps(),
        _mm256_set1_ps(1.0),
        _mm256_set1_ps((REF_SIDE - 1) as f32),
    );
    let byte = _mm256_set1_epi32(0xff);
    for start in [0, TSIDE - 8] {
        // SAFETY: `start + 8 <= TSIDE`.
        let dxv = unsafe { _mm256_loadu_ps(dx.as_ptr().add(start)) };
        let sx = _mm256_add_ps(_mm256_add_ps(xs, _mm256_mul_ps(as_, dxv)), bs);
        let sy = _mm256_add_ps(_mm256_add_ps(ys, _mm256_mul_ps(cs, dxv)), ds);
        // `RefLevel::at`'s test; NaN fails every (ordered) comparison.
        let inside = _mm256_and_ps(
            _mm256_and_ps(
                _mm256_cmp_ps::<_CMP_GE_OQ>(sx, zero),
                _mm256_cmp_ps::<_CMP_GE_OQ>(sy, zero),
            ),
            _mm256_and_ps(
                _mm256_cmp_ps::<_CMP_LT_OQ>(sx, last),
                _mm256_cmp_ps::<_CMP_LT_OQ>(sy, last),
            ),
        );
        if _mm256_movemask_ps(inside) != 0xff {
            return false;
        }
        // In the grid: the truncating conversions are `as usize`.
        let (x0, y0) = (_mm256_cvttps_epi32(sx), _mm256_cvttps_epi32(sy));
        let fx = _mm256_sub_ps(sx, _mm256_cvtepi32_ps(x0));
        let fy = _mm256_sub_ps(sy, _mm256_cvtepi32_ps(y0));
        let mut at = [0u32; 8];
        let index = _mm256_add_epi32(
            x0,
            _mm256_mullo_epi32(y0, _mm256_set1_epi32(REF_SIDE as i32)),
        );
        // SAFETY: an eight-element array.
        unsafe { _mm256_storeu_si256(at.as_mut_ptr().cast(), index) };
        // Each lane's taps: the pair above in the low 16 bits, below in the
        // high 16. Every lane passed the grid test, so `x0, y0 <= REF_SIDE
        // - 2`: bytes `i..=i + REF_SIDE + 1` are in `px`.
        let taps: [u32; 8] = core::array::from_fn(|l| {
            let i = at[l] as usize;
            u32::from(px[i])
                | u32::from(px[i + 1]) << 8
                | u32::from(px[i + REF_SIDE]) << 16
                | u32::from(px[i + REF_SIDE + 1]) << 24
        });
        // SAFETY: an eight-element array.
        let taps = unsafe { _mm256_loadu_si256(taps.as_ptr().cast()) };
        let pa = _mm256_cvtepi32_ps(_mm256_and_si256(taps, byte));
        let pb = _mm256_cvtepi32_ps(_mm256_and_si256(_mm256_srli_epi32::<8>(taps), byte));
        let pc = _mm256_cvtepi32_ps(_mm256_and_si256(_mm256_srli_epi32::<16>(taps), byte));
        let pd = _mm256_cvtepi32_ps(_mm256_srli_epi32::<24>(taps));
        let top = _mm256_add_ps(pa, _mm256_mul_ps(_mm256_sub_ps(pb, pa), fx));
        let bottom = _mm256_add_ps(pc, _mm256_mul_ps(_mm256_sub_ps(pd, pc), fx));
        let v = _mm256_add_ps(
            _mm256_mul_ps(top, _mm256_sub_ps(one, fy)),
            _mm256_mul_ps(bottom, fy),
        );
        // SAFETY: `start + 8 <= TSIDE`.
        unsafe { _mm256_storeu_ps(out.as_mut_ptr().add(start), v) };
    }
    true
}

/// Eight bytes from `p` as one `f32` register.
///
/// # Safety
/// `p` points at 8 readable bytes.
#[inline]
#[target_feature(enable = "avx2")]
unsafe fn eight(p: *const u8) -> __m256 {
    // SAFETY: the caller's 8 bytes.
    let bytes = unsafe { _mm_loadl_epi64(p.cast()) };
    _mm256_cvtepi32_ps(_mm256_cvtepu8_epi32(bytes))
}

/// The window's bilinear rows and column sums (see `window_rows_scalar`),
/// a row of eight samples a register.
pub(super) fn window_rows(
    data: &[u8],
    top: usize,
    stride: usize,
    w: [f32; 4],
    out: &mut [f32; SIDE * SIDE],
    sums: &mut [f32; SIDE],
) {
    // SAFETY: AVX2 is present (the caller checked `available`).
    unsafe { window_rows_avx2(data, top, stride, w, out, sums) }
}

#[target_feature(enable = "avx2")]
fn window_rows_avx2(
    data: &[u8],
    top: usize,
    stride: usize,
    w: [f32; 4],
    out: &mut [f32; SIDE * SIDE],
    sums: &mut [f32; SIDE],
) {
    let (w00, w01, w10, w11) = (
        _mm256_set1_ps(w[0]),
        _mm256_set1_ps(w[1]),
        _mm256_set1_ps(w[2]),
        _mm256_set1_ps(w[3]),
    );
    // SAFETY: an eight-element array.
    let mut sum = unsafe { _mm256_loadu_ps(sums.as_ptr()) };
    for j in 0..SIDE {
        let r0 = &data[top + j * stride..][..SIDE + 1];
        let r1 = &data[top + (j + 1) * stride..][..SIDE + 1];
        // SAFETY: each row slice holds `SIDE + 1` bytes: 8 from 0 and 1.
        let (a, b, c, d) = unsafe {
            (
                eight(r0.as_ptr()),
                eight(r0.as_ptr().add(1)),
                eight(r1.as_ptr()),
                eight(r1.as_ptr().add(1)),
            )
        };
        let v = _mm256_add_ps(
            _mm256_add_ps(
                _mm256_add_ps(_mm256_mul_ps(w00, a), _mm256_mul_ps(w01, b)),
                _mm256_mul_ps(w10, c),
            ),
            _mm256_mul_ps(w11, d),
        );
        // SAFETY: row `j`: eight of the 64 samples.
        unsafe { _mm256_storeu_ps(out.as_mut_ptr().add(j * SIDE), v) };
        sum = _mm256_add_ps(sum, v);
    }
    // SAFETY: an eight-element array.
    unsafe { _mm256_storeu_ps(sums.as_mut_ptr(), sum) };
}

/// An alignment step's lane sums (see `step_sums_scalar`): `bx += gx e`,
/// `by += gy e` with `e = w - value`, a window row a register.
pub(super) fn step_sums(
    w: &[f32; SIDE * SIDE],
    value: &[f32; SIDE * SIDE],
    gx: &[f32; SIDE * SIDE],
    gy: &[f32; SIDE * SIDE],
    bx: &mut [f32; SIDE],
    by: &mut [f32; SIDE],
) {
    // SAFETY: AVX2 is present (the caller checked `available`).
    unsafe { step_sums_avx2(w, value, gx, gy, bx, by) }
}

#[target_feature(enable = "avx2")]
fn step_sums_avx2(
    w: &[f32; SIDE * SIDE],
    value: &[f32; SIDE * SIDE],
    gx: &[f32; SIDE * SIDE],
    gy: &[f32; SIDE * SIDE],
    bx: &mut [f32; SIDE],
    by: &mut [f32; SIDE],
) {
    // SAFETY: every load and store is eight values inside a 64- or 8-value
    // array.
    unsafe {
        let mut x = _mm256_loadu_ps(bx.as_ptr());
        let mut y = _mm256_loadu_ps(by.as_ptr());
        for k in (0..SIDE * SIDE).step_by(SIDE) {
            let e = _mm256_sub_ps(
                _mm256_loadu_ps(w.as_ptr().add(k)),
                _mm256_loadu_ps(value.as_ptr().add(k)),
            );
            x = _mm256_add_ps(x, _mm256_mul_ps(_mm256_loadu_ps(gx.as_ptr().add(k)), e));
            y = _mm256_add_ps(y, _mm256_mul_ps(_mm256_loadu_ps(gy.as_ptr().add(k)), e));
        }
        _mm256_storeu_ps(bx.as_mut_ptr(), x);
        _mm256_storeu_ps(by.as_mut_ptr(), y);
    }
}

#[cfg(test)]
mod tests {
    use super::super::{
        RefLevel, sample_rows, sample_rows_scalar, sample_rows_x86, step_sums_scalar,
        window_rows_scalar,
    };
    use super::*;

    /// A small deterministic generator for the test inputs.
    struct Lcg(u64);

    impl Lcg {
        fn next(&mut self) -> u32 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 33) as u32
        }

        fn range(&mut self, lo: f32, hi: f32) -> f32 {
            lo + (hi - lo) * (self.next() % 1_000_000) as f32 / 1_000_000.0
        }

        fn pixel(&mut self) -> u8 {
            match self.next() % 8 {
                0 => 0,
                1 => 255,
                _ => (self.next() % 256) as u8,
            }
        }
    }

    fn bits<const N: usize>(v: &[f32; N]) -> [u32; N] {
        v.map(f32::to_bits)
    }

    #[test]
    fn x86_template_samples_match_scalar_exactly() {
        assert!(available(), "the x86 lane runs on AVX2 hosts");
        crate::accel::conform_x86(&["eidos.mapping.guided_template_build"], || {
            let mut rng = Lcg(3);
            let mut inside = 0;
            for case in 0..2000 {
                let mut px = [0u8; REF_SIDE * REF_SIDE];
                px.iter_mut().for_each(|p| *p = rng.pixel());
                let level = RefLevel {
                    px,
                    x: rng.range(8.0, 11.0),
                    y: rng.range(8.0, 11.0),
                };
                // Warps near a similarity, and some far enough to leave the grid.
                let spread = if case % 4 == 0 { 2.5 } else { 0.4 };
                let inverse = [
                    1.0 + rng.range(-spread, spread),
                    rng.range(-spread, spread),
                    rng.range(-spread, spread),
                    1.0 + rng.range(-spread, spread),
                ];
                let (mut want, mut got) = ([1.0f32; TSIDE * TSIDE], [2.0f32; TSIDE * TSIDE]);
                let w = sample_rows_scalar(&level, inverse, &mut want);
                let g = sample_rows_x86(&level, inverse, &mut got);
                assert_eq!(sample_rows(&level, inverse, &mut [0.0; TSIDE * TSIDE]), w);
                assert_eq!(g, w, "case {case}");
                if w.is_some() {
                    inside += 1;
                    assert_eq!(bits(&got), bits(&want), "case {case}");
                }
            }
            assert!(inside > 1000, "{inside} templates inside the grid");
        });
    }

    #[test]
    fn x86_window_and_step_sums_match_scalar_exactly() {
        assert!(available(), "the x86 lane runs on AVX2 hosts");
        crate::accel::conform_x86(&["eidos.mapping.guided_template_align"], || {
            let mut rng = Lcg(4);
            for case in 0..2000 {
                let stride = SIDE + 1 + (rng.next() % 9) as usize;
                let rows = SIDE + 1 + (rng.next() % 3) as usize;
                let data: Vec<u8> = (0..rows * stride).map(|_| rng.pixel()).collect();
                let top = (rng.next() as usize) % (stride - SIDE);
                let (fx, fy) = (rng.range(0.0, 1.0), rng.range(0.0, 1.0));
                let w = [
                    (1.0 - fx) * (1.0 - fy),
                    fx * (1.0 - fy),
                    (1.0 - fx) * fy,
                    fx * fy,
                ];
                let (mut want, mut got) = ([0.0f32; SIDE * SIDE], [0.0f32; SIDE * SIDE]);
                let (mut want_sums, mut got_sums) = ([0.0f32; SIDE], [0.0f32; SIDE]);
                window_rows_scalar(&data, top, stride, w, &mut want, &mut want_sums);
                window_rows(&data, top, stride, w, &mut got, &mut got_sums);
                assert_eq!(bits(&got), bits(&want), "window case {case}");
                assert_eq!(bits(&got_sums), bits(&want_sums), "sums case {case}");

                let noise = |rng: &mut Lcg| -> [f32; SIDE * SIDE] {
                    core::array::from_fn(|_| rng.range(-300.0, 300.0))
                };
                let (value, gx, gy) = (noise(&mut rng), noise(&mut rng), noise(&mut rng));
                let start: [f32; SIDE] = core::array::from_fn(|_| rng.range(-1.0, 1.0));
                let (mut want_x, mut want_y, mut got_x, mut got_y) = (start, start, start, start);
                step_sums_scalar(&want, &value, &gx, &gy, &mut want_x, &mut want_y);
                step_sums(&want, &value, &gx, &gy, &mut got_x, &mut got_y);
                assert_eq!(bits(&got_x), bits(&want_x), "bx case {case}");
                assert_eq!(bits(&got_y), bits(&want_y), "by case {case}");
            }
        });
    }
}
