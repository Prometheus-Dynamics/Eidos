use super::*;
use eidos_core::EidosError;
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};

#[test]
fn scene_change_score_reports_identical_frames() {
    let prev = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .pattern(FixturePattern::Solid(42))
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .pattern(FixturePattern::Solid(42))
    .build()
    .expect("current");

    let score = score_scene_change(&prev, &current, SceneChangeConfig::default()).expect("score");

    assert_eq!(score.width, 3);
    assert_eq!(score.height, 2);
    assert_eq!(score.total_pixels, 6);
    assert_eq!(score.changed_pixels, 0);
    assert_eq!(score.changed_fraction, 0.0);
    assert_eq!(score.mean_abs_delta, 0.0);
    assert_eq!(score.normalized_score, 0.0);
    assert_eq!(score.max_delta, 0);
}

#[test]
fn scene_change_score_counts_global_luma_delta() {
    let prev = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::Solid(10))
    .build()
    .expect("prev");
    let mut current = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::Solid(10))
    .build()
    .expect("current");
    current
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 0 {
                row.data()[0] = 30;
                row.data()[1] = 50;
            }
            if y == 1 {
                row.data()[3] = 110;
            }
        });

    let score = score_scene_change(
        &prev,
        &current,
        SceneChangeConfig {
            threshold: 25,
            ..SceneChangeConfig::default()
        },
    )
    .expect("score");

    assert_eq!(score.total_pixels, 8);
    assert_eq!(score.changed_pixels, 2);
    assert_eq!(score.max_delta, 100);
    assert!((score.changed_fraction - 0.25).abs() < 1e-6);
    assert!((score.mean_abs_delta - 20.0).abs() < 1e-6);
    assert!((score.normalized_score - (20.0 / 255.0)).abs() < 1e-6);

    let report = report_scene_change(
        &prev,
        &current,
        SceneChangeConfig {
            threshold: 25,
            ..SceneChangeConfig::default()
        },
    )
    .expect("report");
    assert_eq!(report.score.high_delta_pixels, 0);
    assert_eq!(report.histogram[0], 5);
    assert_eq!(report.histogram[2], 1);
    assert_eq!(report.histogram[6], 1);

    let sum_only = score_scene_change(
        &prev,
        &current,
        SceneChangeConfig {
            mode: SceneChangeMode::SumOnly,
            ..SceneChangeConfig::default()
        },
    )
    .expect("sum-only score");
    assert_eq!(sum_only.total_pixels, 8);
    assert_eq!(sum_only.changed_pixels, 0);
    assert_eq!(sum_only.max_delta, 0);
    assert!((sum_only.mean_abs_delta - 20.0).abs() < 1e-6);
    assert!((sum_only.normalized_score - (20.0 / 255.0)).abs() < 1e-6);
}

#[test]
fn scene_change_score_reads_first_class_luma_sources() {
    for format in [
        FixtureFormat::Rgb3,
        FixtureFormat::Bgr3,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
        FixtureFormat::Yuyv,
        FixtureFormat::Nv12,
    ] {
        let prev = FrameFixture::new(FixtureSize {
            width: 2,
            height: 2,
        })
        .format(format)
        .pattern(FixturePattern::Solid(0))
        .build()
        .expect("prev");
        let current = FrameFixture::new(FixtureSize {
            width: 2,
            height: 2,
        })
        .format(format)
        .pattern(FixturePattern::Solid(255))
        .build()
        .expect("current");

        let score = score_scene_change(
            &prev,
            &current,
            SceneChangeConfig {
                threshold: 100,
                ..SceneChangeConfig::default()
            },
        )
        .expect("score");

        assert_eq!(score.changed_pixels, 4);
        assert_eq!(score.max_delta, 255);
        assert_eq!(score.normalized_score, 1.0);
    }
}

#[test]
fn scene_change_score_rejects_mismatched_and_unsupported_sources() {
    let prev = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build()
    .expect("prev");
    let current = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .build()
    .expect("current");
    let err = score_scene_change(&prev, &current, SceneChangeConfig::default())
        .expect_err("mismatched size should fail");
    assert!(matches!(err, EidosError::IncompatibleFrames { .. }));

    let compressed = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Mjpg)
    .build()
    .expect("compressed");
    let current = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build()
    .expect("current");
    let err = score_scene_change(&compressed, &current, SceneChangeConfig::default())
        .expect_err("compressed source should fail");
    assert!(matches!(err, EidosError::FrameNotReadable { .. }));
}
