#![allow(unsafe_code)]
//! x86_64 AVX2 forms of the guided template's loops (`guided.rs`): the
//! warped template rows, template gradient/Hessian build, the alignment
//! window's bilinear rows with their column sums, fused alignment step, and
//! ZNCC correlation. Every lane takes the scalar code's `f32` operations in
//! their order (separate multiplies and adds), so the results are the scalar
//! ones bit for bit.

use core::arch::x86_64::*;

use super::{LO, REF_SIDE, SIDE, TSIDE};

#[inline]
pub(super) fn available() -> bool {
    eidos_core::x86_feature_detected!("avx2")
}

/// Sums the 8 `f32` lanes in `0..8` order, matching `[f32; 8].iter().sum()`.
#[inline]
#[target_feature(enable = "avx2")]
fn sum8(v: __m256) -> f32 {
    let mut a = [0.0f32; SIDE];
    // SAFETY: an eight-element array.
    unsafe { _mm256_storeu_ps(a.as_mut_ptr(), v) };
    a.iter().sum()
}

/// All `TSIDE` warped template rows (see `sample_rows_scalar`): eight lanes
/// in AVX2 (`0..8`) plus two scalar tail lanes (`8..10`), avoiding overlap
/// gathers; false where any sample leaves the grid.
pub(super) fn sample_rows(
    px: &[u8; REF_SIDE * REF_SIDE],
    x: f32,
    y: f32,
    inverse: [f32; 4],
    out: &mut [f32; TSIDE * TSIDE],
) -> bool {
    // SAFETY: AVX2 is present (the caller checked `available`).
    unsafe { sample_rows_avx2(px, x, y, inverse, out) }
}

#[target_feature(enable = "avx2")]
fn sample_rows_avx2(
    px: &[u8; REF_SIDE * REF_SIDE],
    x: f32,
    y: f32,
    inverse: [f32; 4],
    out: &mut [f32; TSIDE * TSIDE],
) -> bool {
    let dx8: [f32; 8] = core::array::from_fn(|i| i as f32 + LO - 1.0);
    // SAFETY: an eight-element array.
    let dxv = unsafe { _mm256_loadu_ps(dx8.as_ptr()) };
    let (xs, as_) = (_mm256_set1_ps(x), _mm256_set1_ps(inverse[0]));
    let (ys, cs) = (_mm256_set1_ps(y), _mm256_set1_ps(inverse[2]));
    let base_sx = _mm256_add_ps(xs, _mm256_mul_ps(as_, dxv));
    let base_sy = _mm256_add_ps(ys, _mm256_mul_ps(cs, dxv));
    let (zero, one, last) = (
        _mm256_setzero_ps(),
        _mm256_set1_ps(1.0),
        _mm256_set1_ps((REF_SIDE - 1) as f32),
    );
    let byte = _mm256_set1_epi32(0xff);
    let side_i32 = _mm256_set1_epi32(REF_SIDE as i32);
    let lim = (REF_SIDE - 1) as f32;
    let base_ptr = px.as_ptr();
    let dx_tail = [8.0f32 + LO - 1.0, 9.0f32 + LO - 1.0];
    let tail_sx0 = x + inverse[0] * dx_tail[0];
    let tail_sx1 = x + inverse[0] * dx_tail[1];
    let tail_sy0 = y + inverse[2] * dx_tail[0];
    let tail_sy1 = y + inverse[2] * dx_tail[1];

    for j in 0..TSIDE {
        let dy = j as f32 + LO - 1.0;
        let b = inverse[1] * dy;
        let d = inverse[3] * dy;
        let sx = _mm256_add_ps(base_sx, _mm256_set1_ps(b));
        let sy = _mm256_add_ps(base_sy, _mm256_set1_ps(d));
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
        let (x0, y0) = (_mm256_cvttps_epi32(sx), _mm256_cvttps_epi32(sy));
        let fx = _mm256_sub_ps(sx, _mm256_cvtepi32_ps(x0));
        let fy = _mm256_sub_ps(sy, _mm256_cvtepi32_ps(y0));
        let mut at = [0u32; 8];
        let index = _mm256_add_epi32(x0, _mm256_mullo_epi32(y0, side_i32));
        // SAFETY: an eight-element array.
        unsafe { _mm256_storeu_si256(at.as_mut_ptr().cast(), index) };
        let taps: [u32; 8] = core::array::from_fn(|l| {
            let i = at[l] as usize;
            // SAFETY: every lane passed the grid test, so `x0, y0 <= REF_SIDE - 2`:
            // bytes `i..=i + REF_SIDE + 1` lie inside `px`.
            unsafe {
                let above = base_ptr.add(i).cast::<u16>().read_unaligned();
                let below = base_ptr.add(i + REF_SIDE).cast::<u16>().read_unaligned();
                u32::from(u16::from_le(above)) | (u32::from(u16::from_le(below)) << 16)
            }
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
        let row_off = j * TSIDE;
        // SAFETY: `row_off + 8 <= TSIDE * TSIDE`.
        unsafe { _mm256_storeu_ps(out.as_mut_ptr().add(row_off), v) };

        for (col, (tsx, tsy)) in [
            (8usize, (tail_sx0 + b, tail_sy0 + d)),
            (9, (tail_sx1 + b, tail_sy1 + d)),
        ] {
            if !(tsx >= 0.0 && tsy >= 0.0 && tsx < lim && tsy < lim) {
                return false;
            }
            let (tx0, ty0) = (tsx as usize, tsy as usize);
            let (tfx, tfy) = (tsx - tx0 as f32, tsy - ty0 as f32);
            let i = ty0 * REF_SIDE + tx0;
            // SAFETY: `tx0, ty0 <= REF_SIDE - 2` checked above.
            let (a, b_px, c, d_px) = unsafe {
                (
                    f32::from(*base_ptr.add(i)),
                    f32::from(*base_ptr.add(i + 1)),
                    f32::from(*base_ptr.add(i + REF_SIDE)),
                    f32::from(*base_ptr.add(i + REF_SIDE + 1)),
                )
            };
            out[row_off + col] =
                (a + (b_px - a) * tfx) * (1.0 - tfy) + (c + (d_px - c) * tfx) * tfy;
        }
    }
    true
}

/// Template gradients, zero-mean values, Hessian sums, and norm (see
/// `from_samples_scalar`), one row of eight samples per register.
pub(super) fn from_samples(
    t: &[f32; TSIDE * TSIDE],
    value: &mut [f32; SIDE * SIDE],
    gx: &mut [f32; SIDE * SIDE],
    gy: &mut [f32; SIDE * SIDE],
) -> (f32, f32, f32, f32) {
    // SAFETY: AVX2 is present (the caller checked `available`).
    unsafe { from_samples_avx2(t, value, gx, gy) }
}

#[target_feature(enable = "avx2")]
fn from_samples_avx2(
    t: &[f32; TSIDE * TSIDE],
    value: &mut [f32; SIDE * SIDE],
    gx: &mut [f32; SIDE * SIDE],
    gy: &mut [f32; SIDE * SIDE],
) -> (f32, f32, f32, f32) {
    let half = _mm256_set1_ps(0.5);
    let mut sum = _mm256_setzero_ps();
    let mut hxx = _mm256_setzero_ps();
    let mut hxy = _mm256_setzero_ps();
    let mut hyy = _mm256_setzero_ps();
    let mut rows = [_mm256_setzero_ps(); SIDE];
    let tp = t.as_ptr();
    let gxp = gx.as_mut_ptr();
    let gyp = gy.as_mut_ptr();
    // SAFETY: for `j in 0..8`, `k = (j + 1) * 10 + 1` satisfies `k - 10 >= 1`
    // and `k + 10 + 8 <= 100 = TSIDE * TSIDE`; `j * 8 + 8 <= 64 = SIDE * SIDE`.
    unsafe {
        for (j, row_slot) in rows.iter_mut().enumerate() {
            let k = (j + 1) * TSIDE + 1;
            let o = j * SIDE;
            let center = _mm256_loadu_ps(tp.add(k));
            let left = _mm256_loadu_ps(tp.add(k - 1));
            let right = _mm256_loadu_ps(tp.add(k + 1));
            let above = _mm256_loadu_ps(tp.add(k - TSIDE));
            let below = _mm256_loadu_ps(tp.add(k + TSIDE));
            let x = _mm256_mul_ps(half, _mm256_sub_ps(right, left));
            let y = _mm256_mul_ps(half, _mm256_sub_ps(below, above));
            *row_slot = center;
            sum = _mm256_add_ps(sum, center);
            _mm256_storeu_ps(gxp.add(o), x);
            _mm256_storeu_ps(gyp.add(o), y);
            hxx = _mm256_add_ps(hxx, _mm256_mul_ps(x, x));
            hxy = _mm256_add_ps(hxy, _mm256_mul_ps(x, y));
            hyy = _mm256_add_ps(hyy, _mm256_mul_ps(y, y));
        }
        let mean = sum8(sum) / (SIDE * SIDE) as f32;
        let vmean = _mm256_set1_ps(mean);
        let mut norm = _mm256_setzero_ps();
        let vp = value.as_mut_ptr();
        for (j, &row) in rows.iter().enumerate() {
            let v = _mm256_sub_ps(row, vmean);
            _mm256_storeu_ps(vp.add(j * SIDE), v);
            norm = _mm256_add_ps(norm, _mm256_mul_ps(v, v));
        }
        (sum8(hxx), sum8(hxy), sum8(hyy), sum8(norm))
    }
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

/// Loads all 8 bilinear window rows into registers (reusing each bottom row as
/// the next top row: 18 `eight()` calls instead of 32) and returns `(rows, sum)`.
///
/// # Safety
/// `top + SIDE * stride + SIDE < data.len()`.
#[inline]
#[target_feature(enable = "avx2")]
unsafe fn load_window_rows_avx2(
    data: &[u8],
    top: usize,
    stride: usize,
    w: [f32; 4],
) -> ([__m256; SIDE], __m256) {
    let (w00, w01, w10, w11) = (
        _mm256_set1_ps(w[0]),
        _mm256_set1_ps(w[1]),
        _mm256_set1_ps(w[2]),
        _mm256_set1_ps(w[3]),
    );
    let mut sum = _mm256_setzero_ps();
    let mut rows = [_mm256_setzero_ps(); SIDE];
    // SAFETY: caller verified `top + SIDE * stride + SIDE < data.len()`.
    unsafe {
        let mut p = data.as_ptr().add(top);
        let mut a = eight(p);
        let mut b = eight(p.add(1));
        for row_slot in &mut rows {
            p = p.add(stride);
            let c = eight(p);
            let d = eight(p.add(1));
            let v = _mm256_add_ps(
                _mm256_add_ps(
                    _mm256_add_ps(_mm256_mul_ps(w00, a), _mm256_mul_ps(w01, b)),
                    _mm256_mul_ps(w10, c),
                ),
                _mm256_mul_ps(w11, d),
            );
            *row_slot = v;
            sum = _mm256_add_ps(sum, v);
            a = c;
            b = d;
        }
    }
    (rows, sum)
}

/// The window's bilinear rows and column sums (see `window_rows_scalar`),
/// a row of eight samples a register.
#[cfg_attr(not(test), allow(dead_code))]
pub(super) fn window_rows(
    data: &[u8],
    top: usize,
    stride: usize,
    w: [f32; 4],
    out: &mut [f32; SIDE * SIDE],
    sums: &mut [f32; SIDE],
) {
    assert!(top + SIDE * stride + SIDE < data.len());
    // SAFETY: AVX2 is present (the caller checked `available`).
    unsafe { window_rows_avx2(data, top, stride, w, out, sums) }
}

#[cfg_attr(not(test), allow(dead_code))]
#[target_feature(enable = "avx2")]
fn window_rows_avx2(
    data: &[u8],
    top: usize,
    stride: usize,
    w: [f32; 4],
    out: &mut [f32; SIDE * SIDE],
    sums: &mut [f32; SIDE],
) {
    // SAFETY: bounds asserted in caller; `out` holds 64 floats, `sums` 8.
    unsafe {
        let (rows, sum_add) = load_window_rows_avx2(data, top, stride, w);
        let sum = _mm256_add_ps(_mm256_loadu_ps(sums.as_ptr()), sum_add);
        for (j, &v) in rows.iter().enumerate() {
            _mm256_storeu_ps(out.as_mut_ptr().add(j * SIDE), v);
        }
        _mm256_storeu_ps(sums.as_mut_ptr(), sum);
    }
}

/// An alignment step's lane sums (see `step_sums_scalar`): `bx += gx e`,
/// `by += gy e` with `e = w - value`, a window row a register.
#[cfg_attr(not(test), allow(dead_code))]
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

#[cfg_attr(not(test), allow(dead_code))]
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

/// Fused window sample, zero-mean subtraction, and alignment step sums
/// `(bx, by)`, keeping all 8 window rows in YMM registers.
pub(super) fn align_step(
    data: &[u8],
    top: usize,
    stride: usize,
    w: [f32; 4],
    value: &[f32; SIDE * SIDE],
    gx: &[f32; SIDE * SIDE],
    gy: &[f32; SIDE * SIDE],
) -> (f32, f32) {
    assert!(top + SIDE * stride + SIDE < data.len());
    // SAFETY: AVX2 is present (the caller checked `available`).
    unsafe { align_step_avx2(data, top, stride, w, value, gx, gy) }
}

#[target_feature(enable = "avx2")]
fn align_step_avx2(
    data: &[u8],
    top: usize,
    stride: usize,
    w: [f32; 4],
    value: &[f32; SIDE * SIDE],
    gx: &[f32; SIDE * SIDE],
    gy: &[f32; SIDE * SIDE],
) -> (f32, f32) {
    // SAFETY: bounds asserted above; `value`, `gx`, `gy` hold 64 floats.
    unsafe {
        let (rows, sum) = load_window_rows_avx2(data, top, stride, w);
        let vmean = _mm256_set1_ps(sum8(sum) / (SIDE * SIDE) as f32);
        let mut bx = _mm256_setzero_ps();
        let mut by = _mm256_setzero_ps();
        for (j, &row) in rows.iter().enumerate() {
            let k = j * SIDE;
            let e = _mm256_sub_ps(
                _mm256_sub_ps(row, vmean),
                _mm256_loadu_ps(value.as_ptr().add(k)),
            );
            bx = _mm256_add_ps(bx, _mm256_mul_ps(_mm256_loadu_ps(gx.as_ptr().add(k)), e));
            by = _mm256_add_ps(by, _mm256_mul_ps(_mm256_loadu_ps(gy.as_ptr().add(k)), e));
        }
        (sum8(bx), sum8(by))
    }
}

/// Fused zero-mean window sample and correlation sums `(num, nw)` in YMM
/// registers (bit-identical to `window_zncc_scalar`).
pub(super) fn window_zncc(
    data: &[u8],
    top: usize,
    stride: usize,
    w: [f32; 4],
    value: &[f32; SIDE * SIDE],
) -> (f32, f32) {
    assert!(top + SIDE * stride + SIDE < data.len());
    // SAFETY: AVX2 is present (the caller checked `available`).
    unsafe { window_zncc_avx2(data, top, stride, w, value) }
}

#[target_feature(enable = "avx2")]
fn window_zncc_avx2(
    data: &[u8],
    top: usize,
    stride: usize,
    w: [f32; 4],
    value: &[f32; SIDE * SIDE],
) -> (f32, f32) {
    // SAFETY: bounds asserted above; `value` holds 64 floats.
    unsafe {
        let (rows, sum) = load_window_rows_avx2(data, top, stride, w);
        let vmean = _mm256_set1_ps(sum8(sum) / (SIDE * SIDE) as f32);
        let mut num = _mm256_setzero_ps();
        let mut nw = _mm256_setzero_ps();
        for (j, &row) in rows.iter().enumerate() {
            let k = j * SIDE;
            let v = _mm256_sub_ps(row, vmean);
            num = _mm256_add_ps(
                num,
                _mm256_mul_ps(v, _mm256_loadu_ps(value.as_ptr().add(k))),
            );
            nw = _mm256_add_ps(nw, _mm256_mul_ps(v, v));
        }
        (sum8(num), sum8(nw))
    }
}

#[cfg(test)]
mod tests {
    use super::super::{
        RefLevel, from_samples_scalar, sample_rows, sample_rows_scalar, sample_rows_x86,
        step_sums_scalar, window_rows_scalar, window_zncc_scalar,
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

                    let (mut wv, mut wgx, mut wgy) = (
                        [0.0f32; SIDE * SIDE],
                        [0.0f32; SIDE * SIDE],
                        [0.0f32; SIDE * SIDE],
                    );
                    let (mut gv, mut ggx, mut ggy) = (
                        [0.0f32; SIDE * SIDE],
                        [0.0f32; SIDE * SIDE],
                        [0.0f32; SIDE * SIDE],
                    );
                    let ws = from_samples_scalar(&want, &mut wv, &mut wgx, &mut wgy);
                    let gs = from_samples(&got, &mut gv, &mut ggx, &mut ggy);
                    assert_eq!(bits(&gv), bits(&wv), "from_samples value case {case}");
                    assert_eq!(bits(&ggx), bits(&wgx), "from_samples gx case {case}");
                    assert_eq!(bits(&ggy), bits(&wgy), "from_samples gy case {case}");
                    assert_eq!(
                        [
                            gs.0.to_bits(),
                            gs.1.to_bits(),
                            gs.2.to_bits(),
                            gs.3.to_bits()
                        ],
                        [
                            ws.0.to_bits(),
                            ws.1.to_bits(),
                            ws.2.to_bits(),
                            ws.3.to_bits()
                        ],
                        "from_samples sums case {case}"
                    );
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

                let mean = want_sums.iter().sum::<f32>() / (SIDE * SIDE) as f32;
                let mut zero_mean = want;
                for v in &mut zero_mean {
                    *v -= mean;
                }
                let (mut sx, mut sy) = ([0.0f32; SIDE], [0.0f32; SIDE]);
                step_sums_scalar(&zero_mean, &value, &gx, &gy, &mut sx, &mut sy);
                let (gbx, gby) = align_step(&data, top, stride, w, &value, &gx, &gy);
                assert_eq!(
                    gbx.to_bits(),
                    sx.iter().sum::<f32>().to_bits(),
                    "align_step bx case {case}"
                );
                assert_eq!(
                    gby.to_bits(),
                    sy.iter().sum::<f32>().to_bits(),
                    "align_step by case {case}"
                );

                let (wnum, wnw) = window_zncc_scalar(&data, top, stride, w, &value);
                let (gnum, gnw) = window_zncc(&data, top, stride, w, &value);
                assert_eq!(gnum.to_bits(), wnum.to_bits(), "zncc num case {case}");
                assert_eq!(gnw.to_bits(), wnw.to_bits(), "zncc nw case {case}");
            }
        });
    }
}
