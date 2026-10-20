//! `motion.track_points` on synthetic textures whose motion is known, and its
//! catalog declaration.

mod common;

use std::sync::Arc;

use daedalus::registry::ids::NodeId;
use eidos_core::FrameLease;
use eidos_daedalus::tracking::{TrackPointsConfig, TrackPointsState, track_points_impl};
use eidos_daedalus::types::{ImagePoint, ImagePoints, TrackStatus};
use eidos_motion::{
    MotionPoint, SparseLucasKanadeArgs, SparseLucasKanadeConfig, track_sparse_lucas_kanade,
};
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};

/// Three octaves of smooth value noise: continuous, with gradients in every
/// direction and no period (the same texture the motion tests track on).
fn pattern(x: f32, y: f32) -> f32 {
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

/// A grey frame whose pixel `(x, y)` is `pattern(source(x, y))`.
fn rendered(size: u32, source: impl Fn(f32, f32) -> (f32, f32)) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize {
        width: size,
        height: size,
    })
    .format(FixtureFormat::Grey)
    .stride_padding(3)
    .build()
    .expect("grey frame");
    {
        let mut planes = frame.planes_mut();
        let mut plane = planes.pop().expect("plane");
        let stride = plane.stride();
        for y in 0..size as usize {
            for x in 0..size as usize {
                let (sx, sy) = source(x as f32, y as f32);
                plane.data()[y * stride + x] = pattern(sx, sy).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    frame
}

/// A grid of points inside the frame's margins.
fn grid() -> ImagePoints {
    let mut points = Vec::new();
    for y in (40..=120).step_by(16) {
        for x in (40..=120).step_by(16) {
            points.push(ImagePoint {
                x: f64::from(x),
                y: f64::from(y),
            });
        }
    }
    ImagePoints {
        points,
        image: None,
    }
}

#[test]
fn first_frame_is_pending_and_the_next_frame_tracks_the_shift() {
    let (dx, dy) = (1.5f32, -0.75f32);
    let size = 160;
    let first = Arc::new(rendered(size, |x, y| (x, y)));
    // The pattern moved by (dx, dy): a point at p in the first frame is at
    // p + (dx, dy) in the second.
    let second = Arc::new(rendered(size, |x, y| (x - dx, y - dy)));
    let points = grid();
    let config = TrackPointsConfig::default();
    let mut state = TrackPointsState::default();

    let pending =
        track_points_impl(Arc::clone(&first), &points, config, &mut state).expect("first");
    assert_eq!(pending.points.len(), points.points.len());
    for (out, input) in pending.points.iter().zip(&points.points) {
        assert_eq!(out.status, TrackStatus::Pending);
        assert_eq!((out.x, out.y), (input.x, input.y));
    }

    let tracked = track_points_impl(second, &points, config, &mut state).expect("second");
    assert_eq!(tracked.points.len(), points.points.len());
    for (out, input) in tracked.points.iter().zip(&points.points) {
        assert_eq!(
            out.status,
            TrackStatus::Tracked,
            "point at ({}, {})",
            input.x,
            input.y
        );
        assert!(
            (out.x - (input.x + f64::from(dx))).abs() < 0.05,
            "x {} vs {}",
            out.x,
            input.x + f64::from(dx)
        );
        assert!(
            (out.y - (input.y + f64::from(dy))).abs() < 0.05,
            "y {} vs {}",
            out.y,
            input.y + f64::from(dy)
        );
    }
}

#[test]
fn bad_points_are_reported_per_point_and_do_not_stop_the_tracking() {
    let size = 160u32;
    let frames: Vec<Arc<FrameLease>> = (0..3)
        .map(|i| {
            let dx = 1.0 * i as f32;
            Arc::new(rendered(size, move |x, y| (x - dx, y)))
        })
        .collect();
    let good = ImagePoint { x: 72.0, y: 88.0 };
    let mut input = ImagePoints {
        points: vec![
            good,
            ImagePoint {
                x: f64::NAN,
                y: 40.0,
            },
            ImagePoint { x: 200.0, y: 40.0 },
            ImagePoint { x: -3.0, y: 40.0 },
            ImagePoint {
                x: 56.0,
                y: f64::INFINITY,
            },
        ],
        image: None,
    };
    let config = TrackPointsConfig::default();
    let mut state = TrackPointsState::default();
    let mut outputs = Vec::new();
    // Three ticks, each fed the previous tick's points back in, as a graph
    // does: the bad points must not make a later tick fail.
    for frame in &frames {
        let out = track_points_impl(Arc::clone(frame), &input, config, &mut state)
            .expect("a tick with bad points still runs");
        assert_eq!(out.points.len(), input.points.len());
        input = ImagePoints {
            points: out
                .points
                .iter()
                .map(|p| ImagePoint { x: p.x, y: p.y })
                .collect(),
            image: None,
        };
        outputs.push(out);
    }
    assert_eq!(outputs[0].points[0].status, TrackStatus::Pending);
    assert_eq!(outputs[0].points[1].status, TrackStatus::Invalid);
    assert_eq!(outputs[0].points[2].status, TrackStatus::OutOfBounds);
    assert_eq!(outputs[0].points[3].status, TrackStatus::OutOfBounds);
    assert_eq!(outputs[0].points[4].status, TrackStatus::Invalid);
    for out in &outputs[1..] {
        assert_eq!(out.points[0].status, TrackStatus::Tracked);
        assert_eq!(out.points[1].status, TrackStatus::Invalid);
        assert_eq!(out.points[2].status, TrackStatus::OutOfBounds);
        assert_eq!(out.points[3].status, TrackStatus::OutOfBounds);
        assert_eq!(out.points[4].status, TrackStatus::Invalid);
    }
    // The good point follows its texture: +1 px per tick.
    let last = &outputs[2].points[0];
    assert!((last.x - (good.x + 2.0)).abs() < 0.05, "x {}", last.x);
    assert!((last.y - good.y).abs() < 0.05, "y {}", last.y);
}

#[test]
fn chained_tracking_matches_a_fresh_tracker_on_every_tick() {
    let size = 160u32;
    let frames: Vec<Arc<FrameLease>> = (0..4)
        .map(|i| {
            let dx = 0.6 * i as f32;
            Arc::new(rendered(size, move |x, y| (x - dx, y - 0.4 * i as f32)))
        })
        .collect();
    let points = grid();
    let config = TrackPointsConfig::default();
    let mut state = TrackPointsState::default();
    let mut previous_luma: Option<Arc<FrameLease>> = None;
    for frame in &frames {
        let out = track_points_impl(Arc::clone(frame), &points, config, &mut state).expect("tick");
        if let Some(prev) = previous_luma.as_ref() {
            // The same points through a fresh tracker, which packs both frames.
            let motion_points: Vec<MotionPoint> = points
                .points
                .iter()
                .map(|p| MotionPoint {
                    x: p.x as f32,
                    y: p.y as f32,
                })
                .collect();
            let direct = track_sparse_lucas_kanade(
                SparseLucasKanadeArgs {
                    prev,
                    current: frame,
                    points: &motion_points,
                },
                SparseLucasKanadeConfig {
                    window_radius: config.window_radius,
                    pyramid_levels: config.pyramid_levels,
                    max_iterations: config.max_iterations,
                    epsilon: config.epsilon as f32,
                    min_eigenvalue: config.min_eigenvalue as f32,
                    ..SparseLucasKanadeConfig::default()
                },
            )
            .expect("direct tracking");
            for (got, want) in out.points.iter().zip(&direct) {
                assert_eq!(got.status, TrackStatus::Tracked);
                assert!((got.x - f64::from(want.flow.end.x)).abs() < 1e-4);
                assert!((got.y - f64::from(want.flow.end.y)).abs() < 1e-4);
            }
        }
        previous_luma = Some(Arc::clone(frame));
    }
}

#[test]
fn track_points_declares_its_typed_ports() {
    let registry = common::registry();
    let decl = registry
        .combined_transport_capabilities()
        .expect("capabilities")
        .nodes()
        .get(&NodeId::new("eidos:motion.track_points"))
        .expect("track_points is registered")
        .clone();
    let key = |ports: &[daedalus::registry::capability::PortDecl], name: &str| {
        ports
            .iter()
            .find(|port| port.name == name)
            .unwrap_or_else(|| panic!("port {name}"))
            .type_key
            .to_string()
    };
    assert_eq!(key(&decl.inputs, "frame"), "styx:framelease");
    assert_eq!(key(&decl.inputs, "points"), "eidos:image_points");
    assert_eq!(key(&decl.outputs, "tracked"), "eidos:tracked_points");
}
