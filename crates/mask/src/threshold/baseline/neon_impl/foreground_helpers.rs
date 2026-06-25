#[inline(always)]
unsafe fn box_edge_foreground<const RADIUS: usize, const INVERT: bool>(
    src_data: &[u8],
    column_sums: &[u16],
    x: usize,
    offset: u16,
) -> bool {
    let start = x.saturating_sub(RADIUS);
    let end = x
        .saturating_add(RADIUS)
        .min(column_sums.len().saturating_sub(1));
    let mut sum = 0u32;
    let mut i = start;
    while i <= end {
        sum += u32::from(*column_sums.get_unchecked(i));
        i += 1;
    }
    let full_height = RADIUS * 2 + 1;
    let count = ((end - start + 1) * full_height) as u32;
    box_foreground::<RADIUS, INVERT>(*src_data.get_unchecked(x), sum, count, offset)
}

#[inline(always)]
fn radius5_foreground<const INVERT: bool>(
    src: u8,
    window_sum: u32,
    count: u32,
    offset: u16,
) -> bool {
    let src_term = u32::from(src)
        .saturating_mul(count)
        .saturating_add(u32::from(offset).saturating_mul(count));
    let threshold = window_sum.saturating_add(count / 2);
    if INVERT {
        threshold >= src_term
    } else {
        src_term > threshold
    }
}

#[inline(always)]
fn box_foreground<const RADIUS: usize, const INVERT: bool>(
    src: u8,
    window_sum: u32,
    count: u32,
    offset: u16,
) -> bool {
    let _ = RADIUS;
    let src_term = u32::from(src)
        .saturating_mul(count)
        .saturating_add(u32::from(offset).saturating_mul(count));
    let threshold = window_sum.saturating_add(count / 2);
    if INVERT {
        threshold >= src_term
    } else {
        src_term > threshold
    }
}

#[inline(always)]
fn append_scalar_foreground_compact_run(
    foreground: bool,
    x: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) {
    const NO_RUN: usize = usize::MAX;
    if foreground {
        if *run_start == NO_RUN {
            *run_start = x;
        }
    } else if *run_start != NO_RUN {
        push_compact_run_reserved(
            runs,
            RowRun {
                start_x: *run_start as u16,
                end_x: x as u16,
            },
        );
        *run_start = NO_RUN;
    }
}

#[inline(always)]
fn append_scalar_foreground_compact_run_gap1(
    foreground: bool,
    x: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) {
    const NO_RUN: usize = usize::MAX;
    if foreground {
        if *run_start == NO_RUN {
            *run_start = x;
        }
    } else if *run_start != NO_RUN {
        push_compact_run_reserved_gap1(
            runs,
            RowRun {
                start_x: *run_start as u16,
                end_x: x as u16,
            },
        );
        *run_start = NO_RUN;
    }
}

#[inline(always)]
unsafe fn sum_u16_window_u32(ptr: *const u16, len: usize) -> u32 {
    let mut sum = 0u32;
    for index in 0..len {
        sum += u32::from(*ptr.add(index));
    }
    sum
}

unsafe fn adaptive_mean_box_offset_threshold_row_compact_runs_mask_shrn_core<
    const RADIUS: usize,
    const INVERT: bool,
>(
    mut load_src: impl FnMut(usize) -> uint8x16_t,
    column_sums: &[u16],
    width: usize,
    offset: u16,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
    mask_row: &mut [u8],
) -> usize {
    const LANES: usize = 16;
    let full_width = RADIUS * 2 + 1;
    if width <= RADIUS * 2 || !(4..=7).contains(&RADIUS) {
        return RADIUS.min(width);
    }
    let interior_end = width.min(mask_row.len()).saturating_sub(RADIUS);
    let count = (full_width * full_width) as u16;
    let half_count = vdupq_n_u16(count / 2);
    let count_vec = vdupq_n_u16(count);
    let offset_term = vdupq_n_u16(offset.saturating_mul(count));
    let mut x = RADIUS;
    while x + LANES * 2 <= interior_end {
        let base = x - RADIUS;
        let c0 = vld1q_u16(column_sums.as_ptr().add(base));
        let c1 = vld1q_u16(column_sums.as_ptr().add(base + 8));
        let c2 = vld1q_u16(column_sums.as_ptr().add(base + 16));
        let c3 = vld1q_u16(column_sums.as_ptr().add(base + 24));
        let c4 = vld1q_u16(column_sums.as_ptr().add(base + 32));
        let c5 = vld1q_u16(column_sums.as_ptr().add(base + 40));

        let mask = adaptive_mean_box_offset_mask_from_windows::<RADIUS, INVERT>(
            load_src(x),
            c0,
            c1,
            c2,
            c3,
            half_count,
            count_vec,
            offset_term,
        );
        vst1q_u8(mask_row.as_mut_ptr().add(x), mask);
        let nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
            0,
        );
        append_nibble_mask_compact_runs(nibbles, x, run_start, runs);

        let next_x = x + LANES;
        let mask = adaptive_mean_box_offset_mask_from_windows::<RADIUS, INVERT>(
            load_src(next_x),
            c2,
            c3,
            c4,
            c5,
            half_count,
            count_vec,
            offset_term,
        );
        vst1q_u8(mask_row.as_mut_ptr().add(next_x), mask);
        let nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
            0,
        );
        append_nibble_mask_compact_runs(nibbles, next_x, run_start, runs);

        x += LANES * 2;
    }
    while x + LANES <= interior_end {
        let base = x - RADIUS;
        let c0 = vld1q_u16(column_sums.as_ptr().add(base));
        let c1 = vld1q_u16(column_sums.as_ptr().add(base + 8));
        let c2 = vld1q_u16(column_sums.as_ptr().add(base + 16));
        let c3 = vld1q_u16(column_sums.as_ptr().add(base + 24));
        let mask = adaptive_mean_box_offset_mask_from_windows::<RADIUS, INVERT>(
            load_src(x),
            c0,
            c1,
            c2,
            c3,
            half_count,
            count_vec,
            offset_term,
        );
        vst1q_u8(mask_row.as_mut_ptr().add(x), mask);
        let nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
            0,
        );
        append_nibble_mask_compact_runs(nibbles, x, run_start, runs);
        x += LANES;
    }
    x
}

#[inline(always)]
unsafe fn adaptive_mean_radius5_mask_from_windows<
    const INVERT: bool,
    const FAST_INV_OFFSET8: bool,
>(
    src: uint8x16_t,
    c0: uint16x8_t,
    c1: uint16x8_t,
    c2: uint16x8_t,
    c3: uint16x8_t,
    half_count: uint16x8_t,
    count_vec: uint16x8_t,
    offset_term: uint16x8_t,
    offset_minus_half_term: uint16x8_t,
) -> uint8x16_t {
    if FAST_INV_OFFSET8 {
        debug_assert!(INVERT);
        let lo_window = sum11_ext_u16(c0, c1, c2);
        let hi_window = sum11_ext_u16(c1, c2, c3);
        let src_lo = vaddq_u16(
            mul_u16_by_box_count::<5>(vmovl_u8(vget_low_u8(src)), count_vec),
            offset_minus_half_term,
        );
        let src_hi = vaddq_u16(
            mul_u16_by_box_count::<5>(vmovl_u8(vget_high_u8(src)), count_vec),
            offset_minus_half_term,
        );
        return vcombine_u8(
            vqmovn_u16(vcgeq_u16(lo_window, src_lo)),
            vqmovn_u16(vcgeq_u16(hi_window, src_hi)),
        );
    }
    adaptive_mean_box_offset_mask_from_windows::<5, INVERT>(
        src,
        c0,
        c1,
        c2,
        c3,
        half_count,
        count_vec,
        offset_term,
    )
}

#[inline(always)]
unsafe fn adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
    src: uint8x16_t,
    window0: u16,
    c0: uint16x8_t,
    c1: uint16x8_t,
    c2: uint16x8_t,
    c3: uint16x8_t,
    offset_minus_half_term: uint16x8_t,
    bit_weights: uint16x8_t,
) -> (u64, u16) {
    let (lo_window, hi_window, next_window0) =
        radius5_prefix_window_sums_u16(window0, c0, c1, c2, c3);
    let src_lo = vaddq_u16(
        mul_u16_by_121(vmovl_u8(vget_low_u8(src))),
        offset_minus_half_term,
    );
    let src_hi = vaddq_u16(
        mul_u16_by_121(vmovl_u8(vget_high_u8(src))),
        offset_minus_half_term,
    );
    let lo_bits = vaddvq_u16(vandq_u16(vcgeq_u16(lo_window, src_lo), bit_weights)) as u64;
    let hi_bits = vaddvq_u16(vandq_u16(vcgeq_u16(hi_window, src_hi), bit_weights)) as u64;
    (lo_bits | (hi_bits << 8), next_window0)
}

#[inline(always)]
unsafe fn adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
    src: uint8x16_t,
    window0: u16,
    c0: uint16x8_t,
    c1: uint16x8_t,
    c2: uint16x8_t,
    c3: uint16x8_t,
    offset_minus_half_term: uint16x8_t,
    bit_weights: uint16x8_t,
) -> (u64, u16) {
    let (lo_window, hi_window, next_window0) =
        radius7_prefix_window_sums_u16(window0, c0, c1, c2, c3);
    let src_lo = vaddq_u16(
        mul_u16_by_225(vmovl_u8(vget_low_u8(src))),
        offset_minus_half_term,
    );
    let src_hi = vaddq_u16(
        mul_u16_by_225(vmovl_u8(vget_high_u8(src))),
        offset_minus_half_term,
    );
    let lo_bits = vaddvq_u16(vandq_u16(vcgeq_u16(lo_window, src_lo), bit_weights)) as u64;
    let hi_bits = vaddvq_u16(vandq_u16(vcgeq_u16(hi_window, src_hi), bit_weights)) as u64;
    (lo_bits | (hi_bits << 8), next_window0)
}

unsafe fn radius5_prefix_window_sums_u16(
    window0: u16,
    c0: uint16x8_t,
    c1: uint16x8_t,
    c2: uint16x8_t,
    c3: uint16x8_t,
) -> (uint16x8_t, uint16x8_t, u16) {
    let d1_8 = vsubq_s16(
        vreinterpretq_s16_u16(vextq_u16::<3>(c1, c2)),
        vreinterpretq_s16_u16(c0),
    );
    let p1_8 = prefix_sum_i16x8(d1_8);
    let zero = vdupq_n_s16(0);
    let lo_offsets = vextq_s16::<7>(zero, p1_8);

    let d9_16 = vsubq_s16(
        vreinterpretq_s16_u16(vextq_u16::<3>(c2, c3)),
        vreinterpretq_s16_u16(c1),
    );
    let p9_16 = prefix_sum_i16x8(d9_16);
    let p8 = vdupq_n_s16(vgetq_lane_s16::<7>(p1_8));
    let hi_offsets = vaddq_s16(p8, vextq_s16::<7>(zero, p9_16));

    let base = vdupq_n_u16(window0);
    let next_window0 = (window0 as i32
        + vgetq_lane_s16::<7>(p1_8) as i32
        + vgetq_lane_s16::<7>(p9_16) as i32) as u16;
    (
        vaddq_u16(base, vreinterpretq_u16_s16(lo_offsets)),
        vaddq_u16(base, vreinterpretq_u16_s16(hi_offsets)),
        next_window0,
    )
}

unsafe fn radius7_prefix_window_sums_u16(
    window0: u16,
    c0: uint16x8_t,
    c1: uint16x8_t,
    c2: uint16x8_t,
    c3: uint16x8_t,
) -> (uint16x8_t, uint16x8_t, u16) {
    let d1_8 = vsubq_s16(
        vreinterpretq_s16_u16(vextq_u16::<7>(c1, c2)),
        vreinterpretq_s16_u16(c0),
    );
    let p1_8 = prefix_sum_i16x8(d1_8);
    let zero = vdupq_n_s16(0);
    let lo_offsets = vextq_s16::<7>(zero, p1_8);

    let d9_16 = vsubq_s16(
        vreinterpretq_s16_u16(vextq_u16::<7>(c2, c3)),
        vreinterpretq_s16_u16(c1),
    );
    let p9_16 = prefix_sum_i16x8(d9_16);
    let p8 = vdupq_n_s16(vgetq_lane_s16::<7>(p1_8));
    let hi_offsets = vaddq_s16(p8, vextq_s16::<7>(zero, p9_16));

    let base = vdupq_n_u16(window0);
    let next_window0 = (window0 as i32
        + vgetq_lane_s16::<7>(p1_8) as i32
        + vgetq_lane_s16::<7>(p9_16) as i32) as u16;
    (
        vaddq_u16(base, vreinterpretq_u16_s16(lo_offsets)),
        vaddq_u16(base, vreinterpretq_u16_s16(hi_offsets)),
        next_window0,
    )
}

#[inline(always)]
unsafe fn prefix_sum_i16x8(values: int16x8_t) -> int16x8_t {
    let zero = vdupq_n_s16(0);
    let values = vaddq_s16(values, vextq_s16::<7>(zero, values));
    let values = vaddq_s16(values, vextq_s16::<6>(zero, values));
    vaddq_s16(values, vextq_s16::<4>(zero, values))
}

#[inline(always)]
unsafe fn radius5_window0_sum_u16(column_sums: &[u16], base: usize) -> u16 {
    let ptr = column_sums.as_ptr().add(base);
    *ptr.add(0)
        + *ptr.add(1)
        + *ptr.add(2)
        + *ptr.add(3)
        + *ptr.add(4)
        + *ptr.add(5)
        + *ptr.add(6)
        + *ptr.add(7)
        + *ptr.add(8)
        + *ptr.add(9)
        + *ptr.add(10)
}

#[inline(always)]
unsafe fn radius7_window0_sum_u16(column_sums: &[u16], base: usize) -> u16 {
    let ptr = column_sums.as_ptr().add(base);
    *ptr.add(0)
        + *ptr.add(1)
        + *ptr.add(2)
        + *ptr.add(3)
        + *ptr.add(4)
        + *ptr.add(5)
        + *ptr.add(6)
        + *ptr.add(7)
        + *ptr.add(8)
        + *ptr.add(9)
        + *ptr.add(10)
        + *ptr.add(11)
        + *ptr.add(12)
        + *ptr.add(13)
        + *ptr.add(14)
}

#[inline(always)]
unsafe fn adaptive_mean_box_offset_mask_from_windows<const RADIUS: usize, const INVERT: bool>(
    src: uint8x16_t,
    c0: uint16x8_t,
    c1: uint16x8_t,
    c2: uint16x8_t,
    c3: uint16x8_t,
    half_count: uint16x8_t,
    count_vec: uint16x8_t,
    offset_term: uint16x8_t,
) -> uint8x16_t {
    let lo_window = sum_ext_width_u16::<RADIUS>(c0, c1, c2);
    let hi_window = sum_ext_width_u16::<RADIUS>(c1, c2, c3);
    let src_lo = vaddq_u16(
        mul_u16_by_box_count::<RADIUS>(vmovl_u8(vget_low_u8(src)), count_vec),
        offset_term,
    );
    let src_hi = vaddq_u16(
        mul_u16_by_box_count::<RADIUS>(vmovl_u8(vget_high_u8(src)), count_vec),
        offset_term,
    );
    let lo_threshold = vaddq_u16(lo_window, half_count);
    let hi_threshold = vaddq_u16(hi_window, half_count);
    let (mask_lo, mask_hi) = if INVERT {
        (
            vcgeq_u16(lo_threshold, src_lo),
            vcgeq_u16(hi_threshold, src_hi),
        )
    } else {
        (
            vcgtq_u16(src_lo, lo_threshold),
            vcgtq_u16(src_hi, hi_threshold),
        )
    };
    vcombine_u8(vqmovn_u16(mask_lo), vqmovn_u16(mask_hi))
}

#[inline(always)]
unsafe fn adaptive_mean_box_offset_bits_from_windows<const RADIUS: usize, const INVERT: bool>(
    src: uint8x16_t,
    c0: uint16x8_t,
    c1: uint16x8_t,
    c2: uint16x8_t,
    c3: uint16x8_t,
    half_count: uint16x8_t,
    count_vec: uint16x8_t,
    offset_term: uint16x8_t,
    bit_weights: uint16x8_t,
) -> u64 {
    let lo_window = sum_ext_width_u16::<RADIUS>(c0, c1, c2);
    let hi_window = sum_ext_width_u16::<RADIUS>(c1, c2, c3);
    let src_lo = vaddq_u16(
        mul_u16_by_box_count::<RADIUS>(vmovl_u8(vget_low_u8(src)), count_vec),
        offset_term,
    );
    let src_hi = vaddq_u16(
        mul_u16_by_box_count::<RADIUS>(vmovl_u8(vget_high_u8(src)), count_vec),
        offset_term,
    );
    let lo_threshold = vaddq_u16(lo_window, half_count);
    let hi_threshold = vaddq_u16(hi_window, half_count);
    let (mask_lo, mask_hi) = if INVERT {
        (
            vcgeq_u16(lo_threshold, src_lo),
            vcgeq_u16(hi_threshold, src_hi),
        )
    } else {
        (
            vcgtq_u16(src_lo, lo_threshold),
            vcgtq_u16(src_hi, hi_threshold),
        )
    };
    let lo_bits = vaddvq_u16(vandq_u16(mask_lo, bit_weights)) as u64;
    let hi_bits = vaddvq_u16(vandq_u16(mask_hi, bit_weights)) as u64;
    lo_bits | (hi_bits << 8)
}

#[inline(always)]
unsafe fn adaptive_mean_box_offset_threshold_row_bitmask_shrn_core<
    const RADIUS: usize,
    const INVERT: bool,
>(
    mut load_src: impl FnMut(usize) -> uint8x16_t,
    column_sums: &[u16],
    width: usize,
    offset: u16,
    row_words: &mut [u64],
) -> usize {
    const LANES: usize = 16;
    let full_width = RADIUS * 2 + 1;
    if width <= RADIUS * 2 || !(4..=7).contains(&RADIUS) {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let count = (full_width * full_width) as u16;
    let half_count = vdupq_n_u16(count / 2);
    let count_vec = vdupq_n_u16(count);
    let offset_term = vdupq_n_u16(offset.saturating_mul(count));
    let mut x = RADIUS;
    let mut carry = 0u64;
    let mut word_index = 0usize;
    let first_word = *row_words.as_ptr();
    while x + 64 <= interior_end {
        let bits0 = adaptive_mean_box_offset_threshold_16_bits::<RADIUS, INVERT>(
            &mut load_src,
            column_sums,
            x,
            count_vec,
            offset_term,
            half_count,
        );
        let bits1 = adaptive_mean_box_offset_threshold_16_bits::<RADIUS, INVERT>(
            &mut load_src,
            column_sums,
            x + 16,
            count_vec,
            offset_term,
            half_count,
        );
        let bits2 = adaptive_mean_box_offset_threshold_16_bits::<RADIUS, INVERT>(
            &mut load_src,
            column_sums,
            x + 32,
            count_vec,
            offset_term,
            half_count,
        );
        let bits3 = adaptive_mean_box_offset_threshold_16_bits::<RADIUS, INVERT>(
            &mut load_src,
            column_sums,
            x + 48,
            count_vec,
            offset_term,
            half_count,
        );
        let bits = bits0 | (bits1 << 16) | (bits2 << 32) | (bits3 << 48);
        let mut word = carry | (bits << RADIUS);
        if word_index == 0 {
            word |= first_word;
        }
        *row_words.as_mut_ptr().add(word_index) = word;
        carry = bits >> (64 - RADIUS);
        word_index += 1;
        x += 64;
    }
    if carry != 0 {
        if word_index == 0 {
            *row_words.as_mut_ptr().add(word_index) |= carry;
        } else {
            *row_words.as_mut_ptr().add(word_index) = carry;
        }
    }
    while x + LANES <= interior_end {
        let bits = adaptive_mean_box_offset_threshold_16_bits::<RADIUS, INVERT>(
            &mut load_src,
            column_sums,
            x,
            count_vec,
            offset_term,
            half_count,
        );
        or_row_bits_unchecked(row_words, x, bits);
        x += LANES;
    }
    x
}

#[inline(always)]
unsafe fn adaptive_mean_radius3_offset_threshold_row_bitmask_shrn_core<const INVERT: bool>(
    mut load_src: impl FnMut(usize) -> uint8x16_t,
    column_sums: &[u16],
    width: usize,
    offset: u16,
    row_words: &mut [u64],
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = vdupq_n_u16(24);
    let offset_term = vdupq_n_u16(offset.saturating_mul(49));
    let mut x = RADIUS;
    let mut carry = 0u64;
    let mut word_index = 0usize;
    let first_word = *row_words.as_ptr();
    while x + 64 <= interior_end {
        let bits0 = adaptive_mean_radius3_offset_threshold_16_bits::<INVERT>(
            &mut load_src,
            column_sums,
            x,
            offset_term,
            half_count,
        );
        let bits1 = adaptive_mean_radius3_offset_threshold_16_bits::<INVERT>(
            &mut load_src,
            column_sums,
            x + 16,
            offset_term,
            half_count,
        );
        let bits2 = adaptive_mean_radius3_offset_threshold_16_bits::<INVERT>(
            &mut load_src,
            column_sums,
            x + 32,
            offset_term,
            half_count,
        );
        let bits3 = adaptive_mean_radius3_offset_threshold_16_bits::<INVERT>(
            &mut load_src,
            column_sums,
            x + 48,
            offset_term,
            half_count,
        );
        let bits = bits0 | (bits1 << 16) | (bits2 << 32) | (bits3 << 48);
        let mut word = carry | (bits << RADIUS);
        if word_index == 0 {
            word |= first_word;
        }
        *row_words.as_mut_ptr().add(word_index) = word;
        carry = bits >> (64 - RADIUS);
        word_index += 1;
        x += 64;
    }
    if carry != 0 {
        if word_index == 0 {
            *row_words.as_mut_ptr().add(word_index) |= carry;
        } else {
            *row_words.as_mut_ptr().add(word_index) = carry;
        }
    }
    while x + 16 <= interior_end {
        let bits = adaptive_mean_radius3_offset_threshold_16_bits::<INVERT>(
            &mut load_src,
            column_sums,
            x,
            offset_term,
            half_count,
        );
        or_row_bits_unchecked(row_words, x, bits);
        x += 16;
    }
    x
}

#[inline(always)]
unsafe fn adaptive_mean_radius3_offset_threshold_row_bitmask_shrn_stride1_inv_core(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    row_words: &mut [u64],
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = vdupq_n_u16(24);
    let offset_term = vdupq_n_u16(offset.saturating_mul(49));
    let mut x = RADIUS;
    let mut carry = 0u64;
    let mut word_index = 0usize;
    let first_word = *row_words.as_ptr();
    while x + 64 <= interior_end {
        let bits0 = adaptive_mean_radius3_offset_threshold_16_bits_stride1_inv(
            src_data,
            column_sums,
            x,
            offset_term,
            half_count,
        );
        let bits1 = adaptive_mean_radius3_offset_threshold_16_bits_stride1_inv(
            src_data,
            column_sums,
            x + 16,
            offset_term,
            half_count,
        );
        let bits2 = adaptive_mean_radius3_offset_threshold_16_bits_stride1_inv(
            src_data,
            column_sums,
            x + 32,
            offset_term,
            half_count,
        );
        let bits3 = adaptive_mean_radius3_offset_threshold_16_bits_stride1_inv(
            src_data,
            column_sums,
            x + 48,
            offset_term,
            half_count,
        );
        let bits = bits0 | (bits1 << 16) | (bits2 << 32) | (bits3 << 48);
        let mut word = carry | (bits << RADIUS);
        if word_index == 0 {
            word |= first_word;
        }
        *row_words.as_mut_ptr().add(word_index) = word;
        carry = bits >> (64 - RADIUS);
        word_index += 1;
        x += 64;
    }
    if carry != 0 {
        if word_index == 0 {
            *row_words.as_mut_ptr().add(word_index) |= carry;
        } else {
            *row_words.as_mut_ptr().add(word_index) = carry;
        }
    }
    while x + 16 <= interior_end {
        let bits = adaptive_mean_radius3_offset_threshold_16_bits_stride1_inv(
            src_data,
            column_sums,
            x,
            offset_term,
            half_count,
        );
        or_row_bits_unchecked(row_words, x, bits);
        x += 16;
    }
    x
}
