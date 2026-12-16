//! The window-statistics routes against the scalar local-statistics rows.

use super::integral_local_stats::integral_local_stats_threshold_rows;
use super::mean_sauvola::{CascadeRule, mean_sauvola_cascade_threshold_rows};
use super::*;
use crate::threshold::baseline::local_stats_threshold_rows;
use eidos_frame::window_stats::{
    WindowStatsBuffers, box_window_rows, integral_window_rows, window_fits,
};
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};

const FORMATS: [FixtureFormat; 6] = [
    FixtureFormat::R8,
    FixtureFormat::Nv12,
    FixtureFormat::Yuyv,
    FixtureFormat::Rgb3,
    FixtureFormat::Bg24,
    FixtureFormat::Bgra,
];

/// A frame of mostly 0 and 255, so windows reach flat and extreme sums.
fn source(format: FixtureFormat, width: usize, height: usize, seed: usize) -> FrameLease {
    let size = FixtureSize {
        width: width as u32,
        height: height as u32,
    };
    let mut src = FrameFixture::new(size).format(format).build().expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data().iter_mut().enumerate() {
                *value = match (x * 7 + y * 13 + seed) % 6 {
                    0 => 0,
                    1 | 2 => 255,
                    3 => 128,
                    _ => (x * 37 + y * 101 + seed * 11) as u8,
                };
            }
        });
    src
}

/// Runs `run` into a fresh mask of `src`'s size and returns its rows.
fn mask_rows(
    src: &FrameLease,
    run: impl FnOnce(eidos_frame::LumaRows<'_>, &mut eidos_core::VisibleRowsMut<'_>),
) -> Vec<Vec<u8>> {
    let descriptor = src.descriptor();
    let size = FixtureSize {
        width: descriptor.width,
        height: descriptor.height,
    };
    let mut dst = FrameFixture::new(size).build_mask().expect("dst");
    let source = luma_source(src, LumaPolicy::PreferNative).expect("source");
    let rows = source.rows().expect("rows");
    {
        let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0).expect("dst rows");
        run(rows, &mut dst_rows);
    }
    let rows = dst.as_frame().visible_rows(0).expect("dst rows");
    (0..descriptor.height as usize)
        .map(|y| rows.row(y).expect("row").data()[..descriptor.width as usize].to_vec())
        .collect()
}

/// Widths `1..70` and two large frames; NV12 only takes even sizes.
fn sizes(format: FixtureFormat) -> impl Iterator<Item = (usize, usize)> {
    let even = matches!(format, FixtureFormat::Nv12);
    (1..70)
        .map(|width| (width, 1 + width % 23))
        .chain([(257, 9), (96, 40)])
        .map(move |(w, h)| if even { (w + w % 2, h + h % 2) } else { (w, h) })
}

#[test]
fn sauvola_and_niblack_windows_match_the_scalar_rows() {
    crate::accel::conform_all(
        &[
            (
                "eidos.mask.threshold_sauvola",
                daedalus_accel::Backend::Neon32,
            ),
            ("eidos.mask.threshold_sauvola", daedalus_accel::Backend::Rvv),
            (
                "eidos.mask.threshold_sauvola",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.mask.threshold_sauvola",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.mask.threshold_sauvola",
                daedalus_accel::Backend::X86Sse2,
            ),
            (
                "eidos.mask.threshold_niblack",
                daedalus_accel::Backend::Neon32,
            ),
            ("eidos.mask.threshold_niblack", daedalus_accel::Backend::Rvv),
            (
                "eidos.mask.threshold_niblack",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.mask.threshold_niblack",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.mask.threshold_niblack",
                daedalus_accel::Backend::X86Sse2,
            ),
            (
                "eidos.mask.threshold_integral_sauvola",
                daedalus_accel::Backend::Neon32,
            ),
            (
                "eidos.mask.threshold_integral_sauvola",
                daedalus_accel::Backend::Rvv,
            ),
            (
                "eidos.mask.threshold_integral_sauvola",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.mask.threshold_integral_sauvola",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.mask.threshold_integral_sauvola",
                daedalus_accel::Backend::X86Sse2,
            ),
            (
                "eidos.mask.threshold_integral_niblack",
                daedalus_accel::Backend::Neon32,
            ),
            (
                "eidos.mask.threshold_integral_niblack",
                daedalus_accel::Backend::Rvv,
            ),
            (
                "eidos.mask.threshold_integral_niblack",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.mask.threshold_integral_niblack",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.mask.threshold_integral_niblack",
                daedalus_accel::Backend::X86Sse2,
            ),
        ],
        || {
            let mut window = WindowStatsBuffers::new();
            for format in FORMATS {
                for (width, height) in sizes(format) {
                    for radius in [0, 1, 3, 8] {
                        for (k_milli, mode) in [
                            (200, LocalThresholdMode::Sauvola),
                            (-1000, LocalThresholdMode::Sauvola),
                            (i16::MAX, LocalThresholdMode::Sauvola),
                            (-200, LocalThresholdMode::Niblack),
                            (700, LocalThresholdMode::Niblack),
                        ] {
                            let config = LocalThresholdConfig { radius, k_milli };
                            let src = source(
                                format,
                                width,
                                height,
                                radius + k_milli.unsigned_abs() as usize,
                            );
                            let expected = mask_rows(&src, |rows, dst| {
                                local_stats_threshold_rows(
                                    config,
                                    mode,
                                    rows,
                                    dst,
                                    &mut Scratch::new(),
                                )
                                .expect("scalar")
                            });
                            let (mut integral, mut squared) = (Vec::new(), Vec::new());
                            let integral_expected = mask_rows(&src, |rows, dst| {
                                integral_local_stats_threshold_rows(
                                    config,
                                    mode,
                                    rows,
                                    dst,
                                    &mut integral,
                                    &mut squared,
                                )
                                .expect("scalar integral")
                            });
                            assert_eq!(expected, integral_expected);
                            let sauvola = matches!(mode, LocalThresholdMode::Sauvola);
                            let context =
                                format!("{format:?} {width}x{height} r{radius} k{k_milli}");
                            for integral in [false, true] {
                                let actual = mask_rows(&src, |rows, dst| {
                                    let (sauvola_rule, niblack_rule) = (
                                        LocalStatsRule::<true> { k_milli },
                                        LocalStatsRule::<false> { k_milli },
                                    );
                                    let result = match (sauvola, integral) {
                                        (true, false) => box_window_rows(
                                            sauvola_rule,
                                            radius,
                                            &rows,
                                            dst,
                                            &mut window,
                                        ),
                                        (false, false) => box_window_rows(
                                            niblack_rule,
                                            radius,
                                            &rows,
                                            dst,
                                            &mut window,
                                        ),
                                        (true, true) => integral_window_rows(
                                            sauvola_rule,
                                            radius,
                                            &rows,
                                            dst,
                                            &mut window,
                                        ),
                                        (false, true) => integral_window_rows(
                                            niblack_rule,
                                            radius,
                                            &rows,
                                            dst,
                                            &mut window,
                                        ),
                                    };
                                    result.expect("vector");
                                });
                                assert_eq!(actual, expected, "{context} integral {integral}");
                            }
                        }
                    }
                }
            }
        },
    );
}

#[test]
fn cascade_window_matches_the_scalar_rows() {
    crate::accel::conform_all(
        &[
            (
                "eidos.mask.threshold_mean_sauvola_cascade",
                daedalus_accel::Backend::Neon32,
            ),
            (
                "eidos.mask.threshold_mean_sauvola_cascade",
                daedalus_accel::Backend::Rvv,
            ),
            (
                "eidos.mask.threshold_mean_sauvola_cascade",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.mask.threshold_mean_sauvola_cascade",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.mask.threshold_mean_sauvola_cascade",
                daedalus_accel::Backend::X86Sse2,
            ),
        ],
        || {
            let mut window = WindowStatsBuffers::new();
            for format in FORMATS {
                for (width, height) in sizes(format) {
                    for radius in [0, 1, 3, 8] {
                        for (mean_offset, confidence_margin) in
                            [(5, 4), (0, 0), (-300, 2), (255, 255), (-5, 40)]
                        {
                            let config = MeanSauvolaCascadeThresholdConfig {
                                radius,
                                mean_offset,
                                sauvola_k_milli: 200,
                                confidence_margin,
                            };
                            let rule = CascadeRule { config };
                            assert!(rule.fits(radius, width, height));
                            let src =
                                source(format, width, height, radius + confidence_margin as usize);
                            let expected = mask_rows(&src, |rows, dst| {
                                mean_sauvola_cascade_threshold_rows(
                                    config,
                                    rows,
                                    dst,
                                    &mut Scratch::new(),
                                    &mut Vec::new(),
                                    &mut Vec::new(),
                                )
                                .expect("scalar")
                            });
                            let actual = mask_rows(&src, |rows, dst| {
                                box_window_rows(rule, radius, &rows, dst, &mut window)
                                    .expect("vector")
                            });
                            assert_eq!(
                                actual, expected,
                                "{format:?} {width}x{height} r{radius} {mean_offset} {confidence_margin}"
                            );
                        }
                    }
                }
            }
        },
    );
}

#[test]
fn window_routes_keep_to_exact_windows() {
    assert!(window_fits(90, 4096, 4096));
    assert!(!window_fits(91, 4096, 4096));
    assert!(window_fits(1000, 100, 100));
}
