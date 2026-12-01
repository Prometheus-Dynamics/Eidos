//! Lucas-Kanade tracking and block matching on synthetic textures whose
//! motion is known exactly: each frame samples one smooth continuous
//! pattern, so a sub-pixel shift or a rotation moves every point by a known
//! amount.

use super::*;
use eidos_core::FrameLease;
use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};

/// Three octaves of smooth value noise (hashed lattice values joined by
/// smoothstep interpolation, cells of 40, 13 and 5 pixels): continuous,
/// with gradients in every direction, structure left on coarse pyramid
/// levels, and no period (a periodic texture would let a large motion lock
/// onto an alias).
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
fn rendered(width: u32, height: u32, source: impl Fn(f32, f32) -> (f32, f32)) -> FrameLease {
    let mut frame = FrameFixture::new(FixtureSize { width, height })
        .format(FixtureFormat::Grey)
        .stride_padding(3)
        .build()
        .expect("grey frame");
    {
        let mut write = frame.write().expect("write");
        let plane = write.plane(0).expect("plane");
        let stride = plane.stride;
        for y in 0..height as usize {
            for x in 0..width as usize {
                let (sx, sy) = source(x as f32, y as f32);
                plane.data[y * stride + x] = pattern(sx, sy).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    frame
}

/// The previous frame and the frame the pattern moved `(dx, dy)` in.
fn translated_pair(width: u32, height: u32, dx: f32, dy: f32) -> (FrameLease, FrameLease) {
    (
        rendered(width, height, |x, y| (x, y)),
        rendered(width, height, |x, y| (x - dx, y - dy)),
    )
}

fn grid(from: f32, to: f32, step: f32) -> Vec<MotionPoint> {
    let mut points = Vec::new();
    let mut y = from;
    while y <= to {
        let mut x = from;
        while x <= to {
            points.push(MotionPoint { x, y });
            x += step;
        }
        y += step;
    }
    points
}

fn track(
    prev: &FrameLease,
    current: &FrameLease,
    points: &[MotionPoint],
    config: SparseLucasKanadeConfig,
) -> Vec<SparseFlowObservation> {
    track_sparse_lucas_kanade(
        SparseLucasKanadeArgs {
            prev: prev.into(),
            current: current.into(),
            points,
        },
        config,
    )
    .expect("track")
}

fn assert_tracked_to(
    observations: &[SparseFlowObservation],
    expected: impl Fn(MotionPoint) -> MotionPoint,
    tolerance: f32,
    max_error: f32,
) {
    for observation in observations {
        let start = observation.flow.start;
        let want = expected(start);
        assert_eq!(
            observation.status,
            SparseFlowStatus::Tracked,
            "point {start:?}"
        );
        let (ex, ey) = (
            observation.flow.end.x - want.x,
            observation.flow.end.y - want.y,
        );
        assert!(
            ex.abs() <= tolerance && ey.abs() <= tolerance,
            "point {start:?} tracked to {:?}, expected {want:?}",
            observation.flow.end
        );
        assert!(
            (observation.flow.dx - (observation.flow.end.x - start.x)).abs() < 1e-6
                && (observation.flow.dy - (observation.flow.end.y - start.y)).abs() < 1e-6
        );
        assert!(
            observation.error.is_finite() && observation.error < max_error,
            "point {start:?} error {}",
            observation.error
        );
    }
}

#[test]
fn lucas_kanade_recovers_a_sub_pixel_translation() {
    crate::accel::conform_scalar(&["eidos.motion.sparse_lucas_kanade"], || {
        let (prev, current) = translated_pair(96, 96, 1.35, -0.8);
        let points = grid(20.0, 76.0, 8.0);
        let observations = track(&prev, &current, &points, SparseLucasKanadeConfig::default());
        assert_eq!(observations.len(), points.len());
        assert_tracked_to(
            &observations,
            |p| MotionPoint {
                x: p.x + 1.35,
                y: p.y - 0.8,
            },
            0.08,
            2.0,
        );
    });
}

#[test]
fn lucas_kanade_pyramid_follows_motion_larger_than_the_window() {
    let (dx, dy) = (17.5, 12.25);
    let (prev, current) = translated_pair(192, 192, dx, dy);
    let points = grid(48.0, 136.0, 22.0);
    let pyramid = SparseLucasKanadeConfig::opencv(15, 3, 30, 0.01, 1e-4);
    let observations = track(&prev, &current, &points, pyramid);
    assert_tracked_to(
        &observations,
        |p| MotionPoint {
            x: p.x + dx,
            y: p.y + dy,
        },
        0.1,
        2.0,
    );
    // One level cannot see that far: most points stop short.
    let single = SparseLucasKanadeConfig {
        pyramid_levels: 1,
        ..pyramid
    };
    let lost = track(&prev, &current, &points, single)
        .iter()
        .filter(|o| {
            o.status != SparseFlowStatus::Tracked
                || (o.flow.dx - dx).abs() > 0.5
                || (o.flow.dy - dy).abs() > 0.5
        })
        .count();
    assert!(lost > points.len() / 2, "{lost} of {} lost", points.len());
}

#[test]
fn lucas_kanade_tracks_a_small_rotation() {
    crate::accel::conform_scalar(&["eidos.motion.lucas_kanade_driver"], || {
        let (cx, cy) = (64.0f32, 64.0f32);
        let angle = 2.0f32.to_radians();
        let (sin, cos) = angle.sin_cos();
        let prev = rendered(128, 128, |x, y| (x, y));
        // The current frame shows the pattern rotated by `angle` about the
        // centre: its pixel samples the pattern at the inverse rotation.
        let current = rendered(128, 128, |x, y| {
            let (rx, ry) = (x - cx, y - cy);
            (cx + cos * rx + sin * ry, cy - sin * rx + cos * ry)
        });
        let points = grid(30.0, 98.0, 17.0);
        let observations = track(&prev, &current, &points, SparseLucasKanadeConfig::default());
        assert_tracked_to(
            &observations,
            |p| {
                let (rx, ry) = (p.x - cx, p.y - cy);
                MotionPoint {
                    x: cx + cos * rx - sin * ry,
                    y: cy + sin * rx + cos * ry,
                }
            },
            // The window itself rotates, which the translation LK fits cannot
            // match exactly: corner points, 1.7 pixels from where they started,
            // land within a fifth of a pixel.
            0.3,
            3.0,
        );
    });
}

#[test]
fn lucas_kanade_reports_flat_windows_as_low_texture() {
    let flat = rendered(64, 64, |_, _| (0.0, 0.0));
    let points = [MotionPoint { x: 32.0, y: 32.0 }];
    let observations = track(&flat, &flat, &points, SparseLucasKanadeConfig::default());
    assert_eq!(observations[0].status, SparseFlowStatus::LowTexture);
    assert_eq!(observations[0].error, 0.0);
}

#[test]
fn lucas_kanade_guesses_start_the_search_and_lost_guesses_are_out_of_bounds() {
    let (dx, dy) = (14.0, -11.0);
    let (prev, current) = translated_pair(96, 96, dx, dy);
    let points = [
        MotionPoint { x: 40.0, y: 50.0 },
        MotionPoint { x: 48.0, y: 56.0 },
    ];
    let guesses = [
        MotionPoint { x: 53.0, y: 40.0 },
        MotionPoint { x: -200.0, y: 56.0 },
    ];
    let config = SparseLucasKanadeConfig {
        pyramid_levels: 1,
        ..SparseLucasKanadeConfig::default()
    };
    let mut tracker = SparseLucasKanade::new(config);
    let mut out = Vec::new();
    let args = || SparseLucasKanadeArgs {
        prev: (&prev).into(),
        current: (&current).into(),
        points: &points,
    };
    tracker
        .track_from_guesses_into(args(), &guesses, &mut out)
        .expect("track");
    assert_tracked_to(
        &out[..1],
        |p| MotionPoint {
            x: p.x + dx,
            y: p.y + dy,
        },
        0.08,
        2.0,
    );
    assert_eq!(out[1].status, SparseFlowStatus::OutOfBounds);
    assert_eq!(out[1].error, 0.0);

    let first = out.clone();
    tracker
        .track_from_guesses_into(args(), &guesses, &mut out)
        .expect("again");
    assert_eq!(out, first, "a warm tracker repeats itself");

    assert!(
        tracker
            .track_from_guesses_into(args(), &guesses[..1], &mut out)
            .is_err()
    );
    let nan = [MotionPoint {
        x: f32::NAN,
        y: 0.0,
    }; 2];
    assert!(
        tracker
            .track_from_guesses_into(args(), &nan, &mut out)
            .is_err()
    );
}

#[test]
fn lucas_kanade_validates_points_and_config() {
    let (prev, current) = translated_pair(32, 32, 0.0, 0.0);
    let outside = [MotionPoint { x: 32.0, y: 1.0 }];
    assert!(
        SparseLucasKanade::new(SparseLucasKanadeConfig::default())
            .track_into(
                SparseLucasKanadeArgs {
                    prev: (&prev).into(),
                    current: (&current).into(),
                    points: &outside,
                },
                &mut Vec::new(),
            )
            .is_err()
    );
    let zero_window = SparseLucasKanadeConfig {
        window_radius: 0,
        ..SparseLucasKanadeConfig::default()
    };
    let inside = [MotionPoint { x: 16.0, y: 16.0 }];
    assert!(
        track_sparse_lucas_kanade(
            SparseLucasKanadeArgs {
                prev: (&prev).into(),
                current: (&current).into(),
                points: &inside,
            },
            zero_window,
        )
        .is_err()
    );
    // No motion, no error, on a frame too small for a second level.
    let observations = track(&prev, &current, &inside, SparseLucasKanadeConfig::default());
    assert_tracked_to(&observations, |p| p, 1e-3, 1e-3);
    assert!(observations[0].error < 1e-3);
}

#[test]
fn opencv_configuration_maps_window_level_and_criteria() {
    let config = SparseLucasKanadeConfig::opencv(21, 3, 30, 0.01, 1e-4);
    assert_eq!(config.window_radius, 10);
    assert_eq!(config.pyramid_levels, 4);
    assert_eq!(config.max_iterations, 30);
    assert_eq!(config.epsilon, 0.01);
    assert_eq!(config.min_eigenvalue, 1e-4);
    assert_eq!(
        SparseLucasKanadeConfig::opencv(20, 0, 1, 0.1, 0.0).window_radius,
        10
    );
}

#[test]
fn block_matching_recovers_an_integer_translation() {
    crate::accel::conform_scalar(&["eidos.motion.dense_block_matching"], || {
        let (prev, current) = translated_pair(64, 48, 3.0, -2.0);
        let config = DenseBlockMatchingConfig {
            block_radius: 4,
            search_radius: 5,
            stride: 8,
            ..DenseBlockMatchingConfig::default()
        };
        let field = dense_block_matching(&prev, &current, config).expect("field");
        assert_eq!((field.grid_width, field.grid_height), (8, 6));
        assert_eq!(field.vectors.len(), 48);
        assert_eq!(field.costs.len(), 48);
        // Grid points whose block and search stay inside the frame.
        for gy in 2..4 {
            for gx in 2..6 {
                let vector = field.vector(gx, gy).expect("vector");
                assert_eq!((vector.dx, vector.dy), (3.0, -2.0), "grid ({gx}, {gy})");
                assert_eq!(
                    vector.start,
                    MotionPoint {
                        x: (gx * 8) as f32,
                        y: (gy * 8) as f32
                    }
                );
                assert_eq!(field.costs[gy * 8 + gx], 0);
            }
        }
        assert!(field.vector(8, 0).is_none());
    });
}

#[test]
fn block_matching_reports_no_motion_on_flat_frames() {
    let flat = rendered(24, 24, |_, _| (0.0, 0.0));
    let mut matcher = DenseBlockMatcher::new(DenseBlockMatchingConfig::default());
    let mut field = DenseFlowField::default();
    matcher.apply_into(&flat, &flat, &mut field).expect("field");
    assert_eq!(field.vectors.len(), 36);
    assert!(field.vectors.iter().all(|v| v.dx == 0.0 && v.dy == 0.0));
    assert!(field.costs.iter().all(|&c| c == 0));
}

/// A block radius past `DENSE_BLOCK_MATCHING_MAX_BLOCK_RADIUS` is refused
/// (its sum of absolute differences would pass `u32`), by the matcher and
/// the plan alike.
#[test]
fn block_matching_refuses_a_block_whose_sad_can_pass_u32() {
    let flat = rendered(4, 4, |_, _| (0.0, 0.0));
    let config = DenseBlockMatchingConfig {
        block_radius: DENSE_BLOCK_MATCHING_MAX_BLOCK_RADIUS + 5,
        search_radius: 1,
        stride: 4,
        ..DenseBlockMatchingConfig::default()
    };
    let mut flow = Default::default();
    assert!(
        DenseBlockMatcher::new(config)
            .apply_into(&flat, &flat, &mut flow)
            .is_err()
    );
    assert!(
        DenseBlockMatcher::new(DenseBlockMatchingConfig {
            block_radius: DENSE_BLOCK_MATCHING_MAX_BLOCK_RADIUS + 1,
            ..config
        })
        .apply_into(&flat, &flat, &mut flow)
        .is_err()
    );
    assert!(
        255u64 * (2 * u64::from(DENSE_BLOCK_MATCHING_MAX_BLOCK_RADIUS) + 1).pow(2)
            <= u64::from(u32::MAX)
    );
}

/// Tracks three frames with the pyramid companions attached (`levels` of them,
/// `None` for none), and checks each step against `track_into` on the plain
/// frames: a companion is read in place of the level it stands for, so the
/// output must not change.
#[test]
fn companion_pyramids_track_identically_to_the_internal_pyramid() {
    let frames = [
        rendered(96, 96, |x, y| (x, y)),
        rendered(96, 96, |x, y| (x - 1.5, y + 0.5)),
        rendered(96, 96, |x, y| (x - 3.0, y + 1.0)),
    ];
    let points = grid(20.0, 76.0, 8.0);
    let config = SparseLucasKanadeConfig::default();
    let generation = |n| crate::FrameGeneration(n);
    for levels in [1u8, 3] {
        let with = [
            rendered(96, 96, |x, y| (x, y)),
            rendered(96, 96, |x, y| (x - 1.5, y + 0.5)),
            rendered(96, 96, |x, y| (x - 3.0, y + 1.0)),
        ];
        let with_levels = with
            .each_ref()
            .map(|f| eidos_frame::pyramid::build_box_pyramid(f, levels, 1).expect("companions"));
        let mut chained = SparseLucasKanade::new(config);
        let mut out = Vec::new();
        for step in 0..2 {
            chained
                .track_chained_pyramid_into(
                    SparseLucasKanadeArgs {
                        prev: (&with[step]).into(),
                        current: (&with[step + 1]).into(),
                        points: &points,
                    },
                    Some(&with_levels[step]),
                    Some(&with_levels[step + 1]),
                    generation(step as u64 + 1),
                    generation(step as u64 + 2),
                    &mut out,
                )
                .expect("companions");
            assert_eq!(
                out,
                track(&frames[step], &frames[step + 1], &points, config),
                "levels {levels}, step {step}"
            );
        }
    }
}

/// A forward-backward check on frames whose levels are read in place: the
/// backward call reads the forward call's levels (in place, not packed), and
/// the chain goes on from them, all as `track_into` gives.
#[test]
fn reversed_calls_on_levels_read_in_place_match_track_into() {
    let plain = [
        rendered(96, 96, |x, y| (x, y)),
        rendered(96, 96, |x, y| (x - 1.5, y + 0.5)),
        rendered(96, 96, |x, y| (x - 3.0, y + 1.0)),
    ];
    let with = [
        rendered(96, 96, |x, y| (x, y)),
        rendered(96, 96, |x, y| (x - 1.5, y + 0.5)),
        rendered(96, 96, |x, y| (x - 3.0, y + 1.0)),
    ];
    let with_levels = with
        .each_ref()
        .map(|f| eidos_frame::pyramid::build_box_pyramid(f, 3, 1).expect("companions"));
    let points = grid(20.0, 76.0, 8.0);
    let config = SparseLucasKanadeConfig::default();
    let generation = |n| crate::FrameGeneration(n);
    let mut chained = SparseLucasKanade::new(config);
    let mut out = Vec::new();
    for step in 0..2 {
        let (prev, current) = (&with[step], &with[step + 1]);
        chained
            .track_chained_pyramid_into(
                SparseLucasKanadeArgs {
                    prev: prev.into(),
                    current: current.into(),
                    points: &points,
                },
                Some(&with_levels[step]),
                Some(&with_levels[step + 1]),
                generation(step as u64 + 1),
                generation(step as u64 + 2),
                &mut out,
            )
            .expect("forward");
        assert_eq!(out, track(&plain[step], &plain[step + 1], &points, config));
        let ends: Vec<MotionPoint> = out.iter().map(|o| o.flow.end).collect();
        chained
            .track_reversed_chained_into(
                SparseLucasKanadeArgs {
                    prev: current.into(),
                    current: prev.into(),
                    points: &ends,
                },
                generation(step as u64 + 2),
                &mut out,
            )
            .expect("backward");
        assert_eq!(
            out,
            track(&plain[step + 1], &plain[step], &ends, config),
            "step {step}"
        );
    }
}

#[test]
fn chained_tracking_reuses_the_pyramid_and_matches_track_into() {
    let a = rendered(96, 96, |x, y| (x, y));
    let b = rendered(96, 96, |x, y| (x - 1.5, y + 0.5));
    let c = rendered(96, 96, |x, y| (x - 3.0, y + 1.0));
    let points = grid(20.0, 76.0, 8.0);
    let config = SparseLucasKanadeConfig::default();
    let mut chained = SparseLucasKanade::new(config);
    let mut out = Vec::new();
    let generation = |n| crate::FrameGeneration(n);

    // The first call packs both frames; the second reuses `b`'s pyramid.
    chained
        .track_chained_into(
            SparseLucasKanadeArgs {
                prev: (&a).into(),
                current: (&b).into(),
                points: &points,
            },
            generation(1),
            generation(2),
            &mut out,
        )
        .expect("first");
    assert_eq!(out, track(&a, &b, &points, config));
    chained
        .track_chained_into(
            SparseLucasKanadeArgs {
                prev: (&b).into(),
                current: (&c).into(),
                points: &points,
            },
            generation(2),
            generation(3),
            &mut out,
        )
        .expect("second");
    assert_eq!(out, track(&b, &c, &points, config));

    // A generation the tracker did not keep packs `prev` again, with the
    // same answer as `track_into`.
    chained
        .track_chained_into(
            SparseLucasKanadeArgs {
                prev: (&a).into(),
                current: (&b).into(),
                points: &points,
            },
            generation(7),
            generation(8),
            &mut out,
        )
        .expect("unknown");
    assert_eq!(out, track(&a, &b, &points, config));
}

#[test]
fn a_second_call_on_the_held_pair_builds_nothing() {
    let a = rendered(96, 96, |x, y| (x, y));
    let b = rendered(96, 96, |x, y| (x - 1.5, y + 0.5));
    let c = rendered(96, 96, |x, y| (x - 3.0, y + 1.0));
    let points = grid(20.0, 76.0, 8.0);
    let more = grid(24.0, 72.0, 12.0);
    let config = SparseLucasKanadeConfig::default();
    let mut chained = SparseLucasKanade::new(config);
    let mut out = Vec::new();
    let generation = |n| crate::FrameGeneration(n);
    let pair = |prev, current, points| SparseLucasKanadeArgs {
        prev,
        current,
        points,
    };
    chained
        .track_chained_into(
            pair((&a).into(), (&b).into(), &points),
            generation(1),
            generation(2),
            &mut out,
        )
        .expect("first");
    // The same generations again: the held pyramids answer, so frames the
    // caller passes are not read (here deliberately wrong ones).
    chained
        .track_chained_into(
            pair((&c).into(), (&c).into(), &more),
            generation(1),
            generation(2),
            &mut out,
        )
        .expect("same pair");
    assert_eq!(out, track(&a, &b, &more, config));
    // The chain goes on from the held current frame.
    chained
        .track_chained_into(
            pair((&c).into(), (&c).into(), &points),
            generation(2),
            generation(3),
            &mut out,
        )
        .expect("next");
    assert_eq!(out, track(&b, &c, &points, config));
}
