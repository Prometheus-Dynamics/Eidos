#![allow(unsafe_code)]

use super::GaussianBlendLinearMode;

#[cfg(target_arch = "x86")]
use std::arch::x86::{
    __m128i, _mm_add_epi16, _mm_and_si128, _mm_loadl_epi64, _mm_loadu_si128, _mm_max_epi16,
    _mm_min_epi16, _mm_packus_epi16, _mm_set1_epi16, _mm_setzero_si128, _mm_slli_epi16,
    _mm_srli_epi16, _mm_storel_epi64, _mm_sub_epi16, _mm_unpacklo_epi8,
};
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::{
    __m128i, _mm_add_epi16, _mm_and_si128, _mm_loadl_epi64, _mm_loadu_si128, _mm_max_epi16,
    _mm_min_epi16, _mm_packus_epi16, _mm_set1_epi16, _mm_setzero_si128, _mm_slli_epi16,
    _mm_srli_epi16, _mm_storel_epi64, _mm_sub_epi16, _mm_unpacklo_epi8,
};

pub(crate) fn blend_gaussian_3x3_linear_row(
    row: &mut [u8],
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    mode: GaussianBlendLinearMode,
) -> bool {
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return false;
    }
    let len = row.len().min(row0.len()).min(row1.len()).min(row2.len());
    unsafe { blend_gaussian_3x3_linear_row_sse2(&mut row[..len], row0, row1, row2, mode) };
    true
}

#[target_feature(enable = "sse2")]
unsafe fn blend_gaussian_3x3_linear_row_sse2(
    row: &mut [u8],
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    mode: GaussianBlendLinearMode,
) {
    let len = row.len();
    let zero = _mm_setzero_si128();
    let one = _mm_set1_epi16(1);
    let max = _mm_set1_epi16(255);
    let round_blur = _mm_set1_epi16(8);
    let mut x = 0usize;
    while x + 8 <= len {
        let original8 = unsafe { _mm_loadl_epi64(row.as_ptr().add(x) as *const __m128i) };
        let original = _mm_unpacklo_epi8(original8, zero);
        let r0 = unsafe { _mm_loadu_si128(row0.as_ptr().add(x) as *const __m128i) };
        let r1 = unsafe { _mm_loadu_si128(row1.as_ptr().add(x) as *const __m128i) };
        let r2 = unsafe { _mm_loadu_si128(row2.as_ptr().add(x) as *const __m128i) };
        let blur = _mm_srli_epi16(
            _mm_add_epi16(
                _mm_add_epi16(r0, r2),
                _mm_add_epi16(_mm_slli_epi16(r1, 1), round_blur),
            ),
            4,
        );
        let value = match mode {
            GaussianBlendLinearMode::UnsharpAmount050 => {
                let three_original = _mm_add_epi16(_mm_slli_epi16(original, 1), original);
                let n = _mm_max_epi16(
                    _mm_add_epi16(three_original, _mm_sub_epi16_zero(blur)),
                    zero,
                );
                let tie = _mm_and_si128(_mm_srli_epi16(n, 1), one);
                _mm_srli_epi16(_mm_add_epi16(n, tie), 1)
            }
            GaussianBlendLinearMode::UnsharpAmount075 => {
                let seven_original =
                    _mm_add_epi16(_mm_slli_epi16(original, 3), _mm_sub_epi16_zero(original));
                let three_blur = _mm_add_epi16(_mm_slli_epi16(blur, 1), blur);
                let n = _mm_max_epi16(
                    _mm_add_epi16(seven_original, _mm_sub_epi16_zero(three_blur)),
                    zero,
                );
                let tie = _mm_and_si128(_mm_srli_epi16(n, 2), one);
                _mm_srli_epi16(_mm_add_epi16(_mm_add_epi16(n, one), tie), 2)
            }
            GaussianBlendLinearMode::UnsharpAmount100 | GaussianBlendLinearMode::HighBoost20 => {
                let two_original = _mm_slli_epi16(original, 1);
                _mm_max_epi16(_mm_add_epi16(two_original, _mm_sub_epi16_zero(blur)), zero)
            }
            GaussianBlendLinearMode::HighBoost15 => {
                let three_original = _mm_add_epi16(_mm_slli_epi16(original, 1), original);
                let n = _mm_max_epi16(
                    _mm_add_epi16(three_original, _mm_sub_epi16_zero(blur)),
                    zero,
                );
                let tie = _mm_and_si128(_mm_srli_epi16(n, 1), one);
                _mm_srli_epi16(_mm_add_epi16(n, tie), 1)
            }
        };
        let value = _mm_min_epi16(value, max);
        let packed = _mm_packus_epi16(value, zero);
        unsafe { _mm_storel_epi64(row.as_mut_ptr().add(x) as *mut __m128i, packed) };
        x += 8;
    }
    while x < len {
        let blurred = (row0[x] + 2 * row1[x] + row2[x] + 8) >> 4;
        row[x] = super::blend_gaussian_linear_value(u16::from(row[x]), blurred, mode);
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
fn _mm_sub_epi16_zero(value: __m128i) -> __m128i {
    _mm_sub_epi16(_mm_setzero_si128(), value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(width: usize) -> Vec<u8> {
        (0..width)
            .map(|x| ((x * 37 + x / 3 * 11 + 5) & 0xff) as u8)
            .collect()
    }

    fn u16_row(width: usize, seed: usize) -> Vec<u16> {
        (0..width)
            .map(|x| ((x * seed + x / 5 * 13 + 17) & 0xff) as u16)
            .collect()
    }

    #[test]
    fn x86_blend_gaussian_linear_row_matches_scalar_tail_widths() {
        if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
            return;
        }
        for mode in [
            GaussianBlendLinearMode::UnsharpAmount050,
            GaussianBlendLinearMode::UnsharpAmount075,
            GaussianBlendLinearMode::UnsharpAmount100,
            GaussianBlendLinearMode::HighBoost15,
            GaussianBlendLinearMode::HighBoost20,
        ] {
            for width in [0, 1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33, 65] {
                let mut actual = row(width);
                let mut expected = actual.clone();
                let row0 = u16_row(width, 3);
                let row1 = u16_row(width, 5);
                let row2 = u16_row(width, 7);

                assert!(blend_gaussian_3x3_linear_row(
                    &mut actual,
                    &row0,
                    &row1,
                    &row2,
                    mode,
                ));

                for x in 0..width {
                    let blurred = (row0[x] + 2 * row1[x] + row2[x] + 8) >> 4;
                    expected[x] = super::super::gaussian_blend::blend_gaussian_linear_value(
                        u16::from(expected[x]),
                        blurred,
                        mode,
                    );
                }
                assert_eq!(actual, expected, "width {width}");
            }
        }
    }
}
