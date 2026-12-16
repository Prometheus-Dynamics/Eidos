//! The rectified two-view matchers on rendered pairs, and their filters.

use super::scene::{Scene, fisheye, pinhole, pose};
use super::sweep::{planes_and_box, stats};
use crate::stereo::{filter_speckles, median3};
use crate::{
    DISP_SCALE, DepthMap, RectifiedStereo, SgbmMode, StereoBm, StereoBmConfig, StereoSgbm,
    StereoSgbmConfig, disparity_to_depth_map,
};
use eidos_calibration::{
    DistortionCoefficients, StereoCameraModel, StereoRectifyConfig, se3_compose, se3_inverse,
};
use eidos_frame::BorrowedLuma;

const BASELINE: f64 = 0.12;

/// A distortion-free pinhole pair, the right camera `BASELINE` to the
/// right: already rectified.
fn rectified_pair() -> (Vec<u8>, Vec<u8>, Vec<f32>, f64, usize, usize) {
    let (mut calibration, width, height) = pinhole();
    calibration.distortion = DistortionCoefficients::default();
    let scene = planes_and_box();
    let (left, truth) = scene.render(&calibration, &pose([0.0; 3], 0.0, 0.0), width, height);
    let (right, _) = scene.render(
        &calibration,
        &pose([BASELINE, 0.0, 0.0], 0.0, 0.0),
        width,
        height,
    );
    (left, right, truth, calibration.intrinsics.fx, width, height)
}

/// Depth `f b / d` of fixed-point disparities.
fn depth_of(disparity: &[i16], focal: f64, width: usize, height: usize) -> DepthMap {
    let mut map = DepthMap::new();
    map.reset(width, height);
    for (depth, &d) in map.depth.iter_mut().zip(disparity) {
        if d > 0 {
            *depth = (focal * BASELINE / (f64::from(d) / f64::from(DISP_SCALE))) as f32;
        }
    }
    map
}

#[test]
fn sgbm_depth_of_a_rendered_pair() {
    crate::accel::conform_scalar(&["eidos.depth.stereo_sgbm"], || {
        let (left, right, truth, focal, width, height) = rectified_pair();
        let (l, r) = (
            BorrowedLuma::tight_grey(&left, width, height).unwrap(),
            BorrowedLuma::tight_grey(&right, width, height).unwrap(),
        );
        for mode in [SgbmMode::Sgbm, SgbmMode::Hh] {
            let mut sgbm = StereoSgbm::new(StereoSgbmConfig {
                num_disparities: 48,
                block_size: 5,
                p1: 8 * 25,
                p2: 32 * 25,
                uniqueness_ratio: 10,
                speckle_window_size: 50,
                speckle_range: 2,
                mode,
                ..StereoSgbmConfig::default()
            });
            let mut disparity = Vec::new();
            sgbm.compute(l.as_borrowed(), r.as_borrowed(), &mut disparity)
                .unwrap();
            let s = stats(&depth_of(&disparity, focal, width, height), &truth);
            // The 48 leftmost columns have no disparity range.
            assert!(
                s.coverage > 0.75 && s.within_3 > 0.9 && s.median < 0.012,
                "{mode:?}: {s:?}"
            );
        }
    });
}

#[test]
fn bm_depth_of_a_rendered_pair() {
    crate::accel::conform_scalar(&["eidos.depth.stereo_block_matching"], || {
        let (left, right, truth, focal, width, height) = rectified_pair();
        let mut bm = StereoBm::new(StereoBmConfig {
            num_disparities: 48,
            block_size: 9,
            ..StereoBmConfig::default()
        });
        let mut disparity = Vec::new();
        bm.compute(
            BorrowedLuma::tight_grey(&left, width, height).unwrap(),
            BorrowedLuma::tight_grey(&right, width, height).unwrap(),
            &mut disparity,
        )
        .unwrap();
        let s = stats(&depth_of(&disparity, focal, width, height), &truth);
        assert!(s.coverage > 0.6 && s.within_3 > 0.85, "{s:?}");
    });
}

#[test]
fn rectified_fisheye_pair_gives_depth() {
    crate::accel::conform_scalar(&["eidos.depth.depth_downsample_remap"], || {
        // A fisheye pair with a small relative rotation, rectified by
        // eidos-calibration's Bouguet rectification, matched, and the
        // disparities taken back to depth in the rectified left camera.
        let (calibration, width, height) = fisheye();
        let world_from_left = pose([0.0; 3], 0.0, 0.0);
        let world_from_right = pose([BASELINE, 0.01, 0.0], 0.03, -0.01);
        let model = StereoCameraModel::new(
            calibration,
            calibration,
            se3_compose(se3_inverse(world_from_right), world_from_left),
        );
        let scene: Scene = planes_and_box();
        let (left, _) = scene.render(&calibration, &world_from_left, width, height);
        let (right, _) = scene.render(&calibration, &world_from_right, width, height);
        let mut stereo = RectifiedStereo::new(
            &model,
            (width as u32, height as u32),
            StereoRectifyConfig::default(),
        )
        .unwrap();
        stereo.rectify(
            BorrowedLuma::tight_grey(&left, width, height).unwrap(),
            BorrowedLuma::tight_grey(&right, width, height).unwrap(),
        );
        let (rw, rh) = stereo.size();
        let mut sgbm = StereoSgbm::new(StereoSgbmConfig {
            num_disparities: 64,
            block_size: 5,
            p1: 8 * 25,
            p2: 32 * 25,
            uniqueness_ratio: 10,
            mode: SgbmMode::Hh,
            ..StereoSgbmConfig::default()
        });
        let mut disparity = Vec::new();
        sgbm.compute(
            stereo.left().unwrap(),
            stereo.right().unwrap(),
            &mut disparity,
        )
        .unwrap();
        let mut map = DepthMap::new();
        disparity_to_depth_map(&disparity, rw, rh, stereo.rectification(), 0, &mut map).unwrap();
        // The true depth of each rectified left pixel: its ray turned back into
        // the left camera.
        let rect = stereo.rectification();
        let k = rect.left_intrinsics();
        let r1 = rect.r1.m;
        let w = world_from_left.rotation.m;
        let mut truth = vec![0f32; rw * rh];
        for y in 0..rh {
            for x in 0..rw {
                let ny = (y as f64 - k.cy) / k.fy;
                let nx = (x as f64 - k.cx - k.skew * ny) / k.fx;
                let ray = [nx, ny, 1.0];
                // Left-camera direction R1^T ray, then into the world.
                let c: Vec<f64> = (0..3)
                    .map(|i| (0..3).map(|j| r1[j][i] * ray[j]).sum())
                    .collect();
                let d: Vec<f64> = (0..3)
                    .map(|i| (0..3).map(|j| w[i][j] * c[j]).sum())
                    .collect();
                let t = world_from_left.translation;
                if let Some((s, _)) = scene.trace([t.x, t.y, t.z], [d[0], d[1], d[2]]) {
                    truth[y * rw + x] = s as f32;
                }
            }
        }
        // The wall at 4 m is 8.5 px of disparity and lies in the stretched
        // periphery of the rectified view, so the depth is checked for bias and
        // spread rather than a 3 % band.
        let s = stats(&map, &truth);
        let mut signed: Vec<f64> = map
            .depth
            .iter()
            .zip(&truth)
            .filter(|&(&d, &t)| d > 0.0 && t > 0.0)
            .map(|(&d, &t)| f64::from((d - t) / t))
            .collect();
        signed.sort_by(f64::total_cmp);
        let bias = signed[signed.len() / 2];
        assert!(
            s.coverage > 0.7 && s.median < 0.02 && bias.abs() < 0.004,
            "{s:?}, bias {bias}"
        );
    });
}

#[test]
fn median_takes_the_middle_of_each_neighbourhood() {
    let mut map: Vec<i16> = (0..20).map(|i| (i * 7 % 11) as i16).collect();
    map[7] = 1000;
    let original = map.clone();
    median3(&mut map, 5, 4, &mut Vec::new());
    assert!(map.iter().all(|&v| v < 1000));
    // An interior pixel: the median of its 3x3 block.
    let mut block: Vec<i16> = [1, 2, 3, 6, 7, 8, 11, 12, 13]
        .iter()
        .map(|&i| original[i])
        .collect();
    block.sort();
    assert_eq!(map[7], block[4]);
}

#[test]
fn speckles_up_to_the_size_go() {
    // A 6x6 map of 100 with a 2x2 island of 300 and a 3x3 island of 500.
    let (width, height) = (6, 6);
    let mut map = vec![100i16; width * height];
    for (x, y) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        map[y * width + x] = 300;
    }
    for y in 3..6 {
        for x in 3..6 {
            map[y * width + x] = 500;
        }
    }
    let (mut labels, mut stack, mut small) = (Vec::new(), Vec::new(), Vec::new());
    filter_speckles(
        &mut map,
        width,
        height,
        -16,
        4,
        16,
        &mut labels,
        &mut stack,
        &mut small,
    );
    assert_eq!(map[0], -16);
    assert_eq!(map[5 * width + 5], 500);
    assert_eq!(map[width + 3], 100);
}
