use super::*;

#[test]
fn creates_packed_color_source_for_first_cut_formats() {
    for (fourcc, channels, bpp) in [
        (FourCc::RG24, PackedChannels::Rgb, 3),
        (FourCc::BGR3, PackedChannels::Bgr, 3),
        (FourCc::RGBA, PackedChannels::Rgba, 4),
        (FourCc::BGRA, PackedChannels::Bgra, 4),
    ] {
        let frame = frame(fourcc, 2, 1, 2 * bpp);
        let source = packed_color_source(&frame).expect("packed source");
        assert_eq!(source.channels(), channels);
        let rows = source.rows().expect("rows");
        assert_eq!(rows.width(), 2);
        assert_eq!(
            rows.row(0).expect("row").pixel(1).expect("pixel").len(),
            bpp
        );
    }
}

#[test]
fn creates_packed_color_sink_and_mutates_pixels_without_touching_padding() {
    let mut frame = frame(FourCc::BGR3, 2, 2, 8);
    {
        let mut rows = packed_color_sink(&mut frame)
            .expect("packed sink")
            .rows_mut()
            .expect("rows");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows.width(), 2);
        assert_eq!(rows.channels(), PackedChannels::Bgr);
        rows.for_each_row_mut(|y, mut row| {
            assert_eq!(row.width(), 2);
            assert_eq!(row.channels(), PackedChannels::Bgr);
            let channels = row.channels();
            for x in 0..row.width() {
                write_rgb8(
                    row.pixel_mut(x).expect("pixel"),
                    channels,
                    Rgb8 {
                        r: x as u8,
                        g: y as u8,
                        b: 9,
                    },
                );
            }
        });
    }

    let rows = frame.visible_rows(0).expect("rows");
    assert_eq!(rows.row(0).expect("row").data(), &[9, 0, 0, 9, 0, 1]);
    assert_eq!(frame.planes().pop().expect("plane").data()[6], 0);
}

#[test]
fn packed_color_sink_rejects_non_packed_and_read_only_frames() {
    let mut luma = frame(FourCc::R8, 2, 1, 2);
    let err = match packed_color_sink(&mut luma) {
        Ok(_) => panic!("luma is not packed color"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::UnsupportedFormat { .. }));

    let mut read_only = frame_with_mutability(FourCc::RG24, 2, 1, 6, FrameMutability::ReadOnly);
    let err = match packed_color_sink(&mut read_only) {
        Ok(_) => panic!("read-only should fail"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::FrameNotWritable { .. }));
}

#[test]
fn roi_luma_view_preserves_bounds_stride_and_storage() {
    let mut frame = frame(FourCc::R8, 4, 3, 6);
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..4 {
                row.data()[x] = (y as u8 * 10) + x as u8;
            }
        });
    let plane_ptr = frame.planes().pop().expect("plane").data().as_ptr();

    let roi = roi_view(
        &frame,
        FrameRoi {
            x: 1,
            y: 1,
            width: 2,
            height: 2,
        },
    )
    .expect("roi");
    assert_eq!(
        roi.frame().planes().pop().expect("plane").data().as_ptr(),
        plane_ptr
    );
    assert_eq!(roi.roi().width, 2);

    let rows = roi.luma_rows(LumaPolicy::PreferNative).expect("roi rows");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows.width(), 2);
    assert_eq!(rows.row(0).expect("row").value(0).expect("value"), 11);
    assert_eq!(rows.row(1).expect("row").value(1).expect("value"), 22);
    let roi_row = rows.row(0).expect("row").as_luma_row().expect("luma row");
    assert_eq!(roi_row.width(), 2);
    assert_eq!(roi_row.data(), &[11, 12]);

    let err = match roi_view(
        &frame,
        FrameRoi {
            x: 3,
            y: 2,
            width: 2,
            height: 1,
        },
    ) {
        Ok(_) => panic!("out-of-bounds ROI should fail"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::IncompatibleFrames { .. }));
}

#[test]
fn roi_luma_row_view_slices_packed_and_yuyv_storage() {
    let mut yuyv = frame(FourCc::YUYV, 4, 1, 10);
    yuyv.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data()
                .copy_from_slice(&[10, 90, 20, 91, 30, 92, 40, 93]);
        });
    let roi = roi_view(
        &yuyv,
        FrameRoi {
            x: 1,
            y: 0,
            width: 2,
            height: 1,
        },
    )
    .expect("roi");
    let row = roi
        .luma_rows(LumaPolicy::PreferNative)
        .expect("rows")
        .row(0)
        .expect("row")
        .as_luma_row()
        .expect("luma row");
    assert_eq!(row.kind(), LumaSourceKind::Yuyv);
    assert_eq!(row.data(), &[20, 91, 30, 92]);
    let mut yuyv_luma = [0u8; 2];
    row.copy_luma_to(&mut yuyv_luma).expect("copy");
    assert_eq!(yuyv_luma, [20, 30]);

    let mut bgra = frame(FourCc::BGRA, 3, 1, 16);
    bgra.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data()
                .copy_from_slice(&[3, 5, 7, 255, 11, 13, 17, 255, 19, 23, 29, 255]);
        });
    let roi = roi_view(
        &bgra,
        FrameRoi {
            x: 1,
            y: 0,
            width: 2,
            height: 1,
        },
    )
    .expect("roi");
    let row = roi
        .luma_rows(LumaPolicy::PreferNative)
        .expect("rows")
        .row(0)
        .expect("row")
        .as_luma_row()
        .expect("luma row");
    assert_eq!(
        row.kind(),
        LumaSourceKind::PackedColor(PackedChannels::Bgra)
    );
    assert_eq!(row.data(), &[11, 13, 17, 255, 19, 23, 29, 255]);
    let mut packed_luma = [0u8; 2];
    row.copy_luma_to(&mut packed_luma).expect("copy");
    assert_eq!(
        packed_luma,
        [
            rgb8_luma(Rgb8 {
                r: 17,
                g: 13,
                b: 11,
            }),
            rgb8_luma(Rgb8 {
                r: 29,
                g: 23,
                b: 19,
            }),
        ]
    );
}

#[test]
fn roi_luma_view_reads_subsampled_luma_without_touching_chroma() {
    let mut frame = FrameLease::allocate_host_owned(
        MediaFormat::new(
            FourCc::NV12,
            Resolution::new(4, 4).expect("resolution"),
            ColorSpace::Unknown,
        ),
        0,
    )
    .expect("nv12");
    frame
        .visible_rows_mut(0)
        .expect("y rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..4 {
                row.data()[x] = y as u8 * 10 + x as u8;
            }
        });

    let roi = aligned_roi_view(
        &frame,
        FrameRoi {
            x: 2,
            y: 2,
            width: 2,
            height: 2,
        },
    )
    .expect("aligned roi");
    let rows = roi.luma_rows(LumaPolicy::PreferNative).expect("rows");
    assert_eq!(rows.row(0).expect("row").value(0).expect("value"), 22);
    assert_eq!(rows.row(1).expect("row").value(1).expect("value"), 33);
}

#[test]
fn aligned_roi_view_rejects_subsampled_chroma_misalignment() {
    let nv12 = FrameLease::allocate_host_owned(
        MediaFormat::new(
            FourCc::NV12,
            Resolution::new(4, 4).expect("resolution"),
            ColorSpace::Unknown,
        ),
        0,
    )
    .expect("nv12");

    let err = match aligned_roi_view(
        &nv12,
        FrameRoi {
            x: 1,
            y: 0,
            width: 2,
            height: 2,
        },
    ) {
        Ok(_) => panic!("misaligned ROI"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));

    let yuyv = frame(FourCc::YUYV, 4, 2, 8);
    let err = match aligned_roi_view(
        &yuyv,
        FrameRoi {
            x: 0,
            y: 0,
            width: 3,
            height: 2,
        },
    ) {
        Ok(_) => panic!("YUYV ROI width must preserve chroma macropixels"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
}

#[test]
fn multi_plane_roi_maps_nv12_chroma_plane_extents() {
    let frame = FrameLease::allocate_host_owned(
        MediaFormat::new(
            FourCc::NV12,
            Resolution::new(8, 6).expect("resolution"),
            ColorSpace::Unknown,
        ),
        0,
    )
    .expect("nv12");

    let roi = multi_plane_roi(
        &frame,
        FrameRoi {
            x: 2,
            y: 2,
            width: 4,
            height: 2,
        },
    )
    .expect("roi");

    assert_eq!(roi.planes.len(), 2);
    assert_eq!(
        roi.planes[1],
        PlaneRoi {
            plane_index: 1,
            x: 2,
            y: 1,
            width: 4,
            height: 1,
        }
    );
}

#[test]
fn roi_packed_color_view_preserves_bounds_stride_and_channels() {
    let mut frame = frame(FourCc::BGR3, 4, 3, 14);
    {
        let mut rows = packed_color_sink(&mut frame)
            .expect("packed sink")
            .rows_mut()
            .expect("rows");
        rows.for_each_row_mut(|y, mut row| {
            let channels = row.channels();
            for x in 0..row.width() {
                write_rgb8(
                    row.pixel_mut(x).expect("pixel"),
                    channels,
                    Rgb8 {
                        r: x as u8,
                        g: y as u8,
                        b: 20,
                    },
                );
            }
        });
    }

    let roi = roi_view(
        &frame,
        FrameRoi {
            x: 1,
            y: 1,
            width: 2,
            height: 2,
        },
    )
    .expect("roi");
    let rows = roi.packed_color_rows().expect("packed roi rows");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows.width(), 2);
    assert_eq!(rows.channels(), PackedChannels::Bgr);

    let row = rows.row(0).expect("row");
    assert_eq!(row.width(), 2);
    assert_eq!(row.channels(), PackedChannels::Bgr);
    assert_eq!(read_rgb8(row.pixel(0).expect("pixel"), row.channels()).r, 1);
    assert_eq!(read_rgb8(row.pixel(1).expect("pixel"), row.channels()).r, 2);
    assert_eq!(read_rgb8(row.pixel(0).expect("pixel"), row.channels()).g, 1);
    assert_eq!(
        read_rgb8(
            rows.row(1).expect("row").pixel(1).expect("pixel"),
            row.channels()
        )
        .g,
        2
    );

    let err = match rows.row(2) {
        Ok(_) => panic!("out-of-bounds ROI row should fail"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
}

#[test]
fn roi_packed_color_view_rejects_non_packed_frame() {
    let frame = frame(FourCc::R8, 4, 3, 4);
    let roi = roi_view(
        &frame,
        FrameRoi {
            x: 0,
            y: 0,
            width: 2,
            height: 2,
        },
    )
    .expect("roi");

    let err = match roi.packed_color_rows() {
        Ok(_) => panic!("luma ROI is not packed color"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::UnsupportedFormat { .. }));
}

#[test]
fn samples_yuyv_chroma_from_shared_macropixels() {
    let mut frame = frame(FourCc::YUYV, 4, 1, 8);
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data()
                .copy_from_slice(&[10, 20, 11, 30, 12, 40, 13, 50]);
        });

    assert_eq!(
        sample_yuyv_chroma(&frame, 0, 0).expect("chroma"),
        YuvChroma { u: 20, v: 30 }
    );
    assert_eq!(
        sample_yuyv_chroma(&frame, 1, 0).expect("chroma"),
        YuvChroma { u: 20, v: 30 }
    );
    assert_eq!(
        sample_yuv_chroma(&frame, 3, 0).expect("chroma"),
        YuvChroma { u: 40, v: 50 }
    );
}

#[test]
fn samples_nv12_chroma_from_subsampled_uv_plane() {
    let mut frame = FrameLease::allocate_host_owned(
        MediaFormat::new(
            FourCc::NV12,
            Resolution::new(4, 4).expect("resolution"),
            ColorSpace::Unknown,
        ),
        0,
    )
    .expect("nv12");
    frame
        .visible_rows_mut(1)
        .expect("uv rows")
        .for_each_row_mut(|y, mut row| {
            if y == 0 {
                row.data().copy_from_slice(&[10, 20, 30, 40]);
            } else {
                row.data().copy_from_slice(&[50, 60, 70, 80]);
            }
        });

    assert_eq!(
        sample_nv12_chroma(&frame, 0, 0).expect("chroma"),
        YuvChroma { u: 10, v: 20 }
    );
    assert_eq!(
        sample_nv12_chroma(&frame, 1, 1).expect("chroma"),
        YuvChroma { u: 10, v: 20 }
    );
    assert_eq!(
        sample_nv12_chroma(&frame, 2, 0).expect("chroma"),
        YuvChroma { u: 30, v: 40 }
    );
    assert_eq!(
        sample_yuv_chroma(&frame, 3, 3).expect("chroma"),
        YuvChroma { u: 70, v: 80 }
    );
}

#[test]
fn chroma_sampling_rejects_wrong_format_and_bounds() {
    let luma = frame(FourCc::R8, 2, 1, 2);
    let err = sample_yuv_chroma(&luma, 0, 0).expect_err("luma has no chroma");
    assert!(matches!(err, EidosError::UnsupportedFormat { .. }));

    let yuyv = frame(FourCc::YUYV, 2, 1, 4);
    let err = sample_yuyv_chroma(&yuyv, 2, 0).expect_err("x outside frame");
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
}
