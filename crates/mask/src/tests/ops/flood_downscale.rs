use super::*;

#[test]
fn downscale_factor_two_averages_visible_blocks_without_padding() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 4,
    })
    .stride_padding(1)
    .build_mask()
    .expect("src");
    src.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for x in 0..4 {
                row.data()[x] = (y * 40 + x * 10) as u8;
            }
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 2,
        height: 2,
    })
    .stride_padding(1)
    .build_mask()
    .expect("dst");

    MaskDownscale::new(MaskDownscaleConfig { factor: 2 })
        .apply(MaskDownscaleArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("downscale");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..2], &[25, 45]);
    assert_eq!(plane.data()[2], 0xA5);
    assert_eq!(&plane.data()[3..5], &[105, 125]);
    assert_eq!(plane.data()[5], 0xA5);
}

#[test]
fn downscale_matches_block_average_oracles_for_factor_modes() {
    let source = [
        3, 17, 29, 43, 61, 71, 83, 97, 109, 127, 139, 149, 163, 181, 193, 211, 223, 227, 239, 251,
        5, 15, 25, 35, 45, 55, 65, 75, 85, 95, 105, 115, 125, 135, 145,
    ];
    let src = mask_frame(7, 5, 4, &source);

    for (factor, dst_width, dst_height) in [(2, 3, 2), (3, 2, 1)] {
        let mut dst = mask_frame(
            dst_width as u32,
            dst_height as u32,
            3,
            &vec![0; dst_width * dst_height],
        );
        MaskDownscale::new(MaskDownscaleConfig { factor })
            .apply(MaskDownscaleArgs {
                src: &src,
                dst: &mut dst,
            })
            .expect("downscale");

        assert_eq!(
            visible_mask_bytes(&dst, dst_width, dst_height),
            downscale_average_oracle(&source, 7, 5, factor as usize),
            "factor {factor}"
        );
    }
}

#[test]
fn downscale_preserves_padding_on_one_column_odd_factor_frames() {
    let source = [9, 30, 60, 90, 120];
    let src = mask_frame(1, 5, 3, &source);
    let mut dst = mask_frame(1, 1, 4, &[0xA5]);

    MaskDownscale::new(MaskDownscaleConfig { factor: 3 })
        .apply(MaskDownscaleArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("downscale one-column odd factor");

    assert_eq!(
        visible_mask_bytes(&dst, 1, 1),
        downscale_average_oracle(&source, 1, 5, 3)
    );
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[1..plane.stride()], &[0xA5; 4]);
}

#[test]
fn seeded_flood_fill_replaces_connected_seed_region_only() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 3,
    })
    .stride_padding(1)
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| match y {
            0 => row.data()[0..=1].fill(255),
            1 => {
                row.data()[1] = 255;
                row.data()[3] = 255;
            }
            _ => row.data()[3] = 255,
        });

    let mut flood = SeededFloodFill::new(SeededFloodFillConfig { fill: 0 });
    let filled = flood
        .apply(SeededFloodFillArgs {
            mask: &mut mask,
            seed_x: 1,
            seed_y: 0,
        })
        .expect("flood fill");

    assert_eq!(filled, 3);
    assert_eq!(flood.diagnostics().filled_pixels, 3);
    assert!(flood.diagnostics().queue_high_water > 0);
    assert_eq!(flood.scratch_diagnostics().named_regions, 1);
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..5], &[0, 0, 0, 0, 0]);
    assert_eq!(&plane.data()[5..6], &[0xA5]);
    assert_eq!(&plane.data()[6..11], &[0, 0, 0, 255, 0]);
    assert_eq!(&plane.data()[12..17], &[0, 0, 0, 255, 0]);
}

#[test]
fn seeded_flood_fill_can_fill_background_region() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .build_mask()
    .expect("mask");
    mask.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[2] = 255;
            if y == 1 {
                row.data()[0] = 255;
            }
        });

    let filled = SeededFloodFill::new(SeededFloodFillConfig { fill: 255 })
        .apply(SeededFloodFillArgs {
            mask: &mut mask,
            seed_x: 0,
            seed_y: 0,
        })
        .expect("flood fill");

    assert_eq!(filled, 5);
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(
        plane.data(),
        &[255, 255, 255, 0, 255, 255, 255, 0, 255, 255, 255, 0]
    );
}

#[test]
fn seeded_flood_fill_roi_limits_connected_region_to_window() {
    let source = [255; 15];
    let mut mask = mask_frame(5, 3, 1, &source);

    let mut flood = SeededFloodFill::new(SeededFloodFillConfig { fill: 0 });
    let filled = flood
        .apply_roi(SeededFloodFillRoiArgs {
            mask: &mut mask,
            seed_x: 2,
            seed_y: 1,
            roi: FrameRoi {
                x: 1,
                y: 1,
                width: 3,
                height: 1,
            },
        })
        .expect("roi flood fill");

    assert_eq!(filled, 3);
    assert_eq!(
        visible_mask_bytes(&mask, 5, 3),
        vec![
            255, 255, 255, 255, 255, 255, 0, 0, 0, 255, 255, 255, 255, 255, 255,
        ]
    );
    assert_eq!(flood.diagnostics().filled_pixels, 3);
}

#[test]
fn seeded_flood_fill_roi_rejects_seed_outside_window() {
    let source = [255; 9];
    let mut mask = mask_frame(3, 3, 0, &source);

    let result =
        SeededFloodFill::new(SeededFloodFillConfig { fill: 0 }).apply_roi(SeededFloodFillRoiArgs {
            mask: &mut mask,
            seed_x: 0,
            seed_y: 0,
            roi: FrameRoi {
                x: 1,
                y: 1,
                width: 1,
                height: 1,
            },
        });

    assert!(matches!(
        result,
        Err(EidosError::InvalidFrameDescriptor {
            reason: "flood fill seed is outside ROI bounds",
        })
    ));
}

#[test]
fn seeded_flood_fill_matches_full_mask_four_connected_oracle() {
    crate::accel::conform_scalar(&["eidos.mask.flood_fill_seeded"], || {
        let source = [
            255, 255, 0, 0, 255, 0, 0, 255, 0, 255, 255, 0, 255, 0, 0, 0, 255, 0, 255, 255, 0, 255,
            0, 0, 0, 255, 255, 255, 0, 255,
        ];
        let mut mask = mask_frame(6, 5, 2, &source);
        let (expected, expected_count) = seeded_flood_fill_oracle(&source, 6, 5, 4, 0, 0);

        let filled = SeededFloodFill::new(SeededFloodFillConfig { fill: 0 })
            .apply(SeededFloodFillArgs {
                mask: &mut mask,
                seed_x: 4,
                seed_y: 0,
            })
            .expect("flood fill");

        assert_eq!(filled, expected_count);
        assert_eq!(visible_mask_bytes(&mask, 6, 5), expected);

        let plane = mask.as_frame().planes().pop().expect("mask plane");
        assert_eq!(&plane.data()[6..8], &[0xA5, 0xA5]);
        assert_eq!(&plane.data()[38..40], &[0xA5, 0xA5]);
    });
}

#[test]
fn flood_fill_output_modes_write_fill_copy_and_mask_results() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .build_mask()
    .expect("src");
    src.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if y <= 1 {
                row.data()[0..=1].fill(255);
            }
            row.data()[3] = 255;
        });
    let mut fill = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .build_mask()
    .expect("fill");
    let mut copy = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .build_mask()
    .expect("copy");
    let mut mask = FrameFixture::new(FixtureSize {
        width: 4,
        height: 3,
    })
    .build_mask()
    .expect("mask");
    let mut flood = SeededFloodFill::new(SeededFloodFillConfig { fill: 0 });

    assert_eq!(
        flood
            .apply_output(
                FloodFillOutputMode::Fill { value: 0 },
                FloodFillOutputArgs {
                    src: &src,
                    dst: &mut fill,
                    seed_x: 0,
                    seed_y: 0,
                },
            )
            .expect("fill output"),
        4
    );
    flood
        .apply_output(
            FloodFillOutputMode::Copy,
            FloodFillOutputArgs {
                src: &src,
                dst: &mut copy,
                seed_x: 0,
                seed_y: 0,
            },
        )
        .expect("copy output");
    flood
        .apply_output(
            FloodFillOutputMode::Mask,
            FloodFillOutputArgs {
                src: &src,
                dst: &mut mask,
                seed_x: 0,
                seed_y: 0,
            },
        )
        .expect("mask output");

    assert_eq!(
        fill.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[0, 0, 0, 0]
    );
    assert_eq!(
        copy.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[255, 255, 0, 0]
    );
    assert_eq!(
        mask.as_frame()
            .visible_rows(0)
            .unwrap()
            .row(0)
            .unwrap()
            .data(),
        &[255, 255, 0, 0]
    );
}

#[test]
fn flood_fill_copy_paths_use_bitset_visited_scratch() {
    let width = 17u32;
    let height = 9u32;
    let mut src = FrameFixture::new(FixtureSize { width, height })
        .build_mask()
        .expect("src");
    src.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (2..=6).contains(&y) {
                row.data()[3..=13].fill(255);
            }
        });
    let mut dst = FrameFixture::new(FixtureSize { width, height })
        .build_mask()
        .expect("dst");
    let mut flood = SeededFloodFill::new(SeededFloodFillConfig { fill: 0 });

    let filled = flood
        .apply_output(
            FloodFillOutputMode::Copy,
            FloodFillOutputArgs {
                src: &src,
                dst: &mut dst,
                seed_x: 3,
                seed_y: 2,
            },
        )
        .expect("copy output");

    assert_eq!(filled, 55);
    assert_eq!(flood.diagnostics().filled_pixels, 55);
    assert_eq!(flood.diagnostics().queue_high_water, 5);
    let diagnostics = flood.scratch_diagnostics();
    let visited = diagnostics
        .named_region_details
        .iter()
        .find(|region| region.name == "seeded-flood-fill-output-visited-bitset")
        .expect("visited bitset region");
    assert_eq!(
        visited.live_bytes,
        (width as usize).div_ceil(8) * height as usize
    );
}

/// Native grey input, mask output, takes the luma span route; the filled set is the
/// 4-connected region of a breadth-first search.
#[test]
fn tolerance_luma_flood_fill_on_grey_frames_matches_a_breadth_first_search() {
    for (width, height, seed_x, seed_y) in [(23usize, 7usize, 11usize, 3usize), (67, 19, 30, 9)] {
        let frame = FrameFixture::new(FixtureSize {
            width: width as u32,
            height: height as u32,
        })
        .format(FixtureFormat::Grey)
        .deterministic_noise(width as u32 * 13, 100, 112)
        .build()
        .expect("frame");
        let rows = frame.visible_rows(0).unwrap();
        let luma: Vec<u8> = (0..height)
            .flat_map(|y| rows.row(y).unwrap().data()[..width].to_vec())
            .collect();
        let tolerance = 5u8;
        let seed = luma[seed_y * width + seed_x];
        let inside = |v: u8| v.abs_diff(seed) <= tolerance;
        let mut want = vec![0u8; width * height];
        let mut queue = vec![(seed_x, seed_y)];
        want[seed_y * width + seed_x] = seed;
        while let Some((x, y)) = queue.pop() {
            let mut visit = |nx: usize, ny: usize| {
                let at = ny * width + nx;
                if want[at] == 0 && inside(luma[at]) {
                    want[at] = luma[at];
                    queue.push((nx, ny));
                }
            };
            if x > 0 {
                visit(x - 1, y);
            }
            if x + 1 < width {
                visit(x + 1, y);
            }
            if y > 0 {
                visit(x, y - 1);
            }
            if y + 1 < height {
                visit(x, y + 1);
            }
        }
        for mode in [FloodFillOutputMode::Copy, FloodFillOutputMode::Mask] {
            let mut dst = FrameFixture::new(FixtureSize {
                width: width as u32,
                height: height as u32,
            })
            .build_mask()
            .expect("dst");
            let mut flood = ToleranceLumaFloodFill::new(LumaFloodFillConfig {
                tolerance,
                output: mode,
            });
            let filled = flood
                .apply(LumaFloodFillArgs {
                    src: (&frame).into(),
                    dst: &mut dst,
                    seed_x: seed_x as u32,
                    seed_y: seed_y as u32,
                })
                .expect("luma flood");
            assert_eq!(filled as usize, want.iter().filter(|&&v| v != 0).count());
            let out = dst.as_frame().visible_rows(0).unwrap();
            for y in 0..height {
                let row: Vec<u8> = want[y * width..(y + 1) * width]
                    .iter()
                    .map(|&v| match mode {
                        FloodFillOutputMode::Mask => u8::from(v != 0) * 255,
                        _ => v,
                    })
                    .collect();
                assert_eq!(&out.row(y).unwrap().data()[..width], &row[..], "row {y}");
            }
        }
    }
}

#[test]
fn tolerance_luma_flood_fill_uses_frame_luma_policy() {
    crate::accel::conform_scalar(&["eidos.mask.flood_fill_luma_tolerance"], || {
        let frame = FrameFixture::new(FixtureSize {
            width: 5,
            height: 1,
        })
        .pattern(FixturePattern::HorizontalGradient)
        .build()
        .expect("frame");
        let mut dst = FrameFixture::new(FixtureSize {
            width: 5,
            height: 1,
        })
        .build_mask()
        .expect("dst");
        let mut flood = ToleranceLumaFloodFill::new(LumaFloodFillConfig {
            tolerance: 1,
            output: FloodFillOutputMode::Copy,
        });

        let filled = flood
            .apply(LumaFloodFillArgs {
                src: (&frame).into(),
                dst: &mut dst,
                seed_x: 1,
                seed_y: 0,
            })
            .expect("luma flood");

        assert_eq!(filled, 3);
        assert_eq!(flood.diagnostics().filled_pixels, 3);
        assert_eq!(flood.diagnostics().queue_high_water, 1);
        assert_eq!(
            dst.as_frame()
                .visible_rows(0)
                .unwrap()
                .row(0)
                .unwrap()
                .data(),
            &[0, 1, 2, 0, 0]
        );
        for fourcc in [
            eidos_core::FourCc::RGGB,
            eidos_core::FourCc::BGGR,
            eidos_core::FourCc::GBRG,
            eidos_core::FourCc::GRBG,
        ] {
            assert_eq!(
                MaskLumaFormatPolicy::for_fourcc(fourcc),
                MaskLumaFormatPolicy::UnsupportedBayer,
                "{fourcc:?}"
            );
        }
        for fourcc in [
            eidos_core::FourCc::R16,
            eidos_core::FourCc::D32F,
            eidos_core::FourCc::RG48,
            eidos_core::FourCc::BG48,
        ] {
            assert_eq!(
                MaskLumaFormatPolicy::for_fourcc(fourcc),
                MaskLumaFormatPolicy::UnsupportedHighBitDepth,
                "{fourcc:?}"
            );
        }
        assert_eq!(
            MaskLumaFormatPolicy::for_fourcc(eidos_core::FourCc::BGR3),
            MaskLumaFormatPolicy::SupportedLumaAccess
        );
    });
}
