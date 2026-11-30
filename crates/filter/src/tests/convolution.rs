use super::*;

static SMOOTH_3X3: [i16; 9] = [1, 2, 1, 2, 4, 2, 1, 2, 1];
static CROSS_SHARPEN_3X3: [i16; 9] = [0, -1, 0, -1, 5, -1, 0, -1, 0];

fn cross_sharpen_convolution() -> ConvolveLuma {
    ConvolveLuma::new(ConvolutionConfig {
        kernel: &CROSS_SHARPEN_3X3,
        width: 3,
        height: 3,
        divisor: 1,
        offset: 0,
        border: BorderMode::Clamp,
        normalization: KernelNormalization::None,
    })
}

fn cross_sharpen_oracle(pixels: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut expected = vec![0u8; width * height];
    for y in 0..height {
        let top = y.saturating_sub(1);
        let bottom = (y + 1).min(height - 1);
        for x in 0..width {
            let left = x.saturating_sub(1);
            let right = (x + 1).min(width - 1);
            expected[y * width + x] = (i32::from(pixels[y * width + x]) * 5
                - i32::from(pixels[top * width + x])
                - i32::from(pixels[y * width + left])
                - i32::from(pixels[y * width + right])
                - i32::from(pixels[bottom * width + x]))
            .clamp(0, 255) as u8;
        }
    }
    expected
}

fn i16_convolution() -> ConvolveLuma {
    ConvolveLuma::new(ConvolutionConfig {
        kernel: &SMOOTH_3X3,
        width: 3,
        height: 3,
        divisor: 16,
        offset: 0,
        border: BorderMode::Clamp,
        normalization: KernelNormalization::None,
    })
}

fn f32_plan() -> F32KernelPlan {
    F32KernelPlan::new(F32KernelConfig {
        kernel: SMOOTH_3X3.iter().map(|&value| f32::from(value)).collect(),
        width: 3,
        height: 3,
        anchor_x: 1,
        anchor_y: 1,
        scale: 1.0 / 16.0,
        offset: 0.0,
        border: BorderMode::Clamp,
    })
    .expect("valid f32 convolution plan")
}

fn emboss_f32_plan() -> F32KernelPlan {
    F32KernelPlan::new(F32KernelConfig {
        kernel: vec![-2.0, -1.0, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 2.0],
        width: 3,
        height: 3,
        anchor_x: 1,
        anchor_y: 1,
        scale: 1.0,
        offset: 128.0,
        border: BorderMode::Clamp,
    })
    .expect("valid emboss f32 convolution plan")
}

fn frozen_f32_emboss_oracle(pixels: &[u8], width: usize, height: usize) -> Vec<u8> {
    const KERNEL: [f32; 9] = [-2.0, -1.0, 0.0, -1.0, 0.0, 1.0, 0.0, 1.0, 2.0];
    let mut expected = vec![0u8; width * height];
    for y in 0..height {
        for x in 0..width {
            let mut sum = 0.0f32;
            for ky in 0..3 {
                let yy = (y as isize + ky as isize - 1).clamp(0, height as isize - 1) as usize;
                for kx in 0..3 {
                    let xx = (x as isize + kx as isize - 1).clamp(0, width as isize - 1) as usize;
                    sum += f32::from(pixels[yy * width + xx]) * KERNEL[ky * 3 + kx];
                }
            }
            expected[y * width + x] = sum.mul_add(1.0, 128.0).round().clamp(0.0, 255.0) as u8;
        }
    }
    expected
}

fn oracle_sample(
    pixels: &[u8],
    width: usize,
    height: usize,
    border: BorderMode,
    x: i32,
    y: i32,
) -> u8 {
    if let Some((x, y)) = eidos_sampling::border_coord(border, width, height, x, y) {
        return pixels[y * width + x];
    }
    match border {
        BorderMode::Constant(value) => value,
        BorderMode::Transparent => 0,
        _ => panic!("oracle received an unsampleable border mode"),
    }
}

#[test]
fn arbitrary_kernels_preserve_border_normalization_anchor_and_padding_semantics() {
    const WIDTH: usize = 7;
    const HEIGHT: usize = 5;
    static I16_KERNEL: [i16; 15] = [1, -1, 2, 0, 1, 2, 1, -2, 1, 2, 0, 1, 1, -1, 1];
    let pixels: Vec<u8> = (0..WIDTH * HEIGHT)
        .map(|index| ((index * 37 + 11) & 0xff) as u8)
        .collect();
    let src = luma_src(WIDTH as u32, HEIGHT as u32, 5, &pixels);

    for border in [
        BorderMode::Clamp,
        BorderMode::Constant(17),
        BorderMode::Mirror,
        BorderMode::Repeat,
        BorderMode::Reflect101,
        BorderMode::Transparent,
    ] {
        let divisor: i32 = I16_KERNEL.iter().map(|&value| i32::from(value)).sum();
        let mut expected = vec![0u8; WIDTH * HEIGHT];
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let mut sum = 0i32;
                for ky in 0..3 {
                    for kx in 0..5 {
                        sum += i32::from(oracle_sample(
                            &pixels,
                            WIDTH,
                            HEIGHT,
                            border,
                            x as i32 + kx as i32 - 2,
                            y as i32 + ky as i32 - 1,
                        )) * i32::from(I16_KERNEL[ky * 5 + kx]);
                    }
                }
                expected[y * WIDTH + x] = ((sum / divisor) - 3).clamp(0, 255) as u8;
            }
        }

        let mut dst = luma_dst(WIDTH as u32, HEIGHT as u32, 9);
        ConvolveLuma::new(ConvolutionConfig {
            kernel: &I16_KERNEL,
            width: 5,
            height: 3,
            divisor: 99,
            offset: -3,
            border,
            normalization: KernelNormalization::Sum,
        })
        .apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("arbitrary i16 convolution");
        assert_eq!(
            visible_luma_bytes(dst.as_frame(), WIDTH, HEIGHT),
            expected,
            "i16 border mismatch for {border:?}"
        );
        assert_luma_padding(dst.as_frame(), WIDTH, HEIGHT, 0xA5);
    }

    let f32_kernel = [0.25, -0.5, 1.5, 0.75, 1.0, 0.5, -0.25, 0.125];
    for border in [
        BorderMode::Clamp,
        BorderMode::Constant(23),
        BorderMode::Reflect101,
    ] {
        let mut expected = vec![0u8; WIDTH * HEIGHT];
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let mut sum = 0.0f32;
                for ky in 0..2 {
                    for kx in 0..4 {
                        sum += f32::from(oracle_sample(
                            &pixels,
                            WIDTH,
                            HEIGHT,
                            border,
                            x as i32 + kx as i32 - 2,
                            y as i32 + ky as i32,
                        )) * f32_kernel[ky * 4 + kx];
                    }
                }
                expected[y * WIDTH + x] = sum.mul_add(0.375, 2.5).round().clamp(0.0, 255.0) as u8;
            }
        }

        let plan = F32KernelPlan::new(F32KernelConfig {
            kernel: f32_kernel.to_vec(),
            width: 4,
            height: 2,
            anchor_x: 2,
            anchor_y: 0,
            scale: 0.375,
            offset: 2.5,
            border,
        })
        .expect("arbitrary f32 plan");
        let mut dst = luma_dst(WIDTH as u32, HEIGHT as u32, 11);
        ConvolveLumaF32::new(plan)
            .apply(FrameToFrameArgs {
                src: (&src).into(),
                dst: &mut dst,
            })
            .expect("arbitrary f32 convolution");
        assert_eq!(
            visible_luma_bytes(dst.as_frame(), WIDTH, HEIGHT),
            expected,
            "f32 border mismatch for {border:?}"
        );
        assert_luma_padding(dst.as_frame(), WIDTH, HEIGHT, 0xA5);
    }
}

#[test]
fn integral_f32_emboss_matches_frozen_generic_evaluator_for_every_declared_source_layout() {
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
    let sizes = [
        (1usize, 1usize),
        (2, 1),
        (1, 2),
        (2, 2),
        (3, 3),
        (17, 5),
        (38, 10),
    ];

    for (format_index, format) in formats.into_iter().enumerate() {
        for (size_index, (width, height)) in sizes.into_iter().enumerate() {
            if format == FixtureFormat::Nv12
                && (!width.is_multiple_of(2) || !height.is_multiple_of(2))
            {
                continue;
            }
            let src = FrameFixture::new(FixtureSize {
                width: width as u32,
                height: height as u32,
            })
            .format(format)
            .stride_padding(7)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0xE3B0_5500_u32
                    .wrapping_add((format_index as u32) << 8)
                    .wrapping_add(size_index as u32),
                low: 0,
                high: 255,
            })
            .build()
            .expect("padded emboss source");
            let expected = frozen_f32_emboss_oracle(&materialized_luma_bytes(&src), width, height);

            for output_format in [FixtureFormat::R8, FixtureFormat::Grey] {
                let mut dst = LumaFrame::from_frame_unchecked(
                    FrameFixture::new(FixtureSize {
                        width: width as u32,
                        height: height as u32,
                    })
                    .format(output_format)
                    .stride_padding(11)
                    .build()
                    .expect("padded emboss destination"),
                );
                let mut convolution = ConvolveLumaF32::new(emboss_f32_plan())
                    .with_metrics_level(CvMetricsLevel::Detailed);
                convolution
                    .apply(FrameToFrameArgs {
                        src: (&src).into(),
                        dst: &mut dst,
                    })
                    .expect("integral emboss convolution");

                assert_eq!(
                    visible_luma_bytes(dst.as_frame(), width, height),
                    expected,
                    "emboss mismatch for {format:?} {width}x{height} into {output_format:?}"
                );
                assert_eq!(
                    convolution.metrics().selected_backend,
                    CvBackendKind::ScalarSpecialized
                );
                assert_luma_padding(dst.as_frame(), width, height, 0xA5);
            }
        }
    }
}

#[test]
fn convolution_metrics_paths_and_native_policy_are_truthful() {
    let src = luma_src(
        5,
        4,
        3,
        &(0..20).map(|value| value as u8).collect::<Vec<_>>(),
    );
    let mut dst = luma_dst(5, 4, 7);
    let mut convolution = i16_convolution().with_metrics_level(CvMetricsLevel::Detailed);

    convolution
        .apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("instrumented convolution");

    let metrics = convolution.metrics();
    assert_eq!(metrics.operation_id, CvOperationId::FilterConvolveLuma);
    assert_eq!(metrics.selected_path, CvPathKind::Native);
    assert_eq!(metrics.selected_backend, CvBackendKind::ScalarSpecialized);
    assert_eq!(metrics.selected_parallelism, CvParallelismKind::Serial);
    assert_eq!(metrics.worker_threads, 1);
    assert_eq!(metrics.counters.input_pixels_read, 20);
    assert_eq!(metrics.counters.output_pixels_written, 20);
    assert_eq!(metrics.counters.input_bytes_read, 20);
    assert_eq!(metrics.counters.output_bytes_written, 20);
    assert_luma_padding(dst.as_frame(), 5, 4, 0xA5);

    let native = cv_path_declaration(ConvolveLuma::supported_paths(), FourCc::NV12, FourCc::R8)
        .expect("NV12 native path");
    assert_eq!(native.operation_id, CvOperationId::FilterConvolveLuma);
    assert_eq!(native.path_kind, CvPathKind::Native);
    assert!(!native.expects_scratch);

    let yuyv = cv_path_declaration(ConvolveLuma::supported_paths(), FourCc::YUYV, FourCc::GREY)
        .expect("YUYV derived-luma path");
    assert_eq!(yuyv.path_kind, CvPathKind::DerivedLuma);
    assert_eq!(yuyv.io_shape.input_reads_per_pixel, 2);
    assert!(yuyv.expects_scratch);
    assert!(!yuyv.materializes_intermediate);

    let f32_yuyv = cv_path_declaration(
        ConvolveLumaF32::supported_paths(),
        FourCc::YUYV,
        FourCc::GREY,
    )
    .expect("YUYV f32 derived-luma path");
    assert_eq!(f32_yuyv.path_kind, CvPathKind::DerivedLuma);
    assert!(!f32_yuyv.expects_scratch);
    assert!(!f32_yuyv.materializes_intermediate);

    let packed = cv_path_declaration(ConvolveLumaF32::supported_paths(), FourCc::BGR3, FourCc::R8)
        .expect("packed f32 path");
    assert_eq!(packed.operation_id, CvOperationId::FilterConvolveLumaF32);
    assert_eq!(packed.path_kind, CvPathKind::DerivedLuma);
    assert!(packed.expects_scratch);
    assert!(!packed.materializes_intermediate);
    assert!(
        cv_path_declaration(ConvolveLuma::supported_paths(), FourCc::MJPG, FourCc::R8).is_none()
    );

    let packed_src = FrameFixture::new(FixtureSize {
        width: 5,
        height: 4,
    })
    .format(FixtureFormat::Bgr3)
    .pattern(FixturePattern::HorizontalGradient)
    .build()
    .expect("packed source");
    let mut rejected_dst = luma_dst(5, 4, 0);
    let mut native_only = i16_convolution()
        .with_metrics_level(CvMetricsLevel::Summary)
        .with_path_policy(CvPathPolicy::RequireNative);
    let error = native_only
        .apply(FrameToFrameArgs {
            src: (&packed_src).into(),
            dst: &mut rejected_dst,
        })
        .expect_err("derived-luma convolution must respect native-only policy");
    assert!(matches!(error, EidosError::OperationFailed { .. }));
    assert_eq!(native_only.metrics().counters.fallback_paths, 1);
    assert_eq!(
        native_only.metrics().events[0].kind,
        CvEventKind::PathRejectedByPolicy
    );
}

#[test]
fn cross_sharpen_matches_scalar_oracle_and_reports_the_executed_backend() {
    const WIDTH: usize = 37;
    const HEIGHT: usize = 9;
    let pixels: Vec<u8> = (0..WIDTH * HEIGHT)
        .map(|index| ((index * 73 + index / WIDTH * 19 + 7) & 0xff) as u8)
        .collect();
    let src = luma_src(WIDTH as u32, HEIGHT as u32, 5, &pixels);
    let mut dst = luma_dst(WIDTH as u32, HEIGHT as u32, 11);
    let mut convolution = ConvolveLuma::new(ConvolutionConfig {
        kernel: &CROSS_SHARPEN_3X3,
        width: 3,
        height: 3,
        divisor: 1,
        offset: 0,
        border: BorderMode::Clamp,
        normalization: KernelNormalization::None,
    })
    .with_metrics_level(CvMetricsLevel::Summary);

    convolution
        .apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("cross-sharpen convolution");

    let mut expected = vec![0u8; WIDTH * HEIGHT];
    for y in 0..HEIGHT {
        let top = y.saturating_sub(1);
        let bottom = (y + 1).min(HEIGHT - 1);
        for x in 0..WIDTH {
            let left = x.saturating_sub(1);
            let right = (x + 1).min(WIDTH - 1);
            expected[y * WIDTH + x] = (i32::from(pixels[y * WIDTH + x]) * 5
                - i32::from(pixels[top * WIDTH + x])
                - i32::from(pixels[y * WIDTH + left])
                - i32::from(pixels[y * WIDTH + right])
                - i32::from(pixels[bottom * WIDTH + x]))
            .clamp(0, 255) as u8;
        }
    }

    assert_eq!(visible_luma_bytes(dst.as_frame(), WIDTH, HEIGHT), expected);
    assert_eq!(
        convolution.metrics().selected_backend,
        expected_cross_sharpen_backend(WIDTH)
    );
    assert_luma_padding(dst.as_frame(), WIDTH, HEIGHT, 0xA5);
}

#[test]
fn cross_sharpen_matches_luma_oracle_for_every_declared_source_layout() {
    const WIDTH: usize = 38;
    const HEIGHT: usize = 10;
    for (index, format) in [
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
    ]
    .into_iter()
    .enumerate()
    {
        let src = FrameFixture::new(FixtureSize {
            width: WIDTH as u32,
            height: HEIGHT as u32,
        })
        .format(format)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0xC2_05_5A_u32.wrapping_add(index as u32),
            low: 0,
            high: 255,
        })
        .build()
        .expect("cross-sharpen source");
        let luma = materialized_luma_bytes(&src);
        let mut dst = LumaFrame::from_frame_unchecked(
            FrameFixture::new(FixtureSize {
                width: WIDTH as u32,
                height: HEIGHT as u32,
            })
            .format(if index.is_multiple_of(2) {
                FixtureFormat::R8
            } else {
                FixtureFormat::Grey
            })
            .stride_padding(11)
            .build()
            .expect("cross-sharpen destination"),
        );
        ConvolveLuma::new(ConvolutionConfig {
            kernel: &CROSS_SHARPEN_3X3,
            width: 3,
            height: 3,
            divisor: 1,
            offset: 0,
            border: BorderMode::Clamp,
            normalization: KernelNormalization::None,
        })
        .apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("cross sharpen");

        let mut expected = vec![0u8; WIDTH * HEIGHT];
        for y in 0..HEIGHT {
            let top = y.saturating_sub(1);
            let bottom = (y + 1).min(HEIGHT - 1);
            for x in 0..WIDTH {
                let left = x.saturating_sub(1);
                let right = (x + 1).min(WIDTH - 1);
                expected[y * WIDTH + x] = (i32::from(luma[y * WIDTH + x]) * 5
                    - i32::from(luma[top * WIDTH + x])
                    - i32::from(luma[y * WIDTH + left])
                    - i32::from(luma[y * WIDTH + right])
                    - i32::from(luma[bottom * WIDTH + x]))
                .clamp(0, 255) as u8;
            }
        }
        assert_eq!(
            visible_luma_bytes(dst.as_frame(), WIDTH, HEIGHT),
            expected,
            "cross-sharpen source format {format:?}"
        );
        assert_luma_padding(dst.as_frame(), WIDTH, HEIGHT, 0xA5);
    }
}

#[test]
fn yuyv_cross_sharpen_ring_matches_tiny_odd_and_tail_oracles() {
    for (case, (width, height)) in [
        (1usize, 1usize),
        (2, 1),
        (3, 2),
        (15, 3),
        (16, 4),
        (17, 5),
        (37, 9),
    ]
    .into_iter()
    .enumerate()
    {
        let src = FrameFixture::new(FixtureSize {
            width: width as u32,
            height: height as u32,
        })
        .format(FixtureFormat::Yuyv)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0x59_55_59_56_u32.wrapping_add(case as u32),
            low: 0,
            high: 255,
        })
        .build()
        .expect("padded YUYV cross-sharpen source");
        let luma = materialized_luma_bytes(&src);
        let expected = cross_sharpen_oracle(&luma, width, height);

        for output_format in [FixtureFormat::R8, FixtureFormat::Grey] {
            let mut dst = LumaFrame::from_frame_unchecked(
                FrameFixture::new(FixtureSize {
                    width: width as u32,
                    height: height as u32,
                })
                .format(output_format)
                .stride_padding(11)
                .build()
                .expect("padded YUYV cross-sharpen destination"),
            );
            let mut convolution = cross_sharpen_convolution();
            convolution
                .apply(FrameToFrameArgs {
                    src: (&src).into(),
                    dst: &mut dst,
                })
                .expect("YUYV cross sharpen");

            assert_eq!(
                visible_luma_bytes(dst.as_frame(), width, height),
                expected,
                "YUYV cross-sharpen mismatch at {width}x{height} into {output_format:?}"
            );
            assert!(
                convolution.scratch_capacity_bytes()
                    >= width * 3 + 3 * std::mem::size_of::<usize>()
            );
            assert_luma_padding(dst.as_frame(), width, height, 0xA5);
        }
    }
}

#[test]
fn yuyv_cross_sharpen_ring_reports_truthful_detailed_metrics() {
    const WIDTH: usize = 37;
    const HEIGHT: usize = 9;
    let src = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .format(FixtureFormat::Yuyv)
    .stride_padding(7)
    .pattern(FixturePattern::DeterministicNoise {
        seed: 0x59_55_59_56,
        low: 0,
        high: 255,
    })
    .build()
    .expect("instrumented YUYV source");
    let expected = cross_sharpen_oracle(&materialized_luma_bytes(&src), WIDTH, HEIGHT);
    let mut dst = luma_dst(WIDTH as u32, HEIGHT as u32, 11);
    let mut convolution = cross_sharpen_convolution().with_metrics_level(CvMetricsLevel::Detailed);

    convolution
        .apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("instrumented YUYV cross sharpen");

    let metrics = convolution.metrics();
    assert_eq!(metrics.selected_path, CvPathKind::DerivedLuma);
    assert_eq!(
        metrics.selected_backend,
        expected_cross_sharpen_backend(WIDTH)
    );
    assert_eq!(metrics.selected_parallelism, CvParallelismKind::Serial);
    assert_eq!(metrics.worker_threads, 1);
    assert_eq!(metrics.counters.input_pixels_read, (WIDTH * HEIGHT) as u64);
    assert_eq!(
        metrics.counters.output_pixels_written,
        (WIDTH * HEIGHT) as u64
    );
    assert_eq!(
        metrics.counters.input_bytes_read,
        (WIDTH * HEIGHT * 2) as u64
    );
    assert_eq!(
        metrics.counters.output_bytes_written,
        (WIDTH * HEIGHT) as u64
    );
    assert_eq!(
        metrics.counters.scratch_high_water_bytes,
        convolution.scratch_capacity_bytes()
    );
    assert!(convolution.scratch_capacity_bytes() >= WIDTH * 3 + 3 * std::mem::size_of::<usize>());
    assert_eq!(visible_luma_bytes(dst.as_frame(), WIDTH, HEIGHT), expected);
    assert_luma_padding(dst.as_frame(), WIDTH, HEIGHT, 0xA5);
}

#[test]
fn generic_yuyv_i16_convolution_remains_row_local() {
    const WIDTH: usize = 37;
    const HEIGHT: usize = 9;
    let src = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .format(FixtureFormat::Yuyv)
    .stride_padding(7)
    .pattern(FixturePattern::DeterministicNoise {
        seed: 0x47_45_4E_45,
        low: 0,
        high: 255,
    })
    .build()
    .expect("generic padded YUYV source");
    let luma = materialized_luma_bytes(&src);
    let native = luma_src(WIDTH as u32, HEIGHT as u32, 5, &luma);
    let mut yuyv_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 11);
    let mut native_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 11);
    let mut yuyv = i16_convolution().with_metrics_level(CvMetricsLevel::Detailed);
    let mut native_convolution = i16_convolution();

    yuyv.apply(FrameToFrameArgs {
        src: (&src).into(),
        dst: &mut yuyv_dst,
    })
    .expect("generic YUYV convolution");
    native_convolution
        .apply(FrameToFrameArgs {
            src: (&native).into(),
            dst: &mut native_dst,
        })
        .expect("generic native convolution");

    assert_eq!(
        visible_luma_bytes(yuyv_dst.as_frame(), WIDTH, HEIGHT),
        visible_luma_bytes(native_dst.as_frame(), WIDTH, HEIGHT)
    );
    assert_eq!(yuyv.metrics().selected_path, CvPathKind::DerivedLuma);
    // The row-local YUYV taps run the same vector rows as native luma.
    assert_eq!(
        yuyv.metrics().selected_backend,
        native_convolution.metrics().selected_backend
    );
    assert_eq!(yuyv.scratch_capacity_bytes(), 0);
    assert_eq!(yuyv.metrics().counters.scratch_high_water_bytes, 0);
    assert_luma_padding(yuyv_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
}

#[test]
fn generic_yuyv_f32_convolution_remains_row_local() {
    const WIDTH: usize = 37;
    const HEIGHT: usize = 9;
    let src = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .format(FixtureFormat::Yuyv)
    .stride_padding(7)
    .pattern(FixturePattern::DeterministicNoise {
        seed: 0x46_33_32_59,
        low: 0,
        high: 255,
    })
    .build()
    .expect("generic padded YUYV source");
    let luma = materialized_luma_bytes(&src);
    let native = luma_src(WIDTH as u32, HEIGHT as u32, 5, &luma);
    let mut yuyv_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 11);
    let mut native_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 11);
    let mut yuyv = ConvolveLumaF32::new(f32_plan()).with_metrics_level(CvMetricsLevel::Detailed);
    let mut native_convolution = ConvolveLumaF32::new(f32_plan());

    yuyv.apply(FrameToFrameArgs {
        src: (&src).into(),
        dst: &mut yuyv_dst,
    })
    .expect("generic YUYV f32 convolution");
    native_convolution
        .apply(FrameToFrameArgs {
            src: (&native).into(),
            dst: &mut native_dst,
        })
        .expect("generic native f32 convolution");

    assert_eq!(
        visible_luma_bytes(yuyv_dst.as_frame(), WIDTH, HEIGHT),
        visible_luma_bytes(native_dst.as_frame(), WIDTH, HEIGHT)
    );
    assert_eq!(yuyv.metrics().selected_path, CvPathKind::DerivedLuma);
    // The row-local YUYV taps run the same vector rows as native luma.
    assert_eq!(
        yuyv.metrics().selected_backend,
        native_convolution.metrics().selected_backend
    );
    assert_eq!(yuyv.scratch_capacity_bytes(), 0);
    assert_eq!(yuyv.metrics().counters.scratch_high_water_bytes, 0);
    assert_luma_padding(yuyv_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
}

#[test]
fn exact_yuyv_f32_emboss_uses_ring_only_without_rayon() {
    const WIDTH: usize = 37;
    const HEIGHT: usize = 9;
    let src = FrameFixture::new(FixtureSize {
        width: WIDTH as u32,
        height: HEIGHT as u32,
    })
    .format(FixtureFormat::Yuyv)
    .stride_padding(7)
    .pattern(FixturePattern::DeterministicNoise {
        seed: 0x45_4D_42_59,
        low: 0,
        high: 255,
    })
    .build()
    .expect("padded YUYV emboss source");
    let expected = frozen_f32_emboss_oracle(&materialized_luma_bytes(&src), WIDTH, HEIGHT);
    let mut dst = luma_dst(WIDTH as u32, HEIGHT as u32, 11);
    let mut convolution =
        ConvolveLumaF32::new(emboss_f32_plan()).with_metrics_level(CvMetricsLevel::Detailed);

    convolution
        .apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("exact YUYV f32 emboss");

    assert_eq!(visible_luma_bytes(dst.as_frame(), WIDTH, HEIGHT), expected);
    assert_eq!(convolution.metrics().selected_path, CvPathKind::DerivedLuma);
    assert_eq!(
        convolution.metrics().selected_backend,
        CvBackendKind::ScalarSpecialized
    );
    if cfg!(feature = "rayon") {
        assert_eq!(convolution.scratch_capacity_bytes(), 0);
        assert_eq!(convolution.metrics().counters.scratch_high_water_bytes, 0);
    } else {
        assert_eq!(
            convolution.metrics().selected_parallelism,
            CvParallelismKind::Serial
        );
        assert_eq!(convolution.metrics().worker_threads, 1);
        assert!(
            convolution.scratch_capacity_bytes() >= WIDTH * 3 + 3 * std::mem::size_of::<usize>()
        );
        assert_eq!(
            convolution.metrics().counters.scratch_high_water_bytes,
            convolution.scratch_capacity_bytes()
        );
    }
    assert_luma_padding(dst.as_frame(), WIDTH, HEIGHT, 0xA5);
}

fn expected_cross_sharpen_backend(_width: usize) -> CvBackendKind {
    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    if _width >= 10 && eidos_frame::neon_ready() {
        return eidos_frame::NEON_BACKEND;
    }
    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    if _width >= 10 && eidos_core::detected_x86_features().supports(eidos_core::X86Feature::Sse2) {
        return CvBackendKind::X86Sse2;
    }
    #[cfg(all(
        feature = "simd",
        not(any(
            all(
                feature = "neon",
                any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
            ),
            all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64"))
        ))
    ))]
    if _width >= 18 && eidos_frame::row_kernels::simd::is_preferred_u8_backend() {
        return CvBackendKind::PortableSimd;
    }
    CvBackendKind::ScalarSpecialized
}

#[cfg(feature = "rayon")]
#[test]
fn cross_sharpen_auto_route_is_backend_sensitive_and_exact() {
    const WIDTH: usize = 512;
    const HEIGHT: usize = 512;
    let pixels = (0..WIDTH * HEIGHT)
        .map(|index| (index.wrapping_mul(73).wrapping_add(index / WIDTH * 19) & 0xff) as u8)
        .collect::<Vec<_>>();
    let src = luma_src(WIDTH as u32, HEIGHT as u32, 7, &pixels);
    let mut serial_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 9);
    let mut auto_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 9);
    let config = ConvolutionConfig {
        kernel: &CROSS_SHARPEN_3X3,
        width: 3,
        height: 3,
        divisor: 1,
        offset: 0,
        border: BorderMode::Clamp,
        normalization: KernelNormalization::None,
    };
    let mut serial = ConvolveLuma::new(config).with_metrics_level(CvMetricsLevel::Summary);
    let mut auto = ConvolveLuma::new(config).with_metrics_level(CvMetricsLevel::Summary);
    let serial_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("serial pool");
    let parallel_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("parallel pool");

    serial_pool
        .install(|| {
            serial.apply(FrameToFrameArgs {
                src: (&src).into(),
                dst: &mut serial_dst,
            })
        })
        .expect("serial cross sharpen");
    parallel_pool
        .install(|| {
            auto.apply(FrameToFrameArgs {
                src: (&src).into(),
                dst: &mut auto_dst,
            })
        })
        .expect("automatic cross sharpen");

    assert_eq!(
        visible_luma_bytes(auto_dst.as_frame(), WIDTH, HEIGHT),
        visible_luma_bytes(serial_dst.as_frame(), WIDTH, HEIGHT)
    );
    assert_luma_padding(auto_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
    assert_eq!(
        auto.metrics().selected_backend,
        expected_cross_sharpen_backend(WIDTH)
    );
    let planned = planned_in(
        &parallel_pool,
        crate::convolution::CONVOLUTION_WORK_HINT,
        WIDTH,
        HEIGHT,
    );
    assert_eq!(auto.metrics().selected_parallelism, planned);
    assert_eq!(
        auto.metrics().worker_threads,
        if planned == CvParallelismKind::Rayon {
            2
        } else {
            1
        }
    );
}

#[test]
fn packed_3x3_convolution_keeps_derived_luma_ring_serial() {
    let src = FrameFixture::new(FixtureSize {
        width: 17,
        height: 11,
    })
    .format(FixtureFormat::Bgra)
    .stride_padding(5)
    .pattern(FixturePattern::DeterministicNoise {
        seed: 0xC0_6E_01,
        low: 0,
        high: 255,
    })
    .build()
    .expect("packed source");
    let mut dst = luma_dst(17, 11, 9);
    let mut convolution =
        ConvolveLumaF32::new(f32_plan()).with_metrics_level(CvMetricsLevel::Detailed);

    convolution
        .apply(FrameToFrameArgs {
            src: (&src).into(),
            dst: &mut dst,
        })
        .expect("packed convolution");

    assert_eq!(convolution.metrics().selected_path, CvPathKind::DerivedLuma);
    assert_eq!(
        convolution.metrics().selected_backend,
        CvBackendKind::ScalarSpecialized
    );
    assert_eq!(
        convolution.metrics().selected_parallelism,
        CvParallelismKind::Serial
    );
    assert_eq!(convolution.metrics().worker_threads, 1);
    assert!(convolution.scratch_capacity_bytes() >= 17 * 3);
    assert!(convolution.metrics().counters.scratch_high_water_bytes >= 17 * 3);
    assert_luma_padding(dst.as_frame(), 17, 11, 0xA5);
}

#[cfg(feature = "rayon")]
#[test]
fn convolution_native_and_yuyv_rows_match_serial_with_stride_padding() {
    const WIDTH: usize = 258;
    const HEIGHT: usize = 520;
    let serial_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("serial pool");
    let parallel_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("parallel pool");

    for format in [
        FixtureFormat::R8,
        FixtureFormat::Grey,
        FixtureFormat::Nv12,
        FixtureFormat::Yuyv,
    ] {
        let src = FrameFixture::new(FixtureSize {
            width: WIDTH as u32,
            height: HEIGHT as u32,
        })
        .format(format)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0xC0_6E_02,
            low: 0,
            high: 255,
        })
        .build()
        .expect("convolution source");

        let mut serial_i16_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 13);
        let mut parallel_i16_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 13);
        let mut serial_i16 = i16_convolution().with_metrics_level(CvMetricsLevel::Summary);
        let mut parallel_i16 = i16_convolution().with_metrics_level(CvMetricsLevel::Summary);
        serial_pool
            .install(|| {
                serial_i16.apply(FrameToFrameArgs {
                    src: (&src).into(),
                    dst: &mut serial_i16_dst,
                })
            })
            .expect("serial i16 convolution");
        parallel_pool
            .install(|| {
                parallel_i16.apply(FrameToFrameArgs {
                    src: (&src).into(),
                    dst: &mut parallel_i16_dst,
                })
            })
            .expect("parallel i16 convolution");
        assert_eq!(
            visible_luma_bytes(serial_i16_dst.as_frame(), WIDTH, HEIGHT),
            visible_luma_bytes(parallel_i16_dst.as_frame(), WIDTH, HEIGHT),
            "i16 serial/Rayon mismatch for {format:?}"
        );
        assert_eq!(
            serial_i16.metrics().selected_parallelism,
            CvParallelismKind::Serial
        );
        assert_eq!(serial_i16.metrics().worker_threads, 1);
        assert_eq!(
            parallel_i16.metrics().selected_parallelism,
            CvParallelismKind::Rayon
        );
        assert_eq!(parallel_i16.metrics().worker_threads, 2);
        // The Rayon rows take the serial rows' route (vector where the
        // build has one).
        assert_eq!(
            parallel_i16.metrics().selected_backend,
            serial_i16.metrics().selected_backend
        );
        assert_eq!(parallel_i16.scratch_capacity_bytes(), 0);
        assert_luma_padding(serial_i16_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
        assert_luma_padding(parallel_i16_dst.as_frame(), WIDTH, HEIGHT, 0xA5);

        let plan = f32_plan();
        let mut serial_f32_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 11);
        let mut parallel_f32_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 11);
        let mut serial_f32 =
            ConvolveLumaF32::new(plan.clone()).with_metrics_level(CvMetricsLevel::Summary);
        let mut parallel_f32 =
            ConvolveLumaF32::new(plan).with_metrics_level(CvMetricsLevel::Summary);
        serial_pool
            .install(|| {
                serial_f32.apply(FrameToFrameArgs {
                    src: (&src).into(),
                    dst: &mut serial_f32_dst,
                })
            })
            .expect("serial f32 convolution");
        parallel_pool
            .install(|| {
                parallel_f32.apply(FrameToFrameArgs {
                    src: (&src).into(),
                    dst: &mut parallel_f32_dst,
                })
            })
            .expect("parallel f32 convolution");
        assert_eq!(
            visible_luma_bytes(serial_f32_dst.as_frame(), WIDTH, HEIGHT),
            visible_luma_bytes(parallel_f32_dst.as_frame(), WIDTH, HEIGHT),
            "f32 serial/Rayon mismatch for {format:?}"
        );
        assert_eq!(
            serial_f32.metrics().selected_parallelism,
            CvParallelismKind::Serial
        );
        assert_eq!(serial_f32.metrics().worker_threads, 1);
        assert_eq!(
            parallel_f32.metrics().selected_parallelism,
            CvParallelismKind::Rayon
        );
        assert_eq!(parallel_f32.metrics().worker_threads, 2);
        // The Rayon rows take the serial rows' route.
        assert_eq!(
            parallel_f32.metrics().selected_backend,
            serial_f32.metrics().selected_backend
        );
        assert_eq!(parallel_f32.scratch_capacity_bytes(), 0);
        assert_luma_padding(serial_f32_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
        assert_luma_padding(parallel_f32_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
    }
}

#[cfg(feature = "rayon")]
#[test]
fn integral_f32_emboss_is_exact_across_serial_and_rayon_rows() {
    const WIDTH: usize = 258;
    const HEIGHT: usize = 520;
    let serial_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .expect("serial pool");
    let parallel_pool = rayon::ThreadPoolBuilder::new()
        .num_threads(2)
        .build()
        .expect("parallel pool");

    for (index, format) in [
        FixtureFormat::R8,
        FixtureFormat::Grey,
        FixtureFormat::Nv12,
        FixtureFormat::Yuyv,
    ]
    .into_iter()
    .enumerate()
    {
        let src = FrameFixture::new(FixtureSize {
            width: WIDTH as u32,
            height: HEIGHT as u32,
        })
        .format(format)
        .stride_padding(7)
        .pattern(FixturePattern::DeterministicNoise {
            seed: 0xE3B0_7700_u32.wrapping_add(index as u32),
            low: 0,
            high: 255,
        })
        .build()
        .expect("emboss Rayon source");
        let expected = frozen_f32_emboss_oracle(&materialized_luma_bytes(&src), WIDTH, HEIGHT);
        let mut serial_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 11);
        let mut parallel_dst = luma_dst(WIDTH as u32, HEIGHT as u32, 11);
        let mut serial =
            ConvolveLumaF32::new(emboss_f32_plan()).with_metrics_level(CvMetricsLevel::Summary);
        let mut parallel =
            ConvolveLumaF32::new(emboss_f32_plan()).with_metrics_level(CvMetricsLevel::Summary);

        serial_pool
            .install(|| {
                serial.apply(FrameToFrameArgs {
                    src: (&src).into(),
                    dst: &mut serial_dst,
                })
            })
            .expect("serial integral emboss");
        parallel_pool
            .install(|| {
                parallel.apply(FrameToFrameArgs {
                    src: (&src).into(),
                    dst: &mut parallel_dst,
                })
            })
            .expect("Rayon integral emboss");

        assert_eq!(
            visible_luma_bytes(serial_dst.as_frame(), WIDTH, HEIGHT),
            expected,
            "serial emboss mismatch for {format:?}"
        );
        assert_eq!(
            visible_luma_bytes(parallel_dst.as_frame(), WIDTH, HEIGHT),
            expected,
            "Rayon emboss mismatch for {format:?}"
        );
        assert_eq!(
            serial.metrics().selected_parallelism,
            CvParallelismKind::Serial
        );
        assert_eq!(serial.metrics().worker_threads, 1);
        assert_eq!(
            parallel.metrics().selected_parallelism,
            CvParallelismKind::Rayon
        );
        assert_eq!(parallel.metrics().worker_threads, 2);
        assert_eq!(
            parallel.metrics().selected_backend,
            CvBackendKind::ScalarSpecialized
        );
        assert_eq!(serial.scratch_capacity_bytes(), 0);
        assert_eq!(parallel.scratch_capacity_bytes(), 0);
        assert_luma_padding(serial_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
        assert_luma_padding(parallel_dst.as_frame(), WIDTH, HEIGHT, 0xA5);
    }
}

/// Generic clamp f32 kernels (the vector interior route where it applies,
/// scalar borders) against the frozen row-major f32 oracle at every tail.
#[test]
fn generic_f32_clamp_kernels_match_the_oracle_for_every_tail() {
    // (width, height, anchor x, anchor y, weights, scale, offset)
    type Case = (usize, usize, usize, usize, Vec<f32>, f32, f32);
    let kernels: [Case; 3] = [
        (
            3,
            3,
            1,
            1,
            vec![0.1, 0.2, 0.1, 0.2, 0.4, 0.2, 0.1, 0.2, 0.1],
            1.0,
            0.0,
        ),
        (
            4,
            2,
            2,
            0,
            vec![0.25, -0.5, 1.5, 0.75, 1.0, 0.5, -0.25, 0.125],
            0.375,
            2.5,
        ),
        (5, 1, 0, 0, vec![-1.5, 2.25, 0.5, 0.3, -0.7], 1.3, 127.5),
    ];
    for (kw, kh, ax, ay, kernel, scale, offset) in kernels {
        let plan = F32KernelPlan::new(F32KernelConfig {
            kernel: kernel.clone(),
            width: kw,
            height: kh,
            anchor_x: ax,
            anchor_y: ay,
            scale,
            offset,
            border: BorderMode::Clamp,
        })
        .expect("generic f32 plan");
        for width in (1..70).chain([257]) {
            let height = 4;
            let pixels: Vec<u8> = (0..width * height)
                .map(|index| match index % 13 {
                    0 => 0,
                    1 => 255,
                    _ => ((index * 37 + width) & 0xff) as u8,
                })
                .collect();
            let src = luma_src(width as u32, height as u32, 3, &pixels);
            let mut expected = vec![0u8; width * height];
            for y in 0..height {
                for x in 0..width {
                    let mut sum = 0.0f32;
                    for ky in 0..kh {
                        for kx in 0..kw {
                            sum += f32::from(oracle_sample(
                                &pixels,
                                width,
                                height,
                                BorderMode::Clamp,
                                x as i32 + kx as i32 - ax as i32,
                                y as i32 + ky as i32 - ay as i32,
                            )) * kernel[ky * kw + kx];
                        }
                    }
                    expected[y * width + x] =
                        sum.mul_add(scale, offset).round().clamp(0.0, 255.0) as u8;
                }
            }
            let mut dst = luma_dst(width as u32, height as u32, 7);
            let mut op = ConvolveLumaF32::new(plan.clone());
            op.apply(FrameToFrameArgs {
                src: (&src).into(),
                dst: &mut dst,
            })
            .expect("generic f32 convolution");
            assert_eq!(
                visible_luma_bytes(dst.as_frame(), width, height),
                expected,
                "{kw}x{kh} width {width}"
            );
            assert_luma_padding(dst.as_frame(), width, height, 0xA5);
        }
    }
}

/// Times a generic 3x3 f32 kernel at 1920x1080; run with `--ignored`.
#[test]
#[ignore]
#[allow(clippy::print_stdout)] // manual timing output
fn time_generic_f32_convolution() {
    let (width, height) = (1920usize, 1080usize);
    let pixels: Vec<u8> = (0..width * height)
        .map(|i| (i * 37 + i / 7) as u8)
        .collect();
    let src = luma_src(width as u32, height as u32, 0, &pixels);
    let mut dst = luma_dst(width as u32, height as u32, 0);
    let plan = F32KernelPlan::new(F32KernelConfig {
        kernel: vec![0.1, 0.2, 0.1, 0.2, 0.4, 0.2, 0.1, 0.2, 0.1],
        width: 3,
        height: 3,
        anchor_x: 1,
        anchor_y: 1,
        scale: 1.0,
        offset: 0.0,
        border: BorderMode::Clamp,
    })
    .expect("plan");
    let mut op = ConvolveLumaF32::new(plan);
    let mut samples = Vec::new();
    for _ in 0..15 {
        let start = std::time::Instant::now();
        for _ in 0..5 {
            op.apply(FrameToFrameArgs {
                src: (&src).into(),
                dst: &mut dst,
            })
            .expect("convolution");
        }
        samples.push(start.elapsed().as_nanos() / 5);
    }
    samples.sort_unstable();
    println!(
        "generic f32 3x3 median ns {} backend {:?}",
        samples[samples.len() / 2],
        op.metrics().selected_backend
    );
}
