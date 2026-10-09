pub(crate) fn add_u8_to_u16_row(data: &[u8], stride: usize, column_sums: &mut [u16]) -> usize {
    if stride == 0 || !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 0;
    }
    let len = column_sums.len().min(data.len() / stride);
    match stride {
        1 if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) => {
            unsafe { add_u8_to_u16_row_stride1_avx2(data, column_sums, len) }
        }
        1 => {
            unsafe { add_u8_to_u16_row_stride1_sse2(data, column_sums, len) }
        }
        2 => {
            unsafe { add_u8_to_u16_row_stride2_sse2(data, column_sums, len) }
        }
        _ => 0,
    }
}

pub(crate) fn subtract_u8_from_u16_row(
    data: &[u8],
    stride: usize,
    column_sums: &mut [u16],
) -> usize {
    if stride == 0 || !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 0;
    }
    let len = column_sums.len().min(data.len() / stride);
    match stride {
        1 if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) => {
            unsafe { subtract_u8_from_u16_row_stride1_avx2(data, column_sums, len) }
        }
        1 => {
            unsafe { subtract_u8_from_u16_row_stride1_sse2(data, column_sums, len) }
        }
        2 => {
            unsafe { subtract_u8_from_u16_row_stride2_sse2(data, column_sums, len) }
        }
        _ => 0,
    }
}

pub(crate) fn add_sub_u8_rows_to_u16_row(
    add_data: &[u8],
    sub_data: &[u8],
    stride: usize,
    column_sums: &mut [u16],
) -> usize {
    if stride == 0 || !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 0;
    }
    let len = column_sums
        .len()
        .min(add_data.len() / stride)
        .min(sub_data.len() / stride);
    match stride {
        1 if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) => {
            unsafe { add_sub_u8_rows_to_u16_row_stride1_avx2(add_data, sub_data, column_sums, len) }
        }
        1 => {
            unsafe { add_sub_u8_rows_to_u16_row_stride1_sse2(add_data, sub_data, column_sums, len) }
        }
        2 => {
            unsafe { add_sub_u8_rows_to_u16_row_stride2_sse2(add_data, sub_data, column_sums, len) }
        }
        _ => 0,
    }
}

pub(crate) fn gaussian_radius3_vertical_u16(
    rows: [&[u8]; 7],
    column_sums: &mut [u16],
    width: usize,
) -> usize {
    if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 0;
    }
    let len = rows
        .iter()
        .fold(width.min(column_sums.len()), |len, row| len.min(row.len()));
    unsafe { gaussian_radius3_vertical_u16_sse2(rows, column_sums, len) }
}

pub(crate) fn add_local_stats_radius3_row(
    data: &[u8],
    stride: usize,
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    width: usize,
) -> usize {
    if stride == 0 || !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 0;
    }
    let len = width
        .min(column_sums.len())
        .min(column_squared_sums.len())
        .min(data.len() / stride);
    match stride {
        1 => unsafe {
            add_local_stats_radius3_row_stride1_sse2(data, column_sums, column_squared_sums, len)
        },
        2 => unsafe {
            add_local_stats_radius3_row_stride2_sse2(data, column_sums, column_squared_sums, len)
        },
        _ => 0,
    }
}

pub(crate) fn subtract_local_stats_radius3_row(
    data: &[u8],
    stride: usize,
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    width: usize,
) -> usize {
    if stride == 0 || !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return 0;
    }
    let len = width
        .min(column_sums.len())
        .min(column_squared_sums.len())
        .min(data.len() / stride);
    match stride {
        1 => unsafe {
            subtract_local_stats_radius3_row_stride1_sse2(
                data,
                column_sums,
                column_squared_sums,
                len,
            )
        },
        2 => unsafe {
            subtract_local_stats_radius3_row_stride2_sse2(
                data,
                column_sums,
                column_squared_sums,
                len,
            )
        },
        _ => 0,
    }
}

#[target_feature(enable = "avx2")]
unsafe fn add_u8_to_u16_row_stride1_avx2(
    data: &[u8],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let simd_len = len & !31;
    let mut x = 0usize;
    while x < simd_len {
        let bytes0 = unsafe { _mm_loadu_si128(data.as_ptr().add(x) as *const __m128i) };
        let bytes1 = unsafe { _mm_loadu_si128(data.as_ptr().add(x + 16) as *const __m128i) };
        let values0 = _mm256_cvtepu8_epi16(bytes0);
        let values1 = _mm256_cvtepu8_epi16(bytes1);
        let sums0 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x) as *const __m256i) };
        let sums1 =
            unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x + 16) as *const __m256i) };
        unsafe {
            _mm256_storeu_si256(
                column_sums.as_mut_ptr().add(x) as *mut __m256i,
                _mm256_add_epi16(sums0, values0),
            );
            _mm256_storeu_si256(
                column_sums.as_mut_ptr().add(x + 16) as *mut __m256i,
                _mm256_add_epi16(sums1, values1),
            );
        }
        x += 32;
    }
    x
}

#[target_feature(enable = "sse2")]
pub(super) unsafe fn add_u8_to_u16_row_stride1_sse2(
    data: &[u8],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let zero = _mm_setzero_si128();
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let bytes = unsafe { _mm_loadu_si128(data.as_ptr().add(x) as *const __m128i) };
        let lo = _mm_unpacklo_epi8(bytes, zero);
        let hi = _mm_unpackhi_epi8(bytes, zero);
        let sums_lo = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x) as *const __m128i) };
        let sums_hi = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x + 8) as *const __m128i) };
        unsafe {
            _mm_storeu_si128(
                column_sums.as_mut_ptr().add(x) as *mut __m128i,
                _mm_add_epi16(sums_lo, lo),
            );
            _mm_storeu_si128(
                column_sums.as_mut_ptr().add(x + 8) as *mut __m128i,
                _mm_add_epi16(sums_hi, hi),
            );
        }
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn add_u8_to_u16_row_stride2_sse2(
    data: &[u8],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let byte_mask = _mm_set1_epi16(255);
    let simd_len = len & !7;
    let mut x = 0usize;
    while x < simd_len {
        let bytes = unsafe { _mm_loadu_si128(data.as_ptr().add(x * 2) as *const __m128i) };
        let values = _mm_and_si128(bytes, byte_mask);
        let sums = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x) as *const __m128i) };
        unsafe {
            _mm_storeu_si128(
                column_sums.as_mut_ptr().add(x) as *mut __m128i,
                _mm_add_epi16(sums, values),
            )
        };
        x += 8;
    }
    x
}

#[target_feature(enable = "avx2")]
unsafe fn subtract_u8_from_u16_row_stride1_avx2(
    data: &[u8],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let simd_len = len & !31;
    let mut x = 0usize;
    while x < simd_len {
        let bytes0 = unsafe { _mm_loadu_si128(data.as_ptr().add(x) as *const __m128i) };
        let bytes1 = unsafe { _mm_loadu_si128(data.as_ptr().add(x + 16) as *const __m128i) };
        let values0 = _mm256_cvtepu8_epi16(bytes0);
        let values1 = _mm256_cvtepu8_epi16(bytes1);
        let sums0 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x) as *const __m256i) };
        let sums1 =
            unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x + 16) as *const __m256i) };
        unsafe {
            _mm256_storeu_si256(
                column_sums.as_mut_ptr().add(x) as *mut __m256i,
                _mm256_sub_epi16(sums0, values0),
            );
            _mm256_storeu_si256(
                column_sums.as_mut_ptr().add(x + 16) as *mut __m256i,
                _mm256_sub_epi16(sums1, values1),
            );
        }
        x += 32;
    }
    x
}

#[target_feature(enable = "sse2")]
pub(super) unsafe fn subtract_u8_from_u16_row_stride1_sse2(
    data: &[u8],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let zero = _mm_setzero_si128();
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let bytes = unsafe { _mm_loadu_si128(data.as_ptr().add(x) as *const __m128i) };
        let lo = _mm_unpacklo_epi8(bytes, zero);
        let hi = _mm_unpackhi_epi8(bytes, zero);
        let sums_lo = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x) as *const __m128i) };
        let sums_hi = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x + 8) as *const __m128i) };
        unsafe {
            _mm_storeu_si128(
                column_sums.as_mut_ptr().add(x) as *mut __m128i,
                _mm_sub_epi16(sums_lo, lo),
            );
            _mm_storeu_si128(
                column_sums.as_mut_ptr().add(x + 8) as *mut __m128i,
                _mm_sub_epi16(sums_hi, hi),
            );
        }
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn subtract_u8_from_u16_row_stride2_sse2(
    data: &[u8],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let byte_mask = _mm_set1_epi16(255);
    let simd_len = len & !7;
    let mut x = 0usize;
    while x < simd_len {
        let bytes = unsafe { _mm_loadu_si128(data.as_ptr().add(x * 2) as *const __m128i) };
        let values = _mm_and_si128(bytes, byte_mask);
        let sums = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x) as *const __m128i) };
        unsafe {
            _mm_storeu_si128(
                column_sums.as_mut_ptr().add(x) as *mut __m128i,
                _mm_sub_epi16(sums, values),
            )
        };
        x += 8;
    }
    x
}

#[target_feature(enable = "avx2")]
unsafe fn add_sub_u8_rows_to_u16_row_stride1_avx2(
    add_data: &[u8],
    sub_data: &[u8],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let simd_len = len & !31;
    let mut x = 0usize;
    while x < simd_len {
        let add0 = unsafe { _mm_loadu_si128(add_data.as_ptr().add(x) as *const __m128i) };
        let add1 = unsafe { _mm_loadu_si128(add_data.as_ptr().add(x + 16) as *const __m128i) };
        let sub0 = unsafe { _mm_loadu_si128(sub_data.as_ptr().add(x) as *const __m128i) };
        let sub1 = unsafe { _mm_loadu_si128(sub_data.as_ptr().add(x + 16) as *const __m128i) };
        let add0 = _mm256_cvtepu8_epi16(add0);
        let add1 = _mm256_cvtepu8_epi16(add1);
        let sub0 = _mm256_cvtepu8_epi16(sub0);
        let sub1 = _mm256_cvtepu8_epi16(sub1);
        let sums0 = unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x) as *const __m256i) };
        let sums1 =
            unsafe { _mm256_loadu_si256(column_sums.as_ptr().add(x + 16) as *const __m256i) };
        unsafe {
            _mm256_storeu_si256(
                column_sums.as_mut_ptr().add(x) as *mut __m256i,
                _mm256_sub_epi16(_mm256_add_epi16(sums0, add0), sub0),
            );
            _mm256_storeu_si256(
                column_sums.as_mut_ptr().add(x + 16) as *mut __m256i,
                _mm256_sub_epi16(_mm256_add_epi16(sums1, add1), sub1),
            );
        }
        x += 32;
    }
    x
}

#[target_feature(enable = "sse2")]
pub(super) unsafe fn add_sub_u8_rows_to_u16_row_stride1_sse2(
    add_data: &[u8],
    sub_data: &[u8],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let zero = _mm_setzero_si128();
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let add = unsafe { _mm_loadu_si128(add_data.as_ptr().add(x) as *const __m128i) };
        let sub = unsafe { _mm_loadu_si128(sub_data.as_ptr().add(x) as *const __m128i) };
        let add_lo = _mm_unpacklo_epi8(add, zero);
        let add_hi = _mm_unpackhi_epi8(add, zero);
        let sub_lo = _mm_unpacklo_epi8(sub, zero);
        let sub_hi = _mm_unpackhi_epi8(sub, zero);
        let sums_lo = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x) as *const __m128i) };
        let sums_hi = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x + 8) as *const __m128i) };
        unsafe {
            _mm_storeu_si128(
                column_sums.as_mut_ptr().add(x) as *mut __m128i,
                _mm_sub_epi16(_mm_add_epi16(sums_lo, add_lo), sub_lo),
            );
            _mm_storeu_si128(
                column_sums.as_mut_ptr().add(x + 8) as *mut __m128i,
                _mm_sub_epi16(_mm_add_epi16(sums_hi, add_hi), sub_hi),
            );
        }
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn add_sub_u8_rows_to_u16_row_stride2_sse2(
    add_data: &[u8],
    sub_data: &[u8],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let byte_mask = _mm_set1_epi16(255);
    let simd_len = len & !7;
    let mut x = 0usize;
    while x < simd_len {
        let add = unsafe { _mm_loadu_si128(add_data.as_ptr().add(x * 2) as *const __m128i) };
        let sub = unsafe { _mm_loadu_si128(sub_data.as_ptr().add(x * 2) as *const __m128i) };
        let add = _mm_and_si128(add, byte_mask);
        let sub = _mm_and_si128(sub, byte_mask);
        let sums = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x) as *const __m128i) };
        unsafe {
            _mm_storeu_si128(
                column_sums.as_mut_ptr().add(x) as *mut __m128i,
                _mm_sub_epi16(_mm_add_epi16(sums, add), sub),
            )
        };
        x += 8;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn gaussian_radius3_vertical_u16_sse2(
    rows: [&[u8]; 7],
    column_sums: &mut [u16],
    len: usize,
) -> usize {
    let zero = _mm_setzero_si128();
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let r0 = unsafe { _mm_loadu_si128(rows[0].as_ptr().add(x) as *const __m128i) };
        let r1 = unsafe { _mm_loadu_si128(rows[1].as_ptr().add(x) as *const __m128i) };
        let r2 = unsafe { _mm_loadu_si128(rows[2].as_ptr().add(x) as *const __m128i) };
        let r3 = unsafe { _mm_loadu_si128(rows[3].as_ptr().add(x) as *const __m128i) };
        let r4 = unsafe { _mm_loadu_si128(rows[4].as_ptr().add(x) as *const __m128i) };
        let r5 = unsafe { _mm_loadu_si128(rows[5].as_ptr().add(x) as *const __m128i) };
        let r6 = unsafe { _mm_loadu_si128(rows[6].as_ptr().add(x) as *const __m128i) };

        let lo = gaussian_radius3_vertical_half_u16(
            _mm_unpacklo_epi8(r0, zero),
            _mm_unpacklo_epi8(r1, zero),
            _mm_unpacklo_epi8(r2, zero),
            _mm_unpacklo_epi8(r3, zero),
            _mm_unpacklo_epi8(r4, zero),
            _mm_unpacklo_epi8(r5, zero),
            _mm_unpacklo_epi8(r6, zero),
        );
        let hi = gaussian_radius3_vertical_half_u16(
            _mm_unpackhi_epi8(r0, zero),
            _mm_unpackhi_epi8(r1, zero),
            _mm_unpackhi_epi8(r2, zero),
            _mm_unpackhi_epi8(r3, zero),
            _mm_unpackhi_epi8(r4, zero),
            _mm_unpackhi_epi8(r5, zero),
            _mm_unpackhi_epi8(r6, zero),
        );
        unsafe {
            _mm_storeu_si128(column_sums.as_mut_ptr().add(x) as *mut __m128i, lo);
            _mm_storeu_si128(column_sums.as_mut_ptr().add(x + 8) as *mut __m128i, hi);
        }
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn add_local_stats_radius3_row_stride1_sse2(
    data: &[u8],
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    len: usize,
) -> usize {
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let values = unsafe { _mm_loadu_si128(data.as_ptr().add(x) as *const __m128i) };
        let (lo, hi) = unpack_u8_to_u16(values);
        add_local_stats_half_u16(lo, column_sums, column_squared_sums, x);
        add_local_stats_half_u16(hi, column_sums, column_squared_sums, x + 8);
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn add_local_stats_radius3_row_stride2_sse2(
    data: &[u8],
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    len: usize,
) -> usize {
    let byte_mask = _mm_set1_epi16(255);
    let simd_len = len & !7;
    let mut x = 0usize;
    while x < simd_len {
        let values = unsafe { _mm_loadu_si128(data.as_ptr().add(x * 2) as *const __m128i) };
        add_local_stats_half_u16(
            _mm_and_si128(values, byte_mask),
            column_sums,
            column_squared_sums,
            x,
        );
        x += 8;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn subtract_local_stats_radius3_row_stride1_sse2(
    data: &[u8],
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    len: usize,
) -> usize {
    let simd_len = len & !15;
    let mut x = 0usize;
    while x < simd_len {
        let values = unsafe { _mm_loadu_si128(data.as_ptr().add(x) as *const __m128i) };
        let (lo, hi) = unpack_u8_to_u16(values);
        subtract_local_stats_half_u16(lo, column_sums, column_squared_sums, x);
        subtract_local_stats_half_u16(hi, column_sums, column_squared_sums, x + 8);
        x += 16;
    }
    x
}

#[target_feature(enable = "sse2")]
unsafe fn subtract_local_stats_radius3_row_stride2_sse2(
    data: &[u8],
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    len: usize,
) -> usize {
    let byte_mask = _mm_set1_epi16(255);
    let simd_len = len & !7;
    let mut x = 0usize;
    while x < simd_len {
        let values = unsafe { _mm_loadu_si128(data.as_ptr().add(x * 2) as *const __m128i) };
        subtract_local_stats_half_u16(
            _mm_and_si128(values, byte_mask),
            column_sums,
            column_squared_sums,
            x,
        );
        x += 8;
    }
    x
}

#[target_feature(enable = "sse2")]
fn unpack_u8_to_u16(values: __m128i) -> (__m128i, __m128i) {
    let zero = _mm_setzero_si128();
    (
        _mm_unpacklo_epi8(values, zero),
        _mm_unpackhi_epi8(values, zero),
    )
}

#[target_feature(enable = "sse2")]
fn square_u16_to_u32(values: __m128i) -> (__m128i, __m128i) {
    let squared = _mm_mullo_epi16(values, values);
    let zero = _mm_setzero_si128();
    (
        _mm_unpacklo_epi16(squared, zero),
        _mm_unpackhi_epi16(squared, zero),
    )
}

#[target_feature(enable = "sse2")]
fn add_local_stats_half_u16(
    values: __m128i,
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    x: usize,
) {
    let sums = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x) as *const __m128i) };
    let (sq_lo, sq_hi) = square_u16_to_u32(values);
    let squared_lo =
        unsafe { _mm_loadu_si128(column_squared_sums.as_ptr().add(x) as *const __m128i) };
    let squared_hi =
        unsafe { _mm_loadu_si128(column_squared_sums.as_ptr().add(x + 4) as *const __m128i) };
    unsafe {
        _mm_storeu_si128(
            column_sums.as_mut_ptr().add(x) as *mut __m128i,
            _mm_add_epi16(sums, values),
        );
        _mm_storeu_si128(
            column_squared_sums.as_mut_ptr().add(x) as *mut __m128i,
            _mm_add_epi32(squared_lo, sq_lo),
        );
        _mm_storeu_si128(
            column_squared_sums.as_mut_ptr().add(x + 4) as *mut __m128i,
            _mm_add_epi32(squared_hi, sq_hi),
        );
    }
}

#[target_feature(enable = "sse2")]
fn subtract_local_stats_half_u16(
    values: __m128i,
    column_sums: &mut [u16],
    column_squared_sums: &mut [u32],
    x: usize,
) {
    let sums = unsafe { _mm_loadu_si128(column_sums.as_ptr().add(x) as *const __m128i) };
    let (sq_lo, sq_hi) = square_u16_to_u32(values);
    let squared_lo =
        unsafe { _mm_loadu_si128(column_squared_sums.as_ptr().add(x) as *const __m128i) };
    let squared_hi =
        unsafe { _mm_loadu_si128(column_squared_sums.as_ptr().add(x + 4) as *const __m128i) };
    unsafe {
        _mm_storeu_si128(
            column_sums.as_mut_ptr().add(x) as *mut __m128i,
            _mm_sub_epi16(sums, values),
        );
        _mm_storeu_si128(
            column_squared_sums.as_mut_ptr().add(x) as *mut __m128i,
            _mm_sub_epi32(squared_lo, sq_lo),
        );
        _mm_storeu_si128(
            column_squared_sums.as_mut_ptr().add(x + 4) as *mut __m128i,
            _mm_sub_epi32(squared_hi, sq_hi),
        );
    }
}

#[target_feature(enable = "sse2")]
fn gaussian_radius3_vertical_half_u16(
    r0: __m128i,
    r1: __m128i,
    r2: __m128i,
    r3: __m128i,
    r4: __m128i,
    r5: __m128i,
    r6: __m128i,
) -> __m128i {
    _mm_add_epi16(
        _mm_add_epi16(r0, r6),
        _mm_add_epi16(
            _mm_add_epi16(mul_u16_by_6(r1), mul_u16_by_6(r5)),
            _mm_add_epi16(
                _mm_add_epi16(mul_u16_by_15(r2), mul_u16_by_15(r4)),
                mul_u16_by_20(r3),
            ),
        ),
    )
}

#[allow(dead_code)]
pub(crate) fn adaptive_mean_radius3_offset5_threshold_row_u16(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u16],
    dst_data: &mut [u8],
    width: usize,
) -> usize {
    adaptive_mean_radius3_offset_threshold_row_u16(
        src_data,
        src_stride,
        column_sums,
        dst_data,
        width,
        5,
        ThresholdPolarity::Binary,
    )
}

pub(crate) fn adaptive_mean_radius3_offset_threshold_row_u16(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u16],
    dst_data: &mut [u8],
    width: usize,
    offset: i16,
    polarity: ThresholdPolarity,
) -> usize {
    if src_stride == 0
        || !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2)
    {
        return 3;
    }
    let Ok(offset) = u16::try_from(offset.saturating_add(1)) else {
        return 3;
    };
    let len = width
        .min(src_data.len() / src_stride)
        .min(column_sums.len())
        .min(dst_data.len());
    if src_stride == 1 {
        if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) {
            eidos_frame::backend_tally::note(Backend::X86Avx2, width);
            return unsafe {
                adaptive_mean_radius3_offset5_threshold_row_u16_avx2(
                    src_data,
                    column_sums,
                    dst_data,
                    len,
                    offset,
                    polarity,
                )
            };
        }
        eidos_frame::backend_tally::note(Backend::X86Sse2, width);
        unsafe {
            adaptive_mean_radius3_offset5_threshold_row_u16_sse2(
                src_data,
                column_sums,
                dst_data,
                len,
                offset,
                polarity,
            )
        }
    } else if src_stride == 2 {
        eidos_frame::backend_tally::note(Backend::X86Sse2, width);
        unsafe {
            adaptive_mean_radius3_offset5_threshold_row_u16_strided2_sse2(
                src_data,
                column_sums,
                dst_data,
                len,
                offset,
                polarity,
            )
        }
    } else {
        3
    }
}

pub(crate) fn adaptive_mean_radius3_offset_threshold_row_compact_runs_u16(
    src_data: &[u8],
    src_stride: usize,
    column_sums: &[u16],
    width: usize,
    offset: i16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
) -> usize {
    if src_stride == 0
        || !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2)
    {
        return 3;
    }
    let Ok(offset) = u16::try_from(offset.saturating_add(1)) else {
        return 3;
    };
    let len = width
        .min(src_data.len() / src_stride)
        .min(column_sums.len());
    if src_stride == 1 {
        if eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Avx2) {
            eidos_frame::backend_tally::note(Backend::X86Avx2, width);
            // SAFETY: AVX2 was detected at runtime, and `len` is clamped to
            // the source, column-sum and requested widths.
            return unsafe {
                adaptive_mean_radius3_offset_threshold_row_compact_runs_u16_avx2(
                    src_data,
                    column_sums,
                    len,
                    offset,
                    polarity,
                    run_start,
                    runs,
                )
            };
        }
        eidos_frame::backend_tally::note(Backend::X86Sse2, width);
        unsafe {
            return adaptive_mean_radius3_offset_threshold_row_compact_runs_u16_sse2(
                src_data,
                column_sums,
                len,
                offset,
                polarity,
                run_start,
                runs,
            );
        }
    }
    3
}

