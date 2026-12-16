#[cfg(all(
    feature = "neon",
    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
))]
use super::neon;

#[cfg(not(all(
    feature = "x86",
    any(target_arch = "x86", target_arch = "x86_64"),
    not(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))
)))]
pub(in crate::components) fn next_foreground_run(
    row: &[u8],
    x: usize,
    width: usize,
) -> Option<(usize, usize)> {
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    if eidos_frame::neon_ready() {
        return neon::next_foreground_run(row, x, width);
    }
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if let Some(scan) = super::rvv::pick() {
        return super::rvv::next_foreground_run(scan, row, x, width);
    }
    #[allow(unreachable_code)]
    next_foreground_run_scalar(row, x, width)
}

/// Backend of the run-scan [`next_foreground_run`] runs on this target.
#[cfg(not(all(
    feature = "x86",
    any(target_arch = "x86", target_arch = "x86_64"),
    not(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))
)))]
pub(in crate::components) fn next_foreground_run_backend() -> eidos_core::CvBackendKind {
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    let neon = eidos_frame::neon_ready();
    #[cfg(not(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    )))]
    let neon = false;
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    if super::rvv::pick() == Some(super::rvv::Scan::Lanes) {
        return eidos_core::CvBackendKind::Rvv;
    }
    if neon {
        eidos_frame::NEON_BACKEND
    } else {
        eidos_core::CvBackendKind::Scalar
    }
}

#[cfg(not(all(
    feature = "x86",
    any(target_arch = "x86", target_arch = "x86_64"),
    not(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))
)))]
const WORD_BYTES: usize = core::mem::size_of::<usize>();

#[cfg(all(
    target_endian = "little",
    not(all(
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64"),
        not(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ))
    ))
))]
const WORD_LO: usize = usize::MAX / 255;

#[cfg(all(
    target_endian = "little",
    not(all(
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64"),
        not(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ))
    ))
))]
const WORD_HI: usize = WORD_LO << 7;

#[cfg(not(all(
    feature = "x86",
    any(target_arch = "x86", target_arch = "x86_64"),
    not(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))
)))]
#[inline]
fn find_first_nonzero_word(slice: &[u8]) -> Option<usize> {
    // SAFETY: every bit pattern is a valid `usize`, and `align_to` splits
    // `slice` into prefix, aligned `&[usize]` words, and suffix strictly
    // inside `slice`.
    #[allow(unsafe_code)]
    let (prefix, words, suffix) = unsafe { slice.align_to::<usize>() };
    for (i, &b) in prefix.iter().enumerate() {
        if b != 0 {
            return Some(i);
        }
    }
    let mut offset = prefix.len();
    for &w in words {
        if w != 0 {
            #[cfg(target_endian = "little")]
            let byte_off = (w.trailing_zeros() >> 3) as usize;
            #[cfg(target_endian = "big")]
            let byte_off = (w.leading_zeros() >> 3) as usize;
            return Some(offset + byte_off);
        }
        offset += WORD_BYTES;
    }
    for (i, &b) in suffix.iter().enumerate() {
        if b != 0 {
            return Some(offset + i);
        }
    }
    None
}

#[cfg(not(all(
    feature = "x86",
    any(target_arch = "x86", target_arch = "x86_64"),
    not(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))
)))]
#[inline]
fn find_first_zero_word(slice: &[u8]) -> usize {
    #[cfg(target_endian = "little")]
    {
        // SAFETY: every bit pattern is a valid `usize`, and `align_to` splits
        // `slice` into prefix, aligned `&[usize]` words, and suffix strictly
        // inside `slice`.
        #[allow(unsafe_code)]
        let (prefix, words, suffix) = unsafe { slice.align_to::<usize>() };
        for (i, &b) in prefix.iter().enumerate() {
            if b == 0 {
                return i;
            }
        }
        let mut offset = prefix.len();
        for &w in words {
            let zero_mask = w.wrapping_sub(WORD_LO) & !w & WORD_HI;
            if zero_mask != 0 {
                return offset + ((zero_mask.trailing_zeros() >> 3) as usize);
            }
            offset += WORD_BYTES;
        }
        for (i, &b) in suffix.iter().enumerate() {
            if b == 0 {
                return offset + i;
            }
        }
        slice.len()
    }
    #[cfg(target_endian = "big")]
    {
        slice.iter().position(|&b| b == 0).unwrap_or(slice.len())
    }
}

#[cfg(not(all(
    feature = "x86",
    any(target_arch = "x86", target_arch = "x86_64"),
    not(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))
)))]
pub(in crate::components) fn next_foreground_run_scalar(
    row: &[u8],
    x: usize,
    width: usize,
) -> Option<(usize, usize)> {
    let end = width.min(row.len());
    if x >= end {
        return None;
    }
    let slice = &row[..end];
    let start = x + find_first_nonzero_word(&slice[x..])?;
    let run_len = find_first_zero_word(&slice[start..]);
    Some((start, start + run_len))
}

#[inline(always)]
pub(in crate::components) fn next_bitmask_foreground_run(
    words: &[u64],
    width: usize,
    x: usize,
) -> Option<(usize, usize)> {
    if x >= width {
        return None;
    }
    let mut word_index = x >> 6;
    let mut word = *words.get(word_index)? & (!0u64 << (x & 63));
    while word == 0 {
        word_index += 1;
        if word_index >= words.len() {
            return None;
        }
        word = words[word_index];
    }
    let start = ((word_index << 6) + word.trailing_zeros() as usize).min(width);
    if start >= width {
        return None;
    }

    let mut end_word = word & (!0u64 << (start & 63));
    let mut valid_mask = !0u64 << (start & 63);
    loop {
        let zero_bits = !end_word & valid_mask;
        if zero_bits != 0 {
            let end = ((word_index << 6) + zero_bits.trailing_zeros() as usize).min(width);
            return Some((start, end));
        }
        word_index += 1;
        if word_index >= words.len() {
            return Some((start, width));
        }
        end_word = words[word_index];
        valid_mask = !0u64;
    }
}

#[inline(always)]
pub(in crate::components) fn next_bitmask_foreground_run_full_words(
    words: &[u64],
    width: usize,
    x: usize,
) -> Option<(usize, usize)> {
    debug_assert_eq!(width & 63, 0);
    if x >= width {
        return None;
    }
    let word_count = width >> 6;
    let mut word_index = x >> 6;
    let mut word = words[word_index] & (!0u64 << (x & 63));
    while word == 0 {
        word_index += 1;
        if word_index >= word_count {
            return None;
        }
        word = words[word_index];
    }
    let start = (word_index << 6) + word.trailing_zeros() as usize;

    let start_bit = start & 63;
    let first_run_len = (word >> start_bit).trailing_ones() as usize;
    if start_bit + first_run_len < 64 {
        return Some((start, start + first_run_len));
    }

    loop {
        word_index += 1;
        if word_index >= word_count {
            return Some((start, width));
        }
        word = words[word_index];
        if word != !0u64 {
            return Some((start, (word_index << 6) + word.trailing_ones() as usize));
        }
    }
}

pub(in crate::components) fn block_pair_is_background(row: &[u8], x: usize, width: usize) -> bool {
    row[x] == 0 && (x + 1 >= width || row[x + 1] == 0)
}

#[cfg(all(
    test,
    not(all(
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64"),
        not(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ))
    ))
))]
mod tests {
    use super::next_foreground_run_scalar;

    fn naive_next_run(row: &[u8], mut x: usize, width: usize) -> Option<(usize, usize)> {
        let end = width.min(row.len());
        while x < end && row[x] == 0 {
            x += 1;
        }
        if x >= end {
            return None;
        }
        let start = x;
        while x < end && row[x] != 0 {
            x += 1;
        }
        Some((start, x))
    }

    #[test]
    fn word_skip_matches_naive_across_alignments_and_byte_values() {
        let mut buf = [0u8; 96];
        let vals = [0u8, 1, 2, 127, 128, 254, 255];
        let mut state = 0xCAFE_BABE_1234_5679u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };

        for align in 0..8 {
            for len in [0usize, 1, 3, 4, 7, 8, 9, 15, 16, 31, 32, 63, 77] {
                let row = &mut buf[align..align + len];
                // All zeros, all 255, all 1, all 128, and random patterns.
                for mode in 0..6 {
                    for (i, slot) in row.iter_mut().enumerate() {
                        *slot = match mode {
                            0 => 0,
                            1 => 255,
                            2 => 1,
                            3 => 128,
                            4 => {
                                if next() % 7 == 0 {
                                    vals[(next() as usize) % vals.len()]
                                } else {
                                    0
                                }
                            }
                            _ => {
                                if (i + align) % 5 == 0 {
                                    0
                                } else {
                                    vals[1 + (next() as usize) % (vals.len() - 1)]
                                }
                            }
                        };
                    }
                    let mut x = 0;
                    loop {
                        let got = next_foreground_run_scalar(row, x, len);
                        let want = naive_next_run(row, x, len);
                        assert_eq!(got, want, "align={align} len={len} mode={mode} x={x}");
                        match got {
                            Some((_, end)) => x = end,
                            None => break,
                        }
                    }
                }
            }
        }
    }
}
