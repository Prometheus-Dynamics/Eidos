use super::*;
use eidos_frame::{LumaPolicy, luma_source, packed_color_source};
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};

pub(super) fn luma_rows(pattern: FixturePattern) -> LumaRows<'static> {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .format(FixtureFormat::R8)
    .pattern(pattern)
    .build()
    .expect("frame");
    let leaked = Box::leak(Box::new(frame));
    luma_source(leaked, LumaPolicy::PreferNative)
        .expect("luma")
        .rows()
        .expect("rows")
}

#[test]
pub(super) fn border_coord_handles_clamp_mirror_and_constant() {
    assert_eq!(border_coord(BorderMode::Clamp, 4, 3, -2, 9), Some((0, 2)));
    assert_eq!(border_coord(BorderMode::Mirror, 4, 3, -1, 3), Some((1, 1)));
    assert_eq!(border_coord(BorderMode::Constant(7), 4, 3, -1, 0), None);
    assert_eq!(border_coord(BorderMode::Clamp, 0, 3, 0, 0), None);
    assert_eq!(border_coord(BorderMode::Repeat, 4, 3, -1, 4), Some((3, 1)));
    assert_eq!(
        border_coord(BorderMode::Reflect101, 4, 3, 4, -1),
        Some((3, 0))
    );
    assert_eq!(border_coord(BorderMode::Transparent, 4, 3, -1, 0), None);
    assert_eq!(border_coord(BorderMode::Skip, 4, 3, -1, 0), None);
}

#[test]
pub(super) fn mirror_coord_reflects_around_edges() {
    let coords: Vec<_> = (-3..=7).map(|x| mirror_coord(x, 4)).collect();
    assert_eq!(coords, vec![3, 2, 1, 0, 1, 2, 3, 2, 1, 0, 1]);
    assert_eq!(mirror_coord(-10, 1), 0);
}

#[test]
pub(super) fn sample_luma_applies_border_policy() {
    let rows = luma_rows(FixturePattern::HorizontalGradient);

    assert_eq!(
        sample_luma(BorderMode::Clamp, rows, 4, 3, -1, 1).unwrap(),
        0
    );
    assert_eq!(
        sample_luma(BorderMode::Mirror, rows, 4, 3, -1, 1).unwrap(),
        1
    );
    assert_eq!(
        sample_luma(BorderMode::Constant(99), rows, 4, 3, -1, 1).unwrap(),
        99
    );
    assert_eq!(
        sample_luma(BorderMode::Transparent, rows, 4, 3, -1, 1).unwrap(),
        0
    );
    assert!(sample_luma(BorderMode::Skip, rows, 4, 3, -1, 1).is_err());
}

#[test]
pub(super) fn sample_luma_bilinear_interpolates_neighbor_pixels() {
    let rows = luma_rows(FixturePattern::Checkerboard {
        tile: 1,
        low: 0,
        high: 100,
    });

    assert_eq!(
        sample_luma_bilinear(BorderMode::Clamp, rows, 4, 3, 0.5, 0.5).unwrap(),
        50
    );
}

#[test]
pub(super) fn extract_luma_patch_samples_axis_aligned_region() {
    let rows = luma_rows(FixturePattern::HorizontalGradient);
    let patch = extract_luma_patch(
        BorderMode::Clamp,
        rows,
        SampleSize {
            width: 4,
            height: 3,
        },
        PatchOrigin { x: 1, y: 1 },
        SampleSize {
            width: 2,
            height: 2,
        },
    )
    .unwrap();

    assert_eq!(patch.width, 2);
    assert_eq!(patch.height, 2);
    assert_eq!(patch.pixels, vec![1, 2, 1, 2]);
    assert_eq!(patch.value(1, 1).unwrap(), 2);

    let mut borrowed = [0u8; 4];
    fill_luma_patch(
        BorderMode::Clamp,
        rows,
        SampleSize {
            width: 4,
            height: 3,
        },
        PatchOrigin { x: 1, y: 1 },
        SampleSize {
            width: 2,
            height: 2,
        },
        &mut borrowed,
    )
    .unwrap();
    assert_eq!(borrowed, [1, 2, 1, 2]);
}

#[test]
pub(super) fn extract_luma_patch_handles_one_column_padded_sources() {
    let values = [5, 20, 40, 80, 160];
    let mut frame = FrameFixture::new(FixtureSize {
        width: 1,
        height: 5,
    })
    .format(FixtureFormat::R8)
    .stride_padding(3)
    .pattern(FixturePattern::Zero)
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[0] = values[y];
        });
    let rows = luma_source(&frame, LumaPolicy::PreferNative)
        .expect("luma")
        .rows()
        .expect("rows");

    assert_eq!(
        sample_luma(BorderMode::Clamp, rows, 1, 5, -1, 3).unwrap(),
        80
    );
    assert_eq!(
        sample_luma_bilinear(BorderMode::Clamp, rows, 1, 5, 0.0, 2.5).unwrap(),
        60
    );

    let patch = extract_luma_patch(
        BorderMode::Clamp,
        rows,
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
    assert_eq!(patch.pixels, vec![20, 40, 80]);

    let mut borrowed = [0u8; 3];
    fill_luma_patch(
        BorderMode::Clamp,
        rows,
        SampleSize {
            width: 1,
            height: 5,
        },
        PatchOrigin { x: 0, y: 1 },
        SampleSize {
            width: 1,
            height: 3,
        },
        &mut borrowed,
    )
    .unwrap();
    assert_eq!(borrowed, [20, 40, 80]);
}

#[test]
pub(super) fn extract_quad_luma_patch_samples_cell_centers() {
    let rows = luma_rows(FixturePattern::HorizontalGradient);
    let quad = SampleQuad {
        corners: [
            SamplePoint { x: 0.0, y: 0.0 },
            SamplePoint { x: 3.0, y: 0.0 },
            SamplePoint { x: 3.0, y: 2.0 },
            SamplePoint { x: 0.0, y: 2.0 },
        ],
    };

    let patch = extract_quad_luma_patch(
        BorderMode::Clamp,
        rows,
        SampleSize {
            width: 4,
            height: 3,
        },
        quad,
        SampleSize {
            width: 2,
            height: 2,
        },
    )
    .unwrap();

    assert_eq!(patch.pixels, vec![1, 2, 1, 2]);
}

#[test]
pub(super) fn roi_area_grid_and_cell_sampling_cover_luma_primitives() {
    let rows = luma_rows(FixturePattern::HorizontalGradient);
    let source = SampleSize {
        width: 4,
        height: 3,
    };

    assert_eq!(
        sample_luma_roi(
            BorderMode::Clamp,
            rows,
            source,
            FrameRoi {
                x: 1,
                y: 1,
                width: 2,
                height: 1,
            },
            1,
            0,
        )
        .unwrap(),
        2
    );
    assert_eq!(
        sample_luma_area(BorderMode::Clamp, rows, source, 0.0, 0.0, 2.0, 1.0).unwrap(),
        1
    );
    assert_eq!(
        sample_cell_luma(
            CellSamplerMode::Max,
            BorderMode::Clamp,
            rows,
            source,
            PatchOrigin { x: 0, y: 0 },
            SampleSize {
                width: 3,
                height: 1,
            },
        )
        .unwrap(),
        2
    );
    assert_eq!(
        sample_cell_luma(
            CellSamplerMode::Majority { threshold: 1 },
            BorderMode::Clamp,
            rows,
            source,
            PatchOrigin { x: 0, y: 0 },
            SampleSize {
                width: 3,
                height: 1,
            },
        )
        .unwrap(),
        255
    );
    assert_eq!(
        sample_cell_luma(
            CellSamplerMode::AdaptiveThreshold { offset: 0 },
            BorderMode::Clamp,
            rows,
            source,
            PatchOrigin { x: 0, y: 0 },
            SampleSize {
                width: 3,
                height: 1,
            },
        )
        .unwrap(),
        255
    );
    let grid = sample_grid_cell_centers(GridSampler {
        origin: SamplePoint { x: 10.0, y: 20.0 },
        step_x: 2.0,
        step_y: 4.0,
        cells_x: 2,
        cells_y: 1,
    })
    .unwrap();
    assert_eq!(
        grid,
        vec![
            SamplePoint { x: 11.0, y: 22.0 },
            SamplePoint { x: 13.0, y: 22.0 }
        ]
    );
    let mut reused = Vec::with_capacity(4);
    let capacity = reused.capacity();
    sample_grid_cell_centers_into(
        GridSampler {
            origin: SamplePoint { x: 10.0, y: 20.0 },
            step_x: 2.0,
            step_y: 4.0,
            cells_x: 2,
            cells_y: 1,
        },
        &mut reused,
    )
    .unwrap();
    assert_eq!(reused.capacity(), capacity);
    assert_eq!(reused, grid);

    let mut direct = vec![0; 2];
    sample_grid_luma_centers_into(
        BorderMode::Clamp,
        rows,
        source,
        GridSampler {
            origin: SamplePoint { x: 0.0, y: 0.0 },
            step_x: 2.0,
            step_y: 2.0,
            cells_x: 2,
            cells_y: 1,
        },
        InterpolationKernel::Nearest,
        &mut direct,
    )
    .unwrap();
    assert_eq!(direct, vec![1, 3]);

    sample_grid_luma_centers_into(
        BorderMode::Clamp,
        rows,
        source,
        GridSampler {
            origin: SamplePoint { x: 0.0, y: 0.0 },
            step_x: 2.0,
            step_y: 2.0,
            cells_x: 2,
            cells_y: 1,
        },
        InterpolationKernel::Bilinear,
        &mut direct,
    )
    .unwrap();
    assert_eq!(direct, vec![1, 3]);

    let mut cells = vec![0; 2];
    sample_cell_grid_luma_into(
        CellSamplerMode::Mean,
        BorderMode::Clamp,
        rows,
        source,
        GridSampler {
            origin: SamplePoint { x: 0.0, y: 0.0 },
            step_x: 2.0,
            step_y: 1.0,
            cells_x: 2,
            cells_y: 1,
        },
        SampleSize {
            width: 2,
            height: 1,
        },
        &mut cells,
    )
    .unwrap();
    assert_eq!(cells, vec![1, 3]);

    let identity_homography = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    sample_homography_grid_luma_centers_into(
        BorderMode::Clamp,
        rows,
        source,
        identity_homography,
        GridSampler {
            origin: SamplePoint { x: 0.0, y: 0.0 },
            step_x: 2.0,
            step_y: 2.0,
            cells_x: 2,
            cells_y: 1,
        },
        InterpolationKernel::Bilinear,
        &mut direct,
    )
    .unwrap();
    assert_eq!(direct, vec![1, 3]);

    let mut patch = [0u8; 2];
    fill_homography_luma_patch_into(
        BorderMode::Clamp,
        rows,
        source,
        identity_homography,
        SampleSize {
            width: 2,
            height: 1,
        },
        &mut patch,
    )
    .unwrap();
    assert_eq!(patch, [1, 2]);
}

#[test]
pub(super) fn subpixel_luma_patch_and_dense_remap_have_owned_contracts() {
    let rows = luma_rows(FixturePattern::HorizontalGradient);
    let patch = extract_luma_patch_subpixel(
        BorderMode::Clamp,
        rows,
        SampleSize {
            width: 4,
            height: 3,
        },
        SamplePoint { x: 0.5, y: 0.0 },
        1.0,
        1.0,
        SampleSize {
            width: 2,
            height: 1,
        },
    )
    .unwrap();
    assert_eq!(patch.pixels, vec![1, 2]);
    assert_eq!(PatchOutputPolicy::Owned, PatchOutputPolicy::Owned);
    assert_eq!(PatchOutputPolicy::Borrowed, PatchOutputPolicy::Borrowed);

    let remap = DenseRemapMap::new(
        2,
        1,
        vec![
            RemapPoint { x: 0.25, y: 0.0 },
            RemapPoint { x: 1.75, y: 0.0 },
        ],
    )
    .unwrap();
    assert_eq!(remap.point(1, 0).unwrap(), RemapPoint { x: 1.75, y: 0.0 });
    assert!(remap.point(2, 0).is_err());
}

#[test]
pub(super) fn dense_nearest_luma_remap_fills_borrowed_output() {
    let rows = luma_rows(FixturePattern::HorizontalGradient);
    let map = DenseRemapMap::new(
        3,
        1,
        vec![
            RemapPoint { x: 0.0, y: 0.0 },
            RemapPoint { x: 2.0, y: 0.0 },
            RemapPoint { x: 1.0, y: 0.0 },
        ],
    )
    .unwrap();
    let mut dst = [0u8; 3];

    fill_luma_remap_nearest(
        BorderMode::Clamp,
        rows,
        SampleSize {
            width: 4,
            height: 3,
        },
        &map,
        &mut dst,
    )
    .unwrap();

    assert_eq!(dst, [0, 2, 1]);
}

#[test]
pub(super) fn dense_bilinear_luma_remap_fills_borrowed_output() {
    let rows = luma_rows(FixturePattern::Checkerboard {
        tile: 1,
        low: 0,
        high: 100,
    });
    let source = SampleSize {
        width: 4,
        height: 3,
    };
    let map = DenseRemapMap::new(
        3,
        1,
        vec![
            RemapPoint { x: 0.25, y: 0.25 },
            RemapPoint { x: 1.5, y: 0.5 },
            RemapPoint { x: 2.75, y: 0.75 },
        ],
    )
    .unwrap();
    let mut dst = [0u8; 3];

    fill_luma_remap_bilinear(BorderMode::Clamp, rows, source, &map, &mut dst).unwrap();

    assert_eq!(
        dst,
        [
            sample_luma_bilinear(BorderMode::Clamp, rows, 4, 3, 0.25, 0.25).unwrap(),
            sample_luma_bilinear(BorderMode::Clamp, rows, 4, 3, 1.5, 0.5).unwrap(),
            sample_luma_bilinear(BorderMode::Clamp, rows, 4, 3, 2.75, 0.75).unwrap(),
        ]
    );
}

#[test]
pub(super) fn dense_luma_remap_rejects_wrong_output_length_without_touching_output() {
    let rows = luma_rows(FixturePattern::HorizontalGradient);
    let map = DenseRemapMap::new(
        3,
        1,
        vec![
            RemapPoint { x: 0.0, y: 0.0 },
            RemapPoint { x: 2.0, y: 0.0 },
            RemapPoint { x: 1.0, y: 0.0 },
        ],
    )
    .unwrap();
    let source = SampleSize {
        width: 4,
        height: 3,
    };

    let mut nearest_dst = [0xA5; 2];
    let nearest_err =
        fill_luma_remap_nearest(BorderMode::Clamp, rows, source, &map, &mut nearest_dst)
            .expect_err("wrong nearest remap output length should fail");

    assert!(matches!(
        nearest_err,
        EidosError::InvalidFrameDescriptor { .. }
    ));
    assert_eq!(nearest_dst, [0xA5; 2]);

    let mut bilinear_dst = [0x5A; 2];
    let bilinear_err =
        fill_luma_remap_bilinear(BorderMode::Clamp, rows, source, &map, &mut bilinear_dst)
            .expect_err("wrong bilinear remap output length should fail");

    assert!(matches!(
        bilinear_err,
        EidosError::InvalidFrameDescriptor { .. }
    ));
    assert_eq!(bilinear_dst, [0x5A; 2]);
}

#[test]
pub(super) fn dense_bilinear_luma_remap_matches_oracle_across_vector_width() {
    let frame = FrameFixture::new(FixtureSize {
        width: 20,
        height: 2,
    })
    .format(FixtureFormat::R8)
    .pattern(FixturePattern::Checkerboard {
        tile: 1,
        low: 0,
        high: 100,
    })
    .build()
    .expect("frame");
    let rows = luma_source(&frame, LumaPolicy::PreferNative)
        .expect("luma")
        .rows()
        .expect("rows");
    let source = SampleSize {
        width: 20,
        height: 2,
    };
    let points = (0..20)
        .map(|x| RemapPoint {
            x: x as f32 + 0.5,
            y: 0.5,
        })
        .collect::<Vec<_>>();
    let map = DenseRemapMap::new(20, 1, points).unwrap();
    let mut dst = [0u8; 20];

    fill_luma_remap_bilinear(BorderMode::Clamp, rows, source, &map, &mut dst).unwrap();

    let expected = (0..20)
        .map(|x| sample_luma_bilinear(BorderMode::Clamp, rows, 20, 2, x as f32 + 0.5, 0.5).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(dst.as_slice(), expected.as_slice());
}

#[test]
pub(super) fn patch_extraction_rejects_empty_output_size() {
    let rows = luma_rows(FixturePattern::HorizontalGradient);
    let err = extract_luma_patch(
        BorderMode::Clamp,
        rows,
        SampleSize {
            width: 4,
            height: 3,
        },
        PatchOrigin { x: 0, y: 0 },
        SampleSize {
            width: 0,
            height: 2,
        },
    )
    .expect_err("empty patch should fail");

    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
}

#[test]
pub(super) fn borrowed_luma_patch_rejects_wrong_buffer_length_without_touching_output() {
    let rows = luma_rows(FixturePattern::HorizontalGradient);
    let mut dst = [0xA5; 3];
    let err = fill_luma_patch(
        BorderMode::Clamp,
        rows,
        SampleSize {
            width: 4,
            height: 3,
        },
        PatchOrigin { x: 0, y: 0 },
        SampleSize {
            width: 2,
            height: 2,
        },
        &mut dst,
    )
    .expect_err("wrong borrowed patch buffer length should fail");

    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
    assert_eq!(dst, [0xA5; 3]);
}

#[test]
pub(super) fn borrowed_color_patch_rejects_wrong_buffer_length_without_touching_output() {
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
    let stale = PixelValue::rgba(9, 8, 7, 6);
    let mut dst = vec![stale];
    let err = fill_color_patch(
        BorderMode::Clamp,
        rows,
        SampleSize {
            width: 3,
            height: 2,
        },
        PatchOrigin { x: 0, y: 0 },
        SampleSize {
            width: 2,
            height: 1,
        },
        &mut dst,
    )
    .expect_err("wrong borrowed color patch buffer length should fail");

    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
    assert_eq!(dst, vec![stale]);
}

#[test]
pub(super) fn borrowed_subpixel_patches_reject_wrong_buffer_lengths_without_touching_outputs() {
    let luma_rows = luma_rows(FixturePattern::HorizontalGradient);
    let mut luma_dst = [0xA5; 3];
    let luma_err = fill_luma_patch_subpixel(
        BorderMode::Clamp,
        luma_rows,
        SampleSize {
            width: 4,
            height: 3,
        },
        SamplePoint { x: 0.0, y: 0.0 },
        1.0,
        1.0,
        SampleSize {
            width: 2,
            height: 2,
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
        color_rows,
        SampleSize {
            width: 3,
            height: 2,
        },
        SamplePoint { x: 0.0, y: 0.0 },
        1.0,
        1.0,
        SampleSize {
            width: 2,
            height: 1,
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
        luma_rows,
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
        color_rows,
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
        sample_rgb8(BorderMode::Clamp, rows, 3, 2, 1, 0).unwrap(),
        Rgb8 { r: 4, g: 5, b: 6 }
    );
    assert_eq!(
        sample_rgba8(BorderMode::Clamp, rows, 3, 2, 1, 0).unwrap(),
        Rgba8 {
            r: 4,
            g: 5,
            b: 6,
            a: 7
        }
    );
    assert_eq!(
        sample_pixel_value(BorderMode::Clamp, rows, 3, 2, 1, 0).unwrap(),
        PixelValue::rgba(4, 5, 6, 7)
    );
    assert_eq!(
        sample_pixel_value_bilinear(BorderMode::Clamp, rows, 3, 2, 0.5, 0.0).unwrap(),
        PixelValue::rgba(2, 3, 4, 5)
    );
    let patch = extract_color_patch(
        BorderMode::Clamp,
        rows,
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
        rows,
        SampleSize {
            width: 3,
            height: 2,
        },
        SamplePoint { x: 0.5, y: 0.0 },
        1.0,
        1.0,
        SampleSize {
            width: 1,
            height: 1,
        },
    )
    .unwrap();
    assert_eq!(subpixel.pixels, vec![PixelValue::rgba(2, 3, 4, 5)]);

    let mut borrowed_color = vec![PixelValue::luma(0); 2];
    fill_color_patch(
        BorderMode::Clamp,
        rows,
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
        rows,
        SampleSize {
            width: 3,
            height: 2,
        },
        SamplePoint { x: 0.5, y: 0.0 },
        1.0,
        1.0,
        SampleSize {
            width: 1,
            height: 1,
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
        sample_rgb8(BorderMode::Clamp, rows, 1, 5, -1, 3).unwrap(),
        Rgb8 {
            r: 100,
            g: 110,
            b: 120
        }
    );
    assert_eq!(
        sample_rgba8(BorderMode::Clamp, rows, 1, 5, 0, 4).unwrap(),
        Rgba8 {
            r: 200,
            g: 210,
            b: 220,
            a: 230
        }
    );
    assert_eq!(
        sample_pixel_value_bilinear(BorderMode::Clamp, rows, 1, 5, 0.0, 2.5).unwrap(),
        PixelValue::rgba(75, 85, 95, 105)
    );

    let patch = extract_color_patch(
        BorderMode::Clamp,
        rows,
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
        rows,
        SampleSize {
            width: 1,
            height: 5,
        },
        SamplePoint { x: 0.0, y: 1.5 },
        1.0,
        1.0,
        SampleSize {
            width: 1,
            height: 2,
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
            rows,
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
        rows,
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
        rows,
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

#[test]
pub(super) fn interpolation_tables_and_format_policy_are_explicit() {
    let table = CoefficientTable::linear_256(4).unwrap();
    assert_eq!(table.kernel, InterpolationKernel::Bilinear);
    assert_eq!(table.phases[2].weights, [0, 128, 128, 0]);
    assert_eq!(
        InterpolationKernel::Bicubic { a_milli: -500 },
        InterpolationKernel::Bicubic { a_milli: -500 }
    );
    assert_eq!(
        InterpolationKernel::Lanczos { lobes: 3 },
        InterpolationKernel::Lanczos { lobes: 3 }
    );
    assert_eq!(
        SamplingFormatPolicy::for_fourcc(eidos_core::FourCc::R8).support,
        SamplingFormatSupport::Luma8
    );
    assert_eq!(
        SamplingFormatPolicy::for_fourcc(eidos_core::FourCc::BGR3).support,
        SamplingFormatSupport::PackedColor8
    );
    assert_eq!(
        SamplingFormatPolicy::for_fourcc(eidos_core::FourCc::NV12).support,
        SamplingFormatSupport::SubsampledLumaOnly
    );
    assert_eq!(
        SamplingFormatPolicy::for_fourcc(eidos_core::FourCc::R16).support,
        SamplingFormatSupport::HighBitDepthCoordinatesOnly
    );
}
