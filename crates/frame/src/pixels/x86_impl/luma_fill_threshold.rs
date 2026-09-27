pub(super) fn packed_luma_row(
    channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    if !has_ssse3() {
        return false;
    }
    match channels {
        PackedChannels::Rgb => {
            unsafe { packed_luma_row_bpp3_ssse3::<0, 1, 2, false>(width, src, dst) };
            true
        }
        PackedChannels::Bgr => {
            unsafe { packed_luma_row_bpp3_ssse3::<2, 1, 0, false>(width, src, dst) };
            true
        }
        PackedChannels::Rgba => {
            if has_avx2() {
                unsafe { packed_luma_row_bpp4_avx2::<0, 1, 2, false>(width, src, dst) };
                return true;
            }
            unsafe { packed_luma_row_bpp4_ssse3::<0, 1, 2, false>(width, src, dst) };
            true
        }
        PackedChannels::Bgra => {
            if has_avx2() {
                unsafe { packed_luma_row_bpp4_avx2::<2, 1, 0, false>(width, src, dst) };
                return true;
            }
            unsafe { packed_luma_row_bpp4_ssse3::<2, 1, 0, false>(width, src, dst) };
            true
        }
    }
}

pub(super) fn packed_luma_row_rounded(
    channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    if !has_ssse3() {
        return false;
    }
    match channels {
        PackedChannels::Rgb => {
            unsafe { packed_luma_row_bpp3_ssse3::<0, 1, 2, true>(width, src, dst) };
            true
        }
        PackedChannels::Bgr => {
            unsafe { packed_luma_row_bpp3_ssse3::<2, 1, 0, true>(width, src, dst) };
            true
        }
        PackedChannels::Rgba => {
            if has_avx2() {
                unsafe { packed_luma_row_bpp4_avx2::<0, 1, 2, true>(width, src, dst) };
                return true;
            }
            unsafe { packed_luma_row_bpp4_ssse3::<0, 1, 2, true>(width, src, dst) };
            true
        }
        PackedChannels::Bgra => {
            if has_avx2() {
                unsafe { packed_luma_row_bpp4_avx2::<2, 1, 0, true>(width, src, dst) };
                return true;
            }
            unsafe { packed_luma_row_bpp4_ssse3::<2, 1, 0, true>(width, src, dst) };
            true
        }
    }
}

pub(super) fn fill_packed4_row(width: usize, row: &mut [u8], pattern: [u8; 4]) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { fill_packed4_row_sse2(width, row, pattern) }
}

#[target_feature(enable = "sse2")]
unsafe fn fill_packed4_row_sse2(width: usize, row: &mut [u8], pattern: [u8; 4]) -> usize {
    let len = width.min(row.len() / 4);
    let simd_len = len & !3;
    let value = i32::from_ne_bytes(pattern);
    let vector = _mm_set1_epi32(value);
    let mut x = 0usize;
    while x < simd_len {
        unsafe { _mm_storeu_si128(row.as_mut_ptr().add(x * 4) as *mut __m128i, vector) };
        x += 4;
    }
    x
}

pub(super) fn fill_u8_row(width: usize, row: &mut [u8], value: u8) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { fill_u8_row_sse2(width, row, value) }
}

pub(super) fn sparse_apply_mask_row(src: &[u8], dst: &mut [u8], value: u8) -> Option<u32> {
    if !has_sse2() {
        return None;
    }
    Some(unsafe { sparse_apply_mask_row_sse2(src, dst, value) })
}

pub(super) fn saturating_sub_constant_u8_row(row: &mut [u8], value: u8) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { saturating_sub_constant_u8_row_sse2(row, value) }
}

pub(super) fn masked_saturating_add_else_sub_u8_row(
    mask: &[u8],
    row: &mut [u8],
    add_value: u8,
    sub_value: u8,
) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { masked_saturating_add_else_sub_u8_row_sse2(mask, row, add_value, sub_value) }
}

#[target_feature(enable = "sse2")]
unsafe fn fill_u8_row_sse2(width: usize, row: &mut [u8], value: u8) -> usize {
    let len = width.min(row.len());
    let simd_len = len & !15;
    let vector = _mm_set1_epi8(value as i8);
    let mut x = 0usize;
    while x < simd_len {
        unsafe { _mm_storeu_si128(row.as_mut_ptr().add(x) as *mut __m128i, vector) };
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn sparse_apply_mask_row_sse2(src: &[u8], dst: &mut [u8], value: u8) -> u32 {
    let len = src.len().min(dst.len());
    let simd_len = len & !15;
    let zero = _mm_setzero_si128();
    let all = _mm_cmpeq_epi8(zero, zero);
    let fill = _mm_set1_epi8(value as i8);
    let mut changed = 0u32;
    let mut x = 0usize;
    while x < simd_len {
        let mask_src = unsafe { _mm_loadu_si128(src.as_ptr().add(x) as *const __m128i) };
        let old_dst = unsafe { _mm_loadu_si128(dst.as_ptr().add(x) as *const __m128i) };
        let zero_mask = _mm_cmpeq_epi8(mask_src, zero);
        let write_mask = _mm_andnot_si128(zero_mask, all);
        let bits = _mm_movemask_epi8(write_mask) as u32;
        changed = changed.saturating_add(bits.count_ones());
        let out = _mm_or_si128(
            _mm_and_si128(write_mask, fill),
            _mm_andnot_si128(write_mask, old_dst),
        );
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, out) };
        x += 16;
    }
    while x < len {
        if src[x] != 0 {
            dst[x] = value;
            changed = changed.saturating_add(1);
        }
        x += 1;
    }
    changed
}

#[target_feature(enable = "sse2")]
unsafe fn saturating_sub_constant_u8_row_sse2(row: &mut [u8], value: u8) -> usize {
    let simd_len = row.len() & !15;
    let value = _mm_set1_epi8(value as i8);
    let mut x = 0usize;
    while x < simd_len {
        let current = unsafe { _mm_loadu_si128(row.as_ptr().add(x) as *const __m128i) };
        let out = _mm_subs_epu8(current, value);
        unsafe { _mm_storeu_si128(row.as_mut_ptr().add(x) as *mut __m128i, out) };
        x += 16;
    }
    simd_len
}

#[target_feature(enable = "sse2")]
unsafe fn masked_saturating_add_else_sub_u8_row_sse2(
    mask: &[u8],
    row: &mut [u8],
    add_value: u8,
    sub_value: u8,
) -> usize {
    let len = mask.len().min(row.len());
    let simd_len = len & !15;
    let zero = _mm_setzero_si128();
    let add_value = _mm_set1_epi8(add_value as i8);
    let sub_value = _mm_set1_epi8(sub_value as i8);
    let mut x = 0usize;
    while x < simd_len {
        let current = unsafe { _mm_loadu_si128(row.as_ptr().add(x) as *const __m128i) };
        let mask_values = unsafe { _mm_loadu_si128(mask.as_ptr().add(x) as *const __m128i) };
        let inactive_mask = _mm_cmpeq_epi8(mask_values, zero);
        let active = _mm_adds_epu8(current, add_value);
        let inactive = _mm_subs_epu8(current, sub_value);
        let out = _mm_or_si128(
            _mm_andnot_si128(inactive_mask, active),
            _mm_and_si128(inactive_mask, inactive),
        );
        unsafe { _mm_storeu_si128(row.as_mut_ptr().add(x) as *mut __m128i, out) };
        x += 16;
    }
    simd_len
}

#[target_feature(enable = "sse2")]
unsafe fn gate_mask_by_threshold_row_sse2(
    mask: &mut [u8],
    gradient: &[u8],
    min_gradient: u8,
) -> usize {
    let len = mask.len().min(gradient.len());
    let simd_len = len & !15;
    let sign = _mm_set1_epi8(i8::MIN);
    let cutoff = _mm_xor_si128(_mm_set1_epi8(min_gradient.wrapping_sub(1) as i8), sign);
    let mut x = 0usize;
    while x < simd_len {
        let mask_values = unsafe { _mm_loadu_si128(mask.as_ptr().add(x) as *const __m128i) };
        let gradient_values =
            unsafe { _mm_loadu_si128(gradient.as_ptr().add(x) as *const __m128i) };
        let biased = _mm_xor_si128(gradient_values, sign);
        let keep = _mm_cmpgt_epi8(biased, cutoff);
        unsafe {
            _mm_storeu_si128(
                mask.as_mut_ptr().add(x) as *mut __m128i,
                _mm_and_si128(mask_values, keep),
            )
        };
        x += 16;
    }
    x
}

/// Runs the x86 packed-luma threshold leaf, returning the backend it used, or
/// `None` when no x86 leaf applies.
pub(super) fn threshold_packed_luma_row(
    channels: PackedChannels,
    level: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> Option<eidos_core::CvBackendKind> {
    use eidos_core::CvBackendKind::{X86Avx2, X86Ssse3};
    if !has_ssse3() {
        return None;
    }
    match channels {
        PackedChannels::Rgb => {
            unsafe { threshold_packed_luma_row_bpp3_ssse3::<0, 1, 2>(level, width, src, dst) };
            Some(X86Ssse3)
        }
        PackedChannels::Bgr => {
            unsafe { threshold_packed_luma_row_bpp3_ssse3::<2, 1, 0>(level, width, src, dst) };
            Some(X86Ssse3)
        }
        PackedChannels::Rgba => {
            if has_avx2() {
                unsafe { threshold_packed_luma_row_bpp4_avx2::<0, 1, 2>(level, width, src, dst) };
                return Some(X86Avx2);
            }
            unsafe { threshold_packed_luma_row_bpp4_ssse3::<0, 1, 2>(level, width, src, dst) };
            Some(X86Ssse3)
        }
        PackedChannels::Bgra => {
            if has_avx2() {
                unsafe { threshold_packed_luma_row_bpp4_avx2::<2, 1, 0>(level, width, src, dst) };
                return Some(X86Avx2);
            }
            unsafe { threshold_packed_luma_row_bpp4_ssse3::<2, 1, 0>(level, width, src, dst) };
            Some(X86Ssse3)
        }
    }
}

/// Runs the x86 native-luma threshold leaf, returning the backend it used.
pub(super) fn threshold_luma_native_row(
    level: u8,
    src: &[u8],
    dst: &mut [u8],
) -> Option<eidos_core::CvBackendKind> {
    if !has_sse2() {
        return None;
    }
    if has_avx2() {
        unsafe { threshold_luma_native_row_avx2(level, src, dst) };
        return Some(eidos_core::CvBackendKind::X86Avx2);
    }
    unsafe { threshold_luma_native_row_sse2(level, src, dst) };
    Some(eidos_core::CvBackendKind::X86Sse2)
}

/// Runs the x86 stride-2 (YUYV) threshold leaf, returning the backend it used.
pub(super) fn threshold_luma_strided_row(
    level: u8,
    stride: usize,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> Option<eidos_core::CvBackendKind> {
    if stride != 2 || !has_sse2() {
        return None;
    }
    if has_avx2() {
        unsafe { threshold_luma_strided2_row_avx2(level, width, src, dst) };
        return Some(eidos_core::CvBackendKind::X86Avx2);
    }
    unsafe { threshold_luma_strided2_row_sse2(level, width, src, dst) };
    Some(eidos_core::CvBackendKind::X86Sse2)
}

pub(super) fn abs_diff_u8_row(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { binary_u8_row_sse2::<0>(lhs, rhs, dst) }
}

pub(super) fn saturating_add_u8_row(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { binary_u8_row_sse2::<1>(lhs, rhs, dst) }
}

pub(super) fn saturating_sub_u8_row(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { binary_u8_row_sse2::<2>(lhs, rhs, dst) }
}

pub(super) fn min_u8_row(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { binary_u8_row_sse2::<3>(lhs, rhs, dst) }
}

pub(super) fn max_u8_row(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { binary_u8_row_sse2::<4>(lhs, rhs, dst) }
}

pub(super) fn clamp_u8_row(low: u8, high: u8, src: &[u8], dst: &mut [u8]) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { clamp_u8_row_sse2(low, high, src, dst) }
}

pub(super) fn range_mask_u8_row(min_value: u8, max_value: u8, src: &[u8], dst: &mut [u8]) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { range_mask_u8_row_sse2(min_value, max_value, src, dst) }
}

pub(super) fn equal_mask_u8_row(value: u8, src: &[u8], dst: &mut [u8]) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { equal_mask_u8_row_sse2(value, src, dst) }
}

pub(super) fn greater_than_mask_u8_row(threshold: u8, src: &[u8], dst: &mut [u8]) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { greater_than_mask_u8_row_sse2(threshold, src, dst) }
}

pub(super) fn luma_strided_row(stride: usize, width: usize, src: &[u8], dst: &mut [u8]) -> bool {
    if stride != 2 || !has_sse2() {
        return false;
    }
    unsafe { luma_strided2_row_sse2(width, src, dst) };
    true
}

pub(super) fn difference_luma_native_mask_row(
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) -> bool {
    if !has_sse2() {
        return false;
    }
    unsafe { difference_luma_native_mask_row_sse2(mode, threshold, prev, current, dst) };
    true
}

pub(super) fn grayscale_arithmetic_native_row(
    mode: GrayscaleArithmeticMode,
    threshold: Option<u8>,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) -> bool {
    if !has_sse2() {
        return false;
    }
    unsafe { grayscale_arithmetic_native_row_sse2(mode, threshold, lhs, rhs, dst) };
    true
}

pub(super) fn grayscale_arithmetic_strided_row(
    mode: GrayscaleArithmeticMode,
    threshold: Option<u8>,
    stride: usize,
    width: usize,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) -> bool {
    if stride != 2 || !has_sse2() {
        return false;
    }
    unsafe { grayscale_arithmetic_strided2_row_sse2(mode, threshold, width, lhs, rhs, dst) };
    true
}

#[allow(clippy::too_many_arguments)]
pub(super) fn packed_luma_difference_mask_row(
    prev_channels: PackedChannels,
    current_channels: PackedChannels,
    width: usize,
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) -> bool {
    if !has_ssse3() {
        return false;
    }
    match (prev_channels, current_channels) {
        (PackedChannels::Rgb, PackedChannels::Rgb) => unsafe {
            packed_luma_difference_mask_row_bpp3_bpp3_ssse3::<0, 1, 2, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Rgb, PackedChannels::Bgr) => unsafe {
            packed_luma_difference_mask_row_bpp3_bpp3_ssse3::<0, 1, 2, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Rgb, PackedChannels::Rgba) => unsafe {
            packed_luma_difference_mask_row_bpp3_bpp4_ssse3::<0, 1, 2, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Rgb, PackedChannels::Bgra) => unsafe {
            packed_luma_difference_mask_row_bpp3_bpp4_ssse3::<0, 1, 2, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Bgr, PackedChannels::Rgb) => unsafe {
            packed_luma_difference_mask_row_bpp3_bpp3_ssse3::<2, 1, 0, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Bgr, PackedChannels::Bgr) => unsafe {
            packed_luma_difference_mask_row_bpp3_bpp3_ssse3::<2, 1, 0, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Bgr, PackedChannels::Rgba) => unsafe {
            packed_luma_difference_mask_row_bpp3_bpp4_ssse3::<2, 1, 0, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Bgr, PackedChannels::Bgra) => unsafe {
            packed_luma_difference_mask_row_bpp3_bpp4_ssse3::<2, 1, 0, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Rgba, PackedChannels::Rgb) => unsafe {
            packed_luma_difference_mask_row_bpp4_bpp3_ssse3::<0, 1, 2, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Rgba, PackedChannels::Bgr) => unsafe {
            packed_luma_difference_mask_row_bpp4_bpp3_ssse3::<0, 1, 2, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Rgba, PackedChannels::Rgba) => unsafe {
            if has_avx2() {
                packed_luma_difference_mask_row_bpp4_bpp4_avx2::<0, 1, 2, 0, 1, 2>(
                    width, mode, threshold, prev, current, dst,
                );
                return true;
            }
            packed_luma_difference_mask_row_bpp4_bpp4_ssse3::<0, 1, 2, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Rgba, PackedChannels::Bgra) => unsafe {
            if has_avx2() {
                packed_luma_difference_mask_row_bpp4_bpp4_avx2::<0, 1, 2, 2, 1, 0>(
                    width, mode, threshold, prev, current, dst,
                );
                return true;
            }
            packed_luma_difference_mask_row_bpp4_bpp4_ssse3::<0, 1, 2, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Bgra, PackedChannels::Rgb) => unsafe {
            packed_luma_difference_mask_row_bpp4_bpp3_ssse3::<2, 1, 0, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Bgra, PackedChannels::Bgr) => unsafe {
            packed_luma_difference_mask_row_bpp4_bpp3_ssse3::<2, 1, 0, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Bgra, PackedChannels::Rgba) => unsafe {
            if has_avx2() {
                packed_luma_difference_mask_row_bpp4_bpp4_avx2::<2, 1, 0, 0, 1, 2>(
                    width, mode, threshold, prev, current, dst,
                );
                return true;
            }
            packed_luma_difference_mask_row_bpp4_bpp4_ssse3::<2, 1, 0, 0, 1, 2>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
        (PackedChannels::Bgra, PackedChannels::Bgra) => unsafe {
            if has_avx2() {
                packed_luma_difference_mask_row_bpp4_bpp4_avx2::<2, 1, 0, 2, 1, 0>(
                    width, mode, threshold, prev, current, dst,
                );
                return true;
            }
            packed_luma_difference_mask_row_bpp4_bpp4_ssse3::<2, 1, 0, 2, 1, 0>(
                width, mode, threshold, prev, current, dst,
            );
            true
        },
    }
}

pub(super) fn sum_abs_diff_native_row(prev: &[u8], current: &[u8]) -> Option<u64> {
    if !has_sse2() {
        return None;
    }
    Some(unsafe { sum_abs_diff_native_row_sse2(prev, current) })
}

pub(super) fn sum_abs_diff_luma_strided_row(
    stride: usize,
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> Option<u64> {
    if stride != 2 || !has_ssse3() {
        return None;
    }
    Some(unsafe { sum_abs_diff_luma_strided2_row_ssse3(width, prev, current) })
}

pub(super) fn sum_abs_diff_packed_luma_row(
    channels: PackedChannels,
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> Option<u64> {
    if !has_ssse3() {
        return None;
    }
    match channels {
        PackedChannels::Rgb => Some(unsafe {
            sum_abs_diff_packed_luma_row_bpp3_ssse3::<0, 1, 2>(width, prev, current)
        }),
        PackedChannels::Bgr => Some(unsafe {
            sum_abs_diff_packed_luma_row_bpp3_ssse3::<2, 1, 0>(width, prev, current)
        }),
        PackedChannels::Rgba => Some(unsafe {
            if has_avx2() {
                return Some(sum_abs_diff_packed_luma_row_bpp4_avx2::<0, 1, 2>(
                    width, prev, current,
                ));
            }
            sum_abs_diff_packed_luma_row_bpp4_ssse3::<0, 1, 2>(width, prev, current)
        }),
        PackedChannels::Bgra => Some(unsafe {
            if has_avx2() {
                return Some(sum_abs_diff_packed_luma_row_bpp4_avx2::<2, 1, 0>(
                    width, prev, current,
                ));
            }
            sum_abs_diff_packed_luma_row_bpp4_ssse3::<2, 1, 0>(width, prev, current)
        }),
    }
}

pub(super) fn abs_diff_packed_luma_row(
    channels: PackedChannels,
    width: usize,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) -> bool {
    if !has_ssse3() {
        return false;
    }
    match channels {
        PackedChannels::Rgb => {
            unsafe { abs_diff_packed_luma_row_bpp3_ssse3::<0, 1, 2>(width, prev, current, dst) };
            true
        }
        PackedChannels::Bgr => {
            unsafe { abs_diff_packed_luma_row_bpp3_ssse3::<2, 1, 0>(width, prev, current, dst) };
            true
        }
        PackedChannels::Rgba => {
            if has_avx2() {
                unsafe { abs_diff_packed_luma_row_bpp4_avx2::<0, 1, 2>(width, prev, current, dst) };
                return true;
            }
            unsafe { abs_diff_packed_luma_row_bpp4_ssse3::<0, 1, 2>(width, prev, current, dst) };
            true
        }
        PackedChannels::Bgra => {
            if has_avx2() {
                unsafe { abs_diff_packed_luma_row_bpp4_avx2::<2, 1, 0>(width, prev, current, dst) };
                return true;
            }
            unsafe { abs_diff_packed_luma_row_bpp4_ssse3::<2, 1, 0>(width, prev, current, dst) };
            true
        }
    }
}

pub(super) fn combine_binary_mask_row(
    mode: BinaryMaskCombineMode,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) -> bool {
    if !has_sse2() {
        return false;
    }
    unsafe { combine_binary_mask_row_sse2(mode, lhs, rhs, dst) };
    true
}

pub(super) fn invert_mask_row(row: &mut [u8]) -> bool {
    if !has_sse2() {
        return false;
    }
    unsafe { invert_mask_row_sse2(row) };
    true
}

pub(super) fn gate_mask_by_threshold_row(
    mask: &mut [u8],
    gradient: &[u8],
    min_gradient: u8,
) -> usize {
    if !has_sse2() {
        return 0;
    }
    unsafe { gate_mask_by_threshold_row_sse2(mask, gradient, min_gradient) }
}

pub(super) fn binary_morphology_3x3_inner_row(
    mode: BinaryMorphology3x3Mode,
    prev: &[u8],
    curr: &[u8],
    next: &[u8],
    dst: &mut [u8],
) -> bool {
    if !has_sse2() {
        return false;
    }
    unsafe { binary_morphology_3x3_inner_row_sse2(mode, prev, curr, next, dst) };
    true
}

pub(super) fn swap_rgb_bgr_packed_row(
    channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    if !has_ssse3() {
        return false;
    }
    match channels {
        PackedChannels::Rgba | PackedChannels::Bgra => {
            unsafe { swap_rgb_bgr_bpp4_ssse3(width, src, dst) };
            true
        }
        PackedChannels::Rgb | PackedChannels::Bgr => false,
    }
}

pub(super) fn alpha_premultiply_packed_row(
    channels: PackedChannels,
    width: usize,
    row: &mut [u8],
) -> bool {
    if !has_ssse3() {
        return false;
    }
    match channels {
        PackedChannels::Rgba | PackedChannels::Bgra => {
            unsafe { alpha_premultiply_bpp4_ssse3(width, row) };
            true
        }
        PackedChannels::Rgb | PackedChannels::Bgr => false,
    }
}

pub(super) fn horizontal_3tap_luma_row_u16(data: &[u8], out: &mut [u16]) -> bool {
    if !has_sse2() {
        return false;
    }
    unsafe { horizontal_3tap_luma_row_u16_sse2(data, out) };
    true
}

pub(super) fn horizontal_3tap_luma_row_u32(data: &[u8], out: &mut [u32]) -> bool {
    if !has_sse2() {
        return false;
    }
    unsafe { horizontal_3tap_luma_row_u32_sse2(data, out) };
    true
}

pub(super) fn rgb_to_ycbcr_packed_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    if !has_ssse3() || !has_sse41() {
        return false;
    }
    match (src_channels, dst_channels) {
        (PackedChannels::Rgba, PackedChannels::Rgba) => unsafe {
            rgb_to_ycbcr_bpp4_sse41::<0, 1, 2, 0, 1, 2>(width, src, dst);
            true
        },
        (PackedChannels::Rgba, PackedChannels::Bgra) => unsafe {
            rgb_to_ycbcr_bpp4_sse41::<0, 1, 2, 2, 1, 0>(width, src, dst);
            true
        },
        (PackedChannels::Bgra, PackedChannels::Rgba) => unsafe {
            rgb_to_ycbcr_bpp4_sse41::<2, 1, 0, 0, 1, 2>(width, src, dst);
            true
        },
        (PackedChannels::Bgra, PackedChannels::Bgra) => unsafe {
            rgb_to_ycbcr_bpp4_sse41::<2, 1, 0, 2, 1, 0>(width, src, dst);
            true
        },
        _ => false,
    }
}
