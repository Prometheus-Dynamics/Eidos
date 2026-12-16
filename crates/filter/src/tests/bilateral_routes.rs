use super::*;

/// Whether this build and machine run the fixed-point bilateral interior on
/// the vector layer (see `bilateral_vector_route`).
fn vector_route() -> bool {
    let (_, lanes) = dispatched_vector_backend();
    cfg!(all(
        feature = "neon",
        any(
            target_arch = "aarch64",
            all(target_arch = "arm", target_os = "linux")
        )
    )) || (cfg!(all(
        feature = "x86",
        any(target_arch = "x86", target_arch = "x86_64")
    )) && lanes >= 32)
}

/// Every layout matches the same filter on its materialized luma, and the
/// label follows the columns the interior registers wrote.
#[test]
fn bilateral_radius_one_matches_luma_route_and_label_for_every_layout() {
    let layouts = [
        FixtureFormat::R8,
        FixtureFormat::Nv12,
        FixtureFormat::Yuyv,
        FixtureFormat::Bgr3,
        FixtureFormat::Rgba,
    ];
    for spatial_support in [
        BilateralSpatialSupport::Disc,
        BilateralSpatialSupport::Square,
    ] {
        let config = BilateralConfig {
            radius: 1,
            spatial_sigma: 1.5,
            range_sigma: 16.0,
            border: BorderMode::Clamp,
            spatial_support,
        };
        for width in (1..=70usize).chain([133, 256]) {
            for format in layouts {
                if format == FixtureFormat::Nv12 && width % 2 == 1 {
                    continue;
                }
                let height = if format == FixtureFormat::Nv12 {
                    4
                } else {
                    1 + width % 4
                };
                let src = FrameFixture::new(FixtureSize {
                    width: width as u32,
                    height: height as u32,
                })
                .format(format)
                .stride_padding(3)
                .pattern(FixturePattern::DeterministicNoise {
                    seed: 0xB11A_0000 ^ (width * 11 + format as usize) as u32,
                    low: 0,
                    high: 255,
                })
                .build()
                .expect("bilateral source");
                let luma = materialized_luma_bytes(&src);
                let run = |src: &FrameLease| {
                    let mut dst = luma_dst(width as u32, height as u32, 2);
                    let mut op =
                        BilateralFilter::new(config).with_metrics_level(CvMetricsLevel::Summary);
                    op.apply(FrameToFrameArgs {
                        src: src.into(),
                        dst: &mut dst,
                    })
                    .expect("bilateral");
                    assert_luma_padding(dst.as_frame(), width, height, 0xA5);
                    (
                        visible_luma_bytes(dst.as_frame(), width, height),
                        op.metrics().selected_backend,
                    )
                };
                let (output, backend) = run(&src);
                let (expected, _) = run(&luma_src(width as u32, height as u32, 0, &luma));
                let context = format!("{spatial_support:?} {format:?} {width}x{height}");
                assert_eq!(output, expected, "{context}");
                let expected_backend = if vector_route() {
                    expected_lane_rows_backend(width, 1, width.saturating_sub(1))
                } else {
                    CvBackendKind::ScalarSpecialized
                };
                assert_eq!(backend, expected_backend, "{context}");
            }
        }
    }
}
