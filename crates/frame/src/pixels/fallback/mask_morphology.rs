#[inline]
fn masked_saturating_add_else_sub_u8_row_scalar(
    mask: &[u8],
    row: &mut [u8],
    add_value: u8,
    sub_value: u8,
) {
    let mut mask_chunks = mask.chunks_exact(8);
    let mut row_chunks = row.chunks_exact_mut(8);
    for (mask, row) in mask_chunks.by_ref().zip(row_chunks.by_ref()) {
        row[0] = if mask[0] != 0 {
            row[0].saturating_add(add_value)
        } else {
            row[0].saturating_sub(sub_value)
        };
        row[1] = if mask[1] != 0 {
            row[1].saturating_add(add_value)
        } else {
            row[1].saturating_sub(sub_value)
        };
        row[2] = if mask[2] != 0 {
            row[2].saturating_add(add_value)
        } else {
            row[2].saturating_sub(sub_value)
        };
        row[3] = if mask[3] != 0 {
            row[3].saturating_add(add_value)
        } else {
            row[3].saturating_sub(sub_value)
        };
        row[4] = if mask[4] != 0 {
            row[4].saturating_add(add_value)
        } else {
            row[4].saturating_sub(sub_value)
        };
        row[5] = if mask[5] != 0 {
            row[5].saturating_add(add_value)
        } else {
            row[5].saturating_sub(sub_value)
        };
        row[6] = if mask[6] != 0 {
            row[6].saturating_add(add_value)
        } else {
            row[6].saturating_sub(sub_value)
        };
        row[7] = if mask[7] != 0 {
            row[7].saturating_add(add_value)
        } else {
            row[7].saturating_sub(sub_value)
        };
    }
    for (mask, row) in mask_chunks
        .remainder()
        .iter()
        .zip(row_chunks.into_remainder())
    {
        if *mask != 0 {
            *row = row.saturating_add(add_value);
        } else {
            *row = row.saturating_sub(sub_value);
        }
    }
}

#[inline]
fn invert_mask_row_scalar(row: &mut [u8]) {
    let mut chunks = row.chunks_exact_mut(8);
    for chunk in &mut chunks {
        chunk[0] = 255u8.saturating_sub(chunk[0]);
        chunk[1] = 255u8.saturating_sub(chunk[1]);
        chunk[2] = 255u8.saturating_sub(chunk[2]);
        chunk[3] = 255u8.saturating_sub(chunk[3]);
        chunk[4] = 255u8.saturating_sub(chunk[4]);
        chunk[5] = 255u8.saturating_sub(chunk[5]);
        chunk[6] = 255u8.saturating_sub(chunk[6]);
        chunk[7] = 255u8.saturating_sub(chunk[7]);
    }
    for byte in chunks.into_remainder() {
        *byte = 255u8.saturating_sub(*byte);
    }
}

#[inline]
fn combine_binary_mask_row_scalar(
    mode: BinaryMaskCombineMode,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    for ((lhs, rhs), dst) in lhs.iter().zip(rhs.iter()).zip(dst.iter_mut()) {
        let lhs_on = *lhs != 0;
        let rhs_on = *rhs != 0;
        let on = match mode {
            BinaryMaskCombineMode::And => lhs_on && rhs_on,
            BinaryMaskCombineMode::Or => lhs_on || rhs_on,
            BinaryMaskCombineMode::Xor => lhs_on ^ rhs_on,
            BinaryMaskCombineMode::Subtract => lhs_on && !rhs_on,
            BinaryMaskCombineMode::Replace => lhs_on,
        };
        *dst = 0u8.wrapping_sub(on as u8);
    }
}

#[inline]
fn threshold_luma_native_row_scalar(level: u8, src: &[u8], dst: &mut [u8]) {
    for (src, dst) in src.iter().zip(dst.iter_mut()) {
        *dst = 0u8.wrapping_sub((*src >= level) as u8);
    }
}

#[inline]
fn threshold_luma_strided_row_scalar(
    level: u8,
    stride: usize,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    for x in 0..width {
        dst[x] = 0u8.wrapping_sub((src[x * stride] >= level) as u8);
    }
}

#[inline]
fn luma_strided_row_scalar(stride: usize, width: usize, src: &[u8], dst: &mut [u8]) {
    for x in 0..width {
        dst[x] = src[x * stride];
    }
}

#[inline]
fn threshold_packed_luma_row_layout<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    level: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(src.len() / BPP);
    let threshold_sum = u16::from(level) << 8;
    let mut x = 0usize;
    while x + 4 <= len {
        threshold_packed_luma_pixel::<BPP, R, G, B>(threshold_sum, src, dst, x);
        threshold_packed_luma_pixel::<BPP, R, G, B>(threshold_sum, src, dst, x + 1);
        threshold_packed_luma_pixel::<BPP, R, G, B>(threshold_sum, src, dst, x + 2);
        threshold_packed_luma_pixel::<BPP, R, G, B>(threshold_sum, src, dst, x + 3);
        x += 4;
    }
    while x < len {
        threshold_packed_luma_pixel::<BPP, R, G, B>(threshold_sum, src, dst, x);
        x += 1;
    }
}

#[inline(always)]
fn threshold_packed_luma_pixel<const BPP: usize, const R: usize, const G: usize, const B: usize>(
    threshold_sum: u16,
    src: &[u8],
    dst: &mut [u8],
    x: usize,
) {
    let offset = x * BPP;
    let sum = packed_luma_sum(src[offset + R], src[offset + G], src[offset + B]);
    dst[x] = 0u8.wrapping_sub((sum >= threshold_sum) as u8);
}

#[inline]
fn binary_morphology_3x3_inner_row_scalar(
    mode: BinaryMorphology3x3Mode,
    prev: &[u8],
    curr: &[u8],
    next: &[u8],
    dst: &mut [u8],
) {
    let len = prev.len().min(curr.len()).min(next.len()).min(dst.len());
    for (x, value) in dst
        .iter_mut()
        .enumerate()
        .take(len.saturating_sub(1))
        .skip(1)
    {
        let n = neighborhood_3x3_u8_clamp(prev, curr, next, x, len)
            .expect("binary morphology 3x3 caller validates row width");
        let dilated = n.values.iter().any(|value| *value != 0);
        let eroded = n.values.iter().all(|value| *value != 0);
        *value = match mode {
            BinaryMorphology3x3Mode::Dilate => 0u8.wrapping_sub(dilated as u8),
            BinaryMorphology3x3Mode::Erode => 0u8.wrapping_sub(eroded as u8),
            BinaryMorphology3x3Mode::Gradient => 0u8.wrapping_sub((dilated && !eroded) as u8),
        };
    }
}

#[inline]
fn difference_luma_native_mask_row_scalar(
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    for ((prev, current), dst) in prev.iter().zip(current).zip(dst.iter_mut()) {
        let delta = match mode {
            LumaDifferenceMode::Absolute => current.abs_diff(*prev),
            LumaDifferenceMode::CurrentBrighter => current.saturating_sub(*prev),
            LumaDifferenceMode::CurrentDarker => prev.saturating_sub(*current),
        };
        *dst = 0u8.wrapping_sub((delta > threshold) as u8);
    }
}

#[inline]
fn packed_luma_row_layout<const BPP: usize, const R: usize, const G: usize, const B: usize>(
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(src.len() / BPP);
    let mut x = 0usize;
    while x + 4 <= len {
        packed_luma_pixel::<BPP, R, G, B>(src, dst, x);
        packed_luma_pixel::<BPP, R, G, B>(src, dst, x + 1);
        packed_luma_pixel::<BPP, R, G, B>(src, dst, x + 2);
        packed_luma_pixel::<BPP, R, G, B>(src, dst, x + 3);
        x += 4;
    }
    while x < len {
        packed_luma_pixel::<BPP, R, G, B>(src, dst, x);
        x += 1;
    }
}

#[inline(always)]
fn packed_luma_pixel<const BPP: usize, const R: usize, const G: usize, const B: usize>(
    src: &[u8],
    dst: &mut [u8],
    x: usize,
) {
    let offset = x * BPP;
    dst[x] = packed_luma_rgb(src[offset + R], src[offset + G], src[offset + B]);
}

#[inline]
fn packed_luma_difference_mask_row_layout<
    const PREV_BPP: usize,
    const PREV_R: usize,
    const PREV_G: usize,
    const PREV_B: usize,
    const CURRENT_BPP: usize,
    const CURRENT_R: usize,
    const CURRENT_G: usize,
    const CURRENT_B: usize,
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
        .min(prev.len() / PREV_BPP)
        .min(current.len() / CURRENT_BPP);
    let mut x = 0usize;
    while x + 4 <= len {
        packed_luma_difference_mask_pixel::<
            PREV_BPP,
            PREV_R,
            PREV_G,
            PREV_B,
            CURRENT_BPP,
            CURRENT_R,
            CURRENT_G,
            CURRENT_B,
        >(mode, threshold, prev, current, dst, x);
        packed_luma_difference_mask_pixel::<
            PREV_BPP,
            PREV_R,
            PREV_G,
            PREV_B,
            CURRENT_BPP,
            CURRENT_R,
            CURRENT_G,
            CURRENT_B,
        >(mode, threshold, prev, current, dst, x + 1);
        packed_luma_difference_mask_pixel::<
            PREV_BPP,
            PREV_R,
            PREV_G,
            PREV_B,
            CURRENT_BPP,
            CURRENT_R,
            CURRENT_G,
            CURRENT_B,
        >(mode, threshold, prev, current, dst, x + 2);
        packed_luma_difference_mask_pixel::<
            PREV_BPP,
            PREV_R,
            PREV_G,
            PREV_B,
            CURRENT_BPP,
            CURRENT_R,
            CURRENT_G,
            CURRENT_B,
        >(mode, threshold, prev, current, dst, x + 3);
        x += 4;
    }
    while x < len {
        packed_luma_difference_mask_pixel::<
            PREV_BPP,
            PREV_R,
            PREV_G,
            PREV_B,
            CURRENT_BPP,
            CURRENT_R,
            CURRENT_G,
            CURRENT_B,
        >(mode, threshold, prev, current, dst, x);
        x += 1;
    }
}

#[inline(always)]
fn packed_luma_difference_mask_pixel<
    const PREV_BPP: usize,
    const PREV_R: usize,
    const PREV_G: usize,
    const PREV_B: usize,
    const CURRENT_BPP: usize,
    const CURRENT_R: usize,
    const CURRENT_G: usize,
    const CURRENT_B: usize,
>(
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
    x: usize,
) {
    let prev_offset = x * PREV_BPP;
    let current_offset = x * CURRENT_BPP;
    let prev = packed_luma_rgb(
        prev[prev_offset + PREV_R],
        prev[prev_offset + PREV_G],
        prev[prev_offset + PREV_B],
    );
    let current = packed_luma_rgb(
        current[current_offset + CURRENT_R],
        current[current_offset + CURRENT_G],
        current[current_offset + CURRENT_B],
    );
    let delta = match mode {
        LumaDifferenceMode::Absolute => current.abs_diff(prev),
        LumaDifferenceMode::CurrentBrighter => current.saturating_sub(prev),
        LumaDifferenceMode::CurrentDarker => prev.saturating_sub(current),
    };
    dst[x] = 0u8.wrapping_sub((delta > threshold) as u8);
}

#[inline(always)]
fn threshold_state_from_delta(delta: u8, low: u8, high: u8) -> u8 {
    if delta >= high {
        2
    } else if delta >= low {
        1
    } else {
        0
    }
}

#[inline]
fn threshold_state_packed_luma_pair_row_layout<
    const PREV_BPP: usize,
    const PREV_R: usize,
    const PREV_G: usize,
    const PREV_B: usize,
    const CURRENT_BPP: usize,
    const CURRENT_R: usize,
    const CURRENT_G: usize,
    const CURRENT_B: usize,
>(
    low: u8,
    high: u8,
    width: usize,
    prev: &[u8],
    current: &[u8],
    state: &mut [u8],
) {
    let len = width
        .min(state.len())
        .min(prev.len() / PREV_BPP)
        .min(current.len() / CURRENT_BPP);
    let mut x = 0usize;
    while x + 4 <= len {
        threshold_state_packed_luma_pair_pixel::<
            PREV_BPP,
            PREV_R,
            PREV_G,
            PREV_B,
            CURRENT_BPP,
            CURRENT_R,
            CURRENT_G,
            CURRENT_B,
        >(low, high, prev, current, state, x);
        threshold_state_packed_luma_pair_pixel::<
            PREV_BPP,
            PREV_R,
            PREV_G,
            PREV_B,
            CURRENT_BPP,
            CURRENT_R,
            CURRENT_G,
            CURRENT_B,
        >(low, high, prev, current, state, x + 1);
        threshold_state_packed_luma_pair_pixel::<
            PREV_BPP,
            PREV_R,
            PREV_G,
            PREV_B,
            CURRENT_BPP,
            CURRENT_R,
            CURRENT_G,
            CURRENT_B,
        >(low, high, prev, current, state, x + 2);
        threshold_state_packed_luma_pair_pixel::<
            PREV_BPP,
            PREV_R,
            PREV_G,
            PREV_B,
            CURRENT_BPP,
            CURRENT_R,
            CURRENT_G,
            CURRENT_B,
        >(low, high, prev, current, state, x + 3);
        x += 4;
    }
    while x < len {
        threshold_state_packed_luma_pair_pixel::<
            PREV_BPP,
            PREV_R,
            PREV_G,
            PREV_B,
            CURRENT_BPP,
            CURRENT_R,
            CURRENT_G,
            CURRENT_B,
        >(low, high, prev, current, state, x);
        x += 1;
    }
}

#[inline(always)]
fn threshold_state_packed_luma_pair_pixel<
    const PREV_BPP: usize,
    const PREV_R: usize,
    const PREV_G: usize,
    const PREV_B: usize,
    const CURRENT_BPP: usize,
    const CURRENT_R: usize,
    const CURRENT_G: usize,
    const CURRENT_B: usize,
>(
    low: u8,
    high: u8,
    prev: &[u8],
    current: &[u8],
    state: &mut [u8],
    x: usize,
) {
    let prev_offset = x * PREV_BPP;
    let current_offset = x * CURRENT_BPP;
    let prev_luma = packed_luma_rgb(
        prev[prev_offset + PREV_R],
        prev[prev_offset + PREV_G],
        prev[prev_offset + PREV_B],
    );
    let current_luma = packed_luma_rgb(
        current[current_offset + CURRENT_R],
        current[current_offset + CURRENT_G],
        current[current_offset + CURRENT_B],
    );
    state[x] = threshold_state_from_delta(current_luma.abs_diff(prev_luma), low, high);
}

#[inline(always)]
fn hysteresis_state_to_mask_pixel(
    weak: u8,
    strong: u8,
    prev_state: &[u8],
    current_state: &[u8],
    next_state: &[u8],
    len: usize,
    x: usize,
) -> u8 {
    if current_state[x] == strong {
        return 255;
    }
    if current_state[x] != weak {
        return 0;
    }
    let x0 = x.saturating_sub(1);
    let x1 = (x + 1).min(len - 1);
    let keep = prev_state[x0] == strong
        || prev_state[x] == strong
        || prev_state[x1] == strong
        || current_state[x0] == strong
        || current_state[x1] == strong
        || next_state[x0] == strong
        || next_state[x] == strong
        || next_state[x1] == strong;
    0u8.wrapping_sub(keep as u8)
}

#[inline(always)]
fn hysteresis_state_to_mask_interior_pixel(
    weak: u8,
    strong: u8,
    prev_state: &[u8],
    current_state: &[u8],
    next_state: &[u8],
    x: usize,
) -> u8 {
    if current_state[x] == strong {
        return 255;
    }
    if current_state[x] != weak {
        return 0;
    }
    let keep = prev_state[x - 1] == strong
        || prev_state[x] == strong
        || prev_state[x + 1] == strong
        || current_state[x - 1] == strong
        || current_state[x + 1] == strong
        || next_state[x - 1] == strong
        || next_state[x] == strong
        || next_state[x + 1] == strong;
    0u8.wrapping_sub(keep as u8)
}

fn grayscale_arithmetic_packed_luma_pair_row_layout<
    const LHS_BPP: usize,
    const LHS_R: usize,
    const LHS_G: usize,
    const LHS_B: usize,
    const RHS_BPP: usize,
    const RHS_R: usize,
    const RHS_G: usize,
    const RHS_B: usize,
>(
    mode: GrayscaleArithmeticMode,
    threshold: Option<u8>,
    width: usize,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(lhs.len() / LHS_BPP)
        .min(rhs.len() / RHS_BPP);
    let mut x = 0usize;
    while x + 4 <= len {
        grayscale_arithmetic_packed_luma_pair_pixel::<
            LHS_BPP,
            LHS_R,
            LHS_G,
            LHS_B,
            RHS_BPP,
            RHS_R,
            RHS_G,
            RHS_B,
        >(mode, threshold, lhs, rhs, dst, x);
        grayscale_arithmetic_packed_luma_pair_pixel::<
            LHS_BPP,
            LHS_R,
            LHS_G,
            LHS_B,
            RHS_BPP,
            RHS_R,
            RHS_G,
            RHS_B,
        >(mode, threshold, lhs, rhs, dst, x + 1);
        grayscale_arithmetic_packed_luma_pair_pixel::<
            LHS_BPP,
            LHS_R,
            LHS_G,
            LHS_B,
            RHS_BPP,
            RHS_R,
            RHS_G,
            RHS_B,
        >(mode, threshold, lhs, rhs, dst, x + 2);
        grayscale_arithmetic_packed_luma_pair_pixel::<
            LHS_BPP,
            LHS_R,
            LHS_G,
            LHS_B,
            RHS_BPP,
            RHS_R,
            RHS_G,
            RHS_B,
        >(mode, threshold, lhs, rhs, dst, x + 3);
        x += 4;
    }
    while x < len {
        grayscale_arithmetic_packed_luma_pair_pixel::<
            LHS_BPP,
            LHS_R,
            LHS_G,
            LHS_B,
            RHS_BPP,
            RHS_R,
            RHS_G,
            RHS_B,
        >(mode, threshold, lhs, rhs, dst, x);
        x += 1;
    }
}

#[inline(always)]
fn grayscale_arithmetic_packed_luma_pair_pixel<
    const LHS_BPP: usize,
    const LHS_R: usize,
    const LHS_G: usize,
    const LHS_B: usize,
    const RHS_BPP: usize,
    const RHS_R: usize,
    const RHS_G: usize,
    const RHS_B: usize,
>(
    mode: GrayscaleArithmeticMode,
    threshold: Option<u8>,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
    x: usize,
) {
    let lhs_offset = x * LHS_BPP;
    let rhs_offset = x * RHS_BPP;
    let lhs = packed_luma_rgb(
        lhs[lhs_offset + LHS_R],
        lhs[lhs_offset + LHS_G],
        lhs[lhs_offset + LHS_B],
    );
    let rhs = packed_luma_rgb(
        rhs[rhs_offset + RHS_R],
        rhs[rhs_offset + RHS_G],
        rhs[rhs_offset + RHS_B],
    );
    let value = grayscale_arithmetic_value(mode, lhs, rhs);
    dst[x] = match threshold {
        Some(threshold) => 0u8.wrapping_sub((value >= threshold) as u8),
        None => value,
    };
}

const LUMA_REC601_R: u16 = 77;
const LUMA_REC601_G: u16 = 150;
const LUMA_REC601_B: u16 = 29;
const LUMA_SHIFT: u16 = 8;
const LUMA_ROUND_NEAREST: u16 = 1 << (LUMA_SHIFT - 1);

const LUMA_R: [u16; 256] = weighted_luma_table(LUMA_REC601_R);
const LUMA_G: [u16; 256] = weighted_luma_table(LUMA_REC601_G);
const LUMA_B: [u16; 256] = weighted_luma_table(LUMA_REC601_B);

const fn weighted_luma_table(weight: u16) -> [u16; 256] {
    let mut table = [0u16; 256];
    let mut index = 0usize;
    while index < 256 {
        table[index] = weight * index as u16;
        index += 1;
    }
    table
}

pub fn yuv_to_rgb8(y: u8, u: u8, v: u8) -> Rgb8 {
    let c = (y as i32).saturating_sub(16).max(0);
    let d = u as i32 - 128;
    let e = v as i32 - 128;
    Rgb8 {
        r: clamp_yuv_channel((298 * c + 409 * e + 128) >> 8),
        g: clamp_yuv_channel((298 * c - 100 * d - 208 * e + 128) >> 8),
        b: clamp_yuv_channel((298 * c + 516 * d + 128) >> 8),
    }
}

fn clamp_yuv_channel(value: i32) -> u8 {
    value.clamp(0, 255) as u8
}
