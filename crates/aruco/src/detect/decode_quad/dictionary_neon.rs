#![allow(unsafe_code)]

//! The nearest-code distance of the correction search with NEON lanes:
//! sixteen dictionary keys a step, each key's Hamming distance to the read
//! key as `cnt` over the 64-bit XOR and three pairwise byte adds, the
//! sixteen distances folded into a running byte minimum. A distance is at
//! most 64, so every byte sum is exact. Written, untested on board.

use core::arch::aarch64::*;

/// The smallest `(key ^ code).count_ones()` over `codes`, `u32::MAX` when
/// `codes` is empty: the scalar `min` of the bucket scans, exactly.
#[inline]
pub(super) fn min_distance(codes: &[u64], key: u64) -> u32 {
    let blocks = codes.len() / 16;
    let mut best = if blocks == 0 {
        u32::MAX
    } else {
        // SAFETY: NEON is part of the AArch64 base ISA; the kernel loads
        // whole groups of sixteen keys inside `codes`.
        u32::from(unsafe { min_blocks(codes.as_ptr(), blocks, key) })
    };
    for code in &codes[blocks * 16..] {
        best = best.min((key ^ code).count_ones());
    }
    best
}

#[target_feature(enable = "neon")]
unsafe fn min_blocks(codes: *const u64, blocks: usize, key: u64) -> u8 {
    unsafe {
        let key = vdupq_n_u64(key);
        let mut best = vdupq_n_u8(u8::MAX);
        for block in 0..blocks {
            let at = codes.add(block * 16);
            // Two keys a vector: the bit counts of their XOR bytes.
            let bits = |pair: usize| {
                vcntq_u8(vreinterpretq_u8_u64(veorq_u64(
                    vld1q_u64(at.add(pair * 2)),
                    key,
                )))
            };
            // Each pairwise add halves the bytes per key: 8, 4, 2, then 1
            // byte per key, keys in order.
            let half = |first: usize| {
                vpaddq_u8(
                    vpaddq_u8(bits(first), bits(first + 1)),
                    vpaddq_u8(bits(first + 2), bits(first + 3)),
                )
            };
            let distances = vpaddq_u8(half(0), half(4));
            best = vminq_u8(best, distances);
        }
        vminvq_u8(best)
    }
}

#[cfg(test)]
mod tests {
    use super::min_distance;

    #[test]
    fn neon_min_distance_matches_the_scalar_scan() {
        let mut state = 0x1234_5678_9abc_def1u64;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for len in (0usize..=40).chain([63, 64, 65, 200]) {
            for round in 0..30 {
                let mask = [u64::MAX, (1 << 36) - 1, 0xff, 0][round % 4];
                let codes: Vec<u64> = (0..len).map(|_| next() & mask).collect();
                let key = next() & mask;
                let want = codes
                    .iter()
                    .map(|code| (key ^ code).count_ones())
                    .min()
                    .unwrap_or(u32::MAX);
                assert_eq!(min_distance(&codes, key), want, "len {len} round {round}");
            }
        }
    }
}
