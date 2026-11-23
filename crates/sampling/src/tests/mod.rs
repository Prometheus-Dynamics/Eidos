use super::*;
use eidos_core::FrameLeaseCompat as _;
use eidos_frame::{LumaPolicy, luma_source, packed_color_source};
use eidos_test_fixtures::{FixtureFormat, FixturePattern, FixtureSize, FrameFixture};
mod color_patches;
mod edge_coordinates;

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
        sample_luma(BorderMode::Clamp, &rows, 4, 3, -1, 1).unwrap(),
        0
    );
    assert_eq!(
        sample_luma(BorderMode::Mirror, &rows, 4, 3, -1, 1).unwrap(),
        1
    );
    assert_eq!(
        sample_luma(BorderMode::Constant(99), &rows, 4, 3, -1, 1).unwrap(),
        99
    );
    assert_eq!(
        sample_luma(BorderMode::Transparent, &rows, 4, 3, -1, 1).unwrap(),
        0
    );
    assert!(sample_luma(BorderMode::Skip, &rows, 4, 3, -1, 1).is_err());
}

#[test]
pub(super) fn sample_luma_bilinear_interpolates_neighbor_pixels() {
    let rows = luma_rows(FixturePattern::Checkerboard {
        tile: 1,
        low: 0,
        high: 100,
    });

    assert_eq!(
        sample_luma_bilinear(BorderMode::Clamp, &rows, 4, 3, 0.5, 0.5).unwrap(),
        50
    );
}

#[test]
pub(super) fn extract_luma_patch_samples_axis_aligned_region() {
    let rows = luma_rows(FixturePattern::HorizontalGradient);
    let patch = extract_luma_patch(
        BorderMode::Clamp,
        &rows,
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
        &rows,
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
        sample_luma(BorderMode::Clamp, &rows, 1, 5, -1, 3).unwrap(),
        80
    );
    assert_eq!(
        sample_luma_bilinear(BorderMode::Clamp, &rows, 1, 5, 0.0, 2.5).unwrap(),
        60
    );

    let patch = extract_luma_patch(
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
    assert_eq!(patch.pixels, vec![20, 40, 80]);

    let mut borrowed = [0u8; 3];
    fill_luma_patch(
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
        &rows,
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
            &rows,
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
        sample_luma_area(BorderMode::Clamp, &rows, source, 0.0, 0.0, 2.0, 1.0).unwrap(),
        1
    );
    assert_eq!(
        sample_cell_luma(
            CellSamplerMode::Max,
            BorderMode::Clamp,
            &rows,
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
            &rows,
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
            &rows,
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
        &rows,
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
        &rows,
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
        &rows,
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
        &rows,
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
        &rows,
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
        &rows,
        SampleSize {
            width: 4,
            height: 3,
        },
        SubpixelPatch {
            origin: SamplePoint { x: 0.5, y: 0.0 },
            step_x: 1.0,
            step_y: 1.0,
            size: SampleSize {
                width: 2,
                height: 1,
            },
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
        &rows,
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

    fill_luma_remap_bilinear(BorderMode::Clamp, &rows, source, &map, &mut dst).unwrap();

    assert_eq!(
        dst,
        [
            sample_luma_bilinear(BorderMode::Clamp, &rows, 4, 3, 0.25, 0.25).unwrap(),
            sample_luma_bilinear(BorderMode::Clamp, &rows, 4, 3, 1.5, 0.5).unwrap(),
            sample_luma_bilinear(BorderMode::Clamp, &rows, 4, 3, 2.75, 0.75).unwrap(),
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
        fill_luma_remap_nearest(BorderMode::Clamp, &rows, source, &map, &mut nearest_dst)
            .expect_err("wrong nearest remap output length should fail");

    assert!(matches!(
        nearest_err,
        EidosError::InvalidFrameDescriptor { .. }
    ));
    assert_eq!(nearest_dst, [0xA5; 2]);

    let mut bilinear_dst = [0x5A; 2];
    let bilinear_err =
        fill_luma_remap_bilinear(BorderMode::Clamp, &rows, source, &map, &mut bilinear_dst)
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

    fill_luma_remap_bilinear(BorderMode::Clamp, &rows, source, &map, &mut dst).unwrap();

    let expected = (0..20)
        .map(|x| {
            sample_luma_bilinear(BorderMode::Clamp, &rows, 20, 2, x as f32 + 0.5, 0.5).unwrap()
        })
        .collect::<Vec<_>>();
    assert_eq!(dst.as_slice(), expected.as_slice());
}

/// A dense bilinear remap of a packed or YUYV source decodes the luma once
/// and samples that plane on the native route. Its output must equal the
/// per-sample bilinear of the derived rows, across widths below and above a
/// vector, odd widths (RGB only), and maps that sample outside the frame.
#[test]
pub(super) fn dense_bilinear_remap_of_derived_sources_matches_per_sample_luma() {
    let mut remapper = LumaRemapper::new();
    for format in [
        FixtureFormat::Rgb3,
        FixtureFormat::Rgba,
        FixtureFormat::Yuyv,
    ] {
        let yuyv = matches!(format, FixtureFormat::Yuyv);
        for (width, height) in [(2, 1), (4, 3), (8, 5), (17, 3), (40, 9), (65, 2)] {
            if yuyv && width % 2 == 1 {
                continue;
            }
            let frame = FrameFixture::new(FixtureSize { width, height })
                .format(format)
                .pattern(FixturePattern::Checkerboard {
                    tile: 3,
                    low: 7,
                    high: 230,
                })
                .build()
                .expect("frame");
            let source = SampleSize {
                width: width as usize,
                height: height as usize,
            };
            let (dst_width, dst_height) = (width as usize + 5, height as usize + 2);
            let points = (0..dst_height)
                .flat_map(|dy| {
                    (0..dst_width).map(move |dx| RemapPoint {
                        x: dx as f32 * 1.3 - 4.25,
                        y: dy as f32 * 0.9 - 1.5,
                    })
                })
                .collect::<Vec<_>>();
            let map = DenseRemapMap::new(dst_width, dst_height, points.clone()).unwrap();
            let mut dst = vec![0u8; dst_width * dst_height];

            let luma = luma_source(&frame, LumaPolicy::PreferNative).expect("luma");
            remapper
                .remap_bilinear(BorderMode::Clamp, luma, &map, &mut dst)
                .unwrap();

            let rows = luma_source(&frame, LumaPolicy::PreferNative)
                .expect("luma")
                .rows()
                .expect("rows");
            let expected = points
                .iter()
                .map(|point| {
                    sample_luma_bilinear(
                        BorderMode::Clamp,
                        &rows,
                        source.width,
                        source.height,
                        point.x,
                        point.y,
                    )
                    .unwrap()
                })
                .collect::<Vec<_>>();
            assert_eq!(dst, expected, "{format:?} {width}x{height}");
        }
    }
}

#[test]
pub(super) fn patch_extraction_rejects_empty_output_size() {
    let rows = luma_rows(FixturePattern::HorizontalGradient);
    let err = extract_luma_patch(
        BorderMode::Clamp,
        &rows,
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
        &rows,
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
        &mut dst,
    )
    .expect_err("wrong borrowed color patch buffer length should fail");

    assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
    assert_eq!(dst, vec![stale]);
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

#[test]
pub(super) fn sampling_ops_match_free_functions_and_report_their_route() {
    use eidos_core::{CvBackendKind, CvInstrumentedOp, CvMetricsLevel, CvOperationId, CvPathKind};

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
    let source = luma_source(&frame, LumaPolicy::PreferNative).expect("luma");
    let rows = source.rows().expect("rows");
    let size = SampleSize {
        width: 20,
        height: 2,
    };
    let half_pixel = (0..2)
        .flat_map(|y| {
            (0..20).map(move |x| RemapPoint {
                x: x as f32 + 0.5,
                y: y as f32 + 0.5,
            })
        })
        .collect::<Vec<_>>();
    let map = DenseRemapMap::new(20, 2, half_pixel).unwrap();
    let mut expected = [0u8; 40];
    fill_luma_remap_bilinear(BorderMode::Clamp, &rows, size, &map, &mut expected).unwrap();
    let mut remapper = LumaRemapper::new().with_metrics_level(CvMetricsLevel::Summary);
    let mut actual = [0u8; 40];
    remapper
        .remap_bilinear(BorderMode::Clamp, source, &map, &mut actual)
        .unwrap();
    assert_eq!(actual, expected);
    let metrics = remapper.metrics();
    assert_eq!(metrics.operation_id, CvOperationId::SamplingRemapper);
    assert_eq!(metrics.input_format, Some(eidos_core::FourCc::R8));
    assert_eq!(metrics.output_format, Some(eidos_core::FourCc::R8));
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    // Half-pixel identity rows and covering cell means run the vector lanes
    // on whatever backend dispatch selects.
    struct Probe;
    impl eidos_frame::vector::U8Kernel for Probe {
        type Output = ();
        fn run<V: eidos_frame::vector::U8x>(self) {}
    }
    let lanes_backend = eidos_frame::vector::dispatch(Probe).1;
    assert_eq!(metrics.selected_backend, lanes_backend);

    // Mirror borders never take a clamp-specialized row.
    remapper
        .remap_bilinear(BorderMode::Mirror, source, &map, &mut actual)
        .unwrap();
    assert_eq!(remapper.metrics().selected_backend, CvBackendKind::Scalar);

    let grid = GridSampler {
        origin: SamplePoint { x: 0.0, y: 0.0 },
        step_x: 4.0,
        step_y: 1.0,
        cells_x: 5,
        cells_y: 2,
    };
    let cell = SampleSize {
        width: 4,
        height: 1,
    };
    let mut expected_cells = [0u8; 10];
    sample_cell_grid_luma_into(
        CellSamplerMode::Mean,
        BorderMode::Clamp,
        &rows,
        size,
        grid,
        cell,
        &mut expected_cells,
    )
    .unwrap();
    let mut sampler = LumaGridSampler::new().with_metrics_level(CvMetricsLevel::Summary);
    let mut cells = [0u8; 10];
    sampler
        .sample_cells(
            CellSamplerMode::Mean,
            BorderMode::Clamp,
            source,
            grid,
            cell,
            &mut cells,
        )
        .unwrap();
    assert_eq!(cells, expected_cells);
    // Cells covering the row sum columns on the vector lanes.
    assert_eq!(sampler.metrics().selected_backend, lanes_backend);
    sampler
        .sample_cells(
            CellSamplerMode::Max,
            BorderMode::Clamp,
            source,
            grid,
            cell,
            &mut cells,
        )
        .unwrap();
    assert_eq!(sampler.metrics().selected_backend, CvBackendKind::Scalar);
}

/// Identity remap rows and in-frame patch rows are copied whole; they hold
/// the luma `sample_luma` reads, also where packed sources derive it.
#[test]
fn copied_remap_and_patch_rows_match_per_sample_luma() {
    crate::accel::conform_scalar(&["eidos.sampling.sample_remap"], || {
        let (width, height) = (37usize, 9usize);
        for format in [FixtureFormat::R8, FixtureFormat::Rgb3, FixtureFormat::Rgba] {
            let frame = FrameFixture::new(FixtureSize {
                width: width as u32,
                height: height as u32,
            })
            .format(format)
            .stride_padding(3)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 29,
                low: 0,
                high: 255,
            })
            .build()
            .expect("frame");
            let source = luma_source(&frame, LumaPolicy::PreferNative).expect("luma");
            let rows = source.rows().expect("rows");
            let size = SampleSize { width, height };
            let expected = |border: BorderMode, x: i32, y: i32| {
                sample_luma(border, &rows, width, height, x, y).expect("sample")
            };
            let points = (0..height)
                .flat_map(|y| {
                    (0..width).map(move |x| RemapPoint {
                        x: x as f32,
                        y: y as f32,
                    })
                })
                .collect::<Vec<_>>();
            let map = DenseRemapMap::new(width, height, points).unwrap();
            let mut out = vec![0u8; width * height];
            fill_luma_remap_nearest(BorderMode::Clamp, &rows, size, &map, &mut out).unwrap();
            for (index, &value) in out.iter().enumerate() {
                let (x, y) = ((index % width) as i32, (index / width) as i32);
                assert_eq!(
                    value,
                    expected(BorderMode::Clamp, x, y),
                    "{format:?} ({x}, {y})"
                );
            }
            // Patches inside, across each edge and outside the frame.
            let patch = SampleSize {
                width: 11,
                height: 4,
            };
            for (origin_x, origin_y) in [(0, 0), (26, 5), (-3, 2), (30, -2), (5, 7), (-20, -9)] {
                for border in [BorderMode::Clamp, BorderMode::Constant(7)] {
                    let mut out = vec![0u8; patch.width * patch.height];
                    fill_luma_patch(
                        border,
                        &rows,
                        size,
                        PatchOrigin {
                            x: origin_x,
                            y: origin_y,
                        },
                        patch,
                        &mut out,
                    )
                    .unwrap();
                    for (index, &value) in out.iter().enumerate() {
                        let (x, y) = (
                            origin_x + (index % patch.width) as i32,
                            origin_y + (index / patch.width) as i32,
                        );
                        assert_eq!(value, expected(border, x, y), "{format:?} ({x}, {y})");
                    }
                }
            }
        }
    });
}

/// Dense remaps run their independent rows on Rayon once the output clears
/// the automatic gate; the rows write what the serial loop writes.
#[cfg(feature = "rayon")]
#[test]
fn dense_remap_rayon_rows_match_serial_rows() {
    use eidos_core::{CvInstrumentedOp, CvMetricsLevel, CvParallelismKind};
    let (width, height) = (509usize, 300usize);
    let frame = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .format(FixtureFormat::Rgb3)
    .stride_padding(3)
    .pattern(FixturePattern::DeterministicNoise {
        seed: 23,
        low: 0,
        high: 255,
    })
    .build()
    .expect("frame");
    let source = luma_source(&frame, LumaPolicy::PreferNative).expect("luma");
    // Identity rows, half-pixel rows and skewed rows that leave the frame.
    let points = (0..height)
        .flat_map(|y| {
            (0..width).map(move |x| match y % 3 {
                0 => RemapPoint {
                    x: x as f32,
                    y: y as f32,
                },
                1 => RemapPoint {
                    x: x as f32 + 0.5,
                    y: y as f32 + 0.5,
                },
                _ => RemapPoint {
                    x: x as f32 * 1.1 - 7.3,
                    y: y as f32 * 0.9 + x as f32 * 0.05,
                },
            })
        })
        .collect::<Vec<_>>();
    let map = DenseRemapMap::new(width, height, points).unwrap();
    for border in [
        BorderMode::Clamp,
        BorderMode::Constant(9),
        BorderMode::Reflect101,
    ] {
        for linear in [false, true] {
            let [(serial, serial_kind), (parallel, parallel_kind)] = [1, 2].map(|threads| {
                rayon::ThreadPoolBuilder::new()
                    .num_threads(threads)
                    .build()
                    .expect("pool")
                    .install(|| {
                        let mut remapper =
                            LumaRemapper::new().with_metrics_level(CvMetricsLevel::Summary);
                        let mut out = vec![0u8; width * height];
                        if linear {
                            remapper.remap_bilinear(border, source, &map, &mut out)
                        } else {
                            remapper.remap_nearest(border, source, &map, &mut out)
                        }
                        .expect("remap");
                        (out, remapper.metrics().selected_parallelism)
                    })
            });
            let what = format!("{border:?} linear={linear}");
            assert_eq!(serial_kind, CvParallelismKind::Serial, "{what}");
            assert_eq!(parallel_kind, CvParallelismKind::Rayon, "{what}");
            assert!(serial == parallel, "{what} output differs");
        }
    }
}

/// The backend the vector lanes dispatch to in this build.
fn luma_sampling_lanes_backend() -> eidos_core::CvBackendKind {
    struct Probe;
    impl eidos_frame::vector::U8Kernel for Probe {
        type Output = ();
        fn run<V: eidos_frame::vector::U8x>(self) {}
    }
    eidos_frame::vector::dispatch(Probe).1
}

/// A deterministic R8 frame with the given stride padding.
fn noise_luma_frame(width: u32, height: u32, padding: usize) -> eidos_core::FrameLease {
    FrameFixture::new(FixtureSize { width, height })
        .format(FixtureFormat::R8)
        .stride_padding(padding)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x5a3c_1e77,
            low: 0,
            high: 255,
        })
        .build()
        .expect("frame")
}

#[test]
fn clamp_bilinear_point_spans_match_the_point_sampler_at_every_tail() {
    let fractions = [0.0f32, 0.25, 0.5, 0.75, 0.1, 0.999_999, 0.37];
    for (width, height) in [(1u32, 1u32), (2, 3), (7, 9), (33, 2), (70, 5)] {
        // Padding 0 is one tight plane (the lanes); padding 5 is not.
        for padding in [0usize, 5] {
            let frame = noise_luma_frame(width, height, padding);
            let rows = luma_source(&frame, LumaPolicy::PreferNative)
                .expect("luma")
                .rows()
                .expect("rows");
            let size = SampleSize {
                width: width as usize,
                height: height as usize,
            };
            let points: Vec<SamplePoint> = (0..600)
                .map(|index| match index % 97 {
                    0 => SamplePoint {
                        x: 8_388_607.0,
                        y: -8_388_607.5,
                    },
                    1 => SamplePoint {
                        x: -8_388_607.5,
                        y: 8_388_607.0,
                    },
                    _ => SamplePoint {
                        x: (index % (width as usize + 6)) as f32 - 3.0 + fractions[index % 7],
                        y: ((index / 7) % (height as usize + 4)) as f32 - 2.0
                            + fractions[(index / 3) % 7],
                    },
                })
                .collect();
            let expected: Vec<u8> = points
                .iter()
                .map(|point| {
                    sample_luma_bilinear(
                        BorderMode::Clamp,
                        &rows,
                        size.width,
                        size.height,
                        point.x,
                        point.y,
                    )
                    .expect("finite point")
                })
                .collect();
            for count in (0..70).chain([255, 256, 257, 600]) {
                let mut actual = vec![0xa5; count];
                let mut next = points.iter();
                let backend = sample_bilinear_clamp_luma(&rows, size, &mut actual, || {
                    Ok(*next.next().expect("point"))
                })
                .expect("samples");
                assert_eq!(
                    actual,
                    expected[..count],
                    "{width}x{height} pad {padding} count {count}"
                );
                if padding != 0 && count > 0 {
                    assert_eq!(backend, eidos_core::CvBackendKind::Scalar);
                }
            }
            // A coordinate at the lane limit samples its span point by point.
            let far = [SamplePoint {
                x: 8_388_608.0,
                y: 0.25,
            }; 3];
            let mut actual = [0u8; 3];
            let mut next = far.iter();
            sample_bilinear_clamp_luma(&rows, size, &mut actual, || {
                Ok(*next.next().expect("point"))
            })
            .expect("far points");
            let far_expected = sample_luma_bilinear(
                BorderMode::Clamp,
                &rows,
                size.width,
                size.height,
                8_388_608.0,
                0.25,
            )
            .expect("far point");
            assert_eq!(actual, [far_expected; 3]);
            // Non-finite points and failing producers keep the scalar
            // contract: earlier samples are written, then the error returns.
            let mut actual = [0xa5u8; 300];
            let mut index = 0usize;
            let result = sample_bilinear_clamp_luma(&rows, size, &mut actual, || {
                index += 1;
                Ok(if index == 290 {
                    SamplePoint {
                        x: f32::NAN,
                        y: 0.0,
                    }
                } else {
                    points[index]
                })
            });
            assert!(result.is_err());
            assert_eq!(actual[..256], expected[1..257]);
            assert_eq!(actual[256..289], expected[257..290]);
            let mut actual = [0xa5u8; 10];
            let mut index = 0usize;
            let result = sample_bilinear_clamp_luma(&rows, size, &mut actual, || {
                index += 1;
                if index == 7 {
                    return Err(EidosError::InvalidFrameDescriptor { reason: "stop" });
                }
                Ok(points[index])
            });
            assert!(result.is_err());
            assert_eq!(actual[..6], expected[1..7]);
            assert_eq!(actual[6..], [0xa5; 4]);
        }
    }
}

#[test]
fn clamp_bilinear_grids_match_per_point_samples_and_report_the_lanes() {
    crate::accel::conform_all(
        &[
            (
                "eidos.sampling.sample_grid",
                daedalus_accel::Backend::Neon32,
            ),
            ("eidos.sampling.sample_grid", daedalus_accel::Backend::Rvv),
            (
                "eidos.sampling.sample_grid",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.sampling.sample_grid",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.sampling.sample_grid",
                daedalus_accel::Backend::X86Sse2,
            ),
            (
                "eidos.sampling.sample_grid_direct",
                daedalus_accel::Backend::Neon32,
            ),
            (
                "eidos.sampling.sample_grid_direct",
                daedalus_accel::Backend::Rvv,
            ),
            (
                "eidos.sampling.sample_grid_direct",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.sampling.sample_grid_direct",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.sampling.sample_grid_direct",
                daedalus_accel::Backend::X86Sse2,
            ),
        ],
        || {
            use eidos_core::{CvBackendKind, CvInstrumentedOp, CvMetricsLevel};
            let frame = noise_luma_frame(37, 23, 0);
            let source = luma_source(&frame, LumaPolicy::PreferNative).expect("luma");
            let rows = source.rows().expect("rows");
            let size = SampleSize {
                width: 37,
                height: 23,
            };
            let grid = GridSampler {
                origin: SamplePoint { x: -2.3, y: 1.7 },
                step_x: 1.37,
                step_y: 0.61,
                cells_x: 33,
                cells_y: 41,
            };
            let mut expected = vec![0u8; grid.cells_x * grid.cells_y];
            for y in 0..grid.cells_y {
                for x in 0..grid.cells_x {
                    expected[y * grid.cells_x + x] = sample_luma_bilinear(
                        BorderMode::Clamp,
                        &rows,
                        size.width,
                        size.height,
                        grid.origin.x + (x as f32 + 0.5) * grid.step_x,
                        grid.origin.y + (y as f32 + 0.5) * grid.step_y,
                    )
                    .expect("point");
                }
            }
            let mut sampler = LumaGridSampler::new().with_metrics_level(CvMetricsLevel::Summary);
            let mut actual = vec![0u8; expected.len()];
            sampler
                .sample_centers(
                    BorderMode::Clamp,
                    source,
                    grid,
                    InterpolationKernel::Bilinear,
                    &mut actual,
                )
                .expect("grid");
            assert_eq!(actual, expected);
            let lanes = luma_sampling_lanes_backend();
            assert_eq!(sampler.metrics().selected_backend, lanes);

            let points = sample_grid_cell_centers(grid).expect("points");
            sampler
                .sample_points_bilinear(BorderMode::Clamp, source, &points, &mut actual)
                .expect("points");
            assert_eq!(actual, expected);
            assert_eq!(sampler.metrics().selected_backend, lanes);

            // The homography grid samples the stepper's points on the lanes; the
            // same pixels behind a padded stride take the per-point route.
            let homography = [[1.0, 0.02, 0.25], [0.01, 1.0, 0.5], [0.0002, 0.0001, 1.0]];
            let padded = noise_luma_frame(37, 23, 5);
            let padded_source =
                luma_source(&padded, LumaPolicy::PreferNative).expect("padded luma");
            let mut scalar = vec![0u8; expected.len()];
            sampler
                .sample_homography_centers(
                    BorderMode::Clamp,
                    padded_source,
                    homography,
                    grid,
                    InterpolationKernel::Bilinear,
                    &mut scalar,
                )
                .expect("padded homography");
            assert_eq!(sampler.metrics().selected_backend, CvBackendKind::Scalar);
            sampler
                .sample_homography_centers(
                    BorderMode::Clamp,
                    source,
                    homography,
                    grid,
                    InterpolationKernel::Bilinear,
                    &mut actual,
                )
                .expect("clamp homography");
            assert_eq!(actual, scalar);
            assert_eq!(sampler.metrics().selected_backend, lanes);
            // Mirror borders keep the scalar route.
            sampler
                .sample_homography_centers(
                    BorderMode::Mirror,
                    source,
                    homography,
                    grid,
                    InterpolationKernel::Bilinear,
                    &mut actual,
                )
                .expect("mirror homography");
            assert_eq!(sampler.metrics().selected_backend, CvBackendKind::Scalar);
        },
    );
}

/// Clamp bilinear grid samples on the lanes (a tight plane) against the
/// per-point route (the same pixels behind a padded stride), at the
/// support-matrix grid of 32x32 points over 320x240; the minimum of each is
/// printed. `cargo test --release -- --ignored --nocapture`.
#[test]
#[ignore = "timing"]
#[allow(clippy::print_stdout, reason = "the timing report")]
fn time_clamp_bilinear_grid_lanes_against_the_point_route() {
    let grid = GridSampler {
        origin: SamplePoint { x: 0.0, y: 0.0 },
        step_x: 10.0,
        step_y: 7.5,
        cells_x: 32,
        cells_y: 32,
    };
    let size = SampleSize {
        width: 320,
        height: 240,
    };
    let frames = [noise_luma_frame(320, 240, 0), noise_luma_frame(320, 240, 5)];
    let mut dst = vec![0u8; 32 * 32];
    let mut best = [u128::MAX; 2];
    for _ in 0..2000 {
        for (route, best) in best.iter_mut().enumerate() {
            let rows = luma_source(&frames[route], LumaPolicy::PreferNative)
                .expect("luma")
                .rows()
                .expect("rows");
            let start = std::time::Instant::now();
            sample_grid_luma_centers_into(
                BorderMode::Clamp,
                &rows,
                size,
                grid,
                InterpolationKernel::Bilinear,
                &mut dst,
            )
            .expect("grid");
            *best = (*best).min(start.elapsed().as_nanos());
        }
    }
    println!("grid ns: lanes {} points {}", best[0], best[1]);
}

/// Homography grids, bilinear and clamped, over grids of every lane tail and
/// odd sources: the lanes (a tight plane) against the per-point route (the
/// same pixels behind a padded stride).
#[test]
fn clamp_bilinear_homography_grids_match_the_per_point_route_at_every_tail() {
    crate::accel::conform_all(
        &[
            (
                "eidos.sampling.sample_homography_grid_direct",
                daedalus_accel::Backend::Neon32,
            ),
            (
                "eidos.sampling.sample_homography_grid_direct",
                daedalus_accel::Backend::Rvv,
            ),
            (
                "eidos.sampling.sample_homography_grid_direct",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.sampling.sample_homography_grid_direct",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.sampling.sample_homography_grid_direct",
                daedalus_accel::Backend::X86Sse2,
            ),
        ],
        || {
            use eidos_core::CvMetricsLevel;
            let homographies = [
                [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                [[1.0, 0.02, 0.25], [0.01, 1.0, 0.5], [0.0002, 0.0001, 1.0]],
                [[0.7, -0.3, 4.5], [0.2, 1.3, -2.25], [-0.001, 0.0005, 1.0]],
            ];
            let mut sampler = LumaGridSampler::new().with_metrics_level(CvMetricsLevel::Summary);
            for (width, height) in [(1u32, 1u32), (2, 3), (7, 9), (33, 2), (70, 5)] {
                let tight = noise_luma_frame(width, height, 0);
                let padded = noise_luma_frame(width, height, 5);
                let tight = luma_source(&tight, LumaPolicy::PreferNative).expect("luma");
                let padded = luma_source(&padded, LumaPolicy::PreferNative).expect("padded luma");
                for cells_x in [1usize, 2, 7, 15, 16, 17, 31, 32, 33, 65] {
                    for cells_y in [1usize, 3] {
                        let grid = GridSampler {
                            origin: SamplePoint { x: -2.3, y: 1.7 },
                            step_x: 1.37,
                            step_y: 0.61,
                            cells_x,
                            cells_y,
                        };
                        for homography in homographies {
                            let mut expected = vec![0u8; cells_x * cells_y];
                            sampler
                                .sample_homography_centers(
                                    BorderMode::Clamp,
                                    padded,
                                    homography,
                                    grid,
                                    InterpolationKernel::Bilinear,
                                    &mut expected,
                                )
                                .expect("per-point homography");
                            let mut actual = vec![0xa5u8; expected.len()];
                            sampler
                                .sample_homography_centers(
                                    BorderMode::Clamp,
                                    tight,
                                    homography,
                                    grid,
                                    InterpolationKernel::Bilinear,
                                    &mut actual,
                                )
                                .expect("lane homography");
                            assert_eq!(
                                actual, expected,
                                "{width}x{height} cells {cells_x}x{cells_y} {homography:?}"
                            );
                        }
                    }
                }
            }
        },
    );
}
