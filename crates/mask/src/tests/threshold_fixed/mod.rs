use super::*;
use eidos_core::FrameLeaseCompat as _;
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};

use eidos_core::{
    CvBackendKind, CvEventKind, CvInstrumentedOp, CvMetricsLevel, CvOutputStorage,
    CvParallelismKind, CvPathKind, CvPathPolicy, EidosError, FourCc, FrameLease, MaskFrame,
    cv_path_declaration, set_global_metrics_level,
};
use eidos_frame::FrameRoi;
use eidos_geometry::{PointF, RectI};

#[test]
fn thresholds_native_luma_into_mask() {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("frame");
    let mut mask = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .build_mask()
    .expect("mask");

    ThresholdLuma::new(ThresholdConfig { level: 2 })
        .apply(ThresholdArgs {
            src: (&frame).into(),
            dst: &mut mask,
        })
        .expect("threshold");

    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..4], &[0, 0, 255, 255]);
}

#[test]
fn tightly_packed_native_threshold_matches_all_boundary_levels() {
    let size = FixtureSize {
        width: 257,
        height: 9,
    };
    for format in [FixtureFormat::R8, FixtureFormat::Grey] {
        let frame = FrameFixture::new(size)
            .format(format)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0x5448_5245,
                low: 0,
                high: 255,
            })
            .build()
            .expect("frame");
        let source = visible_frame_bytes(&frame, size.width as usize, size.height as usize);

        for level in [0u8, 1, 127, 128, 254, 255] {
            let mut mask = mask_fixture_with_format(size, format);
            assert_eq!(
                mask.as_frame().descriptor().fourcc,
                format.fourcc(),
                "destination format must not be rewritten"
            );
            ThresholdLuma::new(ThresholdConfig { level })
                .apply(ThresholdArgs {
                    src: (&frame).into(),
                    dst: &mut mask,
                })
                .expect("threshold");

            let expected = source
                .iter()
                .map(|value| if *value >= level { 255 } else { 0 })
                .collect::<Vec<_>>();
            assert_eq!(
                visible_mask_bytes(&mask, size.width as usize, size.height as usize),
                expected,
                "format {format:?}, level {level}"
            );
        }
    }
}

#[test]
fn threshold_level_zero_reports_scalar_fill_across_source_kinds() {
    let size = FixtureSize {
        width: 16,
        height: 2,
    };
    for format in [
        FixtureFormat::R8,
        FixtureFormat::Nv12,
        FixtureFormat::Yuyv,
        FixtureFormat::Bgr3,
    ] {
        let frame = FrameFixture::new(size)
            .format(format)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0x4c56_4c30,
                low: 0,
                high: 255,
            })
            .build()
            .expect("frame");
        let mut mask = FrameFixture::new(size).build_mask().expect("mask");
        let mut op = ThresholdLuma::new(ThresholdConfig { level: 0 })
            .with_metrics_level(CvMetricsLevel::Summary);

        op.apply(ThresholdArgs {
            src: (&frame).into(),
            dst: &mut mask,
        })
        .expect("level-zero threshold");

        assert_eq!(
            visible_mask_bytes(&mask, size.width as usize, size.height as usize),
            vec![255; size.width as usize * size.height as usize],
            "format {format:?}"
        );
        assert_eq!(
            op.metrics().selected_backend,
            CvBackendKind::Scalar,
            "format {format:?}"
        );
    }
}

#[test]
fn threshold_level_zero_roi_reports_scalar_fill_backend() {
    let size = FixtureSize {
        width: 5,
        height: 3,
    };
    let frame = FrameFixture::new(size)
        .format(FixtureFormat::Bgr3)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x524f_4930,
            low: 0,
            high: 255,
        })
        .build()
        .expect("frame");
    let mut mask = FrameFixture::new(size)
        .pattern(FixturePattern::Solid(7))
        .build_mask()
        .expect("mask");
    let mut op = ThresholdLuma::new(ThresholdConfig { level: 0 })
        .with_metrics_level(CvMetricsLevel::Summary);

    op.apply_roi(RoiThresholdArgs {
        src: (&frame).into(),
        dst: &mut mask,
        roi: FrameRoi {
            x: 1,
            y: 1,
            width: 3,
            height: 1,
        },
    })
    .expect("level-zero ROI threshold");

    assert_eq!(
        visible_mask_bytes(&mask, size.width as usize, size.height as usize),
        vec![7, 7, 7, 7, 7, 7, 255, 255, 255, 7, 7, 7, 7, 7, 7]
    );
    assert_eq!(op.metrics().selected_backend, CvBackendKind::Scalar);
    assert_eq!(op.metrics().selected_parallelism, CvParallelismKind::Serial);
}

#[test]
fn fixed_threshold_matches_oracle_across_bench_fixture_patterns() {
    let width = 17;
    let height = 9;
    let size = FixtureSize { width, height };
    let patterns = [
        (
            "gradient",
            FixturePattern::SubpixelGradient {
                origin: 17,
                x_step: 3,
                y_step: 5,
            },
        ),
        (
            "random",
            FixturePattern::DeterministicNoise {
                seed: 0xE1D0_2026,
                low: 0,
                high: 255,
            },
        ),
        (
            "sparse",
            FixturePattern::SingleRect {
                rect: RectI {
                    x: 4,
                    y: 2,
                    width: 3,
                    height: 2,
                },
                value: 255,
                background: 0,
            },
        ),
        (
            "dense",
            FixturePattern::Checkerboard {
                tile: 3,
                low: 16,
                high: 240,
            },
        ),
        (
            "equal_rows",
            FixturePattern::SubpixelGradient {
                origin: 31,
                x_step: 0,
                y_step: 7,
            },
        ),
        ("flat", FixturePattern::Solid(127)),
        (
            "camera_frame",
            FixturePattern::BlurSpot {
                center: PointF { x: 7.14, y: 3.42 },
                radius: 7.65,
                high: 224,
                low: 24,
            },
        ),
    ];

    for (name, pattern) in patterns {
        let frame = FrameFixture::new(size)
            .format(FixtureFormat::R8)
            .stride_padding(3)
            .pattern(pattern)
            .build()
            .expect("frame");
        let expected = visible_frame_bytes(&frame, width as usize, height as usize)
            .into_iter()
            .map(|value| if value >= 128 { 255 } else { 0 })
            .collect::<Vec<_>>();
        let mut mask = FrameFixture::new(size)
            .stride_padding(2)
            .build_mask()
            .expect("mask");

        ThresholdLuma::new(ThresholdConfig { level: 128 })
            .apply(ThresholdArgs {
                src: (&frame).into(),
                dst: &mut mask,
            })
            .expect("threshold");

        assert_eq!(
            visible_mask_bytes(&mask, width as usize, height as usize),
            expected,
            "fixture {name}"
        );
        let plane = mask.as_frame().planes().pop().expect("mask plane");
        for y in 0..height as usize {
            let padding = &plane.data()
                [y * plane.stride() + width as usize..y * plane.stride() + plane.stride()];
            assert_eq!(padding, &[0xA5; 2], "fixture {name} row {y} padding");
        }
    }
}

#[test]
fn threshold_metrics_report_native_path_after_normal_apply() {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("frame");
    let mut mask = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .build_mask()
    .expect("mask");
    let mut op = ThresholdLuma::new(ThresholdConfig { level: 2 })
        .with_metrics_level(CvMetricsLevel::Summary);

    op.apply(ThresholdArgs {
        src: (&frame).into(),
        dst: &mut mask,
    })
    .expect("threshold");

    let metrics = op.metrics();
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.selected_parallelism, CvParallelismKind::Serial);
    assert_eq!(metrics.worker_threads, 1);
    assert_eq!(metrics.counters.input_pixels_read, 4);
    assert_eq!(metrics.counters.output_pixels_written, 4);
    assert_eq!(metrics.counters.input_bytes_read, 4);
    assert_eq!(metrics.counters.output_bytes_written, 4);
    assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
}

#[test]
fn threshold_validation_rejection_does_not_claim_a_path_or_backend() {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .build()
    .expect("frame");
    let mut mask = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .build_mask()
    .expect("mask");
    let mut op = ThresholdLuma::new(ThresholdConfig { level: 128 })
        .with_metrics_level(CvMetricsLevel::Summary);

    let error = op
        .apply(ThresholdArgs {
            src: (&frame).into(),
            dst: &mut mask,
        })
        .expect_err("mismatched dimensions must be rejected");

    assert!(matches!(error, EidosError::IncompatibleFrames { .. }));
    assert_eq!(op.metrics().selected_path, CvPathKind::Unsupported);
    assert_eq!(op.metrics().selected_backend, CvBackendKind::Unknown);
    assert_eq!(
        op.metrics().selected_parallelism,
        CvParallelismKind::Unknown
    );
}

#[cfg(all(
    feature = "simd",
    not(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))),
    not(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))
))]
#[test]
fn threshold_metrics_report_portable_simd_when_it_is_the_preferred_backend() {
    let frame = FrameFixture::new(FixtureSize {
        width: 64,
        height: 2,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("frame");
    let mut mask = FrameFixture::new(FixtureSize {
        width: 64,
        height: 2,
    })
    .build_mask()
    .expect("mask");
    let mut op = ThresholdLuma::new(ThresholdConfig { level: 32 })
        .with_metrics_level(CvMetricsLevel::Summary);

    op.apply(ThresholdArgs {
        src: (&frame).into(),
        dst: &mut mask,
    })
    .expect("threshold");

    let expected = if eidos_frame::row_kernels::simd::is_preferred_u8_backend() {
        CvBackendKind::PortableSimd
    } else {
        CvBackendKind::Scalar
    };
    // The native-luma rows run the RVV kernel first when V is present.
    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    let expected = if eidos_frame::rvv::available() {
        CvBackendKind::Rvv
    } else {
        expected
    };
    assert_eq!(op.metrics().selected_backend, expected);
}

#[cfg(feature = "rayon")]
#[test]
fn threshold_auto_parallelizes_large_strided_frames_and_reports_workers() {
    let size = FixtureSize {
        width: 512,
        height: 1024,
    };
    let frame = FrameFixture::new(size)
        .format(FixtureFormat::R8)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x5eed_2026,
            low: 0,
            high: 255,
        })
        .build()
        .expect("frame");
    let expected = visible_frame_bytes(&frame, 512, 1024)
        .into_iter()
        .map(|value| if value >= 128 { 255 } else { 0 })
        .collect::<Vec<_>>();
    let mut mask = FrameFixture::new(size)
        .stride_padding(5)
        .build_mask()
        .expect("mask");
    let mut op = ThresholdLuma::new(ThresholdConfig { level: 128 })
        .with_metrics_level(CvMetricsLevel::Summary);
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("pool");

    pool.install(|| {
        op.apply(ThresholdArgs {
            src: (&frame).into(),
            dst: &mut mask,
        })
    })
    .expect("threshold");

    assert_eq!(
        visible_mask_bytes(&mask, 512, 1024),
        expected,
        "Rayon output must match the scalar oracle"
    );
    let planned = pool.install(|| {
        eidos_frame::row_execution::planned_parallelism(
            eidos_frame::row_execution::RowExecutionPolicy::Auto,
            crate::threshold::FIXED_THRESHOLD_WORK_HINT,
            1024,
            512 * 1024,
        )
        .expect("plan")
    });
    assert_eq!(op.metrics().selected_parallelism, planned);
    assert_eq!(
        op.metrics().worker_threads,
        if planned == CvParallelismKind::Rayon {
            2
        } else {
            1
        }
    );
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    for storage_row in plane.data().chunks_exact(517) {
        assert_eq!(&storage_row[512..], &[0xa5; 5]);
    }
}

#[test]
fn threshold_supported_paths_can_be_queried_without_running() {
    let native =
        cv_path_declaration(ThresholdLuma::supported_paths(), FourCc::R8, FourCc::R8).expect("R8");
    assert_eq!(native.path_kind, CvPathKind::Native);
    assert_eq!(native.io_shape.input_reads_per_pixel, 1);
    assert!(!native.materializes_intermediate);
    assert!(!native.expects_scratch);

    let packed = cv_path_declaration(ThresholdLuma::supported_paths(), FourCc::BGR3, FourCc::GREY)
        .expect("BGR3");
    assert_eq!(packed.path_kind, CvPathKind::DerivedLuma);
    assert_eq!(packed.io_shape.input_reads_per_pixel, 3);
    assert_eq!(packed.io_shape.output_writes_per_pixel, 1);
    assert!(!packed.materializes_intermediate);

    assert!(
        cv_path_declaration(ThresholdLuma::supported_paths(), FourCc::MJPG, FourCc::R8).is_none()
    );
}

#[test]
fn threshold_metrics_report_derived_luma_and_native_policy_rejection() {
    let frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("frame");
    let mut mask = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .build_mask()
    .expect("mask");
    let mut op = ThresholdLuma::new(ThresholdConfig { level: 200 })
        .with_metrics_level(CvMetricsLevel::Summary);

    op.apply(ThresholdArgs {
        src: (&frame).into(),
        dst: &mut mask,
    })
    .expect("threshold");

    assert_eq!(op.metrics().selected_path, CvPathKind::DerivedLuma);
    assert_eq!(op.metrics().counters.input_bytes_read, 6);
    assert_eq!(op.metrics().counters.output_bytes_written, 2);
    assert_eq!(
        op.metrics().events[0].kind,
        CvEventKind::SelectedDerivedLumaPath
    );

    op.set_path_policy(CvPathPolicy::RequireNative);
    let err = op
        .apply(ThresholdArgs {
            src: (&frame).into(),
            dst: &mut mask,
        })
        .expect_err("derived path should fail when native is required");

    assert!(matches!(err, EidosError::OperationFailed { .. }));
    assert_eq!(op.metrics().counters.fallback_paths, 1);
    assert_eq!(op.metrics().selected_path, CvPathKind::Unsupported);
    assert_eq!(op.metrics().selected_backend, CvBackendKind::Unknown);
    assert_eq!(
        op.metrics().events[0].kind,
        CvEventKind::PathRejectedByPolicy
    );
}

#[test]
fn threshold_constructor_reads_global_metrics_default() {
    set_global_metrics_level(CvMetricsLevel::Detailed);
    let mut op = ThresholdLuma::new(ThresholdConfig { level: 1 });
    assert_eq!(op.metrics_level(), CvMetricsLevel::Detailed);

    op.set_metrics_level(CvMetricsLevel::Off);
    set_global_metrics_level(CvMetricsLevel::Trace);
    assert_eq!(op.metrics_level(), CvMetricsLevel::Off);
    assert_eq!(
        ThresholdLuma::new(ThresholdConfig { level: 1 }).metrics_level(),
        CvMetricsLevel::Trace
    );
    set_global_metrics_level(CvMetricsLevel::Off);
}

#[test]
fn threshold_can_target_roi_without_touching_rest_of_mask() {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("frame");
    let mut mask = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .pattern(FixturePattern::Solid(7))
    .build_mask()
    .expect("mask");

    ThresholdLuma::new(ThresholdConfig { level: 2 })
        .apply_roi(RoiThresholdArgs {
            src: (&frame).into(),
            dst: &mut mask,
            roi: FrameRoi {
                x: 1,
                y: 1,
                width: 2,
                height: 1,
            },
        })
        .expect("threshold ROI");

    let rows = mask.as_frame().visible_rows(0).expect("rows");
    assert_eq!(rows.row(0).unwrap().data(), &[7, 7, 7, 7]);
    assert_eq!(rows.row(1).unwrap().data(), &[7, 0, 255, 7]);
    assert_eq!(rows.row(2).unwrap().data(), &[7, 7, 7, 7]);
}

#[test]
fn threshold_roi_uses_packed_luma_without_touching_rest_of_mask() {
    let frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Bgr3)
    .stride_padding(5)
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("frame");
    let mut mask = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .stride_padding(3)
    .pattern(FixturePattern::Solid(7))
    .build_mask()
    .expect("mask");

    ThresholdLuma::new(ThresholdConfig { level: 5 })
        .apply_roi(RoiThresholdArgs {
            src: (&frame).into(),
            dst: &mut mask,
            roi: FrameRoi {
                x: 1,
                y: 0,
                width: 2,
                height: 1,
            },
        })
        .expect("threshold ROI");

    let rows = mask.as_frame().visible_rows(0).expect("rows");
    assert_eq!(rows.row(0).unwrap().data(), &[7, 0, 255]);
    assert_eq!(rows.row(1).unwrap().data(), &[7, 7, 7]);
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[3..6], &[0xA5, 0xA5, 0xA5]);
    assert_eq!(&plane.data()[9..12], &[0xA5, 0xA5, 0xA5]);
}

#[test]
fn thresholds_packed_bgr_without_materializing_luma_frame() {
    let frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .stride_padding(3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("frame");
    let mut mask = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .stride_padding(2)
    .build_mask()
    .expect("mask");

    ThresholdLuma::new(ThresholdConfig { level: 200 })
        .apply(ThresholdArgs {
            src: (&frame).into(),
            dst: &mut mask,
        })
        .expect("threshold");

    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..2], &[255, 255]);
    assert_eq!(&plane.data()[2..4], &[0xA5, 0xA5]);
}

#[test]
fn thresholds_padded_native_luma_rows() {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .stride_padding(3)
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("frame");
    let mut mask = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .stride_padding(2)
    .build_mask()
    .expect("mask");

    ThresholdLuma::new(ThresholdConfig { level: 2 })
        .apply(ThresholdArgs {
            src: (&frame).into(),
            dst: &mut mask,
        })
        .expect("threshold");

    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..4], &[0, 0, 255, 255]);
    assert_eq!(&plane.data()[4..6], &[0xA5, 0xA5]);
    assert_eq!(&plane.data()[6..10], &[0, 0, 255, 255]);
    assert_eq!(&plane.data()[10..12], &[0xA5, 0xA5]);
}

#[test]
fn thresholds_one_column_native_luma_rows_without_touching_padding() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 5,
    })
    .stride_padding(3)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0] = [0, 50, 51, 200, 49][y];
        });
    let mut mask = FrameFixture::new(FixtureSize {
        width: 1,
        height: 5,
    })
    .stride_padding(2)
    .build_mask()
    .expect("mask");

    ThresholdLuma::new(ThresholdConfig { level: 50 })
        .apply(ThresholdArgs {
            src: (&frame).into(),
            dst: &mut mask,
        })
        .expect("threshold one-column");

    let expected = [0, 255, 255, 255, 0];
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    let stride = plane.stride();
    for (y, &expected) in expected.iter().enumerate() {
        assert_eq!(plane.data()[y * stride], expected, "row {y}");
        assert_eq!(
            &plane.data()[y * stride + 1..y * stride + stride],
            &[0xA5; 2],
            "row {y} padding"
        );
    }
}

#[test]
fn thresholds_yuyv_luma_without_unpacking() {
    let frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .format(FixtureFormat::Yuyv)
    .stride_padding(2)
    .pattern(FixturePattern::Solid(180))
    .build()
    .expect("frame");
    let mut mask = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .build_mask()
    .expect("mask");

    ThresholdLuma::new(ThresholdConfig { level: 128 })
        .apply(ThresholdArgs {
            src: (&frame).into(),
            dst: &mut mask,
        })
        .expect("threshold");

    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..3], &[255, 255, 255]);
}

#[test]
fn threshold_metrics_report_yuyv_derived_luma_path() {
    let frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .format(FixtureFormat::Yuyv)
    .stride_padding(2)
    .pattern(FixturePattern::Solid(180))
    .build()
    .expect("frame");
    let mut mask = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .build_mask()
    .expect("mask");
    let mut op = ThresholdLuma::new(ThresholdConfig { level: 128 })
        .with_metrics_level(CvMetricsLevel::Summary);

    op.apply(ThresholdArgs {
        src: (&frame).into(),
        dst: &mut mask,
    })
    .expect("threshold");

    assert_eq!(op.metrics().selected_path, CvPathKind::DerivedLuma);
    assert_eq!(op.metrics().input_format, Some(FourCc::YUYV));
    assert_eq!(op.metrics().counters.input_bytes_read, 6);
    assert_eq!(op.metrics().counters.output_bytes_written, 3);
    assert_eq!(
        op.metrics().events[0].kind,
        CvEventKind::SelectedDerivedLumaPath
    );
}

#[test]
fn thresholds_nv12_luma_plane_without_touching_uv() {
    let size = FixtureSize {
        width: 4,
        height: 2,
    };
    let mut frame = FrameFixture::new(size)
        .format(FixtureFormat::Nv12)
        .build()
        .expect("nv12 frame");
    frame
        .visible_rows_mut(0)
        .expect("y plane")
        .for_each_row_mut(|_, mut row| {
            row.data().copy_from_slice(&[0, 64, 128, 255]);
        });
    frame
        .write()
        .expect("write")
        .plane(1)
        .expect("uv plane")
        .data
        .fill(200);
    let uv_before = frame.planes()[1].data().to_vec();

    for output_format in [FixtureFormat::R8, FixtureFormat::Grey] {
        let mut mask = mask_fixture_with_format(size, output_format);
        ThresholdLuma::new(ThresholdConfig { level: 128 })
            .apply(ThresholdArgs {
                src: (&frame).into(),
                dst: &mut mask,
            })
            .expect("threshold");

        assert_eq!(
            visible_mask_bytes(&mask, size.width as usize, size.height as usize),
            vec![0, 0, 255, 255, 0, 0, 255, 255],
            "output {output_format:?}"
        );
        assert_eq!(mask.as_frame().descriptor().fourcc, output_format.fourcc());
        assert_eq!(
            frame.planes()[1].data(),
            uv_before,
            "NV12 UV storage changed for output {output_format:?}"
        );
    }
}

#[test]
fn threshold_metrics_report_nv12_direct_y_plane_path() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .format(FixtureFormat::Nv12)
    .build()
    .expect("nv12 frame");
    frame
        .visible_rows_mut(0)
        .expect("y plane")
        .for_each_row_mut(|_, mut row| {
            row.data().copy_from_slice(&[0, 64, 128, 255]);
        });
    let mut mask = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .build_mask()
    .expect("mask");
    let mut op = ThresholdLuma::new(ThresholdConfig { level: 128 })
        .with_metrics_level(CvMetricsLevel::Summary);

    op.apply(ThresholdArgs {
        src: (&frame).into(),
        dst: &mut mask,
    })
    .expect("threshold");

    assert_eq!(op.metrics().selected_path, CvPathKind::Native);
    assert_eq!(op.metrics().input_format, Some(FourCc::NV12));
    assert_eq!(op.metrics().counters.input_bytes_read, 8);
    assert_eq!(op.metrics().counters.output_bytes_written, 8);
    assert_eq!(op.metrics().events[0].kind, CvEventKind::SelectedNativePath);
}

#[test]
fn threshold_can_allocate_mask_destination() {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .format(FixtureFormat::Bgr3)
    .build()
    .expect("frame");
    let op = ThresholdLuma::new(ThresholdConfig { level: 1 });

    let mask = op.allocate_dst(&frame, 99).expect("mask");

    assert_eq!(mask.as_frame().descriptor().timestamp, 99);
    assert_eq!(mask.as_frame().descriptor().fourcc, FourCc::R8);
    assert_eq!(mask.as_frame().descriptor().width, 4);
    assert_eq!(mask.as_frame().descriptor().height, 2);
}

#[test]
fn threshold_can_apply_to_new_mask() {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("frame");

    let mask = ThresholdLuma::new(ThresholdConfig { level: 2 })
        .apply_to_new(&frame, 44)
        .expect("mask");

    assert_eq!(mask.as_frame().descriptor().timestamp, 44);
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..4], &[0, 0, 255, 255]);
}

#[test]
fn threshold_output_policy_can_allocate_mask() {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("frame");

    let mut op = ThresholdLuma::new(ThresholdConfig { level: 2 })
        .with_metrics_level(CvMetricsLevel::Summary);

    let output = op
        .apply_with_output(ThresholdOutputArgs {
            src: (&frame).into(),
            output: MaskOutput::Alloc(MaskSpec {
                timestamp: 88,
                stride_alignment: Some(4),
                plane_alignment: None,
            }),
        })
        .expect("threshold");

    let MaskOutputResult::Allocated(mask) = output else {
        panic!("expected allocated mask");
    };
    assert_eq!(mask.as_frame().descriptor().timestamp, 88);
    assert_eq!(mask.as_frame().planes().pop().expect("plane").stride(), 4);
    assert_eq!(op.metrics().output_storage, CvOutputStorage::Allocated);
    assert_eq!(op.metrics().counters.output_allocations, 1);
    assert!(op.metrics().counters.output_bytes_allocated >= 4);
    assert_eq!(
        op.metrics().events.last().expect("event").kind,
        CvEventKind::AllocatedOutput
    );
}

#[test]
fn threshold_output_policy_accepts_grey_borrowed_mask() {
    let frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("frame");
    let grey = FrameFixture::new(FixtureSize {
        width: 3,
        height: 1,
    })
    .format(FixtureFormat::Grey)
    .build()
    .expect("grey mask frame");
    let mut mask = MaskFrame::try_from_frame(grey).expect("mask");

    let mut op = ThresholdLuma::new(ThresholdConfig { level: 1 })
        .with_metrics_level(CvMetricsLevel::Summary);

    let output = op
        .apply_with_output(ThresholdOutputArgs {
            src: (&frame).into(),
            output: MaskOutput::Borrowed(&mut mask),
        })
        .expect("threshold");

    let MaskOutputResult::Borrowed(mask) = output else {
        panic!("expected borrowed mask");
    };
    assert_eq!(mask.as_frame().descriptor().fourcc, FourCc::GREY);
    let plane = mask.as_frame().planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..3], &[0, 255, 255]);
    assert_eq!(op.metrics().output_storage, CvOutputStorage::Borrowed);
    assert_eq!(op.metrics().counters.output_allocations, 0);
    assert_eq!(op.metrics().counters.output_bytes_allocated, 0);
    assert_eq!(
        op.metrics().events.last().expect("event").kind,
        CvEventKind::BorrowedOutput
    );
}

fn visible_frame_bytes(frame: &FrameLease, width: usize, height: usize) -> Vec<u8> {
    let plane = frame.planes().pop().expect("plane");
    let mut out = Vec::with_capacity(width.saturating_mul(height));
    for y in 0..height {
        let start = y * plane.stride();
        out.extend_from_slice(&plane.data()[start..start + width]);
    }
    out
}

fn visible_mask_bytes(mask: &MaskFrame, width: usize, height: usize) -> Vec<u8> {
    let plane = mask.as_frame().planes().pop().expect("plane");
    let mut out = Vec::with_capacity(width.saturating_mul(height));
    for y in 0..height {
        let start = y * plane.stride();
        out.extend_from_slice(&plane.data()[start..start + width]);
    }
    out
}

fn mask_fixture_with_format(size: FixtureSize, format: FixtureFormat) -> MaskFrame {
    let frame = FrameFixture::new(size)
        .format(format)
        .build()
        .expect("mask frame");
    MaskFrame::try_from_frame(frame).expect("mask")
}
