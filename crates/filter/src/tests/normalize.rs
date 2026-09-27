use super::*;

fn formatted_luma_frame(
    format: FixtureFormat,
    width: usize,
    height: usize,
    padding: usize,
    pixels: &[u8],
) -> LumaFrame {
    assert_eq!(pixels.len(), width * height);
    let mut frame = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .format(format)
    .stride_padding(padding)
    .build()
    .expect("luma frame");
    let mut rows = frame.visible_rows_mut(0).expect("visible luma rows");
    rows.for_each_row_mut(|y, mut row| {
        let start = y * width;
        row.data()[..width].copy_from_slice(&pixels[start..start + width]);
    });
    LumaFrame::from_frame_unchecked(frame)
}

fn frozen_stretch_value(value: u8, low: u8, high: u8) -> u8 {
    let low = i32::from(low);
    let range = (i32::from(high) - low).max(1);
    (((i32::from(value) - low) * 255 + range / 2) / range).clamp(0, 255) as u8
}

#[test]
fn contrast_and_minmax_match_frozen_scalar_on_r8_and_grey_with_padding() {
    const WIDTH: usize = 7;
    const HEIGHT: usize = 3;
    const PADDING: usize = 5;
    let pixels = [
        0, 1, 19, 20, 21, 99, 127, 128, 180, 199, 200, 201, 239, 240, 241, 250, 251, 252, 253, 254,
        255,
    ];

    for format in [FixtureFormat::R8, FixtureFormat::Grey] {
        let mut contrast = formatted_luma_frame(format, WIDTH, HEIGHT, PADDING, &pixels);
        ContrastStretch::new(ContrastStretchConfig { low: 20, high: 240 })
            .apply(LumaInPlaceArgs {
                frame: &mut contrast,
            })
            .expect("contrast stretch");
        let expected = pixels
            .iter()
            .map(|&value| frozen_stretch_value(value, 20, 240))
            .collect::<Vec<_>>();
        assert_eq!(
            visible_luma_bytes(contrast.as_frame(), WIDTH, HEIGHT),
            expected
        );
        assert_luma_padding(contrast.as_frame(), WIDTH, HEIGHT, 0xA5);

        let minmax_pixels = pixels.map(|value| value.max(1));
        let mut normalized = formatted_luma_frame(format, WIDTH, HEIGHT, PADDING, &minmax_pixels);
        let range = MinMaxNormalize::new()
            .apply(LumaInPlaceArgs {
                frame: &mut normalized,
            })
            .expect("min/max normalize");
        assert_eq!(range, (1, 255));
        let expected = minmax_pixels
            .iter()
            .map(|&value| frozen_stretch_value(value, 1, 255))
            .collect::<Vec<_>>();
        assert_eq!(
            visible_luma_bytes(normalized.as_frame(), WIDTH, HEIGHT),
            expected
        );
        assert_luma_padding(normalized.as_frame(), WIDTH, HEIGHT, 0xA5);
    }
}

#[test]
fn identity_and_constant_fast_paths_preserve_visible_bytes_and_padding() {
    const WIDTH: usize = 4;
    const HEIGHT: usize = 2;
    const PADDING: usize = 7;
    let full_range = [0, 17, 64, 128, 192, 240, 254, 255];

    for format in [FixtureFormat::R8, FixtureFormat::Grey] {
        let mut contrast = formatted_luma_frame(format, WIDTH, HEIGHT, PADDING, &full_range);
        let before = contrast
            .as_frame()
            .planes()
            .pop()
            .expect("contrast plane")
            .data()
            .to_vec();
        ContrastStretch::new(ContrastStretchConfig {
            low: 0,
            high: u8::MAX,
        })
        .apply(LumaInPlaceArgs {
            frame: &mut contrast,
        })
        .expect("identity contrast");
        assert_eq!(
            contrast
                .as_frame()
                .planes()
                .pop()
                .expect("contrast plane")
                .data(),
            before
        );

        let mut normalized = formatted_luma_frame(format, WIDTH, HEIGHT, PADDING, &full_range);
        let before = normalized
            .as_frame()
            .planes()
            .pop()
            .expect("normalize plane")
            .data()
            .to_vec();
        assert_eq!(
            MinMaxNormalize::new()
                .apply(LumaInPlaceArgs {
                    frame: &mut normalized,
                })
                .expect("identity normalize"),
            (0, u8::MAX)
        );
        assert_eq!(
            normalized
                .as_frame()
                .planes()
                .pop()
                .expect("normalize plane")
                .data(),
            before
        );

        let constant = [37; WIDTH * HEIGHT];
        let mut normalized = formatted_luma_frame(format, WIDTH, HEIGHT, PADDING, &constant);
        let before = normalized
            .as_frame()
            .planes()
            .pop()
            .expect("constant plane")
            .data()
            .to_vec();
        assert_eq!(
            MinMaxNormalize::new()
                .apply(LumaInPlaceArgs {
                    frame: &mut normalized,
                })
                .expect("constant normalize"),
            (37, 37)
        );
        assert_eq!(
            normalized
                .as_frame()
                .planes()
                .pop()
                .expect("constant plane")
                .data(),
            before
        );
    }
}

#[test]
fn normalization_facades_preserve_validation_and_error_precedence() {
    let mut read_only = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 2,
            height: 1,
        })
        .pattern(FixturePattern::Checkerboard {
            tile: 1,
            low: 0,
            high: u8::MAX,
        })
        .read_only()
        .build()
        .expect("read-only luma"),
    );
    let err = ContrastStretch::new(ContrastStretchConfig {
        low: 0,
        high: u8::MAX,
    })
    .apply(LumaInPlaceArgs {
        frame: &mut read_only,
    })
    .expect_err("identity contrast must still validate writability");
    assert!(matches!(err, EidosError::FrameNotWritable { .. }));

    let err = ContrastStretch::new(ContrastStretchConfig { low: 0, high: 0 })
        .apply(LumaInPlaceArgs {
            frame: &mut read_only,
        })
        .expect_err("writability must precede invalid contrast config");
    assert!(matches!(err, EidosError::FrameNotWritable { .. }));

    let mut read_only = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 2,
            height: 1,
        })
        .pattern(FixturePattern::Checkerboard {
            tile: 1,
            low: 0,
            high: u8::MAX,
        })
        .read_only()
        .build()
        .expect("read-only luma"),
    );
    let err = MinMaxNormalize::new()
        .apply(LumaInPlaceArgs {
            frame: &mut read_only,
        })
        .expect_err("identity normalize must still validate writability");
    assert!(matches!(err, EidosError::FrameNotWritable { .. }));

    for config in [
        ContrastStretchConfig { low: 17, high: 17 },
        ContrastStretchConfig { low: 200, high: 17 },
    ] {
        let mut frame = luma_frame(2, 1, 3, &[10, 20]);
        let before = frame
            .as_frame()
            .planes()
            .pop()
            .expect("invalid config plane")
            .data()
            .to_vec();
        let err = ContrastStretch::new(config)
            .apply(LumaInPlaceArgs { frame: &mut frame })
            .expect_err("invalid contrast range");
        assert!(matches!(err, EidosError::InvalidFrameDescriptor { .. }));
        assert_eq!(
            frame
                .as_frame()
                .planes()
                .pop()
                .expect("invalid config plane")
                .data(),
            before
        );
    }

    let mut not_luma = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 2,
            height: 1,
        })
        .format(FixtureFormat::Rgb3)
        .build()
        .expect("packed frame"),
    );
    let err = ContrastStretch::new(ContrastStretchConfig {
        low: 0,
        high: u8::MAX,
    })
    .apply(LumaInPlaceArgs {
        frame: &mut not_luma,
    })
    .expect_err("identity contrast must validate the raster role");
    assert!(matches!(err, EidosError::InvalidRasterRole { .. }));

    let mut not_luma = LumaFrame::from_frame_unchecked(
        FrameFixture::new(FixtureSize {
            width: 2,
            height: 1,
        })
        .format(FixtureFormat::Rgb3)
        .build()
        .expect("packed frame"),
    );
    let err = MinMaxNormalize::new()
        .apply(LumaInPlaceArgs {
            frame: &mut not_luma,
        })
        .expect_err("normalize must validate the raster role");
    assert!(matches!(err, EidosError::InvalidRasterRole { .. }));
}

#[test]
fn minmax_normalize_reports_its_scalar_lut_pass() {
    let mut frame = formatted_luma_frame(FixtureFormat::R8, 4, 1, 3, &[10, 20, 30, 40]);
    let mut op = MinMaxNormalize::new().with_metrics_level(CvMetricsLevel::Summary);
    assert_eq!(
        op.clone(),
        MinMaxNormalize::default().with_metrics_level(CvMetricsLevel::Summary)
    );
    let range = op
        .apply(LumaInPlaceArgs { frame: &mut frame })
        .expect("normalize");
    assert_eq!(range, (10, 40));
    let metrics = op.metrics();
    assert_eq!(metrics.operation_id, CvOperationId::FilterMinMaxNormalize);
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.selected_backend, CvBackendKind::ScalarSpecialized);
    assert_eq!(metrics.counters.input_pixels_read, 4);
    assert_eq!(metrics.counters.output_pixels_written, 4);
}

#[cfg(feature = "rayon")]
#[test]
fn contrast_and_minmax_match_between_serial_and_rayon_for_r8_and_grey() {
    const WIDTH: usize = 512;
    const HEIGHT: usize = 256;
    const PADDING: usize = 19;
    let pixels = (0..WIDTH * HEIGHT)
        .map(|index| 16 + ((index * 73 + index / WIDTH * 31) % 225) as u8)
        .collect::<Vec<_>>();
    let serial_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("serial pool");
    let parallel_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("parallel pool");
    parallel_pool.install(|| {
        assert!(eidos_frame::row_execution::auto_prefers_rayon(
            HEIGHT,
            WIDTH * HEIGHT
        ));
    });

    for format in [FixtureFormat::R8, FixtureFormat::Grey] {
        let mut serial = formatted_luma_frame(format, WIDTH, HEIGHT, PADDING, &pixels);
        let mut parallel = formatted_luma_frame(format, WIDTH, HEIGHT, PADDING, &pixels);
        serial_pool
            .install(|| {
                ContrastStretch::new(ContrastStretchConfig { low: 32, high: 224 })
                    .apply(LumaInPlaceArgs { frame: &mut serial })
            })
            .expect("serial contrast");
        parallel_pool
            .install(|| {
                ContrastStretch::new(ContrastStretchConfig { low: 32, high: 224 }).apply(
                    LumaInPlaceArgs {
                        frame: &mut parallel,
                    },
                )
            })
            .expect("parallel contrast");
        assert_eq!(
            visible_luma_bytes(serial.as_frame(), WIDTH, HEIGHT),
            visible_luma_bytes(parallel.as_frame(), WIDTH, HEIGHT)
        );
        assert_luma_padding(serial.as_frame(), WIDTH, HEIGHT, 0xA5);
        assert_luma_padding(parallel.as_frame(), WIDTH, HEIGHT, 0xA5);

        let mut serial = formatted_luma_frame(format, WIDTH, HEIGHT, PADDING, &pixels);
        let mut parallel = formatted_luma_frame(format, WIDTH, HEIGHT, PADDING, &pixels);
        let serial_range = serial_pool
            .install(|| MinMaxNormalize::new().apply(LumaInPlaceArgs { frame: &mut serial }))
            .expect("serial normalize");
        let parallel_range = parallel_pool
            .install(|| {
                MinMaxNormalize::new().apply(LumaInPlaceArgs {
                    frame: &mut parallel,
                })
            })
            .expect("parallel normalize");
        assert_eq!(serial_range, (16, 240));
        assert_eq!(parallel_range, serial_range);
        assert_eq!(
            visible_luma_bytes(serial.as_frame(), WIDTH, HEIGHT),
            visible_luma_bytes(parallel.as_frame(), WIDTH, HEIGHT)
        );
        assert_luma_padding(serial.as_frame(), WIDTH, HEIGHT, 0xA5);
        assert_luma_padding(parallel.as_frame(), WIDTH, HEIGHT, 0xA5);
    }
}
