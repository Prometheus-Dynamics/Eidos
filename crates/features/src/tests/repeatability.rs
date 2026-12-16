//! Repeatability on synthetic rotations and scalings of the test scene.

use alloc::vec::Vec;
use eidos_frame::BorrowedLuma;

use super::scene::scene;
use crate::{
    BinaryDescriptors, Brief, BriefConfig, BruteForceMatcher, DMatch, FastConfig, FastDetector,
    FastType, GoodFeatures, GoodFeaturesConfig, KeyPoint, Orb, OrbConfig,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// `img` turned 90 degrees clockwise: `(x, y)` goes to `(h - 1 - y, x)`.
fn rotate90(img: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut out = alloc::vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            out[x * h + (h - 1 - y)] = img[y * w + x];
        }
    }
    out
}

/// A similarity warp about the image centre: the output pixel `p` reads
/// the source at `c + R(-angle) (p - c) / scale` bilinearly (0 outside).
fn warp(img: &[u8], w: usize, h: usize, angle_deg: f32, scale: f32) -> Vec<u8> {
    let (s, c) = angle_deg.to_radians().sin_cos();
    let (cx, cy) = ((w as f32 - 1.0) / 2.0, (h as f32 - 1.0) / 2.0);
    let at = |x: isize, y: isize| -> f32 {
        if x < 0 || y < 0 || x >= w as isize || y >= h as isize {
            0.0
        } else {
            f32::from(img[y as usize * w + x as usize])
        }
    };
    (0..w * h)
        .map(|i| {
            let (px, py) = ((i % w) as f32 - cx, (i / w) as f32 - cy);
            let sx = (c * px + s * py) / scale + cx;
            let sy = (-s * px + c * py) / scale + cy;
            let (x0, y0) = (sx.floor(), sy.floor());
            let (fx, fy) = (sx - x0, sy - y0);
            let (x0, y0) = (x0 as isize, y0 as isize);
            let v = at(x0, y0) * (1.0 - fx) * (1.0 - fy)
                + at(x0 + 1, y0) * fx * (1.0 - fy)
                + at(x0, y0 + 1) * (1.0 - fx) * fy
                + at(x0 + 1, y0 + 1) * fx * fy;
            v.round().clamp(0.0, 255.0) as u8
        })
        .collect()
}

/// Where the warp sends source point `(x, y)`.
fn warp_point(x: f32, y: f32, w: usize, h: usize, angle_deg: f32, scale: f32) -> (f32, f32) {
    let (s, c) = angle_deg.to_radians().sin_cos();
    let (cx, cy) = ((w as f32 - 1.0) / 2.0, (h as f32 - 1.0) / 2.0);
    let (dx, dy) = ((x - cx) * scale, (y - cy) * scale);
    (c * dx - s * dy + cx, s * dx + c * dy + cy)
}

/// FAST's circle and suppression are symmetric under quarter turns, so the
/// corners of a turned image are exactly the turned corners.
#[test]
fn fast_corners_turn_with_the_image() {
    let (w, h) = (320, 240);
    let img = scene(w, h, 1);
    let turned = rotate90(&img, w, h);
    // The 5-of-8 test (with OpenCV's quick test) needs all 8 neighbours to
    // differ, so it runs at a low threshold to find enough corners.
    for (kind, threshold) in [(FastType::Type9_16, 15), (FastType::Type5_8, 1)] {
        let mut detector = FastDetector::new(FastConfig {
            threshold,
            nonmax_suppression: true,
            kind,
        });
        let (mut a, mut b) = (Vec::new(), Vec::new());
        detector
            .detect(BorrowedLuma::tight_grey(&img, w, h).unwrap(), &mut a)
            .unwrap();
        detector
            .detect(BorrowedLuma::tight_grey(&turned, h, w).unwrap(), &mut b)
            .unwrap();
        let mut expected: Vec<(u32, u32, u32)> = a
            .iter()
            .map(|k| ((h - 1) as u32 - k.y as u32, k.x as u32, k.response as u32))
            .collect();
        let mut got: Vec<(u32, u32, u32)> = b
            .iter()
            .map(|k| (k.x as u32, k.y as u32, k.response as u32))
            .collect();
        expected.sort_unstable();
        got.sort_unstable();
        assert!(expected.len() > 40, "{kind:?}: {}", expected.len());
        assert_eq!(got, expected, "{kind:?}");
    }
}

/// Shi-Tomasi corners survive a quarter turn (the derivative arithmetic is
/// not symmetric, so near-ties may reorder).
#[test]
fn good_features_repeat_under_a_quarter_turn() {
    let (w, h) = (320, 240);
    let img = scene(w, h, 1);
    let turned = rotate90(&img, w, h);
    let mut detector = GoodFeatures::new(GoodFeaturesConfig {
        max_corners: 80,
        min_distance: 8.0,
        ..GoodFeaturesConfig::default()
    });
    let (mut a, mut b) = (Vec::new(), Vec::new());
    detector
        .detect(BorrowedLuma::tight_grey(&img, w, h).unwrap(), &mut a)
        .unwrap();
    detector
        .detect(BorrowedLuma::tight_grey(&turned, h, w).unwrap(), &mut b)
        .unwrap();
    let repeated = a
        .iter()
        .filter(|k| {
            let (x, y) = ((h - 1) as f32 - k.y, k.x);
            b.iter()
                .any(|q| (q.x - x).abs() <= 1.0 && (q.y - y).abs() <= 1.0)
        })
        .count();
    assert!(repeated * 100 >= a.len() * 90, "{repeated} of {}", a.len());
}

struct Pairing {
    repeat: f32,
    matches: usize,
    precision: f32,
}

/// ORB on `img` and its warp: the share of reference keypoints with a
/// warped keypoint within 3 px, and the cross-checked matches that land
/// within 3 px of where the warp sends them.
fn orb_pairing(w: usize, h: usize, angle: f32, scale: f32) -> Pairing {
    let img = scene(w, h, 17);
    let warped = warp(&img, w, h, angle, scale);
    let mut orb = Orb::new(OrbConfig {
        n_features: 600,
        ..OrbConfig::default()
    });
    let (mut ka, mut kb) = (Vec::new(), Vec::new());
    let (mut da, mut db) = (BinaryDescriptors::default(), BinaryDescriptors::default());
    orb.detect_and_compute(
        BorrowedLuma::tight_grey(&img, w, h).unwrap(),
        &mut ka,
        &mut da,
    )
    .unwrap();
    orb.detect_and_compute(
        BorrowedLuma::tight_grey(&warped, w, h).unwrap(),
        &mut kb,
        &mut db,
    )
    .unwrap();
    let inside =
        |(x, y): (f32, f32)| x >= 40.0 && y >= 40.0 && x < w as f32 - 40.0 && y < h as f32 - 40.0;
    let near = |k: &KeyPoint, set: &[KeyPoint]| {
        let p = warp_point(k.x, k.y, w, h, angle, scale);
        set.iter().any(|q| (q.x - p.0).hypot(q.y - p.1) <= 3.0)
    };
    let candidates: Vec<&KeyPoint> = ka
        .iter()
        .filter(|k| inside(warp_point(k.x, k.y, w, h, angle, scale)))
        .collect();
    let repeated = candidates.iter().filter(|k| near(k, &kb)).count();
    let mut matches: Vec<DMatch> = Vec::new();
    BruteForceMatcher::new(true)
        .match_hamming(&da, &db, &mut matches)
        .unwrap();
    let good = matches
        .iter()
        .filter(|m| {
            let (a, b) = (ka[m.query_index as usize], kb[m.train_index as usize]);
            let p = warp_point(a.x, a.y, w, h, angle, scale);
            (b.x - p.0).hypot(b.y - p.1) <= 3.0
        })
        .count();
    Pairing {
        repeat: repeated as f32 / candidates.len().max(1) as f32,
        matches: good,
        precision: good as f32 / matches.len().max(1) as f32,
    }
}

#[test]
fn orb_repeats_under_rotation_and_scale() {
    for (angle, scale, min_repeat, min_precision) in [
        (90.0, 1.0, 0.7, 0.8),
        (30.0, 1.0, 0.45, 0.6),
        (0.0, 0.8, 0.45, 0.6),
        (-20.0, 1.15, 0.4, 0.55),
    ] {
        let p = orb_pairing(480, 360, angle, scale);
        assert!(
            p.repeat >= min_repeat && p.precision >= min_precision && p.matches >= 60,
            "angle {angle} scale {scale}: repeat {} precision {} good matches {}",
            p.repeat,
            p.precision,
            p.matches
        );
    }
}

/// BRIEF is ORB's descriptor with angle 0 on the full-size level.
#[test]
fn brief_is_unrotated_orb() {
    crate::accel::conform_scalar(&["eidos.features.brief"], || {
        let (w, h) = (320, 240);
        let img = scene(w, h, 1);
        let image = BorrowedLuma::tight_grey(&img, w, h).unwrap();
        let mut keypoints = Vec::new();
        FastDetector::new(FastConfig {
            threshold: 20,
            ..FastConfig::default()
        })
        .detect(image.as_borrowed(), &mut keypoints)
        .unwrap();
        let mut brief_points = keypoints.clone();
        let mut brief = BinaryDescriptors::default();
        Brief::new(BriefConfig::default())
            .compute(image.as_borrowed(), &mut brief_points, &mut brief)
            .unwrap();
        for k in &mut keypoints {
            k.angle = 0.0;
        }
        let mut orb_points = keypoints;
        let mut orb = BinaryDescriptors::default();
        Orb::new(OrbConfig {
            edge_threshold: 16,
            ..OrbConfig::default()
        })
        .compute(image, &mut orb_points, &mut orb)
        .unwrap();
        let position = |k: &KeyPoint| (k.x, k.y);
        assert!(
            brief_points
                .iter()
                .map(position)
                .eq(orb_points.iter().map(position))
        );
        assert!(brief.len() > 100);
        assert_eq!(brief, orb);
    });
}
