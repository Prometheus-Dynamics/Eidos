//! The Rayon threshold routes write exactly what the serial routes write.
//!
//! A one-thread pool makes the automatic scheduler pick the serial route; a
//! four-thread pool picks Rayon for these frame sizes.

use super::*;
use eidos_core::{CvInstrumentedOp, CvParallelismKind, FrameLease, MaskFrame};
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};

const FORMATS: [FixtureFormat; 6] = [
    FixtureFormat::R8,
    FixtureFormat::Nv12,
    FixtureFormat::Yuyv,
    FixtureFormat::Rgb3,
    FixtureFormat::Bgra,
    FixtureFormat::Bg24,
];

fn pool(threads: usize) -> rayon::ThreadPool {
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .expect("pool")
}

fn source(format: FixtureFormat, width: u32, height: u32, seed: u32) -> FrameLease {
    FrameFixture::new(FixtureSize { width, height })
        .format(format)
        .pattern(FixturePattern::DeterministicNoise {
            seed,
            low: 0,
            high: 255,
        })
        .build()
        .expect("source")
}

fn mask_bytes(mask: &MaskFrame) -> Vec<u8> {
    mask.as_frame().to_visible_vec().expect("mask bytes")
}

/// Runs `apply` on a fresh op in a one-thread and a four-thread pool and
/// checks both masks match and the second call reported Rayon.
fn check<Op: CvInstrumentedOp>(
    name: &str,
    new: impl Fn() -> Op + Sync,
    apply: impl Fn(&mut Op, &FrameLease, &mut MaskFrame) + Sync,
) {
    for (width, height) in [(640, 480), (642, 410)] {
        for (seed, format) in FORMATS.into_iter().enumerate() {
            let src = source(format, width, height, seed as u32 + 1);
            let run = |threads: usize| {
                pool(threads).install(|| {
                    let mut op = new();
                    let mut dst = FrameFixture::new(FixtureSize { width, height })
                        .build_mask()
                        .expect("mask");
                    // Twice, so reused task buffers are exercised too.
                    apply(&mut op, &src, &mut dst);
                    apply(&mut op, &src, &mut dst);
                    (mask_bytes(&dst), op.metrics().selected_parallelism)
                })
            };
            let (serial, serial_kind) = run(1);
            let (parallel, parallel_kind) = run(4);
            assert_eq!(serial_kind, CvParallelismKind::Serial, "{name} {format:?}");
            assert_eq!(parallel_kind, CvParallelismKind::Rayon, "{name} {format:?}");
            assert!(
                serial == parallel,
                "{name} {format:?} {width}x{height}: Rayon mask differs from serial"
            );
        }
    }
}

#[test]
fn rayon_window_thresholds_match_serial() {
    for (radius, offset) in [(1, 0), (3, 5), (8, -7)] {
        let config = AdaptiveThresholdConfig { radius, offset };
        check(
            "adaptive mean",
            || AdaptiveMeanThreshold::new(config),
            |op, src, dst| op.apply(ThresholdArgs { src, dst }).expect("apply"),
        );
    }
    check(
        "adaptive mean inverted",
        || {
            AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
                radius: 3,
                offset: 5,
            })
        },
        |op, src, dst| {
            op.apply_with_polarity(ThresholdArgs { src, dst }, ThresholdPolarity::BinaryInv)
                .expect("apply")
        },
    );
    for offset in [5, -3] {
        check(
            "adaptive gaussian",
            || AdaptiveGaussianThreshold::new(AdaptiveThresholdConfig { radius: 3, offset }),
            |op, src, dst| op.apply(ThresholdArgs { src, dst }).expect("apply"),
        );
    }
    for (radius, sensitivity_milli) in [(8, 150), (2, 0)] {
        check(
            "Bradley-Roth",
            || {
                BradleyRothThreshold::new(BradleyRothThresholdConfig {
                    radius,
                    sensitivity_milli,
                })
            },
            |op, src, dst| op.apply(ThresholdArgs { src, dst }).expect("apply"),
        );
    }
}

#[test]
fn rayon_local_statistics_thresholds_match_serial() {
    for (radius, k_milli) in [(3, 200), (8, -200)] {
        let config = LocalThresholdConfig { radius, k_milli };
        check(
            "Sauvola",
            || SauvolaThreshold::new(config),
            |op, src, dst| op.apply(ThresholdArgs { src, dst }).expect("apply"),
        );
        check(
            "Niblack",
            || NiblackThreshold::new(config),
            |op, src, dst| op.apply(ThresholdArgs { src, dst }).expect("apply"),
        );
        check(
            "integral Sauvola",
            || IntegralSauvolaThreshold::new(config),
            |op, src, dst| op.apply(ThresholdArgs { src, dst }).expect("apply"),
        );
        check(
            "integral Niblack",
            || IntegralNiblackThreshold::new(config),
            |op, src, dst| op.apply(ThresholdArgs { src, dst }).expect("apply"),
        );
    }
    check(
        "mean-Sauvola cascade",
        || {
            MeanSauvolaCascadeThreshold::new(MeanSauvolaCascadeThresholdConfig {
                radius: 3,
                mean_offset: 5,
                sauvola_k_milli: 200,
                confidence_margin: 4,
            })
        },
        |op, src, dst| op.apply(ThresholdArgs { src, dst }).expect("apply"),
    );
}

#[test]
fn rayon_histogram_thresholds_match_serial() {
    check("Otsu", OtsuThreshold::new, |op, src, dst| {
        op.apply(OtsuThresholdArgs { src, dst }).expect("apply");
    });
    check("triangle", TriangleThreshold::new, |op, src, dst| {
        op.apply(OtsuThresholdArgs { src, dst }).expect("apply");
    });
}

/// A deterministic binary mask of `width x height` with `padding` bytes of
/// stride padding.
fn binary_mask(width: u32, height: u32, padding: usize, seed: u32) -> MaskFrame {
    let mut mask = FrameFixture::new(FixtureSize { width, height })
        .stride_padding(padding)
        .build_mask()
        .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data()[..width as usize].iter_mut().enumerate() {
                let hash = (x as u32 ^ seed)
                    .wrapping_mul(0x9e37_79b9)
                    .wrapping_add((y as u32).wrapping_mul(0x85eb_ca6b));
                *value = if (hash >> 13).is_multiple_of(3) {
                    255
                } else {
                    0
                };
            }
        });
    mask
}

/// Runs `apply` twice on fresh masks in a one-thread and a four-thread pool
/// and checks the outputs match and the second pool reported Rayon.
fn check_mask_op<Op: CvInstrumentedOp>(
    name: &str,
    new: impl Fn() -> Op + Sync,
    apply: impl Fn(&mut Op, &MaskFrame, &mut MaskFrame) + Sync,
) {
    for (width, height) in [(640, 480), (643, 411)] {
        let src = binary_mask(width, height, 0, 7);
        let run = |threads: usize| {
            run_in(threads, || {
                let mut op = new();
                let mut dst = binary_mask(width, height, if threads == 1 { 0 } else { 3 }, 9);
                apply(&mut op, &src, &mut dst);
                let mut dst = binary_mask(width, height, if threads == 1 { 0 } else { 3 }, 9);
                apply(&mut op, &src, &mut dst);
                (mask_bytes(&dst), op.metrics().selected_parallelism)
            })
        };
        let (serial, serial_kind) = run(1);
        let (parallel, parallel_kind) = run(4);
        assert_eq!(serial_kind, CvParallelismKind::Serial, "{name}");
        assert_eq!(parallel_kind, CvParallelismKind::Rayon, "{name}");
        assert!(serial == parallel, "{name} {width}x{height}");
    }
}

fn run_in<R: Send>(threads: usize, work: impl FnOnce() -> R + Send) -> R {
    pool(threads).install(work)
}

#[test]
fn rayon_mask_pixel_ops_match_serial() {
    let roi = eidos_frame::FrameRoi {
        x: 3,
        y: 5,
        width: 400,
        height: 300,
    };
    for roi in [None, Some(roi)] {
        check_mask_op("copy", MaskCopy::new, |op, src, dst| {
            op.apply(MaskCopyArgs { src, dst, roi }).expect("copy")
        });
        check_mask_op("fill", MaskFill::new, |op, _, dst| {
            op.apply(MaskFillArgs {
                mask: dst,
                value: 255,
                roi,
            })
            .expect("fill")
        });
    }
    check_mask_op("sparse apply", MaskSparseApply::new, |op, src, dst| {
        let changed = op
            .apply(MaskSparseApplyArgs {
                src,
                dst,
                value: 255,
            })
            .expect("sparse apply");
        assert!(changed > 0);
    });
    for (majority, threshold) in [(true, 5), (true, 0), (false, 2)] {
        let config = NeighborhoodConfig {
            radius: 1,
            threshold,
        };
        if majority {
            check_mask_op(
                "majority",
                || MajorityFilter::new(config),
                |op, _, dst| op.apply(MaskInPlaceArgs { mask: dst }).expect("majority"),
            );
        } else {
            check_mask_op(
                "prune",
                || SparsePruner::new(config),
                |op, _, dst| op.apply(MaskInPlaceArgs { mask: dst }).expect("prune"),
            );
        }
    }
    let kernel = HitOrMissKernel::new(
        3,
        3,
        1,
        1,
        vec![
            HitOrMissValue::Any,
            HitOrMissValue::Foreground,
            HitOrMissValue::Any,
            HitOrMissValue::Background,
            HitOrMissValue::Foreground,
            HitOrMissValue::Background,
            HitOrMissValue::Any,
            HitOrMissValue::Foreground,
            HitOrMissValue::Any,
        ],
    );
    check_mask_op(
        "hit-or-miss",
        || HitOrMiss::new(kernel.clone()),
        |op, src, dst| op.apply(HitOrMissArgs { src, dst }).expect("hit-or-miss"),
    );
    let gray = source(FixtureFormat::R8, 643, 411, 3);
    let gray_small = source(FixtureFormat::R8, 640, 480, 3);
    check_mask_op(
        "gradient gate",
        || {
            GradientGate::new(GradientGateConfig {
                radius: 1,
                min_gradient: 8,
            })
        },
        |op, _, dst| {
            let gray = if dst.as_frame().descriptor().width == 643 {
                &gray
            } else {
                &gray_small
            };
            op.apply(GradientGateArgs { mask: dst, gray })
                .expect("gradient gate")
        },
    );
}

#[test]
fn rayon_mask_downscale_matches_serial() {
    for factor in [2, 3] {
        for (width, height) in [(1280, 960), (1283, 821)] {
            let src = binary_mask(width, height, 0, 5);
            let run = |threads: usize| {
                run_in(threads, || {
                    let mut op = MaskDownscale::new(MaskDownscaleConfig { factor });
                    let mut dst = binary_mask(
                        (width / factor).max(1),
                        (height / factor).max(1),
                        if threads == 1 { 0 } else { 3 },
                        1,
                    );
                    op.apply(MaskDownscaleArgs {
                        src: &src,
                        dst: &mut dst,
                    })
                    .expect("downscale");
                    (mask_bytes(&dst), op.metrics().selected_parallelism)
                })
            };
            let (serial, serial_kind) = run(1);
            let (parallel, parallel_kind) = run(4);
            assert_eq!(serial_kind, CvParallelismKind::Serial);
            assert_eq!(parallel_kind, CvParallelismKind::Rayon);
            assert!(serial == parallel, "downscale {factor} {width}x{height}");
        }
    }
}

#[test]
fn rayon_l2_distance_routes_match_serial() {
    for metric in [DistanceMetric::L2, DistanceMetric::SignedL2Bias128] {
        check_mask_op("L2 distance", DistanceTransform::new, |op, src, dst| {
            op.apply_metric(metric, DistanceTransformArgs { src, dst })
                .expect("distance transform")
        });
    }
    for min_seed_distance in [1, 3, 9] {
        check_mask_op(
            "watershed prep",
            || WatershedPrep::new(WatershedPrepConfig::exact_l2(min_seed_distance)),
            |op, src, dst| {
                op.apply(DistanceTransformArgs { src, dst })
                    .expect("watershed prep")
            },
        );
    }
}
