//! Non-Clamp borders on the Clamp kernels (`border_pad`) against the per-tap
//! routes they replace. Each oracle calls the op's serial non-Clamp row
//! router directly, which still samples every tap through `sample_luma`.

use super::*;
use crate::blur::baseline::{
    GaussianStageTimings, blur_rows, gaussian_blur_rows, local_filter_rows, median_blur_rows,
};
use crate::{
    BlurConfig, BoxBlur, ConvolutionConfig, ConvolveLuma, ConvolveLumaF32, F32KernelConfig,
    F32KernelPlan, GaussianBlur, KernelNormalization, LocalFilter, LocalFilterConfig,
    LocalFilterMode, MedianBlur,
};
use eidos_frame::{LumaRows, LumaSource};

const BORDERS: [BorderMode; 5] = [
    BorderMode::Constant(7),
    BorderMode::Transparent,
    BorderMode::Mirror,
    BorderMode::Repeat,
    BorderMode::Reflect101,
];

/// Odd, even, one-pixel and kernel-smaller-than-frame sizes.
const SIZES: [(u32, u32); 9] = [
    (1, 1),
    (2, 1),
    (1, 3),
    (3, 2),
    (4, 4),
    (5, 4),
    (7, 9),
    (16, 11),
    (33, 17),
];

static SMOOTH3: [i16; 9] = [1, 2, 1, 2, 4, 2, 1, 2, 1];
static SHARPEN5: [i16; 25] = [
    0, 0, -1, 0, 0, //
    0, -1, -2, -1, 0, //
    -1, -2, 16, -2, -1, //
    0, -1, -2, -1, 0, //
    0, 0, -1, 0, 0,
];

fn noise(width: u32, height: u32, seed: u64) -> Vec<u8> {
    let mut state = seed | 1;
    (0..width as usize * height as usize)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 24) as u8
        })
        .collect()
}

fn source(width: u32, height: u32, seed: u64) -> FrameLease {
    luma_src(width, height, 0, &noise(width, height, seed))
}

fn visible_bytes(frame: &FrameLease, width: u32, height: u32) -> Vec<u8> {
    let rows = frame.visible_rows(0).expect("rows");
    let mut out = Vec::with_capacity(width as usize * height as usize);
    for y in 0..height as usize {
        out.extend_from_slice(&rows.row(y).expect("row").data()[..width as usize]);
    }
    out
}

/// Runs `actual` and `oracle` on one source and asserts the outputs match.
fn assert_matches(
    label: &str,
    (width, height): (u32, u32),
    src: &FrameLease,
    actual: impl FnOnce(&FrameLease, &mut LumaFrame) -> EidosResult<()>,
    oracle: impl FnOnce(LumaSource<'_>, &mut FrameLease) -> EidosResult<()>,
) {
    let mut got = luma_dst(width, height, 0);
    actual(src, &mut got).unwrap_or_else(|err| panic!("{label}: padded route: {err:?}"));
    let mut want = luma_dst(width, height, 0);
    let rows = luma_source(src, LumaPolicy::PreferNative).expect("source");
    oracle(rows, want.as_frame_mut()).unwrap_or_else(|err| panic!("{label}: oracle: {err:?}"));
    assert_eq!(
        visible_bytes(got.as_frame(), width, height),
        visible_bytes(want.as_frame(), width, height),
        "{label}: padded route differs from the per-tap route ({width}x{height})",
    );
}

fn oracle_rows(src: LumaSource<'_>) -> EidosResult<LumaRows<'_>> {
    src.rows()
}

#[test]
fn box_blur_padded_borders_match_per_tap_route() {
    for radius in 1..=3 {
        for border in BORDERS {
            for (index, size) in SIZES.into_iter().enumerate() {
                let src = source(size.0, size.1, 11 + index as u64);
                let config = BlurConfig { radius, border };
                assert_matches(
                    &format!("box r{radius} {border:?}"),
                    size,
                    &src,
                    |src, dst| {
                        BoxBlur::new(config).apply(FrameToFrameArgs {
                            src: src.into(),
                            dst,
                        })
                    },
                    |src, dst| {
                        blur_rows(
                            config,
                            &oracle_rows(src)?,
                            dst,
                            &mut Vec::new(),
                            &mut Vec::new(),
                            &mut Vec::new(),
                            &mut Vec::new(),
                            &mut Vec::new(),
                            &mut Vec::new(),
                            &mut Vec::new(),
                        )
                        .map(|_| ())
                    },
                );
            }
        }
    }
}

#[test]
fn gaussian_padded_borders_match_per_tap_route() {
    for radius in 1..=4 {
        for border in BORDERS {
            for (index, size) in SIZES.into_iter().enumerate() {
                let src = source(size.0, size.1, 23 + index as u64);
                let config = BlurConfig { radius, border };
                assert_matches(
                    &format!("gaussian r{radius} {border:?}"),
                    size,
                    &src,
                    |src, dst| {
                        GaussianBlur::new(config).apply(FrameToFrameArgs {
                            src: src.into(),
                            dst,
                        })
                    },
                    |src, dst| {
                        gaussian_blur_rows(
                            config,
                            &oracle_rows(src)?,
                            dst,
                            &mut Vec::new(),
                            &mut Vec::new(),
                            &mut Vec::new(),
                            &mut Vec::new(),
                            &mut Vec::new(),
                            &mut Vec::new(),
                            &mut Vec::new(),
                            &mut Vec::new(),
                            &mut Default::default(),
                            &mut GaussianStageTimings::new(false),
                        )
                    },
                );
            }
        }
    }
}

#[test]
fn local_padded_borders_match_per_tap_route() {
    let modes = [
        LocalFilterMode::Min,
        LocalFilterMode::Max,
        LocalFilterMode::Median,
        LocalFilterMode::Mean,
        LocalFilterMode::Range,
        LocalFilterMode::Rank { rank: 3 },
    ];
    for radius in 1..=3 {
        for mode in modes {
            for border in BORDERS {
                for (index, size) in SIZES.into_iter().enumerate() {
                    let src = source(size.0, size.1, 37 + index as u64);
                    let config = LocalFilterConfig {
                        radius,
                        mode,
                        border,
                    };
                    assert_matches(
                        &format!("local r{radius} {mode:?} {border:?}"),
                        size,
                        &src,
                        |src, dst| {
                            LocalFilter::new(config).apply(FrameToFrameArgs {
                                src: src.into(),
                                dst,
                            })
                        },
                        |src, dst| {
                            let mut rows = dst.visible_rows_mut(0)?;
                            local_filter_rows(
                                config,
                                &oracle_rows(src)?,
                                &mut rows,
                                &mut Vec::new(),
                                &mut Vec::new(),
                            )
                        },
                    );
                }
            }
        }
    }
}

#[test]
fn median_padded_borders_match_per_tap_route() {
    for radius in 1..=3 {
        for border in BORDERS {
            for (index, size) in SIZES.into_iter().enumerate() {
                let src = source(size.0, size.1, 53 + index as u64);
                let config = BlurConfig { radius, border };
                assert_matches(
                    &format!("median r{radius} {border:?}"),
                    size,
                    &src,
                    |src, dst| {
                        MedianBlur::new(config).apply(FrameToFrameArgs {
                            src: src.into(),
                            dst,
                        })
                    },
                    |src, dst| {
                        let mut rows = dst.visible_rows_mut(0)?;
                        median_blur_rows(
                            config,
                            &oracle_rows(src)?,
                            &mut rows,
                            &mut Vec::new(),
                            &mut Vec::new(),
                            &mut Vec::new(),
                        )
                    },
                );
            }
        }
    }
}

#[test]
fn convolve_padded_borders_match_per_tap_route() {
    let kernels: [(&'static [i16], usize, i32, KernelNormalization); 3] = [
        (&SMOOTH3, 3, 16, KernelNormalization::None),
        (&SHARPEN5, 5, 1, KernelNormalization::None),
        (&SMOOTH3, 3, 0, KernelNormalization::Sum),
    ];
    for (kernel, side, divisor, normalization) in kernels {
        for border in BORDERS {
            for (index, size) in SIZES.into_iter().enumerate() {
                let src = source(size.0, size.1, 71 + index as u64);
                let config = ConvolutionConfig {
                    kernel,
                    width: side,
                    height: side,
                    divisor,
                    offset: 3,
                    border,
                    normalization,
                };
                assert_matches(
                    &format!("convolve {side}x{side} {border:?}"),
                    size,
                    &src,
                    |src, dst| {
                        ConvolveLuma::new(config).apply(FrameToFrameArgs {
                            src: src.into(),
                            dst,
                        })
                    },
                    |src, dst| {
                        let mut rows = dst.visible_rows_mut(0)?;
                        crate::convolution::convolve_rows(
                            config,
                            &oracle_rows(src)?,
                            &mut rows,
                            &mut Vec::new(),
                            &mut Vec::new(),
                        )
                    },
                );
            }
        }
    }
}

#[test]
fn convolve_f32_padded_borders_match_per_tap_route() {
    for border in BORDERS {
        for (index, size) in SIZES.into_iter().enumerate() {
            let src = source(size.0, size.1, 89 + index as u64);
            let config = F32KernelConfig {
                kernel: vec![0.25, 0.5, 0.25, 0.1, 0.4, 0.2, 0.3, 0.6, 0.1],
                width: 3,
                height: 3,
                anchor_x: 1,
                anchor_y: 1,
                scale: 1.0,
                offset: 0.5,
                border,
            };
            let plan = F32KernelPlan::new(config.clone()).expect("plan");
            let oracle_plan = F32KernelPlan::new(config).expect("plan");
            assert_matches(
                &format!("convolve f32 3x3 {border:?}"),
                size,
                &src,
                |src, dst| {
                    ConvolveLumaF32::new(plan).apply(FrameToFrameArgs {
                        src: src.into(),
                        dst,
                    })
                },
                |src, dst| {
                    let mut rows = dst.visible_rows_mut(0)?;
                    crate::convolution::convolve_f32_rows(
                        oracle_plan.evaluator(),
                        &oracle_rows(src)?,
                        &mut rows,
                        &mut Vec::new(),
                        &mut Vec::new(),
                    )
                },
            );
        }
    }
}

#[test]
fn skip_border_keeps_per_tap_error_on_frames_with_outside_taps() {
    let src = source(4, 4, 101);
    let mut dst = luma_dst(4, 4, 0);
    let result = BoxBlur::new(BlurConfig {
        radius: 1,
        border: BorderMode::Skip,
    })
    .apply(FrameToFrameArgs {
        src: (&src).into(),
        dst: &mut dst,
    });
    assert!(result.is_err());
}
