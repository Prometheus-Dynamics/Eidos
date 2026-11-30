use super::*;

/// NV12 and GREY match R8 byte for byte at every tail width, with and
/// without subsampling, and the label follows the output-pass registers.
#[test]
fn fast_guided_layouts_agree_and_label_follows_output_registers() {
    for subsampling in [1, 4] {
        let config = FastGuidedFilterConfig {
            radius: 2,
            epsilon: 64.0,
            subsampling,
            border: BorderMode::Clamp,
        };
        for width in (2..=70usize).step_by(2).chain([130, 258]) {
            let height = 4 + width % 3 * 2;
            let run = |format: FixtureFormat| {
                let src = FrameFixture::new(FixtureSize {
                    width: width as u32,
                    height: height as u32,
                })
                .format(format)
                .stride_padding(4)
                .pattern(FixturePattern::DeterministicNoise {
                    seed: 0x6D1D_0000 ^ width as u32,
                    low: 0,
                    high: 255,
                })
                .build()
                .expect("guided source");
                let mut dst = luma_dst(width as u32, height as u32, 3);
                let mut op =
                    FastGuidedFilter::new(config).with_metrics_level(CvMetricsLevel::Summary);
                op.apply(FrameToFrameArgs {
                    src: (&src).into(),
                    dst: &mut dst,
                })
                .expect("guided");
                assert_luma_padding(dst.as_frame(), width, height, 0xA5);
                (
                    visible_luma_bytes(dst.as_frame(), width, height),
                    op.metrics().selected_backend,
                )
            };
            let (expected, backend) = run(FixtureFormat::R8);
            for format in [FixtureFormat::Grey, FixtureFormat::Nv12] {
                assert_eq!(run(format).0, expected, "{format:?} {width} /{subsampling}");
            }
            assert_eq!(
                backend,
                expected_lane_rows_backend(width, 0, width),
                "{width} /{subsampling}"
            );
        }
    }
}
