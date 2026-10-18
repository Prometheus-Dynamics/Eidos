//! The Kalman filter, Hungarian association and the multi-object tracker
//! on synthetic tracks with known motion: noise, occlusions, crossing paths
//! and false detections.

use super::*;

/// Deterministic noise in `-amplitude..amplitude`.
fn noise(seed: u32, amplitude: f32) -> f32 {
    let mut h = seed.wrapping_mul(0x9E37_79B1);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    ((h & 0xFFFF) as f32 / 65535.0 * 2.0 - 1.0) * amplitude
}

fn point(x: f32, y: f32) -> TrackPoint {
    TrackPoint { x, y }
}

#[test]
fn constant_velocity_point_converges_on_noisy_measurements() {
    let config = ConstantVelocityConfig {
        acceleration_noise: 0.05,
        measurement_noise: 0.5,
        ..ConstantVelocityConfig::default()
    };
    let (vx, vy) = (2.5f32, -1.25f32);
    let mut model = ConstantVelocityPoint::new(config, point(10.0, 80.0));
    let start_variance = model.filter.covariance[0][0];
    for frame in 1..60u32 {
        model.predict();
        let t = frame as f32;
        let measured = point(
            10.0 + vx * t + noise(2 * frame, 0.5),
            80.0 + vy * t + noise(2 * frame + 1, 0.5),
        );
        model.update(measured).expect("update");
    }
    let velocity = model.velocity();
    assert!((velocity.x - vx).abs() < 0.05, "vx {}", velocity.x);
    assert!((velocity.y - vy).abs() < 0.05, "vy {}", velocity.y);
    let position = model.position();
    assert!((position.x - (10.0 + vx * 59.0)).abs() < 0.4);
    assert!((position.y - (80.0 + vy * 59.0)).abs() < 0.4);
    // Filtering beats a single measurement.
    assert!(model.filter.covariance[0][0] < start_variance);
    // The covariance stays symmetric.
    let p = &model.filter.covariance;
    for i in 0..4 {
        for j in 0..4 {
            assert_eq!(p[i][j], p[j][i]);
        }
        assert!(p[i][i] > 0.0);
    }
}

#[test]
fn constant_velocity_prediction_coasts_on_the_estimated_velocity() {
    let mut model = ConstantVelocityPoint::new(ConstantVelocityConfig::default(), point(0.0, 0.0));
    for frame in 1..20 {
        model.predict();
        model
            .update(point(3.0 * frame as f32, 0.0))
            .expect("update");
    }
    let before = model.position();
    let variance = model.filter.covariance[0][0];
    for _ in 0..5 {
        model.predict();
    }
    let after = model.position();
    assert!((after.x - before.x - 15.0).abs() < 0.2, "{after:?}");
    assert!(after.y.abs() < 0.1);
    assert!(model.filter.covariance[0][0] > variance, "coasting widens");
    // A measurement on the predicted path is close, one far off is not.
    assert!(model.mahalanobis_squared(after).expect("gate") < 1.0);
    assert!(
        model
            .mahalanobis_squared(point(after.x + 40.0, 0.0))
            .expect("gate")
            > 9.21
    );
}

#[test]
fn constant_velocity_box_tracks_position_and_growth() {
    let mut model = ConstantVelocityBox::new(
        ConstantVelocityConfig::default(),
        TrackBox {
            x: 0.0,
            y: 0.0,
            width: 20.0,
            height: 10.0,
        },
    );
    for frame in 1..30 {
        let t = frame as f32;
        model.predict();
        model
            .update(TrackBox {
                x: 2.0 * t - 0.25 * t,
                y: t - 0.25 * t,
                width: 20.0 + 0.5 * t,
                height: 10.0 + 0.5 * t,
            })
            .expect("update");
    }
    model.predict();
    let predicted = model.bounds();
    let t = 30.0;
    let truth = TrackBox {
        x: 2.0 * t - 0.25 * t,
        y: t - 0.25 * t,
        width: 20.0 + 0.5 * t,
        height: 10.0 + 0.5 * t,
    };
    assert!(predicted.iou(truth) > 0.97, "{predicted:?} vs {truth:?}");
    let velocity = model.velocity();
    assert!((velocity.x - 2.0).abs() < 0.05 && (velocity.y - 1.0).abs() < 0.05);
}

#[test]
fn kalman_update_rejects_singular_and_non_finite_measurements() {
    let mut filter = ConstantVelocityPoint::new(
        ConstantVelocityConfig {
            measurement_noise: 0.0,
            ..ConstantVelocityConfig::default()
        },
        point(1.0, 2.0),
    )
    .filter;
    assert_eq!(
        filter.update(&[1.0, 2.0]),
        Err(KalmanError::SingularInnovation)
    );
    let mut model = ConstantVelocityPoint::new(ConstantVelocityConfig::default(), point(1.0, 2.0));
    let before = model.clone();
    assert_eq!(
        model.update(point(f32::NAN, 0.0)),
        Err(KalmanError::NonFiniteMeasurement)
    );
    assert_eq!(model, before);
}

#[test]
fn generic_filter_runs_a_one_dimensional_random_walk() {
    // A scalar random walk: the gain settles at the steady state of
    // P = (P + q) r / (P + q + r).
    let mut filter = KalmanFilter::<1, 1> {
        state: [0.0],
        covariance: [[100.0]],
        transition: [[1.0]],
        process_noise: [[1.0]],
        observation: [[1.0]],
        measurement_noise: [[1.0]],
    };
    for _ in 0..50 {
        filter.predict();
        filter.update(&[4.0]).expect("update");
    }
    assert!((filter.state[0] - 4.0).abs() < 1e-6);
    let p = filter.covariance[0][0];
    let steady = (-1.0 + 5.0f64.sqrt()) / 2.0;
    assert!((p - steady).abs() < 1e-9, "{p}");
}

#[test]
fn iou_of_boxes() {
    let a = TrackBox {
        x: 0.0,
        y: 0.0,
        width: 10.0,
        height: 10.0,
    };
    assert_eq!(a.iou(a), 1.0);
    let half = TrackBox { x: 5.0, ..a };
    assert!((a.iou(half) - 50.0 / 150.0).abs() < 1e-6);
    assert_eq!(a.iou(TrackBox { x: 10.0, ..a }), 0.0);
    assert_eq!(
        a.iou(TrackBox {
            width: 0.0,
            height: 0.0,
            ..a
        }),
        0.0
    );
    assert_eq!(a.center(), point(5.0, 5.0));
}

fn brute_force_min(costs: &[f64], rows: usize, cols: usize) -> f64 {
    fn walk(
        costs: &[f64],
        rows: usize,
        cols: usize,
        row: usize,
        used: &mut Vec<bool>,
        left: usize,
    ) -> f64 {
        if left == 0 || row == rows {
            return if left == 0 { 0.0 } else { f64::INFINITY };
        }
        // Leave this row unassigned when there are more rows than pairs.
        let mut best = if rows - row > left {
            walk(costs, rows, cols, row + 1, used, left)
        } else {
            f64::INFINITY
        };
        for column in 0..cols {
            if !used[column] {
                used[column] = true;
                let total =
                    costs[row * cols + column] + walk(costs, rows, cols, row + 1, used, left - 1);
                used[column] = false;
                best = best.min(total);
            }
        }
        best
    }
    walk(costs, rows, cols, 0, &mut vec![false; cols], rows.min(cols))
}

#[test]
fn hungarian_matches_brute_force_on_rectangular_matrices() {
    let mut solver = HungarianSolver::default();
    let mut out = Vec::new();
    let mut seed = 1u32;
    for rows in 1..=6 {
        for cols in 1..=6 {
            for _ in 0..4 {
                let costs: Vec<f64> = (0..rows * cols)
                    .map(|_| {
                        seed += 1;
                        f64::from(noise(seed, 50.0) + 50.0).round()
                    })
                    .collect();
                solver.solve(&costs, rows, cols, &mut out);
                assert_eq!(out.len(), rows);
                let assigned: Vec<_> = out.iter().flatten().copied().collect();
                assert_eq!(assigned.len(), rows.min(cols), "{rows}x{cols}");
                let mut sorted = assigned.clone();
                sorted.sort_unstable();
                sorted.dedup();
                assert_eq!(sorted.len(), assigned.len(), "columns used once");
                let total: f64 = out
                    .iter()
                    .enumerate()
                    .filter_map(|(row, column)| column.map(|c| costs[row * cols + c]))
                    .sum();
                assert_eq!(total, brute_force_min(&costs, rows, cols), "{rows}x{cols}");
            }
        }
    }
    solver.solve(&[], 0, 3, &mut out);
    assert!(out.is_empty());
}

#[test]
fn gated_association_prefers_more_allowed_matches_and_leaves_the_rest() {
    let mut solver = HungarianSolver::default();
    let mut association = Association::default();
    // Row 0 is cheapest on column 0, but row 1 can only take column 0:
    // the gate makes the solver match both rows.
    let costs = [1.0, 2.0, 9.0, 0.5, 50.0, 50.0];
    associate(&mut solver, &costs, 2, 3, 5.0, &mut association);
    assert_eq!(association.matches, vec![(0, 1), (1, 0)]);
    assert!(association.unmatched_rows.is_empty());
    assert_eq!(association.unmatched_columns, vec![2]);

    // Nothing within the gate: everything is left over.
    associate(
        &mut solver,
        &[10.0, f64::INFINITY],
        2,
        1,
        5.0,
        &mut association,
    );
    assert!(association.matches.is_empty());
    assert_eq!(association.unmatched_rows, vec![0, 1]);
    assert_eq!(association.unmatched_columns, vec![0]);
}

/// Two targets whose straight paths cross in the middle of the sequence.
fn crossing_detections(frame: u32) -> [TrackPoint; 2] {
    let t = frame as f32;
    [
        point(
            10.0 + 4.0 * t + noise(frame * 4, 0.6),
            20.0 + 3.0 * t + noise(frame * 4 + 1, 0.6),
        ),
        point(
            130.0 - 4.0 * t + noise(frame * 4 + 2, 0.6),
            21.5 + 3.0 * t + noise(frame * 4 + 3, 0.6),
        ),
    ]
}

#[test]
fn tracker_keeps_identities_through_crossing_paths() {
    let mut tracker = KalmanTracker::<TrackPoint>::new(KalmanTrackerConfig::points(8.0));
    let mut ids = [0u64; 2];
    for frame in 0..30 {
        let detections = crossing_detections(frame);
        // Detections arrive in either order.
        let swapped = frame % 3 == 1;
        let ordered = if swapped {
            [detections[1], detections[0]]
        } else {
            detections
        };
        let tracks = tracker.step(&ordered);
        assert_eq!(tracks.len(), 2, "frame {frame}");
        for track in tracks {
            let index = track.detection().expect("matched");
            let target = if swapped { 1 - index } else { index };
            if frame == 0 {
                ids[target] = track.id();
            } else {
                assert_eq!(track.id(), ids[target], "frame {frame} target {target}");
            }
        }
    }
    assert!(
        tracker
            .tracks()
            .iter()
            .all(|track| track.lifecycle() == TrackLifecycle::Confirmed && track.hits() == 30)
    );
    let velocities: Vec<_> = tracker
        .tracks()
        .iter()
        .map(|track| track.model().velocity())
        .collect();
    assert!(velocities.iter().any(|v| (v.x - 4.0).abs() < 0.3));
    assert!(velocities.iter().any(|v| (v.x + 4.0).abs() < 0.3));
}

#[test]
fn tracker_coasts_through_a_short_occlusion_and_drops_a_long_one() {
    let config = KalmanTrackerConfig {
        max_missing_frames: 4,
        ..KalmanTrackerConfig::points(6.0)
    };
    let mut tracker = KalmanTracker::<TrackPoint>::new(config);
    let at = |frame: u32| point(5.0 + 3.0 * frame as f32, 50.0 + noise(frame, 0.3));
    let mut id = 0;
    for frame in 0..40u32 {
        // Hidden on frames 10..14 (four frames, coasted) and 25..31 (six,
        // dropped).
        let hidden = (10..14).contains(&frame) || (25..31).contains(&frame);
        let detections: &[TrackPoint] = if hidden { &[] } else { &[at(frame)] };
        let tracks = tracker.step(detections);
        match frame {
            0 => id = tracks[0].id(),
            10..14 => {
                assert_eq!(tracks.len(), 1);
                let track = &tracks[0];
                assert_eq!(track.id(), id);
                assert_eq!(track.lifecycle(), TrackLifecycle::Lost);
                assert_eq!(track.missing_frames(), frame - 9);
                assert!(track.estimate().distance(at(frame)) < 1.5, "frame {frame}");
            }
            14 => {
                assert_eq!(tracks[0].id(), id, "reacquired after the occlusion");
                assert_eq!(tracks[0].lifecycle(), TrackLifecycle::Confirmed);
            }
            29 => {
                assert!(tracks.is_empty());
                assert_eq!(tracker.removed(), &[id]);
            }
            31 => {
                assert_eq!(tracks.len(), 1);
                assert_ne!(tracks[0].id(), id, "a new track after the long gap");
                assert_eq!(tracks[0].lifecycle(), TrackLifecycle::Tentative);
            }
            33 => assert_eq!(tracks[0].lifecycle(), TrackLifecycle::Confirmed),
            _ => {}
        }
    }
}

#[test]
fn box_tracker_associates_by_iou_and_drops_one_frame_false_positives() {
    let mut tracker = KalmanTracker::<TrackBox>::new(KalmanTrackerConfig::boxes(0.3));
    let car = |frame: u32| TrackBox {
        x: 10.0 + 2.0 * frame as f32,
        y: 40.0,
        width: 30.0,
        height: 20.0,
    };
    let walker = |frame: u32| TrackBox {
        x: 200.0 - 1.0 * frame as f32,
        y: 10.0 + 0.5 * frame as f32,
        width: 10.0 + 0.1 * frame as f32,
        height: 25.0,
    };
    let mut ids = (0, 0);
    for frame in 0..20u32 {
        let mut detections = vec![walker(frame), car(frame)];
        if frame == 7 {
            detections.push(TrackBox {
                x: 120.0,
                y: 120.0,
                width: 8.0,
                height: 8.0,
            });
        }
        let tracks = tracker.step(&detections);
        if frame == 0 {
            ids = (tracks[0].id(), tracks[1].id());
        }
        let walker_track = tracks.iter().find(|t| t.id() == ids.0).expect("walker");
        let car_track = tracks.iter().find(|t| t.id() == ids.1).expect("car");
        assert_eq!(walker_track.detection(), Some(0), "frame {frame}");
        assert_eq!(car_track.detection(), Some(1), "frame {frame}");
        assert!(car_track.estimate().iou(car(frame)) > 0.8);
        match frame {
            7 => {
                assert_eq!(tracks.len(), 3);
                assert_eq!(tracks[2].lifecycle(), TrackLifecycle::Tentative);
            }
            8 => {
                assert_eq!(tracks.len(), 2, "the false positive is dropped");
                assert_eq!(tracker.removed().len(), 1);
            }
            _ => {}
        }
    }
}

#[test]
fn mahalanobis_gate_refuses_a_jump_the_distance_gate_allows() {
    let config = KalmanTrackerConfig {
        max_mahalanobis_squared: Some(9.21),
        motion: ConstantVelocityConfig {
            acceleration_noise: 0.1,
            measurement_noise: 0.5,
            ..ConstantVelocityConfig::default()
        },
        ..KalmanTrackerConfig::points(50.0)
    };
    let mut tracker = KalmanTracker::<TrackPoint>::new(config);
    for frame in 0..15 {
        tracker.step(&[point(2.0 * frame as f32, 0.0)]);
    }
    let id = tracker.tracks()[0].id();
    // 20 units off the predicted path: inside the distance gate, far
    // outside the filter's uncertainty.
    let tracks = tracker.step(&[point(30.0, 20.0)]);
    let old = tracks.iter().find(|t| t.id() == id).expect("old track");
    assert_eq!(old.detection(), None);
    assert_eq!(old.lifecycle(), TrackLifecycle::Lost);
    assert_eq!(tracks.len(), 2, "the jump starts its own track");

    let mut ungated = KalmanTracker::<TrackPoint>::new(KalmanTrackerConfig {
        max_mahalanobis_squared: None,
        ..config
    });
    for frame in 0..15 {
        ungated.step(&[point(2.0 * frame as f32, 0.0)]);
    }
    assert_eq!(ungated.step(&[point(30.0, 20.0)])[0].detection(), Some(0));
}
