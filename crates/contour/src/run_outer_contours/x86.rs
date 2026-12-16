#![allow(unsafe_code)]

//! The run quad tracer's neighbour codes in AVX2: after a paint, each
//! pixel's 8-neighbour occupancy byte (bit `d` set when the neighbour in
//! direction `d` is foreground) for the painted rows, from the foreground
//! bit rows (expanded to 0/1 bytes) and eight shifted byte loads, 32 pixels
//! a step, so a border step reads one byte instead of assembling its 3x3
//! window. As the RVV lanes (`rvv.rs`). The codes are integer and are the
//! scalar window's neighbour bits, so the walk takes the same steps. A CPU
//! without AVX2 walks the scalar windows.

use core::arch::x86_64::{
    __m256i, _mm256_and_si256, _mm256_cmpeq_epi8, _mm256_loadu_si256, _mm256_min_epu8,
    _mm256_or_si256, _mm256_set1_epi8, _mm256_set1_epi32, _mm256_set1_epi64x, _mm256_setr_epi8,
    _mm256_shuffle_epi8, _mm256_slli_epi16, _mm256_storeu_si256,
};

#[cfg(not(test))]
#[inline]
pub(super) fn available() -> bool {
    eidos_core::x86_feature_detected!("avx2")
}

/// One padded plane row expanded from its foreground bits (`bits`, `pitch`
/// bits) to 0/1 bytes in `out[1..=pitch]`; `out[0]` and `out[pitch + 1]`
/// stay as they are.
///
/// # Safety
/// `bits` holds `pitch / 8` bytes, `out` `pitch + 2`; `pitch` is a multiple
/// of 64 (so of the 32 pixels a step).
#[target_feature(enable = "avx2")]
unsafe fn expand_row(bits: *const u8, pitch: usize, out: *mut u8) {
    // Each 128-bit half takes two of the word's four bytes, eight times.
    let spread = _mm256_setr_epi8(
        0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3, 3,
        3, 3,
    );
    let select = _mm256_set1_epi64x(0x8040_2010_0804_0201_u64 as i64);
    let one = _mm256_set1_epi8(1);
    let mut x = 0;
    while x < pitch {
        // SAFETY (caller): bytes `x / 8..x / 8 + 4` of the bit row and bytes
        // `x + 1..x + 33` of `out` are inside them, as `x + 32 <= pitch`.
        unsafe {
            let word = bits.add(x / 8).cast::<i32>().read_unaligned();
            let spread_bits = _mm256_shuffle_epi8(_mm256_set1_epi32(word), spread);
            let set = _mm256_cmpeq_epi8(_mm256_and_si256(spread_bits, select), select);
            _mm256_storeu_si256(out.add(x + 1).cast(), _mm256_min_epu8(set, one));
        }
        x += 32;
    }
}

/// `row[x..x + 32]` shifted left by `SHIFT`, ORed into `code` (the bytes are
/// 0 or 1, so the 16-bit shift stays inside each byte).
///
/// # Safety
/// `row + at` holds 32 bytes.
#[inline]
#[target_feature(enable = "avx2")]
unsafe fn merge<const SHIFT: i32>(code: __m256i, row: *const u8, at: usize) -> __m256i {
    // SAFETY (caller): the 32-byte load is inside the byte row.
    let bytes = unsafe { _mm256_loadu_si256(row.add(at).cast()) };
    _mm256_or_si256(code, _mm256_slli_epi16::<SHIFT>(bytes))
}

/// One row's codes from its byte rows above, at and below (each with a zero
/// byte before pixel 0): bit 0 east, 1 south-east, 2 south, 3 south-west, 4
/// west, 5 north-west, 6 north, 7 north-east (the `DIRECTIONS` order).
///
/// # Safety
/// The byte rows hold `pitch + 2` bytes, `out` `pitch`; `pitch` is a
/// multiple of 32.
#[target_feature(enable = "avx2")]
unsafe fn row_codes(
    above: *const u8,
    middle: *const u8,
    below: *const u8,
    pitch: usize,
    out: *mut u8,
) {
    let mut x = 0;
    while x < pitch {
        // SAFETY (caller): `x + 32 <= pitch`, so the loads at `x..x + 2`
        // read up to byte `x + 34 <= pitch + 2` and the store writes
        // `out[x..x + 32]`.
        unsafe {
            let code = _mm256_loadu_si256(middle.add(x + 2).cast());
            let code = merge::<1>(code, below, x + 2);
            let code = merge::<2>(code, below, x + 1);
            let code = merge::<3>(code, below, x);
            let code = merge::<4>(code, middle, x);
            let code = merge::<5>(code, above, x);
            let code = merge::<6>(code, above, x + 1);
            let code = merge::<7>(code, above, x + 2);
            _mm256_storeu_si256(out.add(x).cast(), code);
        }
        x += 32;
    }
}

/// The neighbour codes of plane rows `rows` (padded row indices, each with
/// a row above and below in the plane) into `codes` (one byte per plane
/// pixel, row pitch `pitch` pixels), from the foreground bytes `foreground`
/// (`pitch / 8` bytes a row). `bytes` is scratch.
///
/// # Panics
/// Without AVX2 (the caller checks [`available`]), or when `pitch` is not a
/// multiple of 64 or the rows leave the plane.
pub(super) fn neighbour_codes(
    foreground: &[u8],
    pitch: usize,
    rows: core::ops::Range<usize>,
    codes: &mut [u8],
    bytes: &mut alloc::vec::Vec<u8>,
) {
    assert!(available(), "the caller checks for AVX2");
    let row_bytes = pitch / 8;
    assert!(
        pitch.is_multiple_of(64) && rows.start >= 1,
        "padded plane rows"
    );
    assert!(
        (rows.end + 1) * row_bytes <= foreground.len(),
        "rows inside the plane"
    );
    assert!(rows.end * pitch <= codes.len(), "codes cover the rows");
    let line = pitch + 2;
    // Zeroed every call: the end bytes of each row must be 0.
    bytes.clear();
    bytes.resize(3 * line, 0);
    // SAFETY: AVX2 is present (asserted); every row read lies in
    // `foreground` and every code written in `codes` (asserted); the three
    // byte rows are `line` long with a zero byte at each end.
    unsafe {
        let base = bytes.as_mut_ptr();
        let slot = |r: usize| base.add((r % 3) * line);
        let bits = |r: usize| foreground.as_ptr().add(r * row_bytes);
        expand_row(bits(rows.start - 1), pitch, slot(rows.start - 1));
        expand_row(bits(rows.start), pitch, slot(rows.start));
        for r in rows {
            expand_row(bits(r + 1), pitch, slot(r + 1));
            row_codes(
                slot(r - 1),
                slot(r),
                slot(r + 1),
                pitch,
                codes.as_mut_ptr().add(r * pitch),
            );
        }
    }
}

/// Test builds ask the host CPU: built without `std`, the crate sees only
/// compile-time features and its x86 tests could not reach these kernels
/// (`eidos_accel_conform::host_x86_avx2`).
#[cfg(test)]
pub(super) fn available() -> bool {
    crate::accel::host_x86_avx2()
}

#[cfg(test)]
mod tests {
    use super::{available, neighbour_codes};
    use alloc::vec;

    /// The codes against the eight neighbour bits read one at a time, on
    /// random bit planes of every word width to nine words and rows of one
    /// to five, with the rows outside the refresh left alone.
    #[test]
    fn x86_neighbour_codes_are_the_scalar_bits() {
        assert!(available(), "the x86 lane runs on AVX2 hosts");
        const AROUND: [(isize, isize); 8] = [
            (1, 0),
            (1, 1),
            (0, 1),
            (-1, 1),
            (-1, 0),
            (-1, -1),
            (0, -1),
            (1, -1),
        ];
        let mut state = 0x2545_f491_4f6c_dd1du64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let mut scratch = vec![];
        for words in 1..=9usize {
            for count in 1..=5usize {
                for round in 0..20 {
                    let pitch = words * 64;
                    let plane_rows = count + 2;
                    let mut foreground = vec![0u8; plane_rows * words * 8];
                    for byte in foreground.iter_mut() {
                        // Sparse, even and dense planes.
                        *byte = match round % 3 {
                            0 => next() as u8 & next() as u8 & next() as u8,
                            1 => next() as u8,
                            _ => next() as u8 | next() as u8,
                        };
                    }
                    let mut codes = vec![0xA5u8; plane_rows * pitch];
                    neighbour_codes(&foreground, pitch, 1..count + 1, &mut codes, &mut scratch);
                    let bit = |x: isize, y: isize| -> u8 {
                        if x < 0 || x >= pitch as isize {
                            return 0;
                        }
                        let (x, y) = (x as usize, y as usize);
                        (foreground[y * words * 8 + x / 8] >> (x % 8)) & 1
                    };
                    for y in 0..plane_rows {
                        for x in 0..pitch {
                            let want = if (1..count + 1).contains(&y) {
                                AROUND.iter().enumerate().fold(0u8, |code, (d, &(dx, dy))| {
                                    code | (bit(x as isize + dx, y as isize + dy) << d)
                                })
                            } else {
                                0xA5
                            };
                            assert_eq!(
                                codes[y * pitch + x],
                                want,
                                "{words} words, {count} rows, ({x}, {y})"
                            );
                        }
                    }
                }
            }
        }
    }
}
