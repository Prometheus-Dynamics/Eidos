use super::*;

fn cross_sharpen_f32() -> ConvolveLumaF32 {
    f32_op(
        vec![0.0, -1.0, 0.0, -1.0, 5.0, -1.0, 0.0, -1.0, 0.0],
        1.0,
        0.0,
    )
}

fn f32_op(kernel: Vec<f32>, scale: f32, offset: f32) -> ConvolveLumaF32 {
    let plan = F32KernelPlan::new(F32KernelConfig {
        kernel,
        width: 3,
        height: 3,
        anchor_x: 1,
        anchor_y: 1,
        scale,
        offset,
        border: BorderMode::Clamp,
    })
    .expect("3x3 f32 plan");
    ConvolveLumaF32::new(plan).with_metrics_level(CvMetricsLevel::Summary)
}

fn run(src: &FrameLease, width: usize, height: usize) -> (Vec<u8>, CvBackendKind) {
    run_op(cross_sharpen_f32(), src, width, height)
}

fn run_op(
    mut op: ConvolveLumaF32,
    src: &FrameLease,
    width: usize,
    height: usize,
) -> (Vec<u8>, CvBackendKind) {
    let mut dst = luma_dst(width as u32, height as u32, 3);
    op.apply(FrameToFrameArgs {
        src: src.into(),
        dst: &mut dst,
    })
    .expect("f32 cross sharpen");
    assert_luma_padding(dst.as_frame(), width, height, 0xA5);
    (
        visible_luma_bytes(dst.as_frame(), width, height),
        op.metrics().selected_backend,
    )
}

/// YUYV decodes its luma rows and then matches the native route byte for
/// byte and label for label, at every tail width and at the extremes.
#[test]
fn yuyv_f32_cross_sharpen_matches_native_luma_route() {
    for width in (1..=70usize).chain([130, 257]) {
        let height = 1 + width % 5;
        for pattern in [
            FixturePattern::DeterministicNoise {
                seed: 0xC5_0000 ^ width as u32,
                low: 0,
                high: 255,
            },
            FixturePattern::Checkerboard {
                tile: 1,
                low: 0,
                high: 255,
            },
        ] {
            let src = FrameFixture::new(FixtureSize {
                width: width as u32,
                height: height as u32,
            })
            .format(FixtureFormat::Yuyv)
            .stride_padding(6)
            .pattern(pattern)
            .build()
            .expect("YUYV source");
            let luma = materialized_luma_bytes(&src);
            let native = luma_src(width as u32, height as u32, 1, &luma);
            let (expected, native_backend) = run(&native, width, height);
            let (output, backend) = run(&src, width, height);
            assert_eq!(output, expected, "{width}x{height}");
            assert_eq!(backend, native_backend, "{width}x{height}");
        }
    }
}

/// The box and a non-uniform smoothing kernel on YUYV match the native luma
/// route byte for byte and label for label, at every tail width.
#[test]
fn yuyv_f32_smoothing_matches_native_luma_route() {
    let kernels: [(Vec<f32>, f32, f32); 2] = [
        (vec![1.0 / 9.0; 9], 1.0, 0.0),
        (vec![0.1, 0.2, 0.1, 0.2, 0.4, 0.2, 0.1, 0.2, 0.1], 1.0, -3.5),
    ];
    for (kernel, scale, offset) in kernels {
        for width in (1..=70usize).chain([130, 257]) {
            let height = 1 + width % 5;
            let src = FrameFixture::new(FixtureSize {
                width: width as u32,
                height: height as u32,
            })
            .format(FixtureFormat::Yuyv)
            .stride_padding(6)
            .pattern(FixturePattern::DeterministicNoise {
                seed: 0x5E_0000 ^ width as u32,
                low: 0,
                high: 255,
            })
            .build()
            .expect("YUYV source");
            let luma = materialized_luma_bytes(&src);
            let native = luma_src(width as u32, height as u32, 1, &luma);
            let (expected, native_backend) = run_op(
                f32_op(kernel.clone(), scale, offset),
                &native,
                width,
                height,
            );
            let (output, backend) =
                run_op(f32_op(kernel.clone(), scale, offset), &src, width, height);
            assert_eq!(output, expected, "{width}x{height}");
            assert_eq!(backend, native_backend, "{width}x{height}");
        }
    }
}
