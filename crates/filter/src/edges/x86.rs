#![allow(unsafe_code)]

#[cfg(target_arch = "x86")]
use std::arch::x86::{
    __m128i, __m256i, _mm_add_epi16, _mm_and_si128, _mm_andnot_si128, _mm_cmpgt_epi16,
    _mm_loadl_epi64, _mm_loadu_si128, _mm_packus_epi16, _mm_set1_epi16, _mm_setzero_si128,
    _mm_slli_epi16, _mm_srli_epi16, _mm_storel_epi64, _mm_storeu_si128, _mm_sub_epi16,
    _mm_unpacklo_epi8, _mm256_add_epi16, _mm256_and_si256, _mm256_andnot_si256,
    _mm256_castsi256_si128, _mm256_cmpgt_epi16, _mm256_cvtepu8_epi16, _mm256_extracti128_si256,
    _mm256_loadu_si256, _mm256_set1_epi16, _mm256_slli_epi16, _mm256_srli_epi16,
    _mm256_storeu_si256, _mm256_sub_epi16,
};
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::{
    __m128i, __m256i, _mm_add_epi16, _mm_and_si128, _mm_andnot_si128, _mm_cmpgt_epi16,
    _mm_loadl_epi64, _mm_loadu_si128, _mm_packus_epi16, _mm_set1_epi16, _mm_setzero_si128,
    _mm_slli_epi16, _mm_srli_epi16, _mm_storel_epi64, _mm_storeu_si128, _mm_sub_epi16,
    _mm_unpacklo_epi8, _mm256_add_epi16, _mm256_and_si256, _mm256_andnot_si256,
    _mm256_castsi256_si128, _mm256_cmpgt_epi16, _mm256_cvtepu8_epi16, _mm256_extracti128_si256,
    _mm256_loadu_si256, _mm256_set1_epi16, _mm256_slli_epi16, _mm256_srli_epi16,
    _mm256_storeu_si256, _mm256_sub_epi16,
};

pub(crate) fn horizontal_rows_u8_radius1_radius2(
    row: &[u8],
    radius1: &mut [u16],
    radius2: &mut [u16],
) -> bool {
    if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) {
        let len = row.len().min(radius1.len()).min(radius2.len());
        unsafe { horizontal_rows_u8_radius1_radius2_avx2(&row[..len], radius1, radius2) };
        return true;
    }
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return false;
    }
    let len = row.len().min(radius1.len()).min(radius2.len());
    unsafe { horizontal_rows_u8_radius1_radius2_sse2(&row[..len], radius1, radius2) };
    true
}

pub(crate) fn horizontal_row_u8_radius2(row: &[u8], out: &mut [u16]) -> bool {
    if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) {
        let len = row.len().min(out.len());
        unsafe { horizontal_row_u8_radius2_avx2(&row[..len], out) };
        return true;
    }
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return false;
    }
    let len = row.len().min(out.len());
    unsafe { horizontal_row_u8_radius2_sse2(&row[..len], out) };
    true
}

#[target_feature(enable = "avx2")]
unsafe fn horizontal_rows_u8_radius1_radius2_avx2(
    row: &[u8],
    radius1: &mut [u16],
    radius2: &mut [u16],
) {
    let width = row.len();
    if width == 0 {
        return;
    }
    if width == 1 {
        let value = u16::from(row[0]);
        radius1[0] = 4 * value;
        radius2[0] = 16 * value;
        return;
    }
    if width == 2 {
        let left = u16::from(row[0]);
        let right = u16::from(row[1]);
        radius1[0] = 3 * left + right;
        radius1[1] = left + 3 * right;
        radius2[0] = 11 * left + 5 * right;
        radius2[1] = 5 * left + 11 * right;
        return;
    }
    radius1[0] = 3 * u16::from(row[0]) + u16::from(row[1]);
    radius2[0] = 11 * u16::from(row[0]) + 4 * u16::from(row[1]) + u16::from(row[2]);
    radius1[1] = u16::from(row[0]) + 2 * u16::from(row[1]) + u16::from(row[2]);
    radius2[1] = 5 * u16::from(row[0])
        + 6 * u16::from(row[1])
        + 4 * u16::from(row[2])
        + u16::from(row[3.min(width - 1)]);

    let mut x = 2usize;
    while x + 18 <= width {
        let lm2 = unsafe { _mm_loadu_si128(row.as_ptr().add(x - 2) as *const __m128i) };
        let lm1 = unsafe { _mm_loadu_si128(row.as_ptr().add(x - 1) as *const __m128i) };
        let c = unsafe { _mm_loadu_si128(row.as_ptr().add(x) as *const __m128i) };
        let rp1 = unsafe { _mm_loadu_si128(row.as_ptr().add(x + 1) as *const __m128i) };
        let rp2 = unsafe { _mm_loadu_si128(row.as_ptr().add(x + 2) as *const __m128i) };
        let lm2 = _mm256_cvtepu8_epi16(lm2);
        let lm1 = _mm256_cvtepu8_epi16(lm1);
        let c = _mm256_cvtepu8_epi16(c);
        let rp1 = _mm256_cvtepu8_epi16(rp1);
        let rp2 = _mm256_cvtepu8_epi16(rp2);
        let r1 = _mm256_add_epi16(_mm256_add_epi16(lm1, rp1), _mm256_slli_epi16(c, 1));
        let r2 = _mm256_add_epi16(
            _mm256_add_epi16(lm2, rp2),
            _mm256_add_epi16(
                _mm256_slli_epi16(_mm256_add_epi16(lm1, rp1), 2),
                _mm256_add_epi16(_mm256_slli_epi16(c, 2), _mm256_slli_epi16(c, 1)),
            ),
        );
        unsafe {
            _mm256_storeu_si256(radius1.as_mut_ptr().add(x) as *mut __m256i, r1);
            _mm256_storeu_si256(radius2.as_mut_ptr().add(x) as *mut __m256i, r2);
        }
        x += 16;
    }
    while x < width - 2 {
        radius1[x] = u16::from(row[x - 1]) + 2 * u16::from(row[x]) + u16::from(row[x + 1]);
        radius2[x] = u16::from(row[x - 2])
            + 4 * u16::from(row[x - 1])
            + 6 * u16::from(row[x])
            + 4 * u16::from(row[x + 1])
            + u16::from(row[x + 2]);
        x += 1;
    }
    let penultimate = width - 2;
    radius1[penultimate] = u16::from(row[penultimate - 1])
        + 2 * u16::from(row[penultimate])
        + u16::from(row[penultimate + 1]);
    radius2[penultimate] = u16::from(row[width.saturating_sub(4)])
        + 4 * u16::from(row[width - 3])
        + 6 * u16::from(row[width - 2])
        + 5 * u16::from(row[width - 1]);
    radius1[width - 1] = u16::from(row[width - 2]) + 3 * u16::from(row[width - 1]);
    radius2[width - 1] =
        u16::from(row[width - 3]) + 4 * u16::from(row[width - 2]) + 11 * u16::from(row[width - 1]);
}

#[target_feature(enable = "sse2")]
unsafe fn horizontal_rows_u8_radius1_radius2_sse2(
    row: &[u8],
    radius1: &mut [u16],
    radius2: &mut [u16],
) {
    let width = row.len();
    if width == 0 {
        return;
    }
    if width == 1 {
        let value = u16::from(row[0]);
        radius1[0] = 4 * value;
        radius2[0] = 16 * value;
        return;
    }
    if width == 2 {
        let left = u16::from(row[0]);
        let right = u16::from(row[1]);
        radius1[0] = 3 * left + right;
        radius1[1] = left + 3 * right;
        radius2[0] = 11 * left + 5 * right;
        radius2[1] = 5 * left + 11 * right;
        return;
    }
    radius1[0] = 3 * u16::from(row[0]) + u16::from(row[1]);
    radius2[0] = 11 * u16::from(row[0]) + 4 * u16::from(row[1]) + u16::from(row[2]);
    radius1[1] = u16::from(row[0]) + 2 * u16::from(row[1]) + u16::from(row[2]);
    radius2[1] = 5 * u16::from(row[0])
        + 6 * u16::from(row[1])
        + 4 * u16::from(row[2])
        + u16::from(row[3.min(width - 1)]);

    let zero = _mm_setzero_si128();
    let mut x = 2usize;
    while x + 10 <= width {
        let lm2 = unsafe { _mm_loadl_epi64(row.as_ptr().add(x - 2) as *const __m128i) };
        let lm1 = unsafe { _mm_loadl_epi64(row.as_ptr().add(x - 1) as *const __m128i) };
        let c = unsafe { _mm_loadl_epi64(row.as_ptr().add(x) as *const __m128i) };
        let rp1 = unsafe { _mm_loadl_epi64(row.as_ptr().add(x + 1) as *const __m128i) };
        let rp2 = unsafe { _mm_loadl_epi64(row.as_ptr().add(x + 2) as *const __m128i) };
        let lm2 = _mm_unpacklo_epi8(lm2, zero);
        let lm1 = _mm_unpacklo_epi8(lm1, zero);
        let c = _mm_unpacklo_epi8(c, zero);
        let rp1 = _mm_unpacklo_epi8(rp1, zero);
        let rp2 = _mm_unpacklo_epi8(rp2, zero);
        let r1 = _mm_add_epi16(_mm_add_epi16(lm1, rp1), _mm_slli_epi16(c, 1));
        let r2 = _mm_add_epi16(
            _mm_add_epi16(lm2, rp2),
            _mm_add_epi16(
                _mm_slli_epi16(_mm_add_epi16(lm1, rp1), 2),
                _mm_add_epi16(_mm_slli_epi16(c, 2), _mm_slli_epi16(c, 1)),
            ),
        );
        unsafe {
            _mm_storeu_si128(radius1.as_mut_ptr().add(x) as *mut __m128i, r1);
            _mm_storeu_si128(radius2.as_mut_ptr().add(x) as *mut __m128i, r2);
        }
        x += 8;
    }
    while x < width - 2 {
        radius1[x] = u16::from(row[x - 1]) + 2 * u16::from(row[x]) + u16::from(row[x + 1]);
        radius2[x] = u16::from(row[x - 2])
            + 4 * u16::from(row[x - 1])
            + 6 * u16::from(row[x])
            + 4 * u16::from(row[x + 1])
            + u16::from(row[x + 2]);
        x += 1;
    }
    let penultimate = width - 2;
    radius1[penultimate] = u16::from(row[penultimate - 1])
        + 2 * u16::from(row[penultimate])
        + u16::from(row[penultimate + 1]);
    radius2[penultimate] = u16::from(row[width.saturating_sub(4)])
        + 4 * u16::from(row[width - 3])
        + 6 * u16::from(row[width - 2])
        + 5 * u16::from(row[width - 1]);
    radius1[width - 1] = u16::from(row[width - 2]) + 3 * u16::from(row[width - 1]);
    radius2[width - 1] =
        u16::from(row[width - 3]) + 4 * u16::from(row[width - 2]) + 11 * u16::from(row[width - 1]);
}

#[target_feature(enable = "avx2")]
unsafe fn horizontal_row_u8_radius2_avx2(row: &[u8], out: &mut [u16]) {
    let width = row.len();
    if width == 0 {
        return;
    }
    if width == 1 {
        out[0] = 16 * u16::from(row[0]);
        return;
    }
    if width == 2 {
        out[0] = 11 * u16::from(row[0]) + 5 * u16::from(row[1]);
        out[1] = 5 * u16::from(row[0]) + 11 * u16::from(row[1]);
        return;
    }
    out[0] = 11 * u16::from(row[0]) + 4 * u16::from(row[1]) + u16::from(row[2]);
    out[1] = 5 * u16::from(row[0])
        + 6 * u16::from(row[1])
        + 4 * u16::from(row[2])
        + u16::from(row[3.min(width - 1)]);
    let mut x = 2usize;
    while x + 18 <= width {
        let lm2 = unsafe { _mm_loadu_si128(row.as_ptr().add(x - 2) as *const __m128i) };
        let lm1 = unsafe { _mm_loadu_si128(row.as_ptr().add(x - 1) as *const __m128i) };
        let c = unsafe { _mm_loadu_si128(row.as_ptr().add(x) as *const __m128i) };
        let rp1 = unsafe { _mm_loadu_si128(row.as_ptr().add(x + 1) as *const __m128i) };
        let rp2 = unsafe { _mm_loadu_si128(row.as_ptr().add(x + 2) as *const __m128i) };
        let lm2 = _mm256_cvtepu8_epi16(lm2);
        let lm1 = _mm256_cvtepu8_epi16(lm1);
        let c = _mm256_cvtepu8_epi16(c);
        let rp1 = _mm256_cvtepu8_epi16(rp1);
        let rp2 = _mm256_cvtepu8_epi16(rp2);
        let value = _mm256_add_epi16(
            _mm256_add_epi16(lm2, rp2),
            _mm256_add_epi16(
                _mm256_slli_epi16(_mm256_add_epi16(lm1, rp1), 2),
                _mm256_add_epi16(_mm256_slli_epi16(c, 2), _mm256_slli_epi16(c, 1)),
            ),
        );
        unsafe { _mm256_storeu_si256(out.as_mut_ptr().add(x) as *mut __m256i, value) };
        x += 16;
    }
    while x < width - 2 {
        out[x] = u16::from(row[x - 2])
            + 4 * u16::from(row[x - 1])
            + 6 * u16::from(row[x])
            + 4 * u16::from(row[x + 1])
            + u16::from(row[x + 2]);
        x += 1;
    }
    out[width - 2] = u16::from(row[width.saturating_sub(4)])
        + 4 * u16::from(row[width - 3])
        + 6 * u16::from(row[width - 2])
        + 5 * u16::from(row[width - 1]);
    out[width - 1] =
        u16::from(row[width - 3]) + 4 * u16::from(row[width - 2]) + 11 * u16::from(row[width - 1]);
}

#[target_feature(enable = "sse2")]
unsafe fn horizontal_row_u8_radius2_sse2(row: &[u8], out: &mut [u16]) {
    let width = row.len();
    if width == 0 {
        return;
    }
    if width == 1 {
        out[0] = 16 * u16::from(row[0]);
        return;
    }
    if width == 2 {
        out[0] = 11 * u16::from(row[0]) + 5 * u16::from(row[1]);
        out[1] = 5 * u16::from(row[0]) + 11 * u16::from(row[1]);
        return;
    }
    out[0] = 11 * u16::from(row[0]) + 4 * u16::from(row[1]) + u16::from(row[2]);
    out[1] = 5 * u16::from(row[0])
        + 6 * u16::from(row[1])
        + 4 * u16::from(row[2])
        + u16::from(row[3.min(width - 1)]);
    let zero = _mm_setzero_si128();
    let mut x = 2usize;
    while x + 10 <= width {
        let lm2 = unsafe { _mm_loadl_epi64(row.as_ptr().add(x - 2) as *const __m128i) };
        let lm1 = unsafe { _mm_loadl_epi64(row.as_ptr().add(x - 1) as *const __m128i) };
        let c = unsafe { _mm_loadl_epi64(row.as_ptr().add(x) as *const __m128i) };
        let rp1 = unsafe { _mm_loadl_epi64(row.as_ptr().add(x + 1) as *const __m128i) };
        let rp2 = unsafe { _mm_loadl_epi64(row.as_ptr().add(x + 2) as *const __m128i) };
        let lm2 = _mm_unpacklo_epi8(lm2, zero);
        let lm1 = _mm_unpacklo_epi8(lm1, zero);
        let c = _mm_unpacklo_epi8(c, zero);
        let rp1 = _mm_unpacklo_epi8(rp1, zero);
        let rp2 = _mm_unpacklo_epi8(rp2, zero);
        let value = _mm_add_epi16(
            _mm_add_epi16(lm2, rp2),
            _mm_add_epi16(
                _mm_slli_epi16(_mm_add_epi16(lm1, rp1), 2),
                _mm_add_epi16(_mm_slli_epi16(c, 2), _mm_slli_epi16(c, 1)),
            ),
        );
        unsafe { _mm_storeu_si128(out.as_mut_ptr().add(x) as *mut __m128i, value) };
        x += 8;
    }
    while x < width - 2 {
        out[x] = u16::from(row[x - 2])
            + 4 * u16::from(row[x - 1])
            + 6 * u16::from(row[x])
            + 4 * u16::from(row[x + 1])
            + u16::from(row[x + 2]);
        x += 1;
    }
    out[width - 2] = u16::from(row[width.saturating_sub(4)])
        + 4 * u16::from(row[width - 3])
        + 6 * u16::from(row[width - 2])
        + 5 * u16::from(row[width - 1]);
    out[width - 1] =
        u16::from(row[width - 3]) + 4 * u16::from(row[width - 2]) + 11 * u16::from(row[width - 1]);
}

pub(crate) fn dog_combine_1_2_clamp_row(
    s0: &[u16],
    s1: &[u16],
    s2: &[u16],
    l0: &[u16],
    l1: &[u16],
    l2: &[u16],
    l3: &[u16],
    l4: &[u16],
    dst: &mut [u8],
) -> usize {
    let len = dst
        .len()
        .min(s0.len())
        .min(s1.len())
        .min(s2.len())
        .min(l0.len())
        .min(l1.len())
        .min(l2.len())
        .min(l3.len())
        .min(l4.len());
    if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) {
        return unsafe {
            dog_combine_1_2_clamp_row_avx2(s0, s1, s2, l0, l1, l2, l3, l4, &mut dst[..len])
        };
    }
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 0;
    }
    unsafe { dog_combine_1_2_clamp_row_sse2(s0, s1, s2, l0, l1, l2, l3, l4, &mut dst[..len]) }
}

#[target_feature(enable = "avx2")]
unsafe fn dog_combine_1_2_clamp_row_avx2(
    s0: &[u16],
    s1: &[u16],
    s2: &[u16],
    l0: &[u16],
    l1: &[u16],
    l2: &[u16],
    l3: &[u16],
    l4: &[u16],
    dst: &mut [u8],
) -> usize {
    let len = dst.len();
    let round_small = _mm256_set1_epi16(8);
    let round_large = _mm256_set1_epi16(128);
    let mut x = 0usize;
    while x + 16 <= len {
        let sv0 = unsafe { _mm256_loadu_si256(s0.as_ptr().add(x) as *const __m256i) };
        let sv1 = unsafe { _mm256_loadu_si256(s1.as_ptr().add(x) as *const __m256i) };
        let sv2 = unsafe { _mm256_loadu_si256(s2.as_ptr().add(x) as *const __m256i) };
        let small = _mm256_srli_epi16(
            _mm256_add_epi16(
                _mm256_add_epi16(sv0, sv2),
                _mm256_add_epi16(_mm256_slli_epi16(sv1, 1), round_small),
            ),
            4,
        );

        let lv0 = unsafe { _mm256_loadu_si256(l0.as_ptr().add(x) as *const __m256i) };
        let lv1 = unsafe { _mm256_loadu_si256(l1.as_ptr().add(x) as *const __m256i) };
        let lv2 = unsafe { _mm256_loadu_si256(l2.as_ptr().add(x) as *const __m256i) };
        let lv3 = unsafe { _mm256_loadu_si256(l3.as_ptr().add(x) as *const __m256i) };
        let lv4 = unsafe { _mm256_loadu_si256(l4.as_ptr().add(x) as *const __m256i) };
        let large = _mm256_srli_epi16(
            _mm256_add_epi16(
                _mm256_add_epi16(lv0, lv4),
                _mm256_add_epi16(
                    _mm256_add_epi16(
                        _mm256_slli_epi16(_mm256_add_epi16(lv1, lv3), 2),
                        round_large,
                    ),
                    _mm256_add_epi16(_mm256_slli_epi16(lv2, 2), _mm256_slli_epi16(lv2, 1)),
                ),
            ),
            8,
        );

        let small_gt = _mm256_cmpgt_epi16(small, large);
        let diff_a = _mm256_sub_epi16(small, large);
        let diff_b = _mm256_sub_epi16(large, small);
        let diff = _mm256_add_epi16(
            _mm256_and_si256(small_gt, diff_a),
            _mm256_andnot_si256(small_gt, diff_b),
        );
        let lo = _mm256_castsi256_si128(diff);
        let hi = _mm256_extracti128_si256::<1>(diff);
        let packed = _mm_packus_epi16(lo, hi);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, packed) };
        x += 16;
    }
    while x < len {
        let small = (s0[x] + 2 * s1[x] + s2[x] + 8) >> 4;
        let large = (l0[x] + 4 * l1[x] + 6 * l2[x] + 4 * l3[x] + l4[x] + 128) >> 8;
        dst[x] = small.abs_diff(large) as u8;
        x += 1;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn dog_combine_1_2_clamp_row_sse2(
    s0: &[u16],
    s1: &[u16],
    s2: &[u16],
    l0: &[u16],
    l1: &[u16],
    l2: &[u16],
    l3: &[u16],
    l4: &[u16],
    dst: &mut [u8],
) -> usize {
    let len = dst.len();
    let round_small = _mm_set1_epi16(8);
    let round_large = _mm_set1_epi16(128);
    let zero = _mm_setzero_si128();
    let mut x = 0usize;
    while x + 8 <= len {
        let sv0 = unsafe { _mm_loadu_si128(s0.as_ptr().add(x) as *const __m128i) };
        let sv1 = unsafe { _mm_loadu_si128(s1.as_ptr().add(x) as *const __m128i) };
        let sv2 = unsafe { _mm_loadu_si128(s2.as_ptr().add(x) as *const __m128i) };
        let small = _mm_srli_epi16(
            _mm_add_epi16(
                _mm_add_epi16(sv0, sv2),
                _mm_add_epi16(_mm_slli_epi16(sv1, 1), round_small),
            ),
            4,
        );

        let lv0 = unsafe { _mm_loadu_si128(l0.as_ptr().add(x) as *const __m128i) };
        let lv1 = unsafe { _mm_loadu_si128(l1.as_ptr().add(x) as *const __m128i) };
        let lv2 = unsafe { _mm_loadu_si128(l2.as_ptr().add(x) as *const __m128i) };
        let lv3 = unsafe { _mm_loadu_si128(l3.as_ptr().add(x) as *const __m128i) };
        let lv4 = unsafe { _mm_loadu_si128(l4.as_ptr().add(x) as *const __m128i) };
        let large = _mm_srli_epi16(
            _mm_add_epi16(
                _mm_add_epi16(lv0, lv4),
                _mm_add_epi16(
                    _mm_add_epi16(_mm_slli_epi16(_mm_add_epi16(lv1, lv3), 2), round_large),
                    _mm_add_epi16(_mm_slli_epi16(lv2, 2), _mm_slli_epi16(lv2, 1)),
                ),
            ),
            8,
        );

        let small_gt = _mm_cmpgt_epi16(small, large);
        let diff_a = _mm_sub_epi16(small, large);
        let diff_b = _mm_sub_epi16(large, small);
        let diff = _mm_add_epi16(
            _mm_and_si128(small_gt, diff_a),
            _mm_andnot_si128(small_gt, diff_b),
        );
        let packed = _mm_packus_epi16(diff, zero);
        unsafe { _mm_storel_epi64(dst.as_mut_ptr().add(x) as *mut __m128i, packed) };
        x += 8;
    }
    x
}
