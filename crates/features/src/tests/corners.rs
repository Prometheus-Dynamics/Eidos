use alloc::vec::Vec;

use super::scene::scene;
use super::{hex_f32, ulps};
use crate::response::{CornerMeasure, ResponseScratch, response_map};
use crate::route::Route;
use crate::{
    CornerSubPix, CornerSubPixConfig, GoodFeatures, GoodFeaturesConfig, KeyPoint,
    corner_min_eigen_val,
};
use eidos_frame::BorrowedLuma;

/// Sampled response maps against OpenCV 4.13's `cornerMinEigenVal` and
/// `cornerHarris` (`data/corner_maps.txt`). OpenCV fuses multiply-adds on
/// this host, so values agree to a few ulps of the map's scale rather than
/// bit for bit; every route gives the same bits.
#[test]
fn response_maps_match_opencv() {
    crate::accel::conform_scalar_and_compiler_neon(&["eidos.features.response_box_sums"], || {
        let (w, h) = (129, 97);
        let img = scene(w, h, 5);
        let image = BorrowedLuma::tight_grey(&img, w, h).unwrap();
        for line in include_str!("data/corner_maps.txt").lines() {
            let f: Vec<&str> = line.split_whitespace().collect();
            let bs: u32 = f[1].parse().unwrap();
            let measure = if f[0] == "eig" {
                CornerMeasure::MinEigenValue
            } else {
                CornerMeasure::Harris { k: 0.04 }
            };
            let (max, min) = (hex_f32(f[2]), hex_f32(f[3]));
            let scale = max.abs().max(min.abs());
            let mut maps = Vec::new();
            for route in Route::all() {
                let mut map = Vec::new();
                let mut scratch = ResponseScratch::default();
                response_map(&image, bs, measure, &mut scratch, route, &mut map).unwrap();
                maps.push(map);
            }
            for map in &maps[1..] {
                assert!(
                    map.iter()
                        .zip(&maps[0])
                        .all(|(a, b)| a.to_bits() == b.to_bits()),
                    "{} {bs}: a vector route differs from scalar",
                    f[0]
                );
            }
            let map = &maps[0];
            let got_max = map.iter().copied().fold(f32::MIN, f32::max);
            assert!((got_max - max).abs() <= scale * 1e-6, "{} {bs} max", f[0]);
            for (i, expected) in f[4..].iter().map(|v| hex_f32(v)).enumerate() {
                let (x, y) = ((i * 37) % w, (i * 53) % h);
                let got = map[y * w + x];
                assert!(
                    (got - expected).abs() <= scale * 2e-6,
                    "{} {bs} at ({x}, {y}): {got} vs {expected}",
                    f[0]
                );
            }
        }
    });
}

/// The minimum eigenvalue at the centre of a flat image is zero, and at an
/// ideal step edge the smaller eigenvalue stays zero while a corner's grows.
#[test]
fn min_eigenvalue_hand_checked() {
    let (w, h) = (20, 20);
    let flat = alloc::vec![77u8; w * h];
    let mut map = Vec::new();
    corner_min_eigen_val(BorrowedLuma::tight_grey(&flat, w, h).unwrap(), 3, &mut map).unwrap();
    assert!(map.iter().all(|&v| v == 0.0));
    // Vertical edge at x = 10: gradients only along x, so lambda_min = 0.
    let edge: Vec<u8> = (0..w * h)
        .map(|i| if i % w >= 10 { 200 } else { 0 })
        .collect();
    corner_min_eigen_val(BorrowedLuma::tight_grey(&edge, w, h).unwrap(), 3, &mut map).unwrap();
    assert!(map.iter().all(|&v| v.abs() < 1e-6));
    // dx at x = 9 and 10 is 200 * 4 * s, s = 1 / (4 * 3 * 255).
    let s = (1.0f64 / (4.0 * 3.0 * 255.0)) as f32;
    let g = 800.0 * s;
    let mut harris = Vec::new();
    crate::corner_harris(
        BorrowedLuma::tight_grey(&edge, w, h).unwrap(),
        3,
        0.04,
        &mut harris,
    )
    .unwrap();
    // On the edge column the window holds two columns of g^2 three rows high.
    let a = 6.0 * g * g;
    let expected = -0.04 * a * a;
    assert!((harris[10 * w + 10] - expected).abs() <= expected.abs() * 1e-5);
}

/// A configuration and OpenCV's corners for it (x, y, quality).
type GfttReference = (GoodFeaturesConfig, Vec<(u32, u32, f32)>);

fn gftt_configs() -> Vec<GfttReference> {
    let mut out = Vec::new();
    for line in include_str!("data/gftt.txt").lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f[0] == "config" {
            out.push((
                GoodFeaturesConfig {
                    max_corners: f[1].parse().unwrap(),
                    quality_level: f[2].parse().unwrap(),
                    min_distance: f[3].parse().unwrap(),
                    block_size: f[4].parse().unwrap(),
                    use_harris: f[5] == "1",
                    harris_k: 0.04,
                },
                Vec::new(),
            ));
        } else {
            out.last_mut().unwrap().1.push((
                f[0].parse().unwrap(),
                f[1].parse().unwrap(),
                hex_f32(f[2]),
            ));
        }
    }
    out
}

/// Corners, order and responses against OpenCV's
/// `goodFeaturesToTrackWithQuality` (`data/gftt.txt`).
#[test]
fn good_features_match_opencv() {
    crate::accel::conform_scalar(&["eidos.features.good_features"], || {
        let img = scene(320, 240, 1);
        let image = BorrowedLuma::tight_grey(&img, 320, 240).unwrap();
        for (config, expected) in gftt_configs() {
            for route in Route::all() {
                let mut out = Vec::new();
                GoodFeatures::new(config)
                    .detect_routed(image.as_borrowed(), eidos_core::FourCc::R8, &mut out, route)
                    .unwrap();
                let got: Vec<(u32, u32)> = out.iter().map(|k| (k.x as u32, k.y as u32)).collect();
                let want: Vec<(u32, u32)> = expected.iter().map(|&(x, y, _)| (x, y)).collect();
                assert_eq!(got, want, "{config:?} ({route:?})");
                for (k, &(_, _, q)) in out.iter().zip(&expected) {
                    assert!(
                        ulps(k.response, q) <= 64 || (k.response - q).abs() < 1e-9,
                        "{config:?}"
                    );
                    assert_eq!(k.size, config.block_size as f32);
                    assert_eq!(k.angle, -1.0);
                }
            }
        }
    });
}

/// The candidate flags read through Zbb's `ctz` give the same corners as
/// without it, on every route (recorded as the `rvv+zbb` evidence).
#[cfg(all(feature = "rvv", target_arch = "riscv64"))]
#[test]
fn zbb_good_features_match_the_plain_flags() {
    let zbb = eidos_frame::rvv::zbb();
    crate::accel::conform_variant(
        "eidos.features.good_features",
        daedalus_accel::Backend::Rvv,
        "zbb",
        &[daedalus_accel::Ext::Zbb],
        zbb && eidos_frame::rvv::available(),
        || {
            for (w, h, seed) in [(320usize, 240usize, 1u32), (97, 61, 2), (640, 480, 3)] {
                let img = scene(w, h, seed);
                let image = BorrowedLuma::tight_grey(&img, w, h).unwrap();
                for (config, _) in gftt_configs() {
                    for route in Route::all() {
                        let run = |off: bool| {
                            crate::gftt::ZBB_OFF.with(|z| z.set(off));
                            let mut out = Vec::new();
                            GoodFeatures::new(config)
                                .detect_routed(
                                    image.as_borrowed(),
                                    eidos_core::FourCc::R8,
                                    &mut out,
                                    route,
                                )
                                .unwrap();
                            crate::gftt::ZBB_OFF.with(|z| z.set(false));
                            out.iter()
                                .map(|k| (k.x.to_bits(), k.y.to_bits(), k.response.to_bits()))
                                .collect::<Vec<_>>()
                        };
                        assert_eq!(run(false), run(true), "{w}x{h} {config:?} ({route:?})");
                    }
                }
            }
        },
    );
}

/// Two crossing edges (a bright quadrant) give one corner at the crossing.
#[test]
fn good_features_finds_a_quadrant_corner() {
    let (w, h) = (40, 40);
    let img: Vec<u8> = (0..w * h)
        .map(|i| if i % w >= 20 && i / w >= 20 { 220 } else { 30 })
        .collect();
    let mut out = Vec::new();
    GoodFeatures::new(GoodFeaturesConfig {
        max_corners: 5,
        min_distance: 5.0,
        ..GoodFeaturesConfig::default()
    })
    .detect(BorrowedLuma::tight_grey(&img, w, h).unwrap(), &mut out)
    .unwrap();
    assert_eq!(out.len(), 1);
    assert!((out[0].x - 19.5).abs() <= 0.5 && (out[0].y - 19.5).abs() <= 0.5);
}

/// A region search finds exactly the full detection's local maxima inside
/// the rectangle above the threshold, wherever the rectangle sits (inside,
/// against a border, past the image).
#[test]
fn region_corners_are_the_full_frames_inside_the_rectangle() {
    let (w, h) = (129, 97);
    let img = scene(w, h, 5);
    let image = BorrowedLuma::tight_grey(&img, w, h).unwrap();
    let mut gftt = GoodFeatures::new(GoodFeaturesConfig {
        max_corners: 0,
        quality_level: 1e-6,
        min_distance: 0.0,
        ..GoodFeaturesConfig::default()
    });
    let mut all = Vec::new();
    gftt.detect(image.as_borrowed(), &mut all).unwrap();
    let threshold = all[all.len() / 3].response;
    for rect in [(20, 10, 70, 42), (0, 0, 33, 30), (96, 64, 200, 200)] {
        let mut expected: Vec<(u32, u32)> = all
            .iter()
            .filter(|k| {
                let (x, y) = (k.x as usize, k.y as usize);
                k.response > threshold && x >= rect.0 && x < rect.2 && y >= rect.1 && y < rect.3
            })
            .map(|k| (k.x as u32, k.y as u32))
            .collect();
        let mut found = Vec::new();
        gftt.detect_region(image.as_borrowed(), rect, threshold, &mut found)
            .unwrap();
        let mut got: Vec<(u32, u32)> = found.iter().map(|k| (k.x as u32, k.y as u32)).collect();
        expected.sort_unstable();
        got.sort_unstable();
        assert!(!expected.is_empty());
        assert_eq!(got, expected, "{rect:?}");
    }
}

/// A NaN threshold is refused on every region route (the bounded block-3
/// minimum eigenvalue, the other blocks, Harris) and for every rectangle,
/// empty ones included, leaving `out` as it was.
#[test]
fn region_search_refuses_a_nan_threshold_on_every_route() {
    let (w, h) = (64, 48);
    let img = scene(w, h, 5);
    let image = BorrowedLuma::tight_grey(&img, w, h).unwrap();
    for (block_size, use_harris) in [(3, false), (5, false), (3, true), (4, true)] {
        let mut gftt = GoodFeatures::new(GoodFeaturesConfig {
            max_corners: 0,
            quality_level: 1e-6,
            min_distance: 0.0,
            block_size,
            use_harris,
            ..GoodFeaturesConfig::default()
        });
        for rect in [
            (8, 8, 40, 30),
            (0, 0, w, h),
            (10, 10, 10, 20),
            (70, 0, 90, 10),
        ] {
            let mut out = Vec::new();
            assert!(
                gftt.detect_region(image.as_borrowed(), rect, f32::NAN, &mut out)
                    .is_err(),
                "block {block_size} harris {use_harris} {rect:?}"
            );
            assert!(out.is_empty());
        }
    }
}

/// The bound that limits a region's map changes nothing: the same corners
/// with the same responses as the whole rectangle's map, for rectangles
/// and thresholds where it cuts the map short, skips it, or keeps it all.
#[test]
fn bounded_region_corners_match_the_whole_rectangles() {
    crate::accel::conform_scalar_and_compiler_neon(&["eidos.features.response_reach_scan"], || {
        let (w, h) = (161, 121);
        let mut img = scene(w, h, 9);
        // A flat band with faint noise, where most rectangles have no corner.
        for y in 60..h {
            for x in 0..w {
                img[y * w + x] = 120 + ((x * 7 + y * 13) % 3) as u8;
            }
        }
        let image = BorrowedLuma::tight_grey(&img, w, h).unwrap();
        let mut gftt = GoodFeatures::new(GoodFeaturesConfig {
            max_corners: 0,
            quality_level: 1e-6,
            min_distance: 0.0,
            ..GoodFeaturesConfig::default()
        });
        let mut all = Vec::new();
        gftt.detect(image.as_borrowed(), &mut all).unwrap();
        let (mut found_any, mut empty) = (false, false);
        for threshold in [
            0.0,
            all[all.len() / 2].response,
            all[all.len() / 8].response,
            all[0].response,
        ] {
            for rect in [
                (0, 0, 32, 32),
                (32, 0, 128, 32),
                (0, 32, 161, 64),
                (40, 50, 72, 90),
                (96, 64, 200, 200),
                (130, 90, 161, 121),
                (5, 100, 9, 104),
            ] {
                let (mut bounded, mut whole) = (Vec::new(), Vec::new());
                gftt.detect_region_with(image.as_borrowed(), rect, threshold, true, &mut bounded)
                    .unwrap();
                gftt.detect_region_with(image.as_borrowed(), rect, threshold, false, &mut whole)
                    .unwrap();
                let key = |k: &KeyPoint| (k.x.to_bits(), k.y.to_bits(), k.response.to_bits());
                assert_eq!(
                    bounded.iter().map(key).collect::<Vec<_>>(),
                    whole.iter().map(key).collect::<Vec<_>>(),
                    "{rect:?} at {threshold}"
                );
                found_any |= !whole.is_empty();
                empty |= whole.is_empty();
            }
        }
        assert!(found_any && empty);
    });
}

/// The bound's pre-filter against the whole rectangle's exact map, on
/// adversarial images: random noise, flat (0 and 255), saturated blocks and
/// stripes, and a ramp; at thresholds equal to exact responses (a corner
/// must exceed its threshold strictly), just below them, and at zero; over
/// rectangles inside, across and on every image border. Same corners, same
/// responses, same order.
#[test]
fn bounded_region_matches_the_exact_map_on_adversarial_images() {
    let (w, h) = (97, 73);
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let images: Vec<Vec<u8>> = vec![
        (0..w * h).map(|_| next() as u8).collect(),
        vec![0; w * h],
        vec![255; w * h],
        (0..w * h)
            .map(|i| {
                if ((i % w) / 5 + (i / w) / 5) % 2 == 0 {
                    0
                } else {
                    255
                }
            })
            .collect(),
        (0..w * h)
            .map(|i| if (i % w) % 2 == 0 { 0 } else { 255 })
            .collect(),
        (0..w * h)
            .map(|i| {
                if (i / w) % 3 == 0 {
                    255
                } else {
                    (next() % 4) as u8 + 250
                }
            })
            .collect(),
        (0..w * h).map(|i| ((i % w) * 2 + (i / w)) as u8).collect(),
        scene(w, h, 5),
    ];
    let rects = [
        (0, 0, w, h),
        (0, 0, 32, 32),
        (32, 0, 64, 32),
        (64, 32, 97, 73),
        (0, 41, 40, 73),
        (10, 10, 13, 12),
        (90, 0, 97, 73),
        (1, 1, 2, 2),
    ];
    let mut gftt = GoodFeatures::new(GoodFeaturesConfig {
        max_corners: 0,
        quality_level: 1e-9,
        min_distance: 0.0,
        ..GoodFeaturesConfig::default()
    });
    let mut compared = 0;
    for img in &images {
        let image = BorrowedLuma::tight_grey(img, w, h).unwrap();
        let mut map = Vec::new();
        response_map(
            &image,
            3,
            CornerMeasure::MinEigenValue,
            &mut ResponseScratch::default(),
            Route::best(),
            &mut map,
        )
        .unwrap();
        let mut values: Vec<f32> = map.iter().copied().filter(|v| *v > 0.0).collect();
        values.sort_unstable_by(f32::total_cmp);
        let mut thresholds = vec![0.0f32, -1.0];
        for k in [
            0,
            values.len() / 4,
            values.len() / 2,
            values.len().saturating_sub(1),
        ] {
            if let Some(&v) = values.get(k) {
                thresholds.extend([v, f32::from_bits(v.to_bits() - 1), v * 0.999]);
            }
        }
        for &threshold in &thresholds {
            for rect in rects {
                let (mut bounded, mut whole) = (Vec::new(), Vec::new());
                gftt.detect_region_with(image.as_borrowed(), rect, threshold, true, &mut bounded)
                    .unwrap();
                gftt.detect_region_with(image.as_borrowed(), rect, threshold, false, &mut whole)
                    .unwrap();
                let key = |k: &KeyPoint| (k.x.to_bits(), k.y.to_bits(), k.response.to_bits());
                assert_eq!(
                    bounded.iter().map(key).collect::<Vec<_>>(),
                    whole.iter().map(key).collect::<Vec<_>>(),
                    "{rect:?} at {threshold}"
                );
                compared += whole.len();
            }
        }
    }
    assert!(compared > 1000, "{compared}");
}

/// `cornerSubPix` against OpenCV for both windows (`data/subpix.txt`), and
/// `getRectSubPix` patches.
#[test]
fn corner_subpix_matches_opencv() {
    crate::accel::conform_scalar(&["eidos.features.corner_subpix"], || {
        let img = scene(320, 240, 1);
        let image = BorrowedLuma::tight_grey(&img, 320, 240).unwrap();
        let mut lines = include_str!("data/subpix.txt").lines().peekable();
        let mut windows = 0;
        while let Some(line) = lines.next() {
            let f: Vec<&str> = line.split_whitespace().collect();
            if f[0] == "window" {
                let config = CornerSubPixConfig {
                    half_window: (f[1].parse().unwrap(), f[2].parse().unwrap()),
                    zero_zone: (f[3] != "-1")
                        .then(|| (f[3].parse().unwrap(), f[4].parse().unwrap())),
                    max_iterations: Some(40),
                    epsilon: Some(0.001),
                };
                let n: usize = f[5].parse().unwrap();
                let mut points = Vec::new();
                let mut expected = Vec::new();
                for _ in 0..n {
                    let g: Vec<&str> = lines.next().unwrap().split_whitespace().collect();
                    points.push(KeyPoint::new(
                        g[0].parse().unwrap(),
                        g[1].parse().unwrap(),
                        3.0,
                    ));
                    expected.push((hex_f32(g[2]), hex_f32(g[3])));
                }
                CornerSubPix::new(config)
                    .refine(image.as_borrowed(), &mut points)
                    .unwrap();
                for (p, (x, y)) in points.iter().zip(expected) {
                    assert!(
                        (p.x - x).abs() < 2e-3 && (p.y - y).abs() < 2e-3,
                        "{config:?}: ({}, {}) vs ({x}, {y})",
                        p.x,
                        p.y
                    );
                }
                windows += 1;
            } else if f[0] == "rect" {
                let centre = (hex_f32(f[1]), hex_f32(f[2]));
                let mut patch = alloc::vec![0.0f32; 9 * 7];
                crate::subpix::rect_sub_pix(&image, centre, 9, 7, &mut patch);
                for (got, want) in patch.iter().zip(f[3..].iter().map(|v| hex_f32(v))) {
                    assert!(ulps(*got, want) <= 2, "{centre:?}: {got} vs {want}");
                }
            }
        }
        assert_eq!(windows, 2);
    });
}

/// An X-junction (two dark and two bright quadrants) is point-symmetric
/// about its centre, so refinement from an offset start must land there:
/// between pixels, or on a pixel whose row and column are mid-grey.
#[test]
fn corner_subpix_finds_the_centre_of_an_x_junction() {
    let (w, h) = (48, 48);
    for (cx, cy) in [(23.5f32, 24.5f32), (20.0, 22.0)] {
        let img: Vec<u8> = (0..w * h)
            .map(|i| {
                let (x, y) = ((i % w) as f32, (i / w) as f32);
                if x == cx || y == cy {
                    125
                } else if (x - cx) * (y - cy) > 0.0 {
                    220
                } else {
                    30
                }
            })
            .collect();
        let mut points = [KeyPoint::new(cx - 1.2, cy + 1.4, 3.0)];
        CornerSubPix::new(CornerSubPixConfig::default())
            .refine(BorrowedLuma::tight_grey(&img, w, h).unwrap(), &mut points)
            .unwrap();
        assert!((points[0].x - cx).abs() < 1e-3, "{}", points[0].x);
        assert!((points[0].y - cy).abs() < 1e-3, "{}", points[0].y);
    }
}

/// The pure `i32`/`f32` response path used on 32-bit targets without hardware
/// `f64` matches both OpenCV (`data/corner_maps.txt`) and the `f64` path across
/// all block sizes up to `MAX_BLOCK_SIZE = 31` with zero overflow or drift.
#[test]
fn f32_response_path_matches_opencv_and_exact_path() {
    use crate::response::f32_path::{F32ResponseScratch, response_map_f32};

    let (w, h) = (129, 97);
    let img = scene(w, h, 5);
    let image = BorrowedLuma::tight_grey(&img, w, h).unwrap();
    let mut f32_scratch = F32ResponseScratch::default();
    let mut exact_scratch = ResponseScratch::default();
    let mut got_map = Vec::new();
    let mut ref_map = Vec::new();

    for line in include_str!("data/corner_maps.txt").lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        let bs: u32 = f[1].parse().unwrap();
        let measure = if f[0] == "eig" {
            CornerMeasure::MinEigenValue
        } else {
            CornerMeasure::Harris { k: 0.04 }
        };
        let (max, min) = (hex_f32(f[2]), hex_f32(f[3]));
        let scale = max.abs().max(min.abs());

        response_map_f32(&image, bs, measure, &mut f32_scratch, &mut got_map);
        response_map(
            &image,
            bs,
            measure,
            &mut exact_scratch,
            Route::Scalar,
            &mut ref_map,
        )
        .unwrap();

        let got_max = got_map.iter().copied().fold(f32::MIN, f32::max);
        assert!((got_max - max).abs() <= scale * 2e-6, "{} {bs} max", f[0]);
        for (i, (&a, &b)) in got_map.iter().zip(&ref_map).enumerate() {
            assert!(
                (a - b).abs() <= scale * 2e-6,
                "{} {bs} pixel {i}: f32={a} exact={b}",
                f[0]
            );
        }
    }

    // Exercise MAX_BLOCK_SIZE = 31 on a maximal-contrast checkerboard (worst-case i32 sum).
    let extreme: Vec<u8> = (0..64 * 64)
        .map(|i| {
            if ((i % 64) + (i / 64)) % 2 == 0 {
                0
            } else {
                255
            }
        })
        .collect();
    let ext_img = BorrowedLuma::tight_grey(&extreme, 64, 64).unwrap();
    for measure in [
        CornerMeasure::MinEigenValue,
        CornerMeasure::Harris { k: 0.04 },
    ] {
        response_map_f32(&ext_img, 31, measure, &mut f32_scratch, &mut got_map);
        response_map(
            &ext_img,
            31,
            measure,
            &mut exact_scratch,
            Route::Scalar,
            &mut ref_map,
        )
        .unwrap();
        let scale = ref_map
            .iter()
            .copied()
            .fold(0.0f32, |acc, v| acc.max(v.abs()))
            .max(1e-6);
        for (i, (&a, &b)) in got_map.iter().zip(&ref_map).enumerate() {
            assert!(
                (a - b).abs() <= scale * 2e-6,
                "bs=31 {measure:?} pixel {i}: f32={a} exact={b}"
            );
        }
    }
}

/// Full-frame Shi-Tomasi (`block_size == 3`, `MinEigenValue`) via the
/// streaming reach-bounded path matches the exact `response_map` + 3x3 peak
/// selection bit-for-bit across adversarial images, tiny sizes, and routes.
#[test]
fn bounded_full_good_features_match_exact_map_on_adversarial_images() {
    let mut seed = 0x517c_c1b7_2722_0a95u64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    let mut cases: Vec<(usize, usize, Vec<u8>)> = Vec::new();
    for (w, h) in [(3, 3), (4, 4), (9, 9), (10, 10), (17, 13), (97, 73)] {
        cases.push((w, h, (0..w * h).map(|_| next() as u8).collect()));
    }
    let (w, h) = (97, 73);
    cases.push((w, h, alloc::vec![0; w * h]));
    cases.push((w, h, alloc::vec![255; w * h]));
    cases.push((
        w,
        h,
        (0..w * h)
            .map(|i| if (i % w) % 2 == 0 { 0 } else { 255 })
            .collect(),
    ));
    // Dark top half, bright corner at the bottom (dynamic floor jump mid-image).
    let mut late = alloc::vec![10u8; w * h];
    for y in h - 12..h {
        for x in w - 12..w {
            late[y * w + x] = 240;
        }
    }
    cases.push((w, h, late));
    // Strongest corner on the top border (y == 0), weaker corners inside.
    let mut border_peak = scene(w, h, 7);
    for x in 10..20 {
        border_peak[x] = if x % 2 == 0 { 0 } else { 255 };
    }
    cases.push((w, h, border_peak));

    for (w, h, img) in &cases {
        let image = BorrowedLuma::tight_grey(img, *w, *h).unwrap();
        let mut map = Vec::new();
        response_map(
            &image,
            3,
            CornerMeasure::MinEigenValue,
            &mut ResponseScratch::default(),
            Route::Scalar,
            &mut map,
        )
        .unwrap();
        let max_val = map.iter().copied().fold(f32::MIN, f32::max);
        for quality_level in [1e-6, 0.01, 0.25, 0.99] {
            let threshold = (f64::from(max_val) * quality_level) as f32;
            let mut want: Vec<(u32, u32, u32)> = Vec::new();
            for y in 1..h.saturating_sub(1) {
                for x in 1..w.saturating_sub(1) {
                    let v = map[y * w + x];
                    if v <= threshold {
                        continue;
                    }
                    let is_max = (y - 1..=y + 1).all(|yy| {
                        map[yy * w + x - 1..=yy * w + x + 1]
                            .iter()
                            .all(|&n| n <= v)
                    });
                    if is_max {
                        want.push((x as u32, y as u32, v.to_bits()));
                    }
                }
            }
            want.sort_unstable_by(|a, b| {
                f32::from_bits(b.2)
                    .total_cmp(&f32::from_bits(a.2))
                    .then((b.1 * *w as u32 + b.0).cmp(&(a.1 * *w as u32 + a.0)))
            });
            let config = GoodFeaturesConfig {
                max_corners: 0,
                quality_level,
                min_distance: 0.0,
                block_size: 3,
                use_harris: false,
                harris_k: 0.04,
            };
            for route in Route::all() {
                let mut gftt = GoodFeatures::new(config);
                let mut out = Vec::new();
                gftt.detect_routed(image.as_borrowed(), eidos_core::FourCc::R8, &mut out, route)
                    .unwrap();
                let got: Vec<(u32, u32, u32)> = out
                    .iter()
                    .map(|k| (k.x as u32, k.y as u32, k.response.to_bits()))
                    .collect();
                assert_eq!(got, want, "{w}x{h} q={quality_level} route={route:?}");
            }
        }
    }
}
