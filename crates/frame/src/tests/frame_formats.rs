use super::*;

#[test]
fn classifies_high_bit_depth_formats_by_readable_shape() {
    assert_eq!(
        FrameFormatClass::from_fourcc(FourCc::R16),
        FrameFormatClass::HighBitDepth(HighBitDepthKind::Luma16)
    );
    assert_eq!(
        FrameFormatClass::from_fourcc(FourCc::D32F),
        FrameFormatClass::HighBitDepth(HighBitDepthKind::DepthF32)
    );
    assert_eq!(
        FrameFormatClass::from_fourcc(FourCc::RG48),
        FrameFormatClass::HighBitDepth(HighBitDepthKind::Rgb16)
    );
    assert_eq!(
        FrameFormatClass::from_fourcc(FourCc::BG48),
        FrameFormatClass::HighBitDepth(HighBitDepthKind::Bgr16)
    );
}

#[test]
fn computes_high_bit_depth_visible_row_bytes() {
    assert_eq!(
        visible_row_bytes(3, FrameFormatClass::HighBitDepth(HighBitDepthKind::Luma16)),
        Some(6)
    );
    assert_eq!(
        visible_row_bytes(
            3,
            FrameFormatClass::HighBitDepth(HighBitDepthKind::DepthF32)
        ),
        Some(12)
    );
    assert_eq!(
        visible_row_bytes(3, FrameFormatClass::HighBitDepth(HighBitDepthKind::Rgb16)),
        Some(18)
    );
}

#[test]
fn high_bit_depth_is_not_a_first_cut_operation_format() {
    let frame = frame(FourCc::R16, 4, 2, 8);
    assert!(matches!(
        validate_readable(&frame),
        Err(EidosError::UnsupportedFormat {
            fourcc: FourCc::R16
        })
    ));
}

#[test]
fn frame_format_failures_can_include_operation_context_labels() {
    let frame = frame(FourCc::R16, 4, 2, 8);
    let context = frame_operation_context("luma_access").with_stage("prepare");

    let err = match validate_readable_with_context(&frame, &context) {
        Ok(_) => panic!("unsupported format should carry context"),
        Err(err) => err,
    };

    let EidosError::OperationFailed { context, reason } = err else {
        panic!("expected operation failure");
    };
    assert_eq!(context, "eidos-frame::luma_access::prepare");
    assert!(reason.starts_with("unsupported frame format: R16"));
}

#[test]
fn raster_role_failures_can_include_operation_context_labels() {
    let mask = MaskFrame::from_frame_unchecked(frame(FourCc::BGR3, 2, 1, 6));
    let context = frame_operation_context("mask_dst");

    let err = validate_mask_dst_with_context(&mask, &context)
        .expect_err("wrong role should carry context");

    assert!(matches!(
        err,
        EidosError::OperationFailed {
            ref context,
            ref reason,
        } if context == "eidos-frame::mask_dst"
            && reason == "invalid raster role Mask for format BGR3"
    ));
}

#[test]
fn exposes_bayer_mosaic_metadata_and_raw_rows_without_demosaic() {
    let mut frame = frame(FourCc::GRBG, 4, 2, 4);
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y == 0 {
                row.data().copy_from_slice(&[10, 20, 30, 40]);
            } else {
                row.data().copy_from_slice(&[50, 60, 70, 80]);
            }
        });

    let source = bayer_source(&frame).expect("bayer source");
    assert_eq!(
        source.info(),
        BayerInfo {
            pattern: BayerPattern::Grbg,
            bytes_per_sample: 1,
        }
    );

    let rows = source.rows().expect("bayer rows");
    let row0 = rows.row(0).expect("row 0");
    let row1 = rows.row(1).expect("row 1");

    assert_eq!(row0.value(2).expect("sample"), 30);
    assert_eq!(
        row0.sample_color(0).expect("sample color"),
        BayerSampleColor::Green
    );
    assert_eq!(
        row0.sample_color(1).expect("sample color"),
        BayerSampleColor::Red
    );
    assert_eq!(
        row1.sample_color(0).expect("sample color"),
        BayerSampleColor::Blue
    );
}

#[test]
fn bayer_source_rejects_non_bayer_and_gpu_only_frames() {
    let luma = frame(FourCc::R8, 2, 1, 2);
    assert!(matches!(
        bayer_source(&luma),
        Err(EidosError::UnsupportedFormat { fourcc: FourCc::R8 })
    ));

    let format = MediaFormat::new(
        FourCc::RGGB,
        Resolution::new(2, 2).expect("resolution"),
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    let gpu_only = FrameLease::from_external(
        FrameMeta::new(format, 0),
        smallvec![PlaneLayout {
            offset: 0,
            len: 4,
            stride: 2,
        }],
        Arc::new(GpuOnlyBacking),
    );
    assert!(matches!(
        bayer_source(&gpu_only),
        Err(EidosError::FrameNotReadable {
            residency: FrameResidency::GpuTexture
        })
    ));
}

#[test]
fn validates_host_owned_readable_frame() {
    let frame = frame(FourCc::R8, 4, 2, 4);
    let readable = validate_readable(&frame).expect("readable");
    assert_eq!(readable.format_class(), FrameFormatClass::Luma8);
}

#[test]
fn bandwidth_estimates_visible_bytes_by_format_class() {
    assert_eq!(visible_frame_bytes(4, 2, FrameFormatClass::Luma8), Some(8));
    assert_eq!(
        visible_frame_bytes(4, 2, FrameFormatClass::PackedColor(PackedChannels::Rgba)),
        Some(32)
    );
    assert_eq!(visible_frame_bytes(4, 2, FrameFormatClass::Yuyv), Some(16));
    assert_eq!(
        visible_frame_bytes(5, 3, FrameFormatClass::Nv12),
        Some(15 + 12)
    );
    assert_eq!(
        visible_frame_bytes(
            4,
            2,
            FrameFormatClass::HighBitDepth(HighBitDepthKind::Rgb16)
        ),
        Some(48)
    );
    assert_eq!(
        visible_frame_bytes(4, 2, FrameFormatClass::Compressed),
        None
    );

    let estimate = estimate_row_stream_bandwidth(
        4,
        2,
        &[
            FrameFormatClass::Luma8,
            FrameFormatClass::PackedColor(PackedChannels::Rgb),
        ],
        &[FrameFormatClass::Luma8],
    )
    .expect("bandwidth");
    assert_eq!(estimate.read_bytes, 8 + 24);
    assert_eq!(estimate.written_bytes, 8);
    assert_eq!(estimate.total_bytes(), 40);
}

#[test]
fn output_alias_helpers_report_and_enforce_policy() {
    let src = frame(FourCc::R8, 4, 2, 4);
    let dst = frame(FourCc::R8, 4, 2, 4);
    assert_eq!(
        output_alias_state(&src, &dst).expect("alias state"),
        FrameOutputAliasState::Separate
    );
    assert_eq!(
        validate_output_alias(&src, &dst, FrameOutputAliasPolicy::Disallow).expect("alias policy"),
        FrameOutputAliasState::Separate
    );

    let format = MediaFormat::new(
        FourCc::R8,
        Resolution::new(4, 2).expect("resolution"),
        ColorSpace::Unknown,
    );
    let layouts = smallvec![PlaneLayout {
        offset: 0,
        len: 8,
        stride: 4,
    }];
    let backing: Arc<dyn ExternalBacking> = Arc::new(GpuOnlyBacking);
    let left =
        FrameLease::from_external(FrameMeta::new(format, 0), layouts.clone(), backing.clone());
    let right = FrameLease::from_external(FrameMeta::new(format, 0), layouts, backing);

    assert_eq!(
        output_alias_state(&left, &right).expect("shared backing aliases"),
        FrameOutputAliasState::Aliased
    );
    assert_eq!(
        validate_output_alias(&left, &right, FrameOutputAliasPolicy::Allow).expect("alias allowed"),
        FrameOutputAliasState::Aliased
    );
    assert!(matches!(
        validate_output_alias(&left, &right, FrameOutputAliasPolicy::Disallow),
        Err(EidosError::IncompatibleFrames { .. })
    ));
}

#[test]
fn stride_padding_visible_rows_exclude_padding_for_single_plane_formats() {
    let cases = [
        (FourCc::R8, FrameFormatClass::Luma8),
        (
            FourCc::RG24,
            FrameFormatClass::PackedColor(PackedChannels::Rgb),
        ),
        (
            FourCc::BGR3,
            FrameFormatClass::PackedColor(PackedChannels::Bgr),
        ),
        (
            FourCc::RGBA,
            FrameFormatClass::PackedColor(PackedChannels::Rgba),
        ),
        (
            FourCc::BGRA,
            FrameFormatClass::PackedColor(PackedChannels::Bgra),
        ),
        (FourCc::YUYV, FrameFormatClass::Yuyv),
        (FourCc::RGGB, FrameFormatClass::Bayer(BayerPattern::Rggb)),
    ];

    for (fourcc, format_class) in cases {
        for width in 1..=8 {
            for height in 1..=4 {
                let row_bytes = visible_row_bytes(width, format_class).expect("row bytes");
                for padding in [0usize, 1, 3, 8] {
                    let stride = row_bytes + padding;
                    let mut frame = frame(fourcc, width, height, stride);
                    frame.planes_mut().pop().expect("plane").data().fill(0xA5);

                    let mut rows = frame.visible_rows_mut(0).expect("visible rows");
                    assert_eq!(rows.row_bytes(), row_bytes);
                    assert_eq!(rows.stride(), stride);
                    rows.for_each_row_mut(|y, mut row| {
                        assert_eq!(row.data().len(), row_bytes);
                        for (x, value) in row.data().iter_mut().enumerate() {
                            *value = (x as u8).wrapping_add((y as u8).wrapping_mul(17));
                        }
                    });
                    let plane = frame.planes().pop().expect("plane");
                    for y in 0..height as usize {
                        let row_start = y * stride;
                        let padding_start = row_start + row_bytes;
                        let padding_end = row_start + stride;
                        assert!(
                            plane.data()[padding_start..padding_end]
                                .iter()
                                .all(|value| *value == 0xA5),
                            "padding changed for {fourcc} width {width} height {height} padding {padding}"
                        );
                    }
                    validate_frame_layout(&frame).expect("strided frame layout remains valid");
                }
            }
        }
    }
}
