#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

#[cfg(target_arch = "aarch64")]
use core::arch::aarch64 as neon_arch;
#[cfg(target_arch = "arm")]
use eidos_frame::armv7::neon as neon_arch;
use neon_arch::{
    uint8x16_t, vceqq_u8, vdupq_n_u8, vget_lane_u64, vld1q_u8, vreinterpret_u64_u8,
    vreinterpretq_u16_u8, vshrn_n_u16,
};

pub(crate) fn next_foreground_run(row: &[u8], x: usize, width: usize) -> Option<(usize, usize)> {
    unsafe { next_foreground_run_neon(row, x, width.min(row.len())) }
}

#[inline(always)]
unsafe fn foreground_nibbles(bytes: uint8x16_t) -> u64 {
    let zero = vdupq_n_u8(0);
    let zero_nibbles = vshrn_n_u16::<4>(vreinterpretq_u16_u8(vceqq_u8(bytes, zero)));
    !vget_lane_u64::<0>(vreinterpret_u64_u8(zero_nibbles))
}

#[inline(always)]
fn first_nibble(mask: u64) -> usize {
    (mask.trailing_zeros() as usize) >> 2
}

unsafe fn next_foreground_run_neon(
    row: &[u8],
    mut x: usize,
    width: usize,
) -> Option<(usize, usize)> {
    while x + 16 <= width {
        let foreground = foreground_nibbles(vld1q_u8(row.as_ptr().add(x)));
        if foreground == 0 {
            x += 16;
            continue;
        }

        let start_lane = first_nibble(foreground);
        let start = x + start_lane;
        let foreground_from_start = foreground & (!0u64 << (start_lane * 4));
        let zero_after_start = (!foreground_from_start) & (!0u64 << (start_lane * 4));
        if zero_after_start != 0 {
            return Some((start, x + first_nibble(zero_after_start)));
        }

        x += 16;
        while x + 16 <= width {
            let foreground = foreground_nibbles(vld1q_u8(row.as_ptr().add(x)));
            if foreground != u64::MAX {
                return Some((start, x + first_nibble(!foreground)));
            }
            x += 16;
        }

        let mut end = x;
        while end < width && row[end] != 0 {
            end += 1;
        }
        return Some((start, end));
    }
    next_foreground_run_scalar(row, x, width)
}

fn next_foreground_run_scalar(row: &[u8], mut x: usize, width: usize) -> Option<(usize, usize)> {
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

#[cfg(test)]
mod tests {
    use super::{next_foreground_run, next_foreground_run_scalar};

    /// The NEON run finder gives the scalar runs from every start, over rows
    /// of random runs (single pixels to whole rows) and every tail width.
    #[test]
    fn neon_foreground_runs_match_scalar() {
        let backend = if cfg!(target_arch = "aarch64") {
            daedalus_accel::Backend::Neon64
        } else {
            daedalus_accel::Backend::Neon32
        };
        let mut pairs = alloc::vec![
            "eidos.mask.connected_components",
            "eidos.mask.component_stats_run_length",
            "eidos.mask.component_stats_run_length_release_workspace",
            "eidos.mask.component_stats_quad_like_candidates",
        ];
        // The block 2x2 scan takes these runs on AArch64 only.
        if cfg!(target_arch = "aarch64") {
            pairs.push("eidos.mask.component_stats_block2x2_run_length");
        }
        let pairs: alloc::vec::Vec<_> = pairs.into_iter().map(|op| (op, backend)).collect();
        crate::accel::conform_all(&pairs, || {
            let mut state = 0x2545_f491_u32;
            let mut next = || {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                state
            };
            for len in (0usize..=72).chain([95, 100, 127, 129, 257]) {
                for _ in 0..20 {
                    let mut row = alloc::vec![0u8; len];
                    let mut x = 0;
                    let scale = [1u32, 4, 20, 300][(next() % 4) as usize];
                    while x < len {
                        let gap = (next() % scale) as usize;
                        let run = 1 + (next() % scale) as usize;
                        x += gap;
                        for p in row.iter_mut().skip(x).take(run) {
                            *p = 1 + (next() % 255) as u8;
                        }
                        x += run;
                    }
                    for start in 0..=len {
                        for width in [len, len.saturating_sub(3)] {
                            assert_eq!(
                                next_foreground_run(&row, start.min(width), width),
                                next_foreground_run_scalar(&row, start.min(width), width),
                                "len {len} start {start} width {width}"
                            );
                        }
                    }
                }
            }
        });
    }
}
