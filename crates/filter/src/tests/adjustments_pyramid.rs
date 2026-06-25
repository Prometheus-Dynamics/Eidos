use super::*;

#[test]
fn gamma_and_equalize_mutate_luma_in_place() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 4,
            height: 1,
        })
        .pattern(FixturePattern::HorizontalGradient)
        .build()
        .expect("frame"),
    );

    GammaCorrection::new(GammaConfig { gamma: 2.0 })
        .apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("gamma");
    let gamma_plane = frame.as_frame().planes().pop().expect("gamma plane");
    assert!(gamma_plane.data()[1] > 1);

    EqualizeHistogram::new()
        .apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("equalize");
    let equalized = frame.as_frame().planes().pop().expect("equalized plane");
    assert_eq!(equalized.data()[0], 0);
}

#[test]
fn log_intensity_correction_uses_named_lookup_table() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 4,
            height: 1,
        })
        .stride_padding(1)
        .build()
        .expect("frame"),
    );
    frame
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[..4].copy_from_slice(&[0, 32, 128, 255]));

    let mut op = LogIntensityCorrection::new(LogIntensityConfig { gain: 8.0 });
    assert_eq!(op.table()[0], 0);
    assert_eq!(op.table()[255], 255);
    assert!(op.table()[32] > 32);
    assert!(op.table()[128] > 128);
    op.apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("log intensity");

    let plane = frame.as_frame().planes().pop().expect("log plane");
    assert_eq!(plane.data()[0], 0);
    assert!(plane.data()[1] > 32);
    assert!(plane.data()[2] > 128);
    assert_eq!(plane.data()[3], 255);
    assert_eq!(plane.data()[4], 0xA5);
}

#[test]
fn equalize_histogram_reports_fixed_scratch_capacity_across_frames() {
    let mut first = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 8,
            height: 1,
        })
        .pattern(FixturePattern::HorizontalGradient)
        .build()
        .expect("first"),
    );
    let mut second = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 8,
            height: 1,
        })
        .pattern(FixturePattern::Solid(17))
        .build()
        .expect("second"),
    );
    let mut equalize = EqualizeHistogram::new();
    let fixed_capacity = std::mem::size_of::<[u32; 256]>() + std::mem::size_of::<[u8; 256]>();
    assert_eq!(equalize.scratch_capacity_bytes(), fixed_capacity);
    assert_eq!(equalize.retained_capacity_bytes(), fixed_capacity);

    equalize
        .apply(LumaInPlaceArgs { frame: &mut first })
        .expect("first equalize");
    assert_eq!(equalize.scratch_capacity_bytes(), fixed_capacity);
    assert_eq!(equalize.retained_capacity_bytes(), fixed_capacity);
    equalize
        .apply(LumaInPlaceArgs { frame: &mut second })
        .expect("second equalize");
    assert_eq!(equalize.scratch_capacity_bytes(), fixed_capacity);
    assert_eq!(equalize.retained_capacity_bytes(), fixed_capacity);
}

#[test]
fn lut_contrast_stretch_and_minmax_normalize_mutate_luma_in_place() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 4,
            height: 1,
        })
        .stride_padding(1)
        .build()
        .expect("frame"),
    );
    frame
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[..4].copy_from_slice(&[10, 20, 30, 40]));

    ContrastStretch::new(ContrastStretchConfig { low: 20, high: 40 })
        .apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("contrast stretch");
    let plane = frame.as_frame().planes().pop().expect("stretched plane");
    assert_eq!(&plane.data()[0..4], &[0, 0, 128, 255]);
    assert_eq!(&plane.data()[4..5], &[0xA5]);

    frame
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[..4].copy_from_slice(&[10, 20, 30, 40]));
    let range = MinMaxNormalize::new()
        .apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("normalize");
    assert_eq!(range, (10, 40));
    let plane = frame.as_frame().planes().pop().expect("normalized plane");
    assert_eq!(&plane.data()[0..4], &[0, 85, 170, 255]);

    let mut table = [0u8; 256];
    for (index, value) in table.iter_mut().enumerate() {
        *value = 255 - index as u8;
    }
    ApplyLut::new(table)
        .apply(LutArgs { frame: &mut frame })
        .expect("lut");
    let plane = frame.as_frame().planes().pop().expect("lut plane");
    assert_eq!(&plane.data()[0..4], &[255, 170, 85, 0]);
    assert_eq!(&plane.data()[4..5], &[0xA5]);
}

#[test]
fn tile_percentile_contrast_stretch_scales_each_tile_in_place() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 4,
            height: 1,
        })
        .stride_padding(1)
        .build()
        .expect("frame"),
    );
    frame
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[..4].copy_from_slice(&[10, 20, 30, 40]));

    let mut op = TilePercentileContrastStretch::new(TilePercentileContrastConfig {
        tile_width: 2,
        tile_height: 1,
        low_percentile_milli: 0,
        high_percentile_milli: 1000,
    });
    assert_eq!(
        op.scratch_capacity_bytes(),
        std::mem::size_of::<[u32; 256]>()
    );
    assert_eq!(op.retained_capacity_bytes(), op.scratch_capacity_bytes());
    op.apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("tile percentile stretch");

    let plane = frame.as_frame().planes().pop().expect("tile stretch plane");
    assert_eq!(&plane.data()[0..4], &[0, 255, 0, 255]);
    assert_eq!(&plane.data()[4..5], &[0xA5]);
}

#[test]
fn tile_mean_stddev_normalize_targets_flat_tiles_without_touching_padding() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 4,
            height: 1,
        })
        .stride_padding(1)
        .build()
        .expect("frame"),
    );
    frame
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[..4].copy_from_slice(&[10, 10, 200, 200]));

    TileMeanStddevNormalize::new(TileMeanStddevNormalizeConfig {
        tile_width: 2,
        tile_height: 1,
        target_mean: 128,
        target_stddev: 32,
        min_stddev: 4,
    })
    .apply(LumaInPlaceArgs { frame: &mut frame })
    .expect("tile mean/stddev normalize");

    let plane = frame.as_frame().planes().pop().expect("normalized plane");
    assert_eq!(&plane.data()[0..4], &[128, 128, 128, 128]);
    assert_eq!(&plane.data()[4..5], &[0xA5]);
}

#[test]
fn tile_mean_stddev_fixed_point_normalize_is_named_approximate_mode() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 4,
            height: 1,
        })
        .stride_padding(1)
        .build()
        .expect("frame"),
    );
    frame
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[..4].copy_from_slice(&[0, 64, 128, 255]));

    let op_config = TileMeanStddevNormalizeConfig {
        tile_width: 4,
        tile_height: 1,
        target_mean: 128,
        target_stddev: 32,
        min_stddev: 4,
    };
    let mut op = TileMeanStddevFixedPointNormalize::new(op_config);
    assert_eq!(op.config(), op_config);
    op.apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("fixed-point tile mean/stddev normalize");

    let plane = frame.as_frame().planes().pop().expect("normalized plane");
    assert_eq!(&plane.data()[0..4], &[90, 112, 134, 177]);
    assert_eq!(&plane.data()[4..5], &[0xA5]);
}

#[test]
fn integral_mean_stddev_normalize_uses_local_windows_and_preserves_padding() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 4,
            height: 1,
        })
        .stride_padding(1)
        .build()
        .expect("frame"),
    );
    frame
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[..4].copy_from_slice(&[0, 64, 128, 255]));

    let mut op = IntegralMeanStddevNormalize::new(IntegralMeanStddevNormalizeConfig {
        radius: 1,
        target_mean: 128,
        target_stddev: 32,
        min_stddev: 4,
    });
    op.apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("integral mean/stddev normalize");

    let plane = frame.as_frame().planes().pop().expect("normalized plane");
    assert_eq!(&plane.data()[0..4], &[96, 128, 120, 160]);
    assert_eq!(&plane.data()[4..5], &[0xA5]);
    assert!(op.scratch_capacity_bytes() >= 10 * std::mem::size_of::<u32>());
    assert_eq!(op.retained_capacity_bytes(), op.scratch_capacity_bytes());
}

#[test]
fn row_ring_mean_stddev_normalize_uses_local_windows_and_preserves_padding() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .stride_padding(1)
    .build()
    .expect("source frame");
    src.visible_rows_mut(0)
        .expect("source rows")
        .for_each_row_mut(|_, mut row| row.data()[..4].copy_from_slice(&[0, 64, 128, 255]));
    let mut dst = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 4,
            height: 1,
        })
        .stride_padding(1)
        .build()
        .expect("destination frame"),
    );

    let mut op = RowRingMeanStddevNormalize::new(RowRingMeanStddevNormalizeConfig {
        radius: 1,
        target_mean: 128,
        target_stddev: 32,
        min_stddev: 4,
    });
    op.apply(FrameToFrameArgs {
        src: &src,
        dst: &mut dst,
    })
    .expect("row-ring mean/stddev normalize");

    let plane = dst.as_frame().planes().pop().expect("normalized plane");
    assert_eq!(&plane.data()[0..4], &[96, 128, 120, 160]);
    assert_eq!(&plane.data()[4..5], &[0xA5]);
    assert!(op.scratch_capacity_bytes() >= 4 * std::mem::size_of::<u32>());
    assert_eq!(op.retained_capacity_bytes(), op.scratch_capacity_bytes());
    assert!(
        op.scratch_capacity_bytes()
            <= 4 * (std::mem::size_of::<u32>() + std::mem::size_of::<u64>())
    );
}

#[test]
fn tile_mean_gain_map_correction_scales_tiles_from_downscaled_means() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 4,
            height: 1,
        })
        .stride_padding(1)
        .build()
        .expect("frame"),
    );
    frame
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| row.data()[..4].copy_from_slice(&[64, 64, 128, 128]));

    let mut op = TileMeanGainMapCorrection::new(TileMeanGainMapConfig {
        tile_width: 2,
        tile_height: 1,
        target_mean: 128,
        min_mean: 1,
        max_gain_milli: 4000,
    });
    op.apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("tile mean gain-map correction");

    let plane = frame.as_frame().planes().pop().expect("gain-map plane");
    assert_eq!(&plane.data()[0..4], &[128, 128, 128, 128]);
    assert_eq!(&plane.data()[4..5], &[0xA5]);
    assert!(op.scratch_capacity_bytes() >= 2 * std::mem::size_of::<u16>());
    assert!(op.scratch_capacity_bytes() <= 8 * std::mem::size_of::<u16>());
    assert_eq!(op.retained_capacity_bytes(), op.scratch_capacity_bytes());
}

#[test]
fn apply_lut_preserves_padding_on_one_column_frames() {
    let mut frame = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 1,
            height: 4,
        })
        .stride_padding(2)
        .build()
        .expect("frame"),
    );
    frame
        .as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| row.data()[0] = [0, 32, 128, 255][y]);

    let mut table = [0u8; 256];
    for (index, value) in table.iter_mut().enumerate() {
        *value = index.saturating_mul(2).min(255) as u8;
    }
    ApplyLut::new(table)
        .apply(LutArgs { frame: &mut frame })
        .expect("lut");

    let plane = frame.as_frame().planes().pop().expect("lut plane");
    assert_eq!(
        plane.data(),
        &[
            0, 0xA5, 0xA5, 64, 0xA5, 0xA5, 255, 0xA5, 0xA5, 255, 0xA5, 0xA5
        ]
    );
}

#[test]
fn filter_boundary_contracts_are_queryable_from_public_api() {
    assert_eq!(
        GuidedFilterDecision::current(),
        GuidedFilterDecision::BelongsInFilter
    );
    assert_eq!(
        NonLocalMeansBoundary::current(),
        [
            NonLocalMeansBoundary::DenoisePrimitiveBelongsInFilter,
            NonLocalMeansBoundary::PatchSearchAccelerationDeferred,
        ]
    );
    assert_eq!(
        GaborFrequencyBoundary::current(),
        [
            GaborFrequencyBoundary::SpatialGaborBelongsInFilter,
            GaborFrequencyBoundary::FrequencyDomainTransformsBelongOutsideFilter,
        ]
    );
    assert_eq!(
        CannyStageOwner::for_stage(CannyStage::Gradient),
        CannyStageOwner::Filter
    );
    assert_eq!(
        CannyStageOwner::for_stage(CannyStage::Hysteresis),
        CannyStageOwner::Mask
    );
    assert_eq!(
        CannyStageOwner::for_stage(CannyStage::PipelineComposition),
        CannyStageOwner::DetectorOrFacade
    );
    assert_eq!(
        HistogramEqualizationHandoff::unmasked_luma(),
        HistogramEqualizationHandoff::UnmaskedLumaEqualizationInFilter
    );
    assert_eq!(
        HistogramEqualizationHandoff::masked_or_color(),
        HistogramEqualizationHandoff::MaskedHistogramAndColorStatsInColor
    );
}

#[test]
fn filter_format_policy_exposes_supported_and_rejected_sources() {
    let native = FilterFormatPolicy::for_method(FilterMethod::Blur, eidos_core::FourCc::R8);
    let packed = FilterFormatPolicy::for_method(FilterMethod::Edge, eidos_core::FourCc::BGR3);
    let high = FilterFormatPolicy::for_method(FilterMethod::Convolution, eidos_core::FourCc::R16);
    let bayer = FilterFormatPolicy::for_method(FilterMethod::Pyramid, eidos_core::FourCc::RGGB);
    let compressed =
        FilterFormatPolicy::for_method(FilterMethod::Adjustment, eidos_core::FourCc::MJPG);

    assert_eq!(native.support, FilterFormatSupport::NativeLuma8);
    assert!(native.is_supported());
    assert_eq!(packed.support, FilterFormatSupport::DerivedLuma8);
    assert!(packed.is_supported());
    assert_eq!(high.support, FilterFormatSupport::UnsupportedHighBitDepth);
    assert_eq!(bayer.support, FilterFormatSupport::UnsupportedBayer);
    assert_eq!(
        compressed.support,
        FilterFormatSupport::UnsupportedCompressed
    );
}

#[test]
fn image_pyramid_builds_owned_luma_levels() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .build()
    .expect("src");
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..4 {
                row.data()[x] = (x as u8).saturating_add((y as u8) * 10);
            }
        });
    let output = ImagePyramid::new(ImagePyramidConfig {
        levels: 3,
        border: BorderMode::Clamp,
    })
    .apply(FrameToOwnedPyramidArgs { src: &src })
    .expect("pyramid");

    assert_eq!(output.levels.len(), 3);
    assert_eq!(output.levels[0].as_frame().descriptor().width, 4);
    assert_eq!(output.levels[1].as_frame().descriptor().width, 2);
    assert_eq!(output.levels[2].as_frame().descriptor().width, 1);
    assert_eq!(
        output.levels[1]
            .as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[6, 8]
    );
    assert_eq!(
        output.levels[2]
            .as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[17]
    );
}

#[test]
fn detector_agnostic_luma_2x_downsample_primitives_match_oracles() {
    let src = luma_src(
        4,
        4,
        2,
        &[
            0, 10, 20, 30, //
            40, 50, 60, 70, //
            80, 90, 100, 110, //
            120, 130, 140, 150,
        ],
    );
    let mut nearest = luma_dst(2, 2, 3);
    let mut area = luma_dst(2, 2, 3);

    downsample_luma_2x_nearest(&src, &mut nearest).expect("nearest");
    downsample_luma_2x_area(&src, &mut area).expect("area");

    assert_eq!(
        visible_luma_bytes(nearest.as_frame(), 2, 2),
        vec![0, 20, 80, 100]
    );
    assert_eq!(
        visible_luma_bytes(area.as_frame(), 2, 2),
        vec![25, 45, 105, 125]
    );
    assert_luma_padding(nearest.as_frame(), 2, 2, 0xA5);
    assert_luma_padding(area.as_frame(), 2, 2, 0xA5);
}

#[test]
fn detector_agnostic_luma_2x_downsample_rejects_wrong_destination_size() {
    let src = luma_src(4, 4, 0, &[0; 16]);
    let mut dst = luma_dst(3, 2, 0);

    let err = downsample_luma_2x_area(&src, &mut dst).expect_err("wrong destination size");
    assert!(matches!(err, EidosError::IncompatibleFrames { .. }));
}

#[test]
fn image_pyramid_can_reuse_owned_levels_between_frames() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .build()
    .expect("src");
    src.meta_mut().timestamp = 17;
    src.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..4 {
                row.data()[x] = (x as u8).saturating_add((y as u8) * 10);
            }
        });
    let mut pyramid = ImagePyramid::new(ImagePyramidConfig {
        levels: 3,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Summary);
    let mut output = ImagePyramidOutput::default();

    pyramid
        .apply_into(FrameToOwnedPyramidArgs { src: &src }, &mut output)
        .expect("first pyramid");
    let level_ptrs: Vec<*const u8> = output
        .levels
        .iter()
        .map(|level| level.as_frame().planes().pop().unwrap().data().as_ptr())
        .collect();

    src.meta_mut().timestamp = 44;
    pyramid
        .apply_into(FrameToOwnedPyramidArgs { src: &src }, &mut output)
        .expect("second pyramid");

    assert_eq!(output.levels.len(), 3);
    assert_eq!(output.retained_capacity_bytes(), 21);
    assert_eq!(output.levels[0].as_frame().descriptor().timestamp, 44);
    assert_eq!(
        pyramid.metrics().counters.retained_buffer_high_water_bytes,
        21
    );
    assert_eq!(pyramid.metrics().counters.output_items, 3);
    assert_eq!(pyramid.metrics().counters.output_pixels_written, 21);
    assert_eq!(pyramid.metrics().counters.input_pixels_read, 36);
    assert_eq!(
        output
            .levels
            .iter()
            .map(|level| level.as_frame().planes().pop().unwrap().data().as_ptr())
            .collect::<Vec<_>>(),
        level_ptrs
    );
}
