use super::*;

const SOURCE: SampleSize = SampleSize {
    width: 4,
    height: 3,
};

/// A cell at an origin next to `i32::MAX` saturates its offsets on every
/// mode and border instead of overflowing, like the Mean/Clamp route.
#[test]
pub(super) fn cell_and_patch_offsets_saturate_next_to_the_i32_ends() {
    let rows = luma_rows(FixturePattern::HorizontalGradient);
    let cell = SampleSize {
        width: 3,
        height: 3,
    };
    let modes = [
        CellSamplerMode::Mean,
        CellSamplerMode::Majority { threshold: 1 },
        CellSamplerMode::Min,
        CellSamplerMode::Max,
        CellSamplerMode::AdaptiveThreshold { offset: 0 },
    ];
    for origin in [
        PatchOrigin {
            x: i32::MAX - 1,
            y: i32::MIN,
        },
        PatchOrigin {
            x: i32::MIN,
            y: i32::MAX,
        },
    ] {
        for mode in modes {
            for border in [
                BorderMode::Clamp,
                BorderMode::Mirror,
                BorderMode::Constant(9),
            ] {
                let mut taps = Vec::new();
                for yy in 0..cell.height {
                    for xx in 0..cell.width {
                        taps.push(
                            sample_luma(
                                border,
                                &rows,
                                SOURCE.width,
                                SOURCE.height,
                                origin.x.saturating_add(xx as i32),
                                origin.y.saturating_add(yy as i32),
                            )
                            .unwrap(),
                        );
                    }
                }
                let got = sample_cell_luma(mode, border, &rows, SOURCE, origin, cell).unwrap();
                if mode == CellSamplerMode::Max {
                    assert_eq!(got, *taps.iter().max().unwrap());
                }
                if mode == CellSamplerMode::Min {
                    assert_eq!(got, *taps.iter().min().unwrap());
                }
            }
            assert!(sample_cell_luma(mode, BorderMode::Skip, &rows, SOURCE, origin, cell).is_err());
        }
    }

    let frame = FrameFixture::new(FixtureSize {
        width: 3,
        height: 2,
    })
    .format(FixtureFormat::Rgba)
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("frame");
    let color = packed_color_source(&frame)
        .expect("packed")
        .rows()
        .expect("rows");
    let source = SampleSize {
        width: 3,
        height: 2,
    };
    let mut dst = vec![PixelValue::rgba(0, 0, 0, 0); 9];
    fill_color_patch(
        BorderMode::Clamp,
        &color,
        source,
        PatchOrigin {
            x: i32::MAX - 1,
            y: i32::MIN,
        },
        cell,
        &mut dst,
    )
    .unwrap();
    let corner = sample_pixel_value(BorderMode::Clamp, &color, 3, 2, i32::MAX, i32::MIN).unwrap();
    assert!(dst.iter().all(|&value| value == corner));
}

/// A grid whose centres are not finite is refused by nearest sampling as by
/// bilinear, never sampled at tap 0 or a saturated tap.
#[test]
pub(super) fn nearest_grids_refuse_non_finite_centres_like_bilinear() {
    let rows = luma_rows(FixturePattern::HorizontalGradient);
    let grid = |x: f32, y: f32| GridSampler {
        origin: SamplePoint { x, y },
        step_x: 1.0,
        step_y: 1.0,
        cells_x: 2,
        cells_y: 2,
    };
    let identity = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for g in [
        grid(f32::NAN, 0.0),
        grid(0.0, f32::NAN),
        grid(f32::INFINITY, 0.0),
        grid(0.0, f32::NEG_INFINITY),
    ] {
        for interpolation in [InterpolationKernel::Nearest, InterpolationKernel::Bilinear] {
            let mut dst = [0u8; 4];
            assert!(
                sample_grid_luma_centers_into(
                    BorderMode::Clamp,
                    &rows,
                    SOURCE,
                    g,
                    interpolation,
                    &mut dst
                )
                .is_err(),
                "{interpolation:?} {g:?}"
            );
            assert!(
                sample_homography_grid_luma_centers_into(
                    BorderMode::Clamp,
                    &rows,
                    SOURCE,
                    identity,
                    g,
                    interpolation,
                    &mut dst
                )
                .is_err(),
                "homography {interpolation:?} {g:?}"
            );
        }
    }
    // A finite origin whose first centre overflows to infinity.
    let mut dst = [0u8; 4];
    let far = GridSampler {
        origin: SamplePoint { x: 3.0e38, y: 0.0 },
        step_x: 3.0e38,
        step_y: 1.0,
        cells_x: 2,
        cells_y: 2,
    };
    for interpolation in [InterpolationKernel::Nearest, InterpolationKernel::Bilinear] {
        assert!(
            sample_homography_grid_luma_centers_into(
                BorderMode::Clamp,
                &rows,
                SOURCE,
                identity,
                far,
                interpolation,
                &mut dst
            )
            .is_err(),
            "overflowed centre {interpolation:?}"
        );
    }
}
