unsafe fn source_over_packed4_row_neon(width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    let simd_len = len & !15;
    let opaque = vdupq_n_u8(255);
    let mut x = 0usize;
    while x < simd_len {
        let src_pixels = load_packed4(src, x);
        let dst_pixels = load_packed4(dst, x);
        let alpha = src_pixels.3;
        let inv = vqsubq_u8(opaque, alpha);
        store_packed4(
            dst,
            x,
            uint8x16x4_t(
                alpha_blend_u8(src_pixels.0, alpha, dst_pixels.0, inv),
                alpha_blend_u8(src_pixels.1, alpha, dst_pixels.1, inv),
                alpha_blend_u8(src_pixels.2, alpha, dst_pixels.2, inv),
                opaque,
            ),
        );
        x += 16;
    }
    while x < len {
        let offset = x * 4;
        let alpha = u16::from(src[offset + 3]);
        let inv = 255u16.saturating_sub(alpha);
        for channel in 0..3 {
            dst[offset + channel] = (((u16::from(src[offset + channel]) * alpha)
                + (u16::from(dst[offset + channel]) * inv)
                + 127)
                / 255) as u8;
        }
        dst[offset + 3] = 255;
        x += 1;
    }
}

unsafe fn additive_packed4_row_neon(width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    let simd_len = len & !15;
    let opaque = vdupq_n_u8(255);
    let mut x = 0usize;
    while x < simd_len {
        let src_pixels = load_packed4(src, x);
        let dst_pixels = load_packed4(dst, x);
        let alpha = src_pixels.3;
        store_packed4(
            dst,
            x,
            uint8x16x4_t(
                vqaddq_u8(dst_pixels.0, alpha_mul_u8(src_pixels.0, alpha)),
                vqaddq_u8(dst_pixels.1, alpha_mul_u8(src_pixels.1, alpha)),
                vqaddq_u8(dst_pixels.2, alpha_mul_u8(src_pixels.2, alpha)),
                opaque,
            ),
        );
        x += 16;
    }
    while x < len {
        let offset = x * 4;
        let alpha = u16::from(src[offset + 3]);
        for channel in 0..3 {
            let addend = ((u16::from(src[offset + channel]) * alpha + 127) / 255) as u8;
            dst[offset + channel] = dst[offset + channel].saturating_add(addend);
        }
        dst[offset + 3] = 255;
        x += 1;
    }
}

#[inline(always)]
unsafe fn sort_pair_u8(a: &mut uint8x16_t, b: &mut uint8x16_t) {
    let lo = vminq_u8(*a, *b);
    let hi = vmaxq_u8(*a, *b);
    *a = lo;
    *b = hi;
}

unsafe fn median9_vectors(values: &mut [uint8x16_t; 9]) {
    macro_rules! sort_pair {
        ($a:expr, $b:expr) => {{
            let mut a = values[$a];
            let mut b = values[$b];
            sort_pair_u8(&mut a, &mut b);
            values[$a] = a;
            values[$b] = b;
        }};
    }
    sort_pair!(1, 2);
    sort_pair!(4, 5);
    sort_pair!(7, 8);
    sort_pair!(0, 1);
    sort_pair!(3, 4);
    sort_pair!(6, 7);
    sort_pair!(1, 2);
    sort_pair!(4, 5);
    sort_pair!(7, 8);
    sort_pair!(0, 3);
    sort_pair!(5, 8);
    sort_pair!(4, 7);
    sort_pair!(3, 6);
    sort_pair!(1, 4);
    sort_pair!(2, 5);
    sort_pair!(4, 7);
    sort_pair!(4, 2);
    sort_pair!(6, 4);
    sort_pair!(4, 2);
}

unsafe fn median_3x3_u8_clamp_row_neon(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    width: usize,
    dst: &mut [u8],
) -> usize {
    let len = width
        .min(row0.len())
        .min(row1.len())
        .min(row2.len())
        .min(dst.len());
    if len < 18 {
        return 1;
    }
    let mut x = 1usize;
    while x + 16 <= len - 1 {
        let mut values = [
            load_u8x16(row0, x - 1),
            load_u8x16(row0, x),
            load_u8x16(row0, x + 1),
            load_u8x16(row1, x - 1),
            load_u8x16(row1, x),
            load_u8x16(row1, x + 1),
            load_u8x16(row2, x - 1),
            load_u8x16(row2, x),
            load_u8x16(row2, x + 1),
        ];
        median9_vectors(&mut values);
        store_u8x16(dst, x, values[4]);
        x += 16;
    }
    x
}

#[inline(always)]
unsafe fn abs_i16_to_u16(values: int16x8_t) -> uint16x8_t {
    vreinterpretq_u16_s16(vabsq_s16(values))
}

#[inline(always)]
unsafe fn div3_u16_exact(values: uint16x8_t) -> uint16x8_t {
    let lo = vshrn_n_u32::<16>(vmulq_n_u32(vmovl_u16(vget_low_u16(values)), 21_846));
    let hi = vshrn_n_u32::<16>(vmulq_n_u32(vmovl_u16(vget_high_u16(values)), 21_846));
    vcombine_u16(lo, hi)
}

unsafe fn gradient_3x3_magnitude_u8_clamp_row_neon(
    mode: Gradient3x3MagnitudeMode,
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    width: usize,
    dst: &mut [u8],
) -> usize {
    let len = width
        .min(row0.len())
        .min(row1.len())
        .min(row2.len())
        .min(dst.len());
    if len < 18 {
        return 1;
    }
    match mode {
        Gradient3x3MagnitudeMode::Sobel => {
            gradient_3x3_magnitude_u8_clamp_row_neon_weighted::<1, 2, 4>(row0, row1, row2, len, dst)
        }
        Gradient3x3MagnitudeMode::Prewitt => {
            gradient_3x3_magnitude_u8_clamp_row_neon_weighted::<1, 1, 3>(row0, row1, row2, len, dst)
        }
        Gradient3x3MagnitudeMode::Scharr => {
            gradient_3x3_magnitude_u8_clamp_row_neon_weighted::<3, 10, 16>(
                row0, row1, row2, len, dst,
            )
        }
    }
}

unsafe fn gradient_3x3_magnitude_u8_clamp_row_neon_weighted<
    const CORNER_WEIGHT: i16,
    const CENTER_WEIGHT: i16,
    const DIVISOR: u16,
>(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    len: usize,
    dst: &mut [u8],
) -> usize {
    let mut x = 1usize;
    while x + 16 < len {
        let tl = load_u8x16(row0, x - 1);
        let tc = load_u8x16(row0, x);
        let tr = load_u8x16(row0, x + 1);
        let ml = load_u8x16(row1, x - 1);
        let mr = load_u8x16(row1, x + 1);
        let bl = load_u8x16(row2, x - 1);
        let bc = load_u8x16(row2, x);
        let br = load_u8x16(row2, x + 1);

        let (a_low, a_high) = widening_sub_u8x16(br, tl);
        let (b_low, b_high) = widening_sub_u8x16(tr, bl);
        let (dx_low, dx_high) = widening_sub_u8x16(mr, ml);
        let (dy_low, dy_high) = widening_sub_u8x16(bc, tc);
        let low = gradient_scaled_neon::<CORNER_WEIGHT, CENTER_WEIGHT, DIVISOR>(
            a_low, b_low, dx_low, dy_low,
        );
        let high = gradient_scaled_neon::<CORNER_WEIGHT, CENTER_WEIGHT, DIVISOR>(
            a_high, b_high, dx_high, dy_high,
        );
        store_u8x16(dst, x, vcombine_u8(vqmovn_u16(low), vqmovn_u16(high)));
        x += 16;
    }
    x
}

#[inline(always)]
unsafe fn widening_sub_u8x16(add: uint8x16_t, sub: uint8x16_t) -> (int16x8_t, int16x8_t) {
    (
        vreinterpretq_s16_u16(vsubl_u8(vget_low_u8(add), vget_low_u8(sub))),
        vreinterpretq_s16_u16(vsubl_high_u8(add, sub)),
    )
}

#[inline(always)]
unsafe fn gradient_scaled_neon<
    const CORNER_WEIGHT: i16,
    const CENTER_WEIGHT: i16,
    const DIVISOR: u16,
>(
    a: int16x8_t,
    b: int16x8_t,
    dx: int16x8_t,
    dy: int16x8_t,
) -> uint16x8_t {
    let gx = weighted_gradient_neon::<CORNER_WEIGHT, CENTER_WEIGHT>(vaddq_s16(a, b), dx);
    let gy = weighted_gradient_neon::<CORNER_WEIGHT, CENTER_WEIGHT>(vsubq_s16(a, b), dy);
    let sum = vaddq_u16(abs_i16_to_u16(gx), abs_i16_to_u16(gy));
    if DIVISOR == 3 {
        div3_u16_exact(sum)
    } else if DIVISOR == 4 {
        vshrq_n_u16::<2>(sum)
    } else {
        debug_assert_eq!(DIVISOR, 16);
        vshrq_n_u16::<4>(sum)
    }
}

#[inline(always)]
unsafe fn weighted_gradient_neon<const CORNER_WEIGHT: i16, const CENTER_WEIGHT: i16>(
    corners: int16x8_t,
    center: int16x8_t,
) -> int16x8_t {
    if CORNER_WEIGHT == 1 && CENTER_WEIGHT == 1 {
        vaddq_s16(corners, center)
    } else if CORNER_WEIGHT == 1 && CENTER_WEIGHT == 2 {
        vaddq_s16(corners, vaddq_s16(center, center))
    } else {
        vaddq_s16(
            vmulq_n_s16(corners, CORNER_WEIGHT),
            vmulq_n_s16(center, CENTER_WEIGHT),
        )
    }
}

unsafe fn fill_packed4_row_neon(width: usize, row: &mut [u8], pattern: [u8; 4]) -> usize {
    let len = width.min(row.len() / 4);
    let simd_len = len & !3;
    let vector = vreinterpretq_u8_u32(vdupq_n_u32(u32::from_ne_bytes(pattern)));
    let mut x = 0usize;
    while x < simd_len {
        unsafe { store_u8x16(row, x * 4, vector) };
        x += 4;
    }
    x
}

unsafe fn fill_u8_row_neon(width: usize, row: &mut [u8], value: u8) -> usize {
    let len = width.min(row.len());
    let simd_len = len & !15;
    let vector = vdupq_n_u8(value);
    let mut x = 0usize;
    while x < simd_len {
        unsafe { store_u8x16(row, x, vector) };
        x += 16;
    }
    x
}

unsafe fn sparse_apply_mask_row_neon(src: &[u8], dst: &mut [u8], value: u8) -> u32 {
    let len = src.len().min(dst.len());
    let simd_len = len & !15;
    let zero = vdupq_n_u8(0);
    let fill = vdupq_n_u8(value);
    let mut changed = 0u32;
    let mut x = 0usize;
    while x < simd_len {
        let mask_src = unsafe { load_u8x16(src, x) };
        let old_dst = unsafe { load_u8x16(dst, x) };
        let write_mask = vcgtq_u8(mask_src, zero);
        changed = changed.saturating_add(vaddvq_u8(vshrq_n_u8(write_mask, 7)) as u32);
        unsafe { store_u8x16(dst, x, vbslq_u8(write_mask, fill, old_dst)) };
        x += 16;
    }
    while x < len {
        if src[x] != 0 {
            dst[x] = value;
            changed = changed.saturating_add(1);
        }
        x += 1;
    }
    changed
}

unsafe fn threshold_luma_native_row_neon(level: u8, src: &[u8], dst: &mut [u8]) {
    let len = src.len().min(dst.len());
    let simd_len = len & !15;
    let threshold = vdupq_n_u8(level);
    let mut x = 0usize;
    while x < simd_len {
        let value = unsafe { load_u8x16(src, x) };
        unsafe { store_u8x16(dst, x, vcgeq_u8(value, threshold)) };
        x += 16;
    }
    while x < len {
        dst[x] = 0u8.wrapping_sub((src[x] >= level) as u8);
        x += 1;
    }
}

unsafe fn threshold_luma_strided2_row_neon(level: u8, width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(dst.len()).min(src.len() / 2);
    let simd_len = len & !15;
    let threshold = vdupq_n_u8(level);
    let mut x = 0usize;
    while x < simd_len {
        let lo = unsafe { load_u8x16(src, x * 2) };
        let hi = unsafe { load_u8x16(src, x * 2 + 16) };
        let luma = vuzp1q_u8(lo, hi);
        unsafe { store_u8x16(dst, x, vcgeq_u8(luma, threshold)) };
        x += 16;
    }
    while x < len {
        dst[x] = 0u8.wrapping_sub((src[x * 2] >= level) as u8);
        x += 1;
    }
}

unsafe fn luma_strided2_row_neon(width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(dst.len()).min(src.len() / 2);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let lo = unsafe { load_u8x16(src, x * 2) };
        let hi = unsafe { load_u8x16(src, x * 2 + 16) };
        unsafe { store_u8x16(dst, x, vuzp1q_u8(lo, hi)) };
        x += 16;
    }
    while x < len {
        dst[x] = src[x * 2];
        x += 1;
    }
}

unsafe fn sum_abs_diff_native_row_neon(prev: &[u8], current: &[u8]) -> u64 {
    let len = prev.len().min(current.len());
    let simd_len = len & !15;
    let mut sum = 0u64;
    let mut x = 0usize;
    while x < simd_len {
        let prev = unsafe { load_u8x16(prev, x) };
        let current = unsafe { load_u8x16(current, x) };
        sum += u64::from(vaddlvq_u8(vabdq_u8(current, prev)));
        x += 16;
    }
    while x < len {
        sum += u64::from(current[x].abs_diff(prev[x]));
        x += 1;
    }
    sum
}

unsafe fn sum_abs_diff_luma_strided2_row_neon(width: usize, prev: &[u8], current: &[u8]) -> u64 {
    let len = width.min(prev.len() / 2).min(current.len() / 2);
    let simd_len = len & !15;
    let mut sum = 0u64;
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 2;
        let prev_lo = unsafe { load_u8x16(prev, base) };
        let prev_hi = unsafe { load_u8x16(prev, base + 16) };
        let current_lo = unsafe { load_u8x16(current, base) };
        let current_hi = unsafe { load_u8x16(current, base + 16) };
        let prev_luma = vuzp1q_u8(prev_lo, prev_hi);
        let current_luma = vuzp1q_u8(current_lo, current_hi);
        sum += u64::from(vaddlvq_u8(vabdq_u8(current_luma, prev_luma)));
        x += 16;
    }
    while x < len {
        let offset = x * 2;
        sum += u64::from(current[offset].abs_diff(prev[offset]));
        x += 1;
    }
    sum
}

unsafe fn difference_luma_native_mask_row_neon(
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = prev.len().min(current.len()).min(dst.len());
    let simd_len = len & !15;
    let threshold_v = vdupq_n_u8(threshold);
    let mut x = 0usize;
    while x < simd_len {
        let prev_v = unsafe { load_u8x16(prev, x) };
        let current_v = unsafe { load_u8x16(current, x) };
        let delta = match mode {
            LumaDifferenceMode::Absolute => vabdq_u8(current_v, prev_v),
            LumaDifferenceMode::CurrentBrighter => vqsubq_u8(current_v, prev_v),
            LumaDifferenceMode::CurrentDarker => vqsubq_u8(prev_v, current_v),
        };
        unsafe { store_u8x16(dst, x, vcgtq_u8(delta, threshold_v)) };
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

unsafe fn grayscale_arithmetic_native_row_neon(
    mode: GrayscaleArithmeticMode,
    threshold: Option<u8>,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    let len = lhs.len().min(rhs.len()).min(dst.len());
    let simd_len = len & !15;
    let threshold_v = threshold.map(|threshold| vdupq_n_u8(threshold));
    let mut x = 0usize;
    while x < simd_len {
        let lhs_values = unsafe { load_u8x16(lhs, x) };
        let rhs_values = unsafe { load_u8x16(rhs, x) };
        let values = unsafe { grayscale_arithmetic_values(mode, lhs_values, rhs_values) };
        let out = match threshold_v {
            Some(threshold) => vcgeq_u8(values, threshold),
            None => values,
        };
        unsafe { store_u8x16(dst, x, out) };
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

unsafe fn grayscale_arithmetic_strided2_row_neon(
    mode: GrayscaleArithmeticMode,
    threshold: Option<u8>,
    width: usize,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(lhs.len() / 2).min(rhs.len() / 2);
    let simd_len = len & !15;
    let threshold_v = threshold.map(|threshold| vdupq_n_u8(threshold));
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 2;
        let lhs_lo = unsafe { load_u8x16(lhs, base) };
        let lhs_hi = unsafe { load_u8x16(lhs, base + 16) };
        let rhs_lo = unsafe { load_u8x16(rhs, base) };
        let rhs_hi = unsafe { load_u8x16(rhs, base + 16) };
        let lhs_values = vuzp1q_u8(lhs_lo, lhs_hi);
        let rhs_values = vuzp1q_u8(rhs_lo, rhs_hi);
        let values = unsafe { grayscale_arithmetic_values(mode, lhs_values, rhs_values) };
        let out = match threshold_v {
            Some(threshold) => vcgeq_u8(values, threshold),
            None => values,
        };
        unsafe { store_u8x16(dst, x, out) };
        x += 16;
    }
    while x < len {
        let offset = x * 2;
        let value = match mode {
            GrayscaleArithmeticMode::AbsDiff => lhs[offset].abs_diff(rhs[offset]),
            GrayscaleArithmeticMode::SaturatingAdd => lhs[offset].saturating_add(rhs[offset]),
            GrayscaleArithmeticMode::SaturatingSubtract => lhs[offset].saturating_sub(rhs[offset]),
            GrayscaleArithmeticMode::Min => lhs[offset].min(rhs[offset]),
            GrayscaleArithmeticMode::Max => lhs[offset].max(rhs[offset]),
        };
        dst[x] = match threshold {
            Some(threshold) => 0u8.wrapping_sub((value >= threshold) as u8),
            None => value,
        };
        x += 1;
    }
}

#[inline]
unsafe fn grayscale_arithmetic_values(
    mode: GrayscaleArithmeticMode,
    lhs_values: uint8x16_t,
    rhs_values: uint8x16_t,
) -> uint8x16_t {
    match mode {
        GrayscaleArithmeticMode::AbsDiff => vabdq_u8(lhs_values, rhs_values),
        GrayscaleArithmeticMode::SaturatingAdd => vqaddq_u8(lhs_values, rhs_values),
        GrayscaleArithmeticMode::SaturatingSubtract => vqsubq_u8(lhs_values, rhs_values),
        GrayscaleArithmeticMode::Min => vminq_u8(lhs_values, rhs_values),
        GrayscaleArithmeticMode::Max => vmaxq_u8(lhs_values, rhs_values),
    }
}

unsafe fn saturating_sub_constant_u8_row_neon(row: &mut [u8], value: u8) -> usize {
    let simd_len = row.len() & !15;
    let value = vdupq_n_u8(value);
    let mut x = 0usize;
    while x < simd_len {
        let current = unsafe { load_u8x16(row, x) };
        unsafe { store_u8x16(row, x, vqsubq_u8(current, value)) };
        x += 16;
    }
    simd_len
}

unsafe fn masked_saturating_add_else_sub_u8_row_neon(
    mask: &[u8],
    row: &mut [u8],
    add_value: u8,
    sub_value: u8,
) -> usize {
    let len = mask.len().min(row.len());
    let simd_len = len & !15;
    let zero = vdupq_n_u8(0);
    let add = vdupq_n_u8(add_value);
    let sub = vdupq_n_u8(sub_value);
    let mut x = 0usize;
    while x < simd_len {
        let current = unsafe { load_u8x16(row, x) };
        let mask_values = unsafe { load_u8x16(mask, x) };
        let active_mask = vcgtq_u8(mask_values, zero);
        let active = vqaddq_u8(current, add);
        let inactive = vqsubq_u8(current, sub);
        unsafe { store_u8x16(row, x, vbslq_u8(active_mask, active, inactive)) };
        x += 16;
    }
    simd_len
}

unsafe fn binary_u8_row_neon<const MODE: u8>(lhs: &[u8], rhs: &[u8], dst: &mut [u8]) -> usize {
    let len = lhs.len().min(rhs.len()).min(dst.len());
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let lhs_v = unsafe { load_u8x16(lhs, x) };
        let rhs_v = unsafe { load_u8x16(rhs, x) };
        let out = match MODE {
            0 => vabdq_u8(lhs_v, rhs_v),
            1 => vqaddq_u8(lhs_v, rhs_v),
            2 => vqsubq_u8(lhs_v, rhs_v),
            3 => vminq_u8(lhs_v, rhs_v),
            4 => vmaxq_u8(lhs_v, rhs_v),
            _ => unreachable!(),
        };
        unsafe { store_u8x16(dst, x, out) };
        x += 16;
    }
    x
}

unsafe fn clamp_u8_row_neon(low: u8, high: u8, src: &[u8], dst: &mut [u8]) -> usize {
    let len = src.len().min(dst.len());
    let simd_len = len & !15;
    let low_v = vdupq_n_u8(low);
    let high_v = vdupq_n_u8(high);
    let mut x = 0usize;
    while x < simd_len {
        let src_v = unsafe { load_u8x16(src, x) };
        unsafe { store_u8x16(dst, x, vminq_u8(vmaxq_u8(src_v, low_v), high_v)) };
        x += 16;
    }
    x
}

unsafe fn range_mask_u8_row_neon(
    min_value: u8,
    max_value: u8,
    src: &[u8],
    dst: &mut [u8],
) -> usize {
    let len = src.len().min(dst.len());
    let simd_len = len & !15;
    let min_v = vdupq_n_u8(min_value);
    let max_v = vdupq_n_u8(max_value);
    let mut x = 0usize;
    while x < simd_len {
        let value = unsafe { load_u8x16(src, x) };
        let mask = vandq_u8(vcgeq_u8(value, min_v), vcleq_u8(value, max_v));
        unsafe { store_u8x16(dst, x, mask) };
        x += 16;
    }
    x
}

unsafe fn equal_mask_u8_row_neon(value: u8, src: &[u8], dst: &mut [u8]) -> usize {
    let len = src.len().min(dst.len());
    let simd_len = len & !15;
    let target = vdupq_n_u8(value);
    let mut x = 0usize;
    while x < simd_len {
        let values = unsafe { load_u8x16(src, x) };
        unsafe { store_u8x16(dst, x, vceqq_u8(values, target)) };
        x += 16;
    }
    x
}

unsafe fn greater_than_mask_u8_row_neon(threshold: u8, src: &[u8], dst: &mut [u8]) -> usize {
    let len = src.len().min(dst.len());
    let simd_len = len & !15;
    let threshold = vdupq_n_u8(threshold);
    let mut x = 0usize;
    while x < simd_len {
        let value = unsafe { load_u8x16(src, x) };
        unsafe { store_u8x16(dst, x, vcgtq_u8(value, threshold)) };
        x += 16;
    }
    x
}

unsafe fn combine_binary_mask_row_neon(
    mode: BinaryMaskCombineMode,
    lhs: &[u8],
    rhs: &[u8],
    dst: &mut [u8],
) {
    let len = lhs.len().min(rhs.len()).min(dst.len());
    let simd_len = len & !15;
    let zero = vdupq_n_u8(0);
    let mut x = 0usize;
    while x < simd_len {
        let lhs_on = vcgtq_u8(unsafe { load_u8x16(lhs, x) }, zero);
        let rhs_on = vcgtq_u8(unsafe { load_u8x16(rhs, x) }, zero);
        let out = match mode {
            BinaryMaskCombineMode::And => vandq_u8(lhs_on, rhs_on),
            BinaryMaskCombineMode::Or => vorrq_u8(lhs_on, rhs_on),
            BinaryMaskCombineMode::Xor => veorq_u8(lhs_on, rhs_on),
            BinaryMaskCombineMode::Subtract => vbicq_u8(lhs_on, rhs_on),
            BinaryMaskCombineMode::Replace => lhs_on,
        };
        unsafe { store_u8x16(dst, x, out) };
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

unsafe fn invert_mask_row_neon(row: &mut [u8]) {
    let simd_len = row.len() & !15;
    let ones = vdupq_n_u8(u8::MAX);
    let mut x = 0usize;
    while x < simd_len {
        let value = unsafe { load_u8x16(row, x) };
        unsafe { store_u8x16(row, x, veorq_u8(value, ones)) };
        x += 16;
    }
    while x < row.len() {
        row[x] = 255u8.saturating_sub(row[x]);
        x += 1;
    }
}

unsafe fn gate_mask_by_threshold_row_neon(
    mask: &mut [u8],
    gradient: &[u8],
    min_gradient: u8,
) -> usize {
    let len = mask.len().min(gradient.len());
    let simd_len = len & !15;
    let cutoff = vdupq_n_u8(min_gradient);
    let mut x = 0usize;
    while x < simd_len {
        let mask_values = unsafe { load_u8x16(mask, x) };
        let gradient_values = unsafe { load_u8x16(gradient, x) };
        let keep = vcgeq_u8(gradient_values, cutoff);
        unsafe { store_u8x16(mask, x, vandq_u8(mask_values, keep)) };
        x += 16;
    }
    x
}
