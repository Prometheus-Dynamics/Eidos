#![allow(unsafe_code)]
//! The descriptor tests on AVX2: eight tests at a time, the points rotated
//! and rounded in `f32` lanes with the scalar code's operations (separate
//! multiplies and adds, round half to even) and the pixels gathered.

#[cfg(target_arch = "x86")]
use core::arch::x86::{
    __m128i, __m256i, _mm_add_epi16, _mm_add_epi32, _mm_and_si128, _mm_cvtepu8_epi16,
    _mm_cvtsi128_si32, _mm_loadl_epi64, _mm_madd_epi16, _mm_set_epi16, _mm_setzero_si128,
    _mm_shuffle_epi32, _mm_slli_epi16, _mm_sub_epi16, _mm256_add_epi16, _mm256_add_epi32,
    _mm256_add_ps, _mm256_and_si256, _mm256_castsi256_ps, _mm256_castsi256_si128,
    _mm256_cmpgt_epi8, _mm256_cmpgt_epi32, _mm256_cvtps_epi32, _mm256_extracti128_si256,
    _mm256_i32gather_epi32, _mm256_loadu_ps, _mm256_loadu_si256, _mm256_madd_epi16,
    _mm256_maddubs_epi16, _mm256_max_epi32, _mm256_min_epi32, _mm256_movemask_ps, _mm256_mul_ps,
    _mm256_mullo_epi32, _mm256_set1_epi8, _mm256_set1_epi16, _mm256_set1_epi32, _mm256_set1_ps,
    _mm256_setr_epi8, _mm256_setzero_si256, _mm256_sub_epi16, _mm256_sub_ps,
};
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::{
    __m128i, __m256i, _mm_add_epi16, _mm_add_epi32, _mm_and_si128, _mm_cvtepu8_epi16,
    _mm_cvtsi128_si32, _mm_loadl_epi64, _mm_madd_epi16, _mm_set_epi16, _mm_setzero_si128,
    _mm_shuffle_epi32, _mm_slli_epi16, _mm_sub_epi16, _mm256_add_epi16, _mm256_add_epi32,
    _mm256_add_ps, _mm256_and_si256, _mm256_castsi256_ps, _mm256_castsi256_si128,
    _mm256_cmpgt_epi8, _mm256_cmpgt_epi32, _mm256_cvtps_epi32, _mm256_extracti128_si256,
    _mm256_i32gather_epi32, _mm256_loadu_ps, _mm256_loadu_si256, _mm256_madd_epi16,
    _mm256_maddubs_epi16, _mm256_max_epi32, _mm256_min_epi32, _mm256_movemask_ps, _mm256_mul_ps,
    _mm256_mullo_epi32, _mm256_set1_epi8, _mm256_set1_epi16, _mm256_set1_epi32, _mm256_set1_ps,
    _mm256_setr_epi8, _mm256_setzero_si256, _mm256_sub_epi16, _mm256_sub_ps,
};

use crate::pyramid::PaddedView;

/// Writes the descriptor of the pixel `(cx, cy)` of `image` (point
/// coordinates `sides`, rotation `(a, b)`, every rounded point within
/// `reach` of the pixel in both coordinates) into `words`; false (nothing
/// written) without AVX2 or when the tests could leave the block.
pub(crate) fn describe(
    image: PaddedView<'_>,
    cx: isize,
    cy: isize,
    a: f32,
    b: f32,
    sides: &[alloc::vec::Vec<f32>; 4],
    reach: usize,
    words: &mut [u64],
) -> bool {
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) {
        return false;
    }
    let (data, origin, stride) = image.raw();
    let (r, s) = (reach as isize, stride as isize);
    let centre = origin as isize + cy * s + cx;
    // Every gather reads 4 bytes from a pixel at most `reach` rows and
    // columns from the centre.
    let fits = centre - r * s - r >= 0
        && centre + r * s + r + 4 <= data.len() as isize
        && data.len() <= i32::MAX as usize;
    if !fits || words.len() < 4 || sides.iter().any(|side| side.len() < 256) {
        return false;
    }
    // SAFETY: AVX2 is available (checked above).
    unsafe {
        describe_avx2(
            data,
            centre as i32,
            stride as i32,
            a,
            b,
            sides,
            reach as i32,
            words,
        )
    };
    true
}

#[target_feature(enable = "avx2")]
fn describe_avx2(
    data: &[u8],
    centre: i32,
    stride: i32,
    a: f32,
    b: f32,
    sides: &[alloc::vec::Vec<f32>; 4],
    reach: i32,
    words: &mut [u64],
) {
    let (va, vb) = (_mm256_set1_ps(a), _mm256_set1_ps(b));
    let (row, base) = (_mm256_set1_epi32(stride), _mm256_set1_epi32(centre));
    let (lo, hi) = (_mm256_set1_epi32(-reach), _mm256_set1_epi32(reach));
    let byte = _mm256_set1_epi32(0xff);
    let load = |values: &[f32], t: usize| {
        let lanes = &values[t..t + 8];
        // SAFETY: `lanes` holds 8 floats.
        unsafe { _mm256_loadu_ps(lanes.as_ptr()) }
    };
    // The pixels of eight points: `x = px a - py b`, `y = px b + py a`,
    // rounded (the default MXCSR mode, half to even) and clamped to the
    // reach (which holds already; the clamp keeps the reads in bounds).
    let pixels = |xs: &[f32], ys: &[f32], t: usize| -> __m256i {
        let (px, py) = (load(xs, t), load(ys, t));
        let x = _mm256_sub_ps(_mm256_mul_ps(px, va), _mm256_mul_ps(py, vb));
        let y = _mm256_add_ps(_mm256_mul_ps(px, vb), _mm256_mul_ps(py, va));
        let clamp = |v| _mm256_min_epi32(_mm256_max_epi32(_mm256_cvtps_epi32(v), lo), hi);
        let index = _mm256_add_epi32(
            base,
            _mm256_add_epi32(_mm256_mullo_epi32(clamp(y), row), clamp(x)),
        );
        // SAFETY: `index` is within `reach` rows and columns of the centre,
        // and `describe` checked those 4-byte reads lie in `data`.
        let v = unsafe { _mm256_i32gather_epi32::<1>(data.as_ptr() as *const i32, index) };
        _mm256_and_si256(v, byte)
    };
    for word in words[..4].iter_mut() {
        *word = 0;
    }
    for group in 0..32 {
        let t = group * 8;
        let first = pixels(&sides[0], &sides[1], t);
        let second = pixels(&sides[2], &sides[3], t);
        let less = _mm256_cmpgt_epi32(second, first);
        let bits = _mm256_movemask_ps(_mm256_castsi256_ps(less)) as u64;
        words[group / 8] |= bits << (8 * (group % 8));
    }
}

/// Evaluates the 256 descriptor bit tests from precomputed byte offsets
/// `(first, second)` relative to `(cx, cy)` of `image` (used by unrotated
/// BRIEF so neither rotation math nor `vpgatherdd` runs per keypoint).
pub(crate) fn describe_offsets(
    image: PaddedView<'_>,
    cx: isize,
    cy: isize,
    reach: usize,
    first: &[i32],
    second: &[i32],
    words: &mut [u64],
) -> bool {
    let (data, origin, stride) = image.raw();
    let (r, s) = (reach as isize, stride as isize);
    let centre = origin as isize + cy * s + cx;
    let margin = r * s + r;
    if centre - margin < 0
        || centre + margin >= data.len() as isize
        || first.len() < 256
        || second.len() < 256
        || words.len() < 4
    {
        return false;
    }
    // SAFETY: `centre ± margin` is inside `data` and every offset in `first`
    // and `second` lies within `±margin`.
    unsafe {
        let base = data.as_ptr().offset(centre);
        for w in 0..4 {
            let f = &first[w * 64..(w + 1) * 64];
            let sec = &second[w * 64..(w + 1) * 64];
            let mut bits = 0u64;
            for bit in 0..64 {
                let a = *base.offset(*f.get_unchecked(bit) as isize);
                let b = *base.offset(*sec.get_unchecked(bit) as isize);
                bits |= u64::from(a < b) << bit;
            }
            words[w] = bits;
        }
    }
    true
}

fn avx2() -> bool {
    eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2)
}

/// [`super::harris_sums`] with 8-lane `i16` rows (the eighth lane masked
/// off); `None` without AVX2 or when the block's neighbourhood leaves the
/// padded level.
pub(crate) fn harris_sums(image: PaddedView<'_>, x0: isize, y0: isize) -> Option<(i32, i32, i32)> {
    if !avx2() {
        return None;
    }
    let (data, origin, stride) = image.raw();
    let s = stride as isize;
    // Rows `y0 - 4 ..= y0 + 4`, columns `x0 - 4 .. x0 + 6` (8 lanes plus
    // the right neighbours).
    let first = origin as isize + (y0 - 4) * s + x0 - 4;
    let last = origin as isize + (y0 + 4) * s + x0 + 6;
    if first < 0 || last > data.len() as isize {
        return None;
    }
    // SAFETY: AVX2 is available (checked above).
    Some(unsafe { harris_sums_avx2(data, first as usize, stride) })
}

#[target_feature(enable = "avx2")]
fn harris_sums_avx2(data: &[u8], first: usize, stride: usize) -> (i32, i32, i32) {
    let widen = |at: usize| {
        let bytes = &data[at..at + 8];
        // SAFETY: `bytes` holds 8 bytes.
        _mm_cvtepu8_epi16(unsafe { _mm_loadl_epi64(bytes.as_ptr() as *const __m128i) })
    };
    // Per padded row: `d = p(x + 1) - p(x - 1)` and `s = p(x - 1) + 2 p(x)
    // + p(x + 1)` for the block's 7 columns (lane 7 is cleared below).
    let rows: [(__m128i, __m128i); 9] = core::array::from_fn(|r| {
        let at = first + r * stride;
        let (l, c, rr) = (widen(at), widen(at + 1), widen(at + 2));
        (
            _mm_sub_epi16(rr, l),
            _mm_add_epi16(_mm_add_epi16(l, rr), _mm_slli_epi16::<1>(c)),
        )
    });
    let keep = _mm_set_epi16(0, -1, -1, -1, -1, -1, -1, -1);
    let (mut a, mut b, mut c) = (
        _mm_setzero_si128(),
        _mm_setzero_si128(),
        _mm_setzero_si128(),
    );
    for y in 1..8 {
        let ix = _mm_add_epi16(
            _mm_add_epi16(rows[y - 1].0, rows[y + 1].0),
            _mm_slli_epi16::<1>(rows[y].0),
        );
        let iy = _mm_sub_epi16(rows[y + 1].1, rows[y - 1].1);
        let (ix, iy) = (_mm_and_si128(ix, keep), _mm_and_si128(iy, keep));
        a = _mm_add_epi32(a, _mm_madd_epi16(ix, ix));
        b = _mm_add_epi32(b, _mm_madd_epi16(iy, iy));
        c = _mm_add_epi32(c, _mm_madd_epi16(ix, iy));
    }
    (hsum(a), hsum(b), hsum(c))
}

#[target_feature(enable = "avx2")]
fn hsum(v: __m128i) -> i32 {
    let v = _mm_add_epi32(v, _mm_shuffle_epi32::<0b01_00_11_10>(v));
    let v = _mm_add_epi32(v, _mm_shuffle_epi32::<0b10_11_00_01>(v));
    _mm_cvtsi128_si32(v)
}

/// [`super::ic_moments`] for patches up to 31 wide, 32 columns (`u = -15
/// ..= 16`) a row with weights `u` (or 0 outside the row's half-width) by
/// `maddubs`; `None` without AVX2, for wider patches or when the patch
/// leaves the padded level.
pub(crate) fn ic_moments(
    image: PaddedView<'_>,
    x: isize,
    y: isize,
    umax: &[i32],
    half_patch: usize,
) -> Option<(i32, i32)> {
    if !avx2() || half_patch > 15 || umax.len() <= half_patch {
        return None;
    }
    let (data, origin, stride) = image.raw();
    let (s, h) = (stride as isize, half_patch as isize);
    let centre = origin as isize + y * s + x;
    if centre - h * s - 15 < 0 || centre + h * s + 17 > data.len() as isize {
        return None;
    }
    // SAFETY: AVX2 is available (checked above).
    Some(unsafe { ic_moments_avx2(data, centre as usize, stride, umax, half_patch) })
}

#[target_feature(enable = "avx2")]
fn ic_moments_avx2(
    data: &[u8],
    centre: usize,
    stride: usize,
    umax: &[i32],
    half_patch: usize,
) -> (i32, i32) {
    let load = |at: usize| {
        let bytes = &data[at - 15..at + 17];
        // SAFETY: `bytes` holds 32 bytes.
        unsafe { _mm256_loadu_si256(bytes.as_ptr() as *const __m256i) }
    };
    // Lane `i` is column `u = i - 15`.
    let u = _mm256_setr_epi8(
        -15, -14, -13, -12, -11, -10, -9, -8, -7, -6, -5, -4, -3, -2, -1, 0, 1, 2, 3, 4, 5, 6, 7,
        8, 9, 10, 11, 12, 13, 14, 15, 16,
    );
    let lane = _mm256_setr_epi8(
        15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11,
        12, 13, 14, 15, 16,
    );
    let ones = _mm256_set1_epi16(1);
    // Weights for half-width `d`: `u` (and 1) where `|u| <= d`, else 0.
    let within = |d: i32| {
        let inside = _mm256_cmpgt_epi8(_mm256_set1_epi8((d + 1) as i8), lane);
        (
            _mm256_and_si256(u, inside),
            _mm256_and_si256(_mm256_set1_epi8(1), inside),
        )
    };
    let (w0, _) = within(half_patch as i32);
    // `maddubs` sums pixel x weight pairs into `i16` (at most 2 x 255 x 16);
    // `madd` by ones widens them to `i32`.
    let mut m10 = _mm256_madd_epi16(_mm256_maddubs_epi16(load(centre), w0), ones);
    let mut m01 = _mm256_setzero_si256();
    for v in 1..=half_patch {
        let (w, one) = within(umax[v]);
        let (p, m) = (load(centre + v * stride), load(centre - v * stride));
        let sum = _mm256_add_epi16(_mm256_maddubs_epi16(p, w), _mm256_maddubs_epi16(m, w));
        m10 = _mm256_add_epi32(m10, _mm256_madd_epi16(sum, ones));
        let diff = _mm256_sub_epi16(_mm256_maddubs_epi16(p, one), _mm256_maddubs_epi16(m, one));
        m01 = _mm256_add_epi32(m01, _mm256_madd_epi16(diff, _mm256_set1_epi16(v as i16)));
    }
    let fold = |v: __m256i| {
        hsum(_mm_add_epi32(
            _mm256_castsi256_si128(v),
            _mm256_extracti128_si256::<1>(v),
        ))
    };
    (fold(m01), fold(m10))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pyramid::Pyramid;
    use crate::route::Route;
    use crate::types::BinaryDescriptors;
    use crate::{KeyPoint, orb::Sampler};
    use eidos_frame::BorrowedLuma;

    const BORDER: usize = 32;

    fn has_avx2() -> bool {
        eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2)
    }

    /// Random pixels, one level, padded by `BORDER`, smoothed.
    fn padded_level(width: usize, height: usize, seed: u64) -> Pyramid {
        let mut state = seed | 1;
        let pixels: Vec<u8> = (0..width * height)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state as u8
            })
            .collect();
        let image = BorrowedLuma::tight_grey(&pixels, width, height).expect("image");
        let mut pyramid = Pyramid::default();
        pyramid.build(&image, 1, 1.0, BORDER, Route::Scalar);
        pyramid.smooth(Route::Scalar);
        pyramid
    }

    /// The AVX2 Harris sums equal the scalar sums wherever the kernel reads
    /// in bounds (including the padding), and it reads there at all.
    #[test]
    fn avx2_orb_matches_scalar_harris_sums() {
        if !has_avx2() {
            return;
        }
        crate::accel::conform(
            "eidos.features.orb",
            daedalus_accel::Backend::X86Avx2,
            || {
                let mut reached = 0;
                for (width, height) in [(37usize, 21usize), (45, 33), (67, 17)] {
                    for seed in 1..4u64 {
                        let pyramid = padded_level(width, height, seed * 13 + width as u64);
                        let view = pyramid.padded(0);
                        for y0 in 0..height as isize {
                            for x0 in 0..width as isize {
                                if let Some(got) = harris_sums(view, x0, y0) {
                                    let want = super::super::harris_sums(view, x0, y0);
                                    assert_eq!(got, want, "{width}x{height} at ({x0}, {y0})");
                                    reached += 1;
                                }
                            }
                        }
                    }
                }
                assert!(reached > 0, "the AVX2 Harris kernel never ran in bounds");
            },
        );
    }

    /// The AVX2 intensity moments equal the scalar moments for every patch
    /// half-width the kernel takes (up to 15), on and beside the image.
    #[test]
    fn avx2_orb_matches_scalar_ic_moments() {
        if !has_avx2() {
            return;
        }
        crate::accel::conform(
            "eidos.features.orb",
            daedalus_accel::Backend::X86Avx2,
            || {
                let mut reached = 0;
                for half in [1usize, 2, 3, 5, 7, 9, 12, 15] {
                    let umax = super::super::circle_rows(half);
                    for (width, height) in [(41usize, 27usize), (33, 35)] {
                        let pyramid = padded_level(width, height, 97 + half as u64);
                        let view = pyramid.padded(0);
                        for y in -(half as isize)..(height + half) as isize {
                            for x in -(half as isize)..(width + half) as isize {
                                if let Some(got) = ic_moments(view, x, y, &umax, half) {
                                    let want = super::super::ic_moments(view, x, y, &umax, half);
                                    assert_eq!(got, want, "half {half} at ({x}, {y})");
                                    reached += 1;
                                }
                            }
                        }
                    }
                }
                assert!(reached > 0, "the AVX2 moments kernel never ran in bounds");
            },
        );
    }

    /// The AVX2 descriptor kernel writes the four words of the scalar
    /// descriptor (`Sampler::describe` on `Route::Scalar`) for upright (BRIEF)
    /// and rotated (ORB) tests, on several patch sizes.
    #[test]
    fn avx2_brief_matches_scalar_words() {
        if !has_avx2() {
            return;
        }
        crate::accel::conform(
            "eidos.features.brief",
            daedalus_accel::Backend::X86Avx2,
            || {
                let pyramid = padded_level(96, 80, 5);
                let view = pyramid.smoothed_padded(0);
                let mut described = 0;
                for patch in [31u32, 15, 9] {
                    for steered in [false, true] {
                        let mut sampler = Sampler::new(patch);
                        let reach = sampler.reach(steered);
                        let mut k = 0usize;
                        for x in (20..70).step_by(7) {
                            for y in (16..60).step_by(9) {
                                k += 1;
                                let angle = (k * 37 % 360) as f32;
                                let keypoint = KeyPoint {
                                    angle,
                                    ..KeyPoint::new(x as f32, y as f32, 7.0)
                                };
                                let mut scalar = BinaryDescriptors::new(32);
                                sampler.describe(
                                    &pyramid,
                                    &[keypoint],
                                    &mut scalar,
                                    steered,
                                    Route::Scalar,
                                );
                                let (a, b) = if steered {
                                    let rad = angle * (core::f64::consts::PI / 180.0) as f32;
                                    (f64::from(rad).cos() as f32, f64::from(rad).sin() as f32)
                                } else {
                                    (1.0, 0.0)
                                };
                                let mut words = [0u64; 4];
                                let (cx, cy) = (x as isize, y as isize);
                                let took =
                                    describe(view, cx, cy, a, b, &sampler.sides, reach, &mut words);
                                assert!(
                                    took,
                                    "the AVX2 descriptor kernel declined patch {patch} at ({x}, {y})"
                                );
                                assert_eq!(
                                    &words[..],
                                    scalar.row(0),
                                    "patch {patch} steered {steered} at ({x}, {y})"
                                );
                                described += 1;
                            }
                        }
                    }
                }
                assert!(described > 0);
            },
        );
    }
}
