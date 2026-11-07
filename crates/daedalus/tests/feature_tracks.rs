//! `features.detect_points` and `features.track` on synthetic textures whose
//! shift is known: spread and spacing of the corners, the mask, stable track
//! ids, replenishment of empty cells, frame size changes, and the ports.

#![allow(unsafe_code)]

mod common;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::collections::HashSet;
use std::sync::Arc;

use daedalus::registry::ids::NodeId;
use daedalus::runtime::handles::PortHandle;
use eidos_core::{FrameLease, MaskFrame};
use eidos_daedalus::feature_tracks::{
    DetectPointsState, FeatureDetector, FeatureLkConfig, FeaturePointsConfig, FeatureTracksState,
    ReplenishConfig, features_detect_points_impl, features_track_impl,
};
use eidos_daedalus::templates::ports;
use eidos_daedalus::types::{
    Detections, FeatureTracks, ImagePoints, KnownTagPoses, Mask, MultiTagPose, PyramidPlacement,
    TagPoseSolutions,
};
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};
use styx_core::daedalus::shared_frame_payload;

/// Three octaves of smooth value noise: corners everywhere, no period.
fn texture(x: f32, y: f32) -> f32 {
    0.5 * value_noise(x, y, 40.0, 1)
        + 0.3 * value_noise(x, y, 13.0, 2)
        + 0.2 * value_noise(x, y, 5.0, 3)
}

fn value_noise(x: f32, y: f32, cell: f32, seed: u32) -> f32 {
    let lattice = |i: i32, j: i32| -> f32 {
        let mut h = (i as u32).wrapping_mul(0x9E37_79B1)
            ^ (j as u32).wrapping_mul(0x85EB_CA77)
            ^ seed.wrapping_mul(0xC2B2_AE3D);
        h ^= h >> 15;
        h = h.wrapping_mul(0x2C1B_3C6D);
        h ^= h >> 12;
        (h & 0xFF) as f32
    };
    let (gx, gy) = (x / cell, y / cell);
    let (i, j) = (gx.floor() as i32, gy.floor() as i32);
    let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (smooth(gx - gx.floor()), smooth(gy - gy.floor()));
    let top = lattice(i, j) * (1.0 - u) + lattice(i + 1, j) * u;
    let bottom = lattice(i, j + 1) * (1.0 - u) + lattice(i + 1, j + 1) * u;
    top * (1.0 - v) + bottom * v
}

/// A grey frame whose pixel `(x, y)` is `value(x, y)`.
fn grey(width: u32, height: u32, value: impl Fn(f32, f32) -> f32) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize { width, height })
        .format(FixtureFormat::Grey)
        .stride_padding(3)
        .build()
        .expect("grey frame");
    {
        let mut planes = frame.planes_mut();
        let mut plane = planes.pop().expect("plane");
        let stride = plane.stride();
        for y in 0..height as usize {
            for x in 0..width as usize {
                plane.data()[y * stride + x] =
                    value(x as f32, y as f32).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    frame
}

/// The texture moved by `(dx, dy)`: a point at p in the previous frame is at
/// p + (dx, dy) in this one.
fn shifted(width: u32, height: u32, dx: f32, dy: f32) -> Arc<FrameLease> {
    Arc::new(grey(width, height, move |x, y| texture(x - dx, y - dy)))
}

/// A grey frame whose rows are padded by `padding` bytes (its stride is the
/// width plus that padding).
fn grey_padded(
    width: u32,
    height: u32,
    padding: usize,
    value: impl Fn(f32, f32) -> f32,
) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize { width, height })
        .format(FixtureFormat::Grey)
        .stride_padding(padding)
        .build()
        .expect("grey frame");
    {
        let mut planes = frame.planes_mut();
        let mut plane = planes.pop().expect("plane");
        let stride = plane.stride();
        for y in 0..height as usize {
            for x in 0..width as usize {
                plane.data()[y * stride + x] =
                    value(x as f32, y as f32).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    frame
}

/// A frame-size mask of the pixels `foreground` accepts.
fn mask(width: u32, height: u32, foreground: impl Fn(usize, usize) -> bool) -> Mask {
    let frame = grey(width, height, |x, y| {
        if foreground(x as usize, y as usize) {
            255.0
        } else {
            0.0
        }
    });
    Mask {
        mask: MaskFrame::try_from_frame(frame).expect("mask frame"),
        placement: PyramidPlacement {
            level: 0,
            width,
            height,
            frame_width: width,
            frame_height: height,
        },
    }
}

fn detect_config() -> FeaturePointsConfig {
    FeaturePointsConfig {
        max_points: 60,
        min_distance: 10.0,
        cell_size: 40,
        max_per_cell: 2,
        ..FeaturePointsConfig::default()
    }
}

#[test]
fn detected_corners_are_spread_and_spaced() {
    let (width, height) = (240u32, 160u32);
    let frame = Arc::new(grey(width, height, texture));
    let config = detect_config();
    let mut state = DetectPointsState::default();
    for detector in [
        FeatureDetector::ShiTomasi,
        FeatureDetector::Harris,
        FeatureDetector::Fast,
    ] {
        let config = FeaturePointsConfig { detector, ..config };
        let out = features_detect_points_impl(Arc::clone(&frame), None, config, &mut state)
            .expect("detect");
        let points = &out.points;
        assert!(!points.is_empty(), "{detector:?} finds corners");
        assert!(points.len() <= config.max_points as usize);
        for p in points.iter() {
            assert!(p.x.is_finite() && p.y.is_finite());
            assert!(p.x >= 0.0 && p.x < f64::from(width));
            assert!(p.y >= 0.0 && p.y < f64::from(height));
        }
        for (i, a) in points.iter().enumerate() {
            for b in &points[i + 1..] {
                let d = ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt();
                assert!(d >= config.min_distance - 1e-6, "{detector:?}: {d} apart");
            }
        }
        let mut per_cell = std::collections::HashMap::new();
        for p in points.iter() {
            let cell = (p.x as u32 / config.cell_size, p.y as u32 / config.cell_size);
            *per_cell.entry(cell).or_insert(0u32) += 1;
        }
        assert!(per_cell.values().all(|&n| n <= config.max_per_cell));
        // Spread: the corners cover more cells than one per cell at most
        // would allow a single cluster to.
        assert!(
            per_cell.len() >= 8,
            "{detector:?}: {} cells",
            per_cell.len()
        );
    }
}

#[test]
fn outputs_carry_the_image_size() {
    let (width, height) = (240u32, 160u32);
    let frame = Arc::new(grey(width, height, texture));
    let mut points_state = DetectPointsState::default();
    let points =
        features_detect_points_impl(Arc::clone(&frame), None, detect_config(), &mut points_state)
            .expect("detect");
    assert_eq!(
        points.image,
        Some(eidos_daedalus::types::ImageSize { width, height })
    );
    let mut state = FeatureTracksState::default();
    let tracks = features_track_impl(
        frame,
        None,
        detect_config(),
        FeatureLkConfig::default(),
        ReplenishConfig::default(),
        &mut state,
    )
    .expect("track");
    assert_eq!(
        tracks.image,
        eidos_daedalus::types::ImageSize { width, height }
    );
    // A list constant (the shape graphs already use) still parses, without
    // an image; the struct form parses with one.
    let list: ImagePoints = serde_json::from_str(r#"[{"x": 1.5, "y": 2.0}]"#).expect("list");
    assert_eq!(list.points.len(), 1);
    assert_eq!(list.image, None);
    let full: ImagePoints = serde_json::from_str(
        r#"{"points": [{"x": 1.0, "y": 2.0}], "image": {"width": 640, "height": 480}}"#,
    )
    .expect("struct");
    assert_eq!(
        full.image,
        Some(eidos_daedalus::types::ImageSize {
            width: 640,
            height: 480
        })
    );
}

#[test]
fn detection_keeps_only_the_mask_foreground() {
    let (width, height) = (240u32, 160u32);
    let frame = Arc::new(grey(width, height, texture));
    let right_half = mask(width, height, |x, _| x >= 120);
    let mut state = DetectPointsState::default();
    let out = features_detect_points_impl(
        Arc::clone(&frame),
        Some(&right_half),
        detect_config(),
        &mut state,
    )
    .expect("detect");
    assert!(!out.points.is_empty());
    assert!(out.points.iter().all(|p| p.x >= 120.0), "{:?}", out.points);
}

#[test]
fn a_mask_of_another_size_is_an_error() {
    let frame = Arc::new(grey(240, 160, texture));
    let small = mask(120, 80, |_, _| true);
    let mut state = DetectPointsState::default();
    assert!(features_detect_points_impl(frame, Some(&small), detect_config(), &mut state).is_err());
}

#[test]
fn tracks_follow_the_shift_and_keep_their_ids() {
    let (width, height) = (240u32, 160u32);
    let steps = [(1.5f32, -0.75f32), (1.0, 0.5), (-0.5, 1.0)];
    let mut frames = vec![Arc::new(grey(width, height, texture))];
    for n in 1..=steps.len() {
        let (sx, sy) = shifted_total(&steps, n);
        frames.push(shifted(width, height, sx, sy));
    }
    let config = detect_config();
    let follow = FeatureLkConfig::default();
    let mut state = FeatureTracksState::default();
    let mut previous: Option<Arc<FeatureTracks>> = None;
    for (tick, frame) in frames.iter().enumerate() {
        let out = features_track_impl(
            Arc::clone(frame),
            None,
            config,
            follow,
            ReplenishConfig::default(),
            &mut state,
        )
        .expect("track");
        let summary = out.summary;
        assert_eq!(summary.count as usize, out.tracks.len());
        assert_eq!(summary.tracked + summary.new, summary.count);
        match &previous {
            None => {
                assert_eq!(summary.tracked, 0);
                assert_eq!(summary.lost, 0);
                assert!(out.tracks.iter().all(|t| t.age == 0));
            }
            Some(before) => {
                let (dx, dy) = steps[tick - 1];
                let before_ids: std::collections::HashMap<u64, (f64, f64, u32)> = before
                    .tracks
                    .iter()
                    .map(|t| (t.id, (t.x, t.y, t.age)))
                    .collect();
                assert_eq!(
                    summary.lost as usize + summary.tracked as usize,
                    before.tracks.len()
                );
                let mut seen = HashSet::new();
                for t in out.tracks.iter() {
                    assert!(seen.insert(t.id), "id {} listed twice", t.id);
                    if t.status.name() == "tracked" {
                        let (bx, by, bage) = before_ids[&t.id];
                        assert_eq!(t.age, bage + 1);
                        // Away from the border, where the window is whole.
                        if bx < 16.0
                            || bx > f64::from(width) - 16.0
                            || by < 16.0
                            || by > f64::from(height) - 16.0
                        {
                            continue;
                        }
                        assert!(
                            (t.x - (bx + f64::from(dx))).abs() < 0.05,
                            "tick {tick} id {} x {} vs {}",
                            t.id,
                            t.x,
                            bx + f64::from(dx)
                        );
                        assert!(
                            (t.y - (by + f64::from(dy))).abs() < 0.05,
                            "tick {tick} id {} y {} vs {}",
                            t.id,
                            t.y,
                            by + f64::from(dy)
                        );
                    } else {
                        assert_eq!(t.age, 0);
                        assert!(!before_ids.contains_key(&t.id));
                    }
                }
                assert!(
                    summary.tracked * 10 >= before.summary.count * 8,
                    "tick {tick}: {} of {} tracks followed",
                    summary.tracked,
                    before.summary.count
                );
            }
        }
        previous = Some(out);
    }
}

/// The total shift of the first `n` steps.
fn shifted_total(steps: &[(f32, f32)], n: usize) -> (f32, f32) {
    steps[..n]
        .iter()
        .fold((0.0, 0.0), |(x, y), (dx, dy)| (x + dx, y + dy))
}

#[test]
fn empty_cells_are_replenished_with_new_ids() {
    let (width, height) = (240u32, 160u32);
    // Texture only in the right half on the first frame; the whole frame
    // on the second, which has corners in the left half's empty cells.
    let half = Arc::new(grey(width, height, |x, y| {
        if x >= 120.0 { texture(x, y) } else { 128.0 }
    }));
    let full = Arc::new(grey(width, height, texture));
    let config = FeaturePointsConfig {
        max_points: 120,
        ..detect_config()
    };
    let follow = FeatureLkConfig::default();
    let mut state = FeatureTracksState::default();
    let first = features_track_impl(
        Arc::clone(&half),
        None,
        config,
        follow,
        ReplenishConfig::default(),
        &mut state,
    )
    .expect("first");
    assert!(first.tracks.len() < 120, "first tick has room to fill");
    assert!(
        first.tracks.iter().all(|t| t.x >= 118.0),
        "texture is right of 120"
    );
    let max_first = first.tracks.iter().map(|t| t.id).max().unwrap_or(0);

    let second = features_track_impl(
        full,
        None,
        config,
        follow,
        ReplenishConfig::default(),
        &mut state,
    )
    .expect("second");
    let kept: HashSet<u64> = second
        .tracks
        .iter()
        .filter(|t| t.status.name() == "tracked")
        .map(|t| t.id)
        .collect();
    for t in first.tracks.iter() {
        assert!(
            kept.contains(&t.id),
            "track {} followed on the same texture",
            t.id
        );
    }
    let new_left: Vec<_> = second
        .tracks
        .iter()
        .filter(|t| t.status.name() == "new" && t.x < 120.0)
        .collect();
    assert!(
        new_left.len() >= 10,
        "left half gets {} new tracks",
        new_left.len()
    );
    assert!(
        second
            .tracks
            .iter()
            .filter(|t| t.status.name() == "new")
            .all(|t| t.id > max_first)
    );
    assert!(second.tracks.len() <= 120);
}

#[test]
fn replenishment_follows_its_cadence() {
    let (width, height) = (240u32, 160u32);
    let half = Arc::new(grey(width, height, |x, y| {
        if x >= 120.0 { texture(x, y) } else { 128.0 }
    }));
    let full = Arc::new(grey(width, height, texture));
    let config = FeaturePointsConfig {
        max_points: 120,
        ..detect_config()
    };
    let follow = FeatureLkConfig::default();
    // Never replenish: the left half stays empty even though the count is short.
    let never = ReplenishConfig {
        replenish_below: 0.0,
        replenish_every: 0,
        ..ReplenishConfig::default()
    };
    let mut state = FeatureTracksState::default();
    let first = features_track_impl(half, None, config, follow, never, &mut state).expect("first");
    assert!(first.tracks.len() < 120);
    for _ in 0..3 {
        let out = features_track_impl(Arc::clone(&full), None, config, follow, never, &mut state)
            .expect("tick");
        assert!(out.tracks.iter().all(|t| t.status.name() == "tracked"));
    }
    // Every tick: the empty cells are filled on the next tick.
    let every = ReplenishConfig {
        replenish_below: 0.0,
        replenish_every: 1,
        ..ReplenishConfig::default()
    };
    let mut state = FeatureTracksState::default();
    features_track_impl(
        Arc::new(grey(width, height, |x, y| {
            if x >= 120.0 { texture(x, y) } else { 128.0 }
        })),
        None,
        config,
        follow,
        every,
        &mut state,
    )
    .expect("first");
    let out = features_track_impl(full, None, config, follow, every, &mut state).expect("tick");
    assert!(
        out.tracks
            .iter()
            .any(|t| t.status.name() == "new" && t.x < 120.0)
    );
}

#[test]
fn a_tick_detects_in_at_most_its_cell_budget() {
    let (width, height) = (240u32, 160u32);
    let frame = Arc::new(grey(width, height, texture));
    let config = detect_config();
    let follow = FeatureLkConfig::default();
    let budget = |cells: u32| ReplenishConfig {
        detect_cells: cells,
        ..ReplenishConfig::default()
    };
    let mut few_state = FeatureTracksState::default();
    let few = features_track_impl(
        Arc::clone(&frame),
        None,
        config,
        follow,
        budget(2),
        &mut few_state,
    )
    .expect("few");
    let mut many_state = FeatureTracksState::default();
    let many = features_track_impl(frame, None, config, follow, budget(1000), &mut many_state)
        .expect("many");
    assert!(!few.tracks.is_empty());
    // Two cells of 40 px, with their margins, give a few corners; the whole
    // grid gives the full count.
    assert!(
        few.tracks.len() * 4 < many.tracks.len(),
        "{} vs {}",
        few.tracks.len(),
        many.tracks.len()
    );
}

#[test]
fn round_robin_detection_fills_the_frame_over_ticks() {
    let (width, height) = (240u32, 160u32);
    let frame = Arc::new(grey(width, height, texture));
    let config = detect_config();
    let follow = FeatureLkConfig::default();
    let cadence = ReplenishConfig {
        replenish_below: 1.0,
        replenish_every: 1,
        detect_cells: 4,
    };
    let mut state = FeatureTracksState::default();
    let mut last = 0;
    for _ in 0..40 {
        let out = features_track_impl(
            Arc::clone(&frame),
            None,
            config,
            follow,
            cadence,
            &mut state,
        )
        .expect("tick");
        last = out.tracks.len();
    }
    // 6 x 4 cells of 40 px, two points each: 48 is the most the grid holds.
    let ceiling = (6 * 4 * config.max_per_cell as usize).min(config.max_points as usize);
    assert!(
        last * 10 >= ceiling * 9,
        "{last} of {ceiling} after 40 ticks"
    );
}

#[test]
fn padded_rows_give_the_same_points_as_tight_rows() {
    let (width, height) = (240u32, 160u32);
    let config = detect_config();
    let tight = Arc::new(grey_padded(width, height, 0, texture));
    let padded = Arc::new(grey_padded(width, height, 37, texture));
    let mut state = DetectPointsState::default();
    let a = features_detect_points_impl(tight, None, config, &mut state).expect("tight");
    let b = features_detect_points_impl(padded, None, config, &mut state).expect("padded");
    assert_eq!(a.points, b.points);
}

#[test]
fn pyramid_companions_track_like_reduced_levels() {
    // The same frames with their half-size companions attached (the producer's
    // levels, which the tracker reads in place) and without (it reduces them).
    let (width, height) = (240u32, 160u32);
    let config = detect_config();
    let follow = FeatureLkConfig::default();
    let frames = |companions: bool| -> Vec<Arc<FrameLease>> {
        (0..4)
            .map(|i| {
                let frame = grey(width, height, |x, y| {
                    texture(x - 0.75 * i as f32, y - 0.5 * i as f32)
                });
                Arc::new(if companions {
                    frame.with_box_pyramid(3, 1).expect("companions")
                } else {
                    frame
                })
            })
            .collect()
    };
    let run = |frames: Vec<Arc<FrameLease>>| {
        let mut state = FeatureTracksState::default();
        frames
            .into_iter()
            .map(|frame| {
                features_track_impl(
                    frame,
                    None,
                    config,
                    follow,
                    ReplenishConfig::default(),
                    &mut state,
                )
                .expect("tick")
                .tracks
                .clone()
            })
            .collect::<Vec<_>>()
    };
    let with = run(frames(true));
    let without = run(frames(false));
    for (tick, (a, b)) in with.iter().zip(&without).enumerate() {
        assert_eq!(a.len(), b.len(), "tick {tick}: same tracks");
        for (x, y) in a.iter().zip(b) {
            assert_eq!(x.id, y.id);
            assert!(
                (x.x - y.x).abs() < 0.05 && (x.y - y.y).abs() < 0.05,
                "tick {tick} id {}: {:?} vs {:?}",
                x.id,
                (x.x, x.y),
                (y.x, y.y)
            );
        }
    }
}

#[test]
fn tracks_follow_a_large_shift_per_frame() {
    // About 20 px per frame: the LK pyramid covers it, and most tracks follow.
    let (width, height) = (240u32, 160u32);
    let config = detect_config();
    let follow = FeatureLkConfig::default();
    let mut state = FeatureTracksState::default();
    for tick in 0..4 {
        let frame = shifted(width, height, 20.0 * tick as f32, 0.0);
        let out = features_track_impl(
            frame,
            None,
            config,
            follow,
            ReplenishConfig::default(),
            &mut state,
        )
        .expect("tick");
        if tick > 0 {
            let followed = out
                .tracks
                .iter()
                .filter(|t| t.status.name() == "tracked")
                .count();
            assert!(
                followed * 10 >= out.tracks.len() * 7,
                "tick {tick}: {followed} of {} tracked",
                out.tracks.len()
            );
        }
    }
}

#[test]
fn the_mask_limits_new_tracks() {
    let (width, height) = (240u32, 160u32);
    let frame = Arc::new(grey(width, height, texture));
    let right = mask(width, height, |x, _| x >= 120);
    let mut state = FeatureTracksState::default();
    let out = features_track_impl(
        frame,
        Some(&right),
        detect_config(),
        FeatureLkConfig::default(),
        ReplenishConfig::default(),
        &mut state,
    )
    .expect("track");
    assert!(!out.tracks.is_empty());
    assert!(out.tracks.iter().all(|t| t.x >= 120.0));
}

#[test]
fn a_frame_size_change_ends_the_tracks_and_ids_go_on() {
    let config = detect_config();
    let follow = FeatureLkConfig::default();
    let mut state = FeatureTracksState::default();
    let big = Arc::new(grey(240, 160, texture));
    let before = features_track_impl(
        big,
        None,
        config,
        follow,
        ReplenishConfig::default(),
        &mut state,
    )
    .expect("big");
    let small = Arc::new(grey(120, 80, texture));
    let after = features_track_impl(
        small,
        None,
        config,
        follow,
        ReplenishConfig::default(),
        &mut state,
    )
    .expect("small");
    assert_eq!(after.summary.tracked, 0);
    assert_eq!(after.summary.lost as usize, before.tracks.len());
    assert!(after.tracks.iter().all(|t| t.status.name() == "new"));
    let max_before = before.tracks.iter().map(|t| t.id).max().unwrap_or(0);
    assert!(after.tracks.iter().all(|t| t.id > max_before));
    assert!(after.tracks.iter().all(|t| t.x < 120.0 && t.y < 80.0));
}

#[test]
fn tracks_stay_finite_inside_the_frame_when_the_content_runs_off() {
    let (width, height) = (160u32, 120u32);
    let config = detect_config();
    let follow = FeatureLkConfig::default();
    let mut state = FeatureTracksState::default();
    let mut count = 0usize;
    // A quick drift: content leaves the frame on one side and tracks there
    // must end rather than sit outside it.
    for tick in 0..8u32 {
        let frame = shifted(width, height, 5.0 * tick as f32, 0.0);
        let out = features_track_impl(
            frame,
            None,
            config,
            follow,
            ReplenishConfig::default(),
            &mut state,
        )
        .expect("tick");
        let ids: HashSet<u64> = out.tracks.iter().map(|t| t.id).collect();
        assert_eq!(ids.len(), out.tracks.len(), "ids are unique in a tick");
        for t in out.tracks.iter() {
            assert!(t.x.is_finite() && t.y.is_finite());
            assert!(t.x >= 0.0 && t.x < f64::from(width), "x {}", t.x);
            assert!(t.y >= 0.0 && t.y < f64::from(height), "y {}", t.y);
        }
        assert_eq!(out.summary.count as usize, out.tracks.len());
        if tick > 0 {
            assert_eq!(out.summary.tracked + out.summary.lost, count as u32);
        }
        count = out.tracks.len();
    }
}

#[test]
fn the_nodes_declare_their_typed_ports() {
    let registry = common::registry();
    let caps = registry
        .combined_transport_capabilities()
        .expect("capabilities");
    let decl = |id: &str| {
        caps.nodes()
            .get(&NodeId::new(id))
            .unwrap_or_else(|| panic!("{id} is registered"))
            .clone()
    };
    let key = |ports: &[daedalus::registry::capability::PortDecl], name: &str| {
        ports
            .iter()
            .find(|port| port.name == name)
            .unwrap_or_else(|| panic!("port {name}"))
            .type_key
            .to_string()
    };
    let detect = decl("eidos:features.detect_points");
    assert_eq!(key(&detect.inputs, "frame"), "styx:framelease");
    assert_eq!(key(&detect.inputs, "mask"), "eidos:mask");
    assert_eq!(key(&detect.outputs, "points"), "eidos:image_points");
    let track = decl("eidos:features.track");
    assert_eq!(key(&track.inputs, "frame"), "styx:framelease");
    assert_eq!(key(&track.inputs, "mask"), "eidos:mask");
    assert_eq!(key(&track.outputs, "tracks"), "eidos:feature_tracks");
    // The settings are fixed: no config port reaches the node.
    assert!(
        detect
            .inputs
            .iter()
            .all(|port| port.name == "frame" || port.name == "mask")
    );
    assert!(track.inputs.iter().all(|port| !matches!(
        port.name.as_str(),
        "detector" | "max_points" | "replenish_below"
    )));
}

// Allocation calls on this thread, counted while `ALLOCATIONS` is armed.
struct CountingAllocator;

thread_local! {
    static COUNTING: Cell<bool> = const { Cell::new(false) };
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
}

// SAFETY: every method forwards to `System` with the caller's arguments
// unchanged; the bookkeeping touches only const-initialised thread-locals.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = COUNTING.try_with(|c| {
            if c.get() {
                let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
            }
        });
        // SAFETY: forwarded unchanged.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: forwarded unchanged; `ptr` came from `System`.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

#[test]
fn steady_ticks_allocate_nothing_in_the_nodes() {
    let (width, height) = (240u32, 160u32);
    // A target the tracks reach within the warm-up: the output and the
    // buffers grow until then, and only then stop.
    let config = FeaturePointsConfig {
        max_points: 30,
        ..detect_config()
    };
    let follow = FeatureLkConfig::default();
    let warm = 12;
    let frames: Vec<Arc<FrameLease>> = (0..warm + 8)
        .map(|i| shifted(width, height, 0.5 * i as f32, 0.25 * i as f32))
        .collect();
    let mut state = FeatureTracksState::default();
    let mut points_state = DetectPointsState::default();
    for frame in &frames[..warm] {
        drop(
            features_track_impl(
                Arc::clone(frame),
                None,
                config,
                follow,
                ReplenishConfig::default(),
                &mut state,
            )
            .expect("warm"),
        );
        drop(
            features_detect_points_impl(Arc::clone(frame), None, config, &mut points_state)
                .expect("warm"),
        );
    }
    let mut calls = 0u64;
    for frame in &frames[warm..] {
        ALLOCATIONS.with(|n| n.set(0));
        COUNTING.with(|c| c.set(true));
        let track = features_track_impl(
            Arc::clone(frame),
            None,
            config,
            follow,
            ReplenishConfig::default(),
            &mut state,
        );
        let points =
            features_detect_points_impl(Arc::clone(frame), None, config, &mut points_state);
        COUNTING.with(|c| c.set(false));
        calls += ALLOCATIONS.with(Cell::get);
        drop((track, points));
    }
    assert_eq!(calls, 0, "steady ticks allocated {calls} times");
}

/// A graph that sets no config input runs each node on its defaults: a graph
/// stored before a config was added keeps working.
/// The pose nodes take detections (and the known tags), not a frame: with no
/// config set and no camera they run and report uncalibrated, with empty
/// poses and covariances.
#[test]
fn the_pose_nodes_run_in_a_graph_with_no_config_set() {
    let registry = common::registry();
    let node = |port: &str| PortHandle::new("node", port);
    let builder = registry
        .graph_builder()
        .expect("builder")
        .input_typed::<Detections>(ports::DETECTIONS)
        .and_then(|builder| builder.try_node_id("eidos:aruco.pose", "node"))
        .and_then(|builder| builder.try_connect(ports::DETECTIONS, &node(ports::DETECTIONS)))
        .and_then(|builder| builder.try_connect(&node("solutions"), "solutions"))
        .expect("pose graph");
    let mut host = common::compile(&registry, builder.build());
    host.push(ports::DETECTIONS, Detections::default());
    let telemetry = host
        .tick()
        .unwrap_or_else(|error| panic!("aruco.pose with no config: {error}"));
    host.recycle_telemetry(telemetry);
    let solutions = host
        .take_payload("solutions")
        .expect("solutions output")
        .get_ref::<TagPoseSolutions>()
        .expect("solutions type")
        .clone();
    assert!(solutions.covariances.is_empty());

    let builder = registry
        .graph_builder()
        .expect("builder")
        .input_typed::<Detections>(ports::DETECTIONS)
        .and_then(|builder| builder.input_typed::<KnownTagPoses>("known_tags"))
        .and_then(|builder| builder.try_node_id("eidos:aruco.multi_tag_pose", "node"))
        .and_then(|builder| builder.try_connect(ports::DETECTIONS, &node(ports::DETECTIONS)))
        .and_then(|builder| builder.try_connect("known_tags", &node("known_tags")))
        .and_then(|builder| builder.try_connect(&node("camera_pose"), "camera_pose"))
        .expect("multi-tag graph");
    let mut host = common::compile(&registry, builder.build());
    host.push(ports::DETECTIONS, Detections::default());
    host.push("known_tags", KnownTagPoses::default());
    let telemetry = host
        .tick()
        .unwrap_or_else(|error| panic!("aruco.multi_tag_pose with no config: {error}"));
    host.recycle_telemetry(telemetry);
    let pose = host
        .take_payload("camera_pose")
        .expect("pose output")
        .get_ref::<MultiTagPose>()
        .expect("pose type")
        .clone();
    assert!(!pose.pose.valid);
    assert!(pose.covariance.is_none());
}

#[test]
fn the_nodes_run_in_a_graph_with_no_config_set() {
    let registry = common::registry();
    for (id, output) in [
        ("eidos:features.track", "tracks"),
        ("eidos:features.detect_points", "points"),
    ] {
        let node = |port: &str| PortHandle::new("node", port);
        let builder = registry
            .graph_builder()
            .expect("builder")
            .input_typed::<FrameLease>(ports::FRAME)
            .and_then(|builder| builder.try_node_id(id, "node"))
            .and_then(|builder| builder.try_connect(ports::FRAME, &node("frame")))
            .and_then(|builder| builder.try_connect(&node(output), output))
            .expect("graph");
        let mut host = common::compile(&registry, builder.build());
        for (dx, dy) in [(0.0, 0.0), (1.5, 0.5)] {
            host.push_payload(
                ports::FRAME,
                shared_frame_payload(shifted(320, 240, dx, dy)),
            );
            let telemetry = host
                .tick()
                .unwrap_or_else(|error| panic!("{id} with no config: {error}"));
            host.recycle_telemetry(telemetry);
            let payload = host.take_payload(output).expect("output");
            if id == "eidos:features.track" {
                let tracks = payload.get_ref::<FeatureTracks>().expect("tracks type");
                assert!(!tracks.tracks.is_empty(), "{id} made no tracks");
            } else {
                let points = payload.get_ref::<ImagePoints>().expect("points type");
                assert!(!points.points.is_empty(), "{id} made no points");
            }
        }
    }
}
