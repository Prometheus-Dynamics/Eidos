#![allow(unsafe_code)]

//! The nearest-code distance of the correction search with x86_64 AVX2 lanes:
//! eight dictionary keys a step (two 256-bit vectors of four `u64` keys),
//! each key's Hamming distance to `key` computed via nibble `vpshufb` +
//! `vpsadbw`, folded into a running minimum. Pure AVX2 (no separate `popcnt`
//! CPUID gate), exact for every 64-bit key.

use core::arch::x86_64::*;

#[inline]
fn avx2() -> bool {
    #[cfg(test)]
    {
        crate::accel::host_x86_avx2()
    }
    #[cfg(not(test))]
    {
        eidos_core::x86_feature_detected!("avx2")
    }
}

/// The smallest `(key ^ code).count_ones()` over `codes`, `u32::MAX` when
/// `codes` is empty: the scalar `min` of the bucket scans, exactly.
#[inline]
pub(super) fn min_distance(codes: &[u64], key: u64) -> u32 {
    if codes.len() >= 4 && avx2() {
        let blocks = codes.len() / 4;
        // SAFETY: AVX2 is present (checked above); `min_blocks` reads only
        // `blocks * 4 <= codes.len()` `u64` elements.
        let mut best = unsafe { min_blocks(codes.as_ptr(), blocks, key) };
        for &code in &codes[blocks * 4..] {
            best = best.min((key ^ code).count_ones());
        }
        return best;
    }
    codes
        .iter()
        .map(|&code| (code ^ key).count_ones())
        .min()
        .unwrap_or(u32::MAX)
}

#[target_feature(enable = "avx2")]
unsafe fn min_blocks(codes: *const u64, blocks: usize, key: u64) -> u32 {
    unsafe {
        let key_v = _mm256_set1_epi64x(key as i64);
        let low_mask = _mm256_set1_epi8(0x0f);
        let zero = _mm256_setzero_si256();
        let lut = _mm256_setr_epi8(
            0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4, // lane 0
            0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4, // lane 1
        );
        let mut best = _mm256_set1_epi64x(65);
        macro_rules! popcnt4 {
            ($ptr:expr) => {{
                let x = _mm256_xor_si256(_mm256_loadu_si256($ptr.cast()), key_v);
                let lo = _mm256_shuffle_epi8(lut, _mm256_and_si256(x, low_mask));
                let hi =
                    _mm256_shuffle_epi8(lut, _mm256_and_si256(_mm256_srli_epi16::<4>(x), low_mask));
                _mm256_sad_epu8(_mm256_add_epi8(lo, hi), zero)
            }};
        }
        let mut i = 0usize;
        while i + 2 <= blocks {
            let c0 = popcnt4!(codes.add(i * 4));
            let c1 = popcnt4!(codes.add((i + 1) * 4));
            best = _mm256_min_epu32(best, _mm256_min_epu32(c0, c1));
            i += 2;
        }
        if i < blocks {
            let c = popcnt4!(codes.add(i * 4));
            best = _mm256_min_epu32(best, c);
        }
        // Each 64-bit lane holds its key's popcount in the low 32 bits (0..=64);
        // the high 32 bits of each 64-bit lane are 0, so extract the four 64-bit
        // lanes directly.
        let mut lanes = [0u64; 4];
        _mm256_storeu_si256(lanes.as_mut_ptr().cast(), best);
        lanes[0].min(lanes[1]).min(lanes[2]).min(lanes[3]) as u32
    }
}

#[cfg(test)]
mod tests {
    use super::min_distance;

    #[test]
    fn x86_min_distance_matches_the_scalar_scan() {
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
                let codes: alloc::vec::Vec<u64> = (0..len).map(|_| next() & mask).collect();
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
