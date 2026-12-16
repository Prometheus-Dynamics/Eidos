use super::*;

const LAYOUTS: [FixtureFormat; 6] = [
    FixtureFormat::R8,
    FixtureFormat::Nv12,
    FixtureFormat::Yuyv,
    FixtureFormat::Rgb3,
    FixtureFormat::Bgr3,
    FixtureFormat::Bgra,
];

fn gradient_widths() -> impl Iterator<Item = usize> {
    (1..=70).chain([130, 257])
}

fn run_gradient(
    src: &FrameLease,
    config: EdgeConfig,
    width: usize,
    height: usize,
) -> (Vec<u8>, Vec<u8>, CvBackendKind) {
    let mut magnitude = edge_dst(width as u32, height as u32, 3);
    let mut orientation = luma_dst(width as u32, height as u32, 5);
    let mut op = GradientOutput::new(config);
    op.apply(GradientOutputArgs {
        src: src.into(),
        magnitude: &mut magnitude,
        orientation: Some(&mut orientation),
    })
    .expect("gradient output");
    assert_luma_padding(magnitude.as_frame(), width, height, 0xA5);
    assert_luma_padding(orientation.as_frame(), width, height, 0xA5);
    (
        visible_luma_bytes(magnitude.as_frame(), width, height),
        visible_luma_bytes(orientation.as_frame(), width, height),
        op.metrics().selected_backend,
    )
}

/// The orientation of every pixel from `atan2` directly: per quadrant for
/// gradients inside the bucket table (the formulas it was built from), on
/// the signed components outside it and on the axes.
fn orientation_oracle(src: &[u8], width: usize, height: usize, kernel: EdgeKernel) -> Vec<u8> {
    let (kx, ky) = match kernel {
        EdgeKernel::Sobel => (&SOBEL_X, &SOBEL_Y),
        EdgeKernel::Prewitt => (&PREWITT_X, &PREWITT_Y),
        EdgeKernel::Scharr => (&SCHARR_X, &SCHARR_Y),
        _ => unreachable!("orientation needs a directional kernel"),
    };
    let pi = core::f32::consts::PI;
    let scale = 255.0 / (pi * 2.0);
    let mut out = vec![0; width * height];
    for y in 0..height {
        for x in 0..width {
            let (gx, gy) = gradient_components_oracle(src, width, height, x, y, kx, ky);
            let (gx, gy) = (gx as f32, gy as f32);
            let inside = gx.abs().max(gy.abs()) <= 1020.0;
            out[y * width + x] = if gx == 0.0 && gy == 0.0 {
                0
            } else if gx == 0.0 || gy == 0.0 || !inside {
                ((gy.atan2(gx) + pi) * scale).round() as u8
            } else {
                let theta = gy.abs().atan2(gx.abs());
                match (gx > 0.0, gy > 0.0) {
                    (true, true) => ((theta + pi) * scale).round() as u8,
                    (true, false) => ((pi - theta) * scale).round() as u8,
                    (false, true) => ((pi * 2.0 - theta) * scale).round() as u8,
                    (false, false) => (theta * scale).round() as u8,
                }
            };
        }
    }
    out
}

/// Magnitude matches the luma oracle for every layout and tail width,
/// native orientation matches the `atan2` oracle, and derived layouts match
/// the orientation of their materialized luma.
#[test]
fn gradient_output_matches_oracles_for_every_layout_and_width() {
    crate::accel::conform_all(
        &[
            (
                "eidos.filter.compute_gradient",
                daedalus_accel::Backend::Neon32,
            ),
            (
                "eidos.filter.compute_gradient",
                daedalus_accel::Backend::Rvv,
            ),
            (
                "eidos.filter.compute_gradient",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.filter.compute_gradient",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.filter.compute_gradient",
                daedalus_accel::Backend::X86Sse2,
            ),
            ("eidos.filter.canny", daedalus_accel::Backend::Neon32),
            ("eidos.filter.canny", daedalus_accel::Backend::Rvv),
            ("eidos.filter.canny", daedalus_accel::Backend::Neon64),
            ("eidos.filter.canny", daedalus_accel::Backend::X86Avx2),
            ("eidos.filter.canny", daedalus_accel::Backend::X86Sse2),
        ],
        || {
            for config in [
                EdgeConfig::sobel(),
                EdgeConfig::prewitt(),
                EdgeConfig::scharr(),
            ] {
                for width in gradient_widths() {
                    for format in LAYOUTS {
                        if format == FixtureFormat::Nv12 && width % 2 == 1 {
                            continue;
                        }
                        let height = if format == FixtureFormat::Nv12 {
                            2 + width % 4
                        } else {
                            1 + width % 4
                        };
                        let src = FrameFixture::new(FixtureSize {
                            width: width as u32,
                            height: height as u32,
                        })
                        .format(format)
                        .stride_padding(7)
                        .pattern(FixturePattern::DeterministicNoise {
                            seed: 0x6AD0_0000 ^ (width * 31 + format as usize * 7) as u32,
                            low: 0,
                            high: 255,
                        })
                        .build()
                        .expect("gradient source");
                        let luma = materialized_luma_bytes(&src);
                        let (magnitude, orientation, backend) =
                            run_gradient(&src, config, width, height);
                        let context = format!("{:?} {format:?} {width}x{height}", config.kernel);
                        assert_eq!(
                            magnitude,
                            edge_kernel_oracle(&luma, width, height, config.kernel),
                            "{context}"
                        );
                        let reference = luma_src(width as u32, height as u32, 0, &luma);
                        let (_, native_orientation, _) =
                            run_gradient(&reference, config, width, height);
                        assert_eq!(orientation, native_orientation, "{context}");
                        assert_eq!(
                            native_orientation,
                            orientation_oracle(&luma, width, height, config.kernel),
                            "{context}"
                        );
                        if crate::edges::vector_layer_gradients() {
                            assert_eq!(
                                backend,
                                expected_lane_rows_backend(width, 1, width.saturating_sub(1)),
                                "{context}"
                            );
                        }
                    }
                }
            }
        },
    );
}

/// Every magnitude extreme: flat, full-range steps and alternating columns.
#[test]
fn gradient_output_matches_oracle_at_edge_values() {
    let width = 67usize;
    let height = 5usize;
    for pattern in 0..4usize {
        let pixels: Vec<u8> = (0..width * height)
            .map(|index| {
                let (x, y) = (index % width, index / width);
                match pattern {
                    0 => 255,
                    1 => {
                        if x % 2 == 0 {
                            0
                        } else {
                            255
                        }
                    }
                    2 => {
                        if (x + y) % 2 == 0 {
                            255
                        } else {
                            0
                        }
                    }
                    _ => {
                        if y % 2 == 0 {
                            0
                        } else {
                            255
                        }
                    }
                }
            })
            .collect();
        let src = luma_src(width as u32, height as u32, 3, &pixels);
        for config in [
            EdgeConfig::sobel(),
            EdgeConfig::prewitt(),
            EdgeConfig::scharr(),
        ] {
            let (magnitude, _, _) = run_gradient(&src, config, width, height);
            assert_eq!(
                magnitude,
                edge_kernel_oracle(&pixels, width, height, config.kernel),
                "{:?} pattern {pattern}",
                config.kernel
            );
        }
    }
}
