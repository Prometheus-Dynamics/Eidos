use super::*;

#[test]
pub(super) fn borrowed_subpixel_patches_reject_wrong_buffer_lengths_without_touching_outputs() {
    let luma_rows = luma_rows(FixturePattern::HorizontalGradient);
    let mut luma_dst = [0xA5; 3];
    let luma_err = fill_luma_patch_subpixel(
        BorderMode::Clamp,
        &luma_rows,
        SampleSize {
            width: 4,
            height: 3,
        },
        SubpixelPatch {
            origin: SamplePoint { x: 0.0, y: 0.0 },
            step_x: 1.0,
            step_y: 1.0,
            size: SampleSize {
                width: 2,
                height: 2,
            },
        },
        &mut luma_dst,
    )
    .expect_err("wrong borrowed subpixel patch buffer length should fail");

    assert!(matches!(
        luma_err,
        EidosError::InvalidFrameDescriptor { .. }
    ));
    assert_eq!(luma_dst, [0xA5; 3]);

    let frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("frame");
    let color_rows = packed_color_source(&frame)
        .expect("packed")
        .rows()
        .expect("rows");
    let stale = PixelValue::rgba(9, 8, 7, 6);
    let mut color_dst = vec![stale];
    let color_err = fill_color_patch_subpixel(
        BorderMode::Clamp,
        &color_rows,
        SampleSize {
            width: 3,
            height: 2,
        },
        SubpixelPatch {
            origin: SamplePoint { x: 0.0, y: 0.0 },
            step_x: 1.0,
            step_y: 1.0,
            size: SampleSize {
                width: 2,
                height: 1,
            },
        },
        &mut color_dst,
    )
    .expect_err("wrong borrowed subpixel color patch buffer length should fail");

    assert!(matches!(
        color_err,
        EidosError::InvalidFrameDescriptor { .. }
    ));
    assert_eq!(color_dst, vec![stale]);
}

#[test]
pub(super) fn borrowed_quad_patches_reject_wrong_buffer_lengths_without_touching_outputs() {
    let quad = SampleQuad {
        corners: [
            SamplePoint { x: 0.0, y: 0.0 },
            SamplePoint { x: 3.0, y: 0.0 },
            SamplePoint { x: 3.0, y: 2.0 },
            SamplePoint { x: 0.0, y: 2.0 },
        ],
    };

    let luma_rows = luma_rows(FixturePattern::HorizontalGradient);
    let mut luma_dst = [0xA5; 3];
    let luma_err = fill_quad_luma_patch(
        BorderMode::Clamp,
        &luma_rows,
        SampleSize {
            width: 4,
            height: 3,
        },
        quad,
        SampleSize {
            width: 2,
            height: 2,
        },
        &mut luma_dst,
    )
    .expect_err("wrong borrowed quad luma patch buffer length should fail");

    assert!(matches!(
        luma_err,
        EidosError::InvalidFrameDescriptor { .. }
    ));
    assert_eq!(luma_dst, [0xA5; 3]);

    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .format(FixtureFormat::Rgba)
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("frame");
    let color_rows = packed_color_source(&frame)
        .expect("packed")
        .rows()
        .expect("rows");
    let stale = PixelValue::rgba(9, 8, 7, 6);
    let mut color_dst = vec![stale];
    let color_err = fill_quad_color_patch(
        BorderMode::Clamp,
        &color_rows,
        SampleSize {
            width: 4,
            height: 3,
        },
        quad,
        SampleSize {
            width: 2,
            height: 1,
        },
        &mut color_dst,
    )
    .expect_err("wrong borrowed quad color patch buffer length should fail");

    assert!(matches!(
        color_err,
        EidosError::InvalidFrameDescriptor { .. }
    ));
    assert_eq!(color_dst, vec![stale]);
}

#[test]
pub(super) fn sample_packed_color_returns_shared_pixel_types() {
    let frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("frame");
    let rows = packed_color_source(&frame)
        .expect("packed")
        .rows()
        .expect("rows");

    assert_eq!(
        sample_rgb8(BorderMode::Clamp, &rows, 3, 2, 1, 0).unwrap(),
        Rgb8 { r: 4, g: 5, b: 6 }
    );
    assert_eq!(
        sample_rgba8(BorderMode::Clamp, &rows, 3, 2, 1, 0).unwrap(),
        Rgba8 {
            r: 4,
            g: 5,
            b: 6,
            a: 7
        }
    );
    assert_eq!(
        sample_pixel_value(BorderMode::Clamp, &rows, 3, 2, 1, 0).unwrap(),
        PixelValue::rgba(4, 5, 6, 7)
    );
    assert_eq!(
        sample_pixel_value_bilinear(BorderMode::Clamp, &rows, 3, 2, 0.5, 0.0).unwrap(),
        PixelValue::rgba(2, 3, 4, 5)
    );
    let patch = extract_color_patch(
        BorderMode::Clamp,
        &rows,
        SampleSize {
            width: 3,
            height: 2,
        },
        PatchOrigin { x: 0, y: 0 },
        SampleSize {
            width: 2,
            height: 1,
        },
    )
    .unwrap();
    assert_eq!(patch.value(1, 0).unwrap(), PixelValue::rgba(4, 5, 6, 7));
    let subpixel = extract_color_patch_subpixel(
        BorderMode::Clamp,
        &rows,
        SampleSize {
            width: 3,
            height: 2,
        },
        SubpixelPatch {
            origin: SamplePoint { x: 0.5, y: 0.0 },
            step_x: 1.0,
            step_y: 1.0,
            size: SampleSize {
                width: 1,
                height: 1,
            },
        },
    )
    .unwrap();
    assert_eq!(subpixel.pixels, vec![PixelValue::rgba(2, 3, 4, 5)]);

    let mut borrowed_color = vec![PixelValue::luma(0); 2];
    fill_color_patch(
        BorderMode::Clamp,
        &rows,
        SampleSize {
            width: 3,
            height: 2,
        },
        PatchOrigin { x: 0, y: 0 },
        SampleSize {
            width: 2,
            height: 1,
        },
        &mut borrowed_color,
    )
    .unwrap();
    assert_eq!(
        borrowed_color,
        vec![PixelValue::rgba(0, 1, 2, 3), PixelValue::rgba(4, 5, 6, 7)]
    );

    let mut borrowed_subpixel = vec![PixelValue::luma(0); 1];
    fill_color_patch_subpixel(
        BorderMode::Clamp,
        &rows,
        SampleSize {
            width: 3,
            height: 2,
        },
        SubpixelPatch {
            origin: SamplePoint { x: 0.5, y: 0.0 },
            step_x: 1.0,
            step_y: 1.0,
            size: SampleSize {
                width: 1,
                height: 1,
            },
        },
        &mut borrowed_subpixel,
    )
    .unwrap();
    assert_eq!(borrowed_subpixel, subpixel.pixels);
}

#[test]
pub(super) fn sample_packed_color_handles_one_column_padded_sources() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 5,
    })
    .format(FixtureFormat::Rgba)
    .stride_padding(3)
    .build()
    .expect("frame");
    let pixels = [
        [10, 20, 30, 40],
        [30, 40, 50, 60],
        [50, 60, 70, 80],
        [100, 110, 120, 130],
        [200, 210, 220, 230],
    ];
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| row.data().copy_from_slice(&pixels[y]));
    let rows = packed_color_source(&frame)
        .expect("packed")
        .rows()
        .expect("rows");

    assert_eq!(
        sample_rgb8(BorderMode::Clamp, &rows, 1, 5, -1, 3).unwrap(),
        Rgb8 {
            r: 100,
            g: 110,
            b: 120
        }
    );
    assert_eq!(
        sample_rgba8(BorderMode::Clamp, &rows, 1, 5, 0, 4).unwrap(),
        Rgba8 {
            r: 200,
            g: 210,
            b: 220,
            a: 230
        }
    );
    assert_eq!(
        sample_pixel_value_bilinear(BorderMode::Clamp, &rows, 1, 5, 0.0, 2.5).unwrap(),
        PixelValue::rgba(75, 85, 95, 105)
    );

    let patch = extract_color_patch(
        BorderMode::Clamp,
        &rows,
        SampleSize {
            width: 1,
            height: 5,
        },
        PatchOrigin { x: 0, y: 1 },
        SampleSize {
            width: 1,
            height: 3,
        },
    )
    .unwrap();
    assert_eq!(
        patch.pixels,
        vec![
            PixelValue::rgba(30, 40, 50, 60),
            PixelValue::rgba(50, 60, 70, 80),
            PixelValue::rgba(100, 110, 120, 130),
        ]
    );

    let mut borrowed = vec![PixelValue::luma(0); 2];
    fill_color_patch_subpixel(
        BorderMode::Clamp,
        &rows,
        SampleSize {
            width: 1,
            height: 5,
        },
        SubpixelPatch {
            origin: SamplePoint { x: 0.0, y: 1.5 },
            step_x: 1.0,
            step_y: 1.0,
            size: SampleSize {
                width: 1,
                height: 2,
            },
        },
        &mut borrowed,
    )
    .unwrap();
    assert_eq!(
        borrowed,
        vec![
            PixelValue::rgba(40, 50, 60, 70),
            PixelValue::rgba(75, 85, 95, 105),
        ]
    );
}

#[test]
pub(super) fn packed_patch_extraction_covers_rgb_bgr_rgba_and_bgra_formats() {
    crate::accel::conform_scalar(&["eidos.sampling.extract_patch"], || {
        for (format, expected) in [
            (FixtureFormat::Rgb3, PixelValue::rgb(0, 1, 2)),
            (FixtureFormat::Bgr3, PixelValue::rgb(2, 1, 0)),
            (FixtureFormat::Rgba, PixelValue::rgba(0, 1, 2, 3)),
            (FixtureFormat::Bgra, PixelValue::rgba(2, 1, 0, 3)),
        ] {
            let frame = FrameFixture::new(FixtureSize {
                width: 2,
                height: 2,
            })
            .format(format)
            .pattern(FixturePattern::HorizontalGradient)
            .build()
            .expect("frame");
            let rows = packed_color_source(&frame)
                .expect("packed")
                .rows()
                .expect("rows");
            let patch = extract_color_patch(
                BorderMode::Clamp,
                &rows,
                SampleSize {
                    width: 2,
                    height: 2,
                },
                PatchOrigin { x: 0, y: 0 },
                SampleSize {
                    width: 1,
                    height: 1,
                },
            )
            .unwrap();

            assert_eq!(patch.pixels, vec![expected]);
        }
    });
}

#[test]
pub(super) fn quad_color_patch_samples_packed_color_cell_centers() {
    let frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("frame");
    let rows = packed_color_source(&frame)
        .expect("packed")
        .rows()
        .expect("rows");
    let quad = SampleQuad {
        corners: [
            SamplePoint { x: 0.0, y: 0.0 },
            SamplePoint { x: 2.0, y: 0.0 },
            SamplePoint { x: 2.0, y: 1.0 },
            SamplePoint { x: 0.0, y: 1.0 },
        ],
    };

    let patch = extract_quad_color_patch(
        BorderMode::Clamp,
        &rows,
        SampleSize {
            width: 3,
            height: 2,
        },
        quad,
        SampleSize {
            width: 2,
            height: 1,
        },
    )
    .unwrap();

    assert_eq!(
        patch.pixels,
        vec![PixelValue::rgba(2, 3, 4, 5), PixelValue::rgba(6, 7, 8, 9)]
    );

    let mut borrowed = vec![PixelValue::luma(0); 2];
    fill_quad_color_patch(
        BorderMode::Clamp,
        &rows,
        SampleSize {
            width: 3,
            height: 2,
        },
        quad,
        SampleSize {
            width: 2,
            height: 1,
        },
        &mut borrowed,
    )
    .unwrap();
    assert_eq!(borrowed, patch.pixels);
}
