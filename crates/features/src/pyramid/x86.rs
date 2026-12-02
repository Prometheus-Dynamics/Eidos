#![allow(unsafe_code)]
//! The 7-tap Gaussian passes on AVX2 (8 lanes) and SSE2 (4 lanes), with
//! the scalar pass's operation order, and the bilinear resize passes on
//! AVX2 (integer, so exact).

#[cfg(target_arch = "x86")]
use core::arch::x86::{
    __m128, __m128i, __m256, __m256i, _mm_add_ps, _mm_cvtepi32_ps, _mm_cvtps_epi32,
    _mm_cvtsi32_si128, _mm_cvtsi128_si32, _mm_loadl_epi64, _mm_loadu_ps, _mm_loadu_si128,
    _mm_mul_ps, _mm_packs_epi32, _mm_packus_epi16, _mm_set1_ps, _mm_setzero_si128,
    _mm_storel_epi64, _mm_storeu_ps, _mm_unpacklo_epi8, _mm_unpacklo_epi16, _mm256_add_epi16,
    _mm256_add_epi32, _mm256_add_ps, _mm256_castsi256_si128, _mm256_cvtepi32_ps,
    _mm256_cvtepu8_epi16, _mm256_cvtepu8_epi32, _mm256_cvtps_epi32, _mm256_extracti128_si256,
    _mm256_i32gather_epi32, _mm256_loadu_ps, _mm256_loadu_si256, _mm256_madd_epi16,
    _mm256_min_epu32, _mm256_mul_ps, _mm256_mullo_epi16, _mm256_permutevar8x32_epi32,
    _mm256_set_m128i, _mm256_set1_epi16, _mm256_set1_epi32, _mm256_set1_ps, _mm256_setr_epi8,
    _mm256_setr_epi32, _mm256_shuffle_epi8, _mm256_srli_epi32, _mm256_storeu_ps,
    _mm256_storeu_si256, _mm256_xor_si256,
};
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::{
    __m128, __m128i, __m256, __m256i, _mm_add_ps, _mm_cvtepi32_ps, _mm_cvtps_epi32,
    _mm_cvtsi32_si128, _mm_cvtsi128_si32, _mm_loadl_epi64, _mm_loadu_ps, _mm_loadu_si128,
    _mm_mul_ps, _mm_packs_epi32, _mm_packus_epi16, _mm_set1_ps, _mm_setzero_si128,
    _mm_storel_epi64, _mm_storeu_ps, _mm_unpacklo_epi8, _mm_unpacklo_epi16, _mm256_add_epi16,
    _mm256_add_epi32, _mm256_add_ps, _mm256_castsi256_si128, _mm256_cvtepi32_ps,
    _mm256_cvtepu8_epi16, _mm256_cvtepu8_epi32, _mm256_cvtps_epi32, _mm256_extracti128_si256,
    _mm256_i32gather_epi32, _mm256_loadu_ps, _mm256_loadu_si256, _mm256_madd_epi16,
    _mm256_min_epu32, _mm256_mul_ps, _mm256_mullo_epi16, _mm256_permutevar8x32_epi32,
    _mm256_set_m128i, _mm256_set1_epi16, _mm256_set1_epi32, _mm256_set1_ps, _mm256_setr_epi8,
    _mm256_setr_epi32, _mm256_shuffle_epi8, _mm256_srli_epi32, _mm256_storeu_ps,
    _mm256_storeu_si256, _mm256_xor_si256,
};

use super::GAUSSIAN_7;
use eidos_core::CvBackendKind;

fn has(feature: eidos_core::X86Feature) -> bool {
    eidos_core::detected_x86_features().supports(feature)
}

pub(crate) fn blur_row(src: &[u8], dst: &mut [f32]) -> usize {
    let mut x = 0;
    if has(eidos_core::X86Feature::Avx2) {
        // SAFETY: AVX2 is available (checked above).
        x = unsafe { blur_row_avx2(src, dst) };
    }
    if has(eidos_core::X86Feature::Sse2) {
        // SAFETY: SSE2 is available (checked above).
        x = unsafe { blur_row_sse2(src, dst, x) };
    }
    x
}

pub(crate) fn blur_column(rows: &[&[f32]; 7], dst: &mut [u8]) -> (usize, CvBackendKind) {
    let mut x = 0;
    let mut backend = CvBackendKind::Scalar;
    if has(eidos_core::X86Feature::Avx2) {
        // SAFETY: AVX2 is available (checked above).
        x = unsafe { blur_column_avx2(rows, dst) };
        backend = CvBackendKind::X86Avx2;
    }
    if has(eidos_core::X86Feature::Sse2) {
        // SAFETY: SSE2 is available (checked above).
        x = unsafe { blur_column_sse2(rows, dst, x) };
        if backend == CvBackendKind::Scalar {
            backend = CvBackendKind::X86Sse2;
        }
    }
    (x, backend)
}

/// Eight bytes widened to `f32` lanes.
#[inline]
#[target_feature(enable = "avx2")]
fn widen8(bytes: &[u8]) -> __m256 {
    let lanes = &bytes[..8];
    // SAFETY: `lanes` holds 8 bytes.
    let v = unsafe { _mm_loadl_epi64(lanes.as_ptr() as *const __m128i) };
    _mm256_cvtepi32_ps(_mm256_cvtepu8_epi32(v))
}

/// The row taps over chunks of up to 128 outputs: the chunk's bytes are
/// widened to `f32` once, then each tap is an unchecked load and multiply.
#[target_feature(enable = "avx2")]
unsafe fn blur_row_avx2(src: &[u8], dst: &mut [f32]) -> usize {
    const CHUNK: usize = 128;
    let k0 = _mm256_set1_ps(GAUSSIAN_7[0]);
    let k1 = _mm256_set1_ps(GAUSSIAN_7[1]);
    let k2 = _mm256_set1_ps(GAUSSIAN_7[2]);
    let k3 = _mm256_set1_ps(GAUSSIAN_7[3]);
    let k4 = _mm256_set1_ps(GAUSSIAN_7[4]);
    let k5 = _mm256_set1_ps(GAUSSIAN_7[5]);
    let k6 = _mm256_set1_ps(GAUSSIAN_7[6]);
    let n = dst.len() / 8 * 8;
    let mut wide = [0.0f32; CHUNK + 8];
    let wp = wide.as_mut_ptr();
    let dp = dst.as_mut_ptr();
    let mut x = 0;
    while x < n {
        let len = CHUNK.min(n - x);
        // `len + 6` source bytes, widened 8 at a time (the last block may
        // widen up to 2 bytes past them, which no tap reads).
        let mut i = 0;
        while i < len + 6 {
            let bytes = &src[x + i..];
            let v = if bytes.len() >= 8 {
                widen8(bytes)
            } else {
                let mut tail = [0u8; 8];
                tail[..bytes.len()].copy_from_slice(bytes);
                widen8(&tail)
            };
            // SAFETY: `i + 8 <= CHUNK + 8` since `len <= CHUNK` and `i < len + 6`.
            unsafe { _mm256_storeu_ps(wp.add(i), v) };
            i += 8;
        }
        let mut j = 0;
        while j < len {
            // SAFETY: `j + 6 + 8 <= len + 6 <= CHUNK + 6 < CHUNK + 8` and `x + j + 8 <= n`.
            unsafe {
                let mut sum = _mm256_mul_ps(k0, _mm256_loadu_ps(wp.add(j)));
                sum = _mm256_add_ps(sum, _mm256_mul_ps(k1, _mm256_loadu_ps(wp.add(j + 1))));
                sum = _mm256_add_ps(sum, _mm256_mul_ps(k2, _mm256_loadu_ps(wp.add(j + 2))));
                sum = _mm256_add_ps(sum, _mm256_mul_ps(k3, _mm256_loadu_ps(wp.add(j + 3))));
                sum = _mm256_add_ps(sum, _mm256_mul_ps(k4, _mm256_loadu_ps(wp.add(j + 4))));
                sum = _mm256_add_ps(sum, _mm256_mul_ps(k5, _mm256_loadu_ps(wp.add(j + 5))));
                sum = _mm256_add_ps(sum, _mm256_mul_ps(k6, _mm256_loadu_ps(wp.add(j + 6))));
                _mm256_storeu_ps(dp.add(x + j), sum);
            }
            j += 8;
        }
        x += len;
    }
    x
}

#[target_feature(enable = "avx2")]
unsafe fn blur_column_avx2(rows: &[&[f32]; 7], dst: &mut [u8]) -> usize {
    let k = GAUSSIAN_7.map(|v| _mm256_set1_ps(v));
    let load = |row: &[f32], x: usize| {
        let lanes = &row[x..x + 8];
        // SAFETY: `lanes` holds 8 floats.
        unsafe { _mm256_loadu_ps(lanes.as_ptr()) }
    };
    let mut x = 0;
    while x + 8 <= dst.len() {
        let mut sum = _mm256_mul_ps(k[3], load(rows[3], x));
        for i in 1..4 {
            let pair = _mm256_add_ps(load(rows[3 + i], x), load(rows[3 - i], x));
            sum = _mm256_add_ps(sum, _mm256_mul_ps(k[3 + i], pair));
        }
        // Round half to even (the default MXCSR mode), then saturate to u8.
        let ints = _mm256_cvtps_epi32(sum);
        let words = _mm_packs_epi32(
            _mm256_castsi256_si128(ints),
            _mm256_extracti128_si256::<1>(ints),
        );
        let bytes = _mm_packus_epi16(words, _mm_setzero_si128());
        let out = &mut dst[x..x + 8];
        // SAFETY: `out` holds 8 bytes.
        unsafe { _mm_storel_epi64(out.as_mut_ptr() as *mut __m128i, bytes) };
        x += 8;
    }
    x
}

/// Four bytes widened to `f32` lanes.
#[target_feature(enable = "sse2")]
fn widen4(bytes: &[u8]) -> __m128 {
    let word = i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    let zero = _mm_setzero_si128();
    let v: __m128i = _mm_cvtsi32_si128(word);
    _mm_cvtepi32_ps(_mm_unpacklo_epi16(_mm_unpacklo_epi8(v, zero), zero))
}

#[target_feature(enable = "sse2")]
unsafe fn blur_row_sse2(src: &[u8], dst: &mut [f32], start: usize) -> usize {
    let k = GAUSSIAN_7.map(|v| _mm_set1_ps(v));
    let mut x = start;
    while x + 4 <= dst.len() {
        let mut sum = _mm_mul_ps(k[0], widen4(&src[x..x + 4]));
        for i in 1..7 {
            sum = _mm_add_ps(sum, _mm_mul_ps(k[i], widen4(&src[x + i..x + i + 4])));
        }
        let out = &mut dst[x..x + 4];
        // SAFETY: `out` holds 4 floats.
        unsafe { _mm_storeu_ps(out.as_mut_ptr(), sum) };
        x += 4;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn blur_column_sse2(rows: &[&[f32]; 7], dst: &mut [u8], start: usize) -> usize {
    let k = GAUSSIAN_7.map(|v| _mm_set1_ps(v));
    let load = |row: &[f32], x: usize| {
        let lanes = &row[x..x + 4];
        // SAFETY: `lanes` holds 4 floats.
        unsafe { _mm_loadu_ps(lanes.as_ptr()) }
    };
    let mut x = start;
    while x + 4 <= dst.len() {
        let mut sum = _mm_mul_ps(k[3], load(rows[3], x));
        for i in 1..4 {
            sum = _mm_add_ps(
                sum,
                _mm_mul_ps(
                    k[3 + i],
                    _mm_add_ps(load(rows[3 + i], x), load(rows[3 - i], x)),
                ),
            );
        }
        // Round half to even (the default MXCSR mode), then saturate to u8.
        let ints = _mm_cvtps_epi32(sum);
        let bytes = _mm_packus_epi16(_mm_packs_epi32(ints, ints), _mm_setzero_si128());
        dst[x..x + 4].copy_from_slice(&_mm_cvtsi128_si32(bytes).to_le_bytes());
        x += 4;
    }
    x
}

/// `column[i] = c0 a[i] + c1 b[i]` (no overflow: `c0 + c1 = 256`) for the
/// first whole blocks of 16; returns how many it wrote.
pub(crate) fn resize_column(a: &[u8], b: &[u8], c0: u16, c1: u16, column: &mut [u16]) -> usize {
    if has(eidos_core::X86Feature::Avx2) {
        // SAFETY: AVX2 is available (checked above).
        unsafe { resize_column_avx2(a, b, c0, c1, column) }
    } else {
        0
    }
}

#[target_feature(enable = "avx2")]
fn resize_column_avx2(a: &[u8], b: &[u8], c0: u16, c1: u16, column: &mut [u16]) -> usize {
    let (w0, w1) = (_mm256_set1_epi16(c0 as i16), _mm256_set1_epi16(c1 as i16));
    let n = column.len().min(a.len()).min(b.len());
    let mut x = 0;
    while x + 16 <= n {
        let (a, b) = (&a[x..x + 16], &b[x..x + 16]);
        // SAFETY: `a` and `b` hold 16 bytes.
        let (a, b) = unsafe {
            (
                _mm256_cvtepu8_epi16(_mm_loadu_si128(a.as_ptr() as *const __m128i)),
                _mm256_cvtepu8_epi16(_mm_loadu_si128(b.as_ptr() as *const __m128i)),
            )
        };
        let t = _mm256_add_epi16(_mm256_mullo_epi16(a, w0), _mm256_mullo_epi16(b, w1));
        let out = &mut column[x..x + 16];
        // SAFETY: `out` holds 16 words.
        unsafe { _mm256_storeu_si256(out.as_mut_ptr() as *mut __m256i, t) };
        x += 16;
    }
    x
}

/// `out[x] = (w0 column[o] + w1 column[o + 1] + 2^15) >> 16` with
/// `o = offsets[x]` and `[w0, w1] = weights[x]` (`w0 + w1 = 256`) for the
/// first whole blocks of 8; returns how many it wrote.
pub(crate) fn resize_row(
    column: &[u16],
    offsets: &[u32],
    weights: &[[u16; 2]],
    out: &mut [u8],
) -> usize {
    if has(eidos_core::X86Feature::Avx2) && column.len() >= 2 {
        // SAFETY: AVX2 is available (checked above).
        unsafe { resize_row_avx2(column, offsets, weights, out) }
    } else {
        0
    }
}

/// Each lane gathers the word pair `column[o], column[o + 1]` as one `u32`
/// and `madd` multiplies it by the weight pair. `madd` is signed, so the
/// words are offset by `-2^15` (their top bit flipped), which takes
/// `2^15 (w0 + w1) = 2^23` off every sum; it is added back with the
/// rounding term.
#[target_feature(enable = "avx2")]
fn resize_row_avx2(column: &[u16], offsets: &[u32], weights: &[[u16; 2]], out: &mut [u8]) -> usize {
    let n = out.len().min(offsets.len()).min(weights.len());
    // The largest offset whose pair lies in `column`: clamping keeps every
    // gather in bounds whatever the offsets (valid ones are below it).
    let last = _mm256_set1_epi32((column.len() - 2) as i32);
    let flip = _mm256_set1_epi32(0x8000_8000_u32 as i32);
    let bias = _mm256_set1_epi32((1 << 23) + (1 << 15));
    // The low byte of each 32-bit lane, then the two 128-bit halves' words.
    let bytes = _mm256_setr_epi8(
        0, 4, 8, 12, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 0, 4, 8, 12, -1, -1, -1, -1,
        -1, -1, -1, -1, -1, -1, -1, -1,
    );
    let halves = _mm256_setr_epi32(0, 4, 1, 1, 1, 1, 1, 1);
    let base = column.as_ptr() as *const i32;
    let mut x = 0;
    while x + 8 <= n {
        let (o, w) = (&offsets[x..x + 8], &weights[x..x + 8]);
        // SAFETY: `o` holds 8 words and `w` 8 word pairs.
        let (o, w) = unsafe {
            (
                _mm256_loadu_si256(o.as_ptr() as *const __m256i),
                _mm256_loadu_si256(w.as_ptr() as *const __m256i),
            )
        };
        let o = _mm256_min_epu32(o, last);
        // SAFETY: every lane reads the 4 bytes at word `o <= len - 2`.
        let pairs = unsafe { _mm256_i32gather_epi32::<2>(base, o) };
        let sum = _mm256_madd_epi16(_mm256_xor_si256(pairs, flip), w);
        let v = _mm256_srli_epi32::<16>(_mm256_add_epi32(sum, bias));
        let packed = _mm256_permutevar8x32_epi32(_mm256_shuffle_epi8(v, bytes), halves);
        let dst = &mut out[x..x + 8];
        // SAFETY: `dst` holds 8 bytes.
        unsafe {
            _mm_storel_epi64(
                dst.as_mut_ptr() as *mut __m128i,
                _mm256_castsi256_si128(packed),
            )
        };
        x += 8;
    }
    x
}

/// Planned AVX2 `vpshufb` horizontal resize block for 8 outputs: two 16-byte
/// source windows (`column[base_lo..base_lo+8]` and `column[base_hi..base_hi+8]`)
/// and the 32-byte shuffle mask assembling 8 `(column[o], column[o+1])` pairs.
/// `base_lo == u32::MAX` marks a block whose span exceeds 8 source halfwords
/// (falls back to `vpgatherdd`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct RowBlock {
    base_lo: u32,
    base_hi: u32,
    shuf: [u8; 32],
}

/// Precomputes AVX2 `vpshufb` plans for 8-output blocks of `offsets`.
pub(crate) fn plan_row(offsets: &[u32], plan: &mut alloc::vec::Vec<RowBlock>) {
    plan.clear();
    let fill_half = |half: &[u32], dst: &mut [u8]| -> Option<u32> {
        let base = half[0];
        for (j, &o) in half.iter().enumerate() {
            if o < base || o - base > 6 {
                return None;
            }
            let b = ((o - base) * 2) as u8;
            dst[4 * j] = b;
            dst[4 * j + 1] = b + 1;
            dst[4 * j + 2] = b + 2;
            dst[4 * j + 3] = b + 3;
        }
        Some(base)
    };
    for block in offsets.chunks_exact(8) {
        let mut shuf = [0u8; 32];
        if let (Some(base_lo), Some(base_hi)) = (
            fill_half(&block[0..4], &mut shuf[0..16]),
            fill_half(&block[4..8], &mut shuf[16..32]),
        ) {
            plan.push(RowBlock {
                base_lo,
                base_hi,
                shuf,
            });
        } else {
            plan.push(RowBlock {
                base_lo: u32::MAX,
                base_hi: u32::MAX,
                shuf,
            });
        }
    }
}

/// Horizontal resize using precomputed AVX2 `vpshufb` plans (with `vpgatherdd`
/// fallback for unplanned/right-edge blocks).
pub(crate) fn resize_row_planned(
    column: &[u16],
    offsets: &[u32],
    weights: &[[u16; 2]],
    plan: &[RowBlock],
    out: &mut [u8],
) -> usize {
    if has(eidos_core::X86Feature::Avx2) && column.len() >= 2 {
        // SAFETY: AVX2 is available (checked above).
        unsafe { resize_row_planned_avx2(column, offsets, weights, plan, out) }
    } else {
        0
    }
}

#[target_feature(enable = "avx2")]
fn resize_row_planned_avx2(
    column: &[u16],
    offsets: &[u32],
    weights: &[[u16; 2]],
    plan: &[RowBlock],
    out: &mut [u8],
) -> usize {
    let col_len = column.len();
    let n = out.len().min(offsets.len()).min(weights.len());
    let blocks = (n / 8).min(plan.len());
    let last = _mm256_set1_epi32((col_len - 2) as i32);
    let flip = _mm256_set1_epi32(0x8000_8000_u32 as i32);
    let bias = _mm256_set1_epi32((1 << 23) + (1 << 15));
    let bytes = _mm256_setr_epi8(
        0, 4, 8, 12, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 0, 4, 8, 12, -1, -1, -1, -1,
        -1, -1, -1, -1, -1, -1, -1, -1,
    );
    let halves = _mm256_setr_epi32(0, 4, 1, 1, 1, 1, 1, 1);
    let col_ptr = column.as_ptr();
    let base_i32 = col_ptr as *const i32;
    let mut x = 0;
    for block in &plan[..blocks] {
        let pairs = if block.base_lo != u32::MAX
            && (block.base_lo as usize) + 8 <= col_len
            && (block.base_hi as usize) + 8 <= col_len
        {
            // SAFETY: both 16-byte loads stay within `column` (checked above).
            unsafe {
                let lo = _mm_loadu_si128(col_ptr.add(block.base_lo as usize) as *const __m128i);
                let hi = _mm_loadu_si128(col_ptr.add(block.base_hi as usize) as *const __m128i);
                let src = _mm256_set_m128i(hi, lo);
                let mask = _mm256_loadu_si256(block.shuf.as_ptr() as *const __m256i);
                _mm256_shuffle_epi8(src, mask)
            }
        } else {
            // SAFETY: `x + 8 <= n <= offsets.len()`; clamped indices stay <= col_len - 2.
            unsafe {
                let o = _mm256_min_epu32(
                    _mm256_loadu_si256(offsets.as_ptr().add(x) as *const __m256i),
                    last,
                );
                _mm256_i32gather_epi32::<2>(base_i32, o)
            }
        };
        // SAFETY: `x + 8 <= n <= weights.len().min(out.len())`.
        unsafe {
            let w = _mm256_loadu_si256(weights.as_ptr().add(x) as *const __m256i);
            let sum = _mm256_madd_epi16(_mm256_xor_si256(pairs, flip), w);
            let v = _mm256_srli_epi32::<16>(_mm256_add_epi32(sum, bias));
            let packed = _mm256_permutevar8x32_epi32(_mm256_shuffle_epi8(v, bytes), halves);
            _mm_storel_epi64(
                out.as_mut_ptr().add(x) as *mut __m128i,
                _mm256_castsi256_si128(packed),
            );
        }
        x += 8;
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pyramid::{Pyramid, blur_column_scalar, blur_row_scalar};
    use crate::route::Route;
    use eidos_frame::BorrowedLuma;

    fn bytes(n: usize, seed: u64) -> Vec<u8> {
        let mut state = seed | 1;
        (0..n)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state as u8
            })
            .collect()
    }

    /// Multiples of a quarter in `[-40, 330)`: ties to round, and values
    /// past both ends of `u8` to saturate.
    fn floats(n: usize, seed: u64) -> Vec<f32> {
        bytes(n * 2, seed)
            .chunks_exact(2)
            .map(|p| f32::from(u16::from_le_bytes([p[0], p[1]]) % 1480) * 0.25 - 40.0)
            .collect()
    }

    fn has(feature: eidos_core::X86Feature) -> bool {
        eidos_core::detected_x86_features().supports(feature)
    }

    /// The row kernel writes `..done`; the scalar pass finishes the row, and
    /// the whole row equals the scalar row. Returns the columns written.
    fn blur_row_matches_scalar(kernel: &dyn Fn(&[u8], &mut [f32]) -> usize) -> usize {
        let mut covered = 0;
        for n in [7usize, 9, 16, 17, 31, 33, 65, 70, 130] {
            for seed in 1..4u64 {
                // The caller's source is `n + 6` bytes (the 7 taps).
                let src = bytes(n + 6, seed * 7 + n as u64);
                let mut want = vec![0f32; n];
                blur_row_scalar(&src, &mut want, 0);
                let mut got = vec![-1f32; n];
                let done = kernel(&src, &mut got);
                assert!(done <= n, "n {n}");
                covered += done;
                blur_row_scalar(&src, &mut got, done);
                assert_eq!(got, want, "n {n} seed {seed} done {done}");
            }
        }
        covered
    }

    #[allow(clippy::type_complexity)]
    fn blur_column_matches_scalar(kernel: &dyn Fn(&[&[f32]; 7], &mut [u8]) -> usize) -> usize {
        let mut covered = 0;
        for n in [7usize, 9, 16, 17, 31, 33, 65, 70, 130] {
            for seed in 1..4u64 {
                let data: Vec<Vec<f32>> = (0..7)
                    .map(|i| floats(n, seed * 11 + i as u64 + n as u64))
                    .collect();
                let rows: [&[f32]; 7] = core::array::from_fn(|i| &data[i][..]);
                let mut want = vec![0u8; n];
                blur_column_scalar(&rows, &mut want, 0);
                let mut got = vec![0u8; n];
                let done = kernel(&rows, &mut got);
                assert!(done <= n, "n {n}");
                covered += done;
                blur_column_scalar(&rows, &mut got, done);
                assert_eq!(got, want, "n {n} seed {seed} done {done}");
            }
        }
        covered
    }

    fn avx2_row(src: &[u8], dst: &mut [f32]) -> usize {
        // SAFETY: the test checks AVX2 first.
        unsafe { blur_row_avx2(src, dst) }
    }

    fn sse2_row(src: &[u8], dst: &mut [f32]) -> usize {
        // SAFETY: the test checks SSE2 first.
        unsafe { blur_row_sse2(src, dst, 0) }
    }

    fn avx2_column(rows: &[&[f32]; 7], dst: &mut [u8]) -> usize {
        // SAFETY: the test checks AVX2 first.
        unsafe { blur_column_avx2(rows, dst) }
    }

    fn sse2_column(rows: &[&[f32]; 7], dst: &mut [u8]) -> usize {
        // SAFETY: the test checks SSE2 first.
        unsafe { blur_column_sse2(rows, dst, 0) }
    }

    #[test]
    fn avx2_feature_pyramid_matches_scalar_blur_row() {
        if !has(eidos_core::X86Feature::Avx2) {
            return;
        }
        crate::accel::conform(
            "eidos.features.feature_pyramid",
            daedalus_accel::Backend::X86Avx2,
            || assert!(blur_row_matches_scalar(&avx2_row) > 0),
        );
    }

    #[test]
    fn sse2_feature_pyramid_matches_scalar_blur_row() {
        if !has(eidos_core::X86Feature::Sse2) {
            return;
        }
        crate::accel::conform(
            "eidos.features.feature_pyramid",
            daedalus_accel::Backend::X86Sse2,
            || assert!(blur_row_matches_scalar(&sse2_row) > 0),
        );
    }

    #[test]
    fn avx2_feature_pyramid_matches_scalar_blur_column() {
        if !has(eidos_core::X86Feature::Avx2) {
            return;
        }
        crate::accel::conform(
            "eidos.features.feature_pyramid",
            daedalus_accel::Backend::X86Avx2,
            || assert!(blur_column_matches_scalar(&avx2_column) > 0),
        );
    }

    #[test]
    fn sse2_feature_pyramid_matches_scalar_blur_column() {
        if !has(eidos_core::X86Feature::Sse2) {
            return;
        }
        crate::accel::conform(
            "eidos.features.feature_pyramid",
            daedalus_accel::Backend::X86Sse2,
            || assert!(blur_column_matches_scalar(&sse2_column) > 0),
        );
    }

    /// The AVX2 resize passes (`resize_column`, `resize_row`) inside
    /// `Pyramid::build`: every level's pixels equal the scalar build's, at
    /// odd widths whose blocks stop early.
    #[test]
    fn avx2_feature_pyramid_matches_scalar_resize_levels() {
        if !has(eidos_core::X86Feature::Avx2) {
            return;
        }
        crate::accel::conform(
            "eidos.features.feature_pyramid",
            daedalus_accel::Backend::X86Avx2,
            || {
                for (w, h) in [
                    (7usize, 9usize),
                    (9, 11),
                    (17, 13),
                    (31, 12),
                    (33, 20),
                    (65, 17),
                    (97, 23),
                ] {
                    let pixels = bytes(w * h, (w * 31 + h) as u64);
                    let image = BorrowedLuma::tight_grey(&pixels, w, h).expect("image");
                    for scale in [1.2f32, 1.5, 2.0] {
                        let mut want = Pyramid::default();
                        want.build(&image, 4, scale, 5, Route::Scalar);
                        let mut got = Pyramid::default();
                        got.build(&image, 4, scale, 5, Route::X86);
                        for level in 0..4 {
                            let info = want.levels[level];
                            if info.width == 0 || info.height == 0 {
                                continue;
                            }
                            let (a, b) = (got.padded(level), want.padded(level));
                            for y in -5..info.height as isize + 5 {
                                for x in -5..info.width as isize + 5 {
                                    assert_eq!(
                                        a.at(x, y),
                                        b.at(x, y),
                                        "{w}x{h} scale {scale} level {level} ({x}, {y})"
                                    );
                                }
                            }
                        }
                    }
                }
            },
        );
    }
}
