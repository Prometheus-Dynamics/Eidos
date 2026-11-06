/// The eight column sums at `index`. A load past the end of the row gathers
/// the entries that exist and fills the rest with zeros, so no read leaves
/// the slice. The lanes that see a filler belong to pixels whose windows
/// reach past the row; the box blocks only keep pixels whose windows lie
/// inside it, so no result depends on a filler.
#[inline(always)]
unsafe fn column_vec_u16(column_sums: &[u16], index: usize) -> uint16x8_t {
    if index + 8 <= column_sums.len() {
        return vld1q_u16(column_sums.as_ptr().add(index));
    }
    let mut lanes = [0u16; 8];
    for (k, lane) in lanes.iter_mut().enumerate() {
        if let Some(&value) = column_sums.get(index + k) {
            *lane = value;
        }
    }
    vld1q_u16(lanes.as_ptr())
}

/// The radius-3 window sums of `column_sums` at `x` and `x + 8`, from
/// fourteen unaligned loads: lane `j` of the first is the sum of
/// `column_sums[x + j - 3 ..= x + j + 3]`, lane `j` of the second the same
/// sum at `x + 8 + j`. The loads read `column_sums[x - 3 ..= x + 18]`, so a
/// caller with `x >= 3` and `x + 16 <= width - 3` stays inside the row. (Three
/// loads at `x - 3`, `x + 5` and `x + 13` would reach `x + 20`, past the end.)
#[inline(always)]
unsafe fn radius3_window_pair_u16(column_sums: *const u16, x: usize) -> (uint16x8_t, uint16x8_t) {
    let column = column_sums.add(x - 3);
    let window = |at: usize| {
        let load = |k: usize| vld1q_u16(column.add(at + k));
        vaddq_u16(
            vaddq_u16(vaddq_u16(load(0), load(1)), vaddq_u16(load(2), load(3))),
            vaddq_u16(vaddq_u16(load(4), load(5)), load(6)),
        )
    };
    (window(0), window(8))
}

#[inline(always)]
unsafe fn adaptive_mean_radius3_offset5_threshold_row_bitmask_shrn_stride1_inv_core(
    src_data: &[u8],
    column_sums: &[u16],
    width: usize,
    row_words: &mut [u64],
) -> usize {
    const RADIUS: usize = 3;
    if width <= RADIUS * 2 {
        return RADIUS.min(width);
    }
    let interior_end = width - RADIUS;
    let half_count = vdupq_n_u16(24);
    let offset_term = vdupq_n_u16(294);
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

#[inline(always)]
unsafe fn adaptive_mean_radius3_offset_threshold_16_bits<const INVERT: bool>(
    load_src: &mut impl FnMut(usize) -> uint8x16_t,
    column_sums: &[u16],
    x: usize,
    offset_term: uint16x8_t,
    half_count: uint16x8_t,
) -> u64 {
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
    nibble_mask_to_bits(nibbles)
}

#[inline(always)]
unsafe fn adaptive_mean_box_offset_threshold_16_bits<const RADIUS: usize, const INVERT: bool>(
    load_src: &mut impl FnMut(usize) -> uint8x16_t,
    column_sums: &[u16],
    x: usize,
    count_vec: uint16x8_t,
    offset_term: uint16x8_t,
    half_count: uint16x8_t,
) -> u64 {
    let base = x - RADIUS;
    let c0 = column_vec_u16(column_sums, base);
    let c1 = column_vec_u16(column_sums, base + 8);
    let c2 = column_vec_u16(column_sums, base + 16);
    let c3 = column_vec_u16(column_sums, base + 24);
    let lo_window = sum_ext_width_u16::<RADIUS>(c0, c1, c2);
    let hi_window = sum_ext_width_u16::<RADIUS>(c1, c2, c3);
    let src = load_src(x);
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
    let mask = vcombine_u8(vqmovn_u16(mask_lo), vqmovn_u16(mask_hi));
    let nibbles = vget_lane_u64::<0>(
        vreinterpret_u64_u8(vshrn_n_u16::<4>(vreinterpretq_u16_u8(mask))));
    nibble_mask_to_bits(nibbles)
}

#[inline(always)]
unsafe fn adaptive_mean_radius3_offset_threshold_16_bits_stride1_inv(
    src_data: &[u8],
    column_sums: &[u16],
    x: usize,
    offset_term: uint16x8_t,
    half_count: uint16x8_t,
) -> u64 {
    let (lo_window, hi_window) = radius3_window_pair_u16(column_sums.as_ptr(), x);
    let src = vld1q_u8(src_data.as_ptr().add(x));
    let src_lo = vaddq_u16(mul_u16_by_49(vmovl_u8(vget_low_u8(src))), offset_term);
    let src_hi = vaddq_u16(mul_u16_by_49(vmovl_u8(vget_high_u8(src))), offset_term);
    let lo_threshold = vaddq_u16(lo_window, half_count);
    let hi_threshold = vaddq_u16(hi_window, half_count);
    let mask = vcombine_u8(
        vqmovn_u16(vcgeq_u16(lo_threshold, src_lo)),
        vqmovn_u16(vcgeq_u16(hi_threshold, src_hi)),
    );
    let nibbles = vget_lane_u64::<0>(
        vreinterpret_u64_u8(vshrn_n_u16::<4>(vreinterpretq_u16_u8(mask))));
    nibble_mask_to_bits(nibbles)
}

#[inline(always)]
fn append_nibble_mask_runs(
    nibbles: u64,
    x_start: usize,
    y: u32,
    run_start: &mut usize,
    runs: &mut Vec<BinaryRun>,
) {
    const NO_RUN: usize = usize::MAX;
    // One nibble per pixel, so a foreground span is all ones. (0x0f0f...
    // is every other pixel, which an earlier fast path mistook for a full
    // span and so dropped the gaps.)
    const ALL_FOREGROUND_NIBBLES: u64 = u64::MAX;
    if nibbles == 0 {
        if *run_start != NO_RUN {
            push_binary_run_reserved(
                runs,
                BinaryRun {
                    y,
                    start_x: *run_start as u32,
                    end_x: x_start as u32,
                },
            );
            *run_start = NO_RUN;
        }
        return;
    }
    if nibbles == ALL_FOREGROUND_NIBBLES {
        if *run_start == NO_RUN {
            *run_start = x_start;
        }
        return;
    }
    let mut transitions = nibbles ^ ((nibbles << 4) | if *run_start != NO_RUN { 0xf } else { 0 });
    transitions &= 0x1111_1111_1111_1111;
    let mut in_run = *run_start != NO_RUN;
    while transitions != 0 {
        let bit = transitions.trailing_zeros() as usize;
        let offset = bit >> 2;
        let x = x_start + offset;
        if in_run {
            push_binary_run_reserved(
                runs,
                BinaryRun {
                    y,
                    start_x: *run_start as u32,
                    end_x: x as u32,
                },
            );
            *run_start = NO_RUN;
        } else {
            *run_start = x;
        }
        in_run = !in_run;
        transitions &= transitions - 1;
    }
}

#[inline(always)]
fn append_nibble_mask_compact_runs(
    nibbles: u64,
    x_start: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) {
    const NO_RUN: usize = usize::MAX;
    // One nibble per pixel, so a foreground span is all ones. (0x0f0f...
    // is every other pixel, which an earlier fast path mistook for a full
    // span and so dropped the gaps.)
    const ALL_FOREGROUND_NIBBLES: u64 = u64::MAX;
    if nibbles == 0 {
        if *run_start != NO_RUN {
            push_compact_run_reserved(
                runs,
                RowRun {
                    start_x: *run_start as u16,
                    end_x: x_start as u16,
                },
            );
            *run_start = NO_RUN;
        }
        return;
    }
    if nibbles == ALL_FOREGROUND_NIBBLES {
        if *run_start == NO_RUN {
            *run_start = x_start;
        }
        return;
    }
    let mut transitions = nibbles ^ ((nibbles << 4) | if *run_start != NO_RUN { 0xf } else { 0 });
    transitions &= 0x1111_1111_1111_1111;
    let mut in_run = *run_start != NO_RUN;
    while transitions != 0 {
        let bit = transitions.trailing_zeros() as usize;
        let offset = bit >> 2;
        let x = x_start + offset;
        if in_run {
            push_compact_run_reserved(
                runs,
                RowRun {
                    start_x: *run_start as u16,
                    end_x: x as u16,
                },
            );
            *run_start = NO_RUN;
        } else {
            *run_start = x;
        }
        in_run = !in_run;
        transitions &= transitions - 1;
    }
}

#[inline(always)]
unsafe fn neon_mask_bit_weights_u16() -> uint16x8_t {
    const BIT_WEIGHTS: [u16; 8] = [1, 2, 4, 8, 16, 32, 64, 128];
    vld1q_u16(BIT_WEIGHTS.as_ptr())
}

#[inline(always)]
fn append_bits64_compact_runs_gap1(
    mut bits: u64,
    x_start: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) {
    const NO_RUN: usize = usize::MAX;
    if bits == 0 {
        if *run_start != NO_RUN {
            push_compact_run_reserved_gap1(
                runs,
                RowRun {
                    start_x: *run_start as u16,
                    end_x: x_start as u16,
                },
            );
            *run_start = NO_RUN;
        }
        return;
    }
    if bits == u64::MAX {
        if *run_start == NO_RUN {
            *run_start = x_start;
        }
        return;
    }
    bits = close_small_bit_gaps_2(bits);
    let mut local_run_start = *run_start;
    let mut in_run = local_run_start != NO_RUN;
    let mut transitions = bits ^ ((bits << 1) | if in_run { 1 } else { 0 });
    while transitions != 0 {
        let offset = transitions.trailing_zeros() as usize;
        let x = x_start + offset;
        if in_run {
            push_compact_run_reserved_gap1(
                runs,
                RowRun {
                    start_x: local_run_start as u16,
                    end_x: x as u16,
                },
            );
            local_run_start = NO_RUN;
        } else {
            local_run_start = x;
        }
        in_run = !in_run;
        transitions &= transitions - 1;
    }
    *run_start = local_run_start;
}

#[inline(always)]
fn append_two_bits16_compact_runs_gap1(
    bits0: u64,
    bits1: u64,
    x_start: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) {
    let bits0 = close_small_bit_gaps_2(bits0) & 0xffff;
    let bits1 = close_small_bit_gaps_2(bits1) & 0xffff;
    append_bits_compact_runs_gap1_len(bits0 | (bits1 << 16), 32, x_start, run_start, runs);
}

/// Runs cut from 64-pixel words straight into the run buffer, which holds
/// a row's runs as alternating starts and ends ([`RowRun`] is `repr(C)`):
/// each flip of a word writes its x, and a word's first eight flips are
/// written without a branch per flip (the slots past its flips are
/// scratch the next word overwrites), so a word costs no mispredicted loop
/// exit unless it holds more than eight flips. An open run is its start
/// written last, with an odd count. The runs are those
/// [`append_bits64_compact_runs`] pushes.
struct FlatRuns {
    base: *mut u16,
    /// Starts and ends written.
    count: usize,
}

impl FlatRuns {
    const NO_RUN: usize = usize::MAX;

    /// Room for `pixels` more pixels of flips (at most one per pixel) and
    /// eight slots of scratch, the open run of `run_start` carried in.
    #[inline(always)]
    unsafe fn begin(runs: &mut CompactRunImage, run_start: usize, pixels: usize) -> Self {
        let need = (pixels + 1 + 8).div_ceil(2) + 1;
        if runs.runs.capacity() - runs.runs.len() < need {
            runs.runs.reserve(need);
        }
        let base = runs.runs.as_mut_ptr().cast::<u16>();
        let mut count = runs.runs.len() * 2;
        if run_start != Self::NO_RUN {
            *base.add(count) = run_start as u16;
            count += 1;
        }
        Self { base, count }
    }

    /// The flips of `bits` (bit `k` is pixel `x + k`).
    #[inline(always)]
    unsafe fn word(&mut self, bits: u64, x: usize) {
        let mut flips = bits ^ ((bits << 1) | (self.count & 1) as u64);
        if flips == 0 {
            return;
        }
        let total = flips.count_ones() as usize;
        let out = self.base.add(self.count);
        for k in 0..8 {
            *out.add(k) = (x as u32 + flips.trailing_zeros()) as u16;
            flips &= flips.wrapping_sub(1);
        }
        let mut k = 8;
        while flips != 0 {
            *out.add(k) = (x as u32 + flips.trailing_zeros()) as u16;
            flips &= flips - 1;
            k += 1;
        }
        self.count += total;
    }

    /// Closes the buffer: whole runs become the buffer's length, and an open
    /// run goes back to `run_start`.
    #[inline(always)]
    unsafe fn end(self, runs: &mut CompactRunImage, run_start: &mut usize) {
        let mut count = self.count;
        if count & 1 == 1 {
            count -= 1;
            *run_start = usize::from(*self.base.add(count));
        } else {
            *run_start = Self::NO_RUN;
        }
        runs.runs.set_len(count / 2);
    }
}

#[inline(always)]
fn append_bits64_compact_runs(
    bits: u64,
    x_start: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) {
    const NO_RUN: usize = usize::MAX;
    if bits == 0 {
        if *run_start != NO_RUN {
            push_compact_run_reserved(
                runs,
                RowRun {
                    start_x: *run_start as u16,
                    end_x: x_start as u16,
                },
            );
            *run_start = NO_RUN;
        }
        return;
    }
    if bits == u64::MAX {
        if *run_start == NO_RUN {
            *run_start = x_start;
        }
        return;
    }
    let mut local_run_start = *run_start;
    let mut in_run = local_run_start != NO_RUN;
    let mut transitions = bits ^ ((bits << 1) | if in_run { 1 } else { 0 });
    while transitions != 0 {
        let offset = transitions.trailing_zeros() as usize;
        let x = x_start + offset;
        if in_run {
            push_compact_run_reserved(
                runs,
                RowRun {
                    start_x: local_run_start as u16,
                    end_x: x as u16,
                },
            );
            local_run_start = NO_RUN;
        } else {
            local_run_start = x;
        }
        in_run = !in_run;
        transitions &= transitions - 1;
    }
    *run_start = local_run_start;
}

#[inline(always)]
fn append_bits_compact_runs_gap1_len(
    bits: u64,
    len: usize,
    x_start: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) {
    const NO_RUN: usize = usize::MAX;
    debug_assert!(len > 0 && len < 64);
    let valid_mask = (1u64 << len) - 1;
    let bits = bits & valid_mask;
    if bits == 0 {
        if *run_start != NO_RUN {
            push_compact_run_reserved_gap1(
                runs,
                RowRun {
                    start_x: *run_start as u16,
                    end_x: x_start as u16,
                },
            );
            *run_start = NO_RUN;
        }
        return;
    }
    if bits == valid_mask {
        if *run_start == NO_RUN {
            *run_start = x_start;
        }
        return;
    }
    let mut local_run_start = *run_start;
    let mut in_run = local_run_start != NO_RUN;
    let mut transitions = (bits ^ ((bits << 1) | if in_run { 1 } else { 0 })) & valid_mask;
    while transitions != 0 {
        let offset = transitions.trailing_zeros() as usize;
        let x = x_start + offset;
        if in_run {
            push_compact_run_reserved_gap1(
                runs,
                RowRun {
                    start_x: local_run_start as u16,
                    end_x: x as u16,
                },
            );
            local_run_start = NO_RUN;
        } else {
            local_run_start = x;
        }
        in_run = !in_run;
        transitions &= transitions - 1;
    }
    *run_start = local_run_start;
}

#[inline(always)]
fn append_bits_compact_runs_len(
    bits: u64,
    len: usize,
    x_start: usize,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) {
    const NO_RUN: usize = usize::MAX;
    debug_assert!(len > 0 && len < 64);
    let valid_mask = (1u64 << len) - 1;
    let bits = bits & valid_mask;
    if bits == 0 {
        if *run_start != NO_RUN {
            push_compact_run_reserved(
                runs,
                RowRun {
                    start_x: *run_start as u16,
                    end_x: x_start as u16,
                },
            );
            *run_start = NO_RUN;
        }
        return;
    }
    if bits == valid_mask {
        if *run_start == NO_RUN {
            *run_start = x_start;
        }
        return;
    }
    let mut local_run_start = *run_start;
    let mut in_run = local_run_start != NO_RUN;
    let mut transitions = (bits ^ ((bits << 1) | if in_run { 1 } else { 0 })) & valid_mask;
    while transitions != 0 {
        let offset = transitions.trailing_zeros() as usize;
        let x = x_start + offset;
        if in_run {
            push_compact_run_reserved(
                runs,
                RowRun {
                    start_x: local_run_start as u16,
                    end_x: x as u16,
                },
            );
            local_run_start = NO_RUN;
        } else {
            local_run_start = x;
        }
        in_run = !in_run;
        transitions &= transitions - 1;
    }
    *run_start = local_run_start;
}

#[inline(always)]
fn close_small_bit_gaps_2(bits: u64) -> u64 {
    let one_gap = (bits << 1) & (bits >> 1);
    let two_gap_left = (bits << 1) & (bits >> 2);
    let two_gap_right = (bits << 2) & (bits >> 1);
    bits | one_gap | two_gap_left | two_gap_right
}

fn nibble_mask_to_bits(nibbles: u64) -> u64 {
    let mut packed = (nibbles & 0x0101_0101_0101_0101) | ((nibbles >> 3) & 0x0202_0202_0202_0202);
    packed = (packed | (packed >> 6)) & 0x0f0f_0f0f_0f0f_0f0f;
    packed = (packed | (packed >> 12)) & 0x00ff_00ff_00ff_00ff;
    packed = (packed | (packed >> 24)) & 0x0000_ffff_0000_ffff;
    (packed | (packed >> 48)) & 0x0000_0000_0000_ffff
}

#[inline(always)]
unsafe fn or_row_bits_unchecked(row_words: &mut [u64], x: usize, bits: u64) {
    let word_index = x >> 6;
    let shift = x & 63;
    let words = row_words.as_mut_ptr();
    *words.add(word_index) |= bits << shift;
    if shift > 48 {
        *words.add(word_index + 1) |= bits >> (64 - shift);
    }
}

#[inline(always)]
fn push_binary_run_reserved(runs: &mut Vec<BinaryRun>, run: BinaryRun) {
    if runs.len() < runs.capacity() {
        unsafe {
            let len = runs.len();
            runs.as_mut_ptr().add(len).write(run);
            runs.set_len(len + 1);
        }
    } else {
        runs.push(run);
    }
}

#[inline(always)]
fn push_compact_run_reserved(runs: &mut CompactRunImage, run: RowRun) {
    debug_assert!(!run.is_empty());
    debug_assert!(u32::from(run.end_x) <= runs.width);
    if runs.runs.len() < runs.runs.capacity() {
        unsafe {
            let len = runs.runs.len();
            runs.runs.as_mut_ptr().add(len).write(run);
            runs.runs.set_len(len + 1);
        }
    } else {
        runs.runs.push(run);
    }
}

#[inline(always)]
fn push_compact_run_reserved_gap1(runs: &mut CompactRunImage, run: RowRun) {
    const MAX_HORIZONTAL_GAP: u32 = 2;
    debug_assert!(!run.is_empty());
    debug_assert!(u32::from(run.end_x) <= runs.width);
    let len = runs.runs.len();
    if len > runs.current_row_start {
        unsafe {
            let last = runs.runs.get_unchecked_mut(len - 1);
            if u32::from(run.start_x) <= u32::from(last.end_x) + MAX_HORIZONTAL_GAP {
                if run.end_x > last.end_x {
                    last.end_x = run.end_x;
                }
                return;
            }
        }
    }
    if len < runs.runs.capacity() {
        unsafe {
            runs.runs.as_mut_ptr().add(len).write(run);
            runs.runs.set_len(len + 1);
        }
    } else {
        runs.runs.push(run);
    }
}

unsafe fn adaptive_mean_radius3_offset5_threshold_row_u16_core(
    mut load_src: impl FnMut(usize) -> uint8x16_t,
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
        let (mask_lo, mask_hi) = match polarity {
            ThresholdPolarity::Binary => (
                vcgtq_u16(src_lo, lo_threshold),
                vcgtq_u16(src_hi, hi_threshold),
            ),
            ThresholdPolarity::BinaryInv => (
                vcgeq_u16(lo_threshold, src_lo),
                vcgeq_u16(hi_threshold, src_hi),
            ),
        };
        let mask = vcombine_u8(vqmovn_u16(mask_lo), vqmovn_u16(mask_hi));
        vst1q_u8(dst_data.as_mut_ptr().add(x), mask);
        x += 16;
    }
    x
}

unsafe fn adaptive_gaussian_radius3_offset5_threshold_row_u16_neon(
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
    let half_count = vdupq_n_u32(2048);
    let offset_term = vdupq_n_u32(24_576);
    let full_weight = vdupq_n_u32(4096);
    let mut x = RADIUS;
    while x + 8 <= interior_end {
        let window0 = weighted_radius3_sum_u16x4(row0, row1, row2, row3, row4, row5, row6, x);
        let window1 = weighted_radius3_sum_u16x4(row0, row1, row2, row3, row4, row5, row6, x + 4);
        // Eight source bytes at `x`: the loop keeps `x + 8 <= width - 3`, so a
        // 16-byte load would read up to eight bytes past the row.
        let src = vmovl_u8(vld1_u8(src_data.as_ptr().add(x)));
        let src_lo = vmovl_u16(vget_low_u16(src));
        let src_hi = vmovl_u16(vget_high_u16(src));
        let upper0 = vaddq_u32(vmulq_u32(src_lo, full_weight), offset_term);
        let upper1 = vaddq_u32(vmulq_u32(src_hi, full_weight), offset_term);
        let mask0 = vcgtq_u32(upper0, vaddq_u32(window0, half_count));
        let mask1 = vcgtq_u32(upper1, vaddq_u32(window1, half_count));
        vst1_u8(
            dst_data.as_mut_ptr().add(x),
            vqmovn_u16(vcombine_u16(vqmovn_u32(mask0), vqmovn_u32(mask1))),
        );
        x += 8;
    }
    x
}

unsafe fn classify_hysteresis_native_row_neon(
    data: &[u8],
    low: u8,
    high: u8,
    state: &mut [u8],
    len: usize,
) -> usize {
    let mut x = 0usize;
    let one = vdupq_n_u8(1);
    let two = vdupq_n_u8(2);
    let low_cutoff = vdupq_n_u8(low.wrapping_sub(1));
    let high_cutoff = vdupq_n_u8(high.wrapping_sub(1));
    while x + 16 <= len {
        let values = vld1q_u8(data.as_ptr().add(x));
        let high_mask = if high == 0 {
            vdupq_n_u8(255)
        } else {
            vcgtq_u8(values, high_cutoff)
        };
        let low_mask = if low == 0 {
            vdupq_n_u8(255)
        } else {
            vcgtq_u8(values, low_cutoff)
        };
        let weak = vandq_u8(vbicq_u8(low_mask, high_mask), one);
        let strong = vandq_u8(high_mask, two);
        vst1q_u8(state.as_mut_ptr().add(x), vorrq_u8(weak, strong));
        x += 16;
    }
    x
}

unsafe fn classify_hysteresis_strided2_row_neon(
    data: &[u8],
    low: u8,
    high: u8,
    state: &mut [u8],
    len: usize,
) -> usize {
    let mut x = 0usize;
    let one = vdupq_n_u8(1);
    let two = vdupq_n_u8(2);
    let low_cutoff = vdupq_n_u8(low.wrapping_sub(1));
    let high_cutoff = vdupq_n_u8(high.wrapping_sub(1));
    while x + 16 <= len {
        let values = vld2q_u8(data.as_ptr().add(x * 2)).0;
        let high_mask = if high == 0 {
            vdupq_n_u8(255)
        } else {
            vcgtq_u8(values, high_cutoff)
        };
        let low_mask = if low == 0 {
            vdupq_n_u8(255)
        } else {
            vcgtq_u8(values, low_cutoff)
        };
        let weak = vandq_u8(vbicq_u8(low_mask, high_mask), one);
        let strong = vandq_u8(high_mask, two);
        vst1q_u8(state.as_mut_ptr().add(x), vorrq_u8(weak, strong));
        x += 16;
    }
    x
}

