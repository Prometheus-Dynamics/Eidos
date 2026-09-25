unsafe fn threshold_packed_luma_row_bpp3_neon<const R: usize, const G: usize, const B: usize>(
    level: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(src.len() / 3);
    let simd_len = len & !15;
    let threshold = vdupq_n_u16(u16::from(level) << 8);
    let threshold_sum = u16::from(level) << 8;
    let mut x = 0usize;
    while x < simd_len {
        let (r, g, b) = bpp3_channels::<R, G, B>(src, x * 3);
        let mask = threshold_luma_sums(luma_sum_lo(r, g, b), luma_sum_hi(r, g, b), threshold);
        store_u8x16(dst, x, mask);
        x += 16;
    }
    while x < len {
        let sum = scalar_packed_luma_sum::<R, G, B>(src, x * 3);
        dst[x] = 0u8.wrapping_sub((sum >= threshold_sum) as u8);
        x += 1;
    }
}

unsafe fn threshold_packed_luma_row_bpp4_neon<const R: usize, const G: usize, const B: usize>(
    level: u8,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(dst.len()).min(src.len() / 4);
    let simd_len = len & !15;
    let threshold = vdupq_n_u16(u16::from(level) << 8);
    let threshold_sum = u16::from(level) << 8;
    let mut x = 0usize;
    while x < simd_len {
        let (r, g, b) = bpp4_channels::<R, G, B>(src, x * 4);
        let mask = threshold_luma_sums(luma_sum_lo(r, g, b), luma_sum_hi(r, g, b), threshold);
        store_u8x16(dst, x, mask);
        x += 16;
    }
    while x < len {
        let sum = scalar_packed_luma_sum::<R, G, B>(src, x * 4);
        dst[x] = 0u8.wrapping_sub((sum >= threshold_sum) as u8);
        x += 1;
    }
}

unsafe fn sum_abs_diff_packed_luma_row_bpp3_neon<const R: usize, const G: usize, const B: usize>(
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> u64 {
    let len = width.min(prev.len() / 3).min(current.len() / 3);
    let simd_len = len & !15;
    let mut sum = 0u64;
    let mut x = 0usize;
    while x < simd_len {
        let (prev_r, prev_g, prev_b) = bpp3_channels::<R, G, B>(prev, x * 3);
        let (curr_r, curr_g, curr_b) = bpp3_channels::<R, G, B>(current, x * 3);
        let diff = vabdq_u8(
            luma_from_channels(prev_r, prev_g, prev_b),
            luma_from_channels(curr_r, curr_g, curr_b),
        );
        sum += u64::from(vaddlvq_u8(diff));
        x += 16;
    }
    while x < len {
        let base = x * 3;
        let prev_luma = scalar_packed_luma::<R, G, B>(prev, base);
        let curr_luma = scalar_packed_luma::<R, G, B>(current, base);
        sum += u64::from(curr_luma.abs_diff(prev_luma));
        x += 1;
    }
    sum
}

unsafe fn sum_abs_diff_packed_luma_row_bpp4_neon<const R: usize, const G: usize, const B: usize>(
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> u64 {
    let len = width.min(prev.len() / 4).min(current.len() / 4);
    let simd_len = len & !15;
    let mut sum = 0u64;
    let mut x = 0usize;
    while x < simd_len {
        let (prev_r, prev_g, prev_b) = bpp4_channels::<R, G, B>(prev, x * 4);
        let (curr_r, curr_g, curr_b) = bpp4_channels::<R, G, B>(current, x * 4);
        let diff = vabdq_u8(
            luma_from_channels(prev_r, prev_g, prev_b),
            luma_from_channels(curr_r, curr_g, curr_b),
        );
        sum += u64::from(vaddlvq_u8(diff));
        x += 16;
    }
    while x < len {
        let base = x * 4;
        let prev_luma = scalar_packed_luma::<R, G, B>(prev, base);
        let curr_luma = scalar_packed_luma::<R, G, B>(current, base);
        sum += u64::from(curr_luma.abs_diff(prev_luma));
        x += 1;
    }
    sum
}

unsafe fn abs_diff_packed_luma_row_bpp3_neon<const R: usize, const G: usize, const B: usize>(
    width: usize,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(prev.len() / 3)
        .min(current.len() / 3);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let (prev_r, prev_g, prev_b) = bpp3_channels::<R, G, B>(prev, x * 3);
        let (curr_r, curr_g, curr_b) = bpp3_channels::<R, G, B>(current, x * 3);
        let diff = vabdq_u8(
            luma_from_channels(prev_r, prev_g, prev_b),
            luma_from_channels(curr_r, curr_g, curr_b),
        );
        store_u8x16(dst, x, diff);
        x += 16;
    }
    while x < len {
        let base = x * 3;
        let prev_luma = scalar_packed_luma::<R, G, B>(prev, base);
        let curr_luma = scalar_packed_luma::<R, G, B>(current, base);
        dst[x] = curr_luma.abs_diff(prev_luma);
        x += 1;
    }
}

unsafe fn abs_diff_packed_luma_row_bpp4_neon<const R: usize, const G: usize, const B: usize>(
    width: usize,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) {
    let len = width
        .min(dst.len())
        .min(prev.len() / 4)
        .min(current.len() / 4);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let (prev_r, prev_g, prev_b) = bpp4_channels::<R, G, B>(prev, x * 4);
        let (curr_r, curr_g, curr_b) = bpp4_channels::<R, G, B>(current, x * 4);
        let diff = vabdq_u8(
            luma_from_channels(prev_r, prev_g, prev_b),
            luma_from_channels(curr_r, curr_g, curr_b),
        );
        store_u8x16(dst, x, diff);
        x += 16;
    }
    while x < len {
        let base = x * 4;
        let prev_luma = scalar_packed_luma::<R, G, B>(prev, base);
        let curr_luma = scalar_packed_luma::<R, G, B>(current, base);
        dst[x] = curr_luma.abs_diff(prev_luma);
        x += 1;
    }
}

#[inline(always)]
unsafe fn packed_luma_vector<const BPP: usize, const R: usize, const G: usize, const B: usize>(
    src: &[u8],
    base: usize,
) -> uint8x16_t {
    if BPP == 3 {
        let (r, g, b) = bpp3_channels::<R, G, B>(src, base);
        luma_from_channels(r, g, b)
    } else {
        let (r, g, b) = bpp4_channels::<R, G, B>(src, base);
        luma_from_channels(r, g, b)
    }
}

unsafe fn packed_luma_difference_mask_row_neon<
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
    let simd_len = len & !15;
    let threshold_value = threshold;
    let threshold = vdupq_n_u8(threshold_value);
    let mut x = 0usize;
    while x < simd_len {
        let prev_luma = packed_luma_vector::<PREV_BPP, PREV_R, PREV_G, PREV_B>(prev, x * PREV_BPP);
        let current_luma = packed_luma_vector::<CURRENT_BPP, CURRENT_R, CURRENT_G, CURRENT_B>(
            current,
            x * CURRENT_BPP,
        );
        let delta = match mode {
            LumaDifferenceMode::Absolute => vabdq_u8(current_luma, prev_luma),
            LumaDifferenceMode::CurrentBrighter => vqsubq_u8(current_luma, prev_luma),
            LumaDifferenceMode::CurrentDarker => vqsubq_u8(prev_luma, current_luma),
        };
        store_u8x16(dst, x, vcgtq_u8(delta, threshold));
        x += 16;
    }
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
        dst[x] = 0u8.wrapping_sub((delta > threshold_value) as u8);
        x += 1;
    }
}

#[inline(always)]
unsafe fn load_packed4(src: &[u8], pixel: usize) -> uint8x16x4_t {
    vld4q_u8(src.as_ptr().add(pixel * 4))
}

#[inline(always)]
unsafe fn store_packed4(dst: &mut [u8], pixel: usize, values: uint8x16x4_t) {
    vst4q_u8(dst.as_mut_ptr().add(pixel * 4), values);
}

#[inline(always)]
unsafe fn alpha_mul_u8(values: uint8x16_t, alpha: uint8x16_t) -> uint8x16_t {
    let lo = vmull_u8(vget_low_u8(values), vget_low_u8(alpha));
    let hi = vmull_u8(vget_high_u8(values), vget_high_u8(alpha));
    let lo = {
        let rounded = vaddq_u16(lo, vdupq_n_u16(128));
        let adjusted = vaddq_u16(rounded, vshrq_n_u16::<8>(rounded));
        vshrn_n_u16::<8>(adjusted)
    };
    let hi = {
        let rounded = vaddq_u16(hi, vdupq_n_u16(128));
        let adjusted = vaddq_u16(rounded, vshrq_n_u16::<8>(rounded));
        vshrn_n_u16::<8>(adjusted)
    };
    vcombine_u8(lo, hi)
}

#[inline(always)]
unsafe fn alpha_blend_u8(
    src: uint8x16_t,
    alpha: uint8x16_t,
    dst: uint8x16_t,
    inv_alpha: uint8x16_t,
) -> uint8x16_t {
    let lo = {
        let mut sum = vmull_u8(vget_low_u8(src), vget_low_u8(alpha));
        sum = vmlal_u8(sum, vget_low_u8(dst), vget_low_u8(inv_alpha));
        let rounded = vaddq_u16(sum, vdupq_n_u16(128));
        let adjusted = vaddq_u16(rounded, vshrq_n_u16::<8>(rounded));
        vshrn_n_u16::<8>(adjusted)
    };
    let hi = {
        let mut sum = vmull_u8(vget_high_u8(src), vget_high_u8(alpha));
        sum = vmlal_u8(sum, vget_high_u8(dst), vget_high_u8(inv_alpha));
        let rounded = vaddq_u16(sum, vdupq_n_u16(128));
        let adjusted = vaddq_u16(rounded, vshrq_n_u16::<8>(rounded));
        vshrn_n_u16::<8>(adjusted)
    };
    vcombine_u8(lo, hi)
}

#[inline(always)]
unsafe fn average_with_const_u8(values: uint8x16_t, value: u8) -> uint8x16_t {
    let constant = vdupq_n_u8(value);
    vcombine_u8(
        vshrn_n_u16::<1>(vaddq_u16(
            vmovl_u8(vget_low_u8(values)),
            vmovl_u8(vget_low_u8(constant)),
        )),
        vshrn_n_u16::<1>(vaddq_u16(
            vmovl_u8(vget_high_u8(values)),
            vmovl_u8(vget_high_u8(constant)),
        )),
    )
}

unsafe fn swap_rgb_bgr_bpp4_neon(width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let pixels = load_packed4(src, x);
        store_packed4(dst, x, uint8x16x4_t(pixels.2, pixels.1, pixels.0, pixels.3));
        x += 16;
    }
    while x < len {
        let offset = x * 4;
        dst[offset] = src[offset + 2];
        dst[offset + 1] = src[offset + 1];
        dst[offset + 2] = src[offset];
        dst[offset + 3] = src[offset + 3];
        x += 1;
    }
}

unsafe fn alpha_premultiply_bpp4_neon(width: usize, row: &mut [u8]) {
    let len = width.min(row.len() / 4);
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let pixels = load_packed4(row, x);
        let alpha = pixels.3;
        store_packed4(
            row,
            x,
            uint8x16x4_t(
                alpha_mul_u8(pixels.0, alpha),
                alpha_mul_u8(pixels.1, alpha),
                alpha_mul_u8(pixels.2, alpha),
                alpha,
            ),
        );
        x += 16;
    }
    while x < len {
        let offset = x * 4;
        let alpha = u16::from(row[offset + 3]);
        row[offset] = ((u16::from(row[offset]) * alpha + 127) / 255) as u8;
        row[offset + 1] = ((u16::from(row[offset + 1]) * alpha + 127) / 255) as u8;
        row[offset + 2] = ((u16::from(row[offset + 2]) * alpha + 127) / 255) as u8;
        x += 1;
    }
}

#[inline(always)]
unsafe fn replace_channel<const INDEX: usize>(
    pixels: uint8x16x4_t,
    values: uint8x16_t,
) -> uint8x16x4_t {
    match INDEX {
        0 => uint8x16x4_t(values, pixels.1, pixels.2, pixels.3),
        1 => uint8x16x4_t(pixels.0, values, pixels.2, pixels.3),
        2 => uint8x16x4_t(pixels.0, pixels.1, values, pixels.3),
        _ => unreachable!("packed channel index must be in range"),
    }
}

pub(super) unsafe fn mask_highlight_replace_bpp4_neon<
    const R: usize,
    const G: usize,
    const B: usize,
>(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) {
    let len = width.min(mask.len()).min(row.len() / 4);
    let simd_len = len & !15;
    let zero = vdupq_n_u8(0);
    let mut x = 0usize;
    while x < simd_len {
        let active = vcgtq_u8(load_u8x16(mask, x), zero);
        let mut pixels = load_packed4(row, x);
        pixels = replace_channel::<R>(
            pixels,
            vbslq_u8(
                active,
                vdupq_n_u8(r),
                select4::<R>(pixels.0, pixels.1, pixels.2, pixels.3),
            ),
        );
        pixels = replace_channel::<G>(
            pixels,
            vbslq_u8(
                active,
                vdupq_n_u8(g),
                select4::<G>(pixels.0, pixels.1, pixels.2, pixels.3),
            ),
        );
        pixels = replace_channel::<B>(
            pixels,
            vbslq_u8(
                active,
                vdupq_n_u8(b),
                select4::<B>(pixels.0, pixels.1, pixels.2, pixels.3),
            ),
        );
        store_packed4(row, x, pixels);
        x += 16;
    }
    while x < len {
        if mask[x] != 0 {
            let offset = x * 4;
            row[offset + R] = r;
            row[offset + G] = g;
            row[offset + B] = b;
        }
        x += 1;
    }
}

pub(super) unsafe fn mask_highlight_average_bpp4_neon<
    const R: usize,
    const G: usize,
    const B: usize,
>(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) {
    let len = width.min(mask.len()).min(row.len() / 4);
    let simd_len = len & !15;
    let zero = vdupq_n_u8(0);
    let mut x = 0usize;
    while x < simd_len {
        let active = vcgtq_u8(load_u8x16(mask, x), zero);
        let mut pixels = load_packed4(row, x);
        let rv = average_with_const_u8(select4::<R>(pixels.0, pixels.1, pixels.2, pixels.3), r);
        let gv = average_with_const_u8(select4::<G>(pixels.0, pixels.1, pixels.2, pixels.3), g);
        let bv = average_with_const_u8(select4::<B>(pixels.0, pixels.1, pixels.2, pixels.3), b);
        pixels = replace_channel::<R>(
            pixels,
            vbslq_u8(
                active,
                rv,
                select4::<R>(pixels.0, pixels.1, pixels.2, pixels.3),
            ),
        );
        pixels = replace_channel::<G>(
            pixels,
            vbslq_u8(
                active,
                gv,
                select4::<G>(pixels.0, pixels.1, pixels.2, pixels.3),
            ),
        );
        pixels = replace_channel::<B>(
            pixels,
            vbslq_u8(
                active,
                bv,
                select4::<B>(pixels.0, pixels.1, pixels.2, pixels.3),
            ),
        );
        store_packed4(row, x, pixels);
        x += 16;
    }
    while x < len {
        if mask[x] != 0 {
            let offset = x * 4;
            row[offset + R] = ((u16::from(row[offset + R]) + u16::from(r)) / 2) as u8;
            row[offset + G] = ((u16::from(row[offset + G]) + u16::from(g)) / 2) as u8;
            row[offset + B] = ((u16::from(row[offset + B]) + u16::from(b)) / 2) as u8;
        }
        x += 1;
    }
}

pub(super) unsafe fn mask_highlight_additive_bpp4_neon<
    const R: usize,
    const G: usize,
    const B: usize,
>(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) {
    let len = width.min(mask.len()).min(row.len() / 4);
    let simd_len = len & !15;
    let zero = vdupq_n_u8(0);
    let mut x = 0usize;
    while x < simd_len {
        let active = vcgtq_u8(load_u8x16(mask, x), zero);
        let mut pixels = load_packed4(row, x);
        let rv = vqaddq_u8(
            select4::<R>(pixels.0, pixels.1, pixels.2, pixels.3),
            vdupq_n_u8(r),
        );
        let gv = vqaddq_u8(
            select4::<G>(pixels.0, pixels.1, pixels.2, pixels.3),
            vdupq_n_u8(g),
        );
        let bv = vqaddq_u8(
            select4::<B>(pixels.0, pixels.1, pixels.2, pixels.3),
            vdupq_n_u8(b),
        );
        pixels = replace_channel::<R>(
            pixels,
            vbslq_u8(
                active,
                rv,
                select4::<R>(pixels.0, pixels.1, pixels.2, pixels.3),
            ),
        );
        pixels = replace_channel::<G>(
            pixels,
            vbslq_u8(
                active,
                gv,
                select4::<G>(pixels.0, pixels.1, pixels.2, pixels.3),
            ),
        );
        pixels = replace_channel::<B>(
            pixels,
            vbslq_u8(
                active,
                bv,
                select4::<B>(pixels.0, pixels.1, pixels.2, pixels.3),
            ),
        );
        store_packed4(row, x, pixels);
        x += 16;
    }
    while x < len {
        if mask[x] != 0 {
            let offset = x * 4;
            row[offset + R] = row[offset + R].saturating_add(r);
            row[offset + G] = row[offset + G].saturating_add(g);
            row[offset + B] = row[offset + B].saturating_add(b);
        }
        x += 1;
    }
}

unsafe fn mask_apply_rgba_replace_bpp4_neon<const R: usize, const G: usize, const B: usize>(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    color: Rgba8,
) {
    let len = width.min(mask.len()).min(row.len() / 4);
    let simd_len = len & !15;
    let zero = vdupq_n_u8(0);
    let mut x = 0usize;
    while x < simd_len {
        let active = vcgtq_u8(load_u8x16(mask, x), zero);
        let mut pixels = load_packed4(row, x);
        pixels = replace_channel::<R>(
            pixels,
            vbslq_u8(
                active,
                vdupq_n_u8(color.r),
                select4::<R>(pixels.0, pixels.1, pixels.2, pixels.3),
            ),
        );
        pixels = replace_channel::<G>(
            pixels,
            vbslq_u8(
                active,
                vdupq_n_u8(color.g),
                select4::<G>(pixels.0, pixels.1, pixels.2, pixels.3),
            ),
        );
        pixels = replace_channel::<B>(
            pixels,
            vbslq_u8(
                active,
                vdupq_n_u8(color.b),
                select4::<B>(pixels.0, pixels.1, pixels.2, pixels.3),
            ),
        );
        pixels.3 = vbslq_u8(active, vdupq_n_u8(color.a), pixels.3);
        store_packed4(row, x, pixels);
        x += 16;
    }
    while x < len {
        if mask[x] != 0 {
            let offset = x * 4;
            row[offset + R] = color.r;
            row[offset + G] = color.g;
            row[offset + B] = color.b;
            row[offset + 3] = color.a;
        }
        x += 1;
    }
}

#[inline(always)]
fn bt601_i32_to_u8(value: i32) -> u8 {
    ((value + 32_768) >> 16).clamp(0, 255) as u8
}

unsafe fn rgb_to_ycbcr_bpp4_neon<
    const SR: usize,
    const SG: usize,
    const SB: usize,
    const DY: usize,
    const DCB: usize,
    const DCR: usize,
>(
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    let simd_len = len & !15;
    let mut x = 0usize;
    let mut r = [0u8; 16];
    let mut g = [0u8; 16];
    let mut b = [0u8; 16];
    let mut a = [0u8; 16];
    let mut y = [0u8; 16];
    let mut cb = [0u8; 16];
    let mut cr = [0u8; 16];
    while x < simd_len {
        let pixels = load_packed4(src, x);
        vst1q_u8(
            r.as_mut_ptr(),
            select4::<SR>(pixels.0, pixels.1, pixels.2, pixels.3),
        );
        vst1q_u8(
            g.as_mut_ptr(),
            select4::<SG>(pixels.0, pixels.1, pixels.2, pixels.3),
        );
        vst1q_u8(
            b.as_mut_ptr(),
            select4::<SB>(pixels.0, pixels.1, pixels.2, pixels.3),
        );
        vst1q_u8(a.as_mut_ptr(), pixels.3);
        for lane in 0..16 {
            let rr = i32::from(r[lane]);
            let gg = i32::from(g[lane]);
            let bb = i32::from(b[lane]);
            y[lane] = bt601_i32_to_u8(19_595 * rr + 38_470 * gg + 7_471 * bb);
            cb[lane] = bt601_i32_to_u8(8_388_608 - 11_059 * rr - 21_709 * gg + 32_768 * bb);
            cr[lane] = bt601_i32_to_u8(8_388_608 + 32_768 * rr - 27_439 * gg - 5_329 * bb);
        }
        let mut out = uint8x16x4_t(
            vdupq_n_u8(0),
            vdupq_n_u8(0),
            vdupq_n_u8(0),
            vld1q_u8(a.as_ptr()),
        );
        out = replace_channel::<DY>(out, vld1q_u8(y.as_ptr()));
        out = replace_channel::<DCB>(out, vld1q_u8(cb.as_ptr()));
        out = replace_channel::<DCR>(out, vld1q_u8(cr.as_ptr()));
        store_packed4(dst, x, out);
        x += 16;
    }
    while x < len {
        let offset = x * 4;
        let rr = i32::from(src[offset + SR]);
        let gg = i32::from(src[offset + SG]);
        let bb = i32::from(src[offset + SB]);
        dst[offset + DY] = bt601_i32_to_u8(19_595 * rr + 38_470 * gg + 7_471 * bb);
        dst[offset + DCB] = bt601_i32_to_u8(8_388_608 - 11_059 * rr - 21_709 * gg + 32_768 * bb);
        dst[offset + DCR] = bt601_i32_to_u8(8_388_608 + 32_768 * rr - 27_439 * gg - 5_329 * bb);
        dst[offset + 3] = src[offset + 3];
        x += 1;
    }
}

unsafe fn ycbcr_to_rgb_bpp4_neon<
    const SY: usize,
    const SCB: usize,
    const SCR: usize,
    const DR: usize,
    const DG: usize,
    const DB: usize,
>(
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    let simd_len = len & !15;
    let mut x = 0usize;
    let mut y = [0u8; 16];
    let mut cb = [0u8; 16];
    let mut cr = [0u8; 16];
    let mut a = [0u8; 16];
    let mut r = [0u8; 16];
    let mut g = [0u8; 16];
    let mut b = [0u8; 16];
    while x < simd_len {
        let pixels = load_packed4(src, x);
        vst1q_u8(
            y.as_mut_ptr(),
            select4::<SY>(pixels.0, pixels.1, pixels.2, pixels.3),
        );
        vst1q_u8(
            cb.as_mut_ptr(),
            select4::<SCB>(pixels.0, pixels.1, pixels.2, pixels.3),
        );
        vst1q_u8(
            cr.as_mut_ptr(),
            select4::<SCR>(pixels.0, pixels.1, pixels.2, pixels.3),
        );
        vst1q_u8(a.as_mut_ptr(), pixels.3);
        for lane in 0..16 {
            let yy = i32::from(y[lane]) << 16;
            let cbb = i32::from(cb[lane]) - 128;
            let crr = i32::from(cr[lane]) - 128;
            r[lane] = bt601_i32_to_u8(yy + 91_881 * crr);
            g[lane] = bt601_i32_to_u8(yy - 22_553 * cbb - 46_802 * crr);
            b[lane] = bt601_i32_to_u8(yy + 116_130 * cbb);
        }
        let mut out = uint8x16x4_t(
            vdupq_n_u8(0),
            vdupq_n_u8(0),
            vdupq_n_u8(0),
            vld1q_u8(a.as_ptr()),
        );
        out = replace_channel::<DR>(out, vld1q_u8(r.as_ptr()));
        out = replace_channel::<DG>(out, vld1q_u8(g.as_ptr()));
        out = replace_channel::<DB>(out, vld1q_u8(b.as_ptr()));
        store_packed4(dst, x, out);
        x += 16;
    }
    while x < len {
        let offset = x * 4;
        let yy = i32::from(src[offset + SY]) << 16;
        let cbb = i32::from(src[offset + SCB]) - 128;
        let crr = i32::from(src[offset + SCR]) - 128;
        dst[offset + DR] = bt601_i32_to_u8(yy + 91_881 * crr);
        dst[offset + DG] = bt601_i32_to_u8(yy - 22_553 * cbb - 46_802 * crr);
        dst[offset + DB] = bt601_i32_to_u8(yy + 116_130 * cbb);
        dst[offset + 3] = src[offset + 3];
        x += 1;
    }
}
