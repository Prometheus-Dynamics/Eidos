use super::*;

#[test]
fn threshold_hysteresis_matches_one_hop_clamp_oracle_for_all_formats_and_dst_layouts() {
    let width = 18usize;
    let height = 8usize;
    let current_luma: Vec<u8> = (0..width * height)
        .map(|index| {
            let x = index % width;
            let y = index / width;
            match (x * 7 + y * 11) % 13 {
                0 | 8 => 40,
                1 | 2 | 5 | 9 => 20,
                _ => 0,
            }
        })
        .collect();
    let previous_luma = vec![0u8; current_luma.len()];
    let expected =
        threshold_hysteresis_oracle(&previous_luma, &current_luma, width, height, 16, 32);

    for input_format in [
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
    ] {
        let prev = luma_encoded_frame(input_format, width, height, 3, &previous_luma);
        let current = luma_encoded_frame(input_format, width, height, 5, &current_luma);
        let prev_before = snapshot_frame_planes(&prev);
        let current_before = snapshot_frame_planes(&current);

        for output_format in [FixtureFormat::R8, FixtureFormat::Grey] {
            for stride_padding in [0, 7] {
                let mut dst = MotionMask::from_frame_unchecked(
                    FrameFixture::new(FixtureSize {
                        width: width as u32,
                        height: height as u32,
                    })
                    .format(output_format)
                    .stride_padding(stride_padding)
                    .build()
                    .expect("threshold destination"),
                );
                let mut op = ThresholdDifference::new(ThresholdDifferenceConfig {
                    low: 16,
                    high: 32,
                    ..ThresholdDifferenceConfig::default()
                });

                op.apply(FrameDifferenceArgs {
                    prev: (&prev).into(),
                    current: (&current).into(),
                    dst: &mut dst,
                })
                .expect("threshold hysteresis");

                assert_eq!(
                    visible_luma_plane(dst.as_frame(), width, height),
                    expected,
                    "input={input_format:?}, output={output_format:?}, padding={stride_padding}"
                );
                let plane = dst.as_frame().planes().pop().expect("destination plane");
                for row in plane.data().chunks_exact(plane.stride()).take(height) {
                    assert!(row[width..].iter().all(|value| *value == 0xA5));
                }
                assert_eq!(snapshot_frame_planes(&prev), prev_before);
                assert_eq!(snapshot_frame_planes(&current), current_before);
            }
        }
    }
}

#[test]
fn threshold_hysteresis_tight_odd_height_uses_scalar_tail_row() {
    let width = 18usize;
    let height = 7usize;
    let previous_luma = vec![0u8; width * height];
    let current_luma: Vec<u8> = (0..width * height)
        .map(|index| match (index * 7 + index / width * 11) % 13 {
            0 | 8 => 40,
            1 | 2 | 5 | 9 => 20,
            _ => 0,
        })
        .collect();
    let expected =
        threshold_hysteresis_oracle(&previous_luma, &current_luma, width, height, 16, 32);
    let prev = luma_encoded_frame(FixtureFormat::R8, width, height, 0, &previous_luma);
    let current = luma_encoded_frame(FixtureFormat::R8, width, height, 0, &current_luma);
    let mut dst = MotionMask::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: width as u32,
            height: height as u32,
        })
        .format(FixtureFormat::R8)
        .stride_padding(0)
        .build()
        .expect("tight odd-height destination"),
    );

    ThresholdDifference::new(ThresholdDifferenceConfig {
        low: 16,
        high: 32,
        ..ThresholdDifferenceConfig::default()
    })
    .apply(FrameDifferenceArgs {
        prev: (&prev).into(),
        current: (&current).into(),
        dst: &mut dst,
    })
    .expect("tight odd-height threshold hysteresis");

    assert_eq!(visible_luma_plane(dst.as_frame(), width, height), expected);
}

#[test]
fn threshold_hysteresis_tiny_clamped_frames_do_not_promote_a_second_weak_hop() {
    for (width, height, current, expected) in [
        (1usize, 1usize, vec![40], vec![255]),
        (1, 3, vec![40, 20, 20], vec![255, 255, 0]),
        (3, 1, vec![40, 20, 20], vec![255, 255, 0]),
        (2, 2, vec![0, 20, 20, 40], vec![0, 255, 255, 255]),
    ] {
        let prev = luma_encoded_frame(
            FixtureFormat::R8,
            width,
            height,
            2,
            &vec![0; width * height],
        );
        let current = luma_encoded_frame(FixtureFormat::R8, width, height, 3, &current);
        let mut dst = motion_mask(width as u32, height as u32, 5);

        ThresholdDifference::new(ThresholdDifferenceConfig {
            low: 16,
            high: 32,
            ..ThresholdDifferenceConfig::default()
        })
        .apply(FrameDifferenceArgs {
            prev: (&prev).into(),
            current: (&current).into(),
            dst: &mut dst,
        })
        .expect("tiny threshold hysteresis");

        assert_eq!(visible_luma_plane(dst.as_frame(), width, height), expected);
        let plane = dst.as_frame().planes().pop().expect("destination plane");
        for row in plane.data().chunks_exact(plane.stride()).take(height) {
            assert!(row[width..].iter().all(|value| *value == 0xA5));
        }
    }
}

pub(super) fn luma_encoded_frame(
    format: FixtureFormat,
    width: usize,
    height: usize,
    stride_padding: usize,
    luma: &[u8],
) -> FrameLease {
    assert_eq!(luma.len(), width * height);
    let mut frame = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .format(format)
    .stride_padding(stride_padding)
    .pattern(FixturePattern::Zero)
    .build()
    .expect("luma-encoded frame");
    frame
        .visible_rows_mut(0)
        .expect("visible rows")
        .for_each_row_mut(|y, mut row| {
            let values = &luma[y * width..(y + 1) * width];
            match format {
                FixtureFormat::R8 | FixtureFormat::Grey | FixtureFormat::Nv12 => {
                    row.data().copy_from_slice(values);
                }
                FixtureFormat::Yuyv => {
                    for (pixel, &value) in row.data().chunks_exact_mut(2).zip(values) {
                        pixel.copy_from_slice(&[value, 128]);
                    }
                }
                FixtureFormat::Rgb3
                | FixtureFormat::Rgb3FourCc
                | FixtureFormat::Bgr3
                | FixtureFormat::Bg24 => {
                    for (pixel, &value) in row.data().chunks_exact_mut(3).zip(values) {
                        pixel.fill(value);
                    }
                }
                FixtureFormat::Rgba | FixtureFormat::Bgra => {
                    for (pixel, &value) in row.data().chunks_exact_mut(4).zip(values) {
                        pixel.copy_from_slice(&[value, value, value, 0xE1]);
                    }
                }
                _ => unreachable!("threshold test uses supported luma sources"),
            }
        });
    frame
}

fn threshold_hysteresis_oracle(
    prev: &[u8],
    current: &[u8],
    width: usize,
    height: usize,
    low: u8,
    high: u8,
) -> Vec<u8> {
    let states: Vec<u8> = prev
        .iter()
        .zip(current)
        .map(|(&prev, &current)| {
            let delta = current.abs_diff(prev);
            if delta >= high {
                2
            } else if delta >= low {
                1
            } else {
                0
            }
        })
        .collect();
    let mut out = vec![0u8; states.len()];
    for y in 0..height {
        let y0 = y.saturating_sub(1);
        let y1 = y.saturating_add(1).min(height - 1);
        for x in 0..width {
            let x0 = x.saturating_sub(1);
            let x1 = x.saturating_add(1).min(width - 1);
            let state = states[y * width + x];
            let low_active = state == 1 || state == 2;
            let mut strong_neighbor = false;
            for ny in y0..=y1 {
                for nx in x0..=x1 {
                    strong_neighbor |= states[ny * width + nx] == 2;
                }
            }
            out[y * width + x] = 0u8.wrapping_sub((low_active && strong_neighbor) as u8);
        }
    }
    out
}

pub(super) fn visible_luma_plane(frame: &FrameLease, width: usize, height: usize) -> Vec<u8> {
    let plane = frame.planes().pop().expect("luma plane");
    let mut out = Vec::with_capacity(width * height);
    for row in plane.data().chunks_exact(plane.stride()).take(height) {
        out.extend_from_slice(&row[..width]);
    }
    out
}

fn snapshot_frame_planes(frame: &FrameLease) -> Vec<Vec<u8>> {
    frame
        .planes()
        .into_iter()
        .map(|plane| plane.data().to_vec())
        .collect()
}

#[test]
fn threshold_hysteresis_vector_rows_match_oracle_for_every_width_format_pair_and_height() {
    let formats = [
        FixtureFormat::R8,
        FixtureFormat::Nv12,
        FixtureFormat::Yuyv,
        FixtureFormat::Rgb3,
        FixtureFormat::Bgr3,
        FixtureFormat::Rgba,
        FixtureFormat::Bgra,
    ];
    let pairs = formats.iter().map(|&format| (format, format)).chain([
        (FixtureFormat::R8, FixtureFormat::Rgba),
        (FixtureFormat::Rgb3, FixtureFormat::Bgra),
        (FixtureFormat::Bgr3, FixtureFormat::Nv12),
        (FixtureFormat::Yuyv, FixtureFormat::Rgb3),
    ]);
    for (prev_format, current_format) in pairs {
        for width in (1..70).chain([129, 300]) {
            for height in [1, 2, 3, 6] {
                let formats = [prev_format, current_format];
                if formats.contains(&FixtureFormat::Nv12) && (width % 2 == 1 || height % 2 == 1)
                    || formats.contains(&FixtureFormat::Yuyv) && width % 2 == 1
                {
                    continue;
                }
                let luma = |seed: usize| -> Vec<u8> {
                    (0..width * height)
                        .map(|index| match (index * 7 + index / width * 5 + seed) % 9 {
                            0 => 0,
                            1 => 255,
                            2 => 16,
                            3 => 32,
                            _ => (index * 37 + seed) as u8 % 48,
                        })
                        .collect()
                };
                let (previous_luma, current_luma) = (luma(1), luma(4));
                let expected = threshold_hysteresis_oracle(
                    &previous_luma,
                    &current_luma,
                    width,
                    height,
                    16,
                    32,
                );
                let prev = luma_encoded_frame(prev_format, width, height, 0, &previous_luma);
                let current = luma_encoded_frame(current_format, width, height, 3, &current_luma);
                for padding in [0, 5] {
                    let mut dst = MotionMask::from_frame_unchecked(
                        FrameFixture::new(FixtureSize {
                            width: width as u32,
                            height: height as u32,
                        })
                        .format(FixtureFormat::R8)
                        .stride_padding(padding)
                        .build()
                        .expect("threshold destination"),
                    );
                    let mut op = ThresholdDifference::new(ThresholdDifferenceConfig::default());
                    op.apply(FrameDifferenceArgs {
                        prev: (&prev).into(),
                        current: (&current).into(),
                        dst: &mut dst,
                    })
                    .expect("threshold hysteresis");
                    assert_eq!(
                        visible_luma_plane(dst.as_frame(), width, height),
                        expected,
                        "{prev_format:?}->{current_format:?} {width}x{height} padding {padding}"
                    );
                    assert_eq!(
                        op.metrics().selected_backend,
                        super::super::vector_backend()
                    );
                }
            }
        }
    }
}
