use super::*;

#[test]
fn unsharp_mask_boosts_local_contrast_in_place() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 3,
            height: 3,
        })
        .pattern(FixturePattern::Solid(50))
        .build()
        .expect("frame"),
    );
    frame
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[1] = 100;
            }
        });
    let mut unsharp = UnsharpMask::new(UnsharpMaskConfig {
        radius: 1,
        amount: 1.0,
        border: BorderMode::Clamp,
    });

    unsharp
        .apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("unsharp");

    assert_eq!(unsharp.scratch_capacity_pixels(), 0);
    assert!(unsharp.scratch_capacity_bytes() < 256 * 256);
    let plane = frame.as_frame().planes().pop().expect("unsharp plane");
    assert_eq!(&plane.data()[4..5], &[137]);
}

#[test]
fn unsharp_mask_matches_full_frame_gaussian_blend_oracle() {
    let source = [
        20, 24, 35, 40, 50, 22, 120, 60, 42, 55, 25, 64, 200, 70, 58, 30, 45, 66, 80, 95,
    ];
    let mut frame = luma_frame(5, 4, 2, &source);

    UnsharpMask::new(UnsharpMaskConfig {
        radius: 1,
        amount: 0.75,
        border: BorderMode::Clamp,
    })
    .apply(LumaInPlaceArgs { frame: &mut frame })
    .expect("unsharp");

    assert_eq!(
        visible_luma_bytes(frame.as_frame(), 5, 4),
        unsharp_oracle(&source, 5, 4, 1, 0.75)
    );
    let plane = frame.as_frame().planes().pop().expect("unsharp plane");
    assert_eq!(&plane.data()[5..7], &[0xA5, 0xA5]);
}

#[test]
fn common_unsharp_mask_uses_linear_blend_without_full_frame_scratch() {
    let source = [
        20, 24, 35, 40, 50, 22, 120, 60, 42, 55, 25, 64, 200, 70, 58, 30, 45, 66, 80, 95,
    ];
    for amount in [0.5, 0.75, 1.0] {
        let mut frame = luma_frame(5, 4, 2, &source);
        let mut unsharp = UnsharpMask::new(UnsharpMaskConfig {
            radius: 1,
            amount,
            border: BorderMode::Clamp,
        });

        unsharp
            .apply(LumaInPlaceArgs { frame: &mut frame })
            .expect("unsharp");

        assert_eq!(
            visible_luma_bytes(frame.as_frame(), 5, 4),
            unsharp_oracle(&source, 5, 4, 1, amount),
            "amount {amount}"
        );
        assert!(unsharp.scratch_capacity_bytes() < 256 * 256);
    }
}

#[test]
fn unsharp_mask_matches_one_column_oracle_without_touching_padding() {
    let source = [20, 120, 40, 220, 60];
    let mut frame = luma_frame(1, 5, 3, &source);

    UnsharpMask::new(UnsharpMaskConfig {
        radius: 1,
        amount: 0.75,
        border: BorderMode::Clamp,
    })
    .apply(LumaInPlaceArgs { frame: &mut frame })
    .expect("one-column unsharp");

    assert_eq!(
        visible_luma_bytes(frame.as_frame(), 1, 5),
        unsharp_oracle(&source, 1, 5, 1, 0.75)
    );
    let plane = frame.as_frame().planes().pop().expect("unsharp plane");
    let stride = plane.stride();
    for y in 0..5 {
        assert_eq!(
            &plane.data()[y * stride + 1..y * stride + stride],
            &[0xA5; 3]
        );
    }
}

#[test]
fn unsharp_metrics_report_in_place_io_scratch_and_stages() {
    let source = [
        20, 24, 35, 40, 50, 22, 120, 60, 42, 55, 25, 64, 200, 70, 58, 30, 45, 66, 80, 95,
    ];
    let mut frame = luma_frame(5, 4, 0, &source);
    let mut unsharp = UnsharpMask::new(UnsharpMaskConfig {
        radius: 2,
        amount: 0.9,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    unsharp
        .apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("unsharp");

    let metrics = unsharp.metrics();
    assert_eq!(
        metrics.operation_id,
        eidos_core::CvOperationId::FilterUnsharpMask
    );
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 20);
    assert_eq!(metrics.counters.output_pixels_written, 20);
    assert_eq!(metrics.counters.input_bytes_read, 20);
    assert_eq!(metrics.counters.output_bytes_written, 20);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        unsharp.scratch_capacity_bytes()
    );
    assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
    assert_eq!(
        metrics
            .stage_timings
            .iter()
            .map(|stage| stage.stage_id)
            .collect::<Vec<_>>(),
        vec![1, 2, 3]
    );
}

#[test]
fn high_boost_sharpen_boosts_local_contrast_in_place() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 3,
            height: 3,
        })
        .pattern(FixturePattern::Solid(50))
        .build()
        .expect("frame"),
    );
    frame
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 1 {
                row.data()[1] = 100;
            }
        });
    let mut sharpen = HighBoostSharpen::new(HighBoostConfig {
        radius: 1,
        boost: 2.0,
        border: BorderMode::Clamp,
    });

    sharpen
        .apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("high boost");

    assert_eq!(sharpen.scratch_capacity_pixels(), 0);
    assert!(sharpen.scratch_capacity_bytes() < 256 * 256);
    let plane = frame.as_frame().planes().pop().expect("high boost plane");
    assert_eq!(&plane.data()[4..5], &[137]);
}

#[test]
fn high_boost_sharpen_matches_full_frame_gaussian_blend_oracle() {
    let source = [
        20, 24, 35, 40, 50, 22, 120, 60, 42, 55, 25, 64, 200, 70, 58, 30, 45, 66, 80, 95,
    ];
    let mut frame = luma_frame(5, 4, 2, &source);

    HighBoostSharpen::new(HighBoostConfig {
        radius: 1,
        boost: 1.6,
        border: BorderMode::Clamp,
    })
    .apply(LumaInPlaceArgs { frame: &mut frame })
    .expect("high boost");

    assert_eq!(
        visible_luma_bytes(frame.as_frame(), 5, 4),
        high_boost_oracle(&source, 5, 4, 1, 1.6)
    );
    let plane = frame.as_frame().planes().pop().expect("high boost plane");
    assert_eq!(&plane.data()[5..7], &[0xA5, 0xA5]);
}

#[test]
fn common_high_boost_uses_linear_blend_without_full_frame_scratch() {
    let source = [
        20, 24, 35, 40, 50, 22, 120, 60, 42, 55, 25, 64, 200, 70, 58, 30, 45, 66, 80, 95,
    ];
    for boost in [1.5, 2.0] {
        let mut frame = luma_frame(5, 4, 2, &source);
        let mut sharpen = HighBoostSharpen::new(HighBoostConfig {
            radius: 1,
            boost,
            border: BorderMode::Clamp,
        });

        sharpen
            .apply(LumaInPlaceArgs { frame: &mut frame })
            .expect("high boost");

        assert_eq!(
            visible_luma_bytes(frame.as_frame(), 5, 4),
            high_boost_oracle(&source, 5, 4, 1, boost),
            "boost {boost}"
        );
        assert!(sharpen.scratch_capacity_bytes() < 256 * 256);
    }
}

#[test]
fn high_boost_sharpen_matches_one_column_oracle_without_touching_padding() {
    let source = [20, 120, 40, 220, 60];
    let mut frame = luma_frame(1, 5, 3, &source);

    HighBoostSharpen::new(HighBoostConfig {
        radius: 1,
        boost: 1.6,
        border: BorderMode::Clamp,
    })
    .apply(LumaInPlaceArgs { frame: &mut frame })
    .expect("one-column high boost");

    assert_eq!(
        visible_luma_bytes(frame.as_frame(), 1, 5),
        high_boost_oracle(&source, 1, 5, 1, 1.6)
    );
    let plane = frame.as_frame().planes().pop().expect("high boost plane");
    let stride = plane.stride();
    for y in 0..5 {
        assert_eq!(
            &plane.data()[y * stride + 1..y * stride + stride],
            &[0xA5; 3]
        );
    }
}

#[test]
fn high_boost_metrics_report_in_place_io_scratch_and_stages() {
    let source = [
        20, 24, 35, 40, 50, 22, 120, 60, 42, 55, 25, 64, 200, 70, 58, 30, 45, 66, 80, 95,
    ];
    let mut frame = luma_frame(5, 4, 0, &source);
    let mut sharpen = HighBoostSharpen::new(HighBoostConfig {
        radius: 2,
        boost: 1.6,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Detailed);

    sharpen
        .apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("high boost");

    let metrics = sharpen.metrics();
    assert_eq!(
        metrics.operation_id,
        eidos_core::CvOperationId::FilterHighBoostSharpen
    );
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.input_format, Some(FourCc::R8));
    assert_eq!(metrics.output_format, Some(FourCc::R8));
    assert_eq!(metrics.counters.input_pixels_read, 20);
    assert_eq!(metrics.counters.output_pixels_written, 20);
    assert_eq!(metrics.counters.input_bytes_read, 20);
    assert_eq!(metrics.counters.output_bytes_written, 20);
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        sharpen.scratch_capacity_bytes()
    );
    assert_eq!(metrics.events[0].kind, CvEventKind::SelectedNativePath);
    assert_eq!(
        metrics
            .stage_timings
            .iter()
            .map(|stage| stage.stage_id)
            .collect::<Vec<_>>(),
        vec![1, 2, 3]
    );
}
