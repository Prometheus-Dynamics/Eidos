#[inline(always)]
unsafe fn adaptive_mean_radius5_add_sub_threshold_row_compact_runs_shrn_stride1_core<
    const INVERT: bool,
    const FAST_INV_OFFSET8: bool,
>(
    src_data: &[u8],
    add_data: &[u8],
    sub_data: &[u8],
    column_sums: &mut [u16],
    width: usize,
    offset: u16,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    const RADIUS: usize = 5;
    const LANES: usize = 16;
    if width <= RADIUS * 2 {
        add_sub_u8_rows_to_u16_row_stride1_from(add_data, sub_data, column_sums, 0, width);
        return RADIUS.min(width);
    }

    let first_update_end = width.min(LANES);
    add_sub_u8_rows_to_u16_row_stride1_from(add_data, sub_data, column_sums, 0, first_update_end);

    let left_end = width.min(RADIUS);
    for edge_x in 0..left_end {
        let foreground = radius5_edge_foreground::<INVERT>(src_data, column_sums, edge_x, offset);
        append_scalar_foreground_compact_run(foreground, edge_x, run_start, runs);
    }

    let interior_end = width - RADIUS;
    let count = 121u16;
    let half_count = vdupq_n_u16(count / 2);
    let count_vec = vdupq_n_u16(count);
    let offset_term = vdupq_n_u16(offset.saturating_mul(count));
    let offset_minus_half_term =
        vdupq_n_u16(offset.saturating_mul(count).saturating_sub(count / 2));
    let mut x = RADIUS;
    let mut carry0 = vdupq_n_u16(0);
    let mut carry1 = vdupq_n_u16(0);
    let mut carry0_valid = false;
    let mut carry1_valid = false;
    if width >= 8 {
        carry0 = vld1q_u16(column_sums.as_ptr());
        carry0_valid = true;
    }
    if width >= 16 {
        carry1 = vld1q_u16(column_sums.as_ptr().add(8));
        carry1_valid = true;
    }
    let mut next_unstored = 0usize;
    let mut vector_block_seen = false;

    while x + LANES * 4 <= interior_end && x + LANES * 5 <= width + RADIUS {
        let base = x - RADIUS;
        debug_assert_eq!(base, next_unstored);
        vector_block_seen = true;
        let c0 = if carry0_valid {
            carry0
        } else {
            add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base)
        };
        let c1 = if carry1_valid {
            carry1
        } else {
            add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base + 8)
        };
        let (c2, c3) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 16);
        let (c4, c5) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 32);
        let (c6, c7) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 48);
        let (c8, c9) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 64);

        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 32), c4);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 40), c5);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 48), c6);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 56), c7);
        next_unstored = base + 64;

        let mask = adaptive_mean_radius5_mask_from_windows::<INVERT, FAST_INV_OFFSET8>(
            vld1q_u8(src_data.as_ptr().add(x)),
            c0,
            c1,
            c2,
            c3,
            half_count,
            count_vec,
            offset_term,
            offset_minus_half_term,
        );
        let nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
            0,
        );
        append_nibble_mask_compact_runs(nibbles, x, run_start, runs);

        let next_x = x + LANES;
        let mask = adaptive_mean_radius5_mask_from_windows::<INVERT, FAST_INV_OFFSET8>(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            c2,
            c3,
            c4,
            c5,
            half_count,
            count_vec,
            offset_term,
            offset_minus_half_term,
        );
        let nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
            0,
        );
        append_nibble_mask_compact_runs(nibbles, next_x, run_start, runs);

        let next_x = x + LANES * 2;
        let mask = adaptive_mean_radius5_mask_from_windows::<INVERT, FAST_INV_OFFSET8>(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            c4,
            c5,
            c6,
            c7,
            half_count,
            count_vec,
            offset_term,
            offset_minus_half_term,
        );
        let nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
            0,
        );
        append_nibble_mask_compact_runs(nibbles, next_x, run_start, runs);

        let next_x = x + LANES * 3;
        let mask = adaptive_mean_radius5_mask_from_windows::<INVERT, FAST_INV_OFFSET8>(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            c6,
            c7,
            c8,
            c9,
            half_count,
            count_vec,
            offset_term,
            offset_minus_half_term,
        );
        let nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
            0,
        );
        append_nibble_mask_compact_runs(nibbles, next_x, run_start, runs);

        carry0 = c8;
        carry1 = c9;
        carry0_valid = true;
        carry1_valid = true;
        x += LANES * 4;
    }

    while x + LANES * 2 <= interior_end && x + LANES * 3 <= width + RADIUS {
        let base = x - RADIUS;
        debug_assert_eq!(base, next_unstored);
        vector_block_seen = true;
        let c0 = if carry0_valid {
            carry0
        } else {
            add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base)
        };
        let c1 = if carry1_valid {
            carry1
        } else {
            add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base + 8)
        };
        let (c2, c3) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 16);
        let (c4, c5) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 32);

        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);
        next_unstored = base + 32;

        let mask = adaptive_mean_radius5_mask_from_windows::<INVERT, FAST_INV_OFFSET8>(
            vld1q_u8(src_data.as_ptr().add(x)),
            c0,
            c1,
            c2,
            c3,
            half_count,
            count_vec,
            offset_term,
            offset_minus_half_term,
        );
        let nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
            0,
        );
        append_nibble_mask_compact_runs(nibbles, x, run_start, runs);

        let next_x = x + LANES;
        let mask = adaptive_mean_radius5_mask_from_windows::<INVERT, FAST_INV_OFFSET8>(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            c2,
            c3,
            c4,
            c5,
            half_count,
            count_vec,
            offset_term,
            offset_minus_half_term,
        );
        let nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
            0,
        );
        append_nibble_mask_compact_runs(nibbles, next_x, run_start, runs);

        carry0 = c4;
        carry1 = c5;
        carry0_valid = true;
        carry1_valid = true;
        x += LANES * 2;
    }

    if x + LANES <= interior_end && x + LANES * 2 <= width + RADIUS {
        let base = x - RADIUS;
        debug_assert_eq!(base, next_unstored);
        vector_block_seen = true;
        let c0 = if carry0_valid {
            carry0_valid = false;
            carry0
        } else {
            add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base)
        };
        let c1 = if carry1_valid {
            carry1_valid = false;
            carry1
        } else {
            add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base + 8)
        };
        let c2 = add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base + 16);
        let c3 = add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base + 24);
        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);
        next_unstored = base + 32;

        let mask = adaptive_mean_radius5_mask_from_windows::<INVERT, FAST_INV_OFFSET8>(
            vld1q_u8(src_data.as_ptr().add(x)),
            c0,
            c1,
            c2,
            c3,
            half_count,
            count_vec,
            offset_term,
            offset_minus_half_term,
        );
        let nibbles = vget_lane_u64(
            vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
            0,
        );
        append_nibble_mask_compact_runs(nibbles, x, run_start, runs);
        x += LANES;
    }

    if carry0_valid {
        vst1q_u16(column_sums.as_mut_ptr().add(next_unstored), carry0);
        next_unstored += 8;
    }
    if carry1_valid {
        vst1q_u16(column_sums.as_mut_ptr().add(next_unstored), carry1);
        next_unstored += 8;
    }
    if !vector_block_seen {
        next_unstored = first_update_end;
    }
    add_sub_u8_rows_to_u16_row_stride1_from(add_data, sub_data, column_sums, next_unstored, width);

    while x < interior_end {
        let window_sum = radius5_interior_window_sum(column_sums, x);
        let foreground =
            radius5_foreground::<INVERT>(*src_data.get_unchecked(x), window_sum, 121, offset);
        append_scalar_foreground_compact_run(foreground, x, run_start, runs);
        x += 1;
    }
    for edge_x in interior_end..width {
        let foreground = radius5_edge_foreground::<INVERT>(src_data, column_sums, edge_x, offset);
        append_scalar_foreground_compact_run(foreground, edge_x, run_start, runs);
    }
    if *run_start != usize::MAX {
        push_compact_run_reserved(
            runs,
            RowRun {
                start_x: *run_start as u16,
                end_x: width as u16,
            },
        );
        *run_start = usize::MAX;
    }
    width
}

#[inline(always)]
unsafe fn adaptive_mean_box_add_sub_threshold_row_compact_runs_shrn_stride1_core<
    const RADIUS: usize,
    const INVERT: bool,
>(
    src_data: &[u8],
    add_data: &[u8],
    sub_data: &[u8],
    column_sums: &mut [u16],
    width: usize,
    offset: u16,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    const LANES: usize = 16;
    if width <= RADIUS * 2 {
        add_sub_u8_rows_to_u16_row_stride1_from(add_data, sub_data, column_sums, 0, width);
        return RADIUS.min(width);
    }

    let first_update_end = width.min(LANES);
    add_sub_u8_rows_to_u16_row_stride1_from(add_data, sub_data, column_sums, 0, first_update_end);

    let left_end = width.min(RADIUS);
    for edge_x in 0..left_end {
        let foreground =
            box_edge_foreground::<RADIUS, INVERT>(src_data, column_sums, edge_x, offset);
        append_scalar_foreground_compact_run(foreground, edge_x, run_start, runs);
    }

    let interior_end = width - RADIUS;
    let full_width = RADIUS * 2 + 1;
    let count = (full_width * full_width) as u16;
    let half_count = vdupq_n_u16(count / 2);
    let count_vec = vdupq_n_u16(count);
    let offset_term = vdupq_n_u16(offset.saturating_mul(count));
    let use_bits64_emitter = RADIUS == 7 && INVERT && offset == 4;
    let bit_weights = neon_mask_bit_weights_u16();
    let mut x = RADIUS;
    let mut carry0 = vdupq_n_u16(0);
    let mut carry1 = vdupq_n_u16(0);
    let mut carry0_valid = false;
    let mut carry1_valid = false;
    if width >= 8 {
        carry0 = vld1q_u16(column_sums.as_ptr());
        carry0_valid = true;
    }
    if width >= 16 {
        carry1 = vld1q_u16(column_sums.as_ptr().add(8));
        carry1_valid = true;
    }
    let mut next_unstored = 0usize;
    let mut vector_block_seen = false;

    while x + LANES * 4 <= interior_end && x + LANES * 5 <= width + RADIUS {
        let base = x - RADIUS;
        debug_assert_eq!(base, next_unstored);
        vector_block_seen = true;
        let c0 = if carry0_valid {
            carry0
        } else {
            add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base)
        };
        let c1 = if carry1_valid {
            carry1
        } else {
            add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base + 8)
        };
        let (c2, c3) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 16);
        let (c4, c5) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 32);
        let (c6, c7) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 48);
        let (c8, c9) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 64);

        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 32), c4);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 40), c5);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 48), c6);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 56), c7);
        next_unstored = base + 64;

        if use_bits64_emitter {
            let bits0 = adaptive_mean_box_offset_bits_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(x)),
                c0,
                c1,
                c2,
                c3,
                half_count,
                count_vec,
                offset_term,
                bit_weights,
            );
            let next_x = x + LANES;
            let bits1 = adaptive_mean_box_offset_bits_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(next_x)),
                c2,
                c3,
                c4,
                c5,
                half_count,
                count_vec,
                offset_term,
                bit_weights,
            );
            let next_x = x + LANES * 2;
            let bits2 = adaptive_mean_box_offset_bits_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(next_x)),
                c4,
                c5,
                c6,
                c7,
                half_count,
                count_vec,
                offset_term,
                bit_weights,
            );
            let next_x = x + LANES * 3;
            let bits3 = adaptive_mean_box_offset_bits_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(next_x)),
                c6,
                c7,
                c8,
                c9,
                half_count,
                count_vec,
                offset_term,
                bit_weights,
            );
            append_bits64_compact_runs(
                bits0 | (bits1 << 16) | (bits2 << 32) | (bits3 << 48),
                x,
                run_start,
                runs,
            );
        } else {
            let mask = adaptive_mean_box_offset_mask_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(x)),
                c0,
                c1,
                c2,
                c3,
                half_count,
                count_vec,
                offset_term,
            );
            let nibbles = vget_lane_u64(
                vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
                0,
            );
            append_nibble_mask_compact_runs(nibbles, x, run_start, runs);

            let next_x = x + LANES;
            let mask = adaptive_mean_box_offset_mask_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(next_x)),
                c2,
                c3,
                c4,
                c5,
                half_count,
                count_vec,
                offset_term,
            );
            let nibbles = vget_lane_u64(
                vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
                0,
            );
            append_nibble_mask_compact_runs(nibbles, next_x, run_start, runs);

            let next_x = x + LANES * 2;
            let mask = adaptive_mean_box_offset_mask_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(next_x)),
                c4,
                c5,
                c6,
                c7,
                half_count,
                count_vec,
                offset_term,
            );
            let nibbles = vget_lane_u64(
                vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
                0,
            );
            append_nibble_mask_compact_runs(nibbles, next_x, run_start, runs);

            let next_x = x + LANES * 3;
            let mask = adaptive_mean_box_offset_mask_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(next_x)),
                c6,
                c7,
                c8,
                c9,
                half_count,
                count_vec,
                offset_term,
            );
            let nibbles = vget_lane_u64(
                vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
                0,
            );
            append_nibble_mask_compact_runs(nibbles, next_x, run_start, runs);
        }

        carry0 = c8;
        carry1 = c9;
        carry0_valid = true;
        carry1_valid = true;
        x += LANES * 4;
    }

    while x + LANES * 2 <= interior_end && x + LANES * 3 <= width + RADIUS {
        let base = x - RADIUS;
        debug_assert_eq!(base, next_unstored);
        vector_block_seen = true;
        let c0 = if carry0_valid {
            carry0
        } else {
            add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base)
        };
        let c1 = if carry1_valid {
            carry1
        } else {
            add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base + 8)
        };
        let (c2, c3) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 16);
        let (c4, c5) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 32);

        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);
        next_unstored = base + 32;

        if use_bits64_emitter {
            let bits0 = adaptive_mean_box_offset_bits_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(x)),
                c0,
                c1,
                c2,
                c3,
                half_count,
                count_vec,
                offset_term,
                bit_weights,
            );
            let next_x = x + LANES;
            let bits1 = adaptive_mean_box_offset_bits_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(next_x)),
                c2,
                c3,
                c4,
                c5,
                half_count,
                count_vec,
                offset_term,
                bit_weights,
            );
            append_bits_compact_runs_len(bits0 | (bits1 << 16), 32, x, run_start, runs);
        } else {
            let mask = adaptive_mean_box_offset_mask_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(x)),
                c0,
                c1,
                c2,
                c3,
                half_count,
                count_vec,
                offset_term,
            );
            let nibbles = vget_lane_u64(
                vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
                0,
            );
            append_nibble_mask_compact_runs(nibbles, x, run_start, runs);

            let next_x = x + LANES;
            let mask = adaptive_mean_box_offset_mask_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(next_x)),
                c2,
                c3,
                c4,
                c5,
                half_count,
                count_vec,
                offset_term,
            );
            let nibbles = vget_lane_u64(
                vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
                0,
            );
            append_nibble_mask_compact_runs(nibbles, next_x, run_start, runs);
        }

        carry0 = c4;
        carry1 = c5;
        carry0_valid = true;
        carry1_valid = true;
        x += LANES * 2;
    }

    if x + LANES <= interior_end && x + LANES * 2 <= width + RADIUS {
        let base = x - RADIUS;
        debug_assert_eq!(base, next_unstored);
        vector_block_seen = true;
        let c0 = if carry0_valid {
            carry0_valid = false;
            carry0
        } else {
            add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base)
        };
        let c1 = if carry1_valid {
            carry1_valid = false;
            carry1
        } else {
            add_sub_u8x8_to_u16_vec(add_data, sub_data, column_sums, base + 8)
        };
        let (c2, c3) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 16);
        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);
        next_unstored = base + 32;

        if use_bits64_emitter {
            let bits = adaptive_mean_box_offset_bits_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(x)),
                c0,
                c1,
                c2,
                c3,
                half_count,
                count_vec,
                offset_term,
                bit_weights,
            );
            append_bits_compact_runs_len(bits, 16, x, run_start, runs);
        } else {
            let mask = adaptive_mean_box_offset_mask_from_windows::<RADIUS, INVERT>(
                vld1q_u8(src_data.as_ptr().add(x)),
                c0,
                c1,
                c2,
                c3,
                half_count,
                count_vec,
                offset_term,
            );
            let nibbles = vget_lane_u64(
                vreinterpret_u64_u8(vshrn_n_u16(vreinterpretq_u16_u8(mask), 4)),
                0,
            );
            append_nibble_mask_compact_runs(nibbles, x, run_start, runs);
        }
        x += LANES;
    }

    if carry0_valid {
        vst1q_u16(column_sums.as_mut_ptr().add(next_unstored), carry0);
        next_unstored += 8;
    }
    if carry1_valid {
        vst1q_u16(column_sums.as_mut_ptr().add(next_unstored), carry1);
        next_unstored += 8;
    }
    if !vector_block_seen {
        next_unstored = first_update_end;
    }
    add_sub_u8_rows_to_u16_row_stride1_from(add_data, sub_data, column_sums, next_unstored, width);

    while x < interior_end {
        let window_sum = box_interior_window_sum::<RADIUS>(column_sums, x);
        let foreground = box_foreground::<RADIUS, INVERT>(
            *src_data.get_unchecked(x),
            window_sum,
            (full_width * full_width) as u32,
            offset,
        );
        append_scalar_foreground_compact_run(foreground, x, run_start, runs);
        x += 1;
    }
    for edge_x in interior_end..width {
        let foreground =
            box_edge_foreground::<RADIUS, INVERT>(src_data, column_sums, edge_x, offset);
        append_scalar_foreground_compact_run(foreground, edge_x, run_start, runs);
    }
    if *run_start != usize::MAX {
        push_compact_run_reserved(
            runs,
            RowRun {
                start_x: *run_start as u16,
                end_x: width as u16,
            },
        );
        *run_start = usize::MAX;
    }
    width
}

#[inline(always)]
unsafe fn radius5_interior_window_sum(column_sums: &[u16], x: usize) -> u32 {
    let start = x - 5;
    let mut sum = 0u32;
    let mut i = 0usize;
    while i < 11 {
        sum += u32::from(*column_sums.get_unchecked(start + i));
        i += 1;
    }
    sum
}

#[inline(always)]
unsafe fn box_interior_window_sum<const RADIUS: usize>(column_sums: &[u16], x: usize) -> u32 {
    let start = x - RADIUS;
    let count = RADIUS * 2 + 1;
    let mut sum = 0u32;
    let mut i = 0usize;
    while i < count {
        sum += u32::from(*column_sums.get_unchecked(start + i));
        i += 1;
    }
    sum
}

#[inline(always)]
unsafe fn radius5_edge_foreground<const INVERT: bool>(
    src_data: &[u8],
    column_sums: &[u16],
    x: usize,
    offset: u16,
) -> bool {
    let start = x.saturating_sub(5);
    let end = x.saturating_add(5).min(column_sums.len().saturating_sub(1));
    let mut sum = 0u32;
    let mut i = start;
    while i <= end {
        sum += u32::from(*column_sums.get_unchecked(i));
        i += 1;
    }
    let count = ((end - start + 1) * 11) as u32;
    radius5_foreground::<INVERT>(*src_data.get_unchecked(x), sum, count, offset)
}
