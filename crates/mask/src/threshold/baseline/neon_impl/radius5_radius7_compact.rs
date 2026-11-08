/// Narrowest row the inverted fixed-offset radius 5 and 7 kernels take: the
/// first 16 column sums are updated before the first window, and the row
/// holds both edges.
const INV_OFFSET_MIN_WIDTH: usize = 32;

#[inline(always)]
unsafe fn adaptive_mean_radius5_add_sub_threshold_row_compact_runs_inv_offset<
    const OFFSET: u16,
>(
    src_data: &[u8],
    add_data: &[u8],
    sub_data: &[u8],
    column_sums: &mut [u16],
    width: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    const RADIUS: usize = 5;
    const LANES: usize = 16;
    debug_assert!(src_data.len() >= width);
    debug_assert!(add_data.len() >= width);
    debug_assert!(sub_data.len() >= width);
    debug_assert!(column_sums.len() >= width);
    debug_assert!(width >= INV_OFFSET_MIN_WIDTH);

    let (mut carry0, mut carry1) =
        add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, 0);
    vst1q_u16(column_sums.as_mut_ptr(), carry0);
    vst1q_u16(column_sums.as_mut_ptr().add(8), carry1);

    for edge_x in 0..RADIUS {
        let foreground = radius5_edge_foreground::<true>(src_data, column_sums, edge_x, OFFSET);
        append_scalar_foreground_compact_run(foreground, edge_x, run_start, runs);
    }

    let offset_minus_half_term = vdupq_n_u16(OFFSET * 121 - 60);
    let interior_end = width - RADIUS;
    let mut x = RADIUS;
    let mut window0 = radius5_window0_sum_u16(column_sums, 0);
    let bit_weights = neon_mask_bit_weights_u16();

    // Each step reads the column sums up to `x - RADIUS + LANES * 9`.
    while x - RADIUS + LANES * 9 <= width {
        let base = x - RADIUS;
        let c0 = carry0;
        let c1 = carry1;
        let (c2, c3) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 16);
        let (c4, c5) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 32);
        let (c6, c7) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 48);
        let (c8, c9) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 64);
        let (c10, c11) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 80);
        let (c12, c13) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 96);
        let (c14, c15) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 112);
        let (c16, c17) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 128);

        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 32), c4);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 40), c5);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 48), c6);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 56), c7);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 64), c8);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 72), c9);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 80), c10);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 88), c11);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 96), c12);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 104), c13);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 112), c14);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 120), c15);

        let (bits0, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(x)),
            window0,
            c0,
            c1,
            c2,
            c3,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES;
        let (bits1, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c2,
            c3,
            c4,
            c5,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 2;
        let (bits2, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c4,
            c5,
            c6,
            c7,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 3;
        let (bits3, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c6,
            c7,
            c8,
            c9,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 4;
        let (bits4, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c8,
            c9,
            c10,
            c11,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 5;
        let (bits5, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c10,
            c11,
            c12,
            c13,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 6;
        let (bits6, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c12,
            c13,
            c14,
            c15,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 7;
        let (bits7, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c14,
            c15,
            c16,
            c17,
            offset_minus_half_term,
            bit_weights,
        );
        append_bits64_compact_runs(
            bits0 | (bits1 << 16) | (bits2 << 32) | (bits3 << 48),
            x,
            run_start,
            runs,
        );
        append_bits64_compact_runs(
            bits4 | (bits5 << 16) | (bits6 << 32) | (bits7 << 48),
            x + 64,
            run_start,
            runs,
        );
        window0 = next_window0;

        carry0 = c16;
        carry1 = c17;
        x += LANES * 8;
    }

    // Each step reads the column sums up to `x - RADIUS + LANES * 5`.
    while x - RADIUS + LANES * 5 <= width {
        let base = x - RADIUS;
        let c0 = carry0;
        let c1 = carry1;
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

        let (bits0, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(x)),
            window0,
            c0,
            c1,
            c2,
            c3,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES;
        let (bits1, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c2,
            c3,
            c4,
            c5,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 2;
        let (bits2, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c4,
            c5,
            c6,
            c7,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 3;
        let (bits3, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c6,
            c7,
            c8,
            c9,
            offset_minus_half_term,
            bit_weights,
        );
        append_bits64_compact_runs(
            bits0 | (bits1 << 16) | (bits2 << 32) | (bits3 << 48),
            x,
            run_start,
            runs,
        );
        window0 = next_window0;

        carry0 = c8;
        carry1 = c9;
        x += LANES * 4;
    }

    // Each step reads the column sums up to `x - RADIUS + LANES * 3`.
    while x - RADIUS + LANES * 3 <= width {
        let base = x - RADIUS;
        let c0 = carry0;
        let c1 = carry1;
        let (c2, c3) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 16);
        let (c4, c5) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 32);

        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);

        let (bits0, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(x)),
            window0,
            c0,
            c1,
            c2,
            c3,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES;
        let (bits1, next_window0) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c2,
            c3,
            c4,
            c5,
            offset_minus_half_term,
            bit_weights,
        );
        append_bits_compact_runs_len(bits0 | (bits1 << 16), 32, x, run_start, runs);
        window0 = next_window0;

        carry0 = c4;
        carry1 = c5;
        x += LANES * 2;
    }

    if x - RADIUS + LANES * 2 <= width {
        let base = x - RADIUS;
        let c0 = carry0;
        let c1 = carry1;
        let (c2, c3) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 16);
        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);

        let (bits, _) = adaptive_mean_radius5_inv_offset_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(x)),
            window0,
            c0,
            c1,
            c2,
            c3,
            offset_minus_half_term,
            bit_weights,
        );
        append_bits_compact_runs_len(bits, 16, x, run_start, runs);
        x += LANES;
    } else {
        // The last vector step left these columns in the carry registers.
        vst1q_u16(column_sums.as_mut_ptr().add(x - RADIUS), carry0);
        vst1q_u16(column_sums.as_mut_ptr().add(x - RADIUS + 8), carry1);
    }

    // The vector steps updated the column sums of `[0, x - RADIUS + LANES)`;
    // the scalar windows below read up to the last column.
    add_sub_u8_rows_to_u16_row_stride1_from(
        add_data,
        sub_data,
        column_sums,
        x - RADIUS + LANES,
        width,
    );
    while x < interior_end {
        let window_sum = radius5_interior_window_sum(column_sums, x);
        let foreground =
            radius5_foreground::<true>(*src_data.get_unchecked(x), window_sum, 121, OFFSET);
        append_scalar_foreground_compact_run(foreground, x, run_start, runs);
        x += 1;
    }
    for edge_x in interior_end..width {
        let foreground = radius5_edge_foreground::<true>(src_data, column_sums, edge_x, OFFSET);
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
unsafe fn adaptive_mean_radius7_add_sub_threshold_row_compact_runs_inv_offset<
    const OFFSET: u16,
>(
    src_data: &[u8],
    add_data: &[u8],
    sub_data: &[u8],
    column_sums: &mut [u16],
    width: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    const RADIUS: usize = 7;
    const LANES: usize = 16;
    debug_assert!(src_data.len() >= width);
    debug_assert!(add_data.len() >= width);
    debug_assert!(sub_data.len() >= width);
    debug_assert!(column_sums.len() >= width);
    debug_assert!(width >= INV_OFFSET_MIN_WIDTH);

    add_sub_u8_rows_to_u16_row_stride1_from(add_data, sub_data, column_sums, 0, LANES);

    for edge_x in 0..RADIUS {
        let foreground = box_edge_foreground::<RADIUS, true>(src_data, column_sums, edge_x, OFFSET);
        append_scalar_foreground_compact_run(foreground, edge_x, run_start, runs);
    }

    let offset_minus_half_term = vdupq_n_u16(OFFSET * 225 - 112);
    let interior_end = width - RADIUS;
    let mut x = RADIUS;
    let mut carry0 = vld1q_u16(column_sums.as_ptr());
    let mut carry1 = vld1q_u16(column_sums.as_ptr().add(8));
    let mut window0 = radius7_window0_sum_u16(column_sums, 0);
    let bit_weights = neon_mask_bit_weights_u16();

    // Each step reads the column sums up to `x - RADIUS + LANES * 9`.
    while x - RADIUS + LANES * 9 <= width {
        let base = x - RADIUS;
        let c0 = carry0;
        let c1 = carry1;
        let (c2, c3) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 16);
        let (c4, c5) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 32);
        let (c6, c7) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 48);
        let (c8, c9) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 64);
        let (c10, c11) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 80);
        let (c12, c13) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 96);
        let (c14, c15) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 112);
        let (c16, c17) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 128);

        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 32), c4);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 40), c5);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 48), c6);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 56), c7);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 64), c8);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 72), c9);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 80), c10);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 88), c11);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 96), c12);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 104), c13);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 112), c14);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 120), c15);

        let (bits0, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(x)),
            window0,
            c0,
            c1,
            c2,
            c3,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES;
        let (bits1, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c2,
            c3,
            c4,
            c5,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 2;
        let (bits2, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c4,
            c5,
            c6,
            c7,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 3;
        let (bits3, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c6,
            c7,
            c8,
            c9,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 4;
        let (bits4, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c8,
            c9,
            c10,
            c11,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 5;
        let (bits5, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c10,
            c11,
            c12,
            c13,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 6;
        let (bits6, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c12,
            c13,
            c14,
            c15,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 7;
        let (bits7, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c14,
            c15,
            c16,
            c17,
            offset_minus_half_term,
            bit_weights,
        );
        append_bits64_compact_runs(
            bits0 | (bits1 << 16) | (bits2 << 32) | (bits3 << 48),
            x,
            run_start,
            runs,
        );
        append_bits64_compact_runs(
            bits4 | (bits5 << 16) | (bits6 << 32) | (bits7 << 48),
            x + 64,
            run_start,
            runs,
        );
        window0 = next_window0;

        carry0 = c16;
        carry1 = c17;
        x += LANES * 8;
    }

    // Each step reads the column sums up to `x - RADIUS + LANES * 5`.
    while x - RADIUS + LANES * 5 <= width {
        let base = x - RADIUS;
        let c0 = carry0;
        let c1 = carry1;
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

        let (bits0, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(x)),
            window0,
            c0,
            c1,
            c2,
            c3,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES;
        let (bits1, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c2,
            c3,
            c4,
            c5,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 2;
        let (bits2, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c4,
            c5,
            c6,
            c7,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES * 3;
        let (bits3, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c6,
            c7,
            c8,
            c9,
            offset_minus_half_term,
            bit_weights,
        );
        append_bits64_compact_runs(
            bits0 | (bits1 << 16) | (bits2 << 32) | (bits3 << 48),
            x,
            run_start,
            runs,
        );
        window0 = next_window0;

        carry0 = c8;
        carry1 = c9;
        x += LANES * 4;
    }

    // Each step reads the column sums up to `x - RADIUS + LANES * 3`.
    while x - RADIUS + LANES * 3 <= width {
        let base = x - RADIUS;
        let c0 = carry0;
        let c1 = carry1;
        let (c2, c3) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 16);
        let (c4, c5) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 32);

        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);

        let (bits0, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(x)),
            window0,
            c0,
            c1,
            c2,
            c3,
            offset_minus_half_term,
            bit_weights,
        );
        window0 = next_window0;

        let next_x = x + LANES;
        let (bits1, next_window0) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(next_x)),
            window0,
            c2,
            c3,
            c4,
            c5,
            offset_minus_half_term,
            bit_weights,
        );
        append_bits_compact_runs_len(bits0 | (bits1 << 16), 32, x, run_start, runs);
        window0 = next_window0;

        carry0 = c4;
        carry1 = c5;
        x += LANES * 2;
    }

    if x - RADIUS + LANES * 2 <= width {
        let base = x - RADIUS;
        let c0 = carry0;
        let c1 = carry1;
        let (c2, c3) = add_sub_u8x16_to_u16_pair_vec(add_data, sub_data, column_sums, base + 16);
        vst1q_u16(column_sums.as_mut_ptr().add(base), c0);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 8), c1);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 16), c2);
        vst1q_u16(column_sums.as_mut_ptr().add(base + 24), c3);

        let (bits, _) = adaptive_mean_radius7_inv_offset4_bits_from_prefix_windows(
            vld1q_u8(src_data.as_ptr().add(x)),
            window0,
            c0,
            c1,
            c2,
            c3,
            offset_minus_half_term,
            bit_weights,
        );
        append_bits_compact_runs_len(bits, 16, x, run_start, runs);
        x += LANES;
    } else {
        // The last vector step left these columns in the carry registers.
        vst1q_u16(column_sums.as_mut_ptr().add(x - RADIUS), carry0);
        vst1q_u16(column_sums.as_mut_ptr().add(x - RADIUS + 8), carry1);
    }

    // The vector steps updated the column sums of `[0, x - RADIUS + LANES)`;
    // the scalar windows below read up to the last column.
    add_sub_u8_rows_to_u16_row_stride1_from(
        add_data,
        sub_data,
        column_sums,
        x - RADIUS + LANES,
        width,
    );
    while x < interior_end {
        let window_sum = box_interior_window_sum::<RADIUS>(column_sums, x);
        let foreground =
            box_foreground::<RADIUS, true>(*src_data.get_unchecked(x), window_sum, 225, OFFSET);
        append_scalar_foreground_compact_run(foreground, x, run_start, runs);
        x += 1;
    }
    for edge_x in interior_end..width {
        let foreground = box_edge_foreground::<RADIUS, true>(src_data, column_sums, edge_x, OFFSET);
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
