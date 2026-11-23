use alloc::vec::Vec;

use super::scene::{fnv, scene};
use crate::fast::detect_fast;
use crate::route::Route;
use crate::{FastConfig, FastDetector, FastType, KeyPoint};
use eidos_frame::BorrowedLuma;

fn kind_named(name: &str) -> FastType {
    match name {
        "5_8" => FastType::Type5_8,
        "7_12" => FastType::Type7_12,
        _ => FastType::Type9_16,
    }
}

/// Count and digest of every configuration agree with OpenCV 4.13's
/// `FastFeatureDetector` (`data/fast_digests.txt`, from the reference script).
#[test]
fn fast_matches_opencv_digests() {
    crate::accel::conform_scalar(&["eidos.features.fast"], || {
        let data = include_str!("data/fast_digests.txt");
        let mut checked = 0;
        for line in data.lines().filter(|line| !line.is_empty()) {
            let f: Vec<&str> = line.split_whitespace().collect();
            let (w, h, seed): (usize, usize, u32) = (
                f[0].parse().unwrap(),
                f[1].parse().unwrap(),
                f[2].parse().unwrap(),
            );
            let config = FastConfig {
                threshold: f[3].parse().unwrap(),
                nonmax_suppression: f[4] == "1",
                kind: kind_named(f[5]),
            };
            let count: usize = f[6].parse().unwrap();
            let digest = u64::from_str_radix(f[7], 16).unwrap();
            let img = scene(w, h, seed);
            let image = BorrowedLuma::tight_grey(&img, w, h).unwrap();
            for route in Route::all() {
                let mut out = Vec::new();
                let mut scratch = Default::default();
                detect_fast(&image, config, &mut scratch, route, &mut out);
                let got = fnv(out
                    .iter()
                    .flat_map(|k| [k.x as i64, k.y as i64, k.response as i64]));
                assert_eq!((out.len(), got), (count, digest), "{line} ({route:?})");
            }
            checked += 1;
        }
        assert_eq!(checked, 48);
    });
}

#[test]
fn fast_keypoints_follow_opencv() {
    let img = scene(320, 240, 1);
    let image = BorrowedLuma::tight_grey(&img, 320, 240).unwrap();
    let mut detector = FastDetector::new(FastConfig {
        threshold: 20,
        ..FastConfig::default()
    });
    let mut out = Vec::new();
    detector.detect(image, &mut out).unwrap();
    assert_eq!(out.len(), 228);
    let mut expected = KeyPoint::new(8.0, 3.0, 7.0);
    expected.response = 94.0;
    assert_eq!(out[0], expected);
}

/// A bright square on black. Each corner pixel and its two neighbours
/// along both edges pass the 9-of-16 test (6 points per corner); their
/// scores tie, so suppression, which needs a strictly larger score, keeps
/// none of them (OpenCV gives the same).
#[test]
fn fast_finds_the_corners_of_a_square() {
    let (w, h) = (40, 40);
    let mut img = alloc::vec![0u8; w * h];
    for y in 10..30 {
        for x in 10..30 {
            img[y * w + x] = 200;
        }
    }
    let image = BorrowedLuma::tight_grey(&img, w, h).unwrap();
    let mut out = Vec::new();
    let mut detector = FastDetector::new(FastConfig {
        nonmax_suppression: false,
        ..FastConfig::default()
    });
    detector.detect(image.as_borrowed(), &mut out).unwrap();
    let mut points: Vec<(u32, u32)> = out.iter().map(|k| (k.x as u32, k.y as u32)).collect();
    points.sort_unstable();
    let mut expected = Vec::new();
    for (cx, cy, sx, sy) in [
        (10, 10, 1i32, 1i32),
        (10, 29, 1, -1),
        (29, 10, -1, 1),
        (29, 29, -1, -1),
    ] {
        for (dx, dy) in [(0, 0), (1, 0), (2, 0), (0, 1), (0, 2), (1, 1)] {
            expected.push(((cx + sx * dx) as u32, (cy + sy * dy) as u32));
        }
    }
    expected.sort_unstable();
    assert_eq!(points, expected);
    assert!(out.iter().all(|k| k.response == 0.0));
    FastDetector::new(FastConfig::default())
        .detect(image, &mut out)
        .unwrap();
    assert!(out.is_empty());
}

#[test]
fn fast_tiny_images_have_no_corners() {
    let img = [0u8; 36];
    let image = BorrowedLuma::tight_grey(&img, 6, 6).unwrap();
    let mut out = alloc::vec![KeyPoint::default()];
    FastDetector::new(FastConfig::default())
        .detect(image, &mut out)
        .unwrap();
    assert!(out.is_empty());
}
