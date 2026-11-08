#![allow(unsafe_code)]

//! Decode grid rows and corner-refiner profile samples on x86_64 AVX2.
//!
//! A decode grid runs eight cells a vector: the cell centres as the scalar
//! code's fused `lerp` (`vfmadd`, so the grid needs FMA as well as AVX2)
//! and round-half-away (truncation plus the exact remainder's half-step,
//! since x86 rounds ties to even); each cell's three window rows as one
//! 4-byte gather each (the fourth byte masked off), summed by `pmaddubsw`
//! and `pmaddwd`; the rounded mean as a multiply and shift, exact for every
//! 3x3 sum. Cells placed by the view's perspective run the same way from
//! their given centres.
//!
//! A profile walks its 16.16 positions in integers as the scalar walk does
//! and reads each sample's two 2-byte tap pairs; the fractions (exact
//! conversions) and the interpolation (the scalar `f32` operations in their
//! order, separate multiplies and adds) run eight samples a vector, so every
//! sample is the scalar sample bit for bit.

use core::arch::x86_64::*;

/// `(sum + 4) / 9` for a 3x3 byte sum (at most 2295) as `((sum + 4) *
/// MEAN_SCALE) >> 16`.
const MEAN_SCALE: i32 = 7282;

/// Whether the grid and cell kernels run here (AVX2 and FMA).
#[inline]
fn grid_lanes() -> bool {
    eidos_core::x86_feature_detected!("avx2") && eidos_core::x86_feature_detected!("fma")
}

/// Whether the profile kernel runs here (AVX2).
#[inline]
pub(super) fn profile_lanes() -> bool {
    eidos_core::x86_feature_detected!("avx2")
}

/// The window bounds the lanes test before reading: the last index a
/// window's top-left byte may have and the last row.
struct Bounds {
    stride: __m256i,
    last_row: __m256i,
    limit: __m256i,
}

/// The read limit of a plane: every 4-byte row load of a window whose
/// top-left index is at most the limit stays inside `data`. `None` when no
/// window fits or the indices would not fit the 32-bit lanes.
fn read_limit(data: &[u8], stride: usize) -> Option<usize> {
    let limit = data.len().checked_sub(2 * stride + 4)?;
    (data.len() <= i32::MAX as usize && stride != 0).then_some(limit)
}

/// `a > b` for unsigned 32-bit lanes.
#[inline]
#[target_feature(enable = "avx2")]
fn above(a: __m256i, b: __m256i) -> __m256i {
    let flip = _mm256_set1_epi32(i32::MIN);
    _mm256_cmpgt_epi32(_mm256_xor_si256(a, flip), _mm256_xor_si256(b, flip))
}

/// `v.round() as i32` (half away from zero) for lanes in the `i32` range;
/// lanes outside it (and NaN) give `i32::MIN`, which the bounds test
/// rejects.
#[inline]
#[target_feature(enable = "avx2")]
fn round_away(v: __m256) -> __m256i {
    let whole = _mm256_round_ps::<{ _MM_FROUND_TO_ZERO | _MM_FROUND_NO_EXC }>(v);
    // `v - whole` is exact; a remainder of at least one half steps away
    // from zero.
    let sign = _mm256_set1_ps(-0.0);
    let half = _mm256_cmp_ps::<_CMP_GE_OQ>(
        _mm256_andnot_ps(sign, _mm256_sub_ps(v, whole)),
        _mm256_set1_ps(0.5),
    );
    let unit = _mm256_or_ps(_mm256_and_ps(v, sign), _mm256_set1_ps(1.0));
    _mm256_cvttps_epi32(_mm256_add_ps(whole, _mm256_and_ps(half, unit)))
}

/// One window row of eight cells: the three bytes at each lane's index,
/// as two pair sums per lane (the fourth byte masked off).
///
/// # Safety
/// Four bytes at every lane's index are inside the plane at `base`.
#[inline]
#[target_feature(enable = "avx2")]
unsafe fn window_row(base: *const i32, at: __m256i) -> __m256i {
    // SAFETY (caller): every lane's 4-byte read is inside the plane.
    let words = unsafe { _mm256_i32gather_epi32::<1>(base, at) };
    _mm256_maddubs_epi16(
        _mm256_and_si256(words, _mm256_set1_epi32(0x00ff_ffff)),
        _mm256_set1_epi8(1),
    )
}

/// `a.mul_add(1 - t, b t)` of the eight positions at `at` of two rows.
#[inline]
#[target_feature(enable = "avx2,fma")]
fn lerp(a: &[f32; 16], b: &[f32; 16], at: usize, t: __m256, one_minus: __m256) -> __m256 {
    assert!(at <= 8);
    // SAFETY: eight lanes at `at <= 8` of a 16-lane array.
    let (a, b) = unsafe {
        (
            _mm256_loadu_ps(a.as_ptr().add(at)),
            _mm256_loadu_ps(b.as_ptr().add(at)),
        )
    };
    _mm256_fmadd_ps(a, one_minus, _mm256_mul_ps(b, t))
}

/// Eight rounded 3x3 means at the rounded centres `(xs, ys)` into `out`
/// (its first `out.len()` lanes, at most eight). False, with nothing
/// written, when a window would leave the plane.
#[inline]
#[target_feature(enable = "avx2,fma")]
unsafe fn means(data: &[u8], bounds: &Bounds, xs: __m256, ys: __m256, out: &mut [u8]) -> bool {
    let one = _mm256_set1_epi32(1);
    let column = _mm256_sub_epi32(round_away(xs), one);
    let row = _mm256_sub_epi32(round_away(ys), one);
    let top = _mm256_add_epi32(column, _mm256_mullo_epi32(row, bounds.stride));
    // Unsigned compares: a negative column or row is huge.
    let inside = above(bounds.stride, column);
    let outside = _mm256_or_si256(
        _mm256_andnot_si256(inside, _mm256_set1_epi32(-1)),
        _mm256_or_si256(above(row, bounds.last_row), above(top, bounds.limit)),
    );
    if _mm256_movemask_epi8(outside) != 0 {
        return false;
    }
    let base = data.as_ptr().cast::<i32>();
    let twice = _mm256_add_epi32(bounds.stride, bounds.stride);
    // SAFETY (caller): each lane's top-left index is at most the limit, so
    // its three 4-byte rows are inside `data`.
    let pairs = unsafe {
        _mm256_add_epi16(
            _mm256_add_epi16(
                window_row(base, top),
                window_row(base, _mm256_add_epi32(top, bounds.stride)),
            ),
            window_row(base, _mm256_add_epi32(top, twice)),
        )
    };
    let sums = _mm256_add_epi32(
        _mm256_madd_epi16(pairs, _mm256_set1_epi16(1)),
        _mm256_set1_epi32(4),
    );
    let mean = _mm256_srli_epi32::<16>(_mm256_mullo_epi32(sums, _mm256_set1_epi32(MEAN_SCALE)));
    let mut lanes = [0u32; 8];
    // SAFETY: a plain store of eight lanes into an eight-lane array.
    unsafe { _mm256_storeu_si256(lanes.as_mut_ptr().cast(), mean) };
    for (cell, lane) in out.iter_mut().zip(lanes) {
        *cell = lane as u8;
    }
    true
}

/// A whole decode grid: cell `(gx, gy)` of the `n x n` grid (`n` the
/// position rows' length, at most 9) is the rounded 3x3 mean at the rounded
/// point `lerp(lerp-row a, lerp-row b, (gy + 0.5) / n)` (x and y), into
/// `out[gy n + gx]`. False, with nothing promised in `out`, when the lanes
/// do not run here or a window (or its 4-byte row loads) would leave
/// `data`.
pub(super) fn mean3x3_grid(
    data: &[u8],
    stride: usize,
    (ax, bx): (&[f32], &[f32]),
    (ay, by): (&[f32], &[f32]),
    out: &mut [u8],
) -> bool {
    let n = ax.len();
    assert!(n <= 9 && bx.len() == n && ay.len() == n && by.len() == n && out.len() == n * n);
    if n == 0 {
        return true;
    }
    if !grid_lanes() {
        return false;
    }
    let Some(limit) = read_limit(data, stride) else {
        return false;
    };
    // Lanes past `n` repeat cell 0, so every lane is a real window.
    let pad = |v: &[f32]| {
        let mut lanes = [v[0]; 16];
        lanes[..n].copy_from_slice(v);
        lanes
    };
    let lanes = [pad(ax), pad(bx), pad(ay), pad(by)];
    // SAFETY: AVX2 and FMA are present (checked above); the position loads
    // are inside the 16-lane arrays, and a chunk's window rows are read only
    // after its indices passed the bounds test (column below `stride`, row
    // at most `limit / stride`, index at most `limit`), so every 4-byte row
    // load is inside `data`; the stores stay inside `out` (`n` cells a row).
    unsafe { grid(data, stride, limit, &lanes, n, out) }
}

#[target_feature(enable = "avx2,fma")]
unsafe fn grid(
    data: &[u8],
    stride: usize,
    limit: usize,
    [ax, bx, ay, by]: &[[f32; 16]; 4],
    n: usize,
    out: &mut [u8],
) -> bool {
    let bounds = Bounds {
        stride: _mm256_set1_epi32(stride as i32),
        last_row: _mm256_set1_epi32((limit / stride) as i32),
        limit: _mm256_set1_epi32(limit as i32),
    };
    for gy in 0..n {
        let t = (gy as f32 + 0.5) / n as f32;
        let (t, one_minus) = (_mm256_set1_ps(t), _mm256_set1_ps(1.0 - t));
        for at in (0..n).step_by(8) {
            // a.mul_add(1 - t, b t): one rounding of a (1 - t) + (b t).
            let (x, y) = (
                lerp(ax, bx, at, t, one_minus),
                lerp(ay, by, at, t, one_minus),
            );
            let cells = (n - at).min(8);
            let row = &mut out[gy * n + at..gy * n + at + cells];
            // SAFETY: as in `mean3x3_grid`.
            if !unsafe { means(data, &bounds, x, y, row) } {
                return false;
            }
        }
    }
    true
}

/// Decode grid cells at given centres: `out[i]` is the rounded 3x3 mean at
/// the rounded point `(xs[i], ys[i])` (at most 81 cells). False, with
/// nothing promised in `out`, when the lanes do not run here or a window
/// (or its 4-byte row loads) would leave `data`.
pub(super) fn mean3x3_cells(
    data: &[u8],
    stride: usize,
    xs: &[f32],
    ys: &[f32],
    out: &mut [u8],
) -> bool {
    let n = out.len();
    assert!(n <= 81 && xs.len() == n && ys.len() == n);
    if n == 0 {
        return true;
    }
    if !grid_lanes() {
        return false;
    }
    let Some(limit) = read_limit(data, stride) else {
        return false;
    };
    // Lanes past `n` repeat cell 0, so every lane is a real window.
    let pad = |v: &[f32]| {
        let mut lanes = [v[0]; 88];
        lanes[..n].copy_from_slice(v);
        lanes
    };
    let (xs, ys) = (pad(xs), pad(ys));
    // SAFETY: AVX2 and FMA are present (checked above); the position loads
    // are inside the 88-lane arrays, and a chunk's window rows are read only
    // after its indices passed the bounds test, so every 4-byte row load is
    // inside `data`; the stores stay inside `out`.
    unsafe { cells(data, stride, limit, (&xs, &ys), out) }
}

#[target_feature(enable = "avx2,fma")]
unsafe fn cells(
    data: &[u8],
    stride: usize,
    limit: usize,
    (xs, ys): (&[f32; 88], &[f32; 88]),
    out: &mut [u8],
) -> bool {
    let bounds = Bounds {
        stride: _mm256_set1_epi32(stride as i32),
        last_row: _mm256_set1_epi32((limit / stride) as i32),
        limit: _mm256_set1_epi32(limit as i32),
    };
    let n = out.len();
    for at in (0..n).step_by(8) {
        // SAFETY: `at + 8 <= 88`.
        let (x, y) = unsafe {
            (
                _mm256_loadu_ps(xs.as_ptr().add(at)),
                _mm256_loadu_ps(ys.as_ptr().add(at)),
            )
        };
        let count = (n - at).min(8);
        // SAFETY: as in `mean3x3_cells`.
        if !unsafe { means(data, &bounds, x, y, &mut out[at..at + count]) } {
            return false;
        }
    }
    true
}

/// `out[j]` is the bilinear sample at the 16.16 position `(x + j dx, y + j
/// dy)` of `data` (row stride `stride`), as the scalar walk. False, with
/// nothing written, without AVX2.
///
/// # Panics
/// When a sample's 2x2 taps would leave `data`.
pub(super) fn bilinear_steps(
    data: &[u8],
    stride: usize,
    (x, y): (i64, i64),
    (dx, dy): (i64, i64),
    out: &mut [f32],
) -> bool {
    if !profile_lanes() {
        return false;
    }
    let groups = out.len() / 8;
    // SAFETY: AVX2 is present (checked above); every tap read is
    // bounds-checked first (a panic, as the scalar slicing).
    let (mut x, mut y) = unsafe { steps(data, stride, (x, y), (dx, dy), &mut out[..groups * 8]) };
    for value in &mut out[groups * 8..] {
        let index = (y >> 16) as usize * stride + (x >> 16) as usize;
        let tap = |at: usize| f32::from(data[at]);
        let (p00, p10) = (tap(index), tap(index + 1));
        let (p01, p11) = (tap(index + stride), tap(index + stride + 1));
        let fx = (x & 0xffff) as f32 * (1.0 / 65536.0);
        let fy = (y & 0xffff) as f32 * (1.0 / 65536.0);
        let top = (p10 - p00) * fx + p00;
        let bottom = (p11 - p01) * fx + p01;
        *value = (bottom - top) * fy + top;
        x += dx;
        y += dy;
    }
    true
}

/// A sample's four taps as one word: the top pair in the low half, the
/// bottom pair in the high half. Panics when they would leave `data`.
#[inline(always)]
pub(super) fn tap_word(data: &[u8], stride: usize, x: i64, y: i64) -> u32 {
    let top = (y >> 16) as usize * stride + (x >> 16) as usize;
    let bottom = top + stride;
    assert!(bottom + 1 < data.len(), "bilinear taps inside the plane");
    let pair = |at: usize| u32::from(u16::from_le_bytes([data[at], data[at + 1]]));
    pair(top) | pair(bottom) << 16
}

/// Eight bilinear samples from their tap words and 16.16 positions'
/// fractions (low 16 bits of `frac_x` / `frac_y`), in the scalar order of
/// operations.
#[inline]
#[target_feature(enable = "avx2")]
pub(super) fn interpolate(taps: __m256i, frac_x: __m256i, frac_y: __m256i) -> __m256 {
    let low8 = _mm256_set1_epi32(0xff);
    let low16 = _mm256_set1_epi32(0xffff);
    let inv_one = _mm256_set1_ps(1.0 / 65536.0);
    let p00 = _mm256_cvtepi32_ps(_mm256_and_si256(taps, low8));
    let p10 = _mm256_cvtepi32_ps(_mm256_and_si256(_mm256_srli_epi32::<8>(taps), low8));
    let p01 = _mm256_cvtepi32_ps(_mm256_and_si256(_mm256_srli_epi32::<16>(taps), low8));
    let p11 = _mm256_cvtepi32_ps(_mm256_srli_epi32::<24>(taps));
    let fx = _mm256_mul_ps(_mm256_cvtepi32_ps(_mm256_and_si256(frac_x, low16)), inv_one);
    let fy = _mm256_mul_ps(_mm256_cvtepi32_ps(_mm256_and_si256(frac_y, low16)), inv_one);
    let top = _mm256_add_ps(_mm256_mul_ps(_mm256_sub_ps(p10, p00), fx), p00);
    let bottom = _mm256_add_ps(_mm256_mul_ps(_mm256_sub_ps(p11, p01), fx), p01);
    _mm256_add_ps(_mm256_mul_ps(_mm256_sub_ps(bottom, top), fy), top)
}

/// The groups of eight samples of [`bilinear_steps`]; returns the position
/// after them.
#[target_feature(enable = "avx2")]
unsafe fn steps(
    data: &[u8],
    stride: usize,
    (mut x, mut y): (i64, i64),
    (dx, dy): (i64, i64),
    out: &mut [f32],
) -> (i64, i64) {
    const LANE: [i32; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
    // SAFETY: an eight-lane load of an eight-lane array.
    let lane = unsafe { _mm256_loadu_si256(LANE.as_ptr().cast()) };
    // The fractions are the positions' low 16 bits, which wrapping 32-bit
    // lane arithmetic gives exactly.
    let mut frac_x = _mm256_add_epi32(
        _mm256_set1_epi32(x as i32),
        _mm256_mullo_epi32(lane, _mm256_set1_epi32(dx as i32)),
    );
    let mut frac_y = _mm256_add_epi32(
        _mm256_set1_epi32(y as i32),
        _mm256_mullo_epi32(lane, _mm256_set1_epi32(dy as i32)),
    );
    let step_x = _mm256_set1_epi32((dx as i32).wrapping_mul(8));
    let step_y = _mm256_set1_epi32((dy as i32).wrapping_mul(8));
    let mut words = [0u32; 8];
    for chunk in out.chunks_exact_mut(8) {
        for word in &mut words {
            *word = tap_word(data, stride, x, y);
            x += dx;
            y += dy;
        }
        // SAFETY: an eight-lane load of an eight-lane array.
        let taps = unsafe { _mm256_loadu_si256(words.as_ptr().cast()) };
        let sample = interpolate(taps, frac_x, frac_y);
        frac_x = _mm256_add_epi32(frac_x, step_x);
        frac_y = _mm256_add_epi32(frac_y, step_y);
        // SAFETY: `chunk` holds eight floats.
        unsafe { _mm256_storeu_ps(chunk.as_mut_ptr(), sample) };
    }
    (x, y)
}

#[cfg(test)]
mod tests {
    use super::super::StridedLuma;
    use super::*;

    #[test]
    fn mean_scale_divides_every_window_sum_by_nine() {
        for sum in 0..=9 * 255i32 {
            assert_eq!(((sum + 4) * MEAN_SCALE) >> 16, (sum + 4) / 9, "sum {sum}");
        }
    }

    /// The rounding lanes against `f32::round` on ties, near-ties and
    /// large values, both signs, plus NaN and values past the `i32` range.
    #[test]
    fn x86_round_away_matches_the_scalar_round() {
        assert!(grid_lanes(), "the x86 lane runs on AVX2 and FMA hosts");
        let mut values = std::vec::Vec::new();
        for k in -2000..2000 {
            let v = k as f32 * 0.25;
            values.extend([
                v,
                f32::from_bits(v.to_bits().wrapping_add(1)),
                f32::from_bits(v.to_bits().wrapping_sub(1)),
            ]);
        }
        values.extend([
            8_388_607.5,
            -8_388_607.5,
            16_777_215.0,
            1.0e9,
            -1.0e9,
            0.0,
            -0.0,
            3.0e9,
            -3.0e9,
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
        ]);
        for chunk in values.chunks(8) {
            let mut lanes = [0.0f32; 8];
            lanes[..chunk.len()].copy_from_slice(chunk);
            let mut got = [0i32; 8];
            // SAFETY: AVX2 is present (asserted); plain eight-lane loads and stores.
            unsafe {
                let v = _mm256_loadu_ps(lanes.as_ptr());
                _mm256_storeu_si256(got.as_mut_ptr().cast(), round_away(v));
            }
            for (k, &v) in chunk.iter().enumerate() {
                // NaN and lanes past the `i32` range give `i32::MIN`, which
                // the bounds test rejects (the scalar route then runs).
                let want = if v.is_nan() || v.round().abs() >= 2_147_483_648.0 {
                    i32::MIN
                } else {
                    v.round() as i32
                };
                assert_eq!(got[k], want, "value {v}");
            }
        }
    }

    /// Decode grids against the scalar cells, as the NEON and RVV tests:
    /// random planes and strides, 1 to 9 cells a side, positions on half
    /// pixels (ties) or anywhere inside.
    #[test]
    fn x86_grids_match_scalar_exactly() {
        assert!(grid_lanes(), "the x86 lane runs on AVX2 and FMA hosts");
        crate::accel::conform_x86(&["eidos.aruco.aruco_decode"], || {
            let mut state = 0x0123_4567_89ab_cdefu64;
            let mut next = |bound: u64| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state % bound.max(1)
            };
            let mut checked = 0;
            for case in 0..3000 {
                let width = 6 + next(80) as usize;
                let height = 6 + next(60) as usize;
                let stride = width + next(5) as usize;
                let data: Vec<u8> = (0..stride * height).map(|_| next(256) as u8).collect();
                let plane = StridedLuma::new(&data, stride, width, height).expect("plane");
                let n = 1 + next(9) as usize;
                let mut coord = |size: usize| {
                    let span = (size - 3) as f32;
                    if case % 2 == 0 {
                        1.0 + next((span * 2.0) as u64) as f32 * 0.5
                    } else {
                        1.0 + next(1 << 20) as f32 / (1u64 << 20) as f32 * span
                    }
                };
                let ax: Vec<f32> = (0..n).map(|_| coord(width)).collect();
                let bx: Vec<f32> = (0..n).map(|_| coord(width)).collect();
                let ay: Vec<f32> = (0..n).map(|_| coord(height)).collect();
                let by: Vec<f32> = (0..n).map(|_| coord(height)).collect();
                let mut want = vec![0u8; n * n];
                for gy in 0..n {
                    let t = (gy as f32 + 0.5) / n as f32;
                    let lerp = |a: f32, b: f32| a.mul_add(1.0 - t, b * t);
                    for gx in 0..n {
                        let sx = lerp(ax[gx], bx[gx]).round() as i32;
                        let sy = lerp(ay[gx], by[gx]).round() as i32;
                        want[gy * n + gx] = plane.mean3x3_interior(sx, sy);
                    }
                }
                let mut got = vec![0u8; n * n];
                // A window at the very end of a tight plane has no fourth
                // byte to read: the caller's scalar cells take that grid.
                if mean3x3_grid(&data, stride, (&ax, &bx), (&ay, &by), &mut got) {
                    assert_eq!(want, got, "case {case} n {n}");
                    checked += 1;
                }
            }
            assert!(checked > 2800, "only {checked} grids ran in lanes");
            let data = vec![7u8; 10 * 10];
            let mut out = [0u8; 4];
            let (ax, ay) = ([1.0f32, 9.0], [1.0f32, 9.0]);
            assert!(!mean3x3_grid(&data, 10, (&ax, &ax), (&ay, &ay), &mut out));
        });
    }

    /// Decode grid cells at given centres against the scalar cells: random
    /// planes and strides, every count from 1 to 81, centres on half pixels
    /// (ties) or anywhere inside.
    #[test]
    fn x86_cells_match_scalar_exactly() {
        assert!(grid_lanes(), "the x86 lane runs on AVX2 and FMA hosts");
        crate::accel::conform_x86(&["eidos.aruco.aruco_decode"], || {
            let mut state = 0x2545_f491_4f6c_dd1du64;
            let mut next = |bound: u64| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state % bound.max(1)
            };
            let mut checked = 0;
            for case in 0..3000 {
                let width = 6 + next(80) as usize;
                let height = 6 + next(60) as usize;
                let stride = width + next(5) as usize;
                let data: Vec<u8> = (0..stride * height).map(|_| next(256) as u8).collect();
                let plane = StridedLuma::new(&data, stride, width, height).expect("plane");
                let n = 1 + case % 81;
                let mut coord = |size: usize| {
                    let span = (size - 3) as f32;
                    if case % 2 == 0 {
                        1.0 + next((span * 2.0) as u64) as f32 * 0.5
                    } else {
                        1.0 + next(1 << 20) as f32 / (1u64 << 20) as f32 * span
                    }
                };
                let xs: Vec<f32> = (0..n).map(|_| coord(width)).collect();
                let ys: Vec<f32> = (0..n).map(|_| coord(height)).collect();
                let want: Vec<u8> = (0..n)
                    .map(|i| plane.mean3x3_interior(xs[i].round() as i32, ys[i].round() as i32))
                    .collect();
                let mut got = vec![0u8; n];
                if mean3x3_cells(&data, stride, &xs, &ys, &mut got) {
                    assert_eq!(want, got, "case {case} n {n}");
                    checked += 1;
                }
            }
            assert!(checked > 2700, "only {checked} cell sets ran in lanes");
            let data = vec![7u8; 10 * 10];
            let mut out = [0u8; 2];
            let (xs, ys) = ([1.0f32, 9.0], [1.0f32, 9.0]);
            assert!(!mean3x3_cells(&data, 10, &xs, &ys, &mut out));
            let (xs, ys) = ([-0.6f32, 3.0], [3.0f32, 3.0]);
            assert!(!mean3x3_cells(&data, 10, &xs, &ys, &mut out));
        });
    }

    /// Profile samples against the scalar walk, bit for bit (every length
    /// to 72, so every tail of the eight-sample groups).
    #[test]
    fn x86_profile_samples_match_scalar_exactly() {
        assert!(profile_lanes(), "the x86 lane runs on AVX2 hosts");
        crate::accel::conform_x86(&["eidos.aruco.aruco_corner_refine"], || {
            let mut state = 0x9e37_79b9_7f4a_7c15u64;
            let mut next = |bound: u64| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state % bound.max(1)
            };
            for case in 0..3000 {
                let width = 8 + next(60) as usize;
                let height = 8 + next(40) as usize;
                let stride = width + next(9) as usize;
                let data: Vec<u8> = (0..stride * height).map(|_| next(256) as u8).collect();
                let plane = StridedLuma::new(&data, stride, width, height).expect("plane");
                let n = 1 + case % 72;
                let span = |size: usize| ((size - 1) as i64) << 16;
                let (ax, ay) = (
                    next(span(width) as u64) as i64,
                    next(span(height) as u64) as i64,
                );
                let (bx, by) = (
                    next(span(width) as u64) as i64,
                    next(span(height) as u64) as i64,
                );
                let steps = (n as i64 - 1).max(1);
                let (dx, dy) = ((bx - ax) / steps, (by - ay) / steps);
                let mut want = vec![0.0f32; n];
                let mut got = vec![0.0f32; n];
                plane.bilinear_steps_scalar((ax, ay), (dx, dy), &mut want);
                assert!(bilinear_steps(&data, stride, (ax, ay), (dx, dy), &mut got));
                let bits = |v: &[f32]| v.iter().map(|f| f.to_bits()).collect::<Vec<_>>();
                assert_eq!(bits(&want), bits(&got), "case {case} n {n}");
            }
        });
    }
}
