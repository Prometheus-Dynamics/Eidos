#[inline]
fn masked_saturating_add_else_sub_u8_row_scalar(
    mask: &[u8],
    row: &mut [u8],
    add_value: u8,
    sub_value: u8,
) {
    const BYTE_LANES: u64 = 0x00ff_00ff_00ff_00ff;

    let len = mask.len().min(row.len());
    let add_lanes = swar_splat_u8_in_u16_lanes(add_value);
    let sub_lanes = swar_splat_u8_in_u16_lanes(sub_value);
    let mut x = 0usize;
    while x + 8 <= len {
        let active = nonzero_byte_mask_u64(read_u64(mask, x));
        let values = read_u64(row, x);
        let low = values & BYTE_LANES;
        let high = (values >> 8) & BYTE_LANES;

        let added_low = swar_saturating_add_u8x4(low, add_lanes);
        let added_high = swar_saturating_add_u8x4(high, add_lanes);
        let subbed_low = swar_saturating_sub_u8x4(low, sub_lanes);
        let subbed_high = swar_saturating_sub_u8x4(high, sub_lanes);
        let active_low = active & BYTE_LANES;
        let active_high = (active >> 8) & BYTE_LANES;
        let result_low = (added_low & active_low) | (subbed_low & !active_low);
        let result_high = (added_high & active_high) | (subbed_high & !active_high);
        let result = result_low | (result_high << 8);
        row[x..x + 8].copy_from_slice(&result.to_ne_bytes());
        x += 8;
    }

    for (mask, value) in mask[x..len].iter().copied().zip(&mut row[x..len]) {
        let active = 0u8.wrapping_sub((mask != 0) as u8);
        let added = value.saturating_add(add_value);
        let subbed = value.saturating_sub(sub_value);
        *value = (added & active) | (subbed & !active);
    }
}

#[inline(always)]
fn swar_splat_u8_in_u16_lanes(value: u8) -> u64 {
    u64::from(value).wrapping_mul(0x0001_0001_0001_0001)
}

#[inline(always)]
fn swar_saturating_add_u8x4(values: u64, add_lanes: u64) -> u64 {
    const BYTE_LANES: u64 = 0x00ff_00ff_00ff_00ff;
    const CARRY_BITS: u64 = 0x0100_0100_0100_0100;

    let sum = values.wrapping_add(add_lanes);
    let overflow = sum & CARRY_BITS;
    let saturated = overflow.wrapping_sub(overflow >> 8);
    (sum & BYTE_LANES) | saturated
}

#[inline(always)]
fn swar_saturating_sub_u8x4(values: u64, sub_lanes: u64) -> u64 {
    const BYTE_LANES: u64 = 0x00ff_00ff_00ff_00ff;
    const BORROW_GUARDS: u64 = 0x0100_0100_0100_0100;

    // Each widened lane is at least 0x100 before subtraction, so no borrow can
    // cross a u16 lane. Bit 8 remains set exactly when the byte did not underflow.
    let difference = values.wrapping_add(BORROW_GUARDS).wrapping_sub(sub_lanes);
    let in_range = difference & BORROW_GUARDS;
    let keep = in_range.wrapping_sub(in_range >> 8);
    difference & BYTE_LANES & keep
}

#[inline]
fn invert_mask_row_scalar(row: &mut [u8]) {
    let mut chunks = row.chunks_exact_mut(16);
    for chunk in &mut chunks {
        let value = u128::from_ne_bytes(
            chunk
                .try_into()
                .expect("mask inversion word load has an exact chunk"),
        );
        chunk.copy_from_slice(&(!value).to_ne_bytes());
    }
    for byte in chunks.into_remainder() {
        *byte = !*byte;
    }
}

#[inline]
fn combine_binary_mask_row_scalar(
    mode: BinaryMaskCombineMode,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    let len = lhs.len().min(rhs.len()).min(dst.len());
    let x = match mode {
        BinaryMaskCombineMode::And => combine_binary_mask_and_lanes(lhs, rhs, dst, len),
        BinaryMaskCombineMode::Or => combine_binary_mask_lanes(lhs, rhs, dst, len, |a, b| a | b),
        BinaryMaskCombineMode::Xor => combine_binary_mask_lanes(lhs, rhs, dst, len, |a, b| a ^ b),
        BinaryMaskCombineMode::Subtract => {
            combine_binary_mask_lanes(lhs, rhs, dst, len, |a, b| a & !b)
        }
        BinaryMaskCombineMode::Replace => {
            let mut x = 0usize;
            while x + 8 <= len {
                let value = nonzero_byte_mask_u64(read_u64(lhs, x));
                dst[x..x + 8].copy_from_slice(&value.to_ne_bytes());
                x += 8;
            }
            x
        }
    };
    for ((lhs, rhs), dst) in lhs[x..len].iter().zip(&rhs[x..len]).zip(&mut dst[x..len]) {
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

#[inline(always)]
fn combine_binary_mask_and_lanes(lhs: &[u8], rhs: &[u8], dst: &mut [u8], len: usize) -> usize {
    let (lhs_blocks, lhs_tail) = lhs[..len].as_chunks::<64>();
    let (rhs_blocks, rhs_tail) = rhs[..len].as_chunks::<64>();
    let (dst_blocks, dst_tail) = dst[..len].as_chunks_mut::<64>();
    for ((lhs, rhs), dst) in lhs_blocks.iter().zip(rhs_blocks).zip(dst_blocks) {
        for x in 0..64 {
            // The minimum is nonzero exactly when both unsigned bytes are
            // nonzero. Keeping that predicate intact lets baseline x86 lower
            // this to one packed minimum before 0/255 normalization.
            dst[x] = 0u8.wrapping_sub((lhs[x].min(rhs[x]) != 0) as u8);
        }
    }
    for ((lhs, rhs), dst) in lhs_tail.iter().zip(rhs_tail).zip(dst_tail) {
        *dst = 0u8.wrapping_sub((lhs.min(rhs) != &0) as u8);
    }
    len
}

#[inline(always)]
fn combine_binary_mask_lanes<Combine>(
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
    len: usize,
    combine: Combine,
) -> usize
where
    Combine: Fn(u64, u64) -> u64,
{
    let (lhs_blocks, lhs_tail) = lhs[..len].as_chunks::<64>();
    let (rhs_blocks, rhs_tail) = rhs[..len].as_chunks::<64>();
    let (dst_blocks, dst_tail) = dst[..len].as_chunks_mut::<64>();
    for ((lhs, rhs), dst) in lhs_blocks.iter().zip(rhs_blocks).zip(dst_blocks) {
        for x in 0..64 {
            let lhs = u64::from(0u8.wrapping_sub((lhs[x] != 0) as u8));
            let rhs = u64::from(0u8.wrapping_sub((rhs[x] != 0) as u8));
            dst[x] = combine(lhs, rhs) as u8;
        }
    }
    for ((lhs, rhs), dst) in lhs_tail.iter().zip(rhs_tail).zip(dst_tail) {
        let lhs = u64::from(0u8.wrapping_sub((*lhs != 0) as u8));
        let rhs = u64::from(0u8.wrapping_sub((*rhs != 0) as u8));
        *dst = combine(lhs, rhs) as u8;
    }
    len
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
    if stride == 2 {
        threshold_luma_strided2_row_scalar(level, width, src, dst);
        return;
    }
    for x in 0..width {
        dst[x] = 0u8.wrapping_sub((src[x * stride] >= level) as u8);
    }
}

/// Thresholds the luma bytes in an interleaved two-byte layout such as YUYV.
///
/// Keeping the stride fixed in this leaf lets the optimizer lower the iterator
/// to packed loads, even-byte extraction, and mask stores. The generic runtime
/// stride loop remains available for every other layout.
#[inline(never)]
fn threshold_luma_strided2_row_scalar(level: u8, width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(dst.len()).min(src.len() / 2);
    let src = &src[..len * 2];
    let dst = &mut dst[..len];
    for (src, dst) in src.iter().step_by(2).zip(dst.iter_mut()) {
        *dst = 0u8.wrapping_sub((*src >= level) as u8);
    }
}

#[inline]
fn luma_strided_row_scalar(stride: usize, width: usize, src: &[u8], dst: &mut [u8]) {
    if stride == 2 {
        luma_strided2_row_scalar(width, src, dst);
        return;
    }
    for x in 0..width {
        dst[x] = src[x * stride];
    }
}

/// Fixed-stride YUYV luma extraction for the scalar feature profile.
///
/// Keeping the step static lets LLVM lower the iterator to wide loads and
/// even-byte packing instead of carrying a runtime multiply through the row.
#[inline(never)]
fn luma_strided2_row_scalar(width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(dst.len()).min(src.len() / 2);
    let src = &src[..len * 2];
    let dst = &mut dst[..len];
    for (src, dst) in src.iter().step_by(2).zip(dst.iter_mut()) {
        *dst = *src;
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
    let src = &src[..len * BPP];
    let dst = &mut dst[..len];
    if BPP == 4 {
        threshold_packed_luma_bpp4_scalar::<R, G, B>(threshold_sum, src, dst);
    } else {
        threshold_packed_luma_chunks_scalar::<BPP, R, G, B>(threshold_sum, src, dst);
    }
}

#[inline(never)]
fn threshold_packed_luma_chunks_scalar<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    threshold_sum: u16,
    src: &[u8],
    dst: &mut [u8],
) {
    for (pixel, dst) in src.chunks_exact(BPP).zip(dst.iter_mut()) {
        let sum = packed_luma_sum(pixel[R], pixel[G], pixel[B]);
        *dst = 0u8.wrapping_sub((sum >= threshold_sum) as u8);
    }
}

#[inline(never)]
fn threshold_packed_luma_bpp4_scalar<const R: usize, const G: usize, const B: usize>(
    threshold_sum: u16,
    src: &[u8],
    dst: &mut [u8],
) {
    for (pixel, dst) in src.chunks_exact(4).zip(dst.iter_mut()) {
        let pixel = u32::from_le_bytes(
            pixel
                .try_into()
                .expect("packed four-channel threshold pixel has four bytes"),
        );
        let r = ((pixel >> (R * 8)) & 0xff) as u8;
        let g = ((pixel >> (G * 8)) & 0xff) as u8;
        let b = ((pixel >> (B * 8)) & 0xff) as u8;
        let sum = packed_luma_sum(r, g, b);
        *dst = 0u8.wrapping_sub((sum >= threshold_sum) as u8);
    }
}

#[inline]
fn binary_morphology_3x3_inner_row_scalar(
    mode: BinaryMorphology3x3Mode,
    prev: &[u8],
    curr: &[u8],
    next: &[u8],
    start: usize,
    dst: &mut [u8],
) {
    let len = prev.len().min(curr.len()).min(next.len()).min(dst.len());
    let mut x = start.max(1);
    match mode {
        BinaryMorphology3x3Mode::Dilate => {
            while x + 8 < len {
                let value = read_u64(prev, x - 1)
                    | read_u64(prev, x)
                    | read_u64(prev, x + 1)
                    | read_u64(curr, x - 1)
                    | read_u64(curr, x)
                    | read_u64(curr, x + 1)
                    | read_u64(next, x - 1)
                    | read_u64(next, x)
                    | read_u64(next, x + 1);
                dst[x..x + 8].copy_from_slice(&nonzero_byte_mask_u64(value).to_ne_bytes());
                x += 8;
            }
            for x in x..len.saturating_sub(1) {
                let top = prev[x - 1] | prev[x] | prev[x + 1];
                let middle = curr[x - 1] | curr[x] | curr[x + 1];
                let bottom = next[x - 1] | next[x] | next[x + 1];
                dst[x] = 0u8.wrapping_sub(((top | middle | bottom) != 0) as u8);
            }
        }
        BinaryMorphology3x3Mode::Erode => {
            while x + 8 < len {
                let value = nonzero_byte_mask_u64(read_u64(prev, x - 1))
                    & nonzero_byte_mask_u64(read_u64(prev, x))
                    & nonzero_byte_mask_u64(read_u64(prev, x + 1))
                    & nonzero_byte_mask_u64(read_u64(curr, x - 1))
                    & nonzero_byte_mask_u64(read_u64(curr, x))
                    & nonzero_byte_mask_u64(read_u64(curr, x + 1))
                    & nonzero_byte_mask_u64(read_u64(next, x - 1))
                    & nonzero_byte_mask_u64(read_u64(next, x))
                    & nonzero_byte_mask_u64(read_u64(next, x + 1));
                dst[x..x + 8].copy_from_slice(&value.to_ne_bytes());
                x += 8;
            }
            for x in x..len.saturating_sub(1) {
                let eroded = prev[x - 1] != 0
                    && prev[x] != 0
                    && prev[x + 1] != 0
                    && curr[x - 1] != 0
                    && curr[x] != 0
                    && curr[x + 1] != 0
                    && next[x - 1] != 0
                    && next[x] != 0
                    && next[x + 1] != 0;
                dst[x] = 0u8.wrapping_sub(eroded as u8);
            }
        }
        BinaryMorphology3x3Mode::Gradient => {
            while x + 8 < len {
                let p0 = nonzero_byte_mask_u64(read_u64(prev, x - 1));
                let p1 = nonzero_byte_mask_u64(read_u64(prev, x));
                let p2 = nonzero_byte_mask_u64(read_u64(prev, x + 1));
                let c0 = nonzero_byte_mask_u64(read_u64(curr, x - 1));
                let c1 = nonzero_byte_mask_u64(read_u64(curr, x));
                let c2 = nonzero_byte_mask_u64(read_u64(curr, x + 1));
                let n0 = nonzero_byte_mask_u64(read_u64(next, x - 1));
                let n1 = nonzero_byte_mask_u64(read_u64(next, x));
                let n2 = nonzero_byte_mask_u64(read_u64(next, x + 1));
                let dilated = p0 | p1 | p2 | c0 | c1 | c2 | n0 | n1 | n2;
                let eroded = p0 & p1 & p2 & c0 & c1 & c2 & n0 & n1 & n2;
                dst[x..x + 8].copy_from_slice(&(dilated & !eroded).to_ne_bytes());
                x += 8;
            }
            for x in x..len.saturating_sub(1) {
                let values = [
                    prev[x - 1],
                    prev[x],
                    prev[x + 1],
                    curr[x - 1],
                    curr[x],
                    curr[x + 1],
                    next[x - 1],
                    next[x],
                    next[x + 1],
                ];
                let dilated = values.iter().any(|value| *value != 0);
                let eroded = values.iter().all(|value| *value != 0);
                dst[x] = 0u8.wrapping_sub((dilated && !eroded) as u8);
            }
        }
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

#[inline(never)]
fn packed_luma_row_layout<const BPP: usize, const R: usize, const G: usize, const B: usize>(
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(src.len() / BPP);
    let src = &src[..len * BPP];
    let dst = &mut dst[..len];
    if BPP == 4 {
        packed_luma_bpp4_row_scalar::<R, G, B>(src, dst);
        return;
    }
    for (pixel, value) in src.chunks_exact(BPP).zip(dst) {
        *value = (packed_luma_sum_layout::<BPP, R, G, B>(pixel) >> LUMA_SHIFT) as u8;
    }
}

#[inline(never)]
fn packed_luma_bpp4_row_scalar<const R: usize, const G: usize, const B: usize>(
    src: &[u8],
    dst: &mut [u8],
) {
    for (pixel, value) in src.chunks_exact(4).zip(dst) {
        let pixel = u32::from_le_bytes(
            pixel
                .try_into()
                .expect("packed four-channel luma pixel has four bytes"),
        );
        let r = ((pixel >> (R * 8)) & 0xff) as u8;
        let g = ((pixel >> (G * 8)) & 0xff) as u8;
        let b = ((pixel >> (B * 8)) & 0xff) as u8;
        *value = (packed_luma_sum(r, g, b) >> LUMA_SHIFT) as u8;
    }
}

#[inline(always)]
fn packed_luma_sum_layout<const BPP: usize, const R: usize, const G: usize, const B: usize>(
    pixel: &[u8],
) -> u16 {
    debug_assert!(BPP > R.max(G).max(B));
    debug_assert!(pixel.len() >= BPP);
    if R == 0 && G == 1 && B == 2 {
        LUMA_REC601_R * u16::from(pixel[0])
            + LUMA_REC601_G * u16::from(pixel[1])
            + LUMA_REC601_B * u16::from(pixel[2])
    } else if R == 2 && G == 1 && B == 0 {
        LUMA_REC601_B * u16::from(pixel[0])
            + LUMA_REC601_G * u16::from(pixel[1])
            + LUMA_REC601_R * u16::from(pixel[2])
    } else {
        packed_luma_sum(pixel[R], pixel[G], pixel[B])
    }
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
    if threshold == u8::MAX {
        dst[..len].fill(0);
        return;
    }
    let threshold = threshold + 1;
    if PREV_BPP == CURRENT_BPP && PREV_R == CURRENT_R && PREV_G == CURRENT_G && PREV_B == CURRENT_B
    {
        match mode {
            LumaDifferenceMode::Absolute => {
                if PREV_BPP == 4 {
                    packed_luma_difference_bpp4_same_layout_leaf::<
                        GrayscaleAbsDiff,
                        PREV_R,
                        PREV_G,
                        PREV_B,
                    >(threshold, len, prev, current, dst);
                } else {
                    packed_luma_difference_same_layout_leaf::<
                        GrayscaleAbsDiff,
                        PREV_BPP,
                        PREV_R,
                        PREV_G,
                        PREV_B,
                    >(threshold, len, prev, current, dst);
                }
            }
            LumaDifferenceMode::CurrentBrighter => {
                if PREV_BPP == 4 {
                    packed_luma_difference_bpp4_same_layout_leaf::<
                        GrayscaleSaturatingSubtract,
                        PREV_R,
                        PREV_G,
                        PREV_B,
                    >(threshold, len, current, prev, dst);
                } else {
                    packed_luma_difference_same_layout_leaf::<
                        GrayscaleSaturatingSubtract,
                        PREV_BPP,
                        PREV_R,
                        PREV_G,
                        PREV_B,
                    >(threshold, len, current, prev, dst);
                }
            }
            LumaDifferenceMode::CurrentDarker => {
                if PREV_BPP == 4 {
                    packed_luma_difference_bpp4_same_layout_leaf::<
                        GrayscaleSaturatingSubtract,
                        PREV_R,
                        PREV_G,
                        PREV_B,
                    >(threshold, len, prev, current, dst);
                } else {
                    packed_luma_difference_same_layout_leaf::<
                        GrayscaleSaturatingSubtract,
                        PREV_BPP,
                        PREV_R,
                        PREV_G,
                        PREV_B,
                    >(threshold, len, prev, current, dst);
                }
            }
        }
        return;
    }
    match mode {
        LumaDifferenceMode::Absolute => {
            grayscale_arithmetic_packed_luma_pair_leaf::<
                GrayscaleAbsDiff,
                true,
                PREV_BPP,
                PREV_R,
                PREV_G,
                PREV_B,
                CURRENT_BPP,
                CURRENT_R,
                CURRENT_G,
                CURRENT_B,
            >(threshold, len, prev, current, dst);
        }
        LumaDifferenceMode::CurrentBrighter => {
            grayscale_arithmetic_packed_luma_pair_leaf::<
                GrayscaleSaturatingSubtract,
                true,
                CURRENT_BPP,
                CURRENT_R,
                CURRENT_G,
                CURRENT_B,
                PREV_BPP,
                PREV_R,
                PREV_G,
                PREV_B,
            >(threshold, len, current, prev, dst);
        }
        LumaDifferenceMode::CurrentDarker => {
            grayscale_arithmetic_packed_luma_pair_leaf::<
                GrayscaleSaturatingSubtract,
                true,
                PREV_BPP,
                PREV_R,
                PREV_G,
                PREV_B,
                CURRENT_BPP,
                CURRENT_R,
                CURRENT_G,
                CURRENT_B,
            >(threshold, len, prev, current, dst);
        }
    }
}

#[inline(never)]
fn packed_luma_difference_same_layout_leaf<
    Op: GrayscaleArithmeticScalarOp,
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    threshold: u8,
    len: usize,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    const BLOCK_PIXELS: usize = 16;
    debug_assert!(BPP > R.max(G).max(B));
    debug_assert!(lhs.len() / BPP >= len);
    debug_assert!(rhs.len() / BPP >= len);
    debug_assert!(dst.len() >= len);

    let lhs = &lhs[..len * BPP];
    let rhs = &rhs[..len * BPP];
    let dst = &mut dst[..len];
    let mut x = 0usize;
    while x + BLOCK_PIXELS <= len {
        let byte_start = x * BPP;
        let byte_end = byte_start + BLOCK_PIXELS * BPP;
        let lhs_block = &lhs[byte_start..byte_end];
        let rhs_block = &rhs[byte_start..byte_end];
        let mut needs_luma = false;
        for (&lhs, &rhs) in lhs_block.iter().zip(rhs_block) {
            needs_luma |= lhs.abs_diff(rhs) >= threshold;
        }

        let dst_block = &mut dst[x..x + BLOCK_PIXELS];
        if needs_luma {
            for ((lhs, rhs), dst) in lhs_block
                .chunks_exact(BPP)
                .zip(rhs_block.chunks_exact(BPP))
                .zip(dst_block)
            {
                *dst = grayscale_arithmetic_scalar_output::<Op, true>(
                    threshold,
                    packed_luma_rgb(lhs[R], lhs[G], lhs[B]),
                    packed_luma_rgb(rhs[R], rhs[G], rhs[B]),
                );
            }
        } else {
            // Rec. 601's nonnegative integer weights sum to 256. Therefore,
            // when every channel delta is below `threshold`, the difference
            // between the two floor-rounded weighted averages is also below
            // `threshold`. This proves the all-zero mask without converting
            // any pixel in the block. The absolute preflight is conservative
            // for both directional modes.
            dst_block.fill(0);
        }
        x += BLOCK_PIXELS;
    }

    grayscale_arithmetic_packed_luma_pair_leaf::<Op, true, BPP, R, G, B, BPP, R, G, B>(
        threshold,
        len - x,
        &lhs[x * BPP..],
        &rhs[x * BPP..],
        &mut dst[x..],
    );
}

#[inline(never)]
fn packed_luma_difference_bpp4_same_layout_leaf<
    Op: GrayscaleArithmeticScalarOp,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    threshold: u8,
    len: usize,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    debug_assert!(4 > R.max(G).max(B));
    debug_assert!(lhs.len() / 4 >= len);
    debug_assert!(rhs.len() / 4 >= len);
    debug_assert!(dst.len() >= len);
    let lhs = &lhs[..len * 4];
    let rhs = &rhs[..len * 4];
    let dst = &mut dst[..len];

    for ((lhs, rhs), dst) in lhs
        .chunks_exact(4)
        .zip(rhs.chunks_exact(4))
        .zip(dst.iter_mut())
    {
        let lhs = u32::from_le_bytes(
            lhs.try_into()
                .expect("packed four-channel difference pixel has four bytes"),
        );
        let rhs = u32::from_le_bytes(
            rhs.try_into()
                .expect("packed four-channel difference pixel has four bytes"),
        );
        let lhs_luma = packed_luma_rgb(
            ((lhs >> (R * 8)) & 0xff) as u8,
            ((lhs >> (G * 8)) & 0xff) as u8,
            ((lhs >> (B * 8)) & 0xff) as u8,
        );
        let rhs_luma = packed_luma_rgb(
            ((rhs >> (R * 8)) & 0xff) as u8,
            ((rhs >> (G * 8)) & 0xff) as u8,
            ((rhs >> (B * 8)) & 0xff) as u8,
        );
        *dst = grayscale_arithmetic_scalar_output::<Op, true>(threshold, lhs_luma, rhs_luma);
    }
}

#[cfg(test)]
mod packed_luma_difference_same_layout_tests {
    use super::*;

    const WIDTH: usize = 37;
    const BLOCK_PIXELS: usize = 16;
    const SOURCE_GUARD: u8 = 0xD3;
    const DESTINATION_GUARD: u8 = 0xA5;
    const SOURCE_GUARD_LEN: usize = 13;
    const DESTINATION_GUARD_LEN: usize = 9;

    #[test]
    fn same_layout_bpp3_preflight_handles_clean_dirty_blocks_and_tail() {
        exercise_same_layout::<3, 0, 1, 2>(true);
        exercise_same_layout::<3, 2, 1, 0>(true);
    }

    #[test]
    fn same_layout_bpp4_leaf_ignores_alpha_and_handles_tail() {
        exercise_same_layout::<4, 0, 1, 2>(false);
        exercise_same_layout::<4, 2, 1, 0>(false);
    }

    fn exercise_same_layout<const BPP: usize, const R: usize, const G: usize, const B: usize>(
        assert_bpp3_preflight: bool,
    ) {
        assert_eq!(
            LUMA_REC601_R + LUMA_REC601_G + LUMA_REC601_B,
            1 << LUMA_SHIFT,
            "the clean-block proof requires convex luma weights"
        );

        for threshold in u8::MIN..=u8::MAX {
            let (prev_rgb, current_rgb) = adversarial_rgb_fixture(threshold);
            let mut prev = vec![SOURCE_GUARD; WIDTH * BPP + SOURCE_GUARD_LEN];
            let mut current = vec![SOURCE_GUARD; WIDTH * BPP + SOURCE_GUARD_LEN];
            for x in 0..WIDTH {
                let prev_alpha = (x as u8).wrapping_mul(29);
                write_packed_pixel::<BPP, R, G, B>(&mut prev, x, prev_rgb[x], prev_alpha);
                write_packed_pixel::<BPP, R, G, B>(&mut current, x, current_rgb[x], !prev_alpha);
            }
            let prev_before = prev.clone();
            let current_before = current.clone();

            assert_eq!(
                independent_rec601_luma(prev_rgb[18]),
                independent_rec601_luma(current_rgb[18]),
                "dirty false-positive fixture must have equal luma"
            );
            assert_eq!(
                prev_rgb[18][0].abs_diff(current_rgb[18][0]),
                u8::MAX,
                "dirty false-positive fixture must trip the byte preflight"
            );
            if assert_bpp3_preflight && threshold != u8::MAX {
                let internal_threshold = threshold + 1;
                assert!(
                    prev[..BLOCK_PIXELS * BPP]
                        .iter()
                        .zip(&current[..BLOCK_PIXELS * BPP])
                        .all(|(&prev, &current)| { prev.abs_diff(current) < internal_threshold }),
                    "first BPP3 block must take the all-clean preflight route at threshold {threshold}"
                );
                assert!(
                    prev[BLOCK_PIXELS * BPP..2 * BLOCK_PIXELS * BPP]
                        .iter()
                        .zip(&current[BLOCK_PIXELS * BPP..2 * BLOCK_PIXELS * BPP],)
                        .any(|(&prev, &current)| { prev.abs_diff(current) >= internal_threshold }),
                    "second BPP3 block must take the dirty preflight route at threshold {threshold}"
                );
            }
            if BPP == 4 {
                let alpha = alpha_channel::<R, G, B>();
                let pixel = 21;
                assert_eq!(prev_rgb[pixel], current_rgb[pixel]);
                assert_ne!(
                    prev[pixel * BPP + alpha],
                    current[pixel * BPP + alpha],
                    "BPP4 fixture must contain alpha-only differences"
                );
            }

            for mode in [
                LumaDifferenceMode::Absolute,
                LumaDifferenceMode::CurrentBrighter,
                LumaDifferenceMode::CurrentDarker,
            ] {
                let mut dst = vec![DESTINATION_GUARD; WIDTH + DESTINATION_GUARD_LEN];
                packed_luma_difference_mask_row_layout::<BPP, R, G, B, BPP, R, G, B>(
                    WIDTH, mode, threshold, &prev, &current, &mut dst,
                );
                let expected: Vec<u8> = prev_rgb
                    .iter()
                    .copied()
                    .zip(current_rgb.iter().copied())
                    .map(|(prev, current)| {
                        independent_difference_mask(prev, current, mode, threshold)
                    })
                    .collect();
                assert_eq!(
                    &dst[..WIDTH],
                    expected,
                    "BPP {BPP}, offsets ({R}, {G}, {B}), mode {mode:?}, threshold {threshold}"
                );
                assert!(
                    dst[WIDTH..].iter().all(|&value| value == DESTINATION_GUARD),
                    "destination guard changed for BPP {BPP}, offsets ({R}, {G}, {B}), mode {mode:?}, threshold {threshold}"
                );
                assert_eq!(prev, prev_before, "previous packed source changed");
                assert_eq!(current, current_before, "current packed source changed");
                assert!(
                    prev[WIDTH * BPP..]
                        .iter()
                        .all(|&value| value == SOURCE_GUARD)
                );
                assert!(
                    current[WIDTH * BPP..]
                        .iter()
                        .all(|&value| value == SOURCE_GUARD)
                );
            }
        }
    }

    fn adversarial_rgb_fixture(threshold: u8) -> ([[u8; 3]; WIDTH], [[u8; 3]; WIDTH]) {
        let mut prev = [[37u8; 3]; WIDTH];
        let mut current = prev;

        for x in 0..BLOCK_PIXELS / 2 {
            prev[x] = [0; 3];
            current[x] = [threshold; 3];
        }
        for x in BLOCK_PIXELS / 2..BLOCK_PIXELS {
            prev[x] = [threshold; 3];
            current[x] = [0; 3];
        }
        if threshold != 0 {
            // A non-gray fractional-floor case in the proven-clean block:
            // one red level changes, but both independently computed lumas
            // remain zero.
            prev[0] = [0; 3];
            current[0] = [1, 0, 0];
        }

        let above = threshold.saturating_add(1);
        set_adversarial_pixels(&mut prev, &mut current, BLOCK_PIXELS, threshold, above);
        set_adversarial_pixels(&mut prev, &mut current, 2 * BLOCK_PIXELS, threshold, above);
        (prev, current)
    }

    fn set_adversarial_pixels(
        prev: &mut [[u8; 3]; WIDTH],
        current: &mut [[u8; 3]; WIDTH],
        start: usize,
        threshold: u8,
        above: u8,
    ) {
        prev[start] = [0; 3];
        current[start] = [u8::MAX; 3];
        prev[start + 1] = [u8::MAX; 3];
        current[start + 1] = [0; 3];
        prev[start + 2] = [u8::MAX, 0, 0];
        current[start + 2] = [0, 130, 5];
        prev[start + 3] = [0; 3];
        current[start + 3] = [threshold; 3];
        prev[start + 4] = [0; 3];
        current[start + 4] = [above; 3];
    }

    fn write_packed_pixel<const BPP: usize, const R: usize, const G: usize, const B: usize>(
        data: &mut [u8],
        x: usize,
        rgb: [u8; 3],
        alpha: u8,
    ) {
        let base = x * BPP;
        data[base + R] = rgb[0];
        data[base + G] = rgb[1];
        data[base + B] = rgb[2];
        if BPP == 4 {
            data[base + alpha_channel::<R, G, B>()] = alpha;
        }
    }

    fn alpha_channel<const R: usize, const G: usize, const B: usize>() -> usize {
        (0..4)
            .find(|&channel| channel != R && channel != G && channel != B)
            .expect("four-channel packed layout has one alpha byte")
    }

    fn independent_difference_mask(
        prev: [u8; 3],
        current: [u8; 3],
        mode: LumaDifferenceMode,
        threshold: u8,
    ) -> u8 {
        let prev = independent_rec601_luma(prev);
        let current = independent_rec601_luma(current);
        let delta = match mode {
            LumaDifferenceMode::Absolute => current.abs_diff(prev),
            LumaDifferenceMode::CurrentBrighter => current.saturating_sub(prev),
            LumaDifferenceMode::CurrentDarker => prev.saturating_sub(current),
        };
        0u8.wrapping_sub((delta > threshold) as u8)
    }

    fn independent_rec601_luma(rgb: [u8; 3]) -> u8 {
        ((77u16 * u16::from(rgb[0]) + 150u16 * u16::from(rgb[1]) + 29u16 * u16::from(rgb[2])) >> 8)
            as u8
    }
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

fn grayscale_arithmetic_packed_luma_same_layout_row<
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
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
        .min(lhs.len() / BPP)
        .min(rhs.len() / BPP);
    match threshold {
        Some(threshold) => {
            dispatch_non_abs_grayscale_arithmetic_scalar_op!(mode, |Op| {
                grayscale_arithmetic_packed_luma_same_layout_leaf::<Op, true, BPP, R, G, B>(
                    threshold, len, lhs, rhs, dst,
                )
            });
        }
        None => {
            dispatch_non_abs_grayscale_arithmetic_scalar_op!(mode, |Op| {
                grayscale_arithmetic_packed_luma_same_layout_leaf::<Op, false, BPP, R, G, B>(
                    0, len, lhs, rhs, dst,
                )
            });
        }
    }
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
    match threshold {
        Some(threshold) => {
            dispatch_non_abs_grayscale_arithmetic_scalar_op!(mode, |Op| {
                grayscale_arithmetic_packed_luma_pair_leaf::<
                    Op,
                    true,
                    LHS_BPP,
                    LHS_R,
                    LHS_G,
                    LHS_B,
                    RHS_BPP,
                    RHS_R,
                    RHS_G,
                    RHS_B,
                >(threshold, len, lhs, rhs, dst)
            });
        }
        None => {
            dispatch_non_abs_grayscale_arithmetic_scalar_op!(mode, |Op| {
                grayscale_arithmetic_packed_luma_pair_leaf::<
                    Op,
                    false,
                    LHS_BPP,
                    LHS_R,
                    LHS_G,
                    LHS_B,
                    RHS_BPP,
                    RHS_R,
                    RHS_G,
                    RHS_B,
                >(0, len, lhs, rhs, dst)
            });
        }
    }
}

#[inline(never)]
fn grayscale_arithmetic_packed_luma_same_layout_leaf<
    Op: GrayscaleArithmeticScalarOp,
    const THRESHOLD: bool,
    const BPP: usize,
    const R: usize,
    const G: usize,
    const B: usize,
>(
    threshold: u8,
    len: usize,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    debug_assert!(BPP > R.max(G).max(B));
    debug_assert!(lhs.len() / BPP >= len);
    debug_assert!(rhs.len() / BPP >= len);
    debug_assert!(dst.len() >= len);
    for ((lhs, rhs), dst) in lhs
        .chunks_exact(BPP)
        .zip(rhs.chunks_exact(BPP))
        .zip(dst.iter_mut())
        .take(len)
    {
        *dst = grayscale_arithmetic_scalar_output::<Op, THRESHOLD>(
            threshold,
            packed_luma_rgb(lhs[R], lhs[G], lhs[B]),
            packed_luma_rgb(rhs[R], rhs[G], rhs[B]),
        );
    }
}

#[inline(never)]
fn grayscale_arithmetic_packed_luma_pair_leaf<
    Op: GrayscaleArithmeticScalarOp,
    const THRESHOLD: bool,
    const LHS_BPP: usize,
    const LHS_R: usize,
    const LHS_G: usize,
    const LHS_B: usize,
    const RHS_BPP: usize,
    const RHS_R: usize,
    const RHS_G: usize,
    const RHS_B: usize,
>(
    threshold: u8,
    len: usize,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    debug_assert!(LHS_BPP > LHS_R.max(LHS_G).max(LHS_B));
    debug_assert!(RHS_BPP > RHS_R.max(RHS_G).max(RHS_B));
    debug_assert!(lhs.len() / LHS_BPP >= len);
    debug_assert!(rhs.len() / RHS_BPP >= len);
    debug_assert!(dst.len() >= len);
    for ((lhs, rhs), dst) in lhs
        .chunks_exact(LHS_BPP)
        .zip(rhs.chunks_exact(RHS_BPP))
        .zip(dst.iter_mut())
        .take(len)
    {
        let lhs_luma = packed_luma_rgb(lhs[LHS_R], lhs[LHS_G], lhs[LHS_B]);
        let rhs_luma = packed_luma_rgb(rhs[RHS_R], rhs[RHS_G], rhs[RHS_B]);
        let value = Op::apply(lhs_luma, rhs_luma);
        *dst = if THRESHOLD {
            0u8.wrapping_sub((value >= threshold) as u8)
        } else {
            value
        };
    }
}

const LUMA_REC601_R: u16 = 77;
const LUMA_REC601_G: u16 = 150;
const LUMA_REC601_B: u16 = 29;
const LUMA_SHIFT: u16 = 8;
const LUMA_ROUND_NEAREST: u16 = 1 << (LUMA_SHIFT - 1);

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

#[cfg(test)]
mod scalar_binary_morphology_word_tests {
    use super::nonzero_byte_mask_u64;

    #[test]
    fn nonzero_byte_mask_canonicalizes_every_byte_value_and_lane_pattern() {
        for lane in 0..8 {
            for byte in u8::MIN..=u8::MAX {
                let value = u64::from(byte) << (lane * 8);
                let mut expected = [0u8; 8];
                expected[lane] = 0u8.wrapping_sub((byte != 0) as u8);
                assert_eq!(nonzero_byte_mask_u64(value).to_ne_bytes(), expected);
            }
        }

        for active_lanes in u8::MIN..=u8::MAX {
            let input = core::array::from_fn(|lane| {
                if active_lanes & (1 << lane) == 0 {
                    0
                } else {
                    (lane as u8).wrapping_mul(37).wrapping_add(1)
                }
            });
            let expected = core::array::from_fn(|lane| {
                0u8.wrapping_sub((active_lanes & (1 << lane) != 0) as u8)
            });
            assert_eq!(
                nonzero_byte_mask_u64(u64::from_ne_bytes(input)).to_ne_bytes(),
                expected
            );
        }
    }
}
