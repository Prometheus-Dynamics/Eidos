#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

type NextForegroundRunFn = fn(&[u8], usize, usize) -> Option<(usize, usize)>;

#[cfg(target_arch = "x86")]
use core::arch::x86::{
    __m128i, __m256i, _mm_cmpeq_epi8, _mm_loadu_si128, _mm_movemask_epi8, _mm_setzero_si128,
    _mm256_cmpeq_epi8, _mm256_loadu_si256, _mm256_movemask_epi8, _mm256_setzero_si256,
};
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::{
    __m128i, __m256i, _mm_cmpeq_epi8, _mm_loadu_si128, _mm_movemask_epi8, _mm_setzero_si128,
    _mm256_cmpeq_epi8, _mm256_loadu_si256, _mm256_movemask_epi8, _mm256_setzero_si256,
};

#[cfg(not(test))]
#[inline]
fn avx2(features: eidos_core::X86FeatureSet) -> bool {
    features.supports(eidos_core::X86Feature::Avx2)
}

/// Selects the run-scan kernel for this CPU and the backend it runs.
pub(crate) fn best_next_foreground_run() -> (NextForegroundRunFn, eidos_core::CvBackendKind) {
    let features = eidos_core::detected_x86_features();
    if avx2(features) {
        return (
            next_foreground_run_avx2_checked,
            eidos_core::CvBackendKind::X86Avx2,
        );
    }
    if !features.supports(eidos_core::X86Feature::Sse2) {
        return (
            next_foreground_run_scalar,
            eidos_core::CvBackendKind::Scalar,
        );
    }
    (
        next_foreground_run_sse2_checked,
        eidos_core::CvBackendKind::X86Sse2,
    )
}

fn next_foreground_run_avx2_checked(row: &[u8], x: usize, width: usize) -> Option<(usize, usize)> {
    unsafe { next_foreground_run_avx2(row, x, width) }
}

fn next_foreground_run_sse2_checked(row: &[u8], x: usize, width: usize) -> Option<(usize, usize)> {
    unsafe { next_foreground_run_sse2(row, x, width) }
}

#[target_feature(enable = "avx2")]
unsafe fn next_foreground_run_avx2(
    row: &[u8],
    mut x: usize,
    width: usize,
) -> Option<(usize, usize)> {
    let zero = _mm256_setzero_si256();
    while x + 32 <= width {
        let bytes = _mm256_loadu_si256(row.as_ptr().add(x).cast::<__m256i>());
        let eq_zero = _mm256_cmpeq_epi8(bytes, zero);
        let zero_mask = _mm256_movemask_epi8(eq_zero) as u32;
        if zero_mask == u32::MAX {
            x += 32;
            continue;
        }

        let nonzero_mask = !zero_mask;
        let start_lane = nonzero_mask.trailing_zeros() as usize;
        let start = x + start_lane;
        let zero_after_start = zero_mask & (!0u32 << start_lane);
        if zero_after_start != 0 {
            let end = x + zero_after_start.trailing_zeros() as usize;
            return Some((start, end));
        }

        x += 32;
        while x + 32 <= width {
            let bytes = _mm256_loadu_si256(row.as_ptr().add(x).cast::<__m256i>());
            let eq_zero = _mm256_cmpeq_epi8(bytes, zero);
            let zero_mask = _mm256_movemask_epi8(eq_zero) as u32;
            if zero_mask != 0 {
                return Some((start, x + zero_mask.trailing_zeros() as usize));
            }
            x += 32;
        }

        let mut end = x;
        while end < width && row[end] != 0 {
            end += 1;
        }
        return Some((start, end));
    }
    next_foreground_run_sse2(row, x, width)
}

#[target_feature(enable = "sse2")]
unsafe fn next_foreground_run_sse2(
    row: &[u8],
    mut x: usize,
    width: usize,
) -> Option<(usize, usize)> {
    let zero = _mm_setzero_si128();
    while x + 16 <= width {
        let bytes = _mm_loadu_si128(row.as_ptr().add(x).cast::<__m128i>());
        let eq_zero = _mm_cmpeq_epi8(bytes, zero);
        let zero_mask = _mm_movemask_epi8(eq_zero) as u32 & 0xffff;
        if zero_mask == 0xffff {
            x += 16;
            continue;
        }

        let nonzero_mask = (!zero_mask) & 0xffff;
        let start_lane = nonzero_mask.trailing_zeros() as usize;
        let start = x + start_lane;
        let zero_after_start = zero_mask & (!0u32 << start_lane);
        if zero_after_start != 0 {
            let end = x + zero_after_start.trailing_zeros() as usize;
            return Some((start, end));
        }

        x += 16;
        while x + 16 <= width {
            let bytes = _mm_loadu_si128(row.as_ptr().add(x).cast::<__m128i>());
            let eq_zero = _mm_cmpeq_epi8(bytes, zero);
            let zero_mask = _mm_movemask_epi8(eq_zero) as u32 & 0xffff;
            if zero_mask != 0 {
                return Some((start, x + zero_mask.trailing_zeros() as usize));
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

/// Test builds ask the host CPU: built without `std`, the crate sees only
/// compile-time features and its x86 tests could not reach these kernels
/// (`eidos_accel_conform::host_x86_avx2`).
#[cfg(test)]
fn avx2(_: eidos_core::X86FeatureSet) -> bool {
    crate::accel::host_x86_avx2()
}

#[cfg(test)]
mod tests {
    use super::{
        best_next_foreground_run, next_foreground_run_avx2_checked, next_foreground_run_scalar,
        next_foreground_run_sse2_checked,
    };

    /// The AVX2 and SSE2 run finders (and the one this CPU selects) give
    /// the scalar runs from every start, over rows of random runs (single
    /// pixels to whole rows) at every width to 72 and longer odd ones.
    #[test]
    fn x86_foreground_runs_match_scalar() {
        assert!(
            crate::accel::host_x86_avx2(),
            "the x86 lane runs on AVX2 hosts"
        );
        let pairs = [
            "eidos.mask.connected_components",
            "eidos.mask.component_stats_run_length",
            "eidos.mask.component_stats_run_length_release_workspace",
            "eidos.mask.component_stats_block2x2_run_length",
            "eidos.mask.component_stats_quad_like_candidates",
        ]
        .map(|op| (op, daedalus_accel::Backend::X86Avx2));
        crate::accel::conform_all(&pairs, || {
            let (selected, _) = best_next_foreground_run();
            let mut state = 0x2545_f491_u32;
            let mut next = || {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                state
            };
            for len in (0usize..=72).chain([95, 100, 127, 129, 257, 513]) {
                for _ in 0..12 {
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
                            let at = start.min(width);
                            let want = next_foreground_run_scalar(&row, at, width);
                            let case = || format!("len {len} start {start} width {width}");
                            assert_eq!(
                                next_foreground_run_avx2_checked(&row, at, width),
                                want,
                                "avx2 {}",
                                case()
                            );
                            assert_eq!(
                                next_foreground_run_sse2_checked(&row, at, width),
                                want,
                                "sse2 {}",
                                case()
                            );
                            assert_eq!(selected(&row, at, width), want, "selected {}", case());
                        }
                    }
                }
            }
        });
    }
}
