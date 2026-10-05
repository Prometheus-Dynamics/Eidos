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

/// Selects the run-scan kernel for this CPU and the backend it runs.
pub(crate) fn best_next_foreground_run() -> (NextForegroundRunFn, eidos_core::CvBackendKind) {
    let features = eidos_core::detected_x86_features();
    if features.supports(eidos_core::X86Feature::Avx2) {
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
