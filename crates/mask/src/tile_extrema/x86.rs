#![allow(unsafe_code)]

use super::TileCutoffMode;
use crate::types::{ReservedRowRuns, RowRun, append_bit_runs_reserved_u64};

#[allow(unsafe_code, clippy::too_many_arguments)]
#[target_feature(enable = "avx2")]
pub(super) unsafe fn h3_filter_avx2(
    raw_min: &[u8],
    raw_max: &[u8],
    raw_mean: &[u8],
    h_min: &mut [u8],
    h_max: &mut [u8],
    h_mean: &mut [u8],
    tw: usize,
    need_mean: bool,
) -> usize {
    use core::arch::x86_64::*;
    let end = tw - 1;
    let (rmin, rmax, rmean) = (raw_min.as_ptr(), raw_max.as_ptr(), raw_mean.as_ptr());
    let (dmin, dmax, dmean) = (h_min.as_mut_ptr(), h_max.as_mut_ptr(), h_mean.as_mut_ptr());
    macro_rules! h3_step {
        ($at:expr) => {{
            let at = $at;
            let mn_l = _mm256_loadu_si256(rmin.add(at - 1).cast());
            let mn_c = _mm256_loadu_si256(rmin.add(at).cast());
            let mn_r = _mm256_loadu_si256(rmin.add(at + 1).cast());
            _mm256_storeu_si256(
                dmin.add(at).cast(),
                _mm256_min_epu8(_mm256_min_epu8(mn_l, mn_c), mn_r),
            );
            let mx_l = _mm256_loadu_si256(rmax.add(at - 1).cast());
            let mx_c = _mm256_loadu_si256(rmax.add(at).cast());
            let mx_r = _mm256_loadu_si256(rmax.add(at + 1).cast());
            _mm256_storeu_si256(
                dmax.add(at).cast(),
                _mm256_max_epu8(_mm256_max_epu8(mx_l, mx_c), mx_r),
            );
            if need_mean {
                let m_l = _mm256_loadu_si256(rmean.add(at - 1).cast());
                let m_c = _mm256_loadu_si256(rmean.add(at).cast());
                let m_r = _mm256_loadu_si256(rmean.add(at + 1).cast());
                _mm256_storeu_si256(
                    dmean.add(at).cast(),
                    _mm256_avg_epu8(_mm256_avg_epu8(m_l, m_r), m_c),
                );
            }
        }};
    }
    let mut x = 1usize;
    while x + 32 <= end {
        unsafe { h3_step!(x) };
        x += 32;
    }
    if x < end && end >= 33 {
        unsafe { h3_step!(end - 32) };
        return end;
    }
    x
}

#[allow(unsafe_code, clippy::too_many_arguments)]
#[target_feature(enable = "avx2")]
pub(super) unsafe fn v3_cutoffs_avx2(
    h_min_a: &[u8],
    h_min_b: &[u8],
    h_min_c: &[u8],
    h_max_a: &[u8],
    h_max_b: &[u8],
    h_max_c: &[u8],
    h_mean_a: &[u8],
    h_mean_b: &[u8],
    h_mean_c: &[u8],
    cut: &mut [u8],
    tw: usize,
    min_contrast: u8,
    mode: TileCutoffMode,
) -> (usize, bool) {
    use core::arch::x86_64::*;
    let min_c = min_contrast.max(1);
    let sign = _mm256_set1_epi8(-128i8);
    let min_c_minus1_s = _mm256_set1_epi8(min_c.wrapping_sub(1).wrapping_sub(128) as i8);
    let ones = _mm256_set1_epi8(1);
    let zero = _mm256_setzero_si256();
    let mut any_vec = zero;
    let mut x = 0usize;
    match mode {
        TileCutoffMode::GaussianMean { offset } => {
            let off_v = _mm256_set1_epi8(offset as i8);
            let off_m1_s = if offset == 0 {
                zero
            } else {
                _mm256_set1_epi8(offset.wrapping_sub(1).wrapping_sub(128) as i8)
            };
            while x + 32 <= tw {
                unsafe {
                    let nmin = _mm256_min_epu8(
                        _mm256_min_epu8(
                            _mm256_loadu_si256(h_min_a.as_ptr().add(x).cast()),
                            _mm256_loadu_si256(h_min_b.as_ptr().add(x).cast()),
                        ),
                        _mm256_loadu_si256(h_min_c.as_ptr().add(x).cast()),
                    );
                    let nmax = _mm256_max_epu8(
                        _mm256_max_epu8(
                            _mm256_loadu_si256(h_max_a.as_ptr().add(x).cast()),
                            _mm256_loadu_si256(h_max_b.as_ptr().add(x).cast()),
                        ),
                        _mm256_loadu_si256(h_max_c.as_ptr().add(x).cast()),
                    );
                    let range = _mm256_sub_epi8(nmax, nmin);
                    let active = _mm256_cmpgt_epi8(_mm256_xor_si256(range, sign), min_c_minus1_s);
                    if _mm256_testz_si256(active, active) != 0 {
                        _mm256_storeu_si256(cut.as_mut_ptr().add(x).cast(), zero);
                        x += 32;
                        continue;
                    }

                    let ma = _mm256_loadu_si256(h_mean_a.as_ptr().add(x).cast());
                    let mb = _mm256_loadu_si256(h_mean_b.as_ptr().add(x).cast());
                    let mc = _mm256_loadu_si256(h_mean_c.as_ptr().add(x).cast());
                    let bg = _mm256_avg_epu8(_mm256_avg_epu8(ma, mc), mb);
                    let ge_off = if offset == 0 {
                        _mm256_set1_epi8(-1)
                    } else {
                        _mm256_cmpgt_epi8(_mm256_xor_si256(bg, sign), off_m1_s)
                    };
                    let c = _mm256_adds_epu8(_mm256_subs_epu8(bg, off_v), ones);
                    let out = _mm256_and_si256(_mm256_and_si256(c, active), ge_off);
                    any_vec = _mm256_or_si256(any_vec, out);
                    _mm256_storeu_si256(cut.as_mut_ptr().add(x).cast(), out);
                }
                x += 32;
            }
        }
        TileCutoffMode::AdaptiveMean {
            offset,
            range_shift,
        } => {
            let off_v = _mm256_set1_epi8(offset as i8);
            let rs = range_shift.min(5);
            let mask_r = _mm256_set1_epi8((0xFFu8 >> rs) as i8);
            while x + 32 <= tw {
                unsafe {
                    let nmin = _mm256_min_epu8(
                        _mm256_min_epu8(
                            _mm256_loadu_si256(h_min_a.as_ptr().add(x).cast()),
                            _mm256_loadu_si256(h_min_b.as_ptr().add(x).cast()),
                        ),
                        _mm256_loadu_si256(h_min_c.as_ptr().add(x).cast()),
                    );
                    let nmax = _mm256_max_epu8(
                        _mm256_max_epu8(
                            _mm256_loadu_si256(h_max_a.as_ptr().add(x).cast()),
                            _mm256_loadu_si256(h_max_b.as_ptr().add(x).cast()),
                        ),
                        _mm256_loadu_si256(h_max_c.as_ptr().add(x).cast()),
                    );
                    let range = _mm256_sub_epi8(nmax, nmin);
                    let active = _mm256_cmpgt_epi8(_mm256_xor_si256(range, sign), min_c_minus1_s);
                    if _mm256_testz_si256(active, active) != 0 {
                        _mm256_storeu_si256(cut.as_mut_ptr().add(x).cast(), zero);
                        x += 32;
                        continue;
                    }

                    let ma = _mm256_loadu_si256(h_mean_a.as_ptr().add(x).cast());
                    let mb = _mm256_loadu_si256(h_mean_b.as_ptr().add(x).cast());
                    let mc = _mm256_loadu_si256(h_mean_c.as_ptr().add(x).cast());
                    let bg = _mm256_avg_epu8(_mm256_avg_epu8(ma, mc), mb);
                    let r_scaled = match rs {
                        0 => bg,
                        1 => _mm256_and_si256(_mm256_srli_epi16::<1>(bg), mask_r),
                        2 => _mm256_and_si256(_mm256_srli_epi16::<2>(bg), mask_r),
                        3 => _mm256_and_si256(_mm256_srli_epi16::<3>(bg), mask_r),
                        4 => _mm256_and_si256(_mm256_srli_epi16::<4>(bg), mask_r),
                        _ => _mm256_and_si256(_mm256_srli_epi16::<5>(bg), mask_r),
                    };
                    let eff_off = _mm256_min_epu8(off_v, r_scaled);
                    let ge_off = _mm256_cmpeq_epi8(_mm256_min_epu8(bg, eff_off), eff_off);
                    let c = _mm256_adds_epu8(_mm256_subs_epu8(bg, eff_off), ones);
                    let out = _mm256_and_si256(_mm256_and_si256(c, active), ge_off);
                    any_vec = _mm256_or_si256(any_vec, out);
                    _mm256_storeu_si256(cut.as_mut_ptr().add(x).cast(), out);
                }
                x += 32;
            }
        }
        TileCutoffMode::HybridMeanMid {
            offset,
            range_shift,
        } => {
            let off_v = _mm256_set1_epi8(offset as i8);
            let rs = range_shift.min(5);
            let mask_r = _mm256_set1_epi8((0xFFu8 >> rs) as i8);
            while x + 32 <= tw {
                unsafe {
                    let nmin = _mm256_min_epu8(
                        _mm256_min_epu8(
                            _mm256_loadu_si256(h_min_a.as_ptr().add(x).cast()),
                            _mm256_loadu_si256(h_min_b.as_ptr().add(x).cast()),
                        ),
                        _mm256_loadu_si256(h_min_c.as_ptr().add(x).cast()),
                    );
                    let nmax = _mm256_max_epu8(
                        _mm256_max_epu8(
                            _mm256_loadu_si256(h_max_a.as_ptr().add(x).cast()),
                            _mm256_loadu_si256(h_max_b.as_ptr().add(x).cast()),
                        ),
                        _mm256_loadu_si256(h_max_c.as_ptr().add(x).cast()),
                    );
                    let range = _mm256_sub_epi8(nmax, nmin);
                    let active = _mm256_cmpgt_epi8(_mm256_xor_si256(range, sign), min_c_minus1_s);
                    if _mm256_testz_si256(active, active) != 0 {
                        _mm256_storeu_si256(cut.as_mut_ptr().add(x).cast(), zero);
                        x += 32;
                        continue;
                    }

                    let ma = _mm256_loadu_si256(h_mean_a.as_ptr().add(x).cast());
                    let mb = _mm256_loadu_si256(h_mean_b.as_ptr().add(x).cast());
                    let mc = _mm256_loadu_si256(h_mean_c.as_ptr().add(x).cast());
                    let bg = _mm256_avg_epu8(_mm256_avg_epu8(ma, mc), mb);
                    let mid = _mm256_avg_epu8(nmin, nmax);
                    let base = _mm256_avg_epu8(mid, bg);
                    let r_scaled = match rs {
                        0 => range,
                        1 => _mm256_and_si256(_mm256_srli_epi16::<1>(range), mask_r),
                        2 => _mm256_and_si256(_mm256_srli_epi16::<2>(range), mask_r),
                        3 => _mm256_and_si256(_mm256_srli_epi16::<3>(range), mask_r),
                        4 => _mm256_and_si256(_mm256_srli_epi16::<4>(range), mask_r),
                        _ => _mm256_and_si256(_mm256_srli_epi16::<5>(range), mask_r),
                    };
                    let eff_off = _mm256_min_epu8(off_v, r_scaled);
                    // `base >= eff_off` iff `min_epu8(base, eff_off) == eff_off`!
                    let ge_off = _mm256_cmpeq_epi8(_mm256_min_epu8(base, eff_off), eff_off);
                    let c = _mm256_adds_epu8(_mm256_subs_epu8(base, eff_off), ones);
                    let out = _mm256_and_si256(_mm256_and_si256(c, active), ge_off);
                    any_vec = _mm256_or_si256(any_vec, out);
                    _mm256_storeu_si256(cut.as_mut_ptr().add(x).cast(), out);
                }
                x += 32;
            }
        }
        TileCutoffMode::Extrema { frac_16, bias } => {
            let bias_pos = _mm256_set1_epi8(bias.max(0));
            let bias_neg = _mm256_set1_epi8(bias.unsigned_abs() as i8);
            while x + 32 <= tw {
                unsafe {
                    let nmin = _mm256_min_epu8(
                        _mm256_min_epu8(
                            _mm256_loadu_si256(h_min_a.as_ptr().add(x).cast()),
                            _mm256_loadu_si256(h_min_b.as_ptr().add(x).cast()),
                        ),
                        _mm256_loadu_si256(h_min_c.as_ptr().add(x).cast()),
                    );
                    let nmax = _mm256_max_epu8(
                        _mm256_max_epu8(
                            _mm256_loadu_si256(h_max_a.as_ptr().add(x).cast()),
                            _mm256_loadu_si256(h_max_b.as_ptr().add(x).cast()),
                        ),
                        _mm256_loadu_si256(h_max_c.as_ptr().add(x).cast()),
                    );
                    let range = _mm256_sub_epi8(nmax, nmin);
                    let active = _mm256_cmpgt_epi8(_mm256_xor_si256(range, sign), min_c_minus1_s);
                    if _mm256_testz_si256(active, active) != 0 {
                        _mm256_storeu_si256(cut.as_mut_ptr().add(x).cast(), zero);
                        x += 32;
                        continue;
                    }
                    let p8 = _mm256_avg_epu8(nmin, nmax);
                    let mut c = if frac_16 >= 8 {
                        p8
                    } else {
                        let p4 = _mm256_avg_epu8(nmin, p8);
                        if frac_16 <= 4 {
                            p4
                        } else {
                            let p6 = _mm256_avg_epu8(p4, p8);
                            match frac_16 {
                                5 => _mm256_avg_epu8(p4, p6),
                                6 => p6,
                                _ => _mm256_avg_epu8(p6, p8),
                            }
                        }
                    };
                    if bias > 0 {
                        c = _mm256_adds_epu8(c, bias_pos);
                    } else if bias < 0 {
                        c = _mm256_max_epu8(_mm256_subs_epu8(c, bias_neg), ones);
                    } else {
                        c = _mm256_max_epu8(c, ones);
                    }
                    let out = _mm256_and_si256(c, active);
                    any_vec = _mm256_or_si256(any_vec, out);
                    _mm256_storeu_si256(cut.as_mut_ptr().add(x).cast(), out);
                }
                x += 32;
            }
        }
    }
    let any_active = _mm256_testz_si256(any_vec, any_vec) == 0;
    (x, any_active)
}

#[allow(unsafe_code)]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn pack_tile_u8_avx2<const TILE: usize>(v: core::arch::x86_64::__m256i, dst: *mut u8) {
    use core::arch::x86_64::*;
    if TILE == 2 {
        let shuf = _mm256_setr_epi8(
            0, 2, 4, 6, 8, 10, 12, 14, -1, -1, -1, -1, -1, -1, -1, -1, 0, 2, 4, 6, 8, 10, 12, 14,
            -1, -1, -1, -1, -1, -1, -1, -1,
        );
        let p = _mm256_permute4x64_epi64::<0xD8>(_mm256_shuffle_epi8(v, shuf));
        unsafe {
            _mm_storeu_si128(dst.cast(), _mm256_castsi256_si128(p));
        }
    } else if TILE == 4 {
        let shuf = _mm256_setr_epi8(
            0, 4, 8, 12, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 0, 4, 8, 12, -1, -1, -1,
            -1, -1, -1, -1, -1, -1, -1, -1, -1,
        );
        let p = _mm256_shuffle_epi8(v, shuf);
        let lo = _mm_cvtsi128_si32(_mm256_castsi256_si128(p)) as u32;
        let hi = _mm_cvtsi128_si32(_mm256_extracti128_si256::<1>(p)) as u32;
        unsafe {
            core::ptr::write_unaligned(dst.cast::<u64>(), u64::from(lo) | (u64::from(hi) << 32));
        }
    } else {
        let shuf = _mm256_setr_epi8(
            0, 8, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 0, 8, -1, -1, -1, -1, -1,
            -1, -1, -1, -1, -1, -1, -1, -1, -1,
        );
        let p = _mm256_shuffle_epi8(v, shuf);
        let lo = _mm_cvtsi128_si32(_mm256_castsi256_si128(p)) as u32 & 0xFFFF;
        let hi = _mm_cvtsi128_si32(_mm256_extracti128_si256::<1>(p)) as u32 & 0xFFFF;
        unsafe {
            core::ptr::write_unaligned(dst.cast::<u32>(), lo | (hi << 16));
        }
    }
}

#[allow(unsafe_code)]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn hmin_hmax_u8_avx2(
    vmin: core::arch::x86_64::__m256i,
    vmax: core::arch::x86_64::__m256i,
) -> (u8, u8) {
    use core::arch::x86_64::*;
    let mn128 = _mm_min_epu8(
        _mm256_castsi256_si128(vmin),
        _mm256_extracti128_si256::<1>(vmin),
    );
    let mn64 = _mm_min_epu8(mn128, _mm_srli_si128::<8>(mn128));
    let mn32 = _mm_min_epu8(mn64, _mm_srli_si128::<4>(mn64));
    let mn16 = _mm_min_epu8(mn32, _mm_srli_si128::<2>(mn32));
    let mn8 = _mm_min_epu8(mn16, _mm_srli_si128::<1>(mn16));

    let mx128 = _mm_max_epu8(
        _mm256_castsi256_si128(vmax),
        _mm256_extracti128_si256::<1>(vmax),
    );
    let mx64 = _mm_max_epu8(mx128, _mm_srli_si128::<8>(mx128));
    let mx32 = _mm_max_epu8(mx64, _mm_srli_si128::<4>(mx64));
    let mx16 = _mm_max_epu8(mx32, _mm_srli_si128::<2>(mx32));
    let mx8 = _mm_max_epu8(mx16, _mm_srli_si128::<1>(mx16));

    (_mm_cvtsi128_si32(mn8) as u8, _mm_cvtsi128_si32(mx8) as u8)
}

#[allow(unsafe_code)]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn reduce_tile_minmax_avx2<const TILE: usize>(
    vmin: core::arch::x86_64::__m256i,
    vmax: core::arch::x86_64::__m256i,
    dst_min: *mut u8,
    dst_max: *mut u8,
) {
    use core::arch::x86_64::*;
    if TILE == 2 {
        let mask_lo = _mm256_set1_epi16(0x00FF);
        let mn1 = _mm256_and_si256(_mm256_min_epu8(vmin, _mm256_srli_epi16::<8>(vmin)), mask_lo);
        let mx1 = _mm256_and_si256(_mm256_max_epu8(vmax, _mm256_srli_epi16::<8>(vmax)), mask_lo);
        let both = _mm256_permute4x64_epi64::<0xD8>(_mm256_packus_epi16(mn1, mx1));
        unsafe {
            _mm_storeu_si128(dst_min.cast(), _mm256_castsi256_si128(both));
            _mm_storeu_si128(dst_max.cast(), _mm256_extracti128_si256::<1>(both));
        }
    } else if TILE == 4 {
        let mn1 = _mm256_min_epu8(vmin, _mm256_srli_epi32::<8>(vmin));
        let mn2 = _mm256_min_epu8(mn1, _mm256_srli_epi32::<16>(mn1));
        let mx1 = _mm256_max_epu8(vmax, _mm256_srli_epi32::<8>(vmax));
        let mx2 = _mm256_max_epu8(mx1, _mm256_srli_epi32::<16>(mx1));
        unsafe {
            pack_tile_u8_avx2::<4>(mn2, dst_min);
            pack_tile_u8_avx2::<4>(mx2, dst_max);
        }
    } else {
        let mn1 = _mm256_min_epu8(vmin, _mm256_srli_epi64::<8>(vmin));
        let mn2 = _mm256_min_epu8(mn1, _mm256_srli_epi64::<16>(mn1));
        let mn3 = _mm256_min_epu8(mn2, _mm256_srli_epi64::<32>(mn2));
        let mx1 = _mm256_max_epu8(vmax, _mm256_srli_epi64::<8>(vmax));
        let mx2 = _mm256_max_epu8(mx1, _mm256_srli_epi64::<16>(mx1));
        let mx3 = _mm256_max_epu8(mx2, _mm256_srli_epi64::<32>(mx2));
        unsafe {
            pack_tile_u8_avx2::<8>(mn3, dst_min);
            pack_tile_u8_avx2::<8>(mx3, dst_max);
        }
    }
}

#[allow(unsafe_code)]
#[target_feature(enable = "avx2")]
pub(super) unsafe fn reduce_full_tile_rows_stats_avx2<const TILE: usize>(
    rows: &[&[u8]],
    width: usize,
    raw_min: &mut [u8],
    raw_max: &mut [u8],
    raw_mean: &mut [u8],
    need_mean: bool,
) -> (usize, u8, u8) {
    use core::arch::x86_64::*;
    let ones_u8 = _mm256_set1_epi8(1);
    let ones_i16 = _mm256_set1_epi16(1);
    let twos = _mm256_set1_epi16(2);
    let zero = _mm256_setzero_si256();
    let r4 = _mm256_set1_epi32(8);
    let r8 = _mm256_set1_epi64x(32);
    let mut row_min_v = _mm256_set1_epi8(-1);
    let mut row_max_v = zero;
    let tiles_per_vec = 32 / TILE;
    let mut x = 0usize;
    let mut tx = 0usize;
    while x + 32 <= width {
        unsafe {
            let v0 = _mm256_loadu_si256(rows[0].as_ptr().add(x).cast());
            let mut vmin = v0;
            let mut vmax = v0;
            if !need_mean {
                for row in &rows[1..TILE] {
                    let v = _mm256_loadu_si256(row.as_ptr().add(x).cast());
                    vmin = _mm256_min_epu8(vmin, v);
                    vmax = _mm256_max_epu8(vmax, v);
                }
            } else if TILE == 2 {
                let v1 = _mm256_loadu_si256(rows[1].as_ptr().add(x).cast());
                vmin = _mm256_min_epu8(vmin, v1);
                vmax = _mm256_max_epu8(vmax, v1);
                let p0 = _mm256_maddubs_epi16(v0, ones_u8);
                let p1 = _mm256_maddubs_epi16(v1, ones_u8);
                let m16 = _mm256_srli_epi16::<2>(_mm256_add_epi16(_mm256_add_epi16(p0, p1), twos));
                let m8 = _mm256_permute4x64_epi64::<0xD8>(_mm256_packus_epi16(m16, zero));
                _mm_storeu_si128(
                    raw_mean.as_mut_ptr().add(tx).cast(),
                    _mm256_castsi256_si128(m8),
                );
            } else if TILE == 4 {
                let mut sum_pairs = _mm256_maddubs_epi16(v0, ones_u8);
                for row in &rows[1..4] {
                    let v = _mm256_loadu_si256(row.as_ptr().add(x).cast());
                    vmin = _mm256_min_epu8(vmin, v);
                    vmax = _mm256_max_epu8(vmax, v);
                    sum_pairs = _mm256_add_epi16(sum_pairs, _mm256_maddubs_epi16(v, ones_u8));
                }
                let sums32 = _mm256_madd_epi16(sum_pairs, ones_i16);
                let means32 = _mm256_srli_epi32::<4>(_mm256_add_epi32(sums32, r4));
                pack_tile_u8_avx2::<4>(means32, raw_mean.as_mut_ptr().add(tx));
            } else {
                let mut sums64 = _mm256_sad_epu8(v0, zero);
                for row in &rows[1..8] {
                    let v = _mm256_loadu_si256(row.as_ptr().add(x).cast());
                    vmin = _mm256_min_epu8(vmin, v);
                    vmax = _mm256_max_epu8(vmax, v);
                    sums64 = _mm256_add_epi64(sums64, _mm256_sad_epu8(v, zero));
                }
                let means64 = _mm256_srli_epi64::<6>(_mm256_add_epi64(sums64, r8));
                pack_tile_u8_avx2::<8>(means64, raw_mean.as_mut_ptr().add(tx));
            }
            row_min_v = _mm256_min_epu8(row_min_v, vmin);
            row_max_v = _mm256_max_epu8(row_max_v, vmax);
            reduce_tile_minmax_avx2::<TILE>(
                vmin,
                vmax,
                raw_min.as_mut_ptr().add(tx),
                raw_max.as_mut_ptr().add(tx),
            );
        }
        x += 32;
        tx += tiles_per_vec;
    }
    let (row_min, row_max) = unsafe { hmin_hmax_u8_avx2(row_min_v, row_max_v) };
    (tx, row_min, row_max)
}

#[allow(unsafe_code, clippy::too_many_arguments)]
#[target_feature(enable = "avx2")]
pub(super) unsafe fn box2_tile_row_stats_avx2<const TILE: usize>(
    src_data: &[u8],
    src_stride: usize,
    width: usize,
    y0: usize,
    ring_slot: &mut [u8],
    ring_stride: usize,
    raw_min: &mut [u8],
    raw_max: &mut [u8],
    raw_mean: &mut [u8],
    need_mean: bool,
) -> (u8, u8) {
    use core::arch::x86_64::*;
    let ones_u8 = _mm256_set1_epi8(1);
    let ones_i16 = _mm256_set1_epi16(1);
    let twos = _mm256_set1_epi16(2);
    let zero = _mm256_setzero_si256();
    let r4 = _mm256_set1_epi32(8);
    let r8 = _mm256_set1_epi64x(32);
    let mut row_min_v = _mm256_set1_epi8(-1);
    let mut row_max_v = zero;
    let tiles_per_vec = 32 / TILE;

    #[inline(always)]
    unsafe fn box2_32_avx2(
        top: *const u8,
        bot: *const u8,
        ones: __m256i,
        twos: __m256i,
    ) -> __m256i {
        unsafe {
            let t0 = _mm256_maddubs_epi16(_mm256_loadu_si256(top.cast()), ones);
            let b0 = _mm256_maddubs_epi16(_mm256_loadu_si256(bot.cast()), ones);
            let s0 = _mm256_srli_epi16::<2>(_mm256_add_epi16(_mm256_add_epi16(t0, b0), twos));

            let t1 = _mm256_maddubs_epi16(_mm256_loadu_si256(top.add(32).cast()), ones);
            let b1 = _mm256_maddubs_epi16(_mm256_loadu_si256(bot.add(32).cast()), ones);
            let s1 = _mm256_srli_epi16::<2>(_mm256_add_epi16(_mm256_add_epi16(t1, b1), twos));

            let packed = _mm256_packus_epi16(s0, s1);
            _mm256_permute4x64_epi64::<0xD8>(packed)
        }
    }

    let mut x = 0usize;
    let mut tx = 0usize;
    let src_base = unsafe { src_data.as_ptr().add((y0 * 2) * src_stride) };
    let dst_base = ring_slot.as_mut_ptr();
    let rmin_ptr = raw_min.as_mut_ptr();
    let rmax_ptr = raw_max.as_mut_ptr();
    let rmean_ptr = raw_mean.as_mut_ptr();
    if TILE == 2 && need_mean {
        let s0 = src_base;
        let s1 = unsafe { src_base.add(src_stride) };
        let s2 = unsafe { src_base.add(src_stride * 2) };
        let s3 = unsafe { src_base.add(src_stride * 3) };
        let d0 = dst_base;
        let d1 = unsafe { dst_base.add(ring_stride) };
        while x + 32 <= width {
            unsafe {
                let sx = x * 2;
                let v0 = box2_32_avx2(s0.add(sx), s1.add(sx), ones_u8, twos);
                _mm256_storeu_si256(d0.add(x).cast(), v0);
                let v1 = box2_32_avx2(s2.add(sx), s3.add(sx), ones_u8, twos);
                _mm256_storeu_si256(d1.add(x).cast(), v1);
                let vmin = _mm256_min_epu8(v0, v1);
                let vmax = _mm256_max_epu8(v0, v1);
                let p0 = _mm256_maddubs_epi16(v0, ones_u8);
                let p1 = _mm256_maddubs_epi16(v1, ones_u8);
                let m16 = _mm256_srli_epi16::<2>(_mm256_add_epi16(_mm256_add_epi16(p0, p1), twos));
                let m8 = _mm256_permute4x64_epi64::<0xD8>(_mm256_packus_epi16(m16, zero));
                _mm_storeu_si128(rmean_ptr.add(tx).cast(), _mm256_castsi256_si128(m8));
                row_min_v = _mm256_min_epu8(row_min_v, vmin);
                row_max_v = _mm256_max_epu8(row_max_v, vmax);
                reduce_tile_minmax_avx2::<2>(vmin, vmax, rmin_ptr.add(tx), rmax_ptr.add(tx));
            }
            x += 32;
            tx += 16;
        }
    } else {
        while x + 32 <= width {
            unsafe {
                let sx = x * 2;
                let v0 = box2_32_avx2(
                    src_base.add(sx),
                    src_base.add(src_stride + sx),
                    ones_u8,
                    twos,
                );
                _mm256_storeu_si256(dst_base.add(x).cast(), v0);
                let mut vmin = v0;
                let mut vmax = v0;
                if !need_mean {
                    for r in 1..TILE {
                        let sr = (r * 2) * src_stride + sx;
                        let vr = box2_32_avx2(
                            src_base.add(sr),
                            src_base.add(sr + src_stride),
                            ones_u8,
                            twos,
                        );
                        _mm256_storeu_si256(dst_base.add(r * ring_stride + x).cast(), vr);
                        vmin = _mm256_min_epu8(vmin, vr);
                        vmax = _mm256_max_epu8(vmax, vr);
                    }
                } else if TILE == 4 {
                    let mut sum_pairs = _mm256_maddubs_epi16(v0, ones_u8);
                    for r in 1..4 {
                        let sr = (r * 2) * src_stride + sx;
                        let vr = box2_32_avx2(
                            src_base.add(sr),
                            src_base.add(sr + src_stride),
                            ones_u8,
                            twos,
                        );
                        _mm256_storeu_si256(dst_base.add(r * ring_stride + x).cast(), vr);
                        vmin = _mm256_min_epu8(vmin, vr);
                        vmax = _mm256_max_epu8(vmax, vr);
                        sum_pairs = _mm256_add_epi16(sum_pairs, _mm256_maddubs_epi16(vr, ones_u8));
                    }
                    let sums32 = _mm256_madd_epi16(sum_pairs, ones_i16);
                    let means32 = _mm256_srli_epi32::<4>(_mm256_add_epi32(sums32, r4));
                    pack_tile_u8_avx2::<4>(means32, rmean_ptr.add(tx));
                } else {
                    let mut sums64 = _mm256_sad_epu8(v0, zero);
                    for r in 1..8 {
                        let sr = (r * 2) * src_stride + sx;
                        let vr = box2_32_avx2(
                            src_base.add(sr),
                            src_base.add(sr + src_stride),
                            ones_u8,
                            twos,
                        );
                        _mm256_storeu_si256(dst_base.add(r * ring_stride + x).cast(), vr);
                        vmin = _mm256_min_epu8(vmin, vr);
                        vmax = _mm256_max_epu8(vmax, vr);
                        sums64 = _mm256_add_epi64(sums64, _mm256_sad_epu8(vr, zero));
                    }
                    let means64 = _mm256_srli_epi64::<6>(_mm256_add_epi64(sums64, r8));
                    pack_tile_u8_avx2::<8>(means64, rmean_ptr.add(tx));
                }
                row_min_v = _mm256_min_epu8(row_min_v, vmin);
                row_max_v = _mm256_max_epu8(row_max_v, vmax);
                reduce_tile_minmax_avx2::<TILE>(vmin, vmax, rmin_ptr.add(tx), rmax_ptr.add(tx));
            }
            x += 32;
            tx += tiles_per_vec;
        }
    }

    let (row_min, row_max) = unsafe { hmin_hmax_u8_avx2(row_min_v, row_max_v) };
    super::box2_tile_row_stats_tail::<TILE>(
        src_data,
        src_stride,
        width,
        y0,
        x,
        tx,
        ring_slot,
        ring_stride,
        raw_min,
        raw_max,
        raw_mean,
        need_mean,
        row_min,
        row_max,
    )
}

#[allow(unsafe_code)]
#[target_feature(enable = "avx2")]
pub(super) unsafe fn threshold_row_inv_avx2<const TILE: usize>(
    row: &[u8],
    cut: &[u8],
    width: usize,
    run_start: &mut usize,
    writer: &mut ReservedRowRuns<'_>,
) -> usize {
    use core::arch::x86_64::*;
    const NO_RUN: usize = usize::MAX;
    let zero = _mm256_setzero_si256();
    let bcast_shuf = if TILE == 4 {
        _mm256_setr_epi8(
            0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 6, 6, 6, 6, 7,
            7, 7, 7,
        )
    } else {
        _mm256_setr_epi8(
            0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 2, 2, 2, 2, 2, 3, 3, 3, 3, 3,
            3, 3, 3,
        )
    };
    macro_rules! cmp_lt_u8_mask {
        ($px:expr, $cut:expr) => {{
            let eq = _mm256_cmpeq_epi8(_mm256_subs_epu8($cut, $px), zero);
            !(_mm256_movemask_epi8(eq) as u32)
        }};
    }
    let tiles_per_vec = 32 / TILE;
    let (mut x, mut tx) = (0usize, 0usize);
    let (row_ptr, cut_ptr) = (row.as_ptr(), cut.as_ptr());
    if TILE == 2 {
        while x + 64 <= width {
            unsafe {
                let cut256 = _mm256_loadu_si256(cut_ptr.add(tx).cast());
                if _mm256_testz_si256(cut256, cut256) != 0 {
                    if *run_start != NO_RUN {
                        writer.push(RowRun {
                            start_x: *run_start as u16,
                            end_x: x as u16,
                        });
                        *run_start = NO_RUN;
                    }
                } else {
                    let c0 = _mm256_castsi256_si128(cut256);
                    let c1 = _mm256_extracti128_si256::<1>(cut256);
                    let cut_v0 = _mm256_inserti128_si256::<1>(
                        _mm256_castsi128_si256(_mm_unpacklo_epi8(c0, c0)),
                        _mm_unpackhi_epi8(c0, c0),
                    );
                    let cut_v1 = _mm256_inserti128_si256::<1>(
                        _mm256_castsi128_si256(_mm_unpacklo_epi8(c1, c1)),
                        _mm_unpackhi_epi8(c1, c1),
                    );
                    let b0 = cmp_lt_u8_mask!(_mm256_loadu_si256(row_ptr.add(x).cast()), cut_v0);
                    let b1 =
                        cmp_lt_u8_mask!(_mm256_loadu_si256(row_ptr.add(x + 32).cast()), cut_v1);
                    append_bit_runs_reserved_u64(
                        u64::from(b0) | (u64::from(b1) << 32),
                        64,
                        x,
                        run_start,
                        writer,
                    );
                }
            }
            x += 64;
            tx += 32;
        }
    }
    while x + 32 <= width {
        if TILE == 2 {
            let cut128 = unsafe { _mm_loadu_si128(cut_ptr.add(tx).cast()) };
            if _mm_testz_si128(cut128, cut128) != 0 {
                if *run_start != NO_RUN {
                    writer.push(RowRun {
                        start_x: *run_start as u16,
                        end_x: x as u16,
                    });
                    *run_start = NO_RUN;
                }
            } else {
                let cut_v = _mm256_inserti128_si256::<1>(
                    _mm256_castsi128_si256(_mm_unpacklo_epi8(cut128, cut128)),
                    _mm_unpackhi_epi8(cut128, cut128),
                );
                let bits =
                    unsafe { cmp_lt_u8_mask!(_mm256_loadu_si256(row_ptr.add(x).cast()), cut_v) };
                append_bit_runs_reserved_u64(u64::from(bits), 32, x, run_start, writer);
            }
        } else {
            let cut_word = if TILE == 4 {
                unsafe { core::ptr::read_unaligned(cut_ptr.add(tx).cast::<u64>()) }
            } else {
                u64::from(unsafe { core::ptr::read_unaligned(cut_ptr.add(tx).cast::<u32>()) })
            };
            if cut_word == 0 {
                if *run_start != NO_RUN {
                    writer.push(RowRun {
                        start_x: *run_start as u16,
                        end_x: x as u16,
                    });
                    *run_start = NO_RUN;
                }
            } else {
                let cut_raw = _mm256_broadcastq_epi64(_mm_cvtsi64_si128(cut_word as i64));
                let cut_v = _mm256_shuffle_epi8(cut_raw, bcast_shuf);
                let bits =
                    unsafe { cmp_lt_u8_mask!(_mm256_loadu_si256(row_ptr.add(x).cast()), cut_v) };
                append_bit_runs_reserved_u64(u64::from(bits), 32, x, run_start, writer);
            }
        }
        x += 32;
        tx += tiles_per_vec;
    }
    x
}

// ============================================================================
// aarch64 NEON SIMD kernels
// ============================================================================
