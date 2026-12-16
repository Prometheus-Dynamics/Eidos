use alloc::vec::Vec;

use super::hex_f32;
use super::scene::scene;
use crate::route::Route;
use crate::{BinaryDescriptors, KeyPoint, Orb, OrbConfig, OrbScore};
use eidos_frame::BorrowedLuma;

struct Reference {
    config: OrbConfig,
    size: (usize, usize, u32),
    keypoints: Vec<KeyPoint>,
    descriptors: Vec<[u8; 32]>,
}

fn descriptor(hex: &str) -> [u8; 32] {
    core::array::from_fn(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap())
}

fn references() -> Vec<Reference> {
    let mut out: Vec<Reference> = Vec::new();
    for line in include_str!("data/orb.txt").lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f[0] == "orb" {
            let mut config = OrbConfig {
                n_features: f[1].parse().unwrap(),
                ..OrbConfig::default()
            };
            for option in &f[6..] {
                let (key, value) = option.split_once('=').unwrap();
                match key {
                    "scoreType" => config.score = OrbScore::Fast,
                    "patchSize" => config.patch_size = value.parse().unwrap(),
                    "edgeThreshold" => config.edge_threshold = value.parse().unwrap(),
                    _ => panic!("unknown option {key}"),
                }
            }
            out.push(Reference {
                config,
                size: (
                    f[2].parse().unwrap(),
                    f[3].parse().unwrap(),
                    f[4].parse().unwrap(),
                ),
                keypoints: Vec::new(),
                descriptors: Vec::new(),
            });
        } else {
            let reference = out.last_mut().unwrap();
            let mut k = KeyPoint::new(hex_f32(f[0]), hex_f32(f[1]), hex_f32(f[2]));
            k.angle = hex_f32(f[3]);
            k.response = hex_f32(f[4]);
            k.octave = f[5].parse().unwrap();
            reference.keypoints.push(k);
            reference.descriptors.push(descriptor(f[6]));
        }
    }
    out
}

fn differing_bits(a: &[u8; 32], b: &[u8; 32]) -> u32 {
    a.iter().zip(b).map(|(x, y)| (x ^ y).count_ones()).sum()
}

/// ORB against OpenCV 4.13's `ORB::detectAndCompute` (`data/orb.txt`):
/// the same keypoints (position, octave, size, response and angle), and
/// descriptors that differ only where OpenCV's fused-multiply-add Gaussian
/// rounds a pixel the other way. Every route gives the same output.
#[test]
fn orb_matches_opencv() {
    crate::accel::conform_scalar(&["eidos.features.orb"], || {
        for reference in references() {
            let (w, h, seed) = reference.size;
            let img = scene(w, h, seed);
            let image = BorrowedLuma::tight_grey(&img, w, h).unwrap();
            let mut outputs = Vec::new();
            for route in Route::all() {
                let mut keypoints = Vec::new();
                let mut descriptors = BinaryDescriptors::default();
                Orb::new(reference.config)
                    .run(
                        image.as_borrowed(),
                        eidos_core::FourCc::R8,
                        &mut keypoints,
                        Some(&mut descriptors),
                        route,
                    )
                    .unwrap();
                outputs.push((keypoints, descriptors));
            }
            for other in &outputs[1..] {
                assert_eq!(
                    other.0, outputs[0].0,
                    "{:?}: route keypoints differ",
                    reference.config
                );
                assert_eq!(
                    other.1, outputs[0].1,
                    "{:?}: route descriptors differ",
                    reference.config
                );
            }
            let (keypoints, descriptors) = &outputs[0];
            assert_eq!(
                keypoints.len(),
                reference.keypoints.len(),
                "{:?}",
                reference.config
            );
            let mut identical = 0;
            let mut flipped = 0;
            for (expected, want) in reference.keypoints.iter().zip(&reference.descriptors) {
                let index = keypoints
                    .iter()
                    .position(|k| {
                        k.octave == expected.octave && k.x == expected.x && k.y == expected.y
                    })
                    .unwrap_or_else(|| {
                        panic!("{:?}: no keypoint at {expected:?}", reference.config)
                    });
                let got = keypoints[index];
                assert_eq!(got.size, expected.size);
                assert_eq!(got.response, expected.response, "{expected:?}");
                assert!(
                    (got.angle - expected.angle).abs() < 1e-3,
                    "{got:?} vs {expected:?}"
                );
                let mut bytes = [0u8; 32];
                descriptors.row_bytes(index, &mut bytes);
                let bits = differing_bits(&bytes, want);
                flipped += bits;
                identical += usize::from(bits == 0);
            }
            let n = reference.keypoints.len();
            assert!(
                identical * 100 >= n * 97,
                "{:?}: {identical} of {n} descriptors identical",
                reference.config
            );
            assert!(flipped as usize * 1000 <= n * 256, "{flipped} bits differ");
        }
    });
}

/// `ORB::compute` with given keypoints at 36 angles and three octaves
/// (`data/orb_angles.txt`): the rotated pattern samples the same pixels.
#[test]
fn orb_compute_matches_opencv_at_given_angles() {
    let img = scene(320, 240, 4);
    let image = BorrowedLuma::tight_grey(&img, 320, 240).unwrap();
    let mut keypoints: Vec<KeyPoint> = (0..36)
        .map(|i| {
            let octave = i % 3;
            let mut k = KeyPoint::new(
                100.0 + 3.0 * i as f32,
                90.0 + 2.0 * (i % 7) as f32,
                31.0 * 1.2f32.powi(octave),
            );
            k.angle = i as f32 * 10.0 + 0.37;
            k.octave = octave;
            k
        })
        .collect();
    let mut descriptors = BinaryDescriptors::default();
    Orb::new(OrbConfig::default())
        .compute(image, &mut keypoints, &mut descriptors)
        .unwrap();
    let mut lines = include_str!("data/orb_angles.txt").lines();
    let n: usize = lines.next().unwrap()[7..].parse().unwrap();
    assert_eq!(keypoints.len(), n);
    let mut flipped = 0;
    for (i, line) in lines.enumerate() {
        let f: Vec<&str> = line.split_whitespace().collect();
        assert_eq!(keypoints[i].x, hex_f32(f[0]));
        assert_eq!(keypoints[i].y, hex_f32(f[1]));
        assert_eq!(keypoints[i].octave, f[3].parse::<i32>().unwrap());
        let mut bytes = [0u8; 32];
        descriptors.row_bytes(i, &mut bytes);
        flipped += differing_bits(&bytes, &descriptor(f[4]));
    }
    assert!(flipped <= 4, "{flipped} bits differ");
}

/// Small and degenerate inputs give empty or partial results, never a
/// panic: frames smaller than the patch, one-pixel frames, and given
/// keypoints off the image or on levels too small to exist.
#[test]
fn orb_and_brief_handle_tiny_frames_and_stray_keypoints() {
    for (w, h) in [(1, 1), (7, 5), (40, 30), (64, 64)] {
        let img = scene(w, h, 3);
        let image = BorrowedLuma::tight_grey(&img, w, h).unwrap();
        let mut keypoints = Vec::new();
        let mut descriptors = BinaryDescriptors::default();
        Orb::new(OrbConfig::default())
            .detect_and_compute(image.as_borrowed(), &mut keypoints, &mut descriptors)
            .unwrap();
        assert_eq!(keypoints.len(), descriptors.len());
        let mut stray: Vec<KeyPoint> = [
            (-3.0, 2.0, 0),
            (1.0, 1.0, 9),
            (w as f32, 0.0, 0),
            (0.5, 0.5, 0),
        ]
        .iter()
        .map(|&(x, y, octave)| {
            let mut k = KeyPoint::new(x, y, 31.0);
            k.octave = octave;
            k.angle = 45.0;
            k
        })
        .collect();
        Orb::new(OrbConfig {
            edge_threshold: 0,
            ..OrbConfig::default()
        })
        .compute(image.as_borrowed(), &mut stray, &mut descriptors)
        .unwrap();
        assert_eq!(stray.len(), descriptors.len());
        assert!(stray.iter().all(|k| k.x >= 0.0 && k.x < w as f32));
        let mut points = alloc::vec![KeyPoint::new(w as f32 / 2.0, h as f32 / 2.0, 7.0)];
        crate::Brief::new(crate::BriefConfig::default())
            .compute(image.as_borrowed(), &mut points, &mut descriptors)
            .unwrap();
        assert_eq!(points.len(), descriptors.len());
    }
}

/// The pyramid's resize is OpenCV's `INTER_LINEAR_EXACT` byte for byte, down,
/// up and to extreme shapes (`data/resize_exact.txt`, FNV digests of
/// `cv2.resize`).
#[test]
fn pyramid_resize_matches_opencv_linear_exact() {
    crate::accel::conform_scalar(&["eidos.features.feature_pyramid"], || {
        let img = scene(161, 97, 4);
        let image = BorrowedLuma::tight_grey(&img, 161, 97).unwrap();
        for line in include_str!("data/resize_exact.txt").lines() {
            let f: Vec<&str> = line.split_whitespace().collect();
            let (w, h): (usize, usize) = (f[0].parse().unwrap(), f[1].parse().unwrap());
            let out = crate::pyramid::resize_exact(&image, w, h);
            let digest = super::scene::fnv(out.iter().map(|&b| i64::from(b)));
            assert_eq!(format!("{digest:016x}"), f[2], "{w}x{h}");
        }
    });
}

/// The descriptors smooth only the pixels around the keypoints, so a reused
/// operation's buffers hold the previous frame elsewhere: the results must
/// still be a fresh operation's, on every route.
#[test]
fn descriptors_do_not_depend_on_earlier_frames() {
    let frames: Vec<Vec<u8>> = (1..4).map(|seed| scene(320, 240, seed)).collect();
    let images: Vec<BorrowedLuma<'_>> = frames
        .iter()
        .map(|f| BorrowedLuma::tight_grey(f, 320, 240).unwrap())
        .collect();
    let routes = core::iter::once(Route::Scalar).chain(Route::all());
    for route in routes {
        let mut reused = Orb::new(OrbConfig::default());
        let mut brief = crate::Brief::new(crate::BriefConfig::default());
        for (i, image) in images.iter().enumerate() {
            let (mut kp, mut desc) = (Vec::new(), BinaryDescriptors::default());
            reused
                .run(
                    image.as_borrowed(),
                    eidos_core::FourCc::R8,
                    &mut kp,
                    Some(&mut desc),
                    route,
                )
                .unwrap();
            let (mut want_kp, mut want) = (Vec::new(), BinaryDescriptors::default());
            Orb::new(OrbConfig::default())
                .run(
                    image.as_borrowed(),
                    eidos_core::FourCc::R8,
                    &mut want_kp,
                    Some(&mut want),
                    route,
                )
                .unwrap();
            assert_eq!((&kp, &desc), (&want_kp, &want), "orb frame {i} {route:?}");
            // The previous frame's keypoints, described on this one.
            let mut given = want_kp.clone();
            if i > 0 {
                let other = images[i - 1].as_borrowed();
                reused
                    .run(other, eidos_core::FourCc::R8, &mut given, None, route)
                    .unwrap();
            }
            let mut fresh_given = given.clone();
            reused
                .compute(image.as_borrowed(), &mut given, &mut desc)
                .unwrap();
            Orb::new(OrbConfig::default())
                .compute(image.as_borrowed(), &mut fresh_given, &mut want)
                .unwrap();
            assert_eq!((&given, &desc), (&fresh_given, &want), "compute frame {i}");
            let mut points = want_kp.clone();
            brief
                .compute_routed(
                    image.as_borrowed(),
                    eidos_core::FourCc::R8,
                    &mut points,
                    &mut desc,
                    route,
                )
                .unwrap();
            let mut fresh_points = want_kp.clone();
            crate::Brief::new(crate::BriefConfig::default())
                .compute_routed(
                    image.as_borrowed(),
                    eidos_core::FourCc::R8,
                    &mut fresh_points,
                    &mut want,
                    route,
                )
                .unwrap();
            assert_eq!(
                (&points, &desc),
                (&fresh_points, &want),
                "brief frame {i} {route:?}"
            );
        }
    }
}
