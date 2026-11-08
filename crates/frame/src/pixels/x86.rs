#![allow(unsafe_code)]

use super::{
    BinaryMaskCombineMode, BinaryMorphology3x3Mode, Gradient3x3MagnitudeMode,
    GrayscaleArithmeticMode, LumaDifferenceMode,
};
use crate::PackedChannels;
use eidos_core::{Rgba8, X86Feature};

#[inline(always)]
fn scalar_packed_luma<const R: i8, const G: i8, const B: i8>(src: &[u8], base: usize) -> u8 {
    super::packed_luma_rgb(
        src[base + R as usize],
        src[base + G as usize],
        src[base + B as usize],
    )
}

#[inline(always)]
fn scalar_packed_luma_rounded<const R: i8, const G: i8, const B: i8>(
    src: &[u8],
    base: usize,
) -> u8 {
    super::packed_luma_rgb_rounded(
        src[base + R as usize],
        src[base + G as usize],
        src[base + B as usize],
    )
}

#[inline(always)]
fn scalar_packed_luma_sum<const R: i8, const G: i8, const B: i8>(src: &[u8], base: usize) -> u16 {
    super::packed_luma_sum(
        src[base + R as usize],
        src[base + G as usize],
        src[base + B as usize],
    )
}

#[cfg(target_arch = "x86")]
use core::arch::x86::{
    __m128i, __m256i, _mm_add_epi16, _mm_add_epi32, _mm_add_epi64, _mm_adds_epu8, _mm_and_si128,
    _mm_andnot_si128, _mm_cmpeq_epi8, _mm_cmpgt_epi8, _mm_cmpgt_epi16, _mm_cvtepu8_epi32,
    _mm_cvtsi32_si128, _mm_cvtsi128_si32, _mm_hadd_epi16, _mm_loadl_epi64, _mm_loadu_si128,
    _mm_maddubs_epi16, _mm_max_epu8, _mm_min_epu8, _mm_movemask_epi8, _mm_mulhi_epu16,
    _mm_mullo_epi16, _mm_mullo_epi32, _mm_or_si128, _mm_packs_epi16, _mm_packs_epi32,
    _mm_packus_epi16, _mm_sad_epu8, _mm_set1_epi8, _mm_set1_epi16, _mm_set1_epi32, _mm_setr_epi8,
    _mm_setzero_si128, _mm_shuffle_epi8, _mm_slli_epi32, _mm_slli_si128, _mm_srai_epi32,
    _mm_srli_epi16, _mm_srli_si128, _mm_storel_epi64, _mm_storeu_si128, _mm_sub_epi16,
    _mm_sub_epi32, _mm_subs_epu8, _mm_unpackhi_epi8, _mm_unpackhi_epi16, _mm_unpacklo_epi8,
    _mm_unpacklo_epi16, _mm_xor_si128, _mm256_abs_epi16, _mm256_add_epi16, _mm256_and_si256,
    _mm256_castsi256_si128, _mm256_cmpgt_epi8, _mm256_cmpgt_epi16, _mm256_cvtepu8_epi16,
    _mm256_hadd_epi16, _mm256_loadu_si256, _mm256_maddubs_epi16, _mm256_mulhi_epu16,
    _mm256_mullo_epi16, _mm256_packs_epi16, _mm256_packus_epi16, _mm256_permute4x64_epi64,
    _mm256_set1_epi8, _mm256_set1_epi16, _mm256_setr_epi8, _mm256_setzero_si256, _mm256_srli_epi16,
    _mm256_storeu_si256, _mm256_sub_epi16, _mm256_xor_si256,
};
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::{
    __m128i, __m256i, _mm_add_epi16, _mm_add_epi32, _mm_add_epi64, _mm_adds_epu8, _mm_and_si128,
    _mm_andnot_si128, _mm_cmpeq_epi8, _mm_cmpgt_epi8, _mm_cmpgt_epi16, _mm_cvtepu8_epi32,
    _mm_cvtsi32_si128, _mm_cvtsi128_si32, _mm_hadd_epi16, _mm_loadl_epi64, _mm_loadu_si128,
    _mm_maddubs_epi16, _mm_max_epu8, _mm_min_epu8, _mm_movemask_epi8, _mm_mulhi_epu16,
    _mm_mullo_epi16, _mm_mullo_epi32, _mm_or_si128, _mm_packs_epi16, _mm_packs_epi32,
    _mm_packus_epi16, _mm_sad_epu8, _mm_set1_epi8, _mm_set1_epi16, _mm_set1_epi32, _mm_setr_epi8,
    _mm_setzero_si128, _mm_shuffle_epi8, _mm_slli_epi32, _mm_slli_si128, _mm_srai_epi32,
    _mm_srli_epi16, _mm_srli_si128, _mm_storel_epi64, _mm_storeu_si128, _mm_sub_epi16,
    _mm_sub_epi32, _mm_subs_epu8, _mm_unpackhi_epi8, _mm_unpackhi_epi16, _mm_unpacklo_epi8,
    _mm_unpacklo_epi16, _mm_xor_si128, _mm256_abs_epi16, _mm256_add_epi16, _mm256_and_si256,
    _mm256_castsi256_si128, _mm256_cmpgt_epi8, _mm256_cmpgt_epi16, _mm256_cvtepu8_epi16,
    _mm256_hadd_epi16, _mm256_loadu_si256, _mm256_maddubs_epi16, _mm256_mulhi_epu16,
    _mm256_mullo_epi16, _mm256_packs_epi16, _mm256_packus_epi16, _mm256_permute4x64_epi64,
    _mm256_set1_epi8, _mm256_set1_epi16, _mm256_setr_epi8, _mm256_setzero_si256, _mm256_srli_epi16,
    _mm256_storeu_si256, _mm256_sub_epi16, _mm256_xor_si256,
};

include!("x86_impl/luma_fill_threshold.rs");
include!("x86_impl/color_downscale_highlight.rs");
include!("x86_impl/ssse3_downscale_highlight.rs");
include!("x86_impl/luma_difference.rs");
include!("x86_impl/luma_difference_mask.rs");

#[cfg(test)]
mod tests {
    use super::*;

    /// Every length to 72 (each tail of the 16- and 32-byte blocks), then
    /// long odd ones.
    fn lengths() -> impl Iterator<Item = usize> {
        (0..=72).chain([95, 127, 129, 257, 1000, 1283])
    }

    fn bytes(seed: u64, n: usize) -> Vec<u8> {
        let mut state = seed | 1;
        (0..n)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state as u8
            })
            .collect()
    }

    /// The x86 lanes run on AVX2 hosts (the CI and bench machines), which
    /// also have the SSE2 and SSSE3 levels most kernels here use, so the
    /// kernel tests below cannot pass by falling back.
    fn assert_avx2() {
        let features = eidos_core::detected_x86_features();
        assert!(
            features.supports(X86Feature::Avx2),
            "the x86 lane runs on AVX2 hosts"
        );
    }

    #[test]
    fn x86_threshold_rows_match_scalar() {
        assert_avx2();
        crate::accel::conform(
            "eidos.frame.luma_threshold_rows",
            daedalus_accel::Backend::X86Avx2,
            || {
                for n in lengths() {
                    let src = bytes(0x51 + n as u64, n);
                    for level in [1u8, 2, 63, 127, 128, 200, 254, 255] {
                        let mut got = vec![17u8; n + 3];
                        let ran = threshold_luma_native_row(level, &src, &mut got[..n]);
                        assert_eq!(ran, Some(eidos_core::CvBackendKind::X86Avx2));
                        let mut want = vec![17u8; n + 3];
                        super::super::threshold_luma_native_row_scalar(level, &src, &mut want[..n]);
                        assert_eq!(got, want, "n={n} level={level}");
                        let mut public = vec![17u8; n + 3];
                        super::super::threshold_luma_native_row_with_backend(
                            level,
                            &src,
                            &mut public[..n],
                        );
                        assert_eq!(public, want, "dispatch n={n} level={level}");
                    }
                }
            },
        );
    }

    #[test]
    fn x86_fill_rows_match_scalar() {
        assert_avx2();
        crate::accel::conform(
            "eidos.frame.packed_pixel_io_rows",
            daedalus_accel::Backend::X86Sse2,
            || {
                for n in lengths() {
                    for value in [0u8, 1, 0x5A, 255] {
                        for width in [n, n.saturating_sub(1), n + 5] {
                            let mut got = bytes(7 + n as u64, n);
                            let done = fill_u8_row(width, &mut got, value);
                            let want_len = width.min(n);
                            assert!(done <= want_len, "n={n} width={width}");
                            let mut want = bytes(7 + n as u64, n);
                            want[..done].fill(value);
                            assert_eq!(got, want, "n={n} width={width}");
                            let mut public = bytes(7 + n as u64, n);
                            super::super::fill_u8_row(width, &mut public, value);
                            let mut whole = bytes(7 + n as u64, n);
                            whole[..want_len].fill(value);
                            assert_eq!(public, whole, "dispatch n={n} width={width}");
                        }
                    }
                }
            },
        );
    }

    #[test]
    fn x86_downscale_rows_match_scalar() {
        assert_avx2();
        crate::accel::conform(
            "eidos.frame.color_downscale_rows",
            daedalus_accel::Backend::X86Sse2,
            || {
                for n in lengths() {
                    // Odd source lengths leave the last byte out.
                    for extra in [0usize, 1] {
                        let row0 = bytes(0x77 + n as u64, 2 * n + extra);
                        let mut row1 = bytes(0x99 + n as u64, 2 * n + extra);
                        // All-255 blocks reach the largest sum, 1020.
                        for v in row1.iter_mut().take(8) {
                            *v = 255;
                        }
                        let mut got = vec![3u8; n + 2];
                        let ran = downscale_2x2_u8_row(&row0, &row1, &mut got[..n]);
                        let mut want = vec![3u8; n + 2];
                        super::super::downscale_2x2_u8_row_scalar(&row0, &row1, &mut want[..n]);
                        assert!(ran, "n={n}");
                        assert_eq!(got, want, "n={n}");
                        let mut public = vec![3u8; n + 2];
                        super::super::downscale_2x2_u8_row(&row0, &row1, &mut public[..n]);
                        assert_eq!(public, want, "dispatch n={n}");
                    }
                }
            },
        );
    }

    #[test]
    fn x86_sum_abs_diff_rows_match_scalar() {
        assert_avx2();
        crate::accel::conform(
            "eidos.frame.source_stats",
            daedalus_accel::Backend::X86Sse2,
            || {
                for n in lengths().chain([4096, 70_001]) {
                    let prev = bytes(0x1234 + n as u64, n);
                    let mut current = bytes(0x4321 + n as u64, n);
                    // Long runs of the largest difference.
                    for (x, v) in current.iter_mut().enumerate() {
                        if x % 300 < 140 {
                            *v = if prev[x] < 128 { 255 } else { 0 };
                        }
                    }
                    let want = super::super::sum_abs_diff_native_row_scalar(&prev, &current);
                    let got = sum_abs_diff_native_row(&prev, &current);
                    assert_eq!(got, Some(want), "n={n}");
                    assert_eq!(
                        super::super::sum_abs_diff_native_row(&prev, &current),
                        want,
                        "dispatch n={n}"
                    );
                }
            },
        );
    }

    const LAYOUTS: [PackedChannels; 4] = [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ];

    fn luma(row: &[u8], channels: PackedChannels, x: usize) -> u8 {
        let (r, g, b) = super::super::packed_rgb_offsets(channels);
        let base = x * channels.bytes_per_pixel();
        super::super::packed_luma_rgb(row[base + r], row[base + g], row[base + b])
    }

    #[test]
    fn x86_packed_luma_differences_match_scalar() {
        assert_avx2();
        crate::accel::conform(
            "eidos.frame.luma_difference_rows",
            daedalus_accel::Backend::X86Sse2,
            || {
                for channels in LAYOUTS {
                    let bpp = channels.bytes_per_pixel();
                    for n in lengths() {
                        let prev = bytes(0xA1 + n as u64, n * bpp + 2);
                        let current = bytes(0xB2 + n as u64, n * bpp + 2);
                        let mut want = vec![9u8; n + 1];
                        for x in 0..n {
                            want[x] =
                                luma(&current, channels, x).abs_diff(luma(&prev, channels, x));
                        }
                        let mut got = vec![9u8; n + 1];
                        assert!(abs_diff_packed_luma_row(
                            channels, n, &prev, &current, &mut got
                        ));
                        assert_eq!(got, want, "{channels:?} n={n}");
                        let mut public = vec![9u8; n + 1];
                        super::super::abs_diff_packed_luma_row(
                            channels,
                            n,
                            &prev,
                            &current,
                            &mut public,
                        );
                        assert_eq!(public, want, "dispatch {channels:?} n={n}");
                    }
                }
            },
        );
    }

    #[test]
    fn x86_packed_luma_difference_masks_match_scalar() {
        assert_avx2();
        crate::accel::conform(
            "eidos.frame.packed_luma_alpha_rows",
            daedalus_accel::Backend::X86Sse2,
            || {
                let mut ran_any = false;
                for prev_channels in LAYOUTS {
                    for current_channels in LAYOUTS {
                        let (pb, cb) = (
                            prev_channels.bytes_per_pixel(),
                            current_channels.bytes_per_pixel(),
                        );
                        for n in (0..=72).chain([129, 257]) {
                            let prev = bytes(0xC3 + n as u64, n * pb + 1);
                            let current = bytes(0xD4 + n as u64, n * cb + 1);
                            for mode in [
                                LumaDifferenceMode::Absolute,
                                LumaDifferenceMode::CurrentBrighter,
                                LumaDifferenceMode::CurrentDarker,
                            ] {
                                for threshold in [0u8, 1, 17, 128, 254, 255] {
                                    for width in [n, n + 3] {
                                        let mut want = vec![5u8; n + 4];
                                        for x in 0..n.min(width) {
                                            let (p, c) = (
                                                luma(&prev, prev_channels, x),
                                                luma(&current, current_channels, x),
                                            );
                                            let diff = match mode {
                                                LumaDifferenceMode::Absolute => p.abs_diff(c),
                                                LumaDifferenceMode::CurrentBrighter => {
                                                    c.saturating_sub(p)
                                                }
                                                LumaDifferenceMode::CurrentDarker => {
                                                    p.saturating_sub(c)
                                                }
                                            };
                                            want[x] = if diff > threshold { 255 } else { 0 };
                                        }
                                        let mut got = vec![5u8; n + 4];
                                        if packed_luma_difference_mask_row(
                                            prev_channels,
                                            current_channels,
                                            width,
                                            mode,
                                            threshold,
                                            &prev,
                                            &current,
                                            &mut got,
                                        ) {
                                            ran_any = true;
                                            assert_eq!(
                                                got, want,
                                                "{prev_channels:?}/{current_channels:?} n={n} {mode:?} t={threshold}"
                                            );
                                        }
                                        let mut public = vec![5u8; n + 4];
                                        super::super::packed_luma_difference_mask_row(
                                            prev_channels,
                                            current_channels,
                                            width,
                                            mode,
                                            threshold,
                                            &prev,
                                            &current,
                                            &mut public,
                                        );
                                        assert_eq!(public, want, "dispatch");
                                    }
                                }
                            }
                        }
                    }
                }
                assert!(ran_any, "the x86 mask rows never ran");
            },
        );
    }

    #[test]
    fn x86_saturating_heat_rows_match_scalar() {
        assert_avx2();
        crate::accel::conform_all(
            &[
                (
                    "eidos.motion.heat_map_fade",
                    daedalus_accel::Backend::X86Sse2,
                ),
                (
                    "eidos.motion.trail_motion",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                for n in lengths() {
                    let base = bytes(0xE5 + n as u64, n);
                    // Every mask byte value counts: nonzero is set.
                    let mask: Vec<u8> = bytes(0xF6 + n as u64, n)
                        .iter()
                        .map(|&v| if v & 3 == 0 { 0 } else { v })
                        .collect();
                    for (add, sub) in [(0u8, 0u8), (1, 1), (17, 40), (255, 255), (128, 3)] {
                        let want: Vec<u8> = base.iter().map(|v| v.saturating_sub(sub)).collect();
                        let mut got = base.clone();
                        let done = saturating_sub_constant_u8_row(&mut got, sub);
                        assert!(n < 16 || done > 0, "fade ran n={n}");
                        assert_eq!(&got[..done], &want[..done], "fade n={n} sub={sub}");
                        assert_eq!(&got[done..], &base[done..], "fade tail n={n}");
                        let mut public = base.clone();
                        super::super::saturating_sub_constant_u8_row(n, &mut public, sub);
                        assert_eq!(public, want, "fade dispatch n={n}");

                        let want: Vec<u8> = base
                            .iter()
                            .zip(&mask)
                            .map(|(&v, &m)| {
                                if m != 0 {
                                    v.saturating_add(add)
                                } else {
                                    v.saturating_sub(sub)
                                }
                            })
                            .collect();
                        let mut got = base.clone();
                        let done = masked_saturating_add_else_sub_u8_row(&mask, &mut got, add, sub);
                        assert_eq!(
                            &got[..done],
                            &want[..done],
                            "trail n={n} add={add} sub={sub}"
                        );
                        assert_eq!(&got[done..], &base[done..], "trail tail n={n}");
                        let mut public = base.clone();
                        super::super::masked_saturating_add_else_sub_u8_row(
                            n,
                            &mask,
                            &mut public,
                            add,
                            sub,
                        );
                        assert_eq!(public, want, "trail dispatch n={n}");
                    }
                }
            },
        );
    }

    #[test]
    fn x86_packed4_overlay_rows_match_scalar() {
        assert_avx2();
        crate::accel::conform_all(
            &[
                ("eidos.draw.overlay_frame", daedalus_accel::Backend::X86Sse2),
                (
                    "eidos.draw.overlay_frame_source_over",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                for n in lengths() {
                    let mut src = bytes(0x41 + n as u64, n * 4);
                    // Alpha 0 and 255 on some pixels.
                    for (i, px) in src.chunks_exact_mut(4).enumerate() {
                        match i % 5 {
                            0 => px[3] = 0,
                            1 => px[3] = 255,
                            _ => {}
                        }
                    }
                    let base = bytes(0x52 + n as u64, n * 4);
                    let mut want_over = base.clone();
                    let mut want_add = base.clone();
                    for (i, s) in src.chunks_exact(4).enumerate() {
                        let a = u16::from(s[3]);
                        for c in 0..3 {
                            let d = u16::from(base[i * 4 + c]);
                            let v = u16::from(s[c]);
                            want_over[i * 4 + c] = ((v * a + d * (255 - a) + 127) / 255) as u8;
                            want_add[i * 4 + c] =
                                base[i * 4 + c].saturating_add(((v * a + 127) / 255) as u8);
                        }
                        want_over[i * 4 + 3] = 255;
                        want_add[i * 4 + 3] = 255;
                    }
                    let mut over = base.clone();
                    let mut add = base.clone();
                    assert!(source_over_packed4_row(n, &src, &mut over), "n={n}");
                    assert!(additive_packed4_row(n, &src, &mut add), "n={n}");
                    assert_eq!(over, want_over, "source-over n={n}");
                    assert_eq!(add, want_add, "additive n={n}");
                    for channels in [PackedChannels::Rgba, PackedChannels::Bgra] {
                        let mut public = base.clone();
                        super::super::source_over_packed4_row_with_backend(
                            channels,
                            channels,
                            n,
                            &src,
                            &mut public,
                        );
                        assert_eq!(public, want_over, "source-over dispatch n={n}");
                        let mut public = base.clone();
                        super::super::additive_packed4_row_with_backend(
                            channels,
                            channels,
                            n,
                            &src,
                            &mut public,
                        );
                        assert_eq!(public, want_add, "additive dispatch n={n}");
                    }
                }
            },
        );
    }
}
