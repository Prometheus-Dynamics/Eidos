use super::*;

/// Whether this build runs the DoG vertical pass on the vector layer rather
/// than the hand-written x86 or NEON kernels.
const VECTOR_DOG: bool = !cfg!(any(
    all(
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    ),
    all(
        feature = "neon",
        any(
            target_arch = "aarch64",
            all(target_arch = "arm", target_os = "linux")
        )
    )
));

fn dog_1_2(src: &FrameLease, width: usize, height: usize) -> (Vec<u8>, CvBackendKind) {
    let mut dst = luma_dst(width as u32, height as u32, 3);
    let mut op = DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
        small_radius: 1,
        large_radius: 2,
        border: BorderMode::Clamp,
    })
    .with_metrics_level(CvMetricsLevel::Summary);
    op.apply(FrameToFrameArgs {
        src: src.into(),
        dst: &mut dst,
    })
    .expect("dog");
    assert_luma_padding(dst.as_frame(), width, height, 0xA5);
    (
        visible_luma_bytes(dst.as_frame(), width, height),
        op.metrics().selected_backend,
    )
}

#[test]
fn dog_1_2_matches_oracle_for_every_layout_and_tail_width() {
    crate::accel::conform_all(
        &[
            (
                "eidos.filter.difference_of_gaussians",
                daedalus_accel::Backend::Neon32,
            ),
            (
                "eidos.filter.difference_of_gaussians",
                daedalus_accel::Backend::Rvv,
            ),
            (
                "eidos.filter.difference_of_gaussians",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.filter.difference_of_gaussians",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.filter.difference_of_gaussians",
                daedalus_accel::Backend::X86Sse2,
            ),
        ],
        || {
            let layouts = [
                FixtureFormat::R8,
                FixtureFormat::Nv12,
                FixtureFormat::Yuyv,
                FixtureFormat::Bgr3,
                FixtureFormat::Rgba,
            ];
            for width in (1..=70usize).chain([130, 257]) {
                for format in layouts {
                    if format == FixtureFormat::Nv12 && width % 2 == 1 {
                        continue;
                    }
                    let height = if format == FixtureFormat::Nv12 {
                        2 + 2 * (width % 3)
                    } else {
                        1 + width % 6
                    };
                    let src = FrameFixture::new(FixtureSize {
                        width: width as u32,
                        height: height as u32,
                    })
                    .format(format)
                    .stride_padding(5)
                    .pattern(FixturePattern::DeterministicNoise {
                        seed: 0xD06_0000 ^ (width * 13 + format as usize) as u32,
                        low: 0,
                        high: 255,
                    })
                    .build()
                    .expect("DoG source");
                    let luma = materialized_luma_bytes(&src);
                    let (output, backend) = dog_1_2(&src, width, height);
                    assert_eq!(
                        output,
                        dog_clamp_oracle(&luma, width, height, 1, 2),
                        "{format:?} {width}x{height}"
                    );
                    if VECTOR_DOG {
                        assert_eq!(
                            backend,
                            expected_lane_rows_backend(width, 0, width),
                            "{format:?} {width}x{height}"
                        );
                    }
                }
            }
        },
    );
}

/// Extremes: the large sum's `u16` range (all 255) and the largest
/// small-minus-large differences (isolated bright and dark pixels).
#[test]
fn dog_1_2_matches_oracle_at_edge_values() {
    crate::accel::conform_all(
        &[
            (
                "eidos.filter.difference_of_gaussians",
                daedalus_accel::Backend::Neon32,
            ),
            (
                "eidos.filter.difference_of_gaussians",
                daedalus_accel::Backend::Rvv,
            ),
            (
                "eidos.filter.difference_of_gaussians",
                daedalus_accel::Backend::Neon64,
            ),
            (
                "eidos.filter.difference_of_gaussians",
                daedalus_accel::Backend::X86Avx2,
            ),
            (
                "eidos.filter.difference_of_gaussians",
                daedalus_accel::Backend::X86Sse2,
            ),
        ],
        || {
            let (width, height) = (69usize, 7usize);
            for pattern in 0..5usize {
                let pixels: Vec<u8> = (0..width * height)
                    .map(|index| {
                        let (x, y) = (index % width, index / width);
                        match pattern {
                            0 => 255,
                            1 => 0,
                            2 => u8::from((x + y) % 2 == 0) * 255,
                            3 => u8::from(x % 5 == 2 && y % 3 == 1) * 255,
                            _ => 255 - u8::from(x % 4 == 1 && y % 2 == 1) * 255,
                        }
                    })
                    .collect();
                let src = luma_src(width as u32, height as u32, 2, &pixels);
                let (output, _) = dog_1_2(&src, width, height);
                assert_eq!(
                    output,
                    dog_clamp_oracle(&pixels, width, height, 1, 2),
                    "pattern {pattern}"
                );
            }
        },
    );
}
