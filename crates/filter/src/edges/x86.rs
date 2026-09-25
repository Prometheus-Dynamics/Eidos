#![allow(unsafe_code)]

#[cfg(target_arch = "x86")]
use std::arch::x86::{
    __m128i, __m256i, _mm_add_epi8, _mm_add_epi16, _mm_and_si128, _mm_andnot_si128, _mm_cmpeq_epi8,
    _mm_cmpgt_epi16, _mm_loadl_epi64, _mm_loadu_si128, _mm_max_epu8, _mm_or_si128,
    _mm_packus_epi16, _mm_set1_epi8, _mm_set1_epi16, _mm_setr_epi8, _mm_setzero_si128,
    _mm_shuffle_epi8, _mm_slli_epi16, _mm_srli_epi16, _mm_storel_epi64, _mm_storeu_si128,
    _mm_sub_epi16, _mm_unpacklo_epi8, _mm_xor_si128, _mm256_add_epi16, _mm256_and_si256,
    _mm256_andnot_si256, _mm256_castsi256_si128, _mm256_cmpgt_epi16, _mm256_cvtepu8_epi16,
    _mm256_extracti128_si256, _mm256_loadu_si256, _mm256_set1_epi16, _mm256_slli_epi16,
    _mm256_srli_epi16, _mm256_storeu_si256, _mm256_sub_epi16,
};
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::{
    __m128i, __m256i, _mm_add_epi8, _mm_add_epi16, _mm_and_si128, _mm_andnot_si128, _mm_cmpeq_epi8,
    _mm_cmpgt_epi16, _mm_loadl_epi64, _mm_loadu_si128, _mm_max_epu8, _mm_or_si128,
    _mm_packus_epi16, _mm_set1_epi8, _mm_set1_epi16, _mm_setr_epi8, _mm_setzero_si128,
    _mm_shuffle_epi8, _mm_slli_epi16, _mm_srli_epi16, _mm_storel_epi64, _mm_storeu_si128,
    _mm_sub_epi16, _mm_unpacklo_epi8, _mm_xor_si128, _mm256_add_epi16, _mm256_and_si256,
    _mm256_andnot_si256, _mm256_castsi256_si128, _mm256_cmpgt_epi16, _mm256_cvtepu8_epi16,
    _mm256_extracti128_si256, _mm256_loadu_si256, _mm256_set1_epi16, _mm256_slli_epi16,
    _mm256_srli_epi16, _mm256_storeu_si256, _mm256_sub_epi16,
};

pub(crate) fn non_max_suppression_interior_row(
    prev: &[u8],
    curr: &[u8],
    next: &[u8],
    orientation: &[u8],
    dst: &mut [u8],
    threshold: u8,
) -> usize {
    let len = prev
        .len()
        .min(curr.len())
        .min(next.len())
        .min(orientation.len())
        .min(dst.len());
    if len < 18 || !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Ssse3) {
        return 1;
    }
    unsafe { non_max_suppression_interior_row_ssse3(prev, curr, next, orientation, dst, threshold) }
}

#[target_feature(enable = "ssse3")]
unsafe fn non_max_suppression_interior_row_ssse3(
    prev: &[u8],
    curr: &[u8],
    next: &[u8],
    orientation: &[u8],
    dst: &mut [u8],
    threshold: u8,
) -> usize {
    let len = prev
        .len()
        .min(curr.len())
        .min(next.len())
        .min(orientation.len())
        .min(dst.len());
    let sector_lut = _mm_setr_epi8(0, 0, 1, 1, 2, 2, 3, 3, 0, 0, 1, 1, 2, 2, 3, 3);
    let low_nibble = _mm_set1_epi8(0x0f);
    let add_round = _mm_set1_epi8(16);
    let threshold_v = _mm_set1_epi8(threshold as i8);
    let zero = _mm_setzero_si128();
    let ones = _mm_cmpeq_epi8(zero, zero);
    let sector0_v = _mm_setzero_si128();
    let sector1_v = _mm_set1_epi8(1);
    let sector2_v = _mm_set1_epi8(2);

    let mut x = 1usize;
    while x + 16 < len {
        let value = unsafe { _mm_loadu_si128(curr.as_ptr().add(x) as *const __m128i) };
        let ori = unsafe { _mm_loadu_si128(orientation.as_ptr().add(x) as *const __m128i) };
        let shifted = _mm_add_epi8(ori, add_round);
        let nibble = _mm_and_si128(_mm_srli_epi16(shifted, 4), low_nibble);
        let sector = _mm_shuffle_epi8(sector_lut, nibble);

        let left = unsafe { _mm_loadu_si128(curr.as_ptr().add(x - 1) as *const __m128i) };
        let right = unsafe { _mm_loadu_si128(curr.as_ptr().add(x + 1) as *const __m128i) };
        let up_left = unsafe { _mm_loadu_si128(prev.as_ptr().add(x - 1) as *const __m128i) };
        let up = unsafe { _mm_loadu_si128(prev.as_ptr().add(x) as *const __m128i) };
        let up_right = unsafe { _mm_loadu_si128(prev.as_ptr().add(x + 1) as *const __m128i) };
        let down_left = unsafe { _mm_loadu_si128(next.as_ptr().add(x - 1) as *const __m128i) };
        let down = unsafe { _mm_loadu_si128(next.as_ptr().add(x) as *const __m128i) };
        let down_right = unsafe { _mm_loadu_si128(next.as_ptr().add(x + 1) as *const __m128i) };

        let mask0 = _mm_cmpeq_epi8(sector, sector0_v);
        let mask1 = _mm_cmpeq_epi8(sector, sector1_v);
        let mask2 = _mm_cmpeq_epi8(sector, sector2_v);
        let mask012 = _mm_or_si128(_mm_or_si128(mask0, mask1), mask2);
        let mask3 = _mm_andnot_si128(mask012, ones);

        let n0 = _mm_or_si128(
            _mm_or_si128(_mm_and_si128(mask0, left), _mm_and_si128(mask1, up_right)),
            _mm_or_si128(_mm_and_si128(mask2, up), _mm_and_si128(mask3, up_left)),
        );
        let n1 = _mm_or_si128(
            _mm_or_si128(_mm_and_si128(mask0, right), _mm_and_si128(mask1, down_left)),
            _mm_or_si128(_mm_and_si128(mask2, down), _mm_and_si128(mask3, down_right)),
        );
        let ge_threshold = _mm_cmpeq_epi8(_mm_max_epu8(value, threshold_v), value);
        let ge_n0 = _mm_cmpeq_epi8(_mm_max_epu8(value, n0), value);
        let ge_n1 = _mm_cmpeq_epi8(_mm_max_epu8(value, n1), value);
        let keep = _mm_and_si128(ge_threshold, _mm_and_si128(ge_n0, ge_n1));
        unsafe {
            _mm_storeu_si128(
                dst.as_mut_ptr().add(x) as *mut __m128i,
                _mm_and_si128(value, keep),
            );
        }
        x += 16;
    }
    x
}

pub(crate) fn laplacian_clamp_row(row0: &[u8], row1: &[u8], row2: &[u8], dst: &mut [u8]) -> usize {
    let len = row0.len().min(row1.len()).min(row2.len()).min(dst.len());
    if len < 10 || !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 1;
    }
    unsafe { laplacian_clamp_row_sse2(row0, row1, row2, &mut dst[..len]) }
}

pub(crate) fn cross_sharpen_clamp_row(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    dst: &mut [u8],
    offset: i32,
) -> usize {
    let len = row0.len().min(row1.len()).min(row2.len()).min(dst.len());
    if len < 10
        || !(-31_747..=31_492).contains(&offset)
        || !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2)
    {
        return len.min(1);
    }
    unsafe { cross_sharpen_clamp_row_sse2(row0, row1, row2, &mut dst[..len], offset as i16) }
}

#[target_feature(enable = "sse2")]
unsafe fn cross_sharpen_clamp_row_sse2(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    dst: &mut [u8],
    offset: i16,
) -> usize {
    let len = dst.len();
    let offset = _mm_set1_epi16(offset);
    let zero = _mm_setzero_si128();
    let mut x = 1usize;
    while x + 8 < len {
        let top = unsafe { load_u8x8_as_i16(row0.as_ptr().add(x)) };
        let left = unsafe { load_u8x8_as_i16(row1.as_ptr().add(x - 1)) };
        let center = unsafe { load_u8x8_as_i16(row1.as_ptr().add(x)) };
        let right = unsafe { load_u8x8_as_i16(row1.as_ptr().add(x + 1)) };
        let bottom = unsafe { load_u8x8_as_i16(row2.as_ptr().add(x)) };
        let center5 = _mm_add_epi16(_mm_slli_epi16(center, 2), center);
        let neighbors = _mm_add_epi16(_mm_add_epi16(top, bottom), _mm_add_epi16(left, right));
        let sharpened = _mm_add_epi16(_mm_sub_epi16(center5, neighbors), offset);
        let packed = _mm_packus_epi16(sharpened, zero);
        unsafe { _mm_storel_epi64(dst.as_mut_ptr().add(x) as *mut __m128i, packed) };
        x += 8;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn laplacian_clamp_row_sse2(row0: &[u8], row1: &[u8], row2: &[u8], dst: &mut [u8]) -> usize {
    let len = row0.len().min(row1.len()).min(row2.len()).min(dst.len());
    let zero = _mm_setzero_si128();
    let mut x = 1usize;
    while x + 8 < len {
        let up = unsafe { load_u8x8_as_i16(row0.as_ptr().add(x)) };
        let center = unsafe { load_u8x8_as_i16(row1.as_ptr().add(x)) };
        let down = unsafe { load_u8x8_as_i16(row2.as_ptr().add(x)) };
        let left = unsafe { load_u8x8_as_i16(row1.as_ptr().add(x - 1)) };
        let right = unsafe { load_u8x8_as_i16(row1.as_ptr().add(x + 1)) };
        let neighbors = _mm_add_epi16(_mm_add_epi16(up, down), _mm_add_epi16(left, right));
        let response = _mm_sub_epi16(_mm_slli_epi16(center, 2), neighbors);
        let magnitude = unsafe { abs_i16(response, zero) };
        let packed = _mm_packus_epi16(magnitude, zero);
        unsafe { _mm_storel_epi64(dst.as_mut_ptr().add(x) as *mut __m128i, packed) };
        x += 8;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn load_u8x8_as_i16(ptr: *const u8) -> __m128i {
    let bytes = unsafe { _mm_loadl_epi64(ptr as *const __m128i) };
    _mm_unpacklo_epi8(bytes, _mm_setzero_si128())
}

#[target_feature(enable = "sse2")]
unsafe fn abs_i16(value: __m128i, zero: __m128i) -> __m128i {
    let mask = _mm_cmpgt_epi16(zero, value);
    _mm_sub_epi16(_mm_xor_si128(value, mask), mask)
}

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

#[cfg(test)]
mod tests {
    use super::*;

    fn row(width: usize) -> Vec<u8> {
        (0..width)
            .map(|x| ((x * 29 + x / 5 * 17 + 3) & 0xff) as u8)
            .collect()
    }

    fn radius1(row: &[u8], x: usize) -> u16 {
        let width = row.len();
        if width == 1 {
            return 4 * u16::from(row[0]);
        }
        if x == 0 {
            return 3 * u16::from(row[0]) + u16::from(row[1]);
        }
        if x + 1 == width {
            return u16::from(row[width - 2]) + 3 * u16::from(row[width - 1]);
        }
        u16::from(row[x - 1]) + 2 * u16::from(row[x]) + u16::from(row[x + 1])
    }

    fn radius2(row: &[u8], x: usize) -> u16 {
        let width = row.len();
        if width == 1 {
            return 16 * u16::from(row[0]);
        }
        let xm2 = x.saturating_sub(2);
        let xm1 = x.saturating_sub(1);
        let xp1 = (x + 1).min(width - 1);
        let xp2 = (x + 2).min(width - 1);
        u16::from(row[xm2])
            + 4 * u16::from(row[xm1])
            + 6 * u16::from(row[x])
            + 4 * u16::from(row[xp1])
            + u16::from(row[xp2])
    }

    fn laplacian(row0: &[u8], row1: &[u8], row2: &[u8], x: usize) -> u8 {
        let width = row1.len();
        let left = x.saturating_sub(1);
        let right = (x + 1).min(width - 1);
        let response = 4 * i16::from(row1[x])
            - i16::from(row0[x])
            - i16::from(row2[x])
            - i16::from(row1[left])
            - i16::from(row1[right]);
        response.unsigned_abs().min(255) as u8
    }

    #[test]
    fn x86_laplacian_row_matches_scalar_tail_widths() {
        if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
            return;
        }
        for width in [0, 1, 2, 3, 7, 8, 9, 15, 16, 17, 31, 32, 33, 65] {
            let row0 = row(width);
            let row1: Vec<u8> = (0..width)
                .map(|x| ((x * 13 + x / 3 * 11 + 19) & 0xff) as u8)
                .collect();
            let row2: Vec<u8> = (0..width)
                .map(|x| ((x * 7 + x / 2 * 23 + 31) & 0xff) as u8)
                .collect();
            let mut actual = vec![0; width];
            if width > 0 {
                actual[0] = laplacian(&row0, &row1, &row2, 0);
            }
            let mut x = laplacian_clamp_row(&row0, &row1, &row2, &mut actual);
            while x < width.saturating_sub(1) {
                actual[x] = laplacian(&row0, &row1, &row2, x);
                x += 1;
            }
            if width > 1 {
                actual[width - 1] = laplacian(&row0, &row1, &row2, width - 1);
            }
            let expected: Vec<u8> = (0..width)
                .map(|x| laplacian(&row0, &row1, &row2, x))
                .collect();
            assert_eq!(actual, expected, "width {width}");
        }
    }

    #[test]
    fn x86_horizontal_radius1_radius2_rows_match_scalar_tail_widths() {
        if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
            return;
        }
        for width in [0, 1, 2, 3, 7, 8, 9, 15, 16, 17, 31, 32, 33, 65] {
            let row = row(width);
            let mut actual_r1 = vec![0; width];
            let mut actual_r2 = vec![0; width];
            assert!(horizontal_rows_u8_radius1_radius2(
                &row,
                &mut actual_r1,
                &mut actual_r2
            ));
            let expected_r1: Vec<u16> = (0..width).map(|x| radius1(&row, x)).collect();
            let expected_r2: Vec<u16> = (0..width).map(|x| radius2(&row, x)).collect();
            assert_eq!(actual_r1, expected_r1, "radius1 width {width}");
            assert_eq!(actual_r2, expected_r2, "radius2 width {width}");
        }
    }

    #[test]
    fn x86_horizontal_radius2_row_matches_scalar_tail_widths() {
        if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
            return;
        }
        for width in [0, 1, 2, 3, 7, 8, 9, 15, 16, 17, 31, 32, 33, 65] {
            let row = row(width);
            let mut actual = vec![0; width];
            assert!(horizontal_row_u8_radius2(&row, &mut actual));
            let expected: Vec<u16> = (0..width).map(|x| radius2(&row, x)).collect();
            assert_eq!(actual, expected, "width {width}");
        }
    }

    #[test]
    fn x86_dog_combine_row_matches_scalar_tail_widths() {
        if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
            return;
        }
        for width in [0, 1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33, 65] {
            let s0: Vec<u16> = (0..width).map(|x| ((x * 3 + 5) & 0xff) as u16).collect();
            let s1: Vec<u16> = (0..width).map(|x| ((x * 7 + 9) & 0xff) as u16).collect();
            let s2: Vec<u16> = (0..width).map(|x| ((x * 11 + 13) & 0xff) as u16).collect();
            let l0: Vec<u16> = (0..width).map(|x| ((x * 17 + 3) & 0xff) as u16).collect();
            let l1: Vec<u16> = (0..width).map(|x| ((x * 19 + 7) & 0xff) as u16).collect();
            let l2: Vec<u16> = (0..width).map(|x| ((x * 23 + 11) & 0xff) as u16).collect();
            let l3: Vec<u16> = (0..width).map(|x| ((x * 29 + 15) & 0xff) as u16).collect();
            let l4: Vec<u16> = (0..width).map(|x| ((x * 31 + 21) & 0xff) as u16).collect();
            let mut actual = vec![0; width];
            assert_eq!(
                dog_combine_1_2_clamp_row(&s0, &s1, &s2, &l0, &l1, &l2, &l3, &l4, &mut actual),
                width
            );
            let expected: Vec<u8> = (0..width)
                .map(|x| {
                    let small = (s0[x] + 2 * s1[x] + s2[x] + 8) >> 4;
                    let large = (l0[x] + 4 * l1[x] + 6 * l2[x] + 4 * l3[x] + l4[x] + 128) >> 8;
                    small.abs_diff(large) as u8
                })
                .collect();
            assert_eq!(actual, expected, "width {width}");
        }
    }
}
