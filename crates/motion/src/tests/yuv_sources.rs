//! NV21, I420, YU12, YV12 and UYVY frames difference and seed backgrounds
//! exactly as R8 frames of their luma do.

use super::*;
use eidos_core::{FourCc, FrameLease, FrameLeaseCompat as _};
use eidos_test_fixtures::yuv_frame_with_luma;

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

fn mask_bytes(mask: &MotionMask) -> Vec<u8> {
    let rows = mask.as_frame().visible_rows(0).expect("rows");
    rows.iter()
        .take(HEIGHT as usize)
        .flat_map(|row| row.data()[..WIDTH as usize].to_vec())
        .collect()
}

fn difference(prev: &FrameLease, current: &FrameLease, threshold: u8) -> Vec<u8> {
    let mut dst = motion_mask(WIDTH, HEIGHT, 3);
    FrameDifference::new(FrameDifferenceConfig {
        threshold,
        ..FrameDifferenceConfig::default()
    })
    .apply(FrameDifferenceArgs {
        prev: prev.into(),
        current: current.into(),
        dst: &mut dst,
    })
    .expect("difference");
    mask_bytes(&dst)
}

fn background(frames: &[FrameLease]) -> Vec<u8> {
    let mut model = RunningAverageBackground::new(RunningAverageBackgroundConfig::default());
    let mut dst = motion_mask(WIDTH, HEIGHT, 3);
    for frame in frames {
        model
            .apply(RunningAverageBackgroundArgs {
                frame: frame.into(),
                dst: &mut dst,
            })
            .expect("background");
    }
    mask_bytes(&dst)
}

#[test]
fn yuv_frames_move_like_their_luma() {
    let (prev_luma, current_luma) = (luma_pattern(0), luma_pattern(23));
    let (prev_ref, current_ref) = (r8_frame(&prev_luma), r8_frame(&current_luma));
    for fourcc in FORMATS {
        let prev = yuv_frame_with_luma(fourcc, WIDTH, HEIGHT, &prev_luma).expect("prev");
        let current = yuv_frame_with_luma(fourcc, WIDTH, HEIGHT, &current_luma).expect("current");
        for threshold in [0, 25] {
            assert_eq!(
                difference(&prev, &current, threshold),
                difference(&prev_ref, &current_ref, threshold),
                "difference {threshold} on {fourcc}"
            );
        }
        assert_eq!(
            difference(&prev, &current_ref, 25),
            difference(&prev_ref, &current_ref, 25),
            "difference against R8 on {fourcc}"
        );
        assert_eq!(
            background(&[prev, current]),
            background(&[r8_frame(&prev_luma), r8_frame(&current_luma)]),
            "background on {fourcc}"
        );
    }
}
