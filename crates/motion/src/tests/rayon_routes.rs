//! The Rayon routes return exactly what the serial routes return.
//!
//! A one-thread pool makes the automatic scheduler pick the serial route. In
//! a four-thread pool each op reports the executor the shared Auto policy
//! plans for its balanced rows on this target: outputs are compared first,
//! then the reported route is checked against that plan.

use super::*;
use eidos_core::{CvInstrumentedOp, CvParallelismKind, FrameLease, FrameLeaseCompat as _};
use eidos_frame::row_execution::{RowExecutionPolicy, RowExecutionWorkHint, planned_parallelism};
use eidos_test_fixtures::{FixtureFormat, FixturePattern};

const FORMATS: [FixtureFormat; 6] = [
    FixtureFormat::R8,
    FixtureFormat::Nv12,
    FixtureFormat::Yuyv,
    FixtureFormat::Rgb3,
    FixtureFormat::Bgra,
    FixtureFormat::Bg24,
];

fn run_in<R: Send>(threads: usize, work: impl FnOnce() -> R + Send) -> R {
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .expect("pool")
        .install(work)
}

/// The executor Auto plans for balanced rows over a `width` x `height` luma
/// frame in the current pool.
fn planned(width: u32, height: u32) -> CvParallelismKind {
    let (width, height) = (width as usize, height as usize);
    planned_parallelism(
        RowExecutionPolicy::Auto,
        RowExecutionWorkHint::Balanced,
        height,
        width * height,
    )
    .expect("plan")
}

fn noise(format: FixtureFormat, width: u32, height: u32, seed: u32) -> FrameLease {
    FrameFixture::new(FixtureSize { width, height })
        .format(format)
        .pattern(FixturePattern::DeterministicNoise {
            seed,
            low: 0,
            high: 64,
        })
        .build()
        .expect("frame")
}

#[test]
fn rayon_threshold_difference_matches_serial() {
    for (width, height) in [(640, 480), (642, 411)] {
        for format in FORMATS {
            if format == FixtureFormat::Nv12 && height % 2 == 1 {
                continue;
            }
            let prev = noise(format, width, height, 3);
            let current = noise(format, width, height, 4);
            let run = |threads| {
                run_in(threads, || {
                    let mut op = ThresholdDifference::new(ThresholdDifferenceConfig::default());
                    let mut dst = motion_mask(width, height, if threads == 1 { 0 } else { 3 });
                    for _ in 0..2 {
                        op.apply(FrameDifferenceArgs {
                            prev: (&prev).into(),
                            current: (&current).into(),
                            dst: &mut dst,
                        })
                        .expect("threshold difference");
                    }
                    let mask = dst.as_frame().to_visible_vec().expect("mask bytes");
                    (
                        mask,
                        op.metrics().selected_parallelism,
                        planned(width, height),
                    )
                })
            };
            let (serial, serial_kind, _) = run(1);
            let (parallel, parallel_kind, planned) = run(4);
            assert!(serial == parallel, "{format:?} {width}x{height}");
            assert_eq!(serial_kind, CvParallelismKind::Serial);
            assert_eq!(parallel_kind, planned, "{format:?}");
        }
    }
}

#[test]
fn rayon_scene_change_matches_serial() {
    for format in FORMATS {
        let prev = noise(format, 640, 480, 5);
        let current = noise(format, 640, 480, 6);
        for mode in [
            SceneChangeMode::SumOnly,
            SceneChangeMode::ScoreOnly,
            SceneChangeMode::FullReport,
        ] {
            let run = |threads| {
                run_in(threads, || {
                    let mut op = SceneChangeScorer::new(SceneChangeConfig {
                        mode,
                        ..SceneChangeConfig::default()
                    });
                    let score = op.score(&prev, &current).expect("score");
                    let report = op.report(&prev, &current).expect("report");
                    (
                        score,
                        report,
                        op.metrics().selected_parallelism,
                        planned(640, 480),
                    )
                })
            };
            let (serial_score, serial_report, serial_kind, _) = run(1);
            let (score, report, kind, planned) = run(4);
            assert_eq!(serial_score, score, "{format:?} {mode:?}");
            assert_eq!(serial_report, report, "{format:?} {mode:?}");
            assert_eq!(serial_kind, CvParallelismKind::Serial);
            assert_eq!(kind, planned, "{format:?}");
        }
    }
}
