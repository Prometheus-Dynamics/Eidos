use super::*;

#[test]
fn box_blur_radius_zero_copies_luma_to_destination() {
    let src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut dst = luma_dst(4, 1, 2);

    BoxBlur::new(BlurConfig {
        radius: 0,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("blur");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..4], &[0, 1, 2, 3]);
    assert_eq!(&plane.data()[4..6], &[0xA5, 0xA5]);
}

#[test]
fn box_blur_uses_constant_border() {
    let src = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .pattern(FixturePattern::Solid(90))
    .build()
    .expect("src");
    let mut dst = luma_dst(1, 1, 0);

    BoxBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Constant(0),
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("blur");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..1], &[10]);
}

#[test]
fn box_blur_reuses_row_scratch_for_large_radius() {
    let src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut dst = luma_dst(5, 5, 0);
    let mut blur = BoxBlur::new(BlurConfig {
        radius: 2,
        border: BorderMode::Clamp,
    });

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("first blur");
    assert_eq!(blur.scratch_capacity_pixels(), 5);

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("second blur");
    assert_eq!(blur.scratch_capacity_pixels(), 5);
}

#[test]
fn box_blur_metrics_report_native_path_destination_writes_and_scratch() {
    let src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("src");
    let mut dst = luma_dst(5, 5, 0);
    let mut blur = BoxBlur::new(BlurConfig {
        radius: 2,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("blur");

    let metrics = blur.metrics();
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 25);
    assert_eq!(metrics.counters.output_pixels_written, 25);
    assert_eq!(metrics.counters.input_bytes_read, 25);
    assert_eq!(metrics.counters.output_bytes_written, 25);
    assert!(metrics.counters.scratch_high_water_bytes >= 40);
    assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
    assert!(
        metrics
            .events
            .iter()
            .any(|event| event.kind == CvEventKind::ReusedScratch)
    );
}

#[test]
fn box_blur_reads_packed_bgr_luma_without_materializing_gray() {
    let src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("src");
    let mut dst = luma_dst(2, 1, 1);

    BoxBlur::new(BlurConfig {
        radius: 0,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("blur");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..2], &[255, 255]);
    assert_eq!(&plane.data()[2..3], &[0xA5]);
}

#[test]
fn box_blur_metrics_report_derived_luma_and_native_policy_rejection() {
    let src = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("src");
    let mut dst = luma_dst(2, 1, 0);
    let mut blur = BoxBlur::new(BlurConfig {
        radius: 0,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Summary);

    blur.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("blur");

    assert_eq!(blur.metrics().selected_path, CvPathKind::DerivedLuma);
    assert_eq!(
        blur.metrics().events[0].kind,
        CvEventKind::SelectedDerivedLumaPath
    );

    blur.set_path_policy(CvPathPolicy::RequireNative);
    let err = blur
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect_err("derived path should fail when native is required");

    assert!(matches!(err, EidosError::OperationFailed { .. }));
    assert_eq!(blur.metrics().counters.fallback_paths, 1);
    assert_eq!(
        blur.metrics().events[0].kind,
        CvEventKind::PathRejectedByPolicy
    );
}

#[test]
fn box_blur_supported_paths_can_be_queried_without_running() {
    let native =
        cv_path_declaration(BoxBlur::supported_paths(), FourCc::R8, FourCc::R8).expect("native");
    assert_eq!(native.path_kind, CvPathKind::Native);
    assert!(native.expects_scratch);

    let packed =
        cv_path_declaration(BoxBlur::supported_paths(), FourCc::BGR3, FourCc::R8).expect("packed");
    assert_eq!(packed.path_kind, CvPathKind::DerivedLuma);
    assert_eq!(packed.io_shape.input_reads_per_pixel, 3);
    assert_eq!(packed.io_shape.output_writes_per_pixel, 1);
    assert!(!packed.materializes_intermediate);

    assert!(cv_path_declaration(BoxBlur::supported_paths(), FourCc::MJPG, FourCc::R8).is_none());
}

#[test]
fn box_blur_reads_all_first_cut_luma_sources() {
    for format in [
        FixtureFormat::Rgb3,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
        FixtureFormat::Nv12,
        FixtureFormat::Yuyv,
    ] {
        let src = FrameFixture::new(FixtureSize {
            width: 2,
            height: 2,
        })
        .format(format)
        .pattern(FixturePattern::Solid(255))
        .build()
        .expect("src");
        let mut dst = luma_dst(2, 2, 1);

        BoxBlur::new(BlurConfig {
            radius: 0,
            border: BorderMode::Clamp,
        })
        .apply(FrameToFrameArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("blur");

        let plane = dst.as_frame().planes().pop().expect("dst plane");
        assert_eq!(&plane.data()[0..2], &[255, 255]);
        assert_eq!(&plane.data()[3..5], &[255, 255]);
    }
}

#[test]
fn blur_filters_match_full_frame_luma_oracles() {
    let source = [
        3, 17, 29, 43, 61, 71, 83, 97, 109, 127, 139, 149, 163, 181, 193, 211, 223, 227, 239, 251,
    ];
    let src = luma_src(5, 4, 3, &source);

    let mut box_dst = luma_dst(5, 4, 2);
    BoxBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Constant(7),
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut box_dst,
    })
    .expect("box blur");
    assert_eq!(
        visible_luma_bytes(box_dst.as_frame(), 5, 4),
        box_blur_oracle(&source, 5, 4, 1, 7)
    );

    let mut gaussian_dst = luma_dst(5, 4, 1);
    GaussianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &src,
        dst: &mut gaussian_dst,
    })
    .expect("gaussian blur");
    assert_eq!(
        visible_luma_bytes(gaussian_dst.as_frame(), 5, 4),
        gaussian_3x3_clamp_oracle(&source, 5, 4)
    );

    let median_source = [
        40, 40, 80, 90, 100, 40, 250, 80, 5, 100, 60, 60, 70, 90, 120, 60, 10, 70, 90, 120,
    ];
    let median_src = luma_src(5, 4, 4, &median_source);
    let mut median_dst = luma_dst(5, 4, 3);
    MedianBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Clamp,
    })
    .apply(FrameToFrameArgs {
        src: &median_src,
        dst: &mut median_dst,
    })
    .expect("median blur");
    assert_eq!(
        visible_luma_bytes(median_dst.as_frame(), 5, 4),
        median_blur_oracle(&median_source, 5, 4, 1)
    );
}
