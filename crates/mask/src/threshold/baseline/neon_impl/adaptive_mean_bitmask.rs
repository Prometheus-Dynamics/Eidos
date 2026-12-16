#[inline(always)]
unsafe fn adaptive_mean_radius3_offset_threshold_row_bitmask_shrn_stride2_neon(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
    row_words: &mut [u64],
) -> usize {
    match polarity {
        ThresholdPolarity::Binary => {
            adaptive_mean_radius3_offset_threshold_row_bitmask_shrn_core::<false>(
                |x| vld2q_u8(src_data.as_ptr().add(x * 2)).0,
                column_sums,
                width,
                offset,
                row_words,
            )
        }
        ThresholdPolarity::BinaryInv => {
            adaptive_mean_radius3_offset_threshold_row_bitmask_shrn_core::<true>(
                |x| vld2q_u8(src_data.as_ptr().add(x * 2)).0,
                column_sums,
                width,
                offset,
                row_words,
            )
        }
    }
}

#[inline(always)]
unsafe fn adaptive_mean_box_offset_threshold_row_bitmask_shrn_stride1_neon<const RADIUS: usize>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
    row_words: &mut [u64],
) -> usize {
    match polarity {
        ThresholdPolarity::Binary => {
            adaptive_mean_box_offset_threshold_row_bitmask_shrn_core::<RADIUS, false>(
                |x| vld1q_u8(src_data.as_ptr().add(x)),
                column_sums,
                width,
                offset,
                row_words,
            )
        }
        ThresholdPolarity::BinaryInv => {
            adaptive_mean_box_offset_threshold_row_bitmask_shrn_core::<RADIUS, true>(
                |x| vld1q_u8(src_data.as_ptr().add(x)),
                column_sums,
                width,
                offset,
                row_words,
            )
        }
    }
}

#[inline(always)]
unsafe fn adaptive_mean_box_offset_threshold_row_bitmask_shrn_stride2_neon<const RADIUS: usize>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
    row_words: &mut [u64],
) -> usize {
    match polarity {
        ThresholdPolarity::Binary => {
            adaptive_mean_box_offset_threshold_row_bitmask_shrn_core::<RADIUS, false>(
                |x| vld2q_u8(src_data.as_ptr().add(x * 2)).0,
                column_sums,
                width,
                offset,
                row_words,
            )
        }
        ThresholdPolarity::BinaryInv => {
            adaptive_mean_box_offset_threshold_row_bitmask_shrn_core::<RADIUS, true>(
                |x| vld2q_u8(src_data.as_ptr().add(x * 2)).0,
                column_sums,
                width,
                offset,
                row_words,
            )
        }
    }
}

unsafe fn adaptive_mean_radius3_offset_threshold_row_runs_shrn_core<const INVERT: bool>(
    mut load_src: impl FnMut(usize) -> uint8x16_t,
    column_sums: &[u16],
    width: usize,
    y: u32,
    offset: u16,
    run_start: &mut usize,
    runs: &mut Vec<BinaryRun>,
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = vdupq_n_u16(24);
    let offset_term = vdupq_n_u16(offset.saturating_mul(49));
    let mut x = RADIUS;
    while x + 16 <= interior_end {
        let (lo_window, hi_window) = radius3_window_pair_u16(column_sums.as_ptr(), x);
        let src = load_src(x);
        let src_lo = vaddq_u16(mul_u16_by_49(vmovl_u8(vget_low_u8(src))), offset_term);
        let src_hi = vaddq_u16(mul_u16_by_49(vmovl_u8(vget_high_u8(src))), offset_term);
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
        let mask = vcombine_u8(vqmovn_u16(mask_lo), vqmovn_u16(mask_hi));
        let nibbles = vget_lane_u64::<0>(
            vreinterpret_u64_u8(vshrn_n_u16::<4>(vreinterpretq_u16_u8(mask))));
        append_nibble_mask_runs(nibbles, x, y, run_start, runs);
        x += 16;
    }
    x
}

#[allow(clippy::too_many_arguments)]
unsafe fn adaptive_mean_radius3_dark_bright_threshold_row_runs_shrn_core(
    mut load_src: impl FnMut(usize) -> uint8x16_t,
    column_sums: &[u16],
    width: usize,
    y: u32,
    dark_offset: u16,
    bright_delta: u16,
    bright_negative: bool,
    dark_run_start: &mut usize,
    bright_run_start: &mut usize,
    dark_runs: &mut Vec<BinaryRun>,
    bright_runs: &mut Vec<BinaryRun>,
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = vdupq_n_u16(24);
    let dark_offset_term = vdupq_n_u16(dark_offset.saturating_mul(49));
    let bright_offset_term = vdupq_n_u16(bright_delta.saturating_mul(49));
    let mut x = RADIUS;
    while x + 16 <= interior_end {
        let (lo_window, hi_window) = radius3_window_pair_u16(column_sums.as_ptr(), x);
        let threshold_lo = vaddq_u16(lo_window, half_count);
        let threshold_hi = vaddq_u16(hi_window, half_count);

        let src = load_src(x);
        let src_lo = vmovl_u8(vget_low_u8(src));
        let src_hi = vmovl_u8(vget_high_u8(src));

        let pixel49_lo = mul_u16_by_49(src_lo);
        let pixel49_hi = mul_u16_by_49(src_hi);

        let dark_src_lo = vaddq_u16(pixel49_lo, dark_offset_term);
        let dark_src_hi = vaddq_u16(pixel49_hi, dark_offset_term);
        let dark_mask_lo = vcgeq_u16(threshold_lo, dark_src_lo);
        let dark_mask_hi = vcgeq_u16(threshold_hi, dark_src_hi);
        let dark_mask = vcombine_u8(vqmovn_u16(dark_mask_lo), vqmovn_u16(dark_mask_hi));
        let dark_nibbles = vget_lane_u64::<0>(
            vreinterpret_u64_u8(vshrn_n_u16::<4>(vreinterpretq_u16_u8(dark_mask))));
        append_nibble_mask_runs(dark_nibbles, x, y, dark_run_start, dark_runs);

        let (bright_src_lo, bright_src_hi, bright_threshold_lo, bright_threshold_hi) =
            if bright_negative {
                (
                    pixel49_lo,
                    pixel49_hi,
                    vaddq_u16(threshold_lo, bright_offset_term),
                    vaddq_u16(threshold_hi, bright_offset_term),
                )
            } else {
                (
                    vaddq_u16(pixel49_lo, bright_offset_term),
                    vaddq_u16(pixel49_hi, bright_offset_term),
                    threshold_lo,
                    threshold_hi,
                )
            };
        let bright_mask_lo = vcgtq_u16(bright_src_lo, bright_threshold_lo);
        let bright_mask_hi = vcgtq_u16(bright_src_hi, bright_threshold_hi);
        let bright_mask = vcombine_u8(vqmovn_u16(bright_mask_lo), vqmovn_u16(bright_mask_hi));
        let bright_nibbles = vget_lane_u64::<0>(
            vreinterpret_u64_u8(vshrn_n_u16::<4>(vreinterpretq_u16_u8(bright_mask))));
        append_nibble_mask_runs(bright_nibbles, x, y, bright_run_start, bright_runs);
        x += 16;
    }
    x
}


/// One steady-state radius-3 row (window of seven rows, stride 1) with
/// the column-sum update fused in: each column sum is loaded once, moved by
/// `new_row - old_row`, stored, and its register feeds the 64-pixel window
/// sums directly, built from pair sums and copies shifted by `k` lanes
/// (`ext`, written `<<k`): `p + p<<2 + p<<4 + c<<6` with `p = c + c<<1`. This takes one column
/// load per eight lanes instead of seven unaligned loads, and fewer adds.
/// `left_edge` runs once columns `0..8` are updated. Returns the column
/// where the plain kernel resumes; every column below `width` is updated on
/// return.
///
/// # Safety
///
/// NEON must be available, `width >= 80`, `offset` in `3..=11`, and
/// `src`, `new_row`, `old_row` and `column_sums` at least `width` long:
/// the loop runs while `x + 69 <= width`, so its column loads and stores
/// (columns `x - 3 ..= x + 68`) and its source loads (`x ..= x + 63`)
/// stay below `width`, and the tail update stops at `width`.
#[cfg(target_arch = "aarch64")]
#[allow(clippy::too_many_arguments)]
pub(crate) unsafe fn r3_fused_row_compact_runs<const INVERT: bool>(
    src: &[u8],
    new_row: &[u8],
    old_row: &[u8],
    column_sums: &mut [u16],
    width: usize,
    offset: u16,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
    left_edge: impl FnOnce(&[u16], &mut usize, &mut CompactRunImage),
) -> usize {
    debug_assert!(width >= 80 && (3..=11).contains(&offset));
    debug_assert!(src.len() >= width && new_row.len() >= width && old_row.len() >= width);
    debug_assert!(column_sums.len() >= width);
    let c = column_sums.as_mut_ptr();
    let (n, o) = (new_row.as_ptr(), old_row.as_ptr());
    let update8 = |j: usize| {
        let v = vld1q_u16(c.add(j));
        let v = vsubw_u8(vaddw_u8(v, vld1_u8(n.add(j))), vld1_u8(o.add(j)));
        vst1q_u16(c.add(j), v);
        v
    };
    let mut r0 = update8(0);
    left_edge(core::slice::from_raw_parts(c, width), run_start, runs);
    let Some(offset_term) = offset.saturating_mul(49).checked_sub(24) else {
        unreachable!("callers pass offsets 3..=11")
    };
    let offset_term = vdupq_n_u16(offset_term);
    const BIT_WEIGHTS: [u8; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];
    let bit_weights = vld1q_u8(BIT_WEIGHTS.as_ptr());
    let mask_of = |x: usize, lo: uint16x8_t, hi: uint16x8_t| {
        let px = vld1q_u8(src.as_ptr().add(x));
        let src_lo = vmlaq_n_u16(offset_term, vmovl_u8(vget_low_u8(px)), 49);
        let src_hi = vmlaq_n_u16(offset_term, vmovl_u8(vget_high_u8(px)), 49);
        let (mask_lo, mask_hi) = if INVERT {
            (vcgeq_u16(lo, src_lo), vcgeq_u16(hi, src_hi))
        } else {
            (vcgtq_u16(src_lo, lo), vcgtq_u16(src_hi, hi))
        };
        vandq_u8(
            vuzp1q_u8(vreinterpretq_u8_u16(mask_lo), vreinterpretq_u8_u16(mask_hi)),
            bit_weights,
        )
    };
    let interior_end = width - 3;
    let mut x = 3;
    let mut flat = FlatRuns::begin(runs, *run_start, interior_end - x);
    while x + 69 <= width {
        let mut r = [r0; 9];
        for (k, reg) in r.iter_mut().enumerate().skip(1) {
            *reg = update8(x - 3 + 8 * k);
        }
        let p: [uint16x8_t; 9] = core::array::from_fn(|k| {
            let next = if k == 8 { r[8] } else { r[k + 1] };
            vaddq_u16(r[k], vextq_u16::<1>(r[k], next))
        });
        let w: [uint16x8_t; 8] = core::array::from_fn(|k| {
            let (pk, pn) = (p[k], p[k + 1]);
            vaddq_u16(
                vaddq_u16(pk, vextq_u16::<2>(pk, pn)),
                vaddq_u16(vextq_u16::<4>(pk, pn), vextq_u16::<6>(r[k], r[k + 1])),
            )
        });
        let w0 = mask_of(x, w[0], w[1]);
        let w1 = mask_of(x + 16, w[2], w[3]);
        let w2 = mask_of(x + 32, w[4], w[5]);
        let w3 = mask_of(x + 48, w[6], w[7]);
        let pairs = vpaddq_u8(vpaddq_u8(w0, w1), vpaddq_u8(w2, w3));
        let bits = vgetq_lane_u64::<0>(vreinterpretq_u64_u8(vpaddq_u8(pairs, pairs)));
        flat.word(bits, x);
        r0 = r[8];
        x += 64;
    }
    flat.end(runs, run_start);
    // Columns from `x + 5` on are not updated yet.
    let mut j = x + 5;
    while j + 8 <= width {
        update8(j);
        j += 8;
    }
    for j in j..width {
        *c.add(j) = (*c.add(j)).wrapping_add(u16::from(*n.add(j))).wrapping_sub(u16::from(*o.add(j)));
    }
    x
}
unsafe fn adaptive_mean_radius3_offset_threshold_row_compact_runs_shrn_core<const INVERT: bool>(
    mut load_src: impl FnMut(usize) -> uint8x16_t,
    column_sums: &[u16],
    width: usize,
    offset: u16,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
    start: usize,
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    // `window + 24 >= 49 * src + 49 * offset` is `window >= 49 * src +
    // (49 * offset - 24)`, and likewise for `>`: the rounding half folds into
    // the per-pixel side, which one multiply-accumulate builds. Every term
    // stays below 2^14, so nothing wraps.
    let Some(offset_term) = offset.saturating_mul(49).checked_sub(24) else {
        return RADIUS.min(width);
    };
    let offset_term = vdupq_n_u16(offset_term);
    // The foreground mask of the 16 pixels at `x`, one byte per pixel.
    // Callers keep `x >= 3` and `x + 16 <= interior_end`, so the column sums
    // read (`x - 3 .. x + 19`) and the source block stay inside the row.
    // Each eight-lane window sum adds seven unaligned loads, one per column
    // offset: the A76 issues two loads a cycle beside its two vector pipes,
    // so this takes fewer vector operations than building the sums from
    // three aligned loads with lane extracts.
    let mut block_mask = |x: usize| {
        let column = column_sums.as_ptr().add(x - 3);
        let window = |at: usize| {
            let load = |k: usize| vld1q_u16(column.add(at + k));
            vaddq_u16(
                vaddq_u16(vaddq_u16(load(0), load(1)), vaddq_u16(load(2), load(3))),
                vaddq_u16(vaddq_u16(load(4), load(5)), load(6)),
            )
        };
        let (lo_window, hi_window) = (window(0), window(8));
        let src = load_src(x);
        let src_lo = vmlaq_n_u16(offset_term, vmovl_u8(vget_low_u8(src)), 49);
        let src_hi = vmlaq_n_u16(offset_term, vmovl_u8(vget_high_u8(src)), 49);
        let (mask_lo, mask_hi) = if INVERT {
            (vcgeq_u16(lo_window, src_lo), vcgeq_u16(hi_window, src_hi))
        } else {
            (vcgtq_u16(src_lo, lo_window), vcgtq_u16(src_hi, hi_window))
        };
        // Lanes are all ones or zeros, so their even bytes are the mask.
        vuzp1q_u8(vreinterpretq_u8_u16(mask_lo), vreinterpretq_u8_u16(mask_hi))
    };
    let mut x = start.max(RADIUS);
    // Four blocks per emission: their masks go to one 64-bit word (bit `k`
    // is pixel `x + k`), whose flips go straight into the run buffer
    // ([`FlatRuns`]: the first eight without a branch each), instead of a
    // zero/full test and a loop per 16 pixels. On busy frames that saves
    // most of the loop exits that mispredict. The runs are the same: every
    // emitter follows the same transitions with the same open run.
    // The bytes are weighted by their bit and summed pairwise three times
    // (`addp`), which leaves byte `k` of the result holding the bits of
    // pixels `8k .. 8k + 8`.
    const BIT_WEIGHTS: [u8; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];
    let bit_weights = vld1q_u8(BIT_WEIGHTS.as_ptr());
    let mut flat = FlatRuns::begin(runs, *run_start, interior_end - x);
    while x + 64 <= interior_end {
        let w0 = vandq_u8(block_mask(x), bit_weights);
        let w1 = vandq_u8(block_mask(x + 16), bit_weights);
        let w2 = vandq_u8(block_mask(x + 32), bit_weights);
        let w3 = vandq_u8(block_mask(x + 48), bit_weights);
        let pairs = vpaddq_u8(vpaddq_u8(w0, w1), vpaddq_u8(w2, w3));
        let bits = vgetq_lane_u64::<0>(vreinterpretq_u64_u8(vpaddq_u8(pairs, pairs)));
        flat.word(bits, x);
        x += 64;
    }
    flat.end(runs, run_start);
    // The rest of the interior in one word: whole blocks, then one block
    // ending at the interior's end, which overlaps pixels already in the
    // word and keeps only its new lanes (at most 48 + 15 bits in all).
    let block_bits = |mask: uint8x16_t| {
        let weighted = vandq_u8(mask, bit_weights);
        let pairs = vpaddq_u8(weighted, weighted);
        let pairs = vpaddq_u8(pairs, pairs);
        u64::from(vgetq_lane_u16::<0>(vreinterpretq_u16_u8(vpaddq_u8(pairs, pairs))))
    };
    let (word_x, mut word, mut filled) = (x, 0u64, 0usize);
    while x + 16 <= interior_end {
        word |= block_bits(block_mask(x)) << filled;
        filled += 16;
        x += 16;
    }
    if x < interior_end && interior_end >= RADIUS + 16 {
        let block_x = interior_end - 16;
        word |= (block_bits(block_mask(block_x)) >> (x - block_x)) << filled;
        filled += interior_end - x;
        x = interior_end;
    }
    crate::types::append_bit_runs(word, filled, word_x, run_start, runs);
    x
}

unsafe fn adaptive_mean_box_offset_threshold_row_compact_runs_shrn_core<
    const RADIUS: usize,
    const INVERT: bool,
>(
    mut load_src: impl FnMut(usize) -> uint8x16_t,
    column_sums: &[u16],
    width: usize,
    offset: u16,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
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
    while x + LANES * 2 <= interior_end {
        let base = x - RADIUS;
        let c0 = column_vec_u16(column_sums, base);
        let c1 = column_vec_u16(column_sums, base + 8);
        let c2 = column_vec_u16(column_sums, base + 16);
        let c3 = column_vec_u16(column_sums, base + 24);
        let c4 = column_vec_u16(column_sums, base + 32);
        let c5 = column_vec_u16(column_sums, base + 40);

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
        let nibbles = vget_lane_u64::<0>(
            vreinterpret_u64_u8(vshrn_n_u16::<4>(vreinterpretq_u16_u8(mask))));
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
        let nibbles = vget_lane_u64::<0>(
            vreinterpret_u64_u8(vshrn_n_u16::<4>(vreinterpretq_u16_u8(mask))));
        append_nibble_mask_compact_runs(nibbles, next_x, run_start, runs);

        x += LANES * 2;
    }
    while x + LANES <= interior_end {
        let base = x - RADIUS;
        let c0 = column_vec_u16(column_sums, base);
        let c1 = column_vec_u16(column_sums, base + 8);
        let c2 = column_vec_u16(column_sums, base + 16);
        let c3 = column_vec_u16(column_sums, base + 24);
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
        let nibbles = vget_lane_u64::<0>(
            vreinterpret_u64_u8(vshrn_n_u16::<4>(vreinterpretq_u16_u8(mask))));
        append_nibble_mask_compact_runs(nibbles, x, run_start, runs);
        x += LANES;
    }
    x
}

#[allow(clippy::too_many_arguments)]
unsafe fn adaptive_mean_large_box_offset_threshold_row_compact_runs_core<
    const RADIUS: usize,
    const STRIDE: usize,
    const INVERT: bool,
>(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    offset: u16,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
    vertical_count: u32,
) -> usize {
    const LANES: usize = 4;
    let full_width = RADIUS * 2 + 1;
    if width <= RADIUS * 2 || !(8..=31).contains(&RADIUS) {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let count = (full_width as u32).saturating_mul(vertical_count).max(1);
    let half_count = vdupq_n_u32(count / 2);
    let offset_term = vdupq_n_u32(u32::from(offset).saturating_mul(count));
    let count_u16 = count as u16;

    let mut x = RADIUS;
    if x + LANES > interior_end {
        return x;
    }
    let mut window_sum = sum_u16_window_u32(column_sums.as_ptr().add(x - RADIUS), full_width);
    let mut src_scratch = [0u8; 8];
    let mut windows = [0u32; LANES];
    let mut masks = [0u32; LANES];

    while x + LANES <= interior_end {
        let mut lane_window = window_sum;
        for lane in 0..LANES {
            windows[lane] = lane_window;
            if lane + 1 < LANES || x + LANES < interior_end {
                let px = x + lane;
                lane_window = lane_window
                    .saturating_sub(u32::from(*column_sums.get_unchecked(px - RADIUS)))
                    .saturating_add(u32::from(*column_sums.get_unchecked(px + RADIUS + 1)));
            }
        }
        window_sum = lane_window;

        let src4 = if STRIDE == 1 {
            vget_low_u16(vmovl_u8(vld1_u8(src_data.as_ptr().add(x))))
        } else {
            for lane in 0..LANES {
                src_scratch[lane] = *src_data.get_unchecked((x + lane) * STRIDE);
            }
            vget_low_u16(vmovl_u8(vld1_u8(src_scratch.as_ptr())))
        };

        let window_vec = vld1q_u32(windows.as_ptr());
        let threshold_vec = vaddq_u32(window_vec, half_count);
        let src_vec = vmlal_n_u16(offset_term, src4, count_u16);
        let mask_vec = if INVERT {
            vcgeq_u32(threshold_vec, src_vec)
        } else {
            vcgtq_u32(src_vec, threshold_vec)
        };
        vst1q_u32(masks.as_mut_ptr(), mask_vec);
        for lane in 0..LANES {
            append_scalar_foreground_compact_run(masks[lane] != 0, x + lane, run_start, runs);
        }
        x += LANES;
    }
    x
}
