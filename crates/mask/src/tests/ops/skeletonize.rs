use super::*;

#[test]
fn skeletonize_reduces_thick_component_to_centerline_without_touching_padding() {
    let mut src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .build_mask()
    .expect("src");
    src.as_frame_mut()
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if (1..=3).contains(&y) {
                row.data()[1..=3].fill(255);
            }
        });
    let mut dst = FrameFixture::new(FixtureSize {
        width: 5,
        height: 5,
    })
    .stride_padding(2)
    .build_mask()
    .expect("dst");

    Skeletonize::new()
        .apply(MorphologyArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("skeletonize");

    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[0..5], &[0, 0, 0, 0, 0]);
    assert_eq!(&plane.data()[5..7], &[0xA5, 0xA5]);
    assert_eq!(&plane.data()[7..12], &[0, 0, 0, 0, 0]);
    assert_eq!(&plane.data()[14..19], &[0, 0, 255, 0, 0]);
    assert_eq!(&plane.data()[21..26], &[0, 0, 0, 0, 0]);
    assert_eq!(&plane.data()[28..33], &[0, 0, 0, 0, 0]);
}

#[test]
fn iterative_skeletonize_full_rectangle_matches_final_erosion_skeleton() {
    let src = FrameFixture::new(FixtureSize {
        width: 6,
        height: 4,
    })
    .pattern(FixturePattern::Solid(255))
    .build_mask()
    .expect("src");
    let mut dst = FrameFixture::new(FixtureSize {
        width: 6,
        height: 4,
    })
    .stride_padding(1)
    .build_mask()
    .expect("dst");
    let mut skeletonize = Skeletonize::new();

    skeletonize
        .apply(MorphologyArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("skeletonize");

    assert_eq!(skeletonize.scratch_capacity_bytes(), 0);
    assert_eq!(
        visible_mask_bytes(&dst, 6, 4),
        vec![
            0, 0, 0, 0, 0, 0, //
            0, 255, 255, 255, 255, 0, //
            0, 255, 255, 255, 255, 0, //
            0, 0, 0, 0, 0, 0,
        ]
    );
}

#[test]
fn iterative_skeletonize_full_width_sparse_band_matches_centerline() {
    let width = 11usize;
    let height = 9usize;
    let mut source = vec![0; width * height];
    for y in 3..=5 {
        source[y * width..(y + 1) * width].fill(255);
    }
    let src = mask_frame(width as u32, height as u32, 0, &source);
    let mut dst = mask_frame(width as u32, height as u32, 2, &vec![0; width * height]);

    Skeletonize::new()
        .apply(MorphologyArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("skeletonize");

    let mut expected = vec![0; width * height];
    expected[4 * width + 1..4 * width + width - 1].fill(255);
    assert_eq!(visible_mask_bytes(&dst, width, height), expected);
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    let stride = plane.stride();
    for y in 0..height {
        assert_eq!(
            &plane.data()[y * stride + width..(y + 1) * stride],
            &[0xA5; 2],
            "row {y} padding"
        );
    }
}

#[test]
fn skeletonize_algorithm_modes_are_named_and_preserve_thin_crosses() {
    assert_eq!(
        SkeletonizeAlgorithm::IterativeMorphology.name(),
        "iterative binary morphology skeletonization"
    );
    assert_eq!(
        SkeletonizeAlgorithm::ZhangSuenThinning.name(),
        "Zhang-Suen binary thinning"
    );

    let source = [
        0, 0, 255, 0, 0, 0, 0, 255, 0, 0, 255, 255, 255, 255, 255, 0, 0, 255, 0, 0, 0, 0, 255, 0, 0,
    ];
    let src = mask_frame(5, 5, 1, &source);
    let mut dst = mask_frame(5, 5, 2, &[0; 25]);
    let mut skeletonize = Skeletonize::with_config(SkeletonizeConfig::zhang_suen());

    assert_eq!(
        skeletonize.algorithm(),
        SkeletonizeAlgorithm::ZhangSuenThinning
    );
    skeletonize
        .apply(MorphologyArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("Zhang-Suen skeletonize");

    assert_eq!(visible_mask_bytes(&dst, 5, 5), source);
    assert!(skeletonize.scratch_capacity_bytes() >= 25);
    let plane = dst.as_frame().planes().pop().expect("dst plane");
    assert_eq!(&plane.data()[5..7], &[0xA5, 0xA5]);

    let mut contiguous_dst = mask_frame(5, 5, 0, &[0; 25]);
    let mut contiguous_skeletonize = Skeletonize::with_config(SkeletonizeConfig::zhang_suen());
    contiguous_skeletonize
        .apply(MorphologyArgs {
            src: &src,
            dst: &mut contiguous_dst,
        })
        .expect("contiguous Zhang-Suen skeletonize");
    assert_eq!(visible_mask_bytes(&contiguous_dst, 5, 5), source);
    assert_eq!(contiguous_skeletonize.zhang_suen_current.capacity(), 0);
    assert!(contiguous_skeletonize.scratch_capacity_bytes() < 1024);

    let thick_source = [
        0, 0, 0, 0, 0, //
        0, 255, 255, 255, 0, //
        0, 255, 255, 255, 0, //
        0, 255, 255, 255, 0, //
        0, 0, 0, 0, 0,
    ];
    let thick_src = mask_frame(5, 5, 0, &thick_source);
    let mut thick_dst = mask_frame(5, 5, 0, &[0; 25]);
    let mut metrics_skeletonize = Skeletonize::with_config(SkeletonizeConfig::zhang_suen())
        .with_metrics_level(CvMetricsLevel::Summary);
    metrics_skeletonize
        .apply(MorphologyArgs {
            src: &thick_src,
            dst: &mut thick_dst,
        })
        .expect("metrics Zhang-Suen skeletonize");
    assert!(metrics_skeletonize.metrics().counters.iterations > 0);
    assert!(metrics_skeletonize.metrics().counters.active_pixels > 0);
    assert!(metrics_skeletonize.metrics().counters.changed_pixels > 0);
    assert_eq!(
        metrics_skeletonize
            .metrics()
            .counters
            .scratch_high_water_bytes,
        metrics_skeletonize.scratch_capacity_bytes()
    );
}

fn zhang_suen_oracle(source: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut current = source
        .iter()
        .map(|value| u8::from(*value != 0))
        .collect::<Vec<_>>();
    if width < 3 || height < 3 {
        return current
            .into_iter()
            .map(|value| if value != 0 { 255 } else { 0 })
            .collect();
    }

    loop {
        let mut changed = false;
        for second in [false, true] {
            let mut marks = Vec::new();
            for y in 1..height - 1 {
                for x in 1..width - 1 {
                    let index = y * width + x;
                    if current[index] == 0 {
                        continue;
                    }
                    let p2 = current[index - width];
                    let p3 = current[index - width + 1];
                    let p4 = current[index + 1];
                    let p5 = current[index + width + 1];
                    let p6 = current[index + width];
                    let p7 = current[index + width - 1];
                    let p8 = current[index - 1];
                    let p9 = current[index - width - 1];
                    let neighbors = p2 + p3 + p4 + p5 + p6 + p7 + p8 + p9;
                    if !(2..=6).contains(&neighbors) {
                        continue;
                    }
                    let transitions = u8::from(p2 == 0 && p3 != 0)
                        + u8::from(p3 == 0 && p4 != 0)
                        + u8::from(p4 == 0 && p5 != 0)
                        + u8::from(p5 == 0 && p6 != 0)
                        + u8::from(p6 == 0 && p7 != 0)
                        + u8::from(p7 == 0 && p8 != 0)
                        + u8::from(p8 == 0 && p9 != 0)
                        + u8::from(p9 == 0 && p2 != 0);
                    if transitions != 1 {
                        continue;
                    }
                    let should_delete = if second {
                        p2 * p4 * p8 == 0 && p2 * p6 * p8 == 0
                    } else {
                        p2 * p4 * p6 == 0 && p4 * p6 * p8 == 0
                    };
                    if should_delete {
                        marks.push(index);
                    }
                }
            }
            changed |= !marks.is_empty();
            for index in marks {
                current[index] = 0;
            }
        }
        if !changed {
            break;
        }
    }

    current
        .into_iter()
        .map(|value| if value != 0 { 255 } else { 0 })
        .collect()
}

#[test]
fn zhang_suen_matches_oracle_on_topology_fixtures() {
    let mut thin_line = vec![0; 49];
    for x in 1..=5 {
        thin_line[3 * 7 + x] = 255;
    }

    let mut ring = vec![0; 49];
    for x in 1..=5 {
        ring[7 + x] = 255;
        ring[5 * 7 + x] = 255;
    }
    for y in 1..=5 {
        ring[y * 7 + 1] = 255;
        ring[y * 7 + 5] = 255;
    }

    let mut dense_block = vec![0; 49];
    for y in 1..=5 {
        for x in 1..=5 {
            dense_block[y * 7 + x] = 255;
        }
    }

    let mut diagonal_chain = vec![0; 49];
    for i in 1..=5 {
        diagonal_chain[i * 7 + i] = 255;
    }

    let mut checkerboard = vec![0; 49];
    for y in 1..=5 {
        for x in 1..=5 {
            if (x + y) % 2 == 0 {
                checkerboard[y * 7 + x] = 255;
            }
        }
    }

    let noisy_random = vec![
        0, 0, 0, 0, 0, 0, 0, 0, //
        0, 255, 255, 0, 255, 0, 255, 0, //
        0, 255, 0, 255, 255, 255, 0, 0, //
        0, 0, 255, 255, 0, 255, 255, 0, //
        0, 255, 255, 0, 255, 0, 255, 0, //
        0, 0, 255, 255, 255, 255, 0, 0, //
        0, 0, 0, 0, 0, 0, 0, 0,
    ];

    for (name, width, height, source) in [
        ("thin line", 7usize, 7usize, thin_line),
        ("ring", 7, 7, ring),
        ("dense block", 7, 7, dense_block),
        ("diagonal chain", 7, 7, diagonal_chain),
        ("checkerboard", 7, 7, checkerboard),
        ("noisy random", 8, 7, noisy_random),
    ] {
        let src = mask_frame(width as u32, height as u32, 0, &source);
        let mut dst = mask_frame(width as u32, height as u32, 1, &vec![0; width * height]);
        let mut skeletonize = Skeletonize::with_config(SkeletonizeConfig::zhang_suen());

        skeletonize
            .apply(MorphologyArgs {
                src: &src,
                dst: &mut dst,
            })
            .expect("Zhang-Suen skeletonize");

        assert_eq!(
            visible_mask_bytes(&dst, width, height),
            zhang_suen_oracle(&source, width, height),
            "{name}"
        );
    }
}

#[test]
fn zhang_suen_asymmetric_fixture_is_stride_independent() {
    let width = 7usize;
    let height = 6usize;
    let source = [
        0, 0, 255, 255, 0, 0, 0, //
        0, 255, 255, 255, 255, 0, 0, //
        0, 0, 255, 255, 255, 255, 0, //
        0, 255, 255, 255, 0, 255, 0, //
        0, 0, 255, 255, 255, 0, 0, //
        0, 0, 0, 255, 0, 0, 0,
    ];

    let tight_src = mask_frame(width as u32, height as u32, 0, &source);
    let padded_src = mask_frame(width as u32, height as u32, 3, &source);
    let mut tight_dst = mask_frame(width as u32, height as u32, 0, &[0; 42]);
    let mut padded_dst = mask_frame(width as u32, height as u32, 5, &[255; 42]);

    Skeletonize::with_config(SkeletonizeConfig::zhang_suen())
        .apply(MorphologyArgs {
            src: &tight_src,
            dst: &mut tight_dst,
        })
        .expect("tight Zhang-Suen skeletonize");
    Skeletonize::with_config(SkeletonizeConfig::zhang_suen())
        .apply(MorphologyArgs {
            src: &padded_src,
            dst: &mut padded_dst,
        })
        .expect("padded Zhang-Suen skeletonize");

    let expected = zhang_suen_oracle(&source, width, height);
    assert_eq!(visible_mask_bytes(&tight_dst, width, height), expected);
    assert_eq!(visible_mask_bytes(&padded_dst, width, height), expected);
}

#[test]
fn iterative_skeletonize_reuses_work_masks_between_frames() {
    let source = [
        0, 0, 0, 0, 0, 0, 255, 255, 255, 0, 0, 255, 255, 255, 0, 0, 255, 255, 255, 0, 0, 0, 0, 0, 0,
    ];
    let src = mask_frame(5, 5, 0, &source);
    let mut dst = mask_frame(5, 5, 0, &[0; 25]);
    let mut skeletonize = Skeletonize::new();

    skeletonize
        .apply(MorphologyArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("first skeletonize");
    let first_capacity = skeletonize.scratch_capacity_bytes();

    skeletonize
        .apply(MorphologyArgs {
            src: &src,
            dst: &mut dst,
        })
        .expect("second skeletonize");

    assert_eq!(skeletonize.scratch_capacity_bytes(), first_capacity);
}

/// Random blobs wide enough for full registers, padded or not, match the
/// oracle on the vector delete masks too.
#[test]
fn zhang_suen_matches_oracle_on_wide_random_blobs() {
    let mut state = 0x2545_f491u32;
    for (width, height, padding) in [(97usize, 83usize, 0usize), (300, 41, 3), (33, 70, 1)] {
        for density in [3u32, 5, 7] {
            let source: Vec<u8> = (0..width * height)
                .map(|i| {
                    state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    let (x, y) = (i % width, i / width);
                    // Thick bands with noise, so thinning runs many rounds.
                    let band = (x / 9 + y / 7) % 3 != 0;
                    if band && (state >> 28) < density + 8 {
                        255
                    } else {
                        0
                    }
                })
                .collect();
            let src = mask_frame(width as u32, height as u32, padding, &source);
            let mut dst = mask_frame(
                width as u32,
                height as u32,
                padding,
                &vec![0; width * height],
            );
            let mut skeletonize = Skeletonize::with_config(SkeletonizeConfig::zhang_suen());
            skeletonize
                .apply(MorphologyArgs {
                    src: &src,
                    dst: &mut dst,
                })
                .expect("Zhang-Suen skeletonize");
            assert_eq!(
                visible_mask_bytes(&dst, width, height),
                zhang_suen_oracle(&source, width, height),
                "{width}x{height} padding {padding} density {density}"
            );
        }
    }
}
