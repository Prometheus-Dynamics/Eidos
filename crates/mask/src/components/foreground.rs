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
pub(in crate::components) fn next_foreground_run_scalar(
    row: &[u8],
    mut x: usize,
    width: usize,
) -> Option<(usize, usize)> {
    while x < width && row[x] == 0 {
        x += 1;
    }
    if x == width {
        return None;
    }
    let start = x;
    while x < width && row[x] != 0 {
        x += 1;
    }
    Some((start, x))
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
