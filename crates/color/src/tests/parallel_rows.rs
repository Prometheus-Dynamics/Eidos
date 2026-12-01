//! Row-parallel routes against their serial routes: a one-thread pool keeps
//! every operation serial, a two-thread pool sends these frame sizes to
//! Rayon where the route runs there. Output, stride padding included, must
//! match byte for byte.

use super::*;
use eidos_core::{
    CvInstrumentedOp, CvMetricsLevel, CvParallelismKind, FrameLease, FrameLeaseCompat as _,
    LumaFrame, MaskFrame,
};
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};

// Odd widths leave vector tails; every frame is above the two-worker gate.
const WIDTH: u32 = 509;
// Tall enough that luma masks pass the light-row gates on two workers.
const HEIGHT: u32 = 1100;
const PADDING: usize = 7;

const PACKED: [FixtureFormat; 6] = [
    FixtureFormat::Rgb3,
    FixtureFormat::Rgb3FourCc,
    FixtureFormat::Bgr3,
    FixtureFormat::Bg24,
    FixtureFormat::Rgba,
    FixtureFormat::Bgra,
];

fn noise(format: FixtureFormat, seed: u32) -> FrameLease {
    FrameFixture::new(FixtureSize {
        width: WIDTH,
        height: HEIGHT,
    })
    .format(format)
    .stride_padding(PADDING)
    .pattern(FixturePattern::DeterministicNoise {
        seed,
        low: 0,
        high: 255,
    })
    .build()
    .expect("frame")
}

fn noise_mask(seed: u32) -> MaskFrame {
    MaskFrame::try_from_frame(noise(FixtureFormat::R8, seed)).expect("mask")
}

fn plane(frame: &FrameLease) -> Vec<u8> {
    frame.planes().pop().expect("plane").data().to_vec()
}

/// Runs `work` serially and on two workers and returns both results with
/// the parallelism each call reported.
fn serial_and_parallel<T>(
    work: impl Fn() -> (T, CvParallelismKind) + Send + Sync,
) -> [(T, CvParallelismKind); 2]
where
    T: Send,
{
    [1, 2].map(|threads| {
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .expect("pool")
            .install(&work)
    })
}

/// The executor two workers select at this frame size: Rayon, except for
/// rows that take the bandwidth-bound gate, which AArch64 keeps serial here.
fn two_worker_executor(bandwidth_bound: bool) -> CvParallelismKind {
    if bandwidth_bound && cfg!(target_arch = "aarch64") {
        CvParallelismKind::Serial
    } else {
        CvParallelismKind::Rayon
    }
}

fn assert_parallel_matches(
    results: [(Vec<u8>, CvParallelismKind); 2],
    expected: CvParallelismKind,
    what: &str,
) {
    let [(serial, serial_kind), (parallel, parallel_kind)] = results;
    assert_eq!(serial_kind, CvParallelismKind::Serial, "{what} serial");
    assert_eq!(parallel_kind, expected, "{what} parallel");
    assert!(serial == parallel, "{what} output differs");
}

#[test]
fn ycbcr_rayon_rows_match_serial_rows_for_every_layout_pair() {
    for src_format in PACKED {
        let src = noise(src_format, 11);
        for dst_format in PACKED {
            let what = format!("{src_format:?}->{dst_format:?}");
            assert_parallel_matches(
                serial_and_parallel(|| {
                    let mut dst = noise(dst_format, 3);
                    let mut op = RgbToYcbcrFrame::new().with_metrics_level(CvMetricsLevel::Summary);
                    op.apply(ColorConvertArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })
                    .expect("rgb to ycbcr");
                    (plane(&dst), op.metrics().selected_parallelism)
                }),
                two_worker_executor(crate::rows::packed_lanes(false)),
                &format!("rgb_to_ycbcr {what}"),
            );
            assert_parallel_matches(
                serial_and_parallel(|| {
                    let mut dst = noise(dst_format, 3);
                    let mut op = YcbcrToRgbFrame::new().with_metrics_level(CvMetricsLevel::Summary);
                    let plan = op.prepare(&src, &dst).expect("plan");
                    op.apply_prepared(
                        plan,
                        ColorConvertArgs {
                            src: (&src).into(),
                            dst: &mut dst,
                        },
                    )
                    .expect("ycbcr to rgb");
                    (plane(&dst), op.metrics().selected_parallelism)
                }),
                two_worker_executor(crate::rows::packed_lanes(false)),
                &format!("ycbcr_to_rgb {what}"),
            );
        }
    }
}

#[test]
fn bayer_rayon_rows_match_serial_rows() {
    let patterns = [
        FixtureFormat::BayerRggb,
        FixtureFormat::BayerBggr,
        FixtureFormat::BayerGbrg,
        FixtureFormat::BayerGrbg,
    ];
    for pattern in patterns {
        let src = noise(pattern, 5);
        for algorithm in [
            BayerDemosaicAlgorithm::Bilinear3x3,
            BayerDemosaicAlgorithm::GreenSmoothedBilinear3x3,
        ] {
            for dst_format in PACKED {
                assert_parallel_matches(
                    serial_and_parallel(|| {
                        let mut dst = noise(dst_format, 3);
                        let mut op = BayerDemosaicToRgb::new_with_algorithm(algorithm)
                            .with_metrics_level(CvMetricsLevel::Summary);
                        op.apply(ColorConvertArgs {
                            src: (&src).into(),
                            dst: &mut dst,
                        })
                        .expect("demosaic");
                        (plane(&dst), op.metrics().selected_parallelism)
                    }),
                    two_worker_executor(false),
                    &format!("demosaic {pattern:?} {algorithm:?} {dst_format:?}"),
                );
            }
        }
        for dst_format in [FixtureFormat::R8, FixtureFormat::Grey] {
            assert_parallel_matches(
                serial_and_parallel(|| {
                    let mut dst = LumaFrame::try_from_frame(noise(dst_format, 3)).expect("luma");
                    let mut op = BayerToLuma::new().with_metrics_level(CvMetricsLevel::Summary);
                    op.apply(ColorToLumaArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })
                    .expect("bayer to luma");
                    (plane(dst.as_frame()), op.metrics().selected_parallelism)
                }),
                // A plain plane copy stays serial.
                CvParallelismKind::Serial,
                &format!("bayer to luma {pattern:?} {dst_format:?}"),
            );
        }
    }
}

#[test]
fn mask_rayon_rows_match_serial_rows() {
    let gate = noise_mask(9);
    for format in PACKED {
        assert_parallel_matches(
            serial_and_parallel(|| {
                let mut frame = noise(format, 13);
                let mut op = MaskApplicator::new().with_metrics_level(CvMetricsLevel::Summary);
                op.apply(ApplyMaskArgs {
                    frame: &mut frame,
                    mask: &gate,
                })
                .expect("apply mask");
                (plane(&frame), op.metrics().selected_parallelism)
            }),
            // Four-byte rows stay serial.
            if matches!(format, FixtureFormat::Rgba | FixtureFormat::Bgra) {
                CvParallelismKind::Serial
            } else {
                two_worker_executor(crate::rows::packed_lanes(false))
            },
            &format!("apply mask {format:?}"),
        );
        let src = noise(format, 17);
        for (min, max) in [(64, 192), (0, 255), (200, 10)] {
            assert_parallel_matches(
                serial_and_parallel(|| {
                    let mut dst = noise_mask(1);
                    let mut op = ColorMask::new(ColorMaskConfig::LumaRange { min, max })
                        .with_metrics_level(CvMetricsLevel::Summary);
                    op.apply(ColorMaskArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })
                    .expect("luma range mask");
                    (plane(dst.as_frame()), op.metrics().selected_parallelism)
                }),
                two_worker_executor(crate::rows::luma_lanes()),
                &format!("luma range {min}..={max} {format:?}"),
            );
        }
    }
    let sources: Vec<MaskFrame> = (0..10).map(|seed| noise_mask(20 + seed)).collect();
    for count in [0, 1, 2, 3, 8, 10] {
        let masks: Vec<&MaskFrame> = sources.iter().take(count).collect();
        assert_parallel_matches(
            serial_and_parallel(|| {
                let mut dst = noise_mask(2);
                let mut op = MergeMasks::new().with_metrics_level(CvMetricsLevel::Summary);
                op.apply(MergeMasksArgs {
                    masks: &masks,
                    dst: &mut dst,
                })
                .expect("merge masks");
                (plane(dst.as_frame()), op.metrics().selected_parallelism)
            }),
            // The merge stays serial.
            CvParallelismKind::Serial,
            &format!("merge {count} masks"),
        );
    }
}
