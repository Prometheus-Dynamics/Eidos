#[target_feature(enable = "ssse3")]
unsafe fn abs_diff_packed_luma_row_bpp4_ssse3<const R: i8, const G: i8, const B: i8>(
    width: usize,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(prev.len() / 4)
        .min(current.len() / 4);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 4;
        let pa = unsafe { _mm_loadu_si128(prev.as_ptr().add(base) as *const __m128i) };
        let pb = unsafe { _mm_loadu_si128(prev.as_ptr().add(base + 16) as *const __m128i) };
        let pc = unsafe { _mm_loadu_si128(prev.as_ptr().add(base + 32) as *const __m128i) };
        let pd = unsafe { _mm_loadu_si128(prev.as_ptr().add(base + 48) as *const __m128i) };
        let ca = unsafe { _mm_loadu_si128(current.as_ptr().add(base) as *const __m128i) };
        let cb = unsafe { _mm_loadu_si128(current.as_ptr().add(base + 16) as *const __m128i) };
        let cc = unsafe { _mm_loadu_si128(current.as_ptr().add(base + 32) as *const __m128i) };
        let cd = unsafe { _mm_loadu_si128(current.as_ptr().add(base + 48) as *const __m128i) };
        let prev_luma = luma_16_u8(
            gather_bpp4_channel::<R>(pa, pb, pc, pd),
            gather_bpp4_channel::<G>(pa, pb, pc, pd),
            gather_bpp4_channel::<B>(pa, pb, pc, pd),
        );
        let current_luma = luma_16_u8(
            gather_bpp4_channel::<R>(ca, cb, cc, cd),
            gather_bpp4_channel::<G>(ca, cb, cc, cd),
            gather_bpp4_channel::<B>(ca, cb, cc, cd),
        );
        let delta = _mm_or_si128(
            _mm_subs_epu8(current_luma, prev_luma),
            _mm_subs_epu8(prev_luma, current_luma),
        );
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, delta) };
        x += 16;
    }
    while x < len {
        let base = x * 4;
        let prev_luma = scalar_packed_luma::<R, G, B>(prev, base);
        let current_luma = scalar_packed_luma::<R, G, B>(current, base);
        dst[x] = current_luma.abs_diff(prev_luma);
        x += 1;
    }
}

#[target_feature(enable = "avx2")]
unsafe fn abs_diff_packed_luma_row_bpp4_avx2<const R: i8, const G: i8, const B: i8>(
    width: usize,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(prev.len() / 4)
        .min(current.len() / 4);
    let simd_len = len & !7;
    let zero = _mm256_setzero_si256();
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 4;
        let prev_pixels = unsafe { _mm256_loadu_si256(prev.as_ptr().add(base) as *const __m256i) };
        let current_pixels =
            unsafe { _mm256_loadu_si256(current.as_ptr().add(base) as *const __m256i) };
        let prev_luma = _mm256_srli_epi16::<8>(luma_sum_8_packed4_u16::<R, G, B>(prev_pixels));
        let current_luma =
            _mm256_srli_epi16::<8>(luma_sum_8_packed4_u16::<R, G, B>(current_pixels));
        let prev_luma = _mm256_packus_epi16(prev_luma, zero);
        let current_luma = _mm256_packus_epi16(current_luma, zero);
        let prev_luma = _mm256_castsi256_si128(_mm256_permute4x64_epi64::<0xd8>(prev_luma));
        let current_luma = _mm256_castsi256_si128(_mm256_permute4x64_epi64::<0xd8>(current_luma));
        let delta = _mm_or_si128(
            _mm_subs_epu8(current_luma, prev_luma),
            _mm_subs_epu8(prev_luma, current_luma),
        );
        unsafe { _mm_storel_epi64(dst.as_mut_ptr().add(x) as *mut __m128i, delta) };
        x += 8;
    }
    while x < len {
        let base = x * 4;
        let prev_luma = scalar_packed_luma::<R, G, B>(prev, base);
        let current_luma = scalar_packed_luma::<R, G, B>(current, base);
        dst[x] = current_luma.abs_diff(prev_luma);
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn threshold_luma_native_row_sse2(level: u8, src: &[u8], dst: &mut [u8]) {
    let len = src.len().min(dst.len());
    let simd_len = len & !15;
    let sign = _mm_set1_epi8(i8::MIN);
    let threshold = _mm_set1_epi8(level.wrapping_sub(1) as i8);
    let threshold = _mm_xor_si128(threshold, sign);
    let mut x = 0usize;
    while x < simd_len {
        let value = unsafe { _mm_loadu_si128(src.as_ptr().add(x) as *const __m128i) };
        let value = _mm_xor_si128(value, sign);
        let mask = _mm_cmpgt_epi8(value, threshold);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, mask) };
        x += 16;
    }
    while x < len {
        dst[x] = 0u8.wrapping_sub((src[x] >= level) as u8);
        x += 1;
    }
}

#[target_feature(enable = "avx2")]
unsafe fn threshold_luma_native_row_avx2(level: u8, src: &[u8], dst: &mut [u8]) {
    let len = src.len().min(dst.len());
    let simd_len = len & !31;
    let sign = _mm256_set1_epi8(i8::MIN);
    let threshold = _mm256_set1_epi8(level.wrapping_sub(1) as i8);
    let threshold = _mm256_xor_si256(threshold, sign);
    let mut x = 0usize;
    while x < simd_len {
        let value = unsafe { _mm256_loadu_si256(src.as_ptr().add(x) as *const __m256i) };
        let value = _mm256_xor_si256(value, sign);
        let mask = _mm256_cmpgt_epi8(value, threshold);
        unsafe { _mm256_storeu_si256(dst.as_mut_ptr().add(x) as *mut __m256i, mask) };
        x += 32;
    }
    while x < len {
        dst[x] = 0u8.wrapping_sub((src[x] >= level) as u8);
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn binary_u8_row_sse2<const MODE: u8>(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
    let len = lhs.len().min(rhs.len()).min(dst.len());
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let lhs_v = unsafe { _mm_loadu_si128(lhs.as_ptr().add(x) as *const __m128i) };
        let rhs_v = unsafe { _mm_loadu_si128(rhs.as_ptr().add(x) as *const __m128i) };
        let out = match MODE {
            0 => {
                let hi = _mm_max_epu8(lhs_v, rhs_v);
                let lo = _mm_min_epu8(lhs_v, rhs_v);
                _mm_subs_epu8(hi, lo)
            }
            1 => _mm_adds_epu8(lhs_v, rhs_v),
            2 => _mm_subs_epu8(lhs_v, rhs_v),
            3 => _mm_min_epu8(lhs_v, rhs_v),
            4 => _mm_max_epu8(lhs_v, rhs_v),
            _ => unreachable!(),
        };
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, out) };
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn clamp_u8_row_sse2(low: u8, high: u8, src: &[u8], dst: &mut [u8]) -> usize {
    let len = src.len().min(dst.len());
    let simd_len = len & !15;
    let low_v = _mm_set1_epi8(low as i8);
    let high_v = _mm_set1_epi8(high as i8);
    let mut x = 0usize;
    while x < simd_len {
        let src_v = unsafe { _mm_loadu_si128(src.as_ptr().add(x) as *const __m128i) };
        let out = _mm_min_epu8(_mm_max_epu8(src_v, low_v), high_v);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, out) };
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn range_mask_u8_row_sse2(
    min_value: u8,
    max_value: u8,
    src: &[u8],
    dst: &mut [u8],
) -> usize {
    let len = src.len().min(dst.len());
    let simd_len = len & !15;
    let sign = _mm_set1_epi8(i8::MIN);
    let min_threshold = _mm_xor_si128(_mm_set1_epi8(min_value.wrapping_sub(1) as i8), sign);
    let max_threshold = _mm_xor_si128(_mm_set1_epi8(max_value as i8), sign);
    let ones = _mm_cmpeq_epi8(_mm_setzero_si128(), _mm_setzero_si128());
    let mut x = 0usize;
    while x < simd_len {
        let value = unsafe { _mm_loadu_si128(src.as_ptr().add(x) as *const __m128i) };
        let value = _mm_xor_si128(value, sign);
        let lower = if min_value == 0 {
            ones
        } else {
            _mm_cmpgt_epi8(value, min_threshold)
        };
        let upper = _mm_andnot_si128(_mm_cmpgt_epi8(value, max_threshold), ones);
        let mask = _mm_and_si128(lower, upper);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, mask) };
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn equal_mask_u8_row_sse2(value: u8, src: &[u8], dst: &mut [u8]) -> usize {
    let len = src.len().min(dst.len());
    let simd_len = len & !15;
    let target = _mm_set1_epi8(value as i8);
    let mut x = 0usize;
    while x < simd_len {
        let values = unsafe { _mm_loadu_si128(src.as_ptr().add(x) as *const __m128i) };
        let mask = _mm_cmpeq_epi8(values, target);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, mask) };
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn greater_than_mask_u8_row_sse2(threshold: u8, src: &[u8], dst: &mut [u8]) -> usize {
    let len = src.len().min(dst.len());
    let simd_len = len & !15;
    let sign = _mm_set1_epi8(i8::MIN);
    let threshold = _mm_xor_si128(_mm_set1_epi8(threshold as i8), sign);
    let mut x = 0usize;
    while x < simd_len {
        let value = unsafe { _mm_loadu_si128(src.as_ptr().add(x) as *const __m128i) };
        let value = _mm_xor_si128(value, sign);
        let mask = _mm_cmpgt_epi8(value, threshold);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, mask) };
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn threshold_luma_strided2_row_sse2(level: u8, width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(dst.len()).min(src.len() / 2);
    let simd_len = len & !15;
    let byte_mask = _mm_set1_epi16(0x00ff);
    let sign = _mm_set1_epi8(i8::MIN);
    let threshold = _mm_xor_si128(_mm_set1_epi8(level.wrapping_sub(1) as i8), sign);
    let mut x = 0usize;
    while x < simd_len {
        let byte = x * 2;
        let src0 = unsafe { _mm_loadu_si128(src.as_ptr().add(byte) as *const __m128i) };
        let src1 = unsafe { _mm_loadu_si128(src.as_ptr().add(byte + 16) as *const __m128i) };
        let values = _mm_packus_epi16(
            _mm_and_si128(src0, byte_mask),
            _mm_and_si128(src1, byte_mask),
        );
        let mask = _mm_cmpgt_epi8(_mm_xor_si128(values, sign), threshold);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, mask) };
        x += 16;
    }
    while x < len {
        dst[x] = 0u8.wrapping_sub((src[x * 2] >= level) as u8);
        x += 1;
    }
}

#[target_feature(enable = "avx2")]
unsafe fn threshold_luma_strided2_row_avx2(level: u8, width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(dst.len()).min(src.len() / 2);
    let simd_len = len & !31;
    let byte_mask = _mm256_set1_epi16(0x00ff);
    let sign = _mm256_set1_epi8(i8::MIN);
    let threshold = _mm256_xor_si256(_mm256_set1_epi8(level.wrapping_sub(1) as i8), sign);
    let mut x = 0usize;
    while x < simd_len {
        let byte = x * 2;
        let src0 = unsafe { _mm256_loadu_si256(src.as_ptr().add(byte) as *const __m256i) };
        let src1 = unsafe { _mm256_loadu_si256(src.as_ptr().add(byte + 32) as *const __m256i) };
        let values = _mm256_packus_epi16(
            _mm256_and_si256(src0, byte_mask),
            _mm256_and_si256(src1, byte_mask),
        );
        let values = _mm256_permute4x64_epi64::<0xd8>(values);
        let mask = _mm256_cmpgt_epi8(_mm256_xor_si256(values, sign), threshold);
        unsafe { _mm256_storeu_si256(dst.as_mut_ptr().add(x) as *mut __m256i, mask) };
        x += 32;
    }
    while x < len {
        dst[x] = 0u8.wrapping_sub((src[x * 2] >= level) as u8);
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn luma_strided2_row_sse2(width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(dst.len()).min(src.len() / 2);
    let simd_len = len & !7;
    let keep_luma = _mm_set1_epi16(0x00ff);
    let zero = _mm_setzero_si128();
    let mut x = 0usize;
    while x < simd_len {
        let value = unsafe { _mm_loadu_si128(src.as_ptr().add(x * 2) as *const __m128i) };
        let luma = _mm_packus_epi16(_mm_and_si128(value, keep_luma), zero);
        unsafe { _mm_storel_epi64(dst.as_mut_ptr().add(x) as *mut __m128i, luma) };
        x += 8;
    }
    while x < len {
        dst[x] = src[x * 2];
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn difference_luma_native_mask_row_sse2(
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = prev.len().min(current.len()).min(dst.len());
    let simd_len = len & !15;
    let sign = _mm_set1_epi8(i8::MIN);
    let threshold_vector = _mm_xor_si128(_mm_set1_epi8(threshold as i8), sign);
    let mut x = 0usize;
    while x < simd_len {
        let prev = unsafe { _mm_loadu_si128(prev.as_ptr().add(x) as *const __m128i) };
        let current = unsafe { _mm_loadu_si128(current.as_ptr().add(x) as *const __m128i) };
        let delta = match mode {
            LumaDifferenceMode::Absolute => {
                _mm_or_si128(_mm_subs_epu8(current, prev), _mm_subs_epu8(prev, current))
            }
            LumaDifferenceMode::CurrentBrighter => _mm_subs_epu8(current, prev),
            LumaDifferenceMode::CurrentDarker => _mm_subs_epu8(prev, current),
        };
        let delta = _mm_xor_si128(delta, sign);
        let mask = _mm_cmpgt_epi8(delta, threshold_vector);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, mask) };
        x += 16;
    }
    while x < len {
        let delta = match mode {
            LumaDifferenceMode::Absolute => current[x].abs_diff(prev[x]),
            LumaDifferenceMode::CurrentBrighter => current[x].saturating_sub(prev[x]),
            LumaDifferenceMode::CurrentDarker => prev[x].saturating_sub(current[x]),
        };
        dst[x] = 0u8.wrapping_sub((delta > threshold) as u8);
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn grayscale_arithmetic_native_row_sse2(
    mode: GrayscaleArithmeticMode,
    threshold: Option<u8>,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    let len = lhs.len().min(rhs.len()).min(dst.len());
    let simd_len = len & !15;
    let sign = _mm_set1_epi8(i8::MIN);
    let threshold_vector = threshold
        .map(|threshold| _mm_xor_si128(_mm_set1_epi8(threshold.wrapping_sub(1) as i8), sign));
    let mut x = 0usize;
    while x < simd_len {
        let lhs_values = unsafe { _mm_loadu_si128(lhs.as_ptr().add(x) as *const __m128i) };
        let rhs_values = unsafe { _mm_loadu_si128(rhs.as_ptr().add(x) as *const __m128i) };
        let values = match mode {
            GrayscaleArithmeticMode::AbsDiff => {
                let hi = _mm_max_epu8(lhs_values, rhs_values);
                let lo = _mm_min_epu8(lhs_values, rhs_values);
                _mm_subs_epu8(hi, lo)
            }
            GrayscaleArithmeticMode::SaturatingAdd => _mm_adds_epu8(lhs_values, rhs_values),
            GrayscaleArithmeticMode::SaturatingSubtract => _mm_subs_epu8(lhs_values, rhs_values),
            GrayscaleArithmeticMode::Min => _mm_min_epu8(lhs_values, rhs_values),
            GrayscaleArithmeticMode::Max => _mm_max_epu8(lhs_values, rhs_values),
        };
        let out = match threshold_vector {
            Some(threshold) => _mm_cmpgt_epi8(_mm_xor_si128(values, sign), threshold),
            None => values,
        };
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, out) };
        x += 16;
    }
    while x < len {
        let value = match mode {
            GrayscaleArithmeticMode::AbsDiff => lhs[x].abs_diff(rhs[x]),
            GrayscaleArithmeticMode::SaturatingAdd => lhs[x].saturating_add(rhs[x]),
            GrayscaleArithmeticMode::SaturatingSubtract => lhs[x].saturating_sub(rhs[x]),
            GrayscaleArithmeticMode::Min => lhs[x].min(rhs[x]),
            GrayscaleArithmeticMode::Max => lhs[x].max(rhs[x]),
        };
        dst[x] = match threshold {
            Some(threshold) => 0u8.wrapping_sub((value >= threshold) as u8),
            None => value,
        };
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn grayscale_arithmetic_strided2_row_sse2(
    mode: GrayscaleArithmeticMode,
    threshold: Option<u8>,
    width: usize,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(lhs.len() / 2).min(rhs.len() / 2);
    let simd_len = len & !15;
    let byte_mask = _mm_set1_epi16(0x00ff);
    let sign = _mm_set1_epi8(i8::MIN);
    let threshold_vector = threshold
        .map(|threshold| _mm_xor_si128(_mm_set1_epi8(threshold.wrapping_sub(1) as i8), sign));
    let mut x = 0usize;
    while x < simd_len {
        let byte = x * 2;
        let lhs0 = unsafe { _mm_loadu_si128(lhs.as_ptr().add(byte) as *const __m128i) };
        let lhs1 = unsafe { _mm_loadu_si128(lhs.as_ptr().add(byte + 16) as *const __m128i) };
        let rhs0 = unsafe { _mm_loadu_si128(rhs.as_ptr().add(byte) as *const __m128i) };
        let rhs1 = unsafe { _mm_loadu_si128(rhs.as_ptr().add(byte + 16) as *const __m128i) };
        let lhs_values = _mm_packus_epi16(
            _mm_and_si128(lhs0, byte_mask),
            _mm_and_si128(lhs1, byte_mask),
        );
        let rhs_values = _mm_packus_epi16(
            _mm_and_si128(rhs0, byte_mask),
            _mm_and_si128(rhs1, byte_mask),
        );
        let values = grayscale_arithmetic_vector(mode, lhs_values, rhs_values);
        let out = match threshold_vector {
            Some(threshold) => _mm_cmpgt_epi8(_mm_xor_si128(values, sign), threshold),
            None => values,
        };
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, out) };
        x += 16;
    }
    while x < len {
        let value = match mode {
            GrayscaleArithmeticMode::AbsDiff => lhs[x * 2].abs_diff(rhs[x * 2]),
            GrayscaleArithmeticMode::SaturatingAdd => lhs[x * 2].saturating_add(rhs[x * 2]),
            GrayscaleArithmeticMode::SaturatingSubtract => lhs[x * 2].saturating_sub(rhs[x * 2]),
            GrayscaleArithmeticMode::Min => lhs[x * 2].min(rhs[x * 2]),
            GrayscaleArithmeticMode::Max => lhs[x * 2].max(rhs[x * 2]),
        };
        dst[x] = match threshold {
            Some(threshold) => 0u8.wrapping_sub((value >= threshold) as u8),
            None => value,
        };
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
fn grayscale_arithmetic_vector(
    mode: GrayscaleArithmeticMode,
    lhs_values: __m128i,
    rhs_values: __m128i,
) -> __m128i {
    match mode {
        GrayscaleArithmeticMode::AbsDiff => _mm_or_si128(
            _mm_subs_epu8(lhs_values, rhs_values),
            _mm_subs_epu8(rhs_values, lhs_values),
        ),
        GrayscaleArithmeticMode::SaturatingAdd => _mm_adds_epu8(lhs_values, rhs_values),
        GrayscaleArithmeticMode::SaturatingSubtract => _mm_subs_epu8(lhs_values, rhs_values),
        GrayscaleArithmeticMode::Min => _mm_min_epu8(lhs_values, rhs_values),
        GrayscaleArithmeticMode::Max => _mm_max_epu8(lhs_values, rhs_values),
    }
}

#[target_feature(enable = "ssse3")]
#[allow(clippy::too_many_arguments)]
unsafe fn packed_luma_difference_mask_row_bpp3_bpp3_ssse3<
    const PREV_R: i8,
    const PREV_G: i8,
    const PREV_B: i8,
    const CURRENT_R: i8,
    const CURRENT_G: i8,
    const CURRENT_B: i8,
>(
    width: usize,
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(prev.len() / 3)
        .min(current.len() / 3);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let prev_base = x * 3;
        let current_base = x * 3;
        let pa = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base) as *const __m128i) };
        let pb = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base + 16) as *const __m128i) };
        let pc = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base + 32) as *const __m128i) };
        let ca = unsafe { _mm_loadu_si128(current.as_ptr().add(current_base) as *const __m128i) };
        let cb =
            unsafe { _mm_loadu_si128(current.as_ptr().add(current_base + 16) as *const __m128i) };
        let cc =
            unsafe { _mm_loadu_si128(current.as_ptr().add(current_base + 32) as *const __m128i) };
        let prev_luma = luma_16_u8(
            gather_bpp3_channel::<PREV_R>(pa, pb, pc),
            gather_bpp3_channel::<PREV_G>(pa, pb, pc),
            gather_bpp3_channel::<PREV_B>(pa, pb, pc),
        );
        let current_luma = luma_16_u8(
            gather_bpp3_channel::<CURRENT_R>(ca, cb, cc),
            gather_bpp3_channel::<CURRENT_G>(ca, cb, cc),
            gather_bpp3_channel::<CURRENT_B>(ca, cb, cc),
        );
        let mask = difference_luma_mask_vector(mode, threshold, prev_luma, current_luma);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, mask) };
        x += 16;
    }
    packed_luma_difference_mask_row_tail::<
        3,
        PREV_R,
        PREV_G,
        PREV_B,
        3,
        CURRENT_R,
        CURRENT_G,
        CURRENT_B,
    >(x, len, mode, threshold, prev, current, dst);
}

#[target_feature(enable = "ssse3")]
#[allow(clippy::too_many_arguments)]
unsafe fn packed_luma_difference_mask_row_bpp3_bpp4_ssse3<
    const PREV_R: i8,
    const PREV_G: i8,
    const PREV_B: i8,
    const CURRENT_R: i8,
    const CURRENT_G: i8,
    const CURRENT_B: i8,
>(
    width: usize,
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(prev.len() / 3)
        .min(current.len() / 4);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let prev_base = x * 3;
        let current_base = x * 4;
        let pa = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base) as *const __m128i) };
        let pb = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base + 16) as *const __m128i) };
        let pc = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base + 32) as *const __m128i) };
        let ca = unsafe { _mm_loadu_si128(current.as_ptr().add(current_base) as *const __m128i) };
        let cb =
            unsafe { _mm_loadu_si128(current.as_ptr().add(current_base + 16) as *const __m128i) };
        let cc =
            unsafe { _mm_loadu_si128(current.as_ptr().add(current_base + 32) as *const __m128i) };
        let cd =
            unsafe { _mm_loadu_si128(current.as_ptr().add(current_base + 48) as *const __m128i) };
        let prev_luma = luma_16_u8(
            gather_bpp3_channel::<PREV_R>(pa, pb, pc),
            gather_bpp3_channel::<PREV_G>(pa, pb, pc),
            gather_bpp3_channel::<PREV_B>(pa, pb, pc),
        );
        let current_luma = luma_16_u8(
            gather_bpp4_channel::<CURRENT_R>(ca, cb, cc, cd),
            gather_bpp4_channel::<CURRENT_G>(ca, cb, cc, cd),
            gather_bpp4_channel::<CURRENT_B>(ca, cb, cc, cd),
        );
        let mask = difference_luma_mask_vector(mode, threshold, prev_luma, current_luma);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, mask) };
        x += 16;
    }
    packed_luma_difference_mask_row_tail::<
        3,
        PREV_R,
        PREV_G,
        PREV_B,
        4,
        CURRENT_R,
        CURRENT_G,
        CURRENT_B,
    >(x, len, mode, threshold, prev, current, dst);
}

#[target_feature(enable = "ssse3")]
#[allow(clippy::too_many_arguments)]
unsafe fn packed_luma_difference_mask_row_bpp4_bpp3_ssse3<
    const PREV_R: i8,
    const PREV_G: i8,
    const PREV_B: i8,
    const CURRENT_R: i8,
    const CURRENT_G: i8,
    const CURRENT_B: i8,
>(
    width: usize,
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(prev.len() / 4)
        .min(current.len() / 3);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let prev_base = x * 4;
        let current_base = x * 3;
        let pa = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base) as *const __m128i) };
        let pb = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base + 16) as *const __m128i) };
        let pc = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base + 32) as *const __m128i) };
        let pd = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base + 48) as *const __m128i) };
        let ca = unsafe { _mm_loadu_si128(current.as_ptr().add(current_base) as *const __m128i) };
        let cb =
            unsafe { _mm_loadu_si128(current.as_ptr().add(current_base + 16) as *const __m128i) };
        let cc =
            unsafe { _mm_loadu_si128(current.as_ptr().add(current_base + 32) as *const __m128i) };
        let prev_luma = luma_16_u8(
            gather_bpp4_channel::<PREV_R>(pa, pb, pc, pd),
            gather_bpp4_channel::<PREV_G>(pa, pb, pc, pd),
            gather_bpp4_channel::<PREV_B>(pa, pb, pc, pd),
        );
        let current_luma = luma_16_u8(
            gather_bpp3_channel::<CURRENT_R>(ca, cb, cc),
            gather_bpp3_channel::<CURRENT_G>(ca, cb, cc),
            gather_bpp3_channel::<CURRENT_B>(ca, cb, cc),
        );
        let mask = difference_luma_mask_vector(mode, threshold, prev_luma, current_luma);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, mask) };
        x += 16;
    }
    packed_luma_difference_mask_row_tail::<
        4,
        PREV_R,
        PREV_G,
        PREV_B,
        3,
        CURRENT_R,
        CURRENT_G,
        CURRENT_B,
    >(x, len, mode, threshold, prev, current, dst);
}

#[target_feature(enable = "ssse3")]
#[allow(clippy::too_many_arguments)]
unsafe fn packed_luma_difference_mask_row_bpp4_bpp4_ssse3<
    const PREV_R: i8,
    const PREV_G: i8,
    const PREV_B: i8,
    const CURRENT_R: i8,
    const CURRENT_G: i8,
    const CURRENT_B: i8,
>(
    width: usize,
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(prev.len() / 4)
        .min(current.len() / 4);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let prev_base = x * 4;
        let current_base = x * 4;
        let pa = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base) as *const __m128i) };
        let pb = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base + 16) as *const __m128i) };
        let pc = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base + 32) as *const __m128i) };
        let pd = unsafe { _mm_loadu_si128(prev.as_ptr().add(prev_base + 48) as *const __m128i) };
        let ca = unsafe { _mm_loadu_si128(current.as_ptr().add(current_base) as *const __m128i) };
        let cb =
            unsafe { _mm_loadu_si128(current.as_ptr().add(current_base + 16) as *const __m128i) };
        let cc =
            unsafe { _mm_loadu_si128(current.as_ptr().add(current_base + 32) as *const __m128i) };
        let cd =
            unsafe { _mm_loadu_si128(current.as_ptr().add(current_base + 48) as *const __m128i) };
        let prev_luma = luma_16_u8(
            gather_bpp4_channel::<PREV_R>(pa, pb, pc, pd),
            gather_bpp4_channel::<PREV_G>(pa, pb, pc, pd),
            gather_bpp4_channel::<PREV_B>(pa, pb, pc, pd),
        );
        let current_luma = luma_16_u8(
            gather_bpp4_channel::<CURRENT_R>(ca, cb, cc, cd),
            gather_bpp4_channel::<CURRENT_G>(ca, cb, cc, cd),
            gather_bpp4_channel::<CURRENT_B>(ca, cb, cc, cd),
        );
        let mask = difference_luma_mask_vector(mode, threshold, prev_luma, current_luma);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, mask) };
        x += 16;
    }
    packed_luma_difference_mask_row_tail::<
        4,
        PREV_R,
        PREV_G,
        PREV_B,
        4,
        CURRENT_R,
        CURRENT_G,
        CURRENT_B,
    >(x, len, mode, threshold, prev, current, dst);
}
