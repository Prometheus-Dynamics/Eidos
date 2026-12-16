#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

#[cfg(target_arch = "x86")]
use core::arch::x86::{
    __m128i, _mm_add_epi16, _mm_and_si128, _mm_loadu_si128, _mm_packus_epi16, _mm_set1_epi16,
    _mm_srli_epi16, _mm_storeu_si128,
};
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::{
    __m128i, _mm_add_epi16, _mm_and_si128, _mm_loadu_si128, _mm_packus_epi16, _mm_set1_epi16,
    _mm_srli_epi16, _mm_storeu_si128,
};

pub(super) fn resize_nearest_half_row_u8(src: &[u8], dst: &mut [u8]) -> usize {
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 0;
    }
    unsafe { resize_nearest_half_row_u8_sse2(src, dst) }
}

pub(super) fn resize_nearest_half_row_packed4(src: &[u8], dst: &mut [u8]) -> usize {
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 0;
    }
    unsafe { resize_nearest_half_row_packed4_sse2(src, dst) }
}

pub(super) fn resize_area_half_row_u8(row0: &[u8], row1: &[u8], dst: &mut [u8]) -> usize {
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 0;
    }
    unsafe { resize_area_half_row_u8_sse2(row0, row1, dst) }
}

#[target_feature(enable = "sse2")]
unsafe fn resize_nearest_half_row_u8_sse2(src: &[u8], dst: &mut [u8]) -> usize {
    let simd_len = dst.len() & !15;
    let even_mask = _mm_set1_epi16(0x00ff);
    let mut x = 0usize;
    while x < simd_len {
        let a = _mm_loadu_si128(src.as_ptr().add(x * 2) as *const __m128i);
        let b = _mm_loadu_si128(src.as_ptr().add(x * 2 + 16) as *const __m128i);
        let even_a = _mm_and_si128(a, even_mask);
        let even_b = _mm_and_si128(b, even_mask);
        let packed = _mm_packus_epi16(even_a, even_b);
        _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, packed);
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn resize_area_half_row_u8_sse2(row0: &[u8], row1: &[u8], dst: &mut [u8]) -> usize {
    let simd_len = dst.len() & !15;
    let even_mask = _mm_set1_epi16(0x00ff);
    let round = _mm_set1_epi16(2);
    let mut x = 0usize;
    while x < simd_len {
        let a0 = _mm_loadu_si128(row0.as_ptr().add(x * 2) as *const __m128i);
        let a1 = _mm_loadu_si128(row0.as_ptr().add(x * 2 + 16) as *const __m128i);
        let b0 = _mm_loadu_si128(row1.as_ptr().add(x * 2) as *const __m128i);
        let b1 = _mm_loadu_si128(row1.as_ptr().add(x * 2 + 16) as *const __m128i);

        let a_even0 = _mm_and_si128(a0, even_mask);
        let a_even1 = _mm_and_si128(a1, even_mask);
        let b_even0 = _mm_and_si128(b0, even_mask);
        let b_even1 = _mm_and_si128(b1, even_mask);
        let a_odd0 = _mm_srli_epi16(a0, 8);
        let a_odd1 = _mm_srli_epi16(a1, 8);
        let b_odd0 = _mm_srli_epi16(b0, 8);
        let b_odd1 = _mm_srli_epi16(b1, 8);

        let lo_sum = _mm_add_epi16(
            _mm_add_epi16(a_even0, a_odd0),
            _mm_add_epi16(b_even0, b_odd0),
        );
        let hi_sum = _mm_add_epi16(
            _mm_add_epi16(a_even1, a_odd1),
            _mm_add_epi16(b_even1, b_odd1),
        );
        let lo = _mm_srli_epi16(_mm_add_epi16(lo_sum, round), 2);
        let hi = _mm_srli_epi16(_mm_add_epi16(hi_sum, round), 2);
        let packed = _mm_packus_epi16(lo, hi);
        _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, packed);
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn resize_nearest_half_row_packed4_sse2(src: &[u8], dst: &mut [u8]) -> usize {
    let dst_pixels = dst.len() / 4;
    let simd_pixels = dst_pixels & !1;
    let mut x = 0usize;
    while x < simd_pixels {
        let a = src.as_ptr().add(x * 8) as *const u32;
        let b = src.as_ptr().add(x * 8 + 8) as *const u32;
        let out = dst.as_mut_ptr().add(x * 4) as *mut u32;
        out.write_unaligned(a.read_unaligned());
        out.add(1).write_unaligned(b.read_unaligned());
        x += 2;
    }
    x
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed4_nearest_prefix_rounds_down_without_overrunning_short_tails() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.geometry.resize_nearest",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.geometry.resize_nearest",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                for dst_pixels in 0usize..10 {
                    let src = (0..dst_pixels * 8)
                        .map(|index| index.wrapping_mul(29) as u8)
                        .collect::<Vec<_>>();
                    let mut dst = vec![0xa5; dst_pixels * 4];
                    let written = resize_nearest_half_row_packed4(&src, &mut dst);
                    let expected_written = if eidos_core::detected_x86_features()
                        .supports(eidos_core::X86Feature::Sse2)
                    {
                        dst_pixels & !1
                    } else {
                        0
                    };
                    assert_eq!(written, expected_written, "dst pixels {dst_pixels}");
                    for x in 0..written {
                        assert_eq!(
                            &dst[x * 4..x * 4 + 4],
                            &src[x * 8..x * 8 + 4],
                            "dst pixels {dst_pixels}, pixel {x}"
                        );
                    }
                    assert_eq!(
                        &dst[written * 4..],
                        vec![0xa5; (dst_pixels - written) * 4],
                        "dst pixels {dst_pixels}"
                    );
                }
            },
        );
    }
}
