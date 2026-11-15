/// One steady-state radius-3 row (window of seven rows, stride 1) with the
/// column-sum update fused in, on SSE2, 8 pixels per step: each column sum
/// is loaded once, moved by `new_row - old_row`, stored, and its register
/// feeds the window sums directly. `R0` holds the columns `x - 3 .. x + 5`
/// of the step and `R1` the next 8; a copy shifted by `k` lanes is
/// `(R0 >> 2k bytes) | (R1 << 16 - 2k bytes)`, and with pair sums
/// `P = R + (R shifted one lane)` the window is `P0 + P0<<2 + P0<<4 +
/// R0<<6`, instead of seven unaligned loads. `left_edge` runs once columns
/// `0..8` are updated. Returns the column where the caller's bit route
/// resumes; every column below `width` is updated on return.
///
/// # Safety
///
/// SSE2 must be available, `width >= 32`, `offset` in `3..=11`, and every
/// slice at least `width` long: the loop runs while `x + 13 <= width`, so
/// its column loads and stores and its row loads (columns `x + 5 ..
/// x + 13`) and its source loads (`x .. x + 8`) stay below `width`; the
/// tail update stops at `width`.
#[allow(clippy::too_many_arguments)]
#[target_feature(enable = "sse2")]
pub(super) unsafe fn r3_fused_row_compact_runs_sse2(
    src: &[u8],
    new_row: &[u8],
    old_row: &[u8],
    column_sums: &mut [u16],
    width: usize,
    offset: u16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
    left_edge: impl FnOnce(&[u16], &mut usize, &mut CompactRunImage),
) -> usize {
    debug_assert!(width >= 32 && (3..=11).contains(&offset));
    debug_assert!(src.len() >= width && new_row.len() >= width && old_row.len() >= width);
    debug_assert!(column_sums.len() >= width);
    let c = column_sums.as_mut_ptr();
    let (n, o) = (new_row.as_ptr(), old_row.as_ptr());
    let zero = _mm_setzero_si128();
    // SAFETY (each use): `j + 8 <= width`, inside every slice.
    let update8 = |j: usize| unsafe {
        let v = _mm_loadu_si128(c.add(j) as *const __m128i);
        let add = _mm_unpacklo_epi8(_mm_loadl_epi64(n.add(j) as *const __m128i), zero);
        let sub = _mm_unpacklo_epi8(_mm_loadl_epi64(o.add(j) as *const __m128i), zero);
        let v = _mm_sub_epi16(_mm_add_epi16(v, add), sub);
        _mm_storeu_si128(c.add(j) as *mut __m128i, v);
        v
    };
    macro_rules! shifted {
        ($a:expr, $b:expr, $k:literal) => {
            _mm_or_si128(_mm_srli_si128::<{ 2 * $k }>($a), _mm_slli_si128::<{ 16 - 2 * $k }>($b))
        };
    }
    let mut r0 = update8(0);
    left_edge(unsafe { core::slice::from_raw_parts(c, width) }, run_start, runs);
    let half_count = _mm_set1_epi16(24);
    let offset_term = _mm_set1_epi16((offset * 49) as i16);
    let byte_mask = _mm_set1_epi16(255);
    let invert = match polarity {
        ThresholdPolarity::Binary => 0u32,
        ThresholdPolarity::BinaryInv => 0xff,
    };
    let mut x = 3;
    let (mut word, mut filled, mut word_x) = (0u64, 0u32, x);
    while x + 13 <= width {
        let r1 = update8(x + 5);
        let p0 = _mm_add_epi16(r0, shifted!(r0, r1, 1));
        // Lanes 0..3 of the next pair sums (all the shifts read of it).
        let p1 = _mm_add_epi16(r1, _mm_srli_si128::<2>(r1));
        let window = _mm_add_epi16(
            _mm_add_epi16(p0, shifted!(p0, p1, 2)),
            _mm_add_epi16(shifted!(p0, p1, 4), shifted!(r0, r1, 6)),
        );
        let lhs = _mm_add_epi16(window, half_count);
        // SAFETY: `x + 8 <= width <= src.len()`.
        let px = _mm_unpacklo_epi8(unsafe { _mm_loadl_epi64(src.as_ptr().add(x) as *const __m128i) }, zero);
        let upper = _mm_add_epi16(mul_u16_by_49(px), offset_term);
        let mask = _mm_and_si128(_mm_cmpgt_epi16(upper, lhs), byte_mask);
        let lanes = (_mm_movemask_epi8(_mm_packus_epi16(mask, zero)) as u32 & 0xff) ^ invert;
        word |= u64::from(lanes) << filled;
        filled += 8;
        if filled == 64 {
            crate::types::append_bit_runs(word, 64, word_x, run_start, runs);
            word = 0;
            filled = 0;
            word_x = x + 8;
        }
        r0 = r1;
        x += 8;
    }
    if filled != 0 {
        crate::types::append_bit_runs(word, filled as usize, word_x, run_start, runs);
    }
    // Columns from `x + 5` on are not updated yet.
    let mut j = x + 5;
    while j + 8 <= width {
        update8(j);
        j += 8;
    }
    for j in j..width {
        // SAFETY: `j < width`.
        unsafe {
            *c.add(j) = (*c.add(j)).wrapping_add(u16::from(*n.add(j))).wrapping_sub(u16::from(*o.add(j)));
        }
    }
    x
}

/// One steady-state radius-3 row with its column-sum update fused in, on
/// SSE2 ([`r3_fused_row_compact_runs_sse2`]). The caller checks `width >=
/// 32`, `offset` in `2..=10` and every slice at least `width` long. Returns
/// `None` with AVX2, whose plain row after the separate column update is
/// faster (perf, Zen 3: the AVX2 form of this kernel took 10-30% more
/// cycles), and without SSE2.
#[allow(clippy::too_many_arguments)]
pub(crate) fn r3_fused_row_u16(
    src_data: &[u8],
    new_row: &[u8],
    old_row: &[u8],
    column_sums: &mut [u16],
    width: usize,
    offset: i16,
    polarity: ThresholdPolarity,
    run_start: &mut usize,
    runs: &mut CompactRunImage,
    left_edge: impl FnOnce(&[u16], &mut usize, &mut CompactRunImage),
) -> Option<usize> {
    let features = eidos_core::detected_x86_features();
    if features.supports(eidos_core::X86Feature::Avx2) || !features.supports(eidos_core::X86Feature::Sse2) {
        return None;
    }
    eidos_frame::backend_tally::note(Backend::X86Sse2, width);
    // SAFETY: SSE2 was detected; the caller checked the widths and the
    // offset the kernel needs.
    Some(unsafe {
        r3_fused_row_compact_runs_sse2(
            src_data,
            new_row,
            old_row,
            column_sums,
            width,
            (offset + 1) as u16,
            polarity,
            run_start,
            runs,
            left_edge,
        )
    })
}

#[cfg(test)]
mod radius3_fused_tests {
    use super::*;

    /// The SSE2 fused row (taken only without AVX2, so called directly
    /// here) against the column update followed by the scalar bit route:
    /// the same runs and the same column sums, across step counts, tails,
    /// offsets and polarities.
    #[test]
    fn sse2_fused_rows_match_the_update_then_the_bit_route() {
        if !eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
            return;
        }
        let mut seed = 1u32;
        let mut next = move || {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (seed >> 16) as u8
        };
        for width in [32usize, 33, 39, 40, 41, 47, 48, 64, 77, 131, 200, 643] {
            for offset in [2i16, 7, 10] {
                for polarity in [ThresholdPolarity::Binary, ThresholdPolarity::BinaryInv] {
                    let src: Vec<u8> = (0..width).map(|_| next() / 4 + 60).collect();
                    let new_row: Vec<u8> = (0..width).map(|_| next()).collect();
                    let old_row: Vec<u8> = (0..width).map(|_| next()).collect();
                    // Seven-row sums that hold `old_row` (so the update stays in range).
                    let sums: Vec<u16> =
                        (0..width).map(|x| u16::from(old_row[x]) + u16::from(next()) * 6).collect();
                    let mut expected_sums = sums.clone();
                    for x in 0..width {
                        expected_sums[x] = expected_sums[x] + u16::from(new_row[x]) - u16::from(old_row[x]);
                    }
                    let (mut expected, mut runs) = (CompactRunImage::default(), CompactRunImage::default());
                    expected.reset_dimensions(width as u32, 1).expect("dimensions");
                    runs.reset_dimensions(width as u32, 1).expect("dimensions");
                    expected.begin_row(0);
                    let mut start = usize::MAX;
                    super::super::adaptive_mean::radius3_row_bits_into_runs::<1>(
                        &src, &expected_sums, width, 7, offset, polarity, 0, width, &mut start, &mut expected,
                    );
                    if start != usize::MAX {
                        expected.push_run_reserved(RowRun { start_x: start as u16, end_x: width as u16 });
                    }
                    expected.end_row(0);
                    let mut got_sums = sums.clone();
                    runs.begin_row(0);
                    let mut start = usize::MAX;
                    // SAFETY: SSE2 checked above; every slice is `width` long.
                    let x = unsafe {
                        r3_fused_row_compact_runs_sse2(
                            &src,
                            &new_row,
                            &old_row,
                            &mut got_sums,
                            width,
                            (offset + 1) as u16,
                            polarity,
                            &mut start,
                            &mut runs,
                            |s, start, runs| {
                                super::super::adaptive_mean::radius3_row_bits_into_runs::<1>(
                                    &src, s, width, 7, offset, polarity, 0, 3, start, runs,
                                )
                            },
                        )
                    };
                    super::super::adaptive_mean::radius3_row_bits_into_runs::<1>(
                        &src, &got_sums, width, 7, offset, polarity, x, width, &mut start, &mut runs,
                    );
                    if start != usize::MAX {
                        runs.push_run_reserved(RowRun { start_x: start as u16, end_x: width as u16 });
                    }
                    runs.end_row(0);
                    let label = format!("{width} o{offset} {polarity:?}");
                    assert_eq!(got_sums, expected_sums, "{label}");
                    assert_eq!(runs.runs(), expected.runs(), "{label}");
                }
            }
        }
    }
}
