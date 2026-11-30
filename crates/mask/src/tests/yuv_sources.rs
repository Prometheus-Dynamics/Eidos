//! NV21, I420, YU12, YV12 and UYVY sources threshold exactly as an R8 frame
//! of their luma does.

use super::*;
use eidos_core::FrameLeaseCompat as _;
use eidos_core::{EidosResult, FourCc, FrameLease, MaskFrame};
use eidos_test_fixtures::{FixtureSize, FrameFixture, yuv_frame_with_luma};

const FORMATS: [FourCc; 5] = [
    FourCc::NV21,
    FourCc::I420,
    FourCc::YU12,
    FourCc::YV12,
    FourCc::UYVY,
];
const WIDTH: u32 = 70;
const HEIGHT: u32 = 18;

fn luma_pattern(seed: usize) -> Vec<u8> {
    let width = WIDTH as usize;
    (0..width * HEIGHT as usize)
        .map(|i| {
            let (x, y) = (i % width, i / width);
            ((x * 7 + y * 13 + seed) ^ (x * y * 3)) as u8
        })
        .collect()
}

fn r8_frame(luma: &[u8]) -> FrameLease {
    eidos_frame::from_bytes(FourCc::R8, WIDTH, HEIGHT, luma).expect("R8 frame")
}

fn mask_bytes(op: &mut dyn FnMut(&mut MaskFrame) -> EidosResult<()>) -> Vec<u8> {
    let mut mask = FrameFixture::new(FixtureSize {
        width: WIDTH,
        height: HEIGHT,
    })
    .stride_padding(3)
    .build_mask()
    .expect("mask");
    op(&mut mask).expect("op");
    let rows = mask.as_frame().visible_rows(0).expect("rows");
    rows.iter()
        .take(HEIGHT as usize)
        .flat_map(|row| row.data()[..WIDTH as usize].to_vec())
        .collect()
}

#[test]
fn yuv_sources_threshold_like_their_luma() {
    let luma = luma_pattern(0);
    let reference = r8_frame(&luma);
    type Op = Box<dyn Fn(&FrameLease, &mut MaskFrame) -> EidosResult<()>>;
    let mut ops: Vec<(String, Op)> = Vec::new();
    for level in [0u8, 1, 97, 255] {
        ops.push((
            format!("fixed {level}"),
            Box::new(move |src, dst| {
                ThresholdLuma::new(ThresholdConfig { level }).apply(ThresholdArgs {
                    src: src.into(),
                    dst,
                })
            }),
        ));
    }
    for radius in [1, 3, 5] {
        ops.push((
            format!("adaptive mean r{radius}"),
            Box::new(move |src, dst| {
                AdaptiveMeanThreshold::new(AdaptiveThresholdConfig { radius, offset: 3 }).apply(
                    ThresholdArgs {
                        src: src.into(),
                        dst,
                    },
                )
            }),
        ));
    }
    ops.push((
        "hysteresis".to_owned(),
        Box::new(|src, dst| {
            HysteresisThreshold::new(HysteresisThresholdConfig { low: 64, high: 160 }).apply(
                ThresholdArgs {
                    src: src.into(),
                    dst,
                },
            )
        }),
    ));
    ops.push((
        "otsu".to_owned(),
        Box::new(|src, dst| {
            OtsuThreshold::new()
                .apply(OtsuThresholdArgs {
                    src: src.into(),
                    dst,
                })
                .map(|_| ())
        }),
    ));

    for (name, op) in &ops {
        let expected = mask_bytes(&mut |dst| op(&reference, dst));
        for fourcc in FORMATS {
            let src = yuv_frame_with_luma(fourcc, WIDTH, HEIGHT, &luma).expect("source");
            assert_eq!(
                mask_bytes(&mut |dst| op(&src, dst)),
                expected,
                "{name} on {fourcc}"
            );
        }
    }
}

#[test]
fn yuv_sources_combine_like_their_luma() {
    let (lhs_luma, rhs_luma) = (luma_pattern(0), luma_pattern(41));
    let (lhs_ref, rhs_ref) = (r8_frame(&lhs_luma), r8_frame(&rhs_luma));
    for (op, threshold) in [
        (GrayscaleArithmeticOp::AbsDiff, None),
        (GrayscaleArithmeticOp::AbsDiff, Some(30)),
        (GrayscaleArithmeticOp::SaturatingAdd, None),
    ] {
        let run = |lhs: &FrameLease, rhs: &FrameLease| {
            mask_bytes(&mut |dst| {
                GrayscaleArithmetic::new(GrayscaleArithmeticConfig { op, threshold }).apply(
                    GrayscaleArithmeticArgs {
                        lhs: lhs.into(),
                        rhs: rhs.into(),
                        dst,
                    },
                )
            })
        };
        let expected = run(&lhs_ref, &rhs_ref);
        for fourcc in FORMATS {
            let lhs = yuv_frame_with_luma(fourcc, WIDTH, HEIGHT, &lhs_luma).expect("lhs");
            let rhs = yuv_frame_with_luma(fourcc, WIDTH, HEIGHT, &rhs_luma).expect("rhs");
            assert_eq!(run(&lhs, &rhs), expected, "{op:?} on {fourcc}");
            assert_eq!(run(&lhs, &rhs_ref), expected, "{op:?} on {fourcc} with R8");
        }
    }
}
