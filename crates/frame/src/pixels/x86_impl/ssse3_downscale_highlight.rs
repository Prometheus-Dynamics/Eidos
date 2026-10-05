#[target_feature(enable = "ssse3")]
unsafe fn downscale_2x2_u8_row_ssse3(row0: &[u8], row1: &[u8], dst: &mut [u8]) {
    let len = dst.len().min(row0.len() / 2).min(row1.len() / 2);
    let simd_len = len & !15;
    let ones = _mm_set1_epi8(1);
    let mut x = 0usize;
    while x < simd_len {
        let src_offset = x * 2;
        let top0 = unsafe { _mm_loadu_si128(row0.as_ptr().add(src_offset) as *const __m128i) };
        let top1 = unsafe { _mm_loadu_si128(row0.as_ptr().add(src_offset + 16) as *const __m128i) };
        let bottom0 = unsafe { _mm_loadu_si128(row1.as_ptr().add(src_offset) as *const __m128i) };
        let bottom1 =
            unsafe { _mm_loadu_si128(row1.as_ptr().add(src_offset + 16) as *const __m128i) };
        let lo = _mm_srli_epi16::<2>(_mm_add_epi16(
            _mm_maddubs_epi16(top0, ones),
            _mm_maddubs_epi16(bottom0, ones),
        ));
        let hi = _mm_srli_epi16::<2>(_mm_add_epi16(
            _mm_maddubs_epi16(top1, ones),
            _mm_maddubs_epi16(bottom1, ones),
        ));
        let out = _mm_packus_epi16(lo, hi);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, out) };
        x += 16;
    }
    while x < len {
        let src_offset = x * 2;
        let sum = u16::from(row0[src_offset])
            + u16::from(row0[src_offset + 1])
            + u16::from(row1[src_offset])
            + u16::from(row1[src_offset + 1]);
        dst[x] = (sum >> 2) as u8;
        x += 1;
    }
}

#[target_feature(enable = "ssse3")]
pub(super) unsafe fn mask_highlight_replace_bpp4_ssse3<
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
    let simd_len = len & !3;
    let mask_shuffle = _mm_setr_epi8(0, 0, 0, -128, 1, 1, 1, -128, 2, 2, 2, -128, 3, 3, 3, -128);
    let zero = _mm_setzero_si128();
    let color = match (R, G, B) {
        (0, 1, 2) => _mm_setr_epi8(
            r as i8, g as i8, b as i8, 0, r as i8, g as i8, b as i8, 0, r as i8, g as i8, b as i8,
            0, r as i8, g as i8, b as i8, 0,
        ),
        (2, 1, 0) => _mm_setr_epi8(
            b as i8, g as i8, r as i8, 0, b as i8, g as i8, r as i8, 0, b as i8, g as i8, r as i8,
            0, b as i8, g as i8, r as i8, 0,
        ),
        _ => unreachable!(),
    };
    let mut x = 0usize;
    while x < simd_len {
        let byte_offset = x * 4;
        let current = unsafe { _mm_loadu_si128(row.as_ptr().add(byte_offset) as *const __m128i) };
        let mask4 = unsafe {
            _mm_cvtsi32_si128(core::ptr::read_unaligned(mask.as_ptr().add(x) as *const i32))
        };
        let lane_mask = _mm_shuffle_epi8(mask4, mask_shuffle);
        let lane_mask =
            _mm_andnot_si128(_mm_cmpeq_epi8(lane_mask, zero), _mm_cmpeq_epi8(zero, zero));
        let out = _mm_or_si128(
            _mm_and_si128(color, lane_mask),
            _mm_andnot_si128(lane_mask, current),
        );
        unsafe { _mm_storeu_si128(row.as_mut_ptr().add(byte_offset) as *mut __m128i, out) };
        x += 4;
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

#[target_feature(enable = "ssse3")]
pub(super) unsafe fn mask_highlight_average_bpp4_ssse3<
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
    let simd_len = len & !3;
    let mask_shuffle = _mm_setr_epi8(0, 0, 0, -128, 1, 1, 1, -128, 2, 2, 2, -128, 3, 3, 3, -128);
    let zero = _mm_setzero_si128();
    let color = match (R, G, B) {
        (0, 1, 2) => _mm_setr_epi8(
            r as i8, g as i8, b as i8, 0, r as i8, g as i8, b as i8, 0, r as i8, g as i8, b as i8,
            0, r as i8, g as i8, b as i8, 0,
        ),
        (2, 1, 0) => _mm_setr_epi8(
            b as i8, g as i8, r as i8, 0, b as i8, g as i8, r as i8, 0, b as i8, g as i8, r as i8,
            0, b as i8, g as i8, r as i8, 0,
        ),
        _ => unreachable!(),
    };
    let mut x = 0usize;
    while x < simd_len {
        let byte_offset = x * 4;
        let current = unsafe { _mm_loadu_si128(row.as_ptr().add(byte_offset) as *const __m128i) };
        let mask4 = unsafe {
            _mm_cvtsi32_si128(core::ptr::read_unaligned(mask.as_ptr().add(x) as *const i32))
        };
        let lane_mask = _mm_shuffle_epi8(mask4, mask_shuffle);
        let lane_mask =
            _mm_andnot_si128(_mm_cmpeq_epi8(lane_mask, zero), _mm_cmpeq_epi8(zero, zero));
        let lo = _mm_srli_epi16::<1>(_mm_add_epi16(
            _mm_unpacklo_epi8(current, zero),
            _mm_unpacklo_epi8(color, zero),
        ));
        let hi = _mm_srli_epi16::<1>(_mm_add_epi16(
            _mm_unpackhi_epi8(current, zero),
            _mm_unpackhi_epi8(color, zero),
        ));
        let averaged = _mm_packus_epi16(lo, hi);
        let out = _mm_or_si128(
            _mm_and_si128(averaged, lane_mask),
            _mm_andnot_si128(lane_mask, current),
        );
        unsafe { _mm_storeu_si128(row.as_mut_ptr().add(byte_offset) as *mut __m128i, out) };
        x += 4;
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

#[target_feature(enable = "ssse3")]
pub(super) unsafe fn mask_highlight_additive_bpp4_ssse3<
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
    let simd_len = len & !3;
    let mask_shuffle = _mm_setr_epi8(0, 0, 0, -128, 1, 1, 1, -128, 2, 2, 2, -128, 3, 3, 3, -128);
    let zero = _mm_setzero_si128();
    let color = match (R, G, B) {
        (0, 1, 2) => _mm_setr_epi8(
            r as i8, g as i8, b as i8, 0, r as i8, g as i8, b as i8, 0, r as i8, g as i8, b as i8,
            0, r as i8, g as i8, b as i8, 0,
        ),
        (2, 1, 0) => _mm_setr_epi8(
            b as i8, g as i8, r as i8, 0, b as i8, g as i8, r as i8, 0, b as i8, g as i8, r as i8,
            0, b as i8, g as i8, r as i8, 0,
        ),
        _ => unreachable!(),
    };
    let mut x = 0usize;
    while x < simd_len {
        let byte_offset = x * 4;
        let current = unsafe { _mm_loadu_si128(row.as_ptr().add(byte_offset) as *const __m128i) };
        let mask4 = unsafe {
            _mm_cvtsi32_si128(core::ptr::read_unaligned(mask.as_ptr().add(x) as *const i32))
        };
        let lane_mask = _mm_shuffle_epi8(mask4, mask_shuffle);
        let lane_mask =
            _mm_andnot_si128(_mm_cmpeq_epi8(lane_mask, zero), _mm_cmpeq_epi8(zero, zero));
        let added = _mm_adds_epu8(current, color);
        let out = _mm_or_si128(
            _mm_and_si128(added, lane_mask),
            _mm_andnot_si128(lane_mask, current),
        );
        unsafe { _mm_storeu_si128(row.as_mut_ptr().add(byte_offset) as *mut __m128i, out) };
        x += 4;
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

#[target_feature(enable = "ssse3")]
unsafe fn mask_apply_rgba_replace_bpp4_ssse3<
    const R: usize,
    const G: usize,
    const B: usize,
    const A: usize,
>(
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    color: Rgba8,
) {
    let len = width.min(mask.len()).min(row.len() / 4);
    let simd_len = len & !3;
    let mask_shuffle = _mm_setr_epi8(0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3);
    let zero = _mm_setzero_si128();
    let packed = match (R, G, B, A) {
        (0, 1, 2, 3) => _mm_setr_epi8(
            color.r as i8,
            color.g as i8,
            color.b as i8,
            color.a as i8,
            color.r as i8,
            color.g as i8,
            color.b as i8,
            color.a as i8,
            color.r as i8,
            color.g as i8,
            color.b as i8,
            color.a as i8,
            color.r as i8,
            color.g as i8,
            color.b as i8,
            color.a as i8,
        ),
        (2, 1, 0, 3) => _mm_setr_epi8(
            color.b as i8,
            color.g as i8,
            color.r as i8,
            color.a as i8,
            color.b as i8,
            color.g as i8,
            color.r as i8,
            color.a as i8,
            color.b as i8,
            color.g as i8,
            color.r as i8,
            color.a as i8,
            color.b as i8,
            color.g as i8,
            color.r as i8,
            color.a as i8,
        ),
        _ => unreachable!(),
    };
    let mut x = 0usize;
    while x < simd_len {
        let byte_offset = x * 4;
        let current = unsafe { _mm_loadu_si128(row.as_ptr().add(byte_offset) as *const __m128i) };
        let mask4 = unsafe {
            _mm_cvtsi32_si128(core::ptr::read_unaligned(mask.as_ptr().add(x) as *const i32))
        };
        let lane_mask = _mm_shuffle_epi8(mask4, mask_shuffle);
        let lane_mask =
            _mm_andnot_si128(_mm_cmpeq_epi8(lane_mask, zero), _mm_cmpeq_epi8(zero, zero));
        let out = _mm_or_si128(
            _mm_and_si128(packed, lane_mask),
            _mm_andnot_si128(lane_mask, current),
        );
        unsafe { _mm_storeu_si128(row.as_mut_ptr().add(byte_offset) as *mut __m128i, out) };
        x += 4;
    }
    while x < len {
        if mask[x] != 0 {
            let offset = x * 4;
            row[offset + R] = color.r;
            row[offset + G] = color.g;
            row[offset + B] = color.b;
            row[offset + A] = color.a;
        }
        x += 1;
    }
}

#[target_feature(enable = "ssse3")]
unsafe fn source_over_packed4_row_ssse3(width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    let simd_len = len & !3;
    let alpha_shuffle = _mm_setr_epi8(
        3, 3, 3, -128, 7, 7, 7, -128, 11, 11, 11, -128, 15, 15, 15, -128,
    );
    let alpha_mask = _mm_setr_epi8(0, 0, 0, -1, 0, 0, 0, -1, 0, 0, 0, -1, 0, 0, 0, -1);
    let alpha_fill = _mm_setr_epi8(0, 0, 0, -1, 0, 0, 0, -1, 0, 0, 0, -1, 0, 0, 0, -1);
    let zero = _mm_setzero_si128();
    let bias = _mm_set1_epi16(127);
    let max_alpha = _mm_set1_epi16(255);
    let mut x = 0usize;
    while x < simd_len {
        let offset = x * 4;
        let src_px = unsafe { _mm_loadu_si128(src.as_ptr().add(offset) as *const __m128i) };
        let dst_px = unsafe { _mm_loadu_si128(dst.as_ptr().add(offset) as *const __m128i) };
        let alpha_bytes = _mm_shuffle_epi8(src_px, alpha_shuffle);
        let src_lo = _mm_unpacklo_epi8(src_px, zero);
        let src_hi = _mm_unpackhi_epi8(src_px, zero);
        let dst_lo = _mm_unpacklo_epi8(dst_px, zero);
        let dst_hi = _mm_unpackhi_epi8(dst_px, zero);
        let alpha_lo = _mm_unpacklo_epi8(alpha_bytes, zero);
        let alpha_hi = _mm_unpackhi_epi8(alpha_bytes, zero);
        let inv_lo = _mm_sub_epi16(max_alpha, alpha_lo);
        let inv_hi = _mm_sub_epi16(max_alpha, alpha_hi);
        let blended_lo = unsafe {
            div255_u16(_mm_add_epi16(
                _mm_add_epi16(
                    _mm_mullo_epi16(src_lo, alpha_lo),
                    _mm_mullo_epi16(dst_lo, inv_lo),
                ),
                bias,
            ))
        };
        let blended_hi = unsafe {
            div255_u16(_mm_add_epi16(
                _mm_add_epi16(
                    _mm_mullo_epi16(src_hi, alpha_hi),
                    _mm_mullo_epi16(dst_hi, inv_hi),
                ),
                bias,
            ))
        };
        let blended = _mm_packus_epi16(blended_lo, blended_hi);
        let out = _mm_or_si128(_mm_andnot_si128(alpha_mask, blended), alpha_fill);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(offset) as *mut __m128i, out) };
        x += 4;
    }
    while x < len {
        let offset = x * 4;
        let alpha = u16::from(src[offset + 3]);
        let inv = 255u16.saturating_sub(alpha);
        dst[offset] =
            (((u16::from(src[offset]) * alpha) + (u16::from(dst[offset]) * inv) + 127) / 255) as u8;
        dst[offset + 1] =
            (((u16::from(src[offset + 1]) * alpha) + (u16::from(dst[offset + 1]) * inv) + 127)
                / 255) as u8;
        dst[offset + 2] =
            (((u16::from(src[offset + 2]) * alpha) + (u16::from(dst[offset + 2]) * inv) + 127)
                / 255) as u8;
        dst[offset + 3] = 255;
        x += 1;
    }
}

#[target_feature(enable = "ssse3")]
unsafe fn additive_packed4_row_ssse3(width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    let simd_len = len & !3;
    let alpha_shuffle = _mm_setr_epi8(
        3, 3, 3, -128, 7, 7, 7, -128, 11, 11, 11, -128, 15, 15, 15, -128,
    );
    let alpha_mask = _mm_setr_epi8(0, 0, 0, -1, 0, 0, 0, -1, 0, 0, 0, -1, 0, 0, 0, -1);
    let alpha_fill = _mm_setr_epi8(0, 0, 0, -1, 0, 0, 0, -1, 0, 0, 0, -1, 0, 0, 0, -1);
    let zero = _mm_setzero_si128();
    let bias = _mm_set1_epi16(127);
    let mut x = 0usize;
    while x < simd_len {
        let offset = x * 4;
        let src_px = unsafe { _mm_loadu_si128(src.as_ptr().add(offset) as *const __m128i) };
        let dst_px = unsafe { _mm_loadu_si128(dst.as_ptr().add(offset) as *const __m128i) };
        let alpha_bytes = _mm_shuffle_epi8(src_px, alpha_shuffle);
        let src_lo = _mm_unpacklo_epi8(src_px, zero);
        let src_hi = _mm_unpackhi_epi8(src_px, zero);
        let alpha_lo = _mm_unpacklo_epi8(alpha_bytes, zero);
        let alpha_hi = _mm_unpackhi_epi8(alpha_bytes, zero);
        let add_lo = unsafe { div255_u16(_mm_add_epi16(_mm_mullo_epi16(src_lo, alpha_lo), bias)) };
        let add_hi = unsafe { div255_u16(_mm_add_epi16(_mm_mullo_epi16(src_hi, alpha_hi), bias)) };
        let add = _mm_packus_epi16(add_lo, add_hi);
        let added = _mm_adds_epu8(dst_px, add);
        let out = _mm_or_si128(_mm_andnot_si128(alpha_mask, added), alpha_fill);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(offset) as *mut __m128i, out) };
        x += 4;
    }
    while x < len {
        let offset = x * 4;
        let alpha = u16::from(src[offset + 3]);
        dst[offset] =
            dst[offset].saturating_add(((u16::from(src[offset]) * alpha + 127) / 255) as u8);
        dst[offset + 1] = dst[offset + 1]
            .saturating_add(((u16::from(src[offset + 1]) * alpha + 127) / 255) as u8);
        dst[offset + 2] = dst[offset + 2]
            .saturating_add(((u16::from(src[offset + 2]) * alpha + 127) / 255) as u8);
        dst[offset + 3] = 255;
        x += 1;
    }
}

#[target_feature(enable = "sse2")]
unsafe fn div255_u16(value: __m128i) -> __m128i {
    let value = _mm_add_epi16(value, _mm_set1_epi16(1));
    let value = _mm_add_epi16(value, _mm_srli_epi16(value, 8));
    _mm_srli_epi16(value, 8)
}

#[target_feature(enable = "sse2")]
unsafe fn horizontal_3tap_luma_row_u16_sse2(data: &[u8], out: &mut [u16]) {
    let len = data.len().min(out.len());
    if len == 0 {
        return;
    }
    out[0] = 3 * u16::from(data[0]) + u16::from(data[len.min(2) - 1]);
    let zero = _mm_setzero_si128();
    let mut x = 1usize;
    while x + 16 <= len.saturating_sub(1) {
        let left = unsafe { _mm_loadu_si128(data.as_ptr().add(x - 1) as *const __m128i) };
        let center = unsafe { _mm_loadu_si128(data.as_ptr().add(x) as *const __m128i) };
        let right = unsafe { _mm_loadu_si128(data.as_ptr().add(x + 1) as *const __m128i) };
        let lo = _mm_add_epi16(
            _mm_add_epi16(
                _mm_unpacklo_epi8(left, zero),
                _mm_unpacklo_epi8(right, zero),
            ),
            _mm_add_epi16(
                _mm_unpacklo_epi8(center, zero),
                _mm_unpacklo_epi8(center, zero),
            ),
        );
        let hi = _mm_add_epi16(
            _mm_add_epi16(
                _mm_unpackhi_epi8(left, zero),
                _mm_unpackhi_epi8(right, zero),
            ),
            _mm_add_epi16(
                _mm_unpackhi_epi8(center, zero),
                _mm_unpackhi_epi8(center, zero),
            ),
        );
        unsafe {
            _mm_storeu_si128(out.as_mut_ptr().add(x) as *mut __m128i, lo);
            _mm_storeu_si128(out.as_mut_ptr().add(x + 8) as *mut __m128i, hi);
        }
        x += 16;
    }
    while x < len.saturating_sub(1) {
        out[x] = u16::from(data[x - 1]) + 2 * u16::from(data[x]) + u16::from(data[x + 1]);
        x += 1;
    }
    if len > 1 {
        out[len - 1] = u16::from(data[len - 2]) + 3 * u16::from(data[len - 1]);
    }
}

#[target_feature(enable = "sse2")]
unsafe fn horizontal_3tap_luma_row_u32_sse2(data: &[u8], out: &mut [u32]) {
    let len = data.len().min(out.len());
    if len == 0 {
        return;
    }
    out[0] = 3 * u32::from(data[0]) + u32::from(data[len.min(2) - 1]);
    let zero = _mm_setzero_si128();
    let mut x = 1usize;
    while x + 16 <= len.saturating_sub(1) {
        let left = unsafe { _mm_loadu_si128(data.as_ptr().add(x - 1) as *const __m128i) };
        let center = unsafe { _mm_loadu_si128(data.as_ptr().add(x) as *const __m128i) };
        let right = unsafe { _mm_loadu_si128(data.as_ptr().add(x + 1) as *const __m128i) };
        let lo = _mm_add_epi16(
            _mm_add_epi16(
                _mm_unpacklo_epi8(left, zero),
                _mm_unpacklo_epi8(right, zero),
            ),
            _mm_add_epi16(
                _mm_unpacklo_epi8(center, zero),
                _mm_unpacklo_epi8(center, zero),
            ),
        );
        let hi = _mm_add_epi16(
            _mm_add_epi16(
                _mm_unpackhi_epi8(left, zero),
                _mm_unpackhi_epi8(right, zero),
            ),
            _mm_add_epi16(
                _mm_unpackhi_epi8(center, zero),
                _mm_unpackhi_epi8(center, zero),
            ),
        );
        unsafe {
            _mm_storeu_si128(
                out.as_mut_ptr().add(x) as *mut __m128i,
                _mm_unpacklo_epi16(lo, zero),
            );
            _mm_storeu_si128(
                out.as_mut_ptr().add(x + 4) as *mut __m128i,
                _mm_unpackhi_epi16(lo, zero),
            );
            _mm_storeu_si128(
                out.as_mut_ptr().add(x + 8) as *mut __m128i,
                _mm_unpacklo_epi16(hi, zero),
            );
            _mm_storeu_si128(
                out.as_mut_ptr().add(x + 12) as *mut __m128i,
                _mm_unpackhi_epi16(hi, zero),
            );
        }
        x += 16;
    }
    while x < len.saturating_sub(1) {
        out[x] = u32::from(data[x - 1]) + 2 * u32::from(data[x]) + u32::from(data[x + 1]);
        x += 1;
    }
    if len > 1 {
        out[len - 1] = u32::from(data[len - 2]) + 3 * u32::from(data[len - 1]);
    }
}

#[target_feature(enable = "sse2")]
unsafe fn sum_abs_diff_native_row_sse2(prev: &[u8], current: &[u8]) -> u64 {
    let len = prev.len().min(current.len());
    let simd_len = len & !15;
    let zero = _mm_setzero_si128();
    let mut acc = zero;
    let mut x = 0usize;
    while x < simd_len {
        let prev = unsafe { _mm_loadu_si128(prev.as_ptr().add(x) as *const __m128i) };
        let current = unsafe { _mm_loadu_si128(current.as_ptr().add(x) as *const __m128i) };
        acc = _mm_add_epi64(acc, _mm_sad_epu8(current, prev));
        x += 16;
    }

    let mut lanes = [0u64; 2];
    unsafe { _mm_storeu_si128(lanes.as_mut_ptr() as *mut __m128i, acc) };
    let mut sum = lanes[0].saturating_add(lanes[1]);
    while x < len {
        sum += u64::from(current[x].abs_diff(prev[x]));
        x += 1;
    }
    sum
}

#[target_feature(enable = "ssse3")]
unsafe fn sum_abs_diff_luma_strided2_row_ssse3(width: usize, prev: &[u8], current: &[u8]) -> u64 {
    let len = width.min(prev.len() / 2).min(current.len() / 2);
    let simd_len = len & !15;
    let even_bytes = _mm_setr_epi8(
        0, 2, 4, 6, 8, 10, 12, 14, -128, -128, -128, -128, -128, -128, -128, -128,
    );
    let zero = _mm_setzero_si128();
    let mut acc = zero;
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 2;
        let pa = unsafe { _mm_loadu_si128(prev.as_ptr().add(base) as *const __m128i) };
        let pb = unsafe { _mm_loadu_si128(prev.as_ptr().add(base + 16) as *const __m128i) };
        let ca = unsafe { _mm_loadu_si128(current.as_ptr().add(base) as *const __m128i) };
        let cb = unsafe { _mm_loadu_si128(current.as_ptr().add(base + 16) as *const __m128i) };
        let prev_luma = _mm_or_si128(
            _mm_shuffle_epi8(pa, even_bytes),
            _mm_slli_si128::<8>(_mm_shuffle_epi8(pb, even_bytes)),
        );
        let current_luma = _mm_or_si128(
            _mm_shuffle_epi8(ca, even_bytes),
            _mm_slli_si128::<8>(_mm_shuffle_epi8(cb, even_bytes)),
        );
        acc = _mm_add_epi64(acc, _mm_sad_epu8(current_luma, prev_luma));
        x += 16;
    }
    let mut lanes = [0u64; 2];
    unsafe { _mm_storeu_si128(lanes.as_mut_ptr() as *mut __m128i, acc) };
    let mut sum = lanes[0].saturating_add(lanes[1]);
    while x < len {
        let offset = x * 2;
        sum += u64::from(current[offset].abs_diff(prev[offset]));
        x += 1;
    }
    sum
}

#[target_feature(enable = "ssse3")]
unsafe fn sum_abs_diff_packed_luma_row_bpp3_ssse3<const R: i8, const G: i8, const B: i8>(
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> u64 {
    let len = width.min(prev.len() / 3).min(current.len() / 3);
    let simd_len = len & !15;
    let zero = _mm_setzero_si128();
    let mut acc = zero;
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 3;
        let pa = unsafe { _mm_loadu_si128(prev.as_ptr().add(base) as *const __m128i) };
        let pb = unsafe { _mm_loadu_si128(prev.as_ptr().add(base + 16) as *const __m128i) };
        let pc = unsafe { _mm_loadu_si128(prev.as_ptr().add(base + 32) as *const __m128i) };
        let ca = unsafe { _mm_loadu_si128(current.as_ptr().add(base) as *const __m128i) };
        let cb = unsafe { _mm_loadu_si128(current.as_ptr().add(base + 16) as *const __m128i) };
        let cc = unsafe { _mm_loadu_si128(current.as_ptr().add(base + 32) as *const __m128i) };
        let prev_luma = luma_16_u8(
            gather_bpp3_channel::<R>(pa, pb, pc),
            gather_bpp3_channel::<G>(pa, pb, pc),
            gather_bpp3_channel::<B>(pa, pb, pc),
        );
        let current_luma = luma_16_u8(
            gather_bpp3_channel::<R>(ca, cb, cc),
            gather_bpp3_channel::<G>(ca, cb, cc),
            gather_bpp3_channel::<B>(ca, cb, cc),
        );
        acc = _mm_add_epi64(acc, _mm_sad_epu8(current_luma, prev_luma));
        x += 16;
    }
    let mut lanes = [0u64; 2];
    unsafe { _mm_storeu_si128(lanes.as_mut_ptr() as *mut __m128i, acc) };
    let mut sum = lanes[0].saturating_add(lanes[1]);
    while x < len {
        let base = x * 3;
        let prev_luma = scalar_packed_luma::<R, G, B>(prev, base);
        let current_luma = scalar_packed_luma::<R, G, B>(current, base);
        sum += u64::from(current_luma.abs_diff(prev_luma));
        x += 1;
    }
    sum
}

#[target_feature(enable = "ssse3")]
unsafe fn sum_abs_diff_packed_luma_row_bpp4_ssse3<const R: i8, const G: i8, const B: i8>(
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> u64 {
    let len = width.min(prev.len() / 4).min(current.len() / 4);
    let simd_len = len & !15;
    let zero = _mm_setzero_si128();
    let mut acc = zero;
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 4;
        let pa = unsafe { _mm_loadu_si128(prev.as_ptr().add(base) as *const __m128i) };
        let pb = unsafe { _mm_loadu_si128(prev.as_ptr().add(base + 16) as *const __m128i) };
        let pc = unsafe { _mm_loadu_si128(prev.as_ptr().add(base + 32) as *const __m128i) };
        let pd = unsafe { _mm_loadu_si128(prev.as_ptr().add(base + 48) as *const __m128i) };
        let ca = unsafe { _mm_loadu_si128(current.as_ptr().add(base) as *const __m128i) };
        let cb = unsafe { _mm_loadu_si128(current.as_ptr().add(base + 16) as *const __m128i) };
        let cc = unsafe { _mm_loadu_si128(current.as_ptr().add(base + 32) as *const __m128i) };
        let cd = unsafe { _mm_loadu_si128(current.as_ptr().add(base + 48) as *const __m128i) };
        let prev_luma = luma_16_u8(
            gather_bpp4_channel::<R>(pa, pb, pc, pd),
            gather_bpp4_channel::<G>(pa, pb, pc, pd),
            gather_bpp4_channel::<B>(pa, pb, pc, pd),
        );
        let current_luma = luma_16_u8(
            gather_bpp4_channel::<R>(ca, cb, cc, cd),
            gather_bpp4_channel::<G>(ca, cb, cc, cd),
            gather_bpp4_channel::<B>(ca, cb, cc, cd),
        );
        acc = _mm_add_epi64(acc, _mm_sad_epu8(current_luma, prev_luma));
        x += 16;
    }
    let mut lanes = [0u64; 2];
    unsafe { _mm_storeu_si128(lanes.as_mut_ptr() as *mut __m128i, acc) };
    let mut sum = lanes[0].saturating_add(lanes[1]);
    while x < len {
        let base = x * 4;
        let prev_luma = scalar_packed_luma::<R, G, B>(prev, base);
        let current_luma = scalar_packed_luma::<R, G, B>(current, base);
        sum += u64::from(current_luma.abs_diff(prev_luma));
        x += 1;
    }
    sum
}

#[target_feature(enable = "avx2")]
unsafe fn sum_abs_diff_packed_luma_row_bpp4_avx2<const R: i8, const G: i8, const B: i8>(
    width: usize,
    prev: &[u8],
    current: &[u8],
) -> u64 {
    let len = width.min(prev.len() / 4).min(current.len() / 4);
    let simd_len = len & !7;
    let zero128 = _mm_setzero_si128();
    let zero256 = _mm256_setzero_si256();
    let mut acc = zero128;
    let mut x = 0usize;
    while x < simd_len {
        let base = x * 4;
        let prev_pixels = unsafe { _mm256_loadu_si256(prev.as_ptr().add(base) as *const __m256i) };
        let current_pixels =
            unsafe { _mm256_loadu_si256(current.as_ptr().add(base) as *const __m256i) };
        let prev_sums = _mm256_srli_epi16::<8>(luma_sum_8_packed4_u16::<R, G, B>(prev_pixels));
        let current_sums =
            _mm256_srli_epi16::<8>(luma_sum_8_packed4_u16::<R, G, B>(current_pixels));
        let prev_luma = _mm256_packus_epi16(prev_sums, zero256);
        let current_luma = _mm256_packus_epi16(current_sums, zero256);
        let prev_luma = _mm256_castsi256_si128(_mm256_permute4x64_epi64::<0xd8>(prev_luma));
        let current_luma = _mm256_castsi256_si128(_mm256_permute4x64_epi64::<0xd8>(current_luma));
        acc = _mm_add_epi64(acc, _mm_sad_epu8(current_luma, prev_luma));
        x += 8;
    }
    let mut lanes = [0u64; 2];
    unsafe { _mm_storeu_si128(lanes.as_mut_ptr() as *mut __m128i, acc) };
    let mut sum = lanes[0].saturating_add(lanes[1]);
    while x < len {
        let base = x * 4;
        let prev_luma = scalar_packed_luma::<R, G, B>(prev, base);
        let current_luma = scalar_packed_luma::<R, G, B>(current, base);
        sum += u64::from(current_luma.abs_diff(prev_luma));
        x += 1;
    }
    sum
}

#[target_feature(enable = "ssse3")]
unsafe fn abs_diff_packed_luma_row_bpp3_ssse3<const R: i8, const G: i8, const B: i8>(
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
        let base = x * 3;
        let pa = unsafe { _mm_loadu_si128(prev.as_ptr().add(base) as *const __m128i) };
        let pb = unsafe { _mm_loadu_si128(prev.as_ptr().add(base + 16) as *const __m128i) };
        let pc = unsafe { _mm_loadu_si128(prev.as_ptr().add(base + 32) as *const __m128i) };
        let ca = unsafe { _mm_loadu_si128(current.as_ptr().add(base) as *const __m128i) };
        let cb = unsafe { _mm_loadu_si128(current.as_ptr().add(base + 16) as *const __m128i) };
        let cc = unsafe { _mm_loadu_si128(current.as_ptr().add(base + 32) as *const __m128i) };
        let prev_luma = luma_16_u8(
            gather_bpp3_channel::<R>(pa, pb, pc),
            gather_bpp3_channel::<G>(pa, pb, pc),
            gather_bpp3_channel::<B>(pa, pb, pc),
        );
        let current_luma = luma_16_u8(
            gather_bpp3_channel::<R>(ca, cb, cc),
            gather_bpp3_channel::<G>(ca, cb, cc),
            gather_bpp3_channel::<B>(ca, cb, cc),
        );
        let delta = _mm_or_si128(
            _mm_subs_epu8(current_luma, prev_luma),
            _mm_subs_epu8(prev_luma, current_luma),
        );
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, delta) };
        x += 16;
    }
    while x < len {
        let base = x * 3;
        let prev_luma = scalar_packed_luma::<R, G, B>(prev, base);
        let current_luma = scalar_packed_luma::<R, G, B>(current, base);
        dst[x] = current_luma.abs_diff(prev_luma);
        x += 1;
    }
}
