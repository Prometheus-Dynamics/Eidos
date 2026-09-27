pub(super) fn ycbcr_to_rgb_packed_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    if !has_ssse3() || !has_sse41() {
        return false;
    }
    match (src_channels, dst_channels) {
        (PackedChannels::Rgba, PackedChannels::Rgba) => unsafe {
            ycbcr_to_rgb_bpp4_sse41::<0, 1, 2, 0, 1, 2>(width, src, dst);
            true
        },
        (PackedChannels::Rgba, PackedChannels::Bgra) => unsafe {
            ycbcr_to_rgb_bpp4_sse41::<0, 1, 2, 2, 1, 0>(width, src, dst);
            true
        },
        (PackedChannels::Bgra, PackedChannels::Rgba) => unsafe {
            ycbcr_to_rgb_bpp4_sse41::<2, 1, 0, 0, 1, 2>(width, src, dst);
            true
        },
        (PackedChannels::Bgra, PackedChannels::Bgra) => unsafe {
            ycbcr_to_rgb_bpp4_sse41::<2, 1, 0, 2, 1, 0>(width, src, dst);
            true
        },
        _ => false,
    }
}

pub(super) fn downscale_2x2_u8_row(row0: &[u8], row1: &[u8], dst: &mut [u8]) -> bool {
    if !has_ssse3() {
        return false;
    }
    unsafe { downscale_2x2_u8_row_ssse3(row0, row1, dst) };
    true
}

pub(super) fn mask_highlight_replace_packed_row(
    channels: PackedChannels,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) -> bool {
    if !has_ssse3() {
        return false;
    }
    match channels {
        PackedChannels::Rgba => {
            unsafe { mask_highlight_replace_bpp4_ssse3::<0, 1, 2>(width, mask, row, r, g, b) };
            true
        }
        PackedChannels::Bgra => {
            unsafe { mask_highlight_replace_bpp4_ssse3::<2, 1, 0>(width, mask, row, r, g, b) };
            true
        }
        PackedChannels::Rgb | PackedChannels::Bgr => false,
    }
}

pub(super) fn mask_highlight_average_packed_row(
    channels: PackedChannels,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) -> bool {
    if !has_ssse3() {
        return false;
    }
    match channels {
        PackedChannels::Rgba => {
            unsafe { mask_highlight_average_bpp4_ssse3::<0, 1, 2>(width, mask, row, r, g, b) };
            true
        }
        PackedChannels::Bgra => {
            unsafe { mask_highlight_average_bpp4_ssse3::<2, 1, 0>(width, mask, row, r, g, b) };
            true
        }
        PackedChannels::Rgb | PackedChannels::Bgr => false,
    }
}

pub(super) fn mask_highlight_additive_packed_row(
    channels: PackedChannels,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    r: u8,
    g: u8,
    b: u8,
) -> bool {
    if !has_ssse3() {
        return false;
    }
    match channels {
        PackedChannels::Rgba => {
            unsafe { mask_highlight_additive_bpp4_ssse3::<0, 1, 2>(width, mask, row, r, g, b) };
            true
        }
        PackedChannels::Bgra => {
            unsafe { mask_highlight_additive_bpp4_ssse3::<2, 1, 0>(width, mask, row, r, g, b) };
            true
        }
        PackedChannels::Rgb | PackedChannels::Bgr => false,
    }
}

pub(super) fn mask_apply_rgba_replace_packed_row(
    channels: PackedChannels,
    width: usize,
    mask: &[u8],
    row: &mut [u8],
    color: Rgba8,
) -> bool {
    if !has_ssse3() {
        return false;
    }
    match channels {
        PackedChannels::Rgba => {
            unsafe { mask_apply_rgba_replace_bpp4_ssse3::<0, 1, 2, 3>(width, mask, row, color) };
            true
        }
        PackedChannels::Bgra => {
            unsafe { mask_apply_rgba_replace_bpp4_ssse3::<2, 1, 0, 3>(width, mask, row, color) };
            true
        }
        PackedChannels::Rgb | PackedChannels::Bgr => false,
    }
}

pub(super) fn source_over_packed4_row(width: usize, src: &[u8], dst: &mut [u8]) -> bool {
    if !has_ssse3() {
        return false;
    }
    unsafe { source_over_packed4_row_ssse3(width, src, dst) };
    true
}

pub(super) fn additive_packed4_row(width: usize, src: &[u8], dst: &mut [u8]) -> bool {
    if !has_ssse3() {
        return false;
    }
    unsafe { additive_packed4_row_ssse3(width, src, dst) };
    true
}

pub(super) fn median_3x3_u8_clamp_row(
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    width: usize,
    dst: &mut [u8],
) -> usize {
    if !has_sse2() {
        return 1;
    }
    unsafe { median_3x3_u8_clamp_row_sse2(row0, row1, row2, width, dst) }
}

#[target_feature(enable = "avx2")]
unsafe fn gradient_3x3_magnitude_u8_clamp_row_avx2(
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
    let zero = _mm256_setzero_si256();
    let mut x = 1usize;
    while x + 16 < len {
        let tl = unsafe { load_u8x16_as_i16_avx2(row0.as_ptr().add(x - 1)) };
        let tc = unsafe { load_u8x16_as_i16_avx2(row0.as_ptr().add(x)) };
        let tr = unsafe { load_u8x16_as_i16_avx2(row0.as_ptr().add(x + 1)) };
        let ml = unsafe { load_u8x16_as_i16_avx2(row1.as_ptr().add(x - 1)) };
        let mr = unsafe { load_u8x16_as_i16_avx2(row1.as_ptr().add(x + 1)) };
        let bl = unsafe { load_u8x16_as_i16_avx2(row2.as_ptr().add(x - 1)) };
        let bc = unsafe { load_u8x16_as_i16_avx2(row2.as_ptr().add(x)) };
        let br = unsafe { load_u8x16_as_i16_avx2(row2.as_ptr().add(x + 1)) };
        let (gx, gy) = match mode {
            Gradient3x3MagnitudeMode::Sobel => {
                let right = _mm256_add_epi16(_mm256_add_epi16(tr, br), _mm256_add_epi16(mr, mr));
                let left = _mm256_add_epi16(_mm256_add_epi16(tl, bl), _mm256_add_epi16(ml, ml));
                let bottom =
                    _mm256_add_epi16(_mm256_add_epi16(bl, br), _mm256_add_epi16(bc, bc));
                let top = _mm256_add_epi16(_mm256_add_epi16(tl, tr), _mm256_add_epi16(tc, tc));
                (
                    _mm256_sub_epi16(right, left),
                    _mm256_sub_epi16(bottom, top),
                )
            }
            Gradient3x3MagnitudeMode::Prewitt => {
                let right = _mm256_add_epi16(_mm256_add_epi16(tr, mr), br);
                let left = _mm256_add_epi16(_mm256_add_epi16(tl, ml), bl);
                let bottom = _mm256_add_epi16(_mm256_add_epi16(bl, bc), br);
                let top = _mm256_add_epi16(_mm256_add_epi16(tl, tc), tr);
                (
                    _mm256_sub_epi16(right, left),
                    _mm256_sub_epi16(bottom, top),
                )
            }
            Gradient3x3MagnitudeMode::Scharr => {
                let three = _mm256_set1_epi16(3);
                let ten = _mm256_set1_epi16(10);
                let right = _mm256_add_epi16(
                    _mm256_add_epi16(
                        _mm256_mullo_epi16(tr, three),
                        _mm256_mullo_epi16(br, three),
                    ),
                    _mm256_mullo_epi16(mr, ten),
                );
                let left = _mm256_add_epi16(
                    _mm256_add_epi16(
                        _mm256_mullo_epi16(tl, three),
                        _mm256_mullo_epi16(bl, three),
                    ),
                    _mm256_mullo_epi16(ml, ten),
                );
                let bottom = _mm256_add_epi16(
                    _mm256_add_epi16(
                        _mm256_mullo_epi16(bl, three),
                        _mm256_mullo_epi16(br, three),
                    ),
                    _mm256_mullo_epi16(bc, ten),
                );
                let top = _mm256_add_epi16(
                    _mm256_add_epi16(
                        _mm256_mullo_epi16(tl, three),
                        _mm256_mullo_epi16(tr, three),
                    ),
                    _mm256_mullo_epi16(tc, ten),
                );
                (
                    _mm256_sub_epi16(right, left),
                    _mm256_sub_epi16(bottom, top),
                )
            }
        };
        let sum = _mm256_add_epi16(_mm256_abs_epi16(gx), _mm256_abs_epi16(gy));
        let scaled = match mode {
            Gradient3x3MagnitudeMode::Sobel => _mm256_srli_epi16(sum, 2),
            Gradient3x3MagnitudeMode::Prewitt => {
                _mm256_mulhi_epu16(sum, _mm256_set1_epi16(21_846))
            }
            Gradient3x3MagnitudeMode::Scharr => _mm256_srli_epi16(sum, 4),
        };
        let packed = _mm256_packus_epi16(scaled, zero);
        let ordered = _mm256_permute4x64_epi64::<0xd8>(packed);
        unsafe {
            _mm_storeu_si128(
                dst.as_mut_ptr().add(x) as *mut __m128i,
                _mm256_castsi256_si128(ordered),
            );
        }
        x += 16;
    }
    x
}

#[target_feature(enable = "avx2")]
unsafe fn load_u8x16_as_i16_avx2(ptr: *const u8) -> __m256i {
    _mm256_cvtepu8_epi16(unsafe { _mm_loadu_si128(ptr as *const __m128i) })
}

pub(super) fn first_nonzero_u8(values: &[u8]) -> Option<usize> {
    if !has_sse2() {
        return super::first_nonzero_u8_scalar(values);
    }
    unsafe { first_nonzero_u8_sse2(values) }
}

pub(super) fn last_nonzero_u8(values: &[u8]) -> Option<usize> {
    if !has_sse2() {
        return super::last_nonzero_u8_scalar(values);
    }
    unsafe { last_nonzero_u8_sse2(values) }
}

pub(super) fn slice_has_nonzero_u8(values: &[u8]) -> bool {
    if !has_sse2() {
        return super::slice_has_nonzero_u8_scalar(values);
    }
    unsafe { slice_has_nonzero_u8_sse2(values) }
}

pub(super) fn slice_has_zero_u8(values: &[u8]) -> bool {
    if !has_sse2() {
        return super::slice_has_zero_u8_scalar(values);
    }
    unsafe { slice_has_zero_u8_sse2(values) }
}

#[inline]
fn has_sse2() -> bool {
    eidos_core::detected_x86_features().supports(X86Feature::Sse2)
}

#[inline]
fn has_ssse3() -> bool {
    eidos_core::detected_x86_features().supports(X86Feature::Ssse3)
}

#[inline]
fn has_sse41() -> bool {
    eidos_core::detected_x86_features().supports(X86Feature::Sse41)
}

#[inline]
fn has_avx2() -> bool {
    eidos_core::detected_x86_features().supports(X86Feature::Avx2)
}

#[target_feature(enable = "sse2")]
unsafe fn first_nonzero_u8_sse2(values: &[u8]) -> Option<usize> {
    let zero = _mm_setzero_si128();
    let mut index = 0usize;
    while index + 16 <= values.len() {
        let chunk = unsafe { _mm_loadu_si128(values.as_ptr().add(index) as *const __m128i) };
        let zero_mask = _mm_movemask_epi8(_mm_cmpeq_epi8(chunk, zero)) as u32;
        let nonzero_mask = !zero_mask & 0xffff;
        if nonzero_mask != 0 {
            return Some(index + nonzero_mask.trailing_zeros() as usize);
        }
        index += 16;
    }
    values[index..]
        .iter()
        .position(|&value| value != 0)
        .map(|tail| index + tail)
}

#[target_feature(enable = "sse2")]
unsafe fn last_nonzero_u8_sse2(values: &[u8]) -> Option<usize> {
    let zero = _mm_setzero_si128();
    let mut index = values.len();
    while index >= 16 {
        index -= 16;
        let chunk = unsafe { _mm_loadu_si128(values.as_ptr().add(index) as *const __m128i) };
        let zero_mask = _mm_movemask_epi8(_mm_cmpeq_epi8(chunk, zero)) as u32;
        let nonzero_mask = !zero_mask & 0xffff;
        if nonzero_mask != 0 {
            return Some(index + (31 - nonzero_mask.leading_zeros()) as usize);
        }
    }
    values[..index].iter().rposition(|&value| value != 0)
}

#[target_feature(enable = "sse2")]
unsafe fn slice_has_nonzero_u8_sse2(values: &[u8]) -> bool {
    let zero = _mm_setzero_si128();
    let mut index = 0usize;
    while index + 16 <= values.len() {
        let chunk = unsafe { _mm_loadu_si128(values.as_ptr().add(index) as *const __m128i) };
        if _mm_movemask_epi8(_mm_cmpeq_epi8(chunk, zero)) != 0xffff {
            return true;
        }
        index += 16;
    }
    values[index..].iter().any(|&value| value != 0)
}

#[target_feature(enable = "sse2")]
unsafe fn slice_has_zero_u8_sse2(values: &[u8]) -> bool {
    let zero = _mm_setzero_si128();
    let mut index = 0usize;
    while index + 16 <= values.len() {
        let chunk = unsafe { _mm_loadu_si128(values.as_ptr().add(index) as *const __m128i) };
        if _mm_movemask_epi8(_mm_cmpeq_epi8(chunk, zero)) != 0 {
            return true;
        }
        index += 16;
    }
    values[index..].contains(&0)
}

#[target_feature(enable = "sse2")]
unsafe fn median_3x3_u8_clamp_row_sse2(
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
    while x + 16 < len {
        let mut values = [
            unsafe { _mm_loadu_si128(row0.as_ptr().add(x - 1) as *const __m128i) },
            unsafe { _mm_loadu_si128(row0.as_ptr().add(x) as *const __m128i) },
            unsafe { _mm_loadu_si128(row0.as_ptr().add(x + 1) as *const __m128i) },
            unsafe { _mm_loadu_si128(row1.as_ptr().add(x - 1) as *const __m128i) },
            unsafe { _mm_loadu_si128(row1.as_ptr().add(x) as *const __m128i) },
            unsafe { _mm_loadu_si128(row1.as_ptr().add(x + 1) as *const __m128i) },
            unsafe { _mm_loadu_si128(row2.as_ptr().add(x - 1) as *const __m128i) },
            unsafe { _mm_loadu_si128(row2.as_ptr().add(x) as *const __m128i) },
            unsafe { _mm_loadu_si128(row2.as_ptr().add(x + 1) as *const __m128i) },
        ];
        unsafe { median9_vectors(&mut values) };
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(x) as *mut __m128i, values[4]) };
        x += 16;
    }
    x
}

pub(super) fn gradient_3x3_magnitude_u8_clamp_row(
    mode: Gradient3x3MagnitudeMode,
    row0: &[u8],
    row1: &[u8],
    row2: &[u8],
    width: usize,
    dst: &mut [u8],
) -> (usize, eidos_core::CvBackendKind) {
    use eidos_core::CvBackendKind;
    if has_avx2() {
        return (
            unsafe { gradient_3x3_magnitude_u8_clamp_row_avx2(mode, row0, row1, row2, width, dst) },
            CvBackendKind::X86Avx2,
        );
    }
    if !has_sse2() {
        return (1, CvBackendKind::ScalarSpecialized);
    }
    (
        unsafe { gradient_3x3_magnitude_u8_clamp_row_sse2(mode, row0, row1, row2, width, dst) },
        CvBackendKind::X86Sse2,
    )
}

#[target_feature(enable = "sse2")]
unsafe fn gradient_3x3_magnitude_u8_clamp_row_sse2(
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
    if len < 10 {
        return 1;
    }
    let zero = _mm_setzero_si128();
    let mut x = 1usize;
    while x + 8 < len {
        let tl = unsafe { load_u8x8_as_i16(row0.as_ptr().add(x - 1)) };
        let tc = unsafe { load_u8x8_as_i16(row0.as_ptr().add(x)) };
        let tr = unsafe { load_u8x8_as_i16(row0.as_ptr().add(x + 1)) };
        let ml = unsafe { load_u8x8_as_i16(row1.as_ptr().add(x - 1)) };
        let mr = unsafe { load_u8x8_as_i16(row1.as_ptr().add(x + 1)) };
        let bl = unsafe { load_u8x8_as_i16(row2.as_ptr().add(x - 1)) };
        let bc = unsafe { load_u8x8_as_i16(row2.as_ptr().add(x)) };
        let br = unsafe { load_u8x8_as_i16(row2.as_ptr().add(x + 1)) };
        let (gx, gy) = match mode {
            Gradient3x3MagnitudeMode::Sobel => {
                let right = _mm_add_epi16(_mm_add_epi16(tr, br), _mm_add_epi16(mr, mr));
                let left = _mm_add_epi16(_mm_add_epi16(tl, bl), _mm_add_epi16(ml, ml));
                let bottom = _mm_add_epi16(_mm_add_epi16(bl, br), _mm_add_epi16(bc, bc));
                let top = _mm_add_epi16(_mm_add_epi16(tl, tr), _mm_add_epi16(tc, tc));
                (_mm_sub_epi16(right, left), _mm_sub_epi16(bottom, top))
            }
            Gradient3x3MagnitudeMode::Prewitt => {
                let right = _mm_add_epi16(_mm_add_epi16(tr, mr), br);
                let left = _mm_add_epi16(_mm_add_epi16(tl, ml), bl);
                let bottom = _mm_add_epi16(_mm_add_epi16(bl, bc), br);
                let top = _mm_add_epi16(_mm_add_epi16(tl, tc), tr);
                (_mm_sub_epi16(right, left), _mm_sub_epi16(bottom, top))
            }
            Gradient3x3MagnitudeMode::Scharr => {
                let three = _mm_set1_epi16(3);
                let ten = _mm_set1_epi16(10);
                let right = _mm_add_epi16(
                    _mm_add_epi16(_mm_mullo_epi16(tr, three), _mm_mullo_epi16(br, three)),
                    _mm_mullo_epi16(mr, ten),
                );
                let left = _mm_add_epi16(
                    _mm_add_epi16(_mm_mullo_epi16(tl, three), _mm_mullo_epi16(bl, three)),
                    _mm_mullo_epi16(ml, ten),
                );
                let bottom = _mm_add_epi16(
                    _mm_add_epi16(_mm_mullo_epi16(bl, three), _mm_mullo_epi16(br, three)),
                    _mm_mullo_epi16(bc, ten),
                );
                let top = _mm_add_epi16(
                    _mm_add_epi16(_mm_mullo_epi16(tl, three), _mm_mullo_epi16(tr, three)),
                    _mm_mullo_epi16(tc, ten),
                );
                (_mm_sub_epi16(right, left), _mm_sub_epi16(bottom, top))
            }
        };
        let sum = _mm_add_epi16(unsafe { abs_i16(gx, zero) }, unsafe { abs_i16(gy, zero) });
        let scaled = match mode {
            Gradient3x3MagnitudeMode::Sobel => _mm_srli_epi16(sum, 2),
            Gradient3x3MagnitudeMode::Prewitt => unsafe { div3_u16_exact(sum) },
            Gradient3x3MagnitudeMode::Scharr => _mm_srli_epi16(sum, 4),
        };
        let packed = _mm_packus_epi16(scaled, zero);
        let values = _mm_cvtsi128_si32(packed) as u32 as u64
            | ((_mm_cvtsi128_si32(_mm_srli_si128(packed, 4)) as u32 as u64) << 32);
        unsafe { (dst.as_mut_ptr().add(x) as *mut u64).write_unaligned(values) };
        x += 8;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn load_u8x8_as_i16(ptr: *const u8) -> __m128i {
    let bytes = unsafe { _mm_loadl_epi64(ptr as *const __m128i) };
    _mm_unpacklo_epi8(bytes, _mm_setzero_si128())
}

#[target_feature(enable = "sse2")]
unsafe fn abs_i16(value: __m128i, zero: __m128i) -> __m128i {
    let mask = _mm_cmpgt_epi16(zero, value);
    _mm_sub_epi16(_mm_xor_si128(value, mask), mask)
}

#[target_feature(enable = "sse2")]
unsafe fn div3_u16_exact(value: __m128i) -> __m128i {
    _mm_mulhi_epu16(value, _mm_set1_epi16(21846i16))
}

#[target_feature(enable = "sse2")]
unsafe fn median9_vectors(values: &mut [__m128i; 9]) {
    macro_rules! sort_pair {
        ($a:expr, $b:expr) => {{
            let lo = _mm_min_epu8(values[$a], values[$b]);
            let hi = _mm_max_epu8(values[$a], values[$b]);
            values[$a] = lo;
            values[$b] = hi;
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

#[target_feature(enable = "ssse3")]
unsafe fn swap_rgb_bgr_bpp4_ssse3(width: usize, src: &[u8], dst: &mut [u8]) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    let simd_len = len & !3;
    let mask = _mm_setr_epi8(2, 1, 0, 3, 6, 5, 4, 7, 10, 9, 8, 11, 14, 13, 12, 15);
    let mut x = 0usize;
    while x < simd_len {
        let offset = x * 4;
        let src = unsafe { _mm_loadu_si128(src.as_ptr().add(offset) as *const __m128i) };
        let swapped = _mm_shuffle_epi8(src, mask);
        unsafe { _mm_storeu_si128(dst.as_mut_ptr().add(offset) as *mut __m128i, swapped) };
        x += 4;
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

#[target_feature(enable = "ssse3")]
unsafe fn alpha_premultiply_bpp4_ssse3(width: usize, row: &mut [u8]) {
    let len = width.min(row.len() / 4);
    let simd_len = len & !3;
    let alpha_shuffle = _mm_setr_epi8(
        3, 3, 3, -128, 7, 7, 7, -128, 11, 11, 11, -128, 15, 15, 15, -128,
    );
    let rgb_mask = _mm_setr_epi8(-1, -1, -1, 0, -1, -1, -1, 0, -1, -1, -1, 0, -1, -1, -1, 0);
    let alpha_mask = _mm_setr_epi8(0, 0, 0, -1, 0, 0, 0, -1, 0, 0, 0, -1, 0, 0, 0, -1);
    let zero = _mm_setzero_si128();
    let round = _mm_set1_epi16(128);
    let mut x = 0usize;
    while x < simd_len {
        let offset = x * 4;
        let value = unsafe { _mm_loadu_si128(row.as_ptr().add(offset) as *const __m128i) };
        let alpha = _mm_shuffle_epi8(value, alpha_shuffle);
        let lo = premultiply_u8x8(
            _mm_unpacklo_epi8(value, zero),
            _mm_unpacklo_epi8(alpha, zero),
            round,
        );
        let hi = premultiply_u8x8(
            _mm_unpackhi_epi8(value, zero),
            _mm_unpackhi_epi8(alpha, zero),
            round,
        );
        let premultiplied = _mm_packus_epi16(lo, hi);
        let rgb = _mm_and_si128(premultiplied, rgb_mask);
        let alpha = _mm_and_si128(value, alpha_mask);
        unsafe {
            _mm_storeu_si128(
                row.as_mut_ptr().add(offset) as *mut __m128i,
                _mm_or_si128(rgb, alpha),
            )
        };
        x += 4;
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

#[target_feature(enable = "ssse3")]
fn premultiply_u8x8(value: __m128i, alpha: __m128i, round: __m128i) -> __m128i {
    let product = _mm_add_epi16(_mm_mullo_epi16(value, alpha), round);
    _mm_srli_epi16::<8>(_mm_add_epi16(product, _mm_srli_epi16::<8>(product)))
}

#[target_feature(enable = "sse4.1")]
#[target_feature(enable = "ssse3")]
unsafe fn rgb_to_ycbcr_bpp4_sse41<
    const SR: i8,
    const SG: i8,
    const SB: i8,
    const DY: usize,
    const DCB: usize,
    const DCR: usize,
>(
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    let simd_len = len & !3;
    let r_mask = channel4_mask::<SR>();
    let g_mask = channel4_mask::<SG>();
    let b_mask = channel4_mask::<SB>();
    let round = _mm_set1_epi32(32_768);
    let chroma_offset = _mm_set1_epi32(8_388_608);
    let mut x = 0usize;
    while x < simd_len {
        let offset = x * 4;
        let value = unsafe { _mm_loadu_si128(src.as_ptr().add(offset) as *const __m128i) };
        let r = _mm_cvtepu8_epi32(_mm_shuffle_epi8(value, r_mask));
        let g = _mm_cvtepu8_epi32(_mm_shuffle_epi8(value, g_mask));
        let b = _mm_cvtepu8_epi32(_mm_shuffle_epi8(value, b_mask));
        let y = bt601_shift(_mm_add_epi32(
            round,
            _mm_add_epi32(
                _mm_mullo_epi32(r, _mm_set1_epi32(19_595)),
                _mm_add_epi32(
                    _mm_mullo_epi32(g, _mm_set1_epi32(38_470)),
                    _mm_mullo_epi32(b, _mm_set1_epi32(7_471)),
                ),
            ),
        ));
        let cb = bt601_shift(_mm_add_epi32(
            round,
            _mm_add_epi32(
                chroma_offset,
                _mm_add_epi32(
                    _mm_sub_epi32(
                        _mm_mullo_epi32(b, _mm_set1_epi32(32_768)),
                        _mm_mullo_epi32(r, _mm_set1_epi32(11_059)),
                    ),
                    _mm_mullo_epi32(g, _mm_set1_epi32(-21_709)),
                ),
            ),
        ));
        let cr = bt601_shift(_mm_add_epi32(
            round,
            _mm_add_epi32(
                chroma_offset,
                _mm_add_epi32(
                    _mm_sub_epi32(
                        _mm_mullo_epi32(r, _mm_set1_epi32(32_768)),
                        _mm_mullo_epi32(g, _mm_set1_epi32(27_439)),
                    ),
                    _mm_mullo_epi32(b, _mm_set1_epi32(-5_329)),
                ),
            ),
        ));
        let y = pack_i32x4_to_u8_array(y);
        let cb = pack_i32x4_to_u8_array(cb);
        let cr = pack_i32x4_to_u8_array(cr);
        for lane in 0..4 {
            let src_offset = offset + lane * 4;
            let dst_offset = src_offset;
            dst[dst_offset + DY] = y[lane];
            dst[dst_offset + DCB] = cb[lane];
            dst[dst_offset + DCR] = cr[lane];
            dst[dst_offset + 3] = src[src_offset + 3];
        }
        x += 4;
    }
    while x < len {
        let src_offset = x * 4;
        let r = i32::from(src[src_offset + SR as usize]);
        let g = i32::from(src[src_offset + SG as usize]);
        let b = i32::from(src[src_offset + SB as usize]);
        dst[src_offset + DY] = bt601_i32_to_u8(19_595 * r + 38_470 * g + 7_471 * b);
        dst[src_offset + DCB] = bt601_i32_to_u8(8_388_608 - 11_059 * r - 21_709 * g + 32_768 * b);
        dst[src_offset + DCR] = bt601_i32_to_u8(8_388_608 + 32_768 * r - 27_439 * g - 5_329 * b);
        dst[src_offset + 3] = src[src_offset + 3];
        x += 1;
    }
}

#[target_feature(enable = "sse4.1")]
#[target_feature(enable = "ssse3")]
unsafe fn ycbcr_to_rgb_bpp4_sse41<
    const SY: i8,
    const SCB: i8,
    const SCR: i8,
    const DR: usize,
    const DG: usize,
    const DB: usize,
>(
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) {
    let len = width.min(src.len() / 4).min(dst.len() / 4);
    let simd_len = len & !3;
    let y_mask = channel4_mask::<SY>();
    let cb_mask = channel4_mask::<SCB>();
    let cr_mask = channel4_mask::<SCR>();
    let round = _mm_set1_epi32(32_768);
    let offset = _mm_set1_epi32(128);
    let mut x = 0usize;
    while x < simd_len {
        let byte_offset = x * 4;
        let value = unsafe { _mm_loadu_si128(src.as_ptr().add(byte_offset) as *const __m128i) };
        let y = _mm_slli_epi32::<16>(_mm_cvtepu8_epi32(_mm_shuffle_epi8(value, y_mask)));
        let cb = _mm_sub_epi32(_mm_cvtepu8_epi32(_mm_shuffle_epi8(value, cb_mask)), offset);
        let cr = _mm_sub_epi32(_mm_cvtepu8_epi32(_mm_shuffle_epi8(value, cr_mask)), offset);
        let r = bt601_shift(_mm_add_epi32(
            round,
            _mm_add_epi32(y, _mm_mullo_epi32(cr, _mm_set1_epi32(91_881))),
        ));
        let g = bt601_shift(_mm_add_epi32(
            round,
            _mm_sub_epi32(
                _mm_sub_epi32(y, _mm_mullo_epi32(cb, _mm_set1_epi32(22_553))),
                _mm_mullo_epi32(cr, _mm_set1_epi32(46_802)),
            ),
        ));
        let b = bt601_shift(_mm_add_epi32(
            round,
            _mm_add_epi32(y, _mm_mullo_epi32(cb, _mm_set1_epi32(116_130))),
        ));
        let r = pack_i32x4_to_u8_array(r);
        let g = pack_i32x4_to_u8_array(g);
        let b = pack_i32x4_to_u8_array(b);
        for lane in 0..4 {
            let src_offset = byte_offset + lane * 4;
            let dst_offset = src_offset;
            dst[dst_offset + DR] = r[lane];
            dst[dst_offset + DG] = g[lane];
            dst[dst_offset + DB] = b[lane];
            dst[dst_offset + 3] = src[src_offset + 3];
        }
        x += 4;
    }
    while x < len {
        let src_offset = x * 4;
        let y = i32::from(src[src_offset + SY as usize]) << 16;
        let cb = i32::from(src[src_offset + SCB as usize]) - 128;
        let cr = i32::from(src[src_offset + SCR as usize]) - 128;
        dst[src_offset + DR] = bt601_i32_to_u8(y + 91_881 * cr);
        dst[src_offset + DG] = bt601_i32_to_u8(y - 22_553 * cb - 46_802 * cr);
        dst[src_offset + DB] = bt601_i32_to_u8(y + 116_130 * cb);
        dst[src_offset + 3] = src[src_offset + 3];
        x += 1;
    }
}

#[target_feature(enable = "sse4.1")]
#[inline]
fn bt601_shift(value: __m128i) -> __m128i {
    _mm_srai_epi32::<16>(value)
}

#[target_feature(enable = "ssse3")]
#[inline]
fn channel4_mask<const C: i8>() -> __m128i {
    _mm_setr_epi8(
        C,
        C + 4,
        C + 8,
        C + 12,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
        -128,
    )
}

#[target_feature(enable = "sse4.1")]
#[inline]
fn pack_i32x4_to_u8_array(value: __m128i) -> [u8; 4] {
    let zero = _mm_setzero_si128();
    let bytes = _mm_packus_epi16(_mm_packs_epi32(value, zero), zero);
    let mut out = [0u8; 16];
    unsafe { _mm_storeu_si128(out.as_mut_ptr() as *mut __m128i, bytes) };
    [out[0], out[1], out[2], out[3]]
}

#[inline]
fn bt601_i32_to_u8(value: i32) -> u8 {
    ((value + 32_768) >> 16).clamp(0, 255) as u8
}
