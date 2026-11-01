#![allow(unsafe_code)]

#[cfg(target_arch = "x86")]
use core::arch::x86::{
    __m128i, __m256i, _mm_add_epi16, _mm_and_si128, _mm_loadu_si128, _mm_mulhi_epu16,
    _mm_packus_epi16, _mm_set1_epi16, _mm_setzero_si128, _mm_slli_epi16, _mm_srli_epi16,
    _mm_storel_epi64, _mm_storeu_si128, _mm_unpackhi_epi8, _mm_unpacklo_epi8, _mm256_add_epi16,
    _mm256_castsi256_si128, _mm256_cvtepu8_epi16, _mm256_extracti128_si256, _mm256_loadu_si256,
    _mm256_set1_epi16, _mm256_slli_epi16, _mm256_srli_epi16, _mm256_storeu_si256,
};
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::{
    __m128i, __m256i, _mm_add_epi16, _mm_and_si128, _mm_loadu_si128, _mm_mulhi_epu16,
    _mm_packus_epi16, _mm_set1_epi16, _mm_setzero_si128, _mm_slli_epi16, _mm_srli_epi16,
    _mm_storel_epi64, _mm_storeu_si128, _mm_unpackhi_epi8, _mm_unpacklo_epi8, _mm256_add_epi16,
    _mm256_castsi256_si128, _mm256_cvtepu8_epi16, _mm256_extracti128_si256, _mm256_loadu_si256,
    _mm256_set1_epi16, _mm256_slli_epi16, _mm256_srli_epi16, _mm256_storeu_si256,
};

pub(crate) fn horizontal_3tap_native_row(data: &[u8], width: usize, out: &mut [u16]) -> bool {
    if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) {
        let len = width.min(data.len()).min(out.len());
        unsafe { horizontal_3tap_native_row_avx2(&data[..len], out) };
        return true;
    }
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return false;
    }
    let len = width.min(data.len()).min(out.len());
    unsafe { horizontal_3tap_native_row_sse2(&data[..len], out) };
    true
}

pub(crate) fn box_3tap_horizontal_row_u16(data: &[u8], width: usize, out: &mut [u16]) -> bool {
    if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) {
        let len = width.min(data.len()).min(out.len());
        unsafe { box_3tap_horizontal_row_u16_avx2(&data[..len], out) };
        return true;
    }
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return false;
    }
    let len = width.min(data.len()).min(out.len());
    unsafe { box_3tap_horizontal_row_u16_sse2(&data[..len], out) };
    true
}

pub(crate) fn horizontal_3tap_yuyv_row(data: &[u8], width: usize, out: &mut [u16]) -> bool {
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return false;
    }
    let len = width.min(data.len() / 2).min(out.len());
    unsafe { horizontal_3tap_yuyv_row_sse2(&data[..len * 2], &mut out[..len]) };
    true
}

/// The backend that wrote the row, or `None` without SSE2.
pub(crate) fn gaussian_3tap_vertical_row_u16(
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    dst: &mut [u8],
    width: usize,
) -> Option<eidos_core::CvBackendKind> {
    if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) {
        let len = width
            .min(row0.len())
            .min(row1.len())
            .min(row2.len())
            .min(dst.len());
        unsafe {
            gaussian_3tap_vertical_row_u16_avx2(&row0[..len], &row1[..len], &row2[..len], dst)
        };
        return Some(eidos_core::CvBackendKind::X86Avx2);
    }
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return None;
    }
    let len = width
        .min(row0.len())
        .min(row1.len())
        .min(row2.len())
        .min(dst.len());
    unsafe { gaussian_3tap_vertical_row_u16_sse2(&row0[..len], &row1[..len], &row2[..len], dst) };
    Some(eidos_core::CvBackendKind::X86Sse2)
}

#[target_feature(enable = "avx2")]
unsafe fn horizontal_3tap_native_row_avx2(data: &[u8], out: &mut [u16]) {
    let width = data.len();
    if width == 0 {
        return;
    }
    if width == 1 {
        out[0] = 4 * u16::from(data[0]);
        return;
    }

    out[0] = 3 * u16::from(data[0]) + u16::from(data[1]);
    let mut x = 1usize;
    while x + 16 <= width.saturating_sub(1) {
        let left = unsafe { _mm_loadu_si128(data.as_ptr().add(x - 1) as *const __m128i) };
        let center = unsafe { _mm_loadu_si128(data.as_ptr().add(x) as *const __m128i) };
        let right = unsafe { _mm_loadu_si128(data.as_ptr().add(x + 1) as *const __m128i) };
        let sum = _mm256_add_epi16(
            _mm256_add_epi16(_mm256_cvtepu8_epi16(left), _mm256_cvtepu8_epi16(right)),
            _mm256_slli_epi16(_mm256_cvtepu8_epi16(center), 1),
        );
        unsafe { _mm256_storeu_si256(out.as_mut_ptr().add(x) as *mut __m256i, sum) };
        x += 16;
    }
    while x < width - 1 {
        out[x] = u16::from(data[x - 1]) + 2 * u16::from(data[x]) + u16::from(data[x + 1]);
        x += 1;
    }
    out[width - 1] = u16::from(data[width - 2]) + 3 * u16::from(data[width - 1]);
}

#[target_feature(enable = "sse2")]
unsafe fn horizontal_3tap_native_row_sse2(data: &[u8], out: &mut [u16]) {
    let width = data.len();
    if width == 0 {
        return;
    }
    if width == 1 {
        out[0] = 4 * u16::from(data[0]);
        return;
    }

    out[0] = 3 * u16::from(data[0]) + u16::from(data[1]);
    let zero = _mm_setzero_si128();
    let mut x = 1usize;
    while x + 16 <= width.saturating_sub(1) {
        let left = unsafe { _mm_loadu_si128(data.as_ptr().add(x - 1) as *const __m128i) };
        let center = unsafe { _mm_loadu_si128(data.as_ptr().add(x) as *const __m128i) };
        let right = unsafe { _mm_loadu_si128(data.as_ptr().add(x + 1) as *const __m128i) };
        let lo = _mm_add_epi16(
            _mm_add_epi16(
                _mm_unpacklo_epi8(left, zero),
                _mm_unpacklo_epi8(right, zero),
            ),
            _mm_slli_epi16(_mm_unpacklo_epi8(center, zero), 1),
        );
        let hi = _mm_add_epi16(
            _mm_add_epi16(
                _mm_unpackhi_epi8(left, zero),
                _mm_unpackhi_epi8(right, zero),
            ),
            _mm_slli_epi16(_mm_unpackhi_epi8(center, zero), 1),
        );
        unsafe {
            _mm_storeu_si128(out.as_mut_ptr().add(x) as *mut __m128i, lo);
            _mm_storeu_si128(out.as_mut_ptr().add(x + 8) as *mut __m128i, hi);
        }
        x += 16;
    }
    while x < width - 1 {
        out[x] = u16::from(data[x - 1]) + 2 * u16::from(data[x]) + u16::from(data[x + 1]);
        x += 1;
    }
    out[width - 1] = u16::from(data[width - 2]) + 3 * u16::from(data[width - 1]);
}

#[target_feature(enable = "avx2")]
unsafe fn box_3tap_horizontal_row_u16_avx2(data: &[u8], out: &mut [u16]) {
    let width = data.len();
    if width == 0 {
        return;
    }
    if width == 1 {
        out[0] = 3 * u16::from(data[0]);
        return;
    }

    out[0] = 2 * u16::from(data[0]) + u16::from(data[1]);
    let mut x = 1usize;
    while x + 16 <= width.saturating_sub(1) {
        let left = unsafe { _mm_loadu_si128(data.as_ptr().add(x - 1) as *const __m128i) };
        let center = unsafe { _mm_loadu_si128(data.as_ptr().add(x) as *const __m128i) };
        let right = unsafe { _mm_loadu_si128(data.as_ptr().add(x + 1) as *const __m128i) };
        let sum = _mm256_add_epi16(
            _mm256_add_epi16(_mm256_cvtepu8_epi16(left), _mm256_cvtepu8_epi16(center)),
            _mm256_cvtepu8_epi16(right),
        );
        unsafe { _mm256_storeu_si256(out.as_mut_ptr().add(x) as *mut __m256i, sum) };
        x += 16;
    }
    while x < width - 1 {
        out[x] = u16::from(data[x - 1]) + u16::from(data[x]) + u16::from(data[x + 1]);
        x += 1;
    }
    out[width - 1] = u16::from(data[width - 2]) + 2 * u16::from(data[width - 1]);
}

#[target_feature(enable = "sse2")]
unsafe fn box_3tap_horizontal_row_u16_sse2(data: &[u8], out: &mut [u16]) {
    let width = data.len();
    if width == 0 {
        return;
    }
    if width == 1 {
        out[0] = 3 * u16::from(data[0]);
        return;
    }

    out[0] = 2 * u16::from(data[0]) + u16::from(data[1]);
    let zero = _mm_setzero_si128();
    let mut x = 1usize;
    while x + 16 <= width.saturating_sub(1) {
        let left = unsafe { _mm_loadu_si128(data.as_ptr().add(x - 1) as *const __m128i) };
        let center = unsafe { _mm_loadu_si128(data.as_ptr().add(x) as *const __m128i) };
        let right = unsafe { _mm_loadu_si128(data.as_ptr().add(x + 1) as *const __m128i) };
        let lo = _mm_add_epi16(
            _mm_add_epi16(
                _mm_unpacklo_epi8(left, zero),
                _mm_unpacklo_epi8(center, zero),
            ),
            _mm_unpacklo_epi8(right, zero),
        );
        let hi = _mm_add_epi16(
            _mm_add_epi16(
                _mm_unpackhi_epi8(left, zero),
                _mm_unpackhi_epi8(center, zero),
            ),
            _mm_unpackhi_epi8(right, zero),
        );
        unsafe {
            _mm_storeu_si128(out.as_mut_ptr().add(x) as *mut __m128i, lo);
            _mm_storeu_si128(out.as_mut_ptr().add(x + 8) as *mut __m128i, hi);
        }
        x += 16;
    }
    while x < width - 1 {
        out[x] = u16::from(data[x - 1]) + u16::from(data[x]) + u16::from(data[x + 1]);
        x += 1;
    }
    out[width - 1] = u16::from(data[width - 2]) + 2 * u16::from(data[width - 1]);
}

#[target_feature(enable = "sse2")]
unsafe fn horizontal_3tap_yuyv_row_sse2(data: &[u8], out: &mut [u16]) {
    let width = out.len();
    if width == 0 {
        return;
    }
    if width == 1 {
        out[0] = 4 * u16::from(data[0]);
        return;
    }

    out[0] = 3 * u16::from(data[0]) + u16::from(data[2]);
    let mask = _mm_set1_epi16(0x00ff);
    let mut x = 1usize;
    while x + 9 <= width {
        let left = unsafe { _mm_loadu_si128(data.as_ptr().add((x - 1) * 2) as *const __m128i) };
        let center = unsafe { _mm_loadu_si128(data.as_ptr().add(x * 2) as *const __m128i) };
        let right = unsafe { _mm_loadu_si128(data.as_ptr().add((x + 1) * 2) as *const __m128i) };
        let left = _mm_and_si128(left, mask);
        let center = _mm_and_si128(center, mask);
        let right = _mm_and_si128(right, mask);
        let sum = _mm_add_epi16(_mm_add_epi16(left, right), _mm_slli_epi16(center, 1));
        unsafe { _mm_storeu_si128(out.as_mut_ptr().add(x) as *mut __m128i, sum) };
        x += 8;
    }
    while x < width - 1 {
        let offset = x * 2;
        out[x] =
            u16::from(data[offset - 2]) + 2 * u16::from(data[offset]) + u16::from(data[offset + 2]);
        x += 1;
    }
    let last = (width - 1) * 2;
    out[width - 1] = u16::from(data[last - 2]) + 3 * u16::from(data[last]);
}

#[target_feature(enable = "avx2")]
unsafe fn gaussian_3tap_vertical_row_u16_avx2(
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    dst: &mut [u8],
) {
    let len = dst.len();
    let round = _mm256_set1_epi16(8);
    let mut x = 0usize;
    while x + 16 <= len {
        let a = unsafe { _mm256_loadu_si256(row0.as_ptr().add(x) as *const __m256i) };
        let b = unsafe { _mm256_loadu_si256(row1.as_ptr().add(x) as *const __m256i) };
        let c = unsafe { _mm256_loadu_si256(row2.as_ptr().add(x) as *const __m256i) };
        let sum = _mm256_add_epi16(
            _mm256_add_epi16(a, c),
            _mm256_add_epi16(_mm256_slli_epi16(b, 1), round),
        );
        let blurred = _mm256_srli_epi16(sum, 4);
        let lo = _mm256_castsi256_si128(blurred);
        let hi = _mm256_extracti128_si256::<1>(blurred);
        let packed = _mm_packus_epi16(lo, hi);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, packed) };
        x += 16;
    }
    while x < len {
        let sum = row0[x] + 2 * row1[x] + row2[x];
        dst[x] = ((sum + 8) >> 4) as u8;
        x += 1;
    }
}

/// One output row of the 3x3 box blur's vertical pass: `(sum + 4) / 9` of
/// three horizontal sums, computed as `((sum + 4) * 7282) >> 16`, which is
/// exact for every rounded 3x3 box sum (0..=2299). The backend that wrote
/// the row, or `None` without SSE2.
pub(crate) fn box_3tap_vertical_row_u16(
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    dst: &mut [u8],
    width: usize,
) -> Option<eidos_core::CvBackendKind> {
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return None;
    }
    let len = width
        .min(row0.len())
        .min(row1.len())
        .min(row2.len())
        .min(dst.len());
    unsafe { box_3tap_vertical_row_u16_sse2(&row0[..len], &row1[..len], &row2[..len], dst) };
    Some(eidos_core::CvBackendKind::X86Sse2)
}

#[target_feature(enable = "sse2")]
unsafe fn box_3tap_vertical_row_u16_sse2(row0: &[u16], row1: &[u16], row2: &[u16], dst: &mut [u8]) {
    let len = dst.len();
    let zero = _mm_setzero_si128();
    let round = _mm_set1_epi16(4);
    // ceil(2^16 / 9); `mulhi` keeps the high half of each 16x16 product.
    let reciprocal = _mm_set1_epi16(7_282);
    let mut x = 0usize;
    while x + 8 <= len {
        let a = unsafe { _mm_loadu_si128(row0.as_ptr().add(x) as *const __m128i) };
        let b = unsafe { _mm_loadu_si128(row1.as_ptr().add(x) as *const __m128i) };
        let c = unsafe { _mm_loadu_si128(row2.as_ptr().add(x) as *const __m128i) };
        let sum = _mm_add_epi16(_mm_add_epi16(a, b), _mm_add_epi16(c, round));
        let divided = _mm_mulhi_epu16(sum, reciprocal);
        let packed = _mm_packus_epi16(divided, zero);
        unsafe { _mm_storel_epi64(dst.as_mut_ptr().add(x) as *mut __m128i, packed) };
        x += 8;
    }
    while x < len {
        dst[x] = (((row0[x] + row1[x] + row2[x] + 4) as u32 * 7_282) >> 16) as u8;
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn gaussian_3tap_vertical_row_u16_sse2(
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    dst: &mut [u8],
) {
    let len = dst.len();
    let zero = _mm_setzero_si128();
    let round = _mm_set1_epi16(8);
    let mut x = 0usize;
    while x + 8 <= len {
        let a = unsafe { _mm_loadu_si128(row0.as_ptr().add(x) as *const __m128i) };
        let b = unsafe { _mm_loadu_si128(row1.as_ptr().add(x) as *const __m128i) };
        let c = unsafe { _mm_loadu_si128(row2.as_ptr().add(x) as *const __m128i) };
        let sum = _mm_add_epi16(
            _mm_add_epi16(a, c),
            _mm_add_epi16(_mm_slli_epi16(b, 1), round),
        );
        let blurred = _mm_srli_epi16(sum, 4);
        let packed = _mm_packus_epi16(blurred, zero);
        unsafe { _mm_storel_epi64(dst.as_mut_ptr().add(x) as *mut __m128i, packed) };
        x += 8;
    }
    while x < len {
        let sum = row0[x] + 2 * row1[x] + row2[x];
        dst[x] = ((sum + 8) >> 4) as u8;
        x += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(width: usize) -> Vec<u8> {
        (0..width)
            .map(|x| ((x * 37 + x / 3 * 11 + 5) & 0xff) as u8)
            .collect()
    }

    fn horizontal_oracle(row: &[u8]) -> Vec<u16> {
        let width = row.len();
        let mut out = vec![0; width];
        if width == 0 {
            return out;
        }
        if width == 1 {
            out[0] = 4 * u16::from(row[0]);
            return out;
        }
        out[0] = 3 * u16::from(row[0]) + u16::from(row[1]);
        for x in 1..width - 1 {
            out[x] = u16::from(row[x - 1]) + 2 * u16::from(row[x]) + u16::from(row[x + 1]);
        }
        out[width - 1] = u16::from(row[width - 2]) + 3 * u16::from(row[width - 1]);
        out
    }

    fn box_horizontal_oracle(row: &[u8]) -> Vec<u16> {
        let width = row.len();
        let mut out = vec![0; width];
        if width == 0 {
            return out;
        }
        if width == 1 {
            out[0] = 3 * u16::from(row[0]);
            return out;
        }
        out[0] = 2 * u16::from(row[0]) + u16::from(row[1]);
        for x in 1..width - 1 {
            out[x] = u16::from(row[x - 1]) + u16::from(row[x]) + u16::from(row[x + 1]);
        }
        out[width - 1] = u16::from(row[width - 2]) + 2 * u16::from(row[width - 1]);
        out
    }

    #[test]
    fn x86_horizontal_3tap_native_row_matches_scalar_tail_widths() {
        if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
            return;
        }
        for width in [0, 1, 2, 3, 7, 8, 15, 16, 17, 31, 32, 33, 63] {
            let row = data(width);
            let mut actual = vec![0; width];
            assert!(horizontal_3tap_native_row(&row, width, &mut actual));
            assert_eq!(actual, horizontal_oracle(&row), "width {width}");
        }
    }

    #[test]
    fn x86_box_3tap_horizontal_row_matches_scalar_tail_widths() {
        if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
            return;
        }
        crate::accel::conform_all(
            &[
                ("eidos.filter.blur_box", daedalus_accel::Backend::X86Avx2),
                ("eidos.filter.blur_box", daedalus_accel::Backend::X86Sse2),
            ],
            || {
                for width in [0, 1, 2, 3, 7, 8, 15, 16, 17, 31, 32, 33, 63, 64, 65, 1920] {
                    let row = data(width);
                    let mut actual = vec![0; width];
                    assert!(box_3tap_horizontal_row_u16(&row, width, &mut actual));
                    assert_eq!(actual, box_horizontal_oracle(&row), "width {width}");
                }
            },
        );
    }

    #[test]
    fn x86_box_3tap_vertical_row_matches_scalar_tail_widths() {
        if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
            return;
        }
        for width in [0, 1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33, 65, 1281] {
            let row0: Vec<u16> = (0..width).map(|x| ((x * 97 + 11) % 766) as u16).collect();
            let row1: Vec<u16> = (0..width).map(|x| ((x * 131 + 3) % 766) as u16).collect();
            let row2: Vec<u16> = (0..width).map(|x| ((x * 193 + 17) % 766) as u16).collect();
            let mut actual = vec![0; width];
            assert!(box_3tap_vertical_row_u16(&row0, &row1, &row2, &mut actual, width).is_some());
            let expected: Vec<u8> = (0..width)
                .map(|x| ((row0[x] + row1[x] + row2[x] + 4) / 9) as u8)
                .collect();
            assert_eq!(actual, expected, "width {width}");
        }
    }

    #[test]
    fn x86_gaussian_3tap_vertical_row_matches_scalar_tail_widths() {
        if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
            return;
        }
        crate::accel::conform_all(
            &[
                (
                    "eidos.filter.blur_gaussian",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.filter.blur_gaussian",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                for width in [0, 1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33, 65] {
                    let row0: Vec<u16> = (0..width).map(|x| ((x * 3 + 7) & 0xff) as u16).collect();
                    let row1: Vec<u16> = (0..width).map(|x| ((x * 5 + 11) & 0xff) as u16).collect();
                    let row2: Vec<u16> =
                        (0..width).map(|x| ((x * 13 + 17) & 0xff) as u16).collect();
                    let mut actual = vec![0; width];
                    assert!(
                        gaussian_3tap_vertical_row_u16(&row0, &row1, &row2, &mut actual, width)
                            .is_some()
                    );
                    let expected: Vec<u8> = (0..width)
                        .map(|x| ((row0[x] + 2 * row1[x] + row2[x] + 8) >> 4) as u8)
                        .collect();
                    assert_eq!(actual, expected, "width {width}");
                }
            },
        );
    }
}
