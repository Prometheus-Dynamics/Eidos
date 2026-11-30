use super::*;

#[test]
fn invert_mask_mutates_visible_rows_only() {
    let mut mask = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .stride_padding(2)
    .pattern(FixturePattern::HorizontalGradient)
    .build_mask()
    .expect("mask");

    InvertMask::new()
        .apply(InvertMaskArgs { mask: &mut mask })
        .expect("invert");

    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..4], &[255, 254, 253, 252]);
    assert_eq!(&plane.data()[4..6], &[0xA5, 0xA5]);
    assert_eq!(&plane.data()[6..10], &[255, 254, 253, 252]);
    assert_eq!(&plane.data()[10..12], &[0xA5, 0xA5]);
}

#[test]
fn otsu_thresholds_bimodal_luma() {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .pattern(FixturePattern::Checkerboard {
        tile: 2,
        low: 0,
        high: 255,
    })
    .build()
    .expect("frame");
    let mut mask = FrameFixture::new(FixtureSize {
        width: 4,
        height: 2,
    })
    .stride_padding(1)
    .build_mask()
    .expect("mask");

    let level = OtsuThreshold::new()
        .apply(OtsuThresholdArgs {
            src: (&frame).into(),
            dst: &mut mask,
        })
        .expect("otsu");

    assert_eq!(level, 1);
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    assert_eq!(&plane.data()[0..4], &[0, 0, 255, 255]);
    assert_eq!(&plane.data()[4..5], &[0xA5]);
    assert_eq!(&plane.data()[5..9], &[0, 0, 255, 255]);
    assert_eq!(&plane.data()[9..10], &[0xA5]);
}

#[test]
fn otsu_tracks_histogram_and_can_allocate_output() {
    let frame = FrameFixture::new(FixtureSize {
        width: 4,
        height: 1,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("frame");
    let mut otsu = OtsuThreshold::new();

    let (mask, level) = otsu.apply_to_new(&frame, 55).expect("otsu");

    assert_eq!(mask.as_frame().descriptor().timestamp, 55);
    assert!(level > 0);
    assert_eq!(otsu.histogram().iter().sum::<u32>(), 4);
    assert_eq!(
        otsu.scratch_capacity_bytes(),
        core::mem::size_of::<[u32; 256]>()
    );
}

fn reference_global_threshold(
    frame: &FrameLease,
    level_for_histogram: fn(&[u32; 256]) -> u8,
) -> ([u32; 256], u8, Vec<u8>) {
    let rows = eidos_frame::luma_source(frame, eidos_frame::LumaPolicy::PreferNative)
        .expect("luma source")
        .rows()
        .expect("luma rows");
    let mut histogram = [0u32; 256];
    let mut luma = Vec::with_capacity(rows.width() * rows.len());
    for y in 0..rows.len() {
        let row = rows.row(y).expect("reference row");
        for x in 0..rows.width() {
            let value = row.value(x).expect("reference luma");
            histogram[usize::from(value)] = histogram[usize::from(value)].saturating_add(1);
            luma.push(value);
        }
    }
    let level = level_for_histogram(&histogram);
    let mask = luma
        .into_iter()
        .map(|value| 0u8.wrapping_sub((value >= level) as u8))
        .collect();
    (histogram, level, mask)
}

fn reference_triangle_level(histogram: &[u32; 256]) -> u8 {
    let Some(min) = histogram.iter().position(|count| *count != 0) else {
        return 0;
    };
    let max = histogram
        .iter()
        .rposition(|count| *count != 0)
        .unwrap_or(min);
    if min == max {
        return min as u8;
    }
    let peak = histogram[min..=max]
        .iter()
        .enumerate()
        .max_by_key(|(_, count)| *count)
        .map(|(offset, _)| min + offset)
        .unwrap_or(min);
    let (left, right) = if peak - min < max - peak {
        (max, min)
    } else {
        (min, max)
    };
    let x0 = left as f64;
    let y0 = histogram[left] as f64;
    let x1 = right as f64;
    let y1 = histogram[right] as f64;
    let dx = x1 - x0;
    let dy = y1 - y0;
    let denom = (dx * dx + dy * dy).sqrt().max(f64::EPSILON);
    let start = left.min(right);
    let end = left.max(right);
    let mut best = peak;
    let mut best_distance = -1.0;
    for (x, &bucket) in histogram.iter().enumerate().take(end + 1).skip(start) {
        let y = bucket as f64;
        let distance = (dy * x as f64 - dx * y + x1 * y0 - y1 * x0).abs() / denom;
        if distance > best_distance {
            best_distance = distance;
            best = x;
        }
    }
    best as u8
}

fn for_each_global_threshold_fixture(
    mut apply: impl FnMut(FixtureFormat, FixtureSize, usize, FrameLease),
) {
    let formats = [
        FixtureFormat::R8,
        FixtureFormat::Grey,
        FixtureFormat::Nv12,
        FixtureFormat::Yuyv,
        FixtureFormat::Rgb3,
        FixtureFormat::Rgb3FourCc,
        FixtureFormat::Bgr3,
        FixtureFormat::Bg24,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
    ];
    for format in formats {
        for width in 1..=19u32 {
            if format == FixtureFormat::Nv12 && !width.is_multiple_of(2) {
                continue;
            }
            for padding in [0usize, 1, 7] {
                let size = FixtureSize {
                    width,
                    height: if format == FixtureFormat::Nv12 { 4 } else { 3 },
                };
                let frame = FrameFixture::new(size)
                    .format(format)
                    .stride_padding(padding)
                    .pattern(FixturePattern::DeterministicNoise {
                        seed: 0x915d_27b3 ^ width ^ padding as u32,
                        low: 0,
                        high: 255,
                    })
                    .build()
                    .expect("source");
                apply(format, size, padding, frame);
            }
        }
    }
}

fn assert_global_threshold_mask(
    mask: &MaskFrame,
    expected: &[u8],
    format: FixtureFormat,
    size: FixtureSize,
    source_padding: usize,
) {
    let plane = mask.as_frame().planes().pop().expect("mask plane");
    let stride = plane.stride();
    for y in 0..size.height as usize {
        let start = y * stride;
        let expected_start = y * size.width as usize;
        assert_eq!(
            &plane.data()[start..start + size.width as usize],
            &expected[expected_start..expected_start + size.width as usize],
            "mask {format:?} row={y} width={} padding={source_padding}",
            size.width
        );
        assert_eq!(
            &plane.data()[start + size.width as usize..start + stride],
            &[0xA5; 5],
            "padding {format:?} row={y} width={} padding={source_padding}",
            size.width
        );
    }
}

fn reference_otsu_level(histogram: &[u32; 256]) -> u8 {
    let total: u64 = histogram.iter().map(|&count| u64::from(count)).sum();
    if total == 0 {
        return 0;
    }
    let sum_total: u64 = histogram
        .iter()
        .enumerate()
        .map(|(value, &count)| value as u64 * u64::from(count))
        .sum();
    let mut background_weight = 0u64;
    let mut background_sum = 0u64;
    let mut best_level = 0u8;
    let mut best_between = 0f64;
    for (value, &count) in histogram.iter().enumerate() {
        background_weight += u64::from(count);
        if background_weight == 0 {
            continue;
        }
        let foreground_weight = total - background_weight;
        if foreground_weight == 0 {
            break;
        }
        background_sum += value as u64 * u64::from(count);
        let background_mean = background_sum as f64 / background_weight as f64;
        let foreground_mean = (sum_total - background_sum) as f64 / foreground_weight as f64;
        let delta = background_mean - foreground_mean;
        let between = background_weight as f64 * foreground_weight as f64 * delta * delta;
        if between > best_between {
            best_between = between;
            best_level = value as u8;
        }
    }
    best_level.saturating_add(1)
}

#[test]
fn otsu_matches_scalar_oracle_for_every_layout_tail_and_stride() {
    for_each_global_threshold_fixture(|format, size, padding, frame| {
        let (expected_histogram, expected_level, expected_mask) =
            reference_global_threshold(&frame, reference_otsu_level);
        let mut mask = FrameFixture::new(size)
            .stride_padding(5)
            .build_mask()
            .expect("mask");
        let mut otsu = OtsuThreshold::new();
        let level = otsu
            .apply(OtsuThresholdArgs {
                src: (&frame).into(),
                dst: &mut mask,
            })
            .expect("Otsu");

        assert_eq!(
            level, expected_level,
            "level {format:?} width={}",
            size.width
        );
        assert_eq!(
            otsu.histogram(),
            &expected_histogram,
            "histogram {format:?} width={} padding={padding}",
            size.width
        );
        assert_global_threshold_mask(&mask, &expected_mask, format, size, padding);
    });
}

#[test]
fn triangle_matches_scalar_oracle_for_every_layout_tail_and_stride() {
    for_each_global_threshold_fixture(|format, size, padding, frame| {
        let (expected_histogram, expected_level, expected_mask) =
            reference_global_threshold(&frame, reference_triangle_level);
        let mut mask = FrameFixture::new(size)
            .stride_padding(5)
            .build_mask()
            .expect("mask");
        let mut triangle = TriangleThreshold::new();
        let level = triangle
            .apply(OtsuThresholdArgs {
                src: (&frame).into(),
                dst: &mut mask,
            })
            .expect("Triangle");

        assert_eq!(
            level, expected_level,
            "level {format:?} width={}",
            size.width
        );
        assert_eq!(
            triangle.histogram(),
            &expected_histogram,
            "histogram {format:?} width={} padding={padding}",
            size.width
        );
        assert_global_threshold_mask(&mask, &expected_mask, format, size, padding);
    });
}

#[test]
fn otsu_histogram_covers_every_u8_bucket_across_lane_boundaries() {
    let size = FixtureSize {
        width: 256,
        height: 2,
    };
    let mut frame = FrameFixture::new(size)
        .format(FixtureFormat::R8)
        .stride_padding(3)
        .pattern(FixturePattern::Zero)
        .build()
        .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data().iter_mut().enumerate() {
                *value = if y == 0 { x as u8 } else { (255 - x) as u8 };
            }
        });
    let mut mask = FrameFixture::new(size)
        .stride_padding(7)
        .build_mask()
        .expect("mask");
    let mut otsu = OtsuThreshold::new();
    otsu.apply(OtsuThresholdArgs {
        src: (&frame).into(),
        dst: &mut mask,
    })
    .expect("Otsu");
    assert_eq!(otsu.histogram(), &[2; 256]);
}

#[test]
fn histogram_thresholds_one_column_native_preserve_padding() {
    for (name, values, expected, threshold) in [
        ("otsu", [0, 0, 255, 255, 255], [0, 0, 255, 255, 255], "otsu"),
        (
            "triangle",
            [20, 20, 20, 20, 220],
            [0, 0, 0, 0, 255],
            "triangle",
        ),
    ] {
        let height = values.len();
        let mut frame = FrameFixture::new(FixtureSize {
            width: 1,
            height: height as u32,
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
        let mut mask = FrameFixture::new(FixtureSize {
            width: 1,
            height: height as u32,
        })
        .stride_padding(2)
        .build_mask()
        .expect("mask");

        let level = match threshold {
            "otsu" => OtsuThreshold::new()
                .apply(OtsuThresholdArgs {
                    src: (&frame).into(),
                    dst: &mut mask,
                })
                .expect("otsu"),
            "triangle" => TriangleThreshold::new()
                .apply(OtsuThresholdArgs {
                    src: (&frame).into(),
                    dst: &mut mask,
                })
                .expect("triangle"),
            _ => unreachable!(),
        };

        assert!(level > 0, "{name} level");
        let plane = mask.as_frame().planes().pop().expect("mask plane");
        let stride = plane.stride();
        for (y, &expected_value) in expected.iter().enumerate().take(height) {
            assert_eq!(plane.data()[y * stride], expected_value, "{name} row {y}");
            assert_eq!(
                &plane.data()[y * stride + 1..y * stride + stride],
                &[0xA5; 2],
                "{name} row {y} padding"
            );
        }
    }
}

#[test]
fn triangle_threshold_handles_skewed_histogram() {
    let mut frame = FrameFixture::new(FixtureSize {
        width: 8,
        height: 1,
    })
    .pattern(FixturePattern::Solid(20))
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|_, mut row| {
            row.data()[6] = 220;
            row.data()[7] = 220;
        });
    let mut mask = FrameFixture::new(FixtureSize {
        width: 8,
        height: 1,
    })
    .build_mask()
    .expect("mask");

    let mut triangle = TriangleThreshold::new();
    let level = triangle
        .apply(OtsuThresholdArgs {
            src: (&frame).into(),
            dst: &mut mask,
        })
        .expect("triangle");

    assert!(level >= 20);
    assert_eq!(
        triangle.scratch_capacity_bytes(),
        core::mem::size_of::<[u32; 256]>()
    );
    assert_eq!(
        mask.as_frame().planes().pop().unwrap().data(),
        &[0, 0, 0, 0, 0, 0, 255, 255]
    );
}

#[test]
fn histogram_thresholds_keep_fixed_scratch_capacity_across_frames() {
    let first = FrameFixture::new(FixtureSize {
        width: 8,
        height: 1,
    })
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("first");
    let second = FrameFixture::new(FixtureSize {
        width: 8,
        height: 1,
    })
    .pattern(FixturePattern::Solid(17))
    .build()
    .expect("second");
    let mut mask = FrameFixture::new(FixtureSize {
        width: 8,
        height: 1,
    })
    .build_mask()
    .expect("mask");
    let fixed_capacity = core::mem::size_of::<[u32; 256]>();
    let mut otsu = OtsuThreshold::new();
    let mut triangle = TriangleThreshold::new();

    otsu.apply(OtsuThresholdArgs {
        src: (&first).into(),
        dst: &mut mask,
    })
    .expect("otsu first");
    assert_eq!(otsu.scratch_capacity_bytes(), fixed_capacity);
    otsu.apply(OtsuThresholdArgs {
        src: (&second).into(),
        dst: &mut mask,
    })
    .expect("otsu second");
    assert_eq!(otsu.scratch_capacity_bytes(), fixed_capacity);

    triangle
        .apply(OtsuThresholdArgs {
            src: (&first).into(),
            dst: &mut mask,
        })
        .expect("triangle first");
    assert_eq!(triangle.scratch_capacity_bytes(), fixed_capacity);
    triangle
        .apply(OtsuThresholdArgs {
            src: (&second).into(),
            dst: &mut mask,
        })
        .expect("triangle second");
    assert_eq!(triangle.scratch_capacity_bytes(), fixed_capacity);
}

#[test]
fn adaptive_thresholds_retain_local_scratch_across_frame_sizes() {
    let large = FrameFixture::new(FixtureSize {
        width: 13,
        height: 7,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("large");
    let small = FrameFixture::new(FixtureSize {
        width: 5,
        height: 3,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::Solid(64))
    .build()
    .expect("small");
    let mut large_mask = FrameFixture::new(FixtureSize {
        width: 13,
        height: 7,
    })
    .build_mask()
    .expect("large mask");
    let mut small_mask = FrameFixture::new(FixtureSize {
        width: 5,
        height: 3,
    })
    .build_mask()
    .expect("small mask");

    let mut mean = AdaptiveMeanThreshold::new(AdaptiveThresholdConfig {
        radius: 3,
        offset: 2,
    });
    mean.apply(ThresholdArgs {
        src: (&large).into(),
        dst: &mut large_mask,
    })
    .expect("mean large");
    let mean_capacity = mean.scratch_diagnostics().capacity_bytes;
    assert!(mean_capacity > 0);
    mean.apply(ThresholdArgs {
        src: (&small).into(),
        dst: &mut small_mask,
    })
    .expect("mean small");
    assert_eq!(mean.scratch_diagnostics().capacity_bytes, mean_capacity);

    let mut gaussian = AdaptiveGaussianThreshold::new(AdaptiveThresholdConfig {
        radius: 3,
        offset: 2,
    });
    gaussian
        .apply(ThresholdArgs {
            src: (&large).into(),
            dst: &mut large_mask,
        })
        .expect("gaussian large");
    let gaussian_capacity = gaussian.scratch_diagnostics().capacity_bytes;
    assert!(gaussian_capacity > 0);
    gaussian
        .apply(ThresholdArgs {
            src: (&small).into(),
            dst: &mut small_mask,
        })
        .expect("gaussian small");
    assert_eq!(
        gaussian.scratch_diagnostics().capacity_bytes,
        gaussian_capacity
    );
}
