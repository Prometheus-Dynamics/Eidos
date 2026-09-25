#[target_feature(enable = "avx2")]
#[allow(clippy::too_many_arguments)]
unsafe fn packed_luma_difference_mask_row_bpp4_bpp4_avx2<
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
    let simd_len = len & !7;
    let zero = _mm256_setzero_si256();
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 4;
        let prev_pixels = unsafe { _mm256_loadu_si256(prev.as_ptr().add(base) as *const __m256i) };
        let current_pixels =
            unsafe { _mm256_loadu_si256(current.as_ptr().add(base) as *const __m256i) };
        let prev_luma = _mm256_srli_epi16::<8>(luma_sum_8_packed4_u16::<PREV_R, PREV_G, PREV_B>(
            prev_pixels,
        ));
        let current_luma =
            _mm256_srli_epi16::<8>(luma_sum_8_packed4_u16::<CURRENT_R, CURRENT_G, CURRENT_B>(
                current_pixels,
            ));
        let prev_luma = _mm256_packus_epi16(prev_luma, zero);
        let current_luma = _mm256_packus_epi16(current_luma, zero);
        let prev_luma = _mm256_castsi256_si128(_mm256_permute4x64_epi64::<0xd8>(prev_luma));
        let current_luma = _mm256_castsi256_si128(_mm256_permute4x64_epi64::<0xd8>(current_luma));
        let mask = difference_luma_mask_vector(mode, threshold, prev_luma, current_luma);
        unsafe { _mm_storel_epi64(dst.as_mut_ptr().add(x) as *mut __m128i, mask) };
        x += 8;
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

#[target_feature(enable = "ssse3")]
#[inline]
fn difference_luma_mask_vector(
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: __m128i,
    current: __m128i,
) -> __m128i {
    let delta = match mode {
        LumaDifferenceMode::Absolute => {
            _mm_or_si128(_mm_subs_epu8(current, prev), _mm_subs_epu8(prev, current))
        }
        LumaDifferenceMode::CurrentBrighter => _mm_subs_epu8(current, prev),
        LumaDifferenceMode::CurrentDarker => _mm_subs_epu8(prev, current),
    };
    let sign = _mm_set1_epi8(i8::MIN);
    _mm_cmpgt_epi8(
        _mm_xor_si128(delta, sign),
        _mm_xor_si128(_mm_set1_epi8(threshold as i8), sign),
    )
}

#[inline]
#[allow(clippy::too_many_arguments)]
fn packed_luma_difference_mask_row_tail<
    const PREV_BPP: usize,
    const PREV_R: i8,
    const PREV_G: i8,
    const PREV_B: i8,
    const CURRENT_BPP: usize,
    const CURRENT_R: i8,
    const CURRENT_G: i8,
    const CURRENT_B: i8,
>(
    mut x: usize,
    len: usize,
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    while x < len {
        let prev_base = x * PREV_BPP;
        let current_base = x * CURRENT_BPP;
        let prev_luma = scalar_packed_luma::<PREV_R, PREV_G, PREV_B>(prev, prev_base);
        let current_luma =
            scalar_packed_luma::<CURRENT_R, CURRENT_G, CURRENT_B>(current, current_base);
        let delta = match mode {
            LumaDifferenceMode::Absolute => current_luma.abs_diff(prev_luma),
            LumaDifferenceMode::CurrentBrighter => current_luma.saturating_sub(prev_luma),
            LumaDifferenceMode::CurrentDarker => prev_luma.saturating_sub(current_luma),
        };
        dst[x] = 0u8.wrapping_sub((delta > threshold) as u8);
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn combine_binary_mask_row_sse2(
    mode: BinaryMaskCombineMode,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    let len = lhs.len().min(rhs.len()).min(dst.len());
    let simd_len = len & !15;
    let zero = _mm_setzero_si128();
    let ones = _mm_cmpeq_epi8(zero, zero);
    let mut x = 0usize;
    while x < simd_len {
        let lhs = unsafe { _mm_loadu_si128(lhs.as_ptr().add(x) as *const __m128i) };
        let rhs = unsafe { _mm_loadu_si128(rhs.as_ptr().add(x) as *const __m128i) };
        let lhs_on = _mm_andnot_si128(_mm_cmpeq_epi8(lhs, zero), ones);
        let rhs_on = _mm_andnot_si128(_mm_cmpeq_epi8(rhs, zero), ones);
        let out = match mode {
            BinaryMaskCombineMode::And => _mm_and_si128(lhs_on, rhs_on),
            BinaryMaskCombineMode::Or => _mm_or_si128(lhs_on, rhs_on),
            BinaryMaskCombineMode::Xor => _mm_xor_si128(lhs_on, rhs_on),
            BinaryMaskCombineMode::Subtract => _mm_andnot_si128(rhs_on, lhs_on),
            BinaryMaskCombineMode::Replace => lhs_on,
        };
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, out) };
        x += 16;
    }
    while x < len {
        let lhs_on = lhs[x] != 0;
        let rhs_on = rhs[x] != 0;
        let on = match mode {
            BinaryMaskCombineMode::And => lhs_on && rhs_on,
            BinaryMaskCombineMode::Or => lhs_on || rhs_on,
            BinaryMaskCombineMode::Xor => lhs_on ^ rhs_on,
            BinaryMaskCombineMode::Subtract => lhs_on && !rhs_on,
            BinaryMaskCombineMode::Replace => lhs_on,
        };
        dst[x] = 0u8.wrapping_sub(on as u8);
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn invert_mask_row_sse2(row: &mut [u8]) {
    let simd_len = row.len() & !15;
    let ones = _mm_cmpeq_epi8(_mm_setzero_si128(), _mm_setzero_si128());
    let mut x = 0usize;
    while x < simd_len {
        let value = unsafe { _mm_loadu_si128(row.as_ptr().add(x) as *const __m128i) };
        let inverted = _mm_xor_si128(value, ones);
        unsafe { _mm_storeu_si128(row.as_mut_ptr().add(x) as *mut __m128i, inverted) };
        x += 16;
    }
    while x < row.len() {
        row[x] = 255u8.saturating_sub(row[x]);
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn binary_morphology_3x3_inner_row_sse2(
    mode: BinaryMorphology3x3Mode,
    prev: &[u8],
    curr: &[u8],
    next: &[u8],
    dst: &mut [u8],
) {
    let len = prev.len().min(curr.len()).min(next.len()).min(dst.len());
    if len < 3 {
        return;
    }
    let mut x = 1usize;
    while x + 16 < len {
        let p0 = unsafe { _mm_loadu_si128(prev.as_ptr().add(x - 1) as *const __m128i) };
        let p1 = unsafe { _mm_loadu_si128(prev.as_ptr().add(x) as *const __m128i) };
        let p2 = unsafe { _mm_loadu_si128(prev.as_ptr().add(x + 1) as *const __m128i) };
        let c0 = unsafe { _mm_loadu_si128(curr.as_ptr().add(x - 1) as *const __m128i) };
        let c1 = unsafe { _mm_loadu_si128(curr.as_ptr().add(x) as *const __m128i) };
        let c2 = unsafe { _mm_loadu_si128(curr.as_ptr().add(x + 1) as *const __m128i) };
        let n0 = unsafe { _mm_loadu_si128(next.as_ptr().add(x - 1) as *const __m128i) };
        let n1 = unsafe { _mm_loadu_si128(next.as_ptr().add(x) as *const __m128i) };
        let n2 = unsafe { _mm_loadu_si128(next.as_ptr().add(x + 1) as *const __m128i) };

        let dilated = nonzero_mask_sse2(_mm_or_si128(
            _mm_or_si128(_mm_or_si128(p0, p1), _mm_or_si128(p2, c0)),
            _mm_or_si128(_mm_or_si128(_mm_or_si128(c1, c2), _mm_or_si128(n0, n1)), n2),
        ));
        let out = match mode {
            BinaryMorphology3x3Mode::Dilate => dilated,
            BinaryMorphology3x3Mode::Erode => {
                erode_3x3_masks_sse2(p0, p1, p2, c0, c1, c2, n0, n1, n2)
            }
            BinaryMorphology3x3Mode::Gradient => {
                let eroded = erode_3x3_masks_sse2(p0, p1, p2, c0, c1, c2, n0, n1, n2);
                _mm_andnot_si128(eroded, dilated)
            }
        };
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, out) };
        x += 16;
    }
    while x < len - 1 {
        let dilated = prev[x - 1] != 0
            || prev[x] != 0
            || prev[x + 1] != 0
            || curr[x - 1] != 0
            || curr[x] != 0
            || curr[x + 1] != 0
            || next[x - 1] != 0
            || next[x] != 0
            || next[x + 1] != 0;
        let eroded = prev[x - 1] != 0
            && prev[x] != 0
            && prev[x + 1] != 0
            && curr[x - 1] != 0
            && curr[x] != 0
            && curr[x + 1] != 0
            && next[x - 1] != 0
            && next[x] != 0
            && next[x + 1] != 0;
        dst[x] = match mode {
            BinaryMorphology3x3Mode::Dilate => 0u8.wrapping_sub(dilated as u8),
            BinaryMorphology3x3Mode::Erode => 0u8.wrapping_sub(eroded as u8),
            BinaryMorphology3x3Mode::Gradient => 0u8.wrapping_sub((dilated && !eroded) as u8),
        };
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
#[inline]
fn nonzero_mask_sse2(value: __m128i) -> __m128i {
    _mm_andnot_si128(
        _mm_cmpeq_epi8(value, _mm_setzero_si128()),
        _mm_set1_epi8(-1),
    )
}

#[target_feature(enable = "sse2")]
#[inline]
#[allow(clippy::too_many_arguments)]
fn erode_3x3_masks_sse2(
    p0: __m128i,
    p1: __m128i,
    p2: __m128i,
    c0: __m128i,
    c1: __m128i,
    c2: __m128i,
    n0: __m128i,
    n1: __m128i,
    n2: __m128i,
) -> __m128i {
    let top = _mm_and_si128(
        nonzero_mask_sse2(p0),
        _mm_and_si128(nonzero_mask_sse2(p1), nonzero_mask_sse2(p2)),
    );
    let mid = _mm_and_si128(
        nonzero_mask_sse2(c0),
        _mm_and_si128(nonzero_mask_sse2(c1), nonzero_mask_sse2(c2)),
    );
    let bot = _mm_and_si128(
        nonzero_mask_sse2(n0),
        _mm_and_si128(nonzero_mask_sse2(n1), nonzero_mask_sse2(n2)),
    );
    _mm_and_si128(top, _mm_and_si128(mid, bot))
}

#[target_feature(enable = "ssse3")]
unsafe fn packed_luma_row_bpp3_ssse3<const R: i8, const G: i8, const B: i8, const ROUND: bool>(
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(src.len() / 3);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 3;
        let a = unsafe { _mm_loadu_si128(src.as_ptr().add(base) as *const __m128i) };
        let b = unsafe { _mm_loadu_si128(src.as_ptr().add(base + 16) as *const __m128i) };
        let c = unsafe { _mm_loadu_si128(src.as_ptr().add(base + 32) as *const __m128i) };

        let r = gather_bpp3_channel::<R>(a, b, c);
        let g = gather_bpp3_channel::<G>(a, b, c);
        let b = gather_bpp3_channel::<B>(a, b, c);
        let y = luma_16_u8_with_rounding::<ROUND>(r, g, b);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, y) };
        x += 16;
    }
    while x < len {
        let base = x * 3;
        dst[x] = if ROUND {
            scalar_packed_luma_rounded::<R, G, B>(src, base)
        } else {
            scalar_packed_luma::<R, G, B>(src, base)
        };
        x += 1;
    }
}

#[target_feature(enable = "ssse3")]
unsafe fn threshold_packed_luma_row_bpp3_ssse3<const R: i8, const G: i8, const B: i8>(
    level: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(src.len() / 3);
    let simd_len = len & !15;
    let threshold = threshold_sum_ge_vector(level);
    let sign = _mm_set1_epi16(i16::MIN);
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 3;
        let a = unsafe { _mm_loadu_si128(src.as_ptr().add(base) as *const __m128i) };
        let b = unsafe { _mm_loadu_si128(src.as_ptr().add(base + 16) as *const __m128i) };
        let c = unsafe { _mm_loadu_si128(src.as_ptr().add(base + 32) as *const __m128i) };
        let r = gather_bpp3_channel::<R>(a, b, c);
        let g = gather_bpp3_channel::<G>(a, b, c);
        let b = gather_bpp3_channel::<B>(a, b, c);
        let (lo, hi) = luma_sum_16_u16(r, g, b);
        let lo = _mm_cmpgt_epi16(_mm_xor_si128(lo, sign), threshold);
        let hi = _mm_cmpgt_epi16(_mm_xor_si128(hi, sign), threshold);
        unsafe {
            _mm_storeu_si128(
                dst.as_mut_ptr().add(x) as *mut __m128i,
                _mm_packs_epi16(lo, hi),
            )
        };
        x += 16;
    }
    while x < len {
        let base = x * 3;
        let sum = scalar_packed_luma_sum::<R, G, B>(src, base);
        dst[x] = 0u8.wrapping_sub((sum >= (u16::from(level) << 8)) as u8);
        x += 1;
    }
}

#[target_feature(enable = "ssse3")]
unsafe fn packed_luma_row_bpp4_ssse3<const R: i8, const G: i8, const B: i8, const ROUND: bool>(
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(src.len() / 4);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 4;
        let a = unsafe { _mm_loadu_si128(src.as_ptr().add(base) as *const __m128i) };
        let b = unsafe { _mm_loadu_si128(src.as_ptr().add(base + 16) as *const __m128i) };
        let c = unsafe { _mm_loadu_si128(src.as_ptr().add(base + 32) as *const __m128i) };
        let d = unsafe { _mm_loadu_si128(src.as_ptr().add(base + 48) as *const __m128i) };

        let r = gather_bpp4_channel::<R>(a, b, c, d);
        let g = gather_bpp4_channel::<G>(a, b, c, d);
        let b = gather_bpp4_channel::<B>(a, b, c, d);
        let y = luma_16_u8_with_rounding::<ROUND>(r, g, b);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, y) };
        x += 16;
    }
    while x < len {
        let base = x * 4;
        dst[x] = if ROUND {
            scalar_packed_luma_rounded::<R, G, B>(src, base)
        } else {
            scalar_packed_luma::<R, G, B>(src, base)
        };
        x += 1;
    }
}

#[target_feature(enable = "avx2")]
unsafe fn packed_luma_row_bpp4_avx2<const R: i8, const G: i8, const B: i8, const ROUND: bool>(
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(src.len() / 4);
    let simd_len = len & !7;
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 4;
        let pixels = unsafe { _mm256_loadu_si256(src.as_ptr().add(base) as *const __m256i) };
        let mut sums = luma_sum_8_packed4_u16::<R, G, B>(pixels);
        if ROUND {
            sums = _mm256_add_epi16(sums, _mm256_set1_epi16(128));
        }
        let values = _mm256_srli_epi16::<8>(sums);
        let packed = _mm256_packus_epi16(values, _mm256_setzero_si256());
        let packed = _mm256_permute4x64_epi64::<0xd8>(packed);
        unsafe {
            _mm_storel_epi64(
                dst.as_mut_ptr().add(x) as *mut __m128i,
                _mm256_castsi256_si128(packed),
            )
        };
        x += 8;
    }
    while x < len {
        let base = x * 4;
        dst[x] = if ROUND {
            scalar_packed_luma_rounded::<R, G, B>(src, base)
        } else {
            scalar_packed_luma::<R, G, B>(src, base)
        };
        x += 1;
    }
}

#[target_feature(enable = "ssse3")]
unsafe fn threshold_packed_luma_row_bpp4_ssse3<const R: i8, const G: i8, const B: i8>(
    level: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(src.len() / 4);
    let simd_len = len & !3;
    let threshold = threshold_sum_ge_vector(level);
    let sign = _mm_set1_epi16(i16::MIN);
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 4;
        let pixels = unsafe { _mm_loadu_si128(src.as_ptr().add(base) as *const __m128i) };
        let sums = luma_sum_4_packed4_u16::<R, G, B>(pixels);
        let mask = _mm_cmpgt_epi16(_mm_xor_si128(sums, sign), threshold);
        let packed = _mm_packs_epi16(mask, _mm_setzero_si128());
        let bits = _mm_cvtsi128_si32(packed);
        unsafe { (dst.as_mut_ptr().add(x) as *mut i32).write_unaligned(bits) };
        x += 4;
    }
    while x < len {
        let base = x * 4;
        let sum = scalar_packed_luma_sum::<R, G, B>(src, base);
        dst[x] = 0u8.wrapping_sub((sum >= (u16::from(level) << 8)) as u8);
        x += 1;
    }
}

#[target_feature(enable = "avx2")]
unsafe fn threshold_packed_luma_row_bpp4_avx2<const R: i8, const G: i8, const B: i8>(
    level: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(src.len() / 4);
    let simd_len = len & !7;
    let threshold = threshold_sum_ge_vector256(level);
    let sign = _mm256_set1_epi16(i16::MIN);
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 4;
        let pixels = unsafe { _mm256_loadu_si256(src.as_ptr().add(base) as *const __m256i) };
        let sums = luma_sum_8_packed4_u16::<R, G, B>(pixels);
        let mask = _mm256_cmpgt_epi16(_mm256_xor_si256(sums, sign), threshold);
        let packed = _mm256_packs_epi16(mask, _mm256_setzero_si256());
        let packed = _mm256_permute4x64_epi64::<0xd8>(packed);
        unsafe {
            _mm_storel_epi64(
                dst.as_mut_ptr().add(x) as *mut __m128i,
                _mm256_castsi256_si128(packed),
            )
        };
        x += 8;
    }
    while x < len {
        let base = x * 4;
        let sum = scalar_packed_luma_sum::<R, G, B>(src, base);
        dst[x] = 0u8.wrapping_sub((sum >= (u16::from(level) << 8)) as u8);
        x += 1;
    }
}

#[target_feature(enable = "avx2")]
#[inline]
fn luma_sum_8_packed4_u16<const R: i8, const G: i8, const B: i8>(pixels: __m256i) -> __m256i {
    let (weights0, weights1) = if R == 0 && G == 1 && B == 2 {
        (
            _mm256_setr_epi8(
                38, 75, 14, 0, 38, 75, 14, 0, 38, 75, 14, 0, 38, 75, 14, 0, 38, 75, 14, 0, 38, 75,
                14, 0, 38, 75, 14, 0, 38, 75, 14, 0,
            ),
            _mm256_setr_epi8(
                39, 75, 15, 0, 39, 75, 15, 0, 39, 75, 15, 0, 39, 75, 15, 0, 39, 75, 15, 0, 39, 75,
                15, 0, 39, 75, 15, 0, 39, 75, 15, 0,
            ),
        )
    } else {
        (
            _mm256_setr_epi8(
                14, 75, 38, 0, 14, 75, 38, 0, 14, 75, 38, 0, 14, 75, 38, 0, 14, 75, 38, 0, 14, 75,
                38, 0, 14, 75, 38, 0, 14, 75, 38, 0,
            ),
            _mm256_setr_epi8(
                15, 75, 39, 0, 15, 75, 39, 0, 15, 75, 39, 0, 15, 75, 39, 0, 15, 75, 39, 0, 15, 75,
                39, 0, 15, 75, 39, 0, 15, 75, 39, 0,
            ),
        )
    };
    let partial = _mm256_add_epi16(
        _mm256_maddubs_epi16(pixels, weights0),
        _mm256_maddubs_epi16(pixels, weights1),
    );
    let sums = _mm256_hadd_epi16(partial, _mm256_setzero_si256());
    _mm256_permute4x64_epi64::<0xd8>(sums)
}

#[target_feature(enable = "ssse3")]
#[inline]
fn luma_sum_4_packed4_u16<const R: i8, const G: i8, const B: i8>(pixels: __m128i) -> __m128i {
    let (weights0, weights1) = if R == 0 && G == 1 && B == 2 {
        (
            _mm_setr_epi8(38, 75, 14, 0, 38, 75, 14, 0, 38, 75, 14, 0, 38, 75, 14, 0),
            _mm_setr_epi8(39, 75, 15, 0, 39, 75, 15, 0, 39, 75, 15, 0, 39, 75, 15, 0),
        )
    } else {
        (
            _mm_setr_epi8(14, 75, 38, 0, 14, 75, 38, 0, 14, 75, 38, 0, 14, 75, 38, 0),
            _mm_setr_epi8(15, 75, 39, 0, 15, 75, 39, 0, 15, 75, 39, 0, 15, 75, 39, 0),
        )
    };
    let partial = _mm_add_epi16(
        _mm_maddubs_epi16(pixels, weights0),
        _mm_maddubs_epi16(pixels, weights1),
    );
    _mm_hadd_epi16(partial, _mm_setzero_si128())
}

#[target_feature(enable = "ssse3")]
#[inline]
fn threshold_sum_ge_vector(level: u8) -> __m128i {
    let sign = _mm_set1_epi16(i16::MIN);
    let cutoff = (u16::from(level) << 8).wrapping_sub(1);
    _mm_xor_si128(_mm_set1_epi16(cutoff as i16), sign)
}

#[target_feature(enable = "avx2")]
#[inline]
fn threshold_sum_ge_vector256(level: u8) -> __m256i {
    let sign = _mm256_set1_epi16(i16::MIN);
    let cutoff = (u16::from(level) << 8).wrapping_sub(1);
    _mm256_xor_si256(_mm256_set1_epi16(cutoff as i16), sign)
}

#[target_feature(enable = "ssse3")]
fn gather_bpp4_channel<const C: i8>(a: __m128i, b: __m128i, c: __m128i, d: __m128i) -> __m128i {
    let mask = _mm_setr_epi8(
        C,
        C + 4,
        C + 8,
        C + 12,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
    );
    let a = _mm_cvtsi128_si32(_mm_shuffle_epi8(a, mask));
    let b = _mm_cvtsi128_si32(_mm_shuffle_epi8(b, mask));
    let c = _mm_cvtsi128_si32(_mm_shuffle_epi8(c, mask));
    let d = _mm_cvtsi128_si32(_mm_shuffle_epi8(d, mask));
    _mm_or_si128(
        _mm_or_si128(
            _mm_cvtsi32_si128(a),
            _mm_slli_si128::<4>(_mm_cvtsi32_si128(b)),
        ),
        _mm_or_si128(
            _mm_slli_si128::<8>(_mm_cvtsi32_si128(c)),
            _mm_slli_si128::<12>(_mm_cvtsi32_si128(d)),
        ),
    )
}

#[target_feature(enable = "ssse3")]
fn gather_bpp3_channel<const C: i8>(a: __m128i, b: __m128i, c: __m128i) -> __m128i {
    match C {
        0 => gather_bpp3_channel_masks::<6, 11>(
            a,
            b,
            c,
            _mm_setr_epi8(
                0, 3, 6, 9, 12, 15, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128,
            ),
            _mm_setr_epi8(
                2, 5, 8, 11, 14, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128,
            ),
            _mm_setr_epi8(
                1, 4, 7, 10, 13, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128,
            ),
        ),
        1 => gather_bpp3_channel_masks::<5, 11>(
            a,
            b,
            c,
            _mm_setr_epi8(
                1, 4, 7, 10, 13, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128,
            ),
            _mm_setr_epi8(
                0, 3, 6, 9, 12, 15, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128,
            ),
            _mm_setr_epi8(
                2, 5, 8, 11, 14, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128,
            ),
        ),
        _ => gather_bpp3_channel_masks::<5, 10>(
            a,
            b,
            c,
            _mm_setr_epi8(
                2, 5, 8, 11, 14, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128,
            ),
            _mm_setr_epi8(
                1, 4, 7, 10, 13, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128,
            ),
            _mm_setr_epi8(
                0, 3, 6, 9, 12, 15, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128,
            ),
        ),
    }
}

#[target_feature(enable = "ssse3")]
fn gather_bpp3_channel_masks<const SHIFT_B: i32, const SHIFT_C: i32>(
    a: __m128i,
    b: __m128i,
    c: __m128i,
    mask_a: __m128i,
    mask_b: __m128i,
    mask_c: __m128i,
) -> __m128i {
    _mm_or_si128(
        _mm_or_si128(
            _mm_shuffle_epi8(a, mask_a),
            _mm_slli_si128::<SHIFT_B>(_mm_shuffle_epi8(b, mask_b)),
        ),
        _mm_slli_si128::<SHIFT_C>(_mm_shuffle_epi8(c, mask_c)),
    )
}

#[target_feature(enable = "ssse3")]
fn luma_sum_16_u16(r: __m128i, g: __m128i, b: __m128i) -> (__m128i, __m128i) {
    let zero = _mm_setzero_si128();
    let wb = _mm_set1_epi16(29);
    let rg_weights0 = _mm_setr_epi8(
        38, 75, 38, 75, 38, 75, 38, 75, 38, 75, 38, 75, 38, 75, 38, 75,
    );
    let rg_weights1 = _mm_setr_epi8(
        39, 75, 39, 75, 39, 75, 39, 75, 39, 75, 39, 75, 39, 75, 39, 75,
    );

    let rg_lo = _mm_unpacklo_epi8(r, g);
    let rg_hi = _mm_unpackhi_epi8(r, g);
    let b_lo = _mm_unpacklo_epi8(b, zero);
    let b_hi = _mm_unpackhi_epi8(b, zero);

    let lo = _mm_add_epi16(
        _mm_add_epi16(
            _mm_maddubs_epi16(rg_lo, rg_weights0),
            _mm_maddubs_epi16(rg_lo, rg_weights1),
        ),
        _mm_mullo_epi16(b_lo, wb),
    );
    let hi = _mm_add_epi16(
        _mm_add_epi16(
            _mm_maddubs_epi16(rg_hi, rg_weights0),
            _mm_maddubs_epi16(rg_hi, rg_weights1),
        ),
        _mm_mullo_epi16(b_hi, wb),
    );
    (lo, hi)
}

#[target_feature(enable = "ssse3")]
fn luma_16_u8(r: __m128i, g: __m128i, b: __m128i) -> __m128i {
    let (lo, hi) = luma_sum_16_u16(r, g, b);
    let lo = _mm_srli_epi16::<8>(lo);
    let hi = _mm_srli_epi16::<8>(hi);
    _mm_packus_epi16(lo, hi)
}

#[target_feature(enable = "ssse3")]
fn luma_16_u8_with_rounding<const ROUND: bool>(r: __m128i, g: __m128i, b: __m128i) -> __m128i {
    if !ROUND {
        return luma_16_u8(r, g, b);
    }
    let (lo, hi) = luma_sum_16_u16(r, g, b);
    let rounding = _mm_set1_epi16(128);
    let lo = _mm_srli_epi16::<8>(_mm_add_epi16(lo, rounding));
    let hi = _mm_srli_epi16::<8>(_mm_add_epi16(hi, rounding));
    _mm_packus_epi16(lo, hi)
}
