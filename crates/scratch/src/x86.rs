#![allow(unsafe_code)]

#[allow(unused_imports)]
use crate::prelude::*;

#[cfg(target_arch = "x86")]
use core::arch::x86::{
    __m128i, _mm_cmpeq_epi8, _mm_loadu_si128, _mm_movemask_epi8, _mm_set1_epi8, _mm_setzero_si128,
};
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::{
    __m128i, _mm_cmpeq_epi8, _mm_loadu_si128, _mm_movemask_epi8, _mm_set1_epi8, _mm_setzero_si128,
};

pub(crate) fn bitset_row_has_any_set(width: usize, row: &[u8]) -> Option<bool> {
    if !has_sse2() {
        return None;
    }
    Some(unsafe { bitset_row_has_any_set_sse2(width, row) })
}

pub(crate) fn bitset_row_all_set(width: usize, row: &[u8]) -> Option<bool> {
    if !has_sse2() {
        return None;
    }
    Some(unsafe { bitset_row_all_set_sse2(width, row) })
}

pub(crate) fn bitset_row_first_set(width: usize, row: &[u8]) -> Option<Option<usize>> {
    if !has_sse2() {
        return None;
    }
    Some(unsafe { bitset_row_first_set_sse2(width, row) })
}

#[inline]
fn has_sse2() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        true
    }
    #[cfg(target_arch = "x86")]
    {
        // Run-time detection with std; the target's features without it.
        #[cfg(feature = "std")]
        {
            std::is_x86_feature_detected!("sse2")
        }
        #[cfg(not(feature = "std"))]
        {
            cfg!(target_feature = "sse2")
        }
    }
}

#[target_feature(enable = "sse2")]
unsafe fn bitset_row_has_any_set_sse2(width: usize, row: &[u8]) -> bool {
    if width == 0 {
        return false;
    }
    let byte_len = bitset_row_bytes(width).min(row.len());
    if byte_len == 0 {
        return false;
    }
    let full_bytes = width / 8;
    if unsafe { first_nonzero_byte_sse2(&row[..full_bytes.min(byte_len)]) }.is_some() {
        return true;
    }
    if width & 7 == 0 || full_bytes >= byte_len {
        return false;
    }
    (row[full_bytes] & bitset_tail_mask(width)) != 0
}

#[target_feature(enable = "sse2")]
unsafe fn bitset_row_all_set_sse2(width: usize, row: &[u8]) -> bool {
    if width == 0 {
        return false;
    }
    let byte_len = bitset_row_bytes(width).min(row.len());
    if byte_len == 0 {
        return false;
    }
    let full_bytes = width / 8;
    if unsafe { first_not_full_byte_sse2(&row[..full_bytes.min(byte_len)]) }.is_some() {
        return false;
    }
    if width & 7 == 0 {
        return full_bytes <= byte_len;
    }
    full_bytes < byte_len && (row[full_bytes] & bitset_tail_mask(width)) == bitset_tail_mask(width)
}

#[target_feature(enable = "sse2")]
unsafe fn bitset_row_first_set_sse2(width: usize, row: &[u8]) -> Option<usize> {
    if width == 0 {
        return None;
    }
    let byte_len = bitset_row_bytes(width).min(row.len());
    if byte_len == 0 {
        return None;
    }
    let full_bytes = width / 8;
    if let Some(byte_index) = unsafe { first_nonzero_byte_sse2(&row[..full_bytes.min(byte_len)]) } {
        return Some(byte_index * 8 + row[byte_index].trailing_zeros() as usize);
    }
    if width & 7 == 0 || full_bytes >= byte_len {
        return None;
    }
    let tail = row[full_bytes] & bitset_tail_mask(width);
    (tail != 0).then_some(full_bytes * 8 + tail.trailing_zeros() as usize)
}

#[target_feature(enable = "sse2")]
unsafe fn first_nonzero_byte_sse2(values: &[u8]) -> Option<usize> {
    let simd_len = values.len() & !15;
    let zero = _mm_setzero_si128();
    let mut x = 0usize;
    while x < simd_len {
        let value = unsafe { _mm_loadu_si128(values.as_ptr().add(x) as *const __m128i) };
        let zero_mask = _mm_movemask_epi8(_mm_cmpeq_epi8(value, zero)) as u32;
        if zero_mask != u16::MAX as u32 {
            return Some(x + (!zero_mask & u16::MAX as u32).trailing_zeros() as usize);
        }
        x += 16;
    }
    values[x..]
        .iter()
        .position(|value| *value != 0)
        .map(|offset| x + offset)
}

#[target_feature(enable = "sse2")]
unsafe fn first_not_full_byte_sse2(values: &[u8]) -> Option<usize> {
    let simd_len = values.len() & !15;
    let full = _mm_set1_epi8(-1);
    let mut x = 0usize;
    while x < simd_len {
        let value = unsafe { _mm_loadu_si128(values.as_ptr().add(x) as *const __m128i) };
        let full_mask = _mm_movemask_epi8(_mm_cmpeq_epi8(value, full)) as u32;
        if full_mask != u16::MAX as u32 {
            return Some(x + (!full_mask & u16::MAX as u32).trailing_zeros() as usize);
        }
        x += 16;
    }
    values[x..]
        .iter()
        .position(|value| *value != u8::MAX)
        .map(|offset| x + offset)
}

#[inline]
fn bitset_row_bytes(width: usize) -> usize {
    width.saturating_add(7) / 8
}

#[inline]
fn bitset_tail_mask(width: usize) -> u8 {
    let bits = width & 7;
    if bits == 0 {
        u8::MAX
    } else {
        (1u8 << bits) - 1
    }
}
