use super::*;
use eidos_core::{BufferPool, FrameMeta, MediaFormat, Resolution, Rgb8, plane_layout_with_stride};
use smallvec::smallvec;
use std::sync::Arc;
use styx::core::buffer::ExternalBacking;

struct GpuOnlyBacking;

impl ExternalBacking for GpuOnlyBacking {
    fn plane_data(&self, _index: usize) -> Option<&[u8]> {
        None
    }

    fn residency(&self) -> FrameResidency {
        FrameResidency::GpuTexture
    }
}

fn frame(fourcc: FourCc, width: u32, height: u32, stride: usize) -> FrameLease {
    frame_with_mutability(fourcc, width, height, stride, FrameMutability::Mutable)
}

fn frame_with_mutability(
    fourcc: FourCc,
    width: u32,
    height: u32,
    stride: usize,
    mutability: FrameMutability,
) -> FrameLease {
    let resolution = Resolution::new(width, height).expect("resolution");
    let format = MediaFormat::new(fourcc, resolution, ColorSpace::Srgb);
    let layout = plane_layout_with_stride(resolution.width, resolution.height, stride);
    let pool = BufferPool::with_limits(1, layout.len, 1);
    FrameLease::single_plane(
        FrameMeta::new(format, 0).with_mutability(mutability),
        pool.lease(),
        layout.len,
        stride,
    )
}

#[test]
fn classifies_first_cut_formats() {
    assert_eq!(
        FrameFormatClass::from_fourcc(FourCc::R8),
        FrameFormatClass::Luma8
    );
    assert_eq!(
        FrameFormatClass::from_fourcc(FourCc::BGR3),
        FrameFormatClass::PackedColor(PackedChannels::Bgr)
    );
    assert_eq!(
        FrameFormatClass::from_fourcc(FourCc::NV12),
        FrameFormatClass::Nv12
    );
    assert_eq!(
        FrameFormatClass::from_fourcc(FourCc::MJPG),
        FrameFormatClass::Compressed
    );
    assert_eq!(
        FrameFormatClass::from_fourcc(FourCc::RGGB),
        FrameFormatClass::Bayer(BayerPattern::Rggb)
    );
}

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
fn creates_luma_source_for_packed_color_without_copy() {
    let frame = frame(FourCc::BGR3, 4, 2, 12);
    let source = luma_source(&frame, LumaPolicy::PreferNative).expect("luma source");
    assert_eq!(
        source.kind(),
        LumaSourceKind::PackedColor(PackedChannels::Bgr)
    );
    assert_eq!(source.first_plane().expect("plane").stride(), 12);
}

#[test]
fn creates_luma_sources_for_every_first_class_format() {
    let nv12 = FrameLease::allocate_host_owned(
        MediaFormat::new(
            FourCc::NV12,
            Resolution::new(4, 2).expect("resolution"),
            ColorSpace::Unknown,
        ),
        0,
    )
    .expect("nv12");
    nv12.validate_plane_layouts().expect("nv12 layout");

    let cases = [
        (frame(FourCc::R8, 2, 1, 2), LumaSourceKind::Native),
        (frame(FourCc::GREY, 2, 1, 2), LumaSourceKind::Native),
        (
            frame(FourCc::RG24, 2, 1, 6),
            LumaSourceKind::PackedColor(PackedChannels::Rgb),
        ),
        (
            frame(FourCc::BGR3, 2, 1, 6),
            LumaSourceKind::PackedColor(PackedChannels::Bgr),
        ),
        (
            frame(FourCc::RGBA, 2, 1, 8),
            LumaSourceKind::PackedColor(PackedChannels::Rgba),
        ),
        (
            frame(FourCc::BGRA, 2, 1, 8),
            LumaSourceKind::PackedColor(PackedChannels::Bgra),
        ),
        (frame(FourCc::YUYV, 2, 1, 4), LumaSourceKind::Yuyv),
        (nv12, LumaSourceKind::Nv12),
    ];

    for (frame, expected) in cases {
        let source = luma_source(&frame, LumaPolicy::PreferNative).expect("luma source");
        assert_eq!(source.kind(), expected);
    }
}

#[test]
fn exposes_format_policy_for_chroma_and_alpha() {
    let rgba = frame(FourCc::RGBA, 2, 1, 8);
    let policy = format_policy(&rgba);
    assert_eq!(
        policy.format_class,
        FrameFormatClass::PackedColor(PackedChannels::Rgba)
    );
    assert_eq!(policy.alpha.policy, AlphaPolicy::Straight);
    assert!(policy.alpha.has_alpha);
    assert_eq!(policy.chroma, ChromaPolicy::NONE);

    let nv12 = FrameLease::allocate_host_owned(
        MediaFormat::new(
            FourCc::NV12,
            Resolution::new(4, 4).expect("resolution"),
            ColorSpace::Unknown,
        ),
        0,
    )
    .expect("nv12");
    let policy = format_policy(&nv12);
    assert_eq!(policy.chroma, ChromaPolicy::NV12_420);
    assert_eq!(policy.alpha.policy, AlphaPolicy::None);
}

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
    let frame = FrameLease::allocate_host_owned(
        MediaFormat::new(
            FourCc::NV12,
            Resolution::new(4, 4).expect("resolution"),
            ColorSpace::Unknown,
        ),
        0,
    )
    .expect("nv12");

    let err = match aligned_roi_view(
        &frame,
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

#[test]
fn output_helper_tracks_borrowed_and_allocated_destinations() {
    let mut borrowed = 3u32;
    let mut borrowed_output = Output::Borrowed(&mut borrowed);
    *borrowed_output.as_mut() = 4;
    assert!(borrowed_output.into_allocated().is_none());
    assert_eq!(borrowed, 4);

    let mut allocated_output = Output::Allocated(7u32);
    *allocated_output.as_mut() = 8;
    assert_eq!(allocated_output.into_allocated(), Some(8));
}

#[test]
fn allocate_frame_like_reuses_resolution_and_allocation_policy() {
    let src = frame(FourCc::R8, 5, 3, 5);
    let dst = allocate_frame_like(AllocateFrameLike {
        src: &src,
        fourcc: FourCc::RGBA,
        color_space: Some(ColorSpace::Srgb),
        timestamp: 42,
        stride_alignment: Some(8),
        plane_alignment: None,
    })
    .expect("allocated frame");

    let descriptor = dst.descriptor();
    assert_eq!(descriptor.width, 5);
    assert_eq!(descriptor.height, 3);
    assert_eq!(descriptor.fourcc, FourCc::RGBA);
    assert!(descriptor.planes[0].stride.is_multiple_of(8));
}

#[test]
fn rejects_read_only_frame_as_writable_destination() {
    let mut frame = frame_with_mutability(FourCc::R8, 2, 1, 2, FrameMutability::ReadOnly);

    let err = match validate_writable(&mut frame) {
        Ok(_) => panic!("read-only frame should fail"),
        Err(err) => err,
    };

    assert!(matches!(err, EidosError::FrameNotWritable { .. }));
}

#[test]
fn rejects_zero_dimensions_before_descriptor_creation() {
    let err = validate_nonzero_dimensions(0, 2).expect_err("zero width should fail");
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));

    let err = validate_nonzero_dimensions(2, 0).expect_err("zero height should fail");
    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
}

#[test]
fn rejects_plane_count_mismatch_for_claimed_nv12() {
    let resolution = Resolution::new(4, 4).expect("resolution");
    let format = MediaFormat::new(FourCc::NV12, resolution, ColorSpace::Unknown);
    let frame = FrameLease::from_external(
        FrameMeta::new(format, 0),
        smallvec![PlaneLayout {
            offset: 0,
            len: 16,
            stride: 4,
        }],
        Arc::new(GpuOnlyBacking),
    );

    let err = match validate_frame_layout(&frame) {
        Ok(_) => panic!("NV12 with one plane should fail"),
        Err(err) => err,
    };

    assert!(matches!(err, EidosError::InvalidFrameLayout { .. }));
}

#[test]
fn rejects_malformed_nv12_odd_dimensions_or_uv_stride() {
    let resolution = Resolution::new(3, 3).expect("resolution");
    let format = MediaFormat::new(FourCc::NV12, resolution, ColorSpace::Unknown);
    let odd = FrameLease::from_external(
        FrameMeta::new(format, 0),
        smallvec![
            PlaneLayout {
                offset: 0,
                len: 9,
                stride: 3,
            },
            PlaneLayout {
                offset: 9,
                len: 6,
                stride: 3,
            },
        ],
        Arc::new(GpuOnlyBacking),
    );

    let err = match validate_frame_layout(&odd) {
        Ok(_) => panic!("odd NV12 dimensions should fail"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::InvalidFrameLayout { .. }));

    let resolution = Resolution::new(4, 4).expect("resolution");
    let format = MediaFormat::new(FourCc::NV12, resolution, ColorSpace::Unknown);
    let bad_uv_stride = FrameLease::from_external(
        FrameMeta::new(format, 0),
        smallvec![
            PlaneLayout {
                offset: 0,
                len: 16,
                stride: 4,
            },
            PlaneLayout {
                offset: 16,
                len: 4,
                stride: 2,
            },
        ],
        Arc::new(GpuOnlyBacking),
    );

    let err = match validate_frame_layout(&bad_uv_stride) {
        Ok(_) => panic!("NV12 UV stride mismatch should fail"),
        Err(err) => err,
    };
    assert!(matches!(err, EidosError::InvalidFrameLayout { .. }));
}

#[test]
fn rejects_gpu_only_frames_as_not_host_readable() {
    let resolution = Resolution::new(2, 2).expect("resolution");
    let format = MediaFormat::new(FourCc::BGR3, resolution, ColorSpace::Srgb);
    let frame = FrameLease::from_external(
        FrameMeta::new(format, 0),
        smallvec![PlaneLayout {
            offset: 0,
            len: 12,
            stride: 6,
        }],
        Arc::new(GpuOnlyBacking),
    );

    let err = match validate_readable(&frame) {
        Ok(_) => panic!("GPU-only frame should fail"),
        Err(err) => err,
    };

    assert!(matches!(
        err,
        EidosError::FrameNotReadable {
            residency: FrameResidency::GpuTexture
        }
    ));
}

#[test]
fn rejects_compressed_frames_as_not_host_readable() {
    let frame = frame(FourCc::MJPG, 2, 2, 0);

    let err = match validate_readable(&frame) {
        Ok(_) => panic!("compressed frame should fail"),
        Err(err) => err,
    };

    assert!(matches!(
        err,
        EidosError::FrameNotReadable {
            residency: FrameResidency::CompressedPacket
        }
    ));
}
