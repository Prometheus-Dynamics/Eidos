use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{FourCc, FrameMutability, MaskFrame};
use eidos_frame::{
    BayerPattern, BayerSampleColor, FrameFormatClass, FrameRoi, LumaPolicy, bayer_source,
    luma_source, roi_view,
};
use eidos_geometry::{PointF, PointI, Quad, RectI};

#[test]
fn builds_padded_r8_frame() {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .stride_padding(3)
    .pattern(FixturePattern::Solid(9))
    .build()
    .expect("fixture");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(plane.stride(), 7);
    assert_eq!(&plane.data()[0..4], &[9, 9, 9, 9]);
    assert_eq!(&plane.data()[4..7], &[0xA5, 0xA5, 0xA5]);
}

#[test]
fn builds_packed_color_frame_for_luma_source() {
    let frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::Bgr3)
    .build()
    .expect("fixture");

    let source = luma_source(&frame, LumaPolicy::PreferNative).expect("luma");
    assert_eq!(source.first_plane().expect("plane").stride(), 6);
}

#[test]
fn builds_named_packed_roi_fixture() {
    let fixture = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .format(FixtureFormat::Bgr3)
    .stride_padding(2)
    .pattern(FixturePattern::HorizontalGradient)
    .build_packed_roi(FrameRoi {
        x: 1,
        y: 1,
        width: 2,
        height: 1,
    })
    .expect("packed ROI fixture");

    let roi = roi_view(&fixture.frame, fixture.roi).expect("roi");
    let rows = roi.packed_color_rows().expect("packed rows");
    assert_eq!(rows.width(), 2);
    assert_eq!(fixture.frame.planes().pop().expect("plane").stride(), 14);
}

#[test]
fn subpixel_gradient_fixture_has_linear_x_and_y_steps() {
    let frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .subpixel_gradient(10, 2, 20)
    .build()
    .expect("gradient");

    let rows = frame.visible_rows(0).expect("rows");
    assert_eq!(rows.row(0).expect("row").data(), &[10, 12, 14]);
    assert_eq!(rows.row(1).expect("row").data(), &[30, 32, 34]);
}

#[test]
fn builds_quad_sampling_fixture_with_frame_and_corners() {
    let quad = FixtureQuad {
        top_left: FixturePointF { x: 1.0, y: 1.0 },
        top_right: FixturePointF { x: 4.0, y: 1.0 },
        bottom_right: FixturePointF { x: 4.0, y: 4.0 },
        bottom_left: FixturePointF { x: 1.0, y: 4.0 },
    };
    let fixture = FrameFixture::new(FixtureSize {
        width: 6,
        height: 6,
    })
    .subpixel_gradient(0, 4, 10)
    .build_quad_fixture(quad)
    .expect("quad fixture");

    assert_eq!(fixture.frame.descriptor().fourcc, FourCc::R8);
    assert_eq!(fixture.quad, quad);
}

#[test]
fn noisy_and_low_contrast_patterns_are_deterministic() {
    let noise_a = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .deterministic_noise(42, 10, 20)
    .build()
    .expect("noise a");
    let noise_b = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .deterministic_noise(42, 10, 20)
    .build()
    .expect("noise b");
    assert_eq!(
        noise_a.planes().pop().expect("plane").data(),
        noise_b.planes().pop().expect("plane").data()
    );

    let low_contrast = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .low_contrast_checkerboard(1, 100, 3)
    .build()
    .expect("low contrast");
    assert_eq!(
        low_contrast.planes().pop().expect("plane").data(),
        &[97, 103, 97, 103]
    );
}

#[test]
fn builds_nv12_frame_for_luma_source() {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .format(FixtureFormat::Nv12)
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("fixture");

    assert_eq!(frame.descriptor().fourcc, FourCc::NV12);
    assert_eq!(frame.planes().len(), 2);
    let y = frame.visible_rows(0).expect("y rows");
    assert_eq!(y.row(0).expect("row").data(), &[0, 1, 2, 3]);
    let uv = frame.visible_rows(1).expect("uv rows");
    assert_eq!(uv.row(0).expect("row").data(), &[128, 128, 128, 128]);
}

#[test]
fn builds_high_bit_depth_and_bayer_format_fixtures() {
    let r16 = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::R16)
    .pattern(FixturePattern::Solid(128))
    .build()
    .expect("r16");
    assert_eq!(r16.descriptor().fourcc, FourCc::R16);
    assert_eq!(
        r16.planes().pop().expect("plane").data(),
        &(u16::from(128u8) * 257).to_le_bytes().repeat(2)
    );

    let depth = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .format(FixtureFormat::DepthF32)
    .pattern(FixturePattern::Solid(255))
    .build()
    .expect("depth");
    assert_eq!(depth.descriptor().fourcc, FourCc::D32F);
    assert_eq!(
        f32::from_le_bytes(
            depth.planes().pop().expect("plane").data()[0..4]
                .try_into()
                .expect("f32")
        ),
        1.0
    );

    let bayer = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::BayerGrbg)
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("bayer");
    assert_eq!(bayer.descriptor().fourcc, FourCc::GRBG);
}

#[test]
fn high_bit_depth_fixtures_cover_luma_depth_and_48bit_color() {
    let r16 = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::R16)
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("r16");
    assert_eq!(r16.planes().pop().expect("plane").data(), &[0, 0, 1, 1]);

    let depth = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .format(FixtureFormat::DepthF32)
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("depth");
    let depth_plane = depth.planes().pop().expect("plane");
    assert_eq!(
        f32::from_le_bytes(depth_plane.data()[0..4].try_into().expect("first f32")),
        0.0
    );
    assert_eq!(
        f32::from_le_bytes(depth_plane.data()[4..8].try_into().expect("second f32")),
        1.0 / 255.0
    );

    for format in [FixtureFormat::Rgb48, FixtureFormat::Bgr48] {
        let frame = FrameFixture::new(FixtureSize {
            width: 2,
            height: 1,
        })
        .format(format)
        .pattern(FixturePattern::HorizontalGradient)
        .build()
        .expect("48-bit color");
        assert_eq!(
            frame.planes().pop().expect("plane").data(),
            &[0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1],
            "format {format:?}"
        );
    }
}

#[test]
fn bayer_fixtures_cover_all_mosaic_patterns() {
    let cases = [
        (
            FixtureFormat::BayerRggb,
            FourCc::RGGB,
            BayerPattern::Rggb,
            [BayerSampleColor::Red, BayerSampleColor::Green],
        ),
        (
            FixtureFormat::BayerBggr,
            FourCc::BGGR,
            BayerPattern::Bggr,
            [BayerSampleColor::Blue, BayerSampleColor::Green],
        ),
        (
            FixtureFormat::BayerGbrg,
            FourCc::GBRG,
            BayerPattern::Gbrg,
            [BayerSampleColor::Green, BayerSampleColor::Blue],
        ),
        (
            FixtureFormat::BayerGrbg,
            FourCc::GRBG,
            BayerPattern::Grbg,
            [BayerSampleColor::Green, BayerSampleColor::Red],
        ),
    ];

    for (format, fourcc, pattern, first_row_colors) in cases {
        let frame = FrameFixture::new(FixtureSize {
            width: 4,
            height: 2,
        })
        .format(format)
        .stride_padding(2)
        .pattern(FixturePattern::HorizontalGradient)
        .build()
        .expect("bayer");

        assert_eq!(frame.descriptor().fourcc, fourcc);
        let source = bayer_source(&frame).expect("bayer source");
        let rows = source.rows().expect("bayer rows");
        assert_eq!(rows.info().pattern, pattern);
        assert_eq!(rows.info().bytes_per_sample, 1);
        let row0 = rows.row(0).expect("row 0");
        assert_eq!(row0.value(0).expect("x0"), 0);
        assert_eq!(row0.value(3).expect("x3"), 3);
        assert_eq!(row0.sample_color(0).expect("color 0"), first_row_colors[0]);
        assert_eq!(row0.sample_color(1).expect("color 1"), first_row_colors[1]);
        let plane = frame.planes().pop().expect("plane");
        assert_eq!(&plane.data()[4..6], &[0xA5, 0xA5], "format {format:?}");
    }
}

#[test]
fn per_format_smoke_helpers_cover_supported_luma_matrix() {
    assert_eq!(
        smoke_readable_format(FixtureFormat::R8),
        FrameFormatClass::Luma8
    );
    assert_eq!(
        smoke_readable_format(FixtureFormat::Bgr3),
        FrameFormatClass::PackedColor(eidos_frame::PackedChannels::Bgr)
    );
    assert_eq!(smoke_luma_source(FixtureFormat::Nv12), 4);
}

#[test]
fn shape_patterns_cover_lines_circles_polygons_blur_and_hough_inputs() {
    static TRIANGLE: &[PointI] = &[
        PointI { x: 1, y: 1 },
        PointI { x: 6, y: 1 },
        PointI { x: 3, y: 6 },
    ];

    let line = FrameFixture::new(FixtureSize {
        width: 8,
        height: 8,
    })
    .line(PointI { x: 0, y: 0 }, PointI { x: 7, y: 7 }, 1, 200)
    .build()
    .expect("line");
    assert_mask_pixel(&line, 3, 3, 200);

    let circle = FrameFixture::new(FixtureSize {
        width: 9,
        height: 9,
    })
    .circle(PointI { x: 4, y: 4 }, 2, 180)
    .build()
    .expect("circle");
    assert_mask_pixel(&circle, 4, 4, 180);

    let polygon = FrameFixture::new(FixtureSize {
        width: 8,
        height: 8,
    })
    .polygon(TRIANGLE, 170)
    .build()
    .expect("polygon");
    assert_mask_pixel(&polygon, 3, 3, 170);

    let blur = FrameFixture::new(FixtureSize {
        width: 7,
        height: 7,
    })
    .blur_spot(PointF { x: 3.0, y: 3.0 }, 3.0, 255, 10)
    .build()
    .expect("blur");
    assert!(blur.visible_rows(0).unwrap().row(3).unwrap().data()[3] > 200);

    let hough = FrameFixture::new(FixtureSize {
        width: 32,
        height: 16,
    })
    .hough_lines()
    .build()
    .expect("hough");
    assert_mask_pixel(&hough, 8, 8, 255);
    assert_mask_pixel(&hough, 23, 3, 255);

    let calibration = FrameFixture::new(FixtureSize {
        width: 16,
        height: 16,
    })
    .calibration_grid(1, 1, 6, 2)
    .build()
    .expect("calibration grid");
    assert_mask_pixel(&calibration, 6, 6, 255);
    assert_mask_pixel(&calibration, 0, 0, 0);
}

#[test]
fn metadata_fixtures_cover_calibration_motion_flow_keypoints_and_templates() {
    let geometry = geometry_fixture();
    assert_eq!(geometry.lines.len(), 2);
    assert_eq!(geometry.quads.len(), 1);

    let board = calibration_board_fixture(3, 4, 12.0);
    assert_eq!(board.frame_points.len(), 12);
    assert_eq!(board.board_points.len(), 12);

    let motion = FrameFixture::new(FixtureSize {
        width: 8,
        height: 8,
    })
    .build_motion_pair(
        RectI {
            x: 1,
            y: 1,
            width: 2,
            height: 2,
        },
        PointI { x: 2, y: 1 },
    )
    .expect("motion");
    assert_point_i(motion.displacement, PointI { x: 2, y: 1 });
    assert_mask_pixel(&motion.previous, 1, 1, 255);
    assert_mask_pixel(&motion.current, 3, 2, 255);

    let flow = constant_flow_fixture(3, 2, PointF { x: 1.0, y: -1.0 });
    assert_eq!(flow.vectors.len(), 6);
    assert_point_near(flow.vectors[0], PointF { x: 1.0, y: -1.0 }, 0.001);

    let keypoints = keypoint_fixture();
    assert_keypoint_set_contains(&keypoints.points, PointF { x: 12.0, y: 5.0 }, 0.001);

    let template = FrameFixture::new(FixtureSize {
        width: 8,
        height: 8,
    })
    .build_template_fixture(
        RectI {
            x: 2,
            y: 3,
            width: 2,
            height: 2,
        },
        FixtureSize {
            width: 2,
            height: 2,
        },
    )
    .expect("template");
    assert_point_i(template.top_left, PointI { x: 2, y: 3 });
}

#[test]
fn builds_mask_wrapper() {
    let mask = FrameFixture::new(FixtureSize {
        width: 3,
        height: 3,
    })
    .pattern(FixturePattern::Checkerboard {
        tile: 1,
        low: 0,
        high: 255,
    })
    .build_mask()
    .expect("mask");

    assert_eq!(mask.role(), eidos_core::RasterRole::Mask);
}

#[test]
fn single_rect_pattern_fills_only_rect() {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .single_rect(
        RectI {
            x: 1,
            y: 1,
            width: 2,
            height: 1,
        },
        7,
    )
    .build()
    .expect("frame");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(&plane.data()[0..4], &[0, 0, 0, 0]);
    assert_eq!(&plane.data()[4..8], &[0, 7, 7, 0]);
}

#[test]
fn mask_with_hole_pattern_leaves_inner_zero() {
    let mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .mask_with_hole(
        RectI {
            x: 1,
            y: 1,
            width: 3,
            height: 3,
        },
        RectI {
            x: 2,
            y: 2,
            width: 1,
            height: 1,
        },
    )
    .build_mask()
    .expect("mask");

    let rows = mask.as_frame().visible_rows(0).expect("rows");
    assert_eq!(rows.row(1).unwrap().data()[1], 255);
    assert_eq!(rows.row(2).unwrap().data()[2], 0);
    assert_eq!(rows.row(3).unwrap().data()[3], 255);
}

#[test]
fn known_marker_pattern_generates_deterministic_bits() {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .known_marker(KnownMarkerDictionary::Aruco4x4_50, 22, 0)
    .build()
    .expect("marker");

    let plane = frame.planes().pop().expect("plane");
    assert_eq!(
        &plane.data()[0..16],
        &[
            255, 255, 0, 0, 255, 255, 0, 0, 255, 255, 0, 255, 0, 255, 0, 255
        ]
    );
}

#[test]
fn builder_can_make_read_only_frames() {
    let frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .read_only()
    .build()
    .expect("frame");

    assert_eq!(frame.mutability(), FrameMutability::ReadOnly);
}

#[test]
fn builder_can_make_compressed_negative_fixture() {
    let frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::Mjpg)
    .build()
    .expect("compressed frame");

    assert_eq!(frame.descriptor().fourcc, FourCc::MJPG);
    assert!(frame.format().code.is_compressed());
    assert!(!frame.can_read_planes());
    assert_eq!(frame.residency(), eidos_core::FrameResidency::Host);
}

#[test]
fn builder_can_make_gpu_only_negative_fixture() {
    let frame = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .format(FixtureFormat::Rgb3)
    .build_gpu_only()
    .expect("gpu-only frame");

    assert_eq!(frame.residency(), eidos_core::FrameResidency::Gpu);
    assert_eq!(frame.mutability(), FrameMutability::ReadOnly);
    assert!(!frame.can_read_planes());
    assert!(frame.memory().cpu_ptr().is_none());
}

#[test]
fn same_storage_assertion_accepts_wrapper_round_trip() {
    let frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 1,
    })
    .build()
    .expect("frame");
    let mask = MaskFrame::try_from_frame(frame).expect("mask");
    let frame = mask.into_frame();
    let mask = MaskFrame::try_from_frame(frame).expect("mask");

    assert_same_first_plane_storage(mask.as_frame(), mask.as_frame());
}

#[test]
fn approximate_and_geometry_assertions_are_available() {
    let left = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .pattern(FixturePattern::Solid(10))
    .build()
    .expect("left");
    let right = FrameFixture::new(FixtureSize {
        width: 2,
        height: 1,
    })
    .pattern(FixturePattern::Solid(11))
    .build()
    .expect("right");
    assert_frame_approx_eq(&left, &right, 1);
    let quality = frame_quality_metrics(&left, &right);
    assert_eq!(quality.total_pixels, 2);
    assert_eq!(quality.differing_pixels, 2);
    assert_eq!(quality.max_abs_error, 1);
    assert_eq!(quality.mean_abs_error, 1.0);
    let threshold = threshold_decision_metrics(&left, &right, 10);
    assert_eq!(threshold.total_pixels, 2);
    assert_eq!(threshold.disagreements, 2);
    let region_left = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .pattern(FixturePattern::SingleRect {
        rect: RectI {
            x: 0,
            y: 0,
            width: 3,
            height: 2,
        },
        value: 255,
        background: 0,
    })
    .build()
    .expect("region left");
    let region_right = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .pattern(FixturePattern::SingleRect {
        rect: RectI {
            x: 1,
            y: 0,
            width: 3,
            height: 2,
        },
        value: 255,
        background: 0,
    })
    .build()
    .expect("region right");
    let region = binary_region_metrics(&region_left, &region_right, 127);
    assert_eq!(region.total_pixels, 12);
    assert_eq!(region.left_foreground, 6);
    assert_eq!(region.right_foreground, 6);
    assert_eq!(region.intersection, 4);
    assert_eq!(region.union, 8);
    assert_eq!(region.false_positive, 2);
    assert_eq!(region.false_negative, 2);
    assert_eq!(region.iou, 0.5);
    let point_stability = point_candidate_stability_metrics(
        &[
            PointF { x: 1.0, y: 1.0 },
            PointF { x: 5.0, y: 5.0 },
            PointF { x: 9.0, y: 9.0 },
        ],
        &[
            PointF { x: 1.25, y: 1.0 },
            PointF { x: 5.0, y: 5.5 },
            PointF { x: 20.0, y: 20.0 },
        ],
        0.75,
    );
    assert_eq!(point_stability.expected_count, 3);
    assert_eq!(point_stability.actual_count, 3);
    assert_eq!(point_stability.matched, 2);
    assert_eq!(point_stability.missed, 1);
    assert_eq!(point_stability.extra, 1);
    assert_eq!(point_stability.max_match_distance, 0.5);
    assert_eq!(point_stability.mean_match_distance, 0.375);
    let quad_stability = quad_candidate_stability_metrics(
        &[Quad::new([
            PointF { x: 0.0, y: 0.0 },
            PointF { x: 4.0, y: 0.0 },
            PointF { x: 4.0, y: 4.0 },
            PointF { x: 0.0, y: 4.0 },
        ])],
        &[Quad::new([
            PointF { x: 0.25, y: 0.0 },
            PointF { x: 4.25, y: 0.0 },
            PointF { x: 4.25, y: 4.0 },
            PointF { x: 0.25, y: 4.0 },
        ])],
        0.5,
    );
    assert_eq!(quad_stability.matched, 1);
    assert_eq!(quad_stability.max_match_distance, 0.25);
    assert_component_bounds(
        RectI {
            x: 1,
            y: 2,
            width: 3,
            height: 4,
        },
        RectI {
            x: 1,
            y: 2,
            width: 3,
            height: 4,
        },
    );
}

#[test]
fn benchmark_fixture_labels_capture_name_format_pattern_and_size() {
    let fixture = FrameFixture::new(FixtureSize {
        width: 16,
        height: 9,
    })
    .format(FixtureFormat::Bgr3)
    .deterministic_noise(7, 0, 255);
    let label = fixture.benchmark_label("filter_noise");
    assert_eq!(label.name, "filter_noise");
    assert_eq!(label.format, FixtureFormat::Bgr3);
    assert_eq!(label.pattern, "deterministic_noise");
    assert_eq!(label.width, 16);
    assert_eq!(label.height, 9);
}
