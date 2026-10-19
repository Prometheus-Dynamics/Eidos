//! Every enabled route against the scalar kernels on awkward sizes: widths
//! around the vector lane counts, tiny images, noise and smooth content.

use alloc::vec::Vec;

use super::scene::Lcg;
use crate::distance::{hamming_to_all, l2_to_all};
use crate::fast::{FastScratch, detect_fast};
use crate::pyramid::Pyramid;
use crate::response::{CornerMeasure, ResponseScratch, response_map};
use crate::route::Route;
use crate::{FastConfig, FastType, GreyImage};

const WIDTHS: [usize; 15] = [7, 8, 9, 15, 16, 17, 19, 22, 23, 31, 33, 40, 63, 64, 65];
const HEIGHTS: [usize; 3] = [7, 9, 20];

fn noise(width: usize, height: usize, seed: u32, smooth: bool) -> Vec<u8> {
    let mut rng = Lcg::new(seed);
    let raw: Vec<u8> = (0..width * height)
        .map(|_| (rng.next() & 255) as u8)
        .collect();
    if !smooth {
        return raw;
    }
    // A 3x3 box average keeps some structure for the corner tests.
    (0..width * height)
        .map(|i| {
            let (x, y) = ((i % width) as isize, (i / width) as isize);
            let mut sum = 0u32;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let xx = (x + dx).clamp(0, width as isize - 1) as usize;
                    let yy = (y + dy).clamp(0, height as isize - 1) as usize;
                    sum += u32::from(raw[yy * width + xx]);
                }
            }
            (sum / 9) as u8
        })
        .collect()
}

fn images() -> impl Iterator<Item = (usize, usize, Vec<u8>)> {
    WIDTHS.into_iter().flat_map(|w| {
        HEIGHTS.into_iter().flat_map(move |h| {
            [false, true]
                .into_iter()
                .map(move |smooth| (w, h, noise(w, h, (w * 31 + h) as u32, smooth)))
        })
    })
}

#[test]
fn fast_routes_agree_with_scalar() {
    for (w, h, img) in images() {
        let image = GreyImage::tight(&img, w, h).unwrap();
        for kind in [FastType::Type5_8, FastType::Type7_12, FastType::Type9_16] {
            for threshold in [0, 9, 40] {
                for nonmax_suppression in [false, true] {
                    let config = FastConfig {
                        threshold,
                        nonmax_suppression,
                        kind,
                    };
                    let mut want = Vec::new();
                    detect_fast(
                        image,
                        config,
                        &mut FastScratch::default(),
                        Route::Scalar,
                        &mut want,
                    );
                    for route in Route::all() {
                        let mut got = Vec::new();
                        detect_fast(image, config, &mut FastScratch::default(), route, &mut got);
                        assert_eq!(got, want, "{w}x{h} {config:?} {route:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn response_routes_agree_with_scalar() {
    for (w, h, img) in images() {
        let image = GreyImage::tight(&img, w, h).unwrap();
        for bs in [1, 2, 3, 5, 8] {
            for measure in [
                CornerMeasure::MinEigenValue,
                CornerMeasure::Harris { k: 0.04 },
            ] {
                let mut want = Vec::new();
                response_map(
                    image,
                    bs,
                    measure,
                    &mut ResponseScratch::default(),
                    Route::Scalar,
                    &mut want,
                )
                .unwrap();
                for route in Route::all() {
                    let mut got = Vec::new();
                    response_map(
                        image,
                        bs,
                        measure,
                        &mut ResponseScratch::default(),
                        route,
                        &mut got,
                    )
                    .unwrap();
                    let same = got
                        .iter()
                        .zip(&want)
                        .all(|(a, b)| a.to_bits() == b.to_bits());
                    assert!(
                        same && got.len() == want.len(),
                        "{w}x{h} bs {bs} {measure:?} {route:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn pyramid_smoothing_routes_agree_with_scalar() {
    for (w, h, img) in images() {
        let image = GreyImage::tight(&img, w, h).unwrap();
        let mut want = Pyramid::default();
        want.build(image, 3, 1.2, 32);
        want.smooth(Route::Scalar);
        for route in Route::all() {
            let mut got = Pyramid::default();
            got.build(image, 3, 1.2, 32);
            got.smooth(route);
            for level in 0..3 {
                let (a, b) = (got.smoothed_padded(level), want.smoothed_padded(level));
                let info = want.levels[level];
                for y in -3..info.height as isize + 3 {
                    for x in -3..info.width as isize + 3 {
                        assert_eq!(
                            a.at(x, y),
                            b.at(x, y),
                            "{w}x{h} level {level} ({x}, {y}) {route:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn distance_routes_agree_with_scalar() {
    let mut rng = Lcg::new(99);
    for words in 1..=9 {
        let query: Vec<u64> = (0..words)
            .map(|_| (rng.next() as u64) << 40 ^ rng.next() as u64)
            .collect();
        let train: Vec<u64> = (0..words * 13)
            .map(|_| (rng.next() as u64) << 33 ^ rng.next() as u64)
            .collect();
        let mut want = alloc::vec![0u32; 13];
        hamming_to_all(&query, &train, &mut want, Route::Scalar);
        for route in Route::all() {
            let mut got = alloc::vec![0u32; 13];
            hamming_to_all(&query, &train, &mut got, route);
            assert_eq!(got, want, "{words} words {route:?}");
        }
    }
    for dims in 1..=20 {
        let value = |rng: &mut Lcg| (rng.next() % 2001 - 1000) as f32 / 37.0;
        let query: Vec<f32> = (0..dims).map(|_| value(&mut rng)).collect();
        let train: Vec<f32> = (0..dims * 11).map(|_| value(&mut rng)).collect();
        let mut want = alloc::vec![0.0f32; 11];
        l2_to_all(&query, &train, &mut want, Route::Scalar);
        for route in Route::all() {
            let mut got = alloc::vec![0.0f32; 11];
            l2_to_all(&query, &train, &mut got, route);
            let same = got
                .iter()
                .zip(&want)
                .all(|(a, b)| a.to_bits() == b.to_bits());
            assert!(same, "{dims} dims {route:?}");
        }
    }
}
