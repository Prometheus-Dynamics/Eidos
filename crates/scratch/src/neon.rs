#![allow(unsafe_code)]

#[cfg(target_arch = "arm")]
use crate::armv7::{uint8x16_t, vld1q_u8, vmaxvq_u8, vminvq_u8};
#[allow(unused_imports)]
use crate::prelude::*;
#[cfg(target_arch = "aarch64")]
use core::arch::aarch64::{uint8x16_t, vld1q_u8, vmaxvq_u8, vminvq_u8};

/// Whether the kernels may run: always on aarch64, on 32-bit ARM when the
/// core has NEON. Each entry returns `None` (not handled) otherwise.
#[inline(always)]
fn ready() -> bool {
    #[cfg(target_arch = "arm")]
    {
        crate::armv7::available()
    }
    #[cfg(target_arch = "aarch64")]
    {
        true
    }
}

pub(crate) fn bitset_row_has_any_set(width: usize, row: &[u8]) -> Option<bool> {
    if !ready() {
        return None;
    }
    Some(unsafe { bitset_row_has_any_set_neon(width, row) })
}

pub(crate) fn bitset_row_all_set(width: usize, row: &[u8]) -> Option<bool> {
    if !ready() {
        return None;
    }
    Some(unsafe { bitset_row_all_set_neon(width, row) })
}

pub(crate) fn bitset_row_first_set(width: usize, row: &[u8]) -> Option<Option<usize>> {
    if !ready() {
        return None;
    }
    Some(unsafe { bitset_row_first_set_neon(width, row) })
}

unsafe fn bitset_row_has_any_set_neon(width: usize, row: &[u8]) -> bool {
    if width == 0 {
        return false;
    }
    let byte_len = bitset_row_bytes(width).min(row.len());
    if byte_len == 0 {
        return false;
    }
    let full_bytes = width / 8;
    if unsafe { first_nonzero_byte_neon(&row[..full_bytes.min(byte_len)]) }.is_some() {
        return true;
    }
    if width & 7 == 0 || full_bytes >= byte_len {
        return false;
    }
    (row[full_bytes] & bitset_tail_mask(width)) != 0
}

unsafe fn bitset_row_all_set_neon(width: usize, row: &[u8]) -> bool {
    if width == 0 {
        return false;
    }
    let byte_len = bitset_row_bytes(width).min(row.len());
    if byte_len == 0 {
        return false;
    }
    let full_bytes = width / 8;
    if unsafe { first_not_full_byte_neon(&row[..full_bytes.min(byte_len)]) }.is_some() {
        return false;
    }
    if width & 7 == 0 {
        return full_bytes <= byte_len;
    }
    full_bytes < byte_len && (row[full_bytes] & bitset_tail_mask(width)) == bitset_tail_mask(width)
}

unsafe fn bitset_row_first_set_neon(width: usize, row: &[u8]) -> Option<usize> {
    if width == 0 {
        return None;
    }
    let byte_len = bitset_row_bytes(width).min(row.len());
    if byte_len == 0 {
        return None;
    }
    let full_bytes = width / 8;
    if let Some(byte_index) = unsafe { first_nonzero_byte_neon(&row[..full_bytes.min(byte_len)]) } {
        return Some(byte_index * 8 + row[byte_index].trailing_zeros() as usize);
    }
    if width & 7 == 0 || full_bytes >= byte_len {
        return None;
    }
    let tail = row[full_bytes] & bitset_tail_mask(width);
    (tail != 0).then_some(full_bytes * 8 + tail.trailing_zeros() as usize)
}

#[inline]
unsafe fn load_u8x16(values: &[u8], x: usize) -> uint8x16_t {
    unsafe { vld1q_u8(values.as_ptr().add(x)) }
}

unsafe fn first_nonzero_byte_neon(values: &[u8]) -> Option<usize> {
    let simd_len = values.len() & !15;
    let mut x = 0usize;
    while x < simd_len {
        let value = unsafe { load_u8x16(values, x) };
        if unsafe { vmaxvq_u8(value) } != 0 {
            return values[x..x + 16]
                .iter()
                .position(|value| *value != 0)
                .map(|offset| x + offset);
        }
        x += 16;
    }
    values[x..]
        .iter()
        .position(|value| *value != 0)
        .map(|offset| x + offset)
}

unsafe fn first_not_full_byte_neon(values: &[u8]) -> Option<usize> {
    let simd_len = values.len() & !15;
    let mut x = 0usize;
    while x < simd_len {
        let value = unsafe { load_u8x16(values, x) };
        if unsafe { vminvq_u8(value) } != u8::MAX {
            return values[x..x + 16]
                .iter()
                .position(|value| *value != u8::MAX)
                .map(|offset| x + offset);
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

#[cfg(test)]
mod tests {
    use super::*;

    fn row_for_width(width: usize, seed: usize) -> Vec<u8> {
        let byte_len = bitset_row_bytes(width).saturating_add(4);
        (0..byte_len)
            .map(|index| ((index * 37 + seed * 11 + 5) & 0xff) as u8)
            .collect()
    }

    fn masked_row(width: usize, seed: usize) -> Vec<u8> {
        let mut row = row_for_width(width, seed);
        if width & 7 != 0 {
            let tail = width / 8;
            if tail < row.len() {
                row[tail] &= bitset_tail_mask(width);
            }
        }
        row
    }

    fn first_set_oracle(width: usize, row: &[u8]) -> Option<usize> {
        let byte_len = bitset_row_bytes(width).min(row.len());
        for bit in 0..width {
            let byte = bit / 8;
            if byte >= byte_len {
                return None;
            }
            if row[byte] & (1 << (bit & 7)) != 0 {
                return Some(bit);
            }
        }
        None
    }

    fn all_set_oracle(width: usize, row: &[u8]) -> bool {
        width > 0
            && (0..width).all(|bit| {
                let byte = bit / 8;
                byte < row.len() && row[byte] & (1 << (bit & 7)) != 0
            })
    }

    #[test]
    fn neon_bitset_row_queries_match_scalar_oracles_for_tail_widths() {
        if !ready() {
            return;
        }
        crate::accel::conform_all(
            &[
                (
                    "eidos.scratch.bitset_row_scan",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.scratch.bitset_row_scan",
                    daedalus_accel::Backend::Neon64,
                ),
            ],
            || {
                for width in [
                    0usize, 1, 2, 7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 128, 129, 1920,
                ] {
                    for seed in [0usize, 1, 7, 23] {
                        let row = masked_row(width, seed);
                        let first = first_set_oracle(width, &row);
                        assert_eq!(
                            bitset_row_has_any_set(width, &row),
                            Some(first.is_some()),
                            "has-any width {width}, seed {seed}"
                        );
                        assert_eq!(
                            bitset_row_all_set(width, &row),
                            Some(all_set_oracle(width, &row)),
                            "all-set width {width}, seed {seed}"
                        );
                        assert_eq!(
                            bitset_row_first_set(width, &row),
                            Some(first),
                            "first-set width {width}, seed {seed}"
                        );
                    }

                    let zero = vec![0u8; bitset_row_bytes(width).saturating_add(4)];
                    assert_eq!(bitset_row_has_any_set(width, &zero), Some(false));
                    assert_eq!(bitset_row_all_set(width, &zero), Some(false));
                    assert_eq!(bitset_row_first_set(width, &zero), Some(None));

                    let mut full = vec![u8::MAX; bitset_row_bytes(width).saturating_add(4)];
                    if width & 7 != 0 {
                        full[width / 8] = bitset_tail_mask(width);
                    }
                    assert_eq!(bitset_row_has_any_set(width, &full), Some(width > 0));
                    assert_eq!(bitset_row_all_set(width, &full), Some(width > 0));
                    assert_eq!(
                        bitset_row_first_set(width, &full),
                        Some((width > 0).then_some(0))
                    );
                }
            },
        );
    }
}
