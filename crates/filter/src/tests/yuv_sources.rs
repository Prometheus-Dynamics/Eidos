//! NV21, I420, YU12, YV12 and UYVY sources filter exactly as an R8 frame of
//! their luma does, on every route the size reaches.

use super::*;
use eidos_test_fixtures::yuv_frame_with_luma;

const FORMATS: [FourCc; 5] = [
    FourCc::NV21,
    FourCc::I420,
    FourCc::YU12,
    FourCc::YV12,
    FourCc::UYVY,
];

fn luma_pattern(width: usize, height: usize) -> Vec<u8> {
    (0..width * height)
        .map(|i| {
            let (x, y) = (i % width, i / width);
            ((x * 7 + y * 13) ^ (x * y * 3)) as u8
        })
        .collect()
}

type LumaOp = Box<dyn FnMut(&FrameLease, &mut LumaFrame) -> eidos_core::EidosResult<()>>;

/// Runs `op` on `src` into a fresh luma frame and returns the visible bytes.
fn luma_out(
    src: &FrameLease,
    op: &mut dyn FnMut(&FrameLease, &mut LumaFrame) -> eidos_core::EidosResult<()>,
) -> Vec<u8> {
    let descriptor = src.descriptor();
    let mut dst = luma_dst(descriptor.width, descriptor.height, 3);
    op(src, &mut dst).expect("op");
    visible_luma_bytes(
        dst.as_frame(),
        descriptor.width as usize,
        descriptor.height as usize,
    )
}

#[test]
fn yuv_sources_filter_like_their_luma() {
    // Wide enough for the vector rows, tall enough for the row rings.
    let (width, height) = (70u32, 18u32);
    let luma = luma_pattern(width as usize, height as usize);
    let reference = luma_src(width, height, 0, &luma);
    let blur = |radius, border| BlurConfig { radius, border };
    let mut ops: Vec<(String, LumaOp)> = Vec::new();
    for border in [BorderMode::Clamp, BorderMode::Reflect101] {
        for radius in 1..=3 {
            ops.push((
                format!("box r{radius} {border:?}"),
                Box::new(move |src, dst| {
                    BoxBlur::new(blur(radius, border)).apply(FrameToFrameArgs {
                        src: src.into(),
                        dst,
                    })
                }),
            ));
            ops.push((
                format!("gaussian r{radius} {border:?}"),
                Box::new(move |src, dst| {
                    GaussianBlur::new(blur(radius, border)).apply(FrameToFrameArgs {
                        src: src.into(),
                        dst,
                    })
                }),
            ));
            ops.push((
                format!("median r{radius} {border:?}"),
                Box::new(move |src, dst| {
                    MedianBlur::new(blur(radius, border)).apply(FrameToFrameArgs {
                        src: src.into(),
                        dst,
                    })
                }),
            ));
        }
        for mode in [
            LocalFilterMode::Min,
            LocalFilterMode::Max,
            LocalFilterMode::Median,
            LocalFilterMode::Range,
        ] {
            for radius in [1, 2] {
                ops.push((
                    format!("local {mode:?} r{radius} {border:?}"),
                    Box::new(move |src, dst| {
                        LocalFilter::new(LocalFilterConfig {
                            radius,
                            mode,
                            border,
                        })
                        .apply(FrameToFrameArgs {
                            src: src.into(),
                            dst,
                        })
                    }),
                ));
            }
        }
        for radius in [1, 2] {
            ops.push((
                format!("speckle r{radius} {border:?}"),
                Box::new(move |src, dst| {
                    SpeckleDenoise::new(SpeckleDenoiseConfig {
                        radius,
                        threshold: 20,
                        border,
                    })
                    .apply(FrameToFrameArgs {
                        src: src.into(),
                        dst,
                    })
                }),
            ));
            ops.push((
                format!("bilateral r{radius} {border:?}"),
                Box::new(move |src, dst| {
                    BilateralFilter::new(BilateralConfig {
                        radius,
                        spatial_sigma: 2.0,
                        range_sigma: 30.0,
                        border,
                        spatial_support: BilateralSpatialSupport::Square,
                    })
                    .apply(FrameToFrameArgs {
                        src: src.into(),
                        dst,
                    })
                }),
            ));
        }
        ops.push((
            format!("dog {border:?}"),
            Box::new(move |src, dst| {
                DifferenceOfGaussians::new(DifferenceOfGaussiansConfig {
                    small_radius: 1,
                    large_radius: 2,
                    border,
                })
                .apply(FrameToFrameArgs {
                    src: src.into(),
                    dst,
                })
            }),
        ));
    }

    for (name, op) in &mut ops {
        let expected = luma_out(&reference, op.as_mut());
        for fourcc in FORMATS {
            let src = yuv_frame_with_luma(fourcc, width, height, &luma).expect("source");
            assert_eq!(luma_out(&src, op.as_mut()), expected, "{name} on {fourcc}");
        }
    }
}

#[test]
fn yuv_sources_edge_like_their_luma() {
    let (width, height) = (70u32, 18u32);
    let luma = luma_pattern(width as usize, height as usize);
    let reference = luma_src(width, height, 0, &luma);
    let run = |src: &FrameLease, config: EdgeConfig| {
        let mut dst = edge_dst(width, height, 5);
        EdgeLuma::new(config)
            .apply(EdgeArgs {
                src: src.into(),
                dst: &mut dst,
            })
            .expect("edges");
        visible_luma_bytes(dst.as_frame(), width as usize, height as usize)
    };
    for border in [BorderMode::Clamp, BorderMode::Reflect101] {
        for kernel in [
            EdgeKernel::Sobel,
            EdgeKernel::Laplacian,
            EdgeKernel::Scharr,
            EdgeKernel::Prewitt,
            EdgeKernel::Roberts,
        ] {
            let config = EdgeConfig { kernel, border };
            let expected = run(&reference, config);
            for fourcc in FORMATS {
                let src = yuv_frame_with_luma(fourcc, width, height, &luma).expect("source");
                assert_eq!(
                    run(&src, config),
                    expected,
                    "{kernel:?} {border:?} on {fourcc}"
                );
            }
        }
    }
}
