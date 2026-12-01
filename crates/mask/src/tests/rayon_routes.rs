//! The Rayon threshold routes write exactly what the serial routes write.
//!
//! A one-thread pool makes the automatic scheduler pick the serial route. In
//! a four-thread pool each op reports the executor the shared Auto policy
//! plans for its work hint on this target: outputs are compared byte for
//! byte first, then the reported route is checked against that plan.

use super::*;
use eidos_core::FrameLeaseCompat as _;
use eidos_core::{CvInstrumentedOp, CvParallelismKind, FrameLease, MaskFrame};
use eidos_frame::row_execution::{RowExecutionPolicy, RowExecutionWorkHint, planned_parallelism};
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};

type Hint = RowExecutionWorkHint;
const BALANCED: Hint = RowExecutionWorkHint::Balanced;

/// The executor Auto plans for `hint` work over a `width` x `height` plane in
/// the current pool.
fn planned(hint: Hint, width: u32, height: u32) -> CvParallelismKind {
    let (width, height) = (width as usize, height as usize);
    planned_parallelism(RowExecutionPolicy::Auto, hint, height, width * height).expect("plan")
}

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

/// Runs `apply` on a fresh op in a one-thread and a four-thread pool, checks
/// both masks match, then checks each pool reported the executor Auto plans
/// for balanced rows (no threshold route is gated by work hint).
fn check<Op: CvInstrumentedOp>(
    name: &str,
    new: impl Fn() -> Op + Sync,
    apply: impl Fn(&mut Op, &FrameLease, &mut MaskFrame) + Sync,
) {
    check_with(
        name,
        new,
        |width, height| planned(BALANCED, width, height),
        apply,
    );
}

/// [`check`] for an op whose four-thread route is `plan(width, height)`.
fn check_with<Op: CvInstrumentedOp>(
    name: &str,
    new: impl Fn() -> Op + Sync,
    plan: impl Fn(u32, u32) -> CvParallelismKind + Sync,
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
                    let planned = plan(width, height);
                    (mask_bytes(&dst), op.metrics().selected_parallelism, planned)
                })
            };
            let (serial, serial_kind, _) = run(1);
            let (parallel, parallel_kind, planned) = run(4);
            assert!(
                serial == parallel,
                "{name} {format:?} {width}x{height}: Rayon mask differs from serial"
            );
            assert_eq!(serial_kind, CvParallelismKind::Serial, "{name} {format:?}");
            assert_eq!(parallel_kind, planned, "{name} {format:?} {width}x{height}");
        }
    }
}

#[test]
fn rayon_window_thresholds_match_serial() {
    for (radius, offset) in [(1, 0), (3, 5), (8, -7)] {
        let config = AdaptiveThresholdConfig { radius, offset };
        // The radius-3 hand-written x86/NEON rows stay serial.
        let serial = radius == 3 && crate::luma_vector::native_lanes();
        check_with(
            "adaptive mean",
            || AdaptiveMeanThreshold::new(config),
            |width, height| {
                if serial {
                    CvParallelismKind::Serial
                } else {
                    planned(BALANCED, width, height)
                }
            },
            |op, src, dst| {
                op.apply(ThresholdArgs {
                    src: src.into(),
                    dst,
                })
                .expect("apply")
            },
        );
    }
    check_with(
        "adaptive mean inverted",
        || {
            AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
                radius: 3,
                offset: 5,
            })
        },
        |width, height| {
            if crate::luma_vector::native_lanes() {
                CvParallelismKind::Serial
            } else {
                planned(BALANCED, width, height)
            }
        },
        |op, src, dst| {
            op.apply_with_polarity(
                ThresholdArgs {
                    src: src.into(),
                    dst,
                },
                ThresholdPolarity::BinaryInv,
            )
            .expect("apply")
        },
    );
    for offset in [5, -3] {
        check(
            "adaptive gaussian",
            || AdaptiveGaussianThreshold::new(AdaptiveThresholdConfig { radius: 3, offset }),
            |op, src, dst| {
                op.apply(ThresholdArgs {
                    src: src.into(),
                    dst,
                })
                .expect("apply")
            },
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
            |op, src, dst| {
                op.apply(ThresholdArgs {
                    src: src.into(),
                    dst,
                })
                .expect("apply")
            },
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
            |op, src, dst| {
                op.apply(ThresholdArgs {
                    src: src.into(),
                    dst,
                })
                .expect("apply")
            },
        );
        check(
            "Niblack",
            || NiblackThreshold::new(config),
            |op, src, dst| {
                op.apply(ThresholdArgs {
                    src: src.into(),
                    dst,
                })
                .expect("apply")
            },
        );
        check(
            "integral Sauvola",
            || IntegralSauvolaThreshold::new(config),
            |op, src, dst| {
                op.apply(ThresholdArgs {
                    src: src.into(),
                    dst,
                })
                .expect("apply")
            },
        );
        check(
            "integral Niblack",
            || IntegralNiblackThreshold::new(config),
            |op, src, dst| {
                op.apply(ThresholdArgs {
                    src: src.into(),
                    dst,
                })
                .expect("apply")
            },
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
        |op, src, dst| {
            op.apply(ThresholdArgs {
                src: src.into(),
                dst,
            })
            .expect("apply")
        },
    );
}

#[test]
fn rayon_histogram_thresholds_match_serial() {
    check("Otsu", OtsuThreshold::new, |op, src, dst| {
        op.apply(OtsuThresholdArgs {
            src: src.into(),
            dst,
        })
        .expect("apply");
    });
    check("triangle", TriangleThreshold::new, |op, src, dst| {
        op.apply(OtsuThresholdArgs {
            src: src.into(),
            dst,
        })
        .expect("apply");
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

/// The executor an op plans: the Auto policy for a work hint, or the light
/// byte-kernel policy of whole-frame copies.
#[derive(Clone, Copy)]
enum Plan {
    Auto(Hint),
    Light,
}

impl From<Hint> for Plan {
    fn from(hint: Hint) -> Self {
        Self::Auto(hint)
    }
}

impl Plan {
    fn planned(self, width: u32, height: u32) -> CvParallelismKind {
        match self {
            Self::Auto(hint) => planned(hint, width, height),
            Self::Light => {
                let (width, height) = (width as usize, height as usize);
                planned_parallelism(
                    eidos_frame::row_execution::light_kernel_policy(width * height),
                    crate::MASK_PIXEL_WORK_HINT,
                    height,
                    width * height,
                )
                .expect("plan")
            }
        }
    }
}

/// Runs `apply` twice on fresh masks in a one-thread and a four-thread pool,
/// checks the outputs match, then checks each pool reported the executor
/// `plan` selects.
fn check_mask_op<Op: CvInstrumentedOp>(
    name: &str,
    new: impl Fn() -> Op + Sync,
    plan: impl Into<Plan>,
    apply: impl Fn(&mut Op, &MaskFrame, &mut MaskFrame) + Sync,
) {
    let plan = plan.into();
    for (width, height) in [(640, 480), (643, 411)] {
        let src = binary_mask(width, height, 0, 7);
        let run = |threads: usize| {
            run_in(threads, || {
                let mut op = new();
                let mut dst = binary_mask(width, height, if threads == 1 { 0 } else { 3 }, 9);
                apply(&mut op, &src, &mut dst);
                let mut dst = binary_mask(width, height, if threads == 1 { 0 } else { 3 }, 9);
                apply(&mut op, &src, &mut dst);
                (
                    mask_bytes(&dst),
                    op.metrics().selected_parallelism,
                    plan.planned(width, height),
                )
            })
        };
        let (serial, serial_kind, _) = run(1);
        let (parallel, parallel_kind, planned) = run(4);
        assert!(serial == parallel, "{name} {width}x{height}");
        assert_eq!(serial_kind, CvParallelismKind::Serial, "{name}");
        assert_eq!(parallel_kind, planned, "{name} {width}x{height}");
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
        check_mask_op(
            "copy",
            MaskCopy::new,
            if roi.is_none() {
                Plan::Light
            } else {
                Plan::Auto(crate::MASK_PIXEL_WORK_HINT)
            },
            |op, src, dst| op.apply(MaskCopyArgs { src, dst, roi }).expect("copy"),
        );
        check_mask_op(
            "fill",
            MaskFill::new,
            crate::MASK_PIXEL_WORK_HINT,
            |op, _, dst| {
                op.apply(MaskFillArgs {
                    mask: dst,
                    value: 255,
                    roi,
                })
                .expect("fill")
            },
        );
    }
    check_mask_op(
        "sparse apply",
        MaskSparseApply::new,
        crate::MASK_PIXEL_WORK_HINT,
        |op, src, dst| {
            let changed = op
                .apply(MaskSparseApplyArgs {
                    src,
                    dst,
                    value: 255,
                })
                .expect("sparse apply");
            assert!(changed > 0);
        },
    );
    for (majority, threshold) in [(true, 5), (true, 0), (false, 2)] {
        let config = NeighborhoodConfig {
            radius: 1,
            threshold,
        };
        if majority {
            check_mask_op(
                "majority",
                || MajorityFilter::new(config),
                BALANCED,
                |op, _, dst| op.apply(MaskInPlaceArgs { mask: dst }).expect("majority"),
            );
        } else {
            check_mask_op(
                "prune",
                || SparsePruner::new(config),
                BALANCED,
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
        BALANCED,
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
        BALANCED,
        |op, _, dst| {
            let gray = if dst.as_frame().descriptor().width == 643 {
                &gray
            } else {
                &gray_small
            };
            op.apply(GradientGateArgs {
                mask: dst,
                gray: gray.into(),
            })
            .expect("gradient gate")
        },
    );
}

#[test]
fn rayon_skeletonize_matches_serial() {
    for config in [
        SkeletonizeConfig::zhang_suen(),
        SkeletonizeConfig::iterative_morphology(),
    ] {
        check_mask_op(
            "skeletonize",
            || Skeletonize::with_config(config),
            BALANCED,
            |op, src, dst| op.apply(MorphologyArgs { src, dst }).expect("skeletonize"),
        );
    }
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
                    // Rayon is planned from the source, which the rows read.
                    (
                        mask_bytes(&dst),
                        op.metrics().selected_parallelism,
                        planned(crate::MASK_PIXEL_WORK_HINT, width, height),
                    )
                })
            };
            let (serial, serial_kind, _) = run(1);
            let (parallel, parallel_kind, planned) = run(4);
            assert!(serial == parallel, "downscale {factor} {width}x{height}");
            assert_eq!(serial_kind, CvParallelismKind::Serial);
            assert_eq!(
                parallel_kind, planned,
                "downscale {factor} {width}x{height}"
            );
        }
    }
}

#[test]
fn rayon_l2_distance_routes_match_serial() {
    for metric in [DistanceMetric::L2, DistanceMetric::SignedL2Bias128] {
        check_mask_op(
            "L2 distance",
            DistanceTransform::new,
            BALANCED,
            |op, src, dst| {
                op.apply_metric(metric, DistanceTransformArgs { src, dst })
                    .expect("distance transform")
            },
        );
    }
    for min_seed_distance in [1, 3, 9] {
        check_mask_op(
            "watershed prep",
            || WatershedPrep::new(WatershedPrepConfig::exact_l2(min_seed_distance)),
            BALANCED,
            |op, src, dst| {
                op.apply(DistanceTransformArgs { src, dst })
                    .expect("watershed prep")
            },
        );
    }
}
