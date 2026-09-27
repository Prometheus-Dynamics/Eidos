#![allow(unsafe_code)]

#[cfg(target_arch = "x86")]
use std::arch::x86::*;
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

const Z: i8 = -128;
const MASK_3CH_FIRST_0: [i8; 16] = [0, Z, Z, 1, Z, Z, 2, Z, Z, 3, Z, Z, 4, Z, Z, 5];
const MASK_3CH_GREEN_0: [i8; 16] = [Z, 0, Z, Z, 1, Z, Z, 2, Z, Z, 3, Z, Z, 4, Z, Z];
const MASK_3CH_THIRD_0: [i8; 16] = [Z, Z, 0, Z, Z, 1, Z, Z, 2, Z, Z, 3, Z, Z, 4, Z];

const MASK_3CH_FIRST_1: [i8; 16] = [Z, Z, 6, Z, Z, 7, Z, Z, 8, Z, Z, 9, Z, Z, 10, Z];
const MASK_3CH_GREEN_1: [i8; 16] = [5, Z, Z, 6, Z, Z, 7, Z, Z, 8, Z, Z, 9, Z, Z, 10];
const MASK_3CH_THIRD_1: [i8; 16] = [Z, 5, Z, Z, 6, Z, Z, 7, Z, Z, 8, Z, Z, 9, Z, Z];

const MASK_3CH_FIRST_2: [i8; 16] = [Z, 11, Z, Z, 12, Z, Z, 13, Z, Z, 14, Z, Z, 15, Z, Z];
const MASK_3CH_GREEN_2: [i8; 16] = [Z, Z, 11, Z, Z, 12, Z, Z, 13, Z, Z, 14, Z, Z, 15, Z];
const MASK_3CH_THIRD_2: [i8; 16] = [10, Z, Z, 11, Z, Z, 12, Z, Z, 13, Z, Z, 14, Z, Z, 15];

pub(super) fn demosaic_rggb_standard_row<const BGR: bool, const BPP: usize>(
    top: &[u8],
    center: &[u8],
    bottom: &[u8],
    dst: &mut [u8],
    width: usize,
    mut x: usize,
    even_row: bool,
) -> (usize, Option<eidos_core::CvBackendKind>) {
    if (BPP != 3 && BPP != 4)
        || !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2)
    {
        return (x, None);
    }
    let start = x;
    let end = width.saturating_sub(1);
    let use_ssse3_store =
        BPP == 3 && eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Ssse3);
    while x + 15 < end {
        // SAFETY: SSE2 availability is checked above. The chunk predicate keeps
        // x - 1 through x + 16 inside each source row; destination writes cover
        // exactly the 16 pixels starting at x.
        unsafe {
            demosaic_standard_chunk_16::<BGR, BPP>(
                top,
                center,
                bottom,
                dst,
                x,
                even_row,
                even_row,
                use_ssse3_store,
            );
        }
        x += 16;
    }
    (x, chunk_backend(start, x, use_ssse3_store))
}

pub(super) fn demosaic_green_start_standard_row<
    const BGR: bool,
    const BPP: usize,
    const RED_FIRST_ON_EVEN: bool,
>(
    top: &[u8],
    center: &[u8],
    bottom: &[u8],
    dst: &mut [u8],
    width: usize,
    mut x: usize,
    even_row: bool,
) -> (usize, Option<eidos_core::CvBackendKind>) {
    if (BPP != 3 && BPP != 4)
        || !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2)
    {
        return (x, None);
    }
    let start = x;
    let end = width.saturating_sub(1);
    let primary_even = !even_row;
    let red_on_primary = RED_FIRST_ON_EVEN == even_row;
    let use_ssse3_store =
        BPP == 3 && eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Ssse3);
    while x + 15 < end {
        // SAFETY: SSE2 availability is checked above. The chunk predicate keeps
        // x - 1 through x + 16 inside each source row; destination writes cover
        // exactly the 16 pixels starting at x.
        unsafe {
            demosaic_standard_chunk_16::<BGR, BPP>(
                top,
                center,
                bottom,
                dst,
                x,
                primary_even,
                red_on_primary,
                use_ssse3_store,
            );
        }
        x += 16;
    }
    (x, chunk_backend(start, x, use_ssse3_store))
}

/// The backend of a row whose vector chunks covered `start..end`: SSE2
/// arithmetic, with SSSE3 shuffles for three-channel stores. `None` when no
/// chunk ran and the scalar loop wrote the whole row.
fn chunk_backend(
    start: usize,
    end: usize,
    use_ssse3_store: bool,
) -> Option<eidos_core::CvBackendKind> {
    (end > start).then_some(if use_ssse3_store {
        eidos_core::CvBackendKind::X86Ssse3
    } else {
        eidos_core::CvBackendKind::X86Sse2
    })
}

#[target_feature(enable = "sse2")]
unsafe fn demosaic_standard_chunk_16<const BGR: bool, const BPP: usize>(
    top: &[u8],
    center: &[u8],
    bottom: &[u8],
    dst: &mut [u8],
    x: usize,
    primary_even: bool,
    red_on_primary: bool,
    use_ssse3_store: bool,
) {
    let top_left = unsafe { _mm_loadu_si128(top.as_ptr().add(x - 1).cast()) };
    let top_mid = unsafe { _mm_loadu_si128(top.as_ptr().add(x).cast()) };
    let top_right = unsafe { _mm_loadu_si128(top.as_ptr().add(x + 1).cast()) };
    let center_left = unsafe { _mm_loadu_si128(center.as_ptr().add(x - 1).cast()) };
    let center_mid = unsafe { _mm_loadu_si128(center.as_ptr().add(x).cast()) };
    let center_right = unsafe { _mm_loadu_si128(center.as_ptr().add(x + 1).cast()) };
    let bottom_left = unsafe { _mm_loadu_si128(bottom.as_ptr().add(x - 1).cast()) };
    let bottom_mid = unsafe { _mm_loadu_si128(bottom.as_ptr().add(x).cast()) };
    let bottom_right = unsafe { _mm_loadu_si128(bottom.as_ptr().add(x + 1).cast()) };

    let horizontal = _mm_avg_epu8(center_left, center_right);
    let vertical = _mm_avg_epu8(top_mid, bottom_mid);
    let cross = avg4_epu8(center_left, center_right, top_mid, bottom_mid);
    let diagonal = avg4_epu8(top_left, top_right, bottom_left, bottom_right);

    let primary_mask = parity_mask_for_x(x, primary_even);

    let (red, green, blue) = if red_on_primary {
        let red = blend_epu8(horizontal, center_mid, primary_mask);
        let green = blend_epu8(center_mid, cross, primary_mask);
        let blue = blend_epu8(vertical, diagonal, primary_mask);
        (red, green, blue)
    } else {
        let red = blend_epu8(vertical, diagonal, primary_mask);
        let green = blend_epu8(center_mid, cross, primary_mask);
        let blue = blend_epu8(horizontal, center_mid, primary_mask);
        (red, green, blue)
    };

    if BPP == 4 {
        store_4ch::<BGR>(dst, x * 4, red, green, blue);
        return;
    }
    if use_ssse3_store {
        unsafe {
            store_3ch_ssse3::<BGR>(dst, x * 3, red, green, blue);
        }
        return;
    }

    let mut r = [0u8; 16];
    let mut g = [0u8; 16];
    let mut b = [0u8; 16];
    unsafe {
        _mm_storeu_si128(r.as_mut_ptr().cast(), red);
        _mm_storeu_si128(g.as_mut_ptr().cast(), green);
        _mm_storeu_si128(b.as_mut_ptr().cast(), blue);
    }
    let mut offset = x * 3;
    for i in 0..16 {
        if BGR {
            dst[offset] = b[i];
            dst[offset + 1] = g[i];
            dst[offset + 2] = r[i];
        } else {
            dst[offset] = r[i];
            dst[offset + 1] = g[i];
            dst[offset + 2] = b[i];
        }
        offset += 3;
    }
}

#[target_feature(enable = "ssse3")]
unsafe fn store_3ch_ssse3<const BGR: bool>(
    dst: &mut [u8],
    offset: usize,
    red: __m128i,
    green: __m128i,
    blue: __m128i,
) {
    let (first, third) = if BGR { (blue, red) } else { (red, blue) };
    let chunk0 = shuffle_rgb_chunk(
        first,
        green,
        third,
        &MASK_3CH_FIRST_0,
        &MASK_3CH_GREEN_0,
        &MASK_3CH_THIRD_0,
    );
    let chunk1 = shuffle_rgb_chunk(
        first,
        green,
        third,
        &MASK_3CH_FIRST_1,
        &MASK_3CH_GREEN_1,
        &MASK_3CH_THIRD_1,
    );
    let chunk2 = shuffle_rgb_chunk(
        first,
        green,
        third,
        &MASK_3CH_FIRST_2,
        &MASK_3CH_GREEN_2,
        &MASK_3CH_THIRD_2,
    );
    unsafe {
        _mm_storeu_si128(dst.as_mut_ptr().add(offset).cast(), chunk0);
        _mm_storeu_si128(dst.as_mut_ptr().add(offset + 16).cast(), chunk1);
        _mm_storeu_si128(dst.as_mut_ptr().add(offset + 32).cast(), chunk2);
    }
}

#[target_feature(enable = "ssse3")]
fn shuffle_rgb_chunk(
    first: __m128i,
    green: __m128i,
    third: __m128i,
    first_mask: &[i8; 16],
    green_mask: &[i8; 16],
    third_mask: &[i8; 16],
) -> __m128i {
    let first = _mm_shuffle_epi8(first, load_mask(first_mask));
    let green = _mm_shuffle_epi8(green, load_mask(green_mask));
    let third = _mm_shuffle_epi8(third, load_mask(third_mask));
    _mm_or_si128(_mm_or_si128(first, green), third)
}

#[target_feature(enable = "ssse3")]
fn load_mask(mask: &[i8; 16]) -> __m128i {
    unsafe { _mm_loadu_si128(mask.as_ptr().cast()) }
}

#[target_feature(enable = "sse2")]
fn store_4ch<const BGR: bool>(
    dst: &mut [u8],
    offset: usize,
    red: __m128i,
    green: __m128i,
    blue: __m128i,
) {
    let alpha = _mm_set1_epi8(-1);
    let (first_a, first_b, second_a, second_b) = if BGR {
        (
            _mm_unpacklo_epi8(blue, green),
            _mm_unpacklo_epi8(red, alpha),
            _mm_unpackhi_epi8(blue, green),
            _mm_unpackhi_epi8(red, alpha),
        )
    } else {
        (
            _mm_unpacklo_epi8(red, green),
            _mm_unpacklo_epi8(blue, alpha),
            _mm_unpackhi_epi8(red, green),
            _mm_unpackhi_epi8(blue, alpha),
        )
    };

    let p0 = _mm_unpacklo_epi16(first_a, first_b);
    let p1 = _mm_unpackhi_epi16(first_a, first_b);
    let p2 = _mm_unpacklo_epi16(second_a, second_b);
    let p3 = _mm_unpackhi_epi16(second_a, second_b);
    unsafe {
        _mm_storeu_si128(dst.as_mut_ptr().add(offset).cast(), p0);
        _mm_storeu_si128(dst.as_mut_ptr().add(offset + 16).cast(), p1);
        _mm_storeu_si128(dst.as_mut_ptr().add(offset + 32).cast(), p2);
        _mm_storeu_si128(dst.as_mut_ptr().add(offset + 48).cast(), p3);
    }
}

#[target_feature(enable = "sse2")]
fn avg4_epu8(a: __m128i, b: __m128i, c: __m128i, d: __m128i) -> __m128i {
    let zero = _mm_setzero_si128();
    let two = _mm_set1_epi16(2);
    let lo = _mm_add_epi16(
        _mm_add_epi16(_mm_unpacklo_epi8(a, zero), _mm_unpacklo_epi8(b, zero)),
        _mm_add_epi16(_mm_unpacklo_epi8(c, zero), _mm_unpacklo_epi8(d, zero)),
    );
    let hi = _mm_add_epi16(
        _mm_add_epi16(_mm_unpackhi_epi8(a, zero), _mm_unpackhi_epi8(b, zero)),
        _mm_add_epi16(_mm_unpackhi_epi8(c, zero), _mm_unpackhi_epi8(d, zero)),
    );
    let lo = _mm_srli_epi16(_mm_add_epi16(lo, two), 2);
    let hi = _mm_srli_epi16(_mm_add_epi16(hi, two), 2);
    _mm_packus_epi16(lo, hi)
}

#[target_feature(enable = "sse2")]
fn blend_epu8(a: __m128i, b: __m128i, mask: __m128i) -> __m128i {
    _mm_or_si128(_mm_andnot_si128(mask, a), _mm_and_si128(mask, b))
}

#[target_feature(enable = "sse2")]
fn parity_mask_for_x(x: usize, even_x: bool) -> __m128i {
    const EVEN: [u8; 16] = [
        0xff, 0, 0xff, 0, 0xff, 0, 0xff, 0, 0xff, 0, 0xff, 0, 0xff, 0, 0xff, 0,
    ];
    const ODD: [u8; 16] = [
        0, 0xff, 0, 0xff, 0, 0xff, 0, 0xff, 0, 0xff, 0, 0xff, 0, 0xff, 0, 0xff,
    ];
    let lane0_is_even = x & 1 == 0;
    let mask = if lane0_is_even == even_x {
        EVEN.as_ptr()
    } else {
        ODD.as_ptr()
    };
    unsafe { _mm_loadu_si128(mask.cast()) }
}
