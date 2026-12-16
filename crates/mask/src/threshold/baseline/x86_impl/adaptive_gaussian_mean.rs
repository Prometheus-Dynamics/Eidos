pub(crate) fn adaptive_mean_box_offset_threshold_row_compact_runs_u16<const RADIUS: usize>(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u16],
    width: usize,
    offset: i16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    if src_stride != 1
        || !(4..=7).contains(&RADIUS)
        || !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2)
    {
        return RADIUS.min(width);
    }
    let Ok(offset) = u16::try_from(offset.saturating_add(1)) else {
        return RADIUS.min(width);
    };
    let len = width
        .min(src_data.len() / src_stride)
        .min(column_sums.len());
    eidos_frame::backend_tally::note(Backend::X86Sse2, width);
    unsafe {
        adaptive_mean_box_offset_threshold_row_compact_runs_u16_sse2::<RADIUS>(
            src_data,
            column_sums,
            len,
            offset,
            polarity,
            run_start,
            runs,
        )
    }
}

pub(crate) fn adaptive_mean_radius3_offset_threshold_row_bitmask_u16(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u16],
    width: usize,
    offset: i16,
    polarity: ThresholdPolarity,
    row_words: &mut [u64],
) -> usize {
    if src_stride != 1 {
        return 3;
    }
    let Ok(offset) = u16::try_from(offset.saturating_add(1)) else {
        return 3;
    };
    let len = width.min(column_sums.len()).min(src_data.len());
    if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) {
        eidos_frame::backend_tally::note(Backend::X86Avx2, width);
        unsafe {
            return adaptive_mean_radius3_offset_threshold_row_bitmask_u16_avx2(
                src_data,
                column_sums,
                len,
                offset,
                polarity,
                row_words,
            );
        }
    }
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 3;
    }
    eidos_frame::backend_tally::note(Backend::X86Sse2, width);
    unsafe {
        adaptive_mean_radius3_offset_threshold_row_bitmask_u16_sse2(
            src_data,
            column_sums,
            len,
            offset,
            polarity,
            row_words,
        )
    }
}

pub(crate) fn adaptive_gaussian_radius3_offset5_threshold_row_u16(
    src_data: &[u8],
    src_stride: usize,
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    row3: &[u16],
    row4: &[u16],
    row5: &[u16],
    row6: &[u16],
    dst_data: &mut [u8],
    width: usize,
) -> usize {
    if src_stride != 1
        || !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2)
    {
        return 3;
    }
    let len = width
        .min(src_data.len())
        .min(row0.len())
        .min(row1.len())
        .min(row2.len())
        .min(row3.len())
        .min(row4.len())
        .min(row5.len())
        .min(row6.len())
        .min(dst_data.len());
    eidos_frame::backend_tally::note(Backend::X86Avx2, width);
    unsafe {
        adaptive_gaussian_radius3_offset5_threshold_row_u16_avx2(
            src_data, row0, row1, row2, row3, row4, row5, row6, dst_data, len,
        )
    }
}

#[target_feature(enable = "avx2")]
unsafe fn adaptive_gaussian_radius3_offset5_threshold_row_u16_avx2(
    src_data: &[u8],
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    row3: &[u16],
    row4: &[u16],
    row5: &[u16],
    row6: &[u16],
    dst_data: &mut [u8],
    width: usize,
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = _mm256_set1_epi32(2048);
    let offset_term = _mm256_set1_epi32(24_576);
    let full_weight = _mm256_set1_epi32(4096);
    let mut x = RADIUS;
    while x + 8 <= interior_end {
        let window = weighted_radius3_sum_u16x8_avx2(row0, row1, row2, row3, row4, row5, row6, x);
        let lhs = _mm256_add_epi32(window, half_count);
        let src = unsafe { _mm_loadl_epi64(src_data.as_ptr().add(x) as *const __m128i) };
        let src = _mm256_cvtepu8_epi32(src);
        let upper = _mm256_add_epi32(_mm256_mullo_epi32(src, full_weight), offset_term);
        let mask = _mm256_movemask_ps(_mm256_castsi256_ps(_mm256_cmpgt_epi32(upper, lhs)));
        for lane in 0..8 {
            dst_data[x + lane] = 0u8.wrapping_sub(((mask >> lane) & 1) as u8);
        }
        x += 8;
    }
    x
}

#[target_feature(enable = "avx2")]
fn weighted_radius3_sum_u16x8_avx2(
    row0: &[u16],
    row1: &[u16],
    row2: &[u16],
    row3: &[u16],
    row4: &[u16],
    row5: &[u16],
    row6: &[u16],
    x: usize,
) -> __m256i {
    let r0 = load_u16x8_as_u32_avx2(row0, x);
    let r1 = load_u16x8_as_u32_avx2(row1, x);
    let r2 = load_u16x8_as_u32_avx2(row2, x);
    let r3 = load_u16x8_as_u32_avx2(row3, x);
    let r4 = load_u16x8_as_u32_avx2(row4, x);
    let r5 = load_u16x8_as_u32_avx2(row5, x);
    let r6 = load_u16x8_as_u32_avx2(row6, x);
    _mm256_add_epi32(
        _mm256_add_epi32(
            _mm256_add_epi32(r0, r6),
            _mm256_add_epi32(
                _mm256_mullo_epi32(r1, _mm256_set1_epi32(6)),
                _mm256_mullo_epi32(r5, _mm256_set1_epi32(6)),
            ),
        ),
        _mm256_add_epi32(
            _mm256_add_epi32(
                _mm256_mullo_epi32(r2, _mm256_set1_epi32(15)),
                _mm256_mullo_epi32(r4, _mm256_set1_epi32(15)),
            ),
            _mm256_mullo_epi32(r3, _mm256_set1_epi32(20)),
        ),
    )
}

#[target_feature(enable = "avx2")]
fn load_u16x8_as_u32_avx2(values: &[u16], x: usize) -> __m256i {
    let packed = unsafe { _mm_loadu_si128(values.as_ptr().add(x) as *const __m128i) };
    _mm256_cvtepu16_epi32(packed)
}

#[target_feature(enable = "avx2")]
unsafe fn adaptive_mean_radius3_offset5_threshold_row_u16_avx2(
    src_data: &[u8],
    column_sums: &[u16],
    dst_data: &mut [u8],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = _mm256_set1_epi16(24);
    let offset_term = _mm256_set1_epi16((offset.saturating_mul(49)) as i16);
    let byte_mask = _mm256_set1_epi16(255);
    let zero = _mm256_setzero_si256();
    let invert_mask = match polarity {
        ThresholdPolarity::Binary => _mm256_setzero_si256(),
        ThresholdPolarity::BinaryInv => _mm256_set1_epi8(-1),
    };
    let mut x = RADIUS;
    while x + 16 <= interior_end {
        let c0 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x - 3) as *const __m256i) };
        let c1 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x - 2) as *const __m256i) };
        let c2 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x - 1) as *const __m256i) };
        let c3 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x) as *const __m256i) };
        let c4 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x + 1) as *const __m256i) };
        let c5 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x + 2) as *const __m256i) };
        let c6 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x + 3) as *const __m256i) };
        let window = _mm256_add_epi16(
            _mm256_add_epi16(_mm256_add_epi16(c0, c1), _mm256_add_epi16(c2, c3)),
            _mm256_add_epi16(_mm256_add_epi16(c4, c5), c6),
        );
        let lhs = _mm256_add_epi16(window, half_count);
        let src = unsafe { _mm_loadu_si128(src_data.as_ptr().add(x) as *const __m128i) };
        let src = _mm256_cvtepu8_epi16(src);
        let upper = _mm256_add_epi16(mul_u16_by_49_avx2(src), offset_term);
        let mask = _mm256_and_si256(_mm256_cmpgt_epi16(upper, lhs), byte_mask);
        let packed = _mm256_packus_epi16(mask, zero);
        let packed = _mm256_xor_si256(packed, invert_mask);
        let lo = _mm256_castsi256_si128(packed);
        let hi = _mm256_extracti128_si256::<1>(packed);
        unsafe {
            _mm_storel_epi64(dst_data.as_mut_ptr().add(x) as *mut __m128i, lo);
            _mm_storel_epi64(dst_data.as_mut_ptr().add(x + 8) as *mut __m128i, hi);
        }
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
pub(super) unsafe fn adaptive_mean_radius3_offset5_threshold_row_u16_sse2(
    src_data: &[u8],
    column_sums: &[u16],
    dst_data: &mut [u8],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = _mm_set1_epi16(24);
    let offset_term = _mm_set1_epi16((offset.saturating_mul(49)) as i16);
    let byte_mask = _mm_set1_epi16(255);
    let zero = _mm_setzero_si128();
    let invert_mask = match polarity {
        ThresholdPolarity::Binary => _mm_setzero_si128(),
        ThresholdPolarity::BinaryInv => _mm_set1_epi8(-1),
    };
    let mut x = RADIUS;
    while x + 8 <= interior_end {
        let c0 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x - 3) as *const __m128i) };
        let c1 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x - 2) as *const __m128i) };
        let c2 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x - 1) as *const __m128i) };
        let c3 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x) as *const __m128i) };
        let c4 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x + 1) as *const __m128i) };
        let c5 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x + 2) as *const __m128i) };
        let c6 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x + 3) as *const __m128i) };
        let window = _mm_add_epi16(
            _mm_add_epi16(_mm_add_epi16(c0, c1), _mm_add_epi16(c2, c3)),
            _mm_add_epi16(_mm_add_epi16(c4, c5), c6),
        );
        let lhs = _mm_add_epi16(window, half_count);
        let src = unsafe { _mm_loadl_epi64(src_data.as_ptr().add(x) as *const __m128i) };
        let src = _mm_unpacklo_epi8(src, zero);
        let upper = _mm_add_epi16(mul_u16_by_49(src), offset_term);
        let mask = _mm_and_si128(_mm_cmpgt_epi16(upper, lhs), byte_mask);
        let packed = _mm_packus_epi16(mask, zero);
        let packed = _mm_xor_si128(packed, invert_mask);
        unsafe { _mm_storel_epi64(dst_data.as_mut_ptr().add(x) as *mut __m128i, packed) };
        x += 8;
    }
    x
}

/// The AVX2 row of [`adaptive_mean_radius3_offset5_threshold_row_u16_avx2`]
/// emitting foreground runs instead of mask bytes: same compare, same
/// pixels, 16 per step, with the foreground bits gathered into 64-pixel
/// words before runs are cut from them.
#[target_feature(enable = "avx2")]
unsafe fn adaptive_mean_radius3_offset_threshold_row_compact_runs_u16_avx2(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = _mm256_set1_epi16(24);
    let offset_term = _mm256_set1_epi16((offset.saturating_mul(49)) as i16);
    let byte_mask = _mm256_set1_epi16(255);
    let zero = _mm256_setzero_si256();
    let invert_mask = match polarity {
        ThresholdPolarity::Binary => _mm256_setzero_si256(),
        ThresholdPolarity::BinaryInv => _mm256_set1_epi8(-1),
    };
    let block_bits = |x: usize| {
        // SAFETY: AVX2 is enabled on this function; callers keep `x >= 3`
        // and `x + 16 <= width - 3` with `width <= column_sums.len()` and
        // `width <= src_data.len()`, as the helper needs.
        unsafe {
            radius3_block_bits_avx2(
                src_data,
                column_sums,
                x,
                half_count,
                offset_term,
                byte_mask,
                zero,
                invert_mask,
            )
        }
    };
    let mut x = RADIUS;
    let (mut word, mut filled, mut word_x) = (0u64, 0u32, x);
    while x + 16 <= interior_end {
        word |= block_bits(x) << filled;
        filled += 16;
        if filled == 64 {
            crate::types::append_bit_runs(word, 64, word_x, run_start, runs);
            word = 0;
            filled = 0;
            word_x = x + 16;
        }
        x += 16;
    }
    // The last interior pixels from one block ending at the interior's end,
    // which overlaps pixels already emitted: only its new lanes are kept
    // (`filled` is at most 48 here, so they fit the word).
    if x < interior_end && interior_end >= RADIUS + 16 {
        let block_x = interior_end - 16;
        word |= (block_bits(block_x) >> (x - block_x)) << filled;
        filled += (interior_end - x) as u32;
        x = interior_end;
    }
    if filled != 0 {
        crate::types::append_bit_runs(word, filled as usize, word_x, run_start, runs);
    }
    x
}

/// The foreground bits of the 16 radius-3 pixels at `x` (bit `i` is pixel
/// `x + i`) for [`adaptive_mean_radius3_offset_threshold_row_compact_runs_u16_avx2`].
///
/// # Safety
///
/// AVX2 must be available, `x >= 3`, and `x + 19 <= column_sums.len()` and
/// `x + 16 <= src_data.len()`, so the 16-lane column loads at
/// `x - 3 ..= x + 3` and the 16-byte source load at `x` stay in bounds.
#[allow(clippy::too_many_arguments)]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn radius3_block_bits_avx2(
    src_data: &[u8],
    column_sums: &[u16],
    x: usize,
    half_count: __m256i,
    offset_term: __m256i,
    byte_mask: __m256i,
    zero: __m256i,
    invert_mask: __m256i,
) -> u64 {
    // SAFETY: the caller keeps the loads in bounds (see above).
    let (c0, c1, c2, c3, c4, c5, c6, src) = unsafe {
        (
            _mm256_loadu_si256(column_sums.as_ptr().add(x - 3) as *const __m256i),
            _mm256_loadu_si256(column_sums.as_ptr().add(x - 2) as *const __m256i),
            _mm256_loadu_si256(column_sums.as_ptr().add(x - 1) as *const __m256i),
            _mm256_loadu_si256(column_sums.as_ptr().add(x) as *const __m256i),
            _mm256_loadu_si256(column_sums.as_ptr().add(x + 1) as *const __m256i),
            _mm256_loadu_si256(column_sums.as_ptr().add(x + 2) as *const __m256i),
            _mm256_loadu_si256(column_sums.as_ptr().add(x + 3) as *const __m256i),
            _mm_loadu_si128(src_data.as_ptr().add(x) as *const __m128i),
        )
    };
    let window = _mm256_add_epi16(
        _mm256_add_epi16(_mm256_add_epi16(c0, c1), _mm256_add_epi16(c2, c3)),
        _mm256_add_epi16(_mm256_add_epi16(c4, c5), c6),
    );
    let lhs = _mm256_add_epi16(window, half_count);
    let src = _mm256_cvtepu8_epi16(src);
    let upper = _mm256_add_epi16(mul_u16_by_49_avx2(src), offset_term);
    let mask = _mm256_and_si256(_mm256_cmpgt_epi16(upper, lhs), byte_mask);
    let packed = _mm256_xor_si256(_mm256_packus_epi16(mask, zero), invert_mask);
    // `packus` leaves pixels x..x+8 in bytes 0..8 and x+8..x+16 in bytes
    // 16..24; the zero halves XOR to all-ones under `BinaryInv`, so only
    // those two byte groups are read.
    let lanes = _mm256_movemask_epi8(packed) as u32;
    u64::from((lanes & 0xff) | ((lanes >> 8) & 0xff00))
}

#[target_feature(enable = "sse2")]
pub(super) unsafe fn adaptive_mean_radius3_offset_threshold_row_compact_runs_u16_sse2(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = _mm_set1_epi16(24);
    let offset_term = _mm_set1_epi16((offset.saturating_mul(49)) as i16);
    let byte_mask = _mm_set1_epi16(255);
    let zero = _mm_setzero_si128();
    let invert_mask = match polarity {
        ThresholdPolarity::Binary => _mm_setzero_si128(),
        ThresholdPolarity::BinaryInv => _mm_set1_epi8(-1),
    };
    let mut x = RADIUS;
    while x + 8 <= interior_end {
        let c0 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x - 3) as *const __m128i) };
        let c1 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x - 2) as *const __m128i) };
        let c2 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x - 1) as *const __m128i) };
        let c3 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x) as *const __m128i) };
        let c4 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x + 1) as *const __m128i) };
        let c5 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x + 2) as *const __m128i) };
        let c6 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x + 3) as *const __m128i) };
        let window = _mm_add_epi16(
            _mm_add_epi16(_mm_add_epi16(c0, c1), _mm_add_epi16(c2, c3)),
            _mm_add_epi16(_mm_add_epi16(c4, c5), c6),
        );
        let lhs = _mm_add_epi16(window, half_count);
        let src = unsafe { _mm_loadl_epi64(src_data.as_ptr().add(x) as *const __m128i) };
        let src = _mm_unpacklo_epi8(src, zero);
        let upper = _mm_add_epi16(mul_u16_by_49(src), offset_term);
        let mask = _mm_and_si128(_mm_cmpgt_epi16(upper, lhs), byte_mask);
        let packed = _mm_xor_si128(_mm_packus_epi16(mask, zero), invert_mask);
        let bits = (_mm_movemask_epi8(packed) as u32) & 0xff;
        append_run_bits::<8>(bits, x, run_start, runs);
        x += 8;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn adaptive_mean_box_offset_threshold_row_compact_runs_u16_sse2<const RADIUS: usize>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    if width <= RADIUS * 2 || !(4..=7).contains(&RADIUS) {
        return RADIUS.min(width);
    }
    let full_width = RADIUS * 2 + 1;
    // The comparison below is unsigned 16-bit: both sides have to fit.
    if (u32::from(offset) + 255) * (full_width * full_width) as u32 > u32::from(u16::MAX) {
        return RADIUS.min(width);
    }
    let count = (full_width * full_width) as i16;
    let interior_end = width - RADIUS;
    let half_count = _mm_set1_epi16(count / 2);
    let count_vec = _mm_set1_epi16(count);
    let offset_term = _mm_set1_epi16((offset.saturating_mul(count as u16)) as i16);
    let byte_mask = _mm_set1_epi16(255);
    let zero = _mm_setzero_si128();
    let invert_mask = match polarity {
        ThresholdPolarity::Binary => _mm_setzero_si128(),
        ThresholdPolarity::BinaryInv => _mm_set1_epi8(-1),
    };
    let mut x = RADIUS;
    while x + 8 <= interior_end {
        let mut window = _mm_setzero_si128();
        let base = x - RADIUS;
        for i in 0..full_width {
            let c =
                unsafe { _mm_loadu_si128(column_sums.as_ptr().add(base + i) as *const __m128i) };
            window = _mm_add_epi16(window, c);
        }
        let lhs = _mm_add_epi16(window, half_count);
        let src = unsafe { _mm_loadl_epi64(src_data.as_ptr().add(x) as *const __m128i) };
        let src = _mm_unpacklo_epi8(src, zero);
        let upper = _mm_add_epi16(_mm_mullo_epi16(src, count_vec), offset_term);
        // Radius 6 and 7 windows pass i16::MAX: compare as unsigned.
        let sign = _mm_set1_epi16(i16::MIN);
        let mask = _mm_and_si128(
            _mm_cmpgt_epi16(_mm_xor_si128(upper, sign), _mm_xor_si128(lhs, sign)),
            byte_mask,
        );
        let packed = _mm_xor_si128(_mm_packus_epi16(mask, zero), invert_mask);
        let bits = (_mm_movemask_epi8(packed) as u32) & 0xff;
        append_run_bits::<8>(bits, x, run_start, runs);
        x += 8;
    }
    x
}

#[target_feature(enable = "avx2")]
unsafe fn adaptive_mean_radius3_offset_threshold_row_bitmask_u16_avx2(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
    row_words: &mut [u64],
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = _mm256_set1_epi16(24);
    let offset_term = _mm256_set1_epi16((offset.saturating_mul(49)) as i16);
    let byte_mask = _mm256_set1_epi16(255);
    let zero = _mm256_setzero_si256();
    let invert_mask = match polarity {
        ThresholdPolarity::Binary => _mm256_setzero_si256(),
        ThresholdPolarity::BinaryInv => _mm256_set1_epi8(-1),
    };
    let mut x = RADIUS;
    while x + 16 <= interior_end {
        let c0 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x - 3) as *const __m256i) };
        let c1 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x - 2) as *const __m256i) };
        let c2 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x - 1) as *const __m256i) };
        let c3 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x) as *const __m256i) };
        let c4 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x + 1) as *const __m256i) };
        let c5 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x + 2) as *const __m256i) };
        let c6 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x + 3) as *const __m256i) };
        let window = _mm256_add_epi16(
            _mm256_add_epi16(_mm256_add_epi16(c0, c1), _mm256_add_epi16(c2, c3)),
            _mm256_add_epi16(_mm256_add_epi16(c4, c5), c6),
        );
        let lhs = _mm256_add_epi16(window, half_count);
        let src = unsafe { _mm_loadu_si128(src_data.as_ptr().add(x) as *const __m128i) };
        let src = _mm256_cvtepu8_epi16(src);
        let upper = _mm256_add_epi16(mul_u16_by_49_avx2(src), offset_term);
        let mask = _mm256_and_si256(_mm256_cmpgt_epi16(upper, lhs), byte_mask);
        let packed = _mm256_xor_si256(_mm256_packus_epi16(mask, zero), invert_mask);
        let lo = _mm256_castsi256_si128(packed);
        let hi = _mm256_extracti128_si256::<1>(packed);
        let bits = ((_mm_movemask_epi8(lo) as u64) & 0xff)
            | (((_mm_movemask_epi8(hi) as u64) & 0xff) << 8);
        or_row_bits(row_words, x, bits);
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
pub(super) unsafe fn adaptive_mean_radius3_offset_threshold_row_bitmask_u16_sse2(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
    row_words: &mut [u64],
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = _mm_set1_epi16(24);
    let offset_term = _mm_set1_epi16((offset.saturating_mul(49)) as i16);
    let byte_mask = _mm_set1_epi16(255);
    let zero = _mm_setzero_si128();
    let invert_mask = match polarity {
        ThresholdPolarity::Binary => _mm_setzero_si128(),
        ThresholdPolarity::BinaryInv => _mm_set1_epi8(-1),
    };
    let mut x = RADIUS;
    while x + 8 <= interior_end {
        let c0 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x - 3) as *const __m128i) };
        let c1 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x - 2) as *const __m128i) };
        let c2 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x - 1) as *const __m128i) };
        let c3 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x) as *const __m128i) };
        let c4 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x + 1) as *const __m128i) };
        let c5 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x + 2) as *const __m128i) };
        let c6 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x + 3) as *const __m128i) };
        let window = _mm_add_epi16(
            _mm_add_epi16(_mm_add_epi16(c0, c1), _mm_add_epi16(c2, c3)),
            _mm_add_epi16(_mm_add_epi16(c4, c5), c6),
        );
        let lhs = _mm_add_epi16(window, half_count);
        let src = unsafe { _mm_loadl_epi64(src_data.as_ptr().add(x) as *const __m128i) };
        let src = _mm_unpacklo_epi8(src, zero);
        let upper = _mm_add_epi16(mul_u16_by_49(src), offset_term);
        let mask = _mm_and_si128(_mm_cmpgt_epi16(upper, lhs), byte_mask);
        let packed = _mm_xor_si128(_mm_packus_epi16(mask, zero), invert_mask);
        let bits = (_mm_movemask_epi8(packed) as u64) & 0xff;
        or_row_bits(row_words, x, bits);
        x += 8;
    }
    x
}

#[inline(always)]
fn or_row_bits(row_words: &mut [u64], x: usize, bits: u64) {
    let word_index = x >> 6;
    let shift = x & 63;
    if let Some(word) = row_words.get_mut(word_index) {
        *word |= bits << shift;
    }
    if shift != 0 && let Some(word) = row_words.get_mut(word_index + 1) {
        *word |= bits >> (64 - shift);
    }
}

#[inline]
fn append_run_bits<const LANES: u32>(
    bits: u32,
    base_x: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) {
    const NO_RUN: usize = usize::MAX;
    let lane_mask = (1u32 << LANES) - 1;
    // Walk only the lanes where foreground flips; lane -1 is the open run.
    let bits = bits & lane_mask;
    let open = u32::from(*run_start != NO_RUN);
    let mut transitions = (bits ^ ((bits << 1) | open)) & lane_mask;
    while transitions != 0 {
        let lane = transitions.trailing_zeros() as usize;
        let x = base_x + lane;
        if *run_start == NO_RUN {
            *run_start = x;
        } else {
            runs.push_run_reserved(RowRun {
                start_x: *run_start as u16,
                end_x: x as u16,
            });
            *run_start = NO_RUN;
        }
        transitions &= transitions - 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn adaptive_mean_radius3_offset5_threshold_row_u16_strided2_sse2(
    src_data: &[u8],
    column_sums: &[u16],
    dst_data: &mut [u8],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = _mm_set1_epi16(24);
    let offset_term = _mm_set1_epi16((offset.saturating_mul(49)) as i16);
    let byte_mask = _mm_set1_epi16(255);
    let zero = _mm_setzero_si128();
    let invert_mask = match polarity {
        ThresholdPolarity::Binary => _mm_setzero_si128(),
        ThresholdPolarity::BinaryInv => _mm_set1_epi8(-1),
    };
    let mut x = RADIUS;
    while x + 8 <= interior_end {
        let c0 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x - 3) as *const __m128i) };
        let c1 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x - 2) as *const __m128i) };
        let c2 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x - 1) as *const __m128i) };
        let c3 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x) as *const __m128i) };
        let c4 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x + 1) as *const __m128i) };
        let c5 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x + 2) as *const __m128i) };
        let c6 = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x + 3) as *const __m128i) };
        let window = _mm_add_epi16(
            _mm_add_epi16(_mm_add_epi16(c0, c1), _mm_add_epi16(c2, c3)),
            _mm_add_epi16(_mm_add_epi16(c4, c5), c6),
        );
        let lhs = _mm_add_epi16(window, half_count);
        let src = unsafe { _mm_loadu_si128(src_data.as_ptr().add(x * 2) as *const __m128i) };
        let src = _mm_and_si128(src, byte_mask);
        let upper = _mm_add_epi16(mul_u16_by_49(src), offset_term);
        let mask = _mm_and_si128(_mm_cmpgt_epi16(upper, lhs), byte_mask);
        let packed = _mm_packus_epi16(mask, zero);
        let packed = _mm_xor_si128(packed, invert_mask);
        unsafe { _mm_storel_epi64(dst_data.as_mut_ptr().add(x) as *mut __m128i, packed) };
        x += 8;
    }
    x
}

#[target_feature(enable = "sse2")]
fn mul_u16_by_49(value: __m128i) -> __m128i {
    _mm_add_epi16(
        _mm_add_epi16(_mm_slli_epi16(value, 5), _mm_slli_epi16(value, 4)),
        value,
    )
}

#[target_feature(enable = "avx2")]
fn mul_u16_by_49_avx2(value: __m256i) -> __m256i {
    _mm256_add_epi16(
        _mm256_add_epi16(_mm256_slli_epi16(value, 5), _mm256_slli_epi16(value, 4)),
        value,
    )
}

#[target_feature(enable = "sse2")]
fn mul_u16_by_6(value: __m128i) -> __m128i {
    _mm_add_epi16(_mm_slli_epi16(value, 2), _mm_slli_epi16(value, 1))
}

#[target_feature(enable = "sse2")]
fn mul_u16_by_15(value: __m128i) -> __m128i {
    _mm_sub_epi16(_mm_slli_epi16(value, 4), value)
}

#[target_feature(enable = "sse2")]
fn mul_u16_by_20(value: __m128i) -> __m128i {
    _mm_add_epi16(_mm_slli_epi16(value, 4), _mm_slli_epi16(value, 2))
}

pub(crate) fn classify_hysteresis_native_row(
    data: &[u8],
    low: u8,
    high: u8,
    state: &mut [u8],
) -> usize {
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 0;
    }
    let len = data.len().min(state.len());
    unsafe { classify_hysteresis_native_row_sse2(data, low, high, state, len) }
}

pub(crate) fn classify_hysteresis_strided2_row(
    data: &[u8],
    low: u8,
    high: u8,
    state: &mut [u8],
) -> usize {
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 0;
    }
    let len = state.len().min(data.len() / 2);
    unsafe { classify_hysteresis_strided2_row_sse2(data, low, high, state, len) }
}

#[target_feature(enable = "sse2")]
unsafe fn classify_hysteresis_native_row_sse2(
    data: &[u8],
    low: u8,
    high: u8,
    state: &mut [u8],
    len: usize,
) -> usize {
    let sign = _mm_set1_epi8(i8::MIN);
    let one = _mm_set1_epi8(1);
    let two = _mm_set1_epi8(2);
    let low_cutoff = _mm_xor_si128(_mm_set1_epi8(low.wrapping_sub(1) as i8), sign);
    let high_cutoff = _mm_xor_si128(_mm_set1_epi8(high.wrapping_sub(1) as i8), sign);
    let mut x = 0usize;
    while x + 16 <= len {
        let values = unsafe { _mm_loadu_si128(data.as_ptr().add(x) as *const __m128i) };
        let biased = _mm_xor_si128(values, sign);
        let high_mask = if high == 0 {
            _mm_set1_epi8(-1)
        } else {
            _mm_cmpgt_epi8(biased, high_cutoff)
        };
        let low_mask = if low == 0 {
            _mm_set1_epi8(-1)
        } else {
            _mm_cmpgt_epi8(biased, low_cutoff)
        };
        let weak = _mm_and_si128(_mm_andnot_si128(high_mask, low_mask), one);
        let strong = _mm_and_si128(high_mask, two);
        let out = _mm_or_si128(weak, strong);
        unsafe { _mm_storeu_si128(state.as_mut_ptr().add(x) as *mut __m128i, out) };
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn classify_hysteresis_strided2_row_sse2(
    data: &[u8],
    low: u8,
    high: u8,
    state: &mut [u8],
    len: usize,
) -> usize {
    let byte_mask = _mm_set1_epi16(0x00ff);
    let sign = _mm_set1_epi8(i8::MIN);
    let one = _mm_set1_epi8(1);
    let two = _mm_set1_epi8(2);
    let low_cutoff = _mm_xor_si128(_mm_set1_epi8(low.wrapping_sub(1) as i8), sign);
    let high_cutoff = _mm_xor_si128(_mm_set1_epi8(high.wrapping_sub(1) as i8), sign);
    let mut x = 0usize;
    while x + 16 <= len {
        let byte = x * 2;
        let src0 = unsafe { _mm_loadu_si128(data.as_ptr().add(byte) as *const __m128i) };
        let src1 = unsafe { _mm_loadu_si128(data.as_ptr().add(byte + 16) as *const __m128i) };
        let values = _mm_packus_epi16(
            _mm_and_si128(src0, byte_mask),
            _mm_and_si128(src1, byte_mask),
        );
        let biased = _mm_xor_si128(values, sign);
        let high_mask = if high == 0 {
            _mm_set1_epi8(-1)
        } else {
            _mm_cmpgt_epi8(biased, high_cutoff)
        };
        let low_mask = if low == 0 {
            _mm_set1_epi8(-1)
        } else {
            _mm_cmpgt_epi8(biased, low_cutoff)
        };
        let weak = _mm_and_si128(_mm_andnot_si128(high_mask, low_mask), one);
        let strong = _mm_and_si128(high_mask, two);
        let out = _mm_or_si128(weak, strong);
        unsafe { _mm_storeu_si128(state.as_mut_ptr().add(x) as *mut __m128i, out) };
        x += 16;
    }
    x
}
