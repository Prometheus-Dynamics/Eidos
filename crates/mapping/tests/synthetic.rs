//! The mapper on a synthetic sequence: a pinhole camera slides past one tag
//! and the tag's corners are given as external detections. The frames are
//! blank: tags alone pose the camera.

use eidos_aruco::{
    ArucoDetection2d, ArucoDetections, ArucoQuad, PointF, PointI, RefinedCorners, RefinedQuad,
    ValidatedDetections,
};
use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, square_object_corners,
};
use eidos_core::{
    BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FrameLease, FramePool, MediaFormat,
    Resolution, packed_layouts,
};
use eidos_detectors::aruco::TrackedTagOutput;
use eidos_frame::BorrowedLuma;
use eidos_mapping::{
    CameraSetup, FrameInput, LiveMapper, MapSnapshot, MapperConfig, StreamedTrajectory,
    TrackingState,
};

const W: usize = 640;
const H: usize = 480;
const TAG_SIDE: f64 = 0.2;

fn camera() -> CameraCalibration {
    CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: 500.0,
            fy: 500.0,
            cx: 320.0,
            cy: 240.0,
            skew: 0.0,
        },
        distortion: DistortionCoefficients::default(),
        undistort_iters: 20,
        lens_model: LensModel::Pinhole,
    }
}

/// The detections seen from the camera at `x` (the camera one metre in front of
/// the tags at z = 0, looking along +z). Each tag is `(id, x offset)`.
fn detections(x: f64, tags: &[(u32, f64)]) -> TrackedTagOutput {
    detections_at(x, 1.0, tags)
}

/// The detections from the camera at `x`, `distance` metres in front of the tags.
fn detections_at(x: f64, distance: f64, tags: &[(u32, f64)]) -> TrackedTagOutput {
    let intrinsics = camera().intrinsics;
    let mut kept = Vec::new();
    let mut refined = Vec::new();
    for &(id, offset) in tags {
        let corners = square_object_corners(TAG_SIDE).map(|c| {
            let (dx, dy, dz) = (c.x + offset - x, c.y, c.z + distance);
            PointF {
                x: (intrinsics.fx * dx / dz + intrinsics.cx) as f32,
                y: (intrinsics.fy * dy / dz + intrinsics.cy) as f32,
            }
        });
        let pixels = corners.map(|p| PointI {
            x: p.x.round() as i32,
            y: p.y.round() as i32,
        });
        kept.push(ArucoDetection2d {
            id,
            rotation: 0,
            hamming_distance: 0,
            quad: ArucoQuad { corners: pixels },
        });
        refined.push(RefinedQuad {
            corners,
            refined: true,
        });
    }
    TrackedTagOutput {
        validated: ValidatedDetections {
            kept: ArucoDetections { items: kept },
            rejected: Vec::new(),
        },
        corners: RefinedCorners::default(),
        refined: RefinedCorners { items: refined },
    }
}

fn blank() -> Vec<u8> {
    vec![0u8; W * H]
}

#[test]
fn deltas_apply_to_the_snapshot_and_the_pose_is_found() {
    let cal = camera();
    let mut mapper = LiveMapper::new(MapperConfig::new(TAG_SIDE, W, H), CameraSetup::Known(cal));
    let pixels = blank();
    let mut deltas = Vec::new();
    let mut last_x = 0.0;
    for k in 0..30 {
        let x = -0.5 + 0.03 * k as f64;
        last_x = x;
        let tags = detections(x, &[(7, 0.0)]);
        let out = mapper
            .process(
                FrameInput::copied(
                    k * 33_333_333,
                    BorrowedLuma::grey(&pixels, W, H, W).expect("grey view"),
                )
                .with_tags(&tags),
            )
            .expect("a valid frame");
        deltas.push(out.delta.clone());
        if k == 29 {
            let pose = out.pose.expect("the tag poses every frame");
            let t = pose.reference_from_camera.translation;
            assert!((t.x - x).abs() < 0.05, "x {} vs {x}", t.x);
            assert!((t.z + 1.0).abs() < 0.05, "z {}", t.z);
        }
    }
    let _ = last_x;
    let snapshot: MapSnapshot = mapper.snapshot();
    assert_eq!(snapshot.seq, 30);
    let mut replay = MapSnapshot::empty(snapshot.calibration, snapshot.camera, snapshot.tag_size_m);
    for d in &deltas {
        replay.apply(d);
    }
    assert_eq!(replay, snapshot, "the deltas rebuild the snapshot");
    assert_eq!(snapshot.tags.len(), 1);
    // Six window keyframes (every fifth frame) along 0.9 m: those in a new
    // place bin, or with a much tighter pose than the bin's, enter the map.
    assert_eq!(snapshot.keyframe_poses.len(), 4);
}

/// Revisits of a mapped place add window keyframes only, never map
/// keyframes, and the keyframe flag keeps its contract: a frame goes from
/// plain to keyframe only (never back), and a keyframe's records carry its
/// own frame number: the delta's pose record, the trajectory stream's and
/// the snapshot's keyframe poses agree on it.
#[test]
fn revisits_add_no_map_keyframes_and_the_keyframe_flag_never_flips_back() {
    let mut mapper = LiveMapper::new(
        MapperConfig::new(TAG_SIDE, W, H),
        CameraSetup::Known(camera()),
    );
    let pixels = blank();
    // Four passes over the same 0.8 m, forth and back, 40 frames each.
    let path = |k: usize| {
        let s = (k % 40) as f64 * 0.02;
        if (k / 40).is_multiple_of(2) {
            -0.4 + s
        } else {
            0.4 - s
        }
    };
    let mut flag: std::collections::BTreeMap<usize, bool> = std::collections::BTreeMap::new();
    let mut announced = Vec::new();
    let mut per_pass = [0usize; 4];
    for k in 0..160usize {
        let tags = detections(path(k), &[(7, 0.0), (8, 0.5)]);
        let out = mapper
            .process(
                FrameInput::copied(
                    k as i64 * 33_333_333,
                    BorrowedLuma::grey(&pixels, W, H, W).expect("grey view"),
                )
                .with_tags(&tags),
            )
            .expect("a valid frame");
        let records = out
            .delta
            .poses
            .iter()
            .map(|p| (p.frame, p.keyframe))
            .chain(out.trajectory.poses.iter().map(|p| (p.frame, p.keyframe)));
        for (frame, keyframe) in records {
            let was = flag.entry(frame).or_insert(keyframe);
            assert!(
                !(*was && !keyframe),
                "frame {frame} went back from keyframe to plain"
            );
            *was |= keyframe;
        }
        for &f in &out.delta.new_keyframes {
            let record = out
                .delta
                .poses
                .iter()
                .find(|p| p.frame == f)
                .expect("a new keyframe comes with its pose record");
            assert!(record.keyframe, "keyframe {f} sent as plain");
            announced.push(f);
            per_pass[k / 40] += 1;
        }
    }
    assert!(
        per_pass[0] >= 2,
        "the first pass maps keyframes: {per_pass:?}"
    );
    assert_eq!(per_pass[2..], [0, 0], "revisits add none: {per_pass:?}");
    let snapshot = mapper.snapshot();
    assert_eq!(
        snapshot.keyframes, announced,
        "the map keeps what it announced"
    );
    for k in &snapshot.keyframe_poses {
        assert!(
            k.keyframe && flag.get(&k.frame) == Some(&true),
            "keyframe {}",
            k.frame
        );
    }
}

#[test]
fn bad_frames_are_recoverable_and_the_mapper_stays_usable() {
    let mut mapper = LiveMapper::new(
        MapperConfig::new(TAG_SIDE, W, H),
        CameraSetup::Known(camera()),
    );
    let pixels = blank();
    let tags = detections(0.0, &[(7, 0.0)]);
    // A short buffer cannot become a view: BorrowedLuma refuses it when built.
    assert!(BorrowedLuma::grey(&pixels[..W], W, H, W).is_err());
    let ok = BorrowedLuma::grey(&pixels, W, H, W).expect("grey view");
    assert!(
        mapper
            .process(FrameInput::copied(0, ok).with_tags(&tags))
            .is_ok()
    );
}

#[test]
fn a_known_layout_puts_the_outputs_in_its_frame() {
    use eidos_calibration::{KnownTag, KnownTagPoses, Se3Transform, Translation3, se3_identity};
    // Two tags 0.5 m apart on the map; the layout puts them 1 m along x.
    let layout_at = |x: f64| {
        let mut pose = se3_identity();
        pose.translation = Translation3 { x, y: 0.0, z: 0.0 };
        pose
    };
    let layout = KnownTagPoses::new(vec![
        KnownTag {
            id: 7,
            side: TAG_SIDE,
            reference_from_tag: layout_at(1.0),
            placement: None,
        },
        KnownTag {
            id: 8,
            side: TAG_SIDE,
            reference_from_tag: layout_at(1.5),
            placement: None,
        },
    ]);
    let mut config = MapperConfig::new(TAG_SIDE, W, H);
    config.reference = Some(layout);
    let mut mapper = LiveMapper::new(config, CameraSetup::Known(camera()));
    let pixels = blank();
    let mut last = None;
    for k in 0..40 {
        let x = -0.4 + 0.02 * k as f64;
        let tags = detections(x, &[(7, 0.0), (8, 0.5)]);
        let out = mapper
            .process(
                FrameInput::copied(
                    k * 33_333_333,
                    BorrowedLuma::grey(&pixels, W, H, W).expect("grey view"),
                )
                .with_tags(&tags),
            )
            .expect("a valid frame");
        last = Some((x, out.alignment, out.pose.map(|p| p.reference_from_camera)));
    }
    let (x, alignment, pose) = last.expect("frames ran");
    assert!(alignment.aligned, "two placed tags align the map");
    assert_eq!(alignment.matched_tags, 2);
    assert!(
        alignment.residual_m < 0.05,
        "residual {}",
        alignment.residual_m
    );
    let pose: Se3Transform = pose.expect("posed");
    // The camera is at x in the map, which is x + 1 in the layout's frame.
    assert!(
        (pose.translation.x - (x + 1.0)).abs() < 0.05,
        "layout x {}",
        pose.translation.x
    );
}

/// The trajectory a consumer rebuilds from the stream (each newly mapped
/// pose, then the corrections) is the full trajectory the mapper used to
/// hold: on a run short enough that the mapper still holds every pose, the
/// deltas' pose records (every change of a held pose, all of them again on a
/// new alignment) give that full trajectory, and the two agree to float
/// rounding. The run aligns to a layout midway (a rigid correction of the
/// whole trajectory) and its window adjustments and tag map move keyframes
/// (single-frame corrections).
#[test]
fn the_streamed_trajectory_rebuilds_the_full_trajectory() {
    use eidos_calibration::{KnownTag, KnownTagPoses, Translation3, se3_identity};
    let layout_at = |x: f64| {
        let mut pose = se3_identity();
        pose.translation = Translation3 { x, y: 0.2, z: 0.1 };
        pose
    };
    let layout = KnownTagPoses::new(vec![
        KnownTag {
            id: 7,
            side: TAG_SIDE,
            reference_from_tag: layout_at(1.0),
            placement: None,
        },
        KnownTag {
            id: 8,
            side: TAG_SIDE,
            reference_from_tag: layout_at(1.5),
            placement: None,
        },
    ]);
    let mut config = MapperConfig::new(TAG_SIDE, W, H);
    config.reference = Some(layout);
    let mut mapper = LiveMapper::new(config, CameraSetup::Known(camera()));
    let pixels = blank();
    let mut full = std::collections::BTreeMap::new();
    let mut streamed = StreamedTrajectory::default();
    let mut corrections = 0;
    for k in 0..60 {
        let x = -0.4 + 0.02 * k as f64;
        // The second tag comes into view later: placing it aligns the map.
        let tags = if k < 20 {
            detections(x, &[(7, 0.0)])
        } else {
            detections(x, &[(7, 0.0), (8, 0.5)])
        };
        let out = mapper
            .process(
                FrameInput::copied(
                    k * 33_333_333,
                    BorrowedLuma::grey(&pixels, W, H, W).expect("grey view"),
                )
                .with_tags(&tags),
            )
            .expect("a valid frame");
        for p in &out.delta.poses {
            full.insert(p.frame, p.pose);
        }
        corrections += out.trajectory.corrections.len();
        streamed.apply(out.trajectory);
    }
    assert!(corrections > 0, "the run corrected its trajectory");
    let poses = streamed.poses();
    assert_eq!(poses.len(), full.len());
    for p in poses {
        let want = full[&p.frame];
        let (a, b) = (p.pose.translation, want.translation);
        let moved = ((a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)).sqrt();
        assert!(moved < 1e-9, "frame {}: {moved} m off", p.frame);
        for i in 0..3 {
            for j in 0..3 {
                let d = (p.pose.rotation.m[i][j] - want.rotation.m[i][j]).abs();
                assert!(d < 1e-9, "frame {}: rotation off by {d}", p.frame);
            }
        }
    }
}

/// A camera backing away from a lone tag, with no map point to back it: the
/// frames are committed until the tag is small, and from there the tag's pose
/// is output beside the track, not committed.
#[test]
fn a_lone_small_tag_with_no_points_is_held() {
    let mut mapper = LiveMapper::new(
        MapperConfig::new(TAG_SIDE, W, H),
        CameraSetup::Known(camera()),
    );
    let pixels = blank();
    let (mut committed_big, mut committed_small, mut weak_small) = (0, 0, 0);
    for k in 0..120 {
        let distance = if k < 40 {
            1.0
        } else {
            1.0 + 0.05 * (k - 40) as f64
        };
        let side_px = camera().intrinsics.fx * TAG_SIDE / distance;
        let x = 0.05 * (0.2 * k as f64).sin();
        let tags = detections_at(x, distance, &[(7, 0.0)]);
        let out = mapper
            .process(
                FrameInput::copied(
                    k * 33_333_333,
                    BorrowedLuma::grey(&pixels, W, H, W).expect("grey view"),
                )
                .with_tags(&tags),
            )
            .expect("a valid frame");
        if side_px > 40.0 {
            committed_big += usize::from(out.pose.is_some());
        } else if side_px < 28.0 {
            committed_small += usize::from(out.pose.is_some());
            weak_small += usize::from(out.weak.is_some());
        }
    }
    assert!(
        committed_big > 40,
        "only {committed_big} big-tag frames committed"
    );
    assert_eq!(committed_small, 0, "a small lone tag was committed");
    assert!(
        weak_small > 0,
        "the small tag's pose is not output beside the track"
    );
}

#[test]
fn a_correct_pose_prior_keeps_a_tracked_camera_on_track() {
    use eidos_calibration::{Translation3, se3_identity};
    use eidos_mapping::PosePrior;
    let mut mapper = LiveMapper::new(
        MapperConfig::new(TAG_SIDE, W, H),
        CameraSetup::Known(camera()),
    );
    let pixels = blank();
    let mut covariance = [[0.0; 6]; 6];
    for (i, row) in covariance.iter_mut().enumerate() {
        row[i] = 0.01f64.powi(2);
    }
    let mut last = None;
    for k in 0..30 {
        let x = -0.5 + 0.03 * k as f64;
        let mut truth = se3_identity();
        truth.translation = Translation3 { x, y: 0.0, z: -1.0 };
        let priors = [PosePrior {
            t_ns: k * 33_333_333,
            reference_from_rig: truth,
            covariance,
        }];
        let tags = detections(x, &[(7, 0.0)]);
        let input = FrameInput::copied(
            k * 33_333_333,
            BorrowedLuma::grey(&pixels, W, H, W).expect("grey view"),
        )
        .with_tags(&tags)
        .with_pose_priors(&priors);
        let out = mapper.process(input).expect("a valid frame");
        last = out.pose.map(|p| (x, p.reference_from_camera.translation.x));
    }
    let (x, est) = last.expect("posed");
    assert!((est - x).abs() < 0.05, "estimate {est} vs truth {x}");
}

#[test]
fn the_state_reads_coasting_for_the_whole_tagless_coast() {
    // Tags pose the camera, then vanish: with no mapped tag in view the
    // prediction is carried for `COAST_FEATURES` (50) frames, and the state
    // says so for all of them before it turns lost.
    let mut mapper = LiveMapper::new(
        MapperConfig::new(TAG_SIDE, W, H),
        CameraSetup::Known(camera()),
    );
    let pixels = blank();
    let none = TrackedTagOutput::default();
    let view = || BorrowedLuma::grey(&pixels, W, H, W).expect("grey view");
    let mut last_posed = 0;
    for k in 0..30usize {
        let tags = detections(-0.5 + 0.01 * k as f64, &[(7, 0.0)]);
        let out = mapper
            .process(FrameInput::copied(k as i64 * 33_333_333, view()).with_tags(&tags))
            .expect("a valid frame");
        if out.pose.is_some() {
            last_posed = k;
        }
    }
    assert_eq!(last_posed, 29, "the tag poses the camera");
    for k in 30..100usize {
        let out = mapper
            .process(FrameInput::copied(k as i64 * 33_333_333, view()).with_tags(&none))
            .expect("a valid frame");
        assert!(out.pose.is_none(), "frame {k}: blank frames give no pose");
        let expected = if k - last_posed <= 50 {
            TrackingState::Coasting
        } else {
            TrackingState::Lost
        };
        assert_eq!(out.status.state, expected, "frame {k}");
    }
}

#[test]
fn a_saved_map_reloads_to_the_same_bytes_and_poses_on_its_tag() {
    let cal = camera();
    let config = || MapperConfig::new(TAG_SIDE, W, H);
    let mut mapper = LiveMapper::new(config(), CameraSetup::Known(cal));
    let pixels = blank();
    let mut offset = 0.0;
    for k in 0..POSED {
        let tags = two_tags(path_x(k));
        let view = BorrowedLuma::grey(&pixels, W, H, W).expect("grey view");
        let out = mapper
            .process(
                FrameInput::copied(k as i64 * 33_333_333, view.as_borrowed()).with_tags(&tags),
            )
            .expect("a valid frame");
        if k + 1 == POSED {
            offset = out.pose.expect("posed").reference_from_camera.translation.x - path_x(k);
        }
    }
    let mut first = Vec::new();
    mapper.save_map(&mut first).expect("writes to memory");

    let mut loaded =
        LiveMapper::with_map(config(), &mut first.as_slice()).expect("reads its own map");
    let mut second = Vec::new();
    loaded.save_map(&mut second).expect("writes to memory");
    assert_eq!(first, second, "save, load and save give the same bytes");

    // A new run starts mid-scene: the first frame sees the tag, and the pose
    // comes from the map's layout, in the map's frame, before any bootstrap.
    let x = 0.04;
    let tags = two_tags(x);
    let view = BorrowedLuma::grey(&pixels, W, H, W).expect("grey view");
    let out = loaded
        .process(FrameInput::copied(0, view).with_tags(&tags))
        .expect("a valid frame");
    assert_eq!(out.frame, POSED, "frame numbers continue from the map");
    assert!(
        out.pose.is_none(),
        "the start is a candidate until the next frame agrees"
    );
    let view = BorrowedLuma::grey(&pixels, W, H, W).expect("grey view");
    let out = loaded
        .process(FrameInput::copied(1, view).with_tags(&tags))
        .expect("a valid frame");
    let pose = out.pose.expect("the loaded tag poses the confirmed start");
    let t = pose.reference_from_camera.translation;
    assert!(
        (t.x - x - offset).abs() < 0.05,
        "x {} vs {}",
        t.x,
        x + offset
    );
    assert!((t.z + 1.0).abs() < 0.05, "z {}", t.z);
    // The start was a candidate, never committed, so the first keyframe of
    // the new run is the next multiple of five.
    for k in 2..=5usize {
        let view = BorrowedLuma::grey(&pixels, W, H, W).expect("grey view");
        loaded
            .process(FrameInput::copied((POSED + k) as i64 * 33_333_333, view).with_tags(&tags))
            .expect("a valid frame");
    }
    let snapshot = loaded.snapshot();
    assert_eq!(snapshot.tags.len(), 2);
    // The saved keyframes stay. The new run's keyframe (frame 65) revisits a
    // mapped place: it serves the window but does not enter the map.
    assert_eq!(snapshot.keyframes, mapper.snapshot().keyframes);
}

#[test]
fn a_map_for_other_frames_or_tags_is_refused() {
    let mapper = LiveMapper::new(
        MapperConfig::new(TAG_SIDE, W, H),
        CameraSetup::Known(camera()),
    );
    let mut bytes = Vec::new();
    mapper.save_map(&mut bytes).expect("writes to memory");
    let small = MapperConfig::new(TAG_SIDE, 320, 240);
    assert!(LiveMapper::with_map(small, &mut bytes.as_slice()).is_err());
    let other_tags = MapperConfig::new(0.1, W, H);
    assert!(LiveMapper::with_map(other_tags, &mut bytes.as_slice()).is_err());
}

/// The camera's x at frame `k` of the path the relocalization tests drive:
/// small, so both tags stay in view.
fn path_x(k: usize) -> f64 {
    -0.05 + 0.002 * k as f64
}

/// Frames the camera is posed for before the tags vanish (long enough for
/// both tags to be mapped), and the frame the tags are back at: past the
/// feature coast, so the camera is lost by then.
const POSED: usize = 60;
const RETURN: usize = 120;

/// Two tags, a fixed layout: a lone tag confirms nothing on its own.
fn two_tags(x: f64) -> TrackedTagOutput {
    detections(x, &[(7, 0.0), (8, 0.3)])
}

fn view_at(pixels: &[u8]) -> BorrowedLuma<'_> {
    BorrowedLuma::grey(pixels, W, H, W).expect("grey view")
}

/// Poses the camera along the path for frames `0..POSED`, then loses the
/// tags until `RETURN`. Returns the map's frame offset from the path: the
/// map's frame is set by its reference tag, not by the path's origin.
fn lose_camera(mapper: &mut LiveMapper, pixels: &[u8]) -> f64 {
    let none = TrackedTagOutput::default();
    let mut offset = 0.0;
    for k in 0..RETURN {
        let tags = if k < POSED {
            two_tags(path_x(k))
        } else {
            none.clone()
        };
        let input = FrameInput::copied(k as i64 * 33_333_333, view_at(pixels)).with_tags(&tags);
        let out = mapper.process(input).expect("a valid frame");
        assert_eq!(out.pose.is_some(), k < POSED, "frame {k}");
        if k + 1 == POSED {
            offset = out.pose.expect("posed").reference_from_camera.translation.x - path_x(k);
        }
    }
    offset
}

fn at(k: usize) -> i64 {
    k as i64 * 33_333_333
}

#[test]
fn a_tag_relocalization_commits_once_the_next_frame_agrees() {
    let mut mapper = LiveMapper::new(
        MapperConfig::new(TAG_SIDE, W, H),
        CameraSetup::Known(camera()),
    );
    let pixels = blank();
    let offset = lose_camera(&mut mapper, &pixels);
    // The tags are back: the first frame is a candidate, not output.
    let out = mapper
        .process(
            FrameInput::copied(at(RETURN), view_at(&pixels)).with_tags(&two_tags(path_x(RETURN))),
        )
        .expect("a valid frame");
    assert!(out.pose.is_none(), "the candidate is not output");
    assert_eq!(out.status.state, TrackingState::Lost);
    assert_eq!(
        out.status.reason,
        "relocalization candidate, not verified yet"
    );
    // The next frame agrees: it commits, as relocalized.
    let next = RETURN + 1;
    let out = mapper
        .process(FrameInput::copied(at(next), view_at(&pixels)).with_tags(&two_tags(path_x(next))))
        .expect("a valid frame");
    let pose = out.pose.expect("the confirmed relocalization is posed");
    assert_eq!(out.status.state, TrackingState::Relocalized);
    assert_eq!(out.status.reason, "relocalization confirmed by two tags");
    let x = pose.reference_from_camera.translation.x;
    assert!(
        (x - path_x(next) - offset).abs() < 0.05,
        "estimate {x} vs truth"
    );
}

#[test]
fn a_candidate_a_later_frame_contradicts_is_never_posed_and_waits_for_agreement() {
    // The tags come back where the camera is (a candidate). The next frame shows
    // them 0.4 m away, a jump no motion explains: nothing is posed from it, the
    // candidate waits, and the frame after agrees, so the true pose confirms.
    let mut mapper = LiveMapper::new(
        MapperConfig::new(TAG_SIDE, W, H),
        CameraSetup::Known(camera()),
    );
    let pixels = blank();
    let offset = lose_camera(&mut mapper, &pixels);
    let seen = |k: usize| -> TrackedTagOutput {
        if k == RETURN + 1 {
            two_tags(path_x(k) + 0.4)
        } else {
            two_tags(path_x(k))
        }
    };
    for k in RETURN..RETURN + 3 {
        let out = mapper
            .process(FrameInput::copied(at(k), view_at(&pixels)).with_tags(&seen(k)))
            .expect("a valid frame");
        if let Some(pose) = &out.pose {
            let x = pose.reference_from_camera.translation.x;
            assert!(
                (x - path_x(k) - offset).abs() < 0.05,
                "frame {k}: a posed frame must be the camera's, estimate {x}"
            );
        }
        match k - RETURN {
            0 | 1 => {
                assert!(out.pose.is_none(), "frame {k} is not posed yet");
                assert_eq!(
                    out.status.reason,
                    "relocalization candidate, not verified yet"
                );
            }
            _ => {
                assert!(
                    out.pose.is_some(),
                    "the agreeing frame confirms the candidate"
                );
                assert_eq!(out.status.state, TrackingState::Relocalized);
                assert_eq!(out.status.reason, "relocalization confirmed by two tags");
            }
        }
    }
}

/// A textured frame sliding sideways with `k`, for the tracker.
fn textured(k: usize) -> Vec<u8> {
    let cell =
        |x: usize, y: usize| ((x.wrapping_mul(2_654_435_761) ^ y.wrapping_mul(40_503)) >> 7) as u8;
    (0..H)
        .flat_map(|y| (0..W).map(move |x| cell((x + 3 * k) / 16, y / 16)))
        .collect()
}

fn frame_of(pixels: &[u8], k: usize, pool: &FramePool<()>) -> FrameLease {
    let format = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(W as u32, H as u32).expect("size"),
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    let layouts = packed_layouts(FourCc::GREY, W as u32, H as u32, Some(1), None).expect("layouts");
    let mut frame = pool
        .acquire(FrameEntry::new(0, k as u64, format, layouts))
        .expect("frame");
    {
        let mut planes = frame.write().expect("write");
        planes.plane(0).expect("plane").data.copy_from_slice(pixels);
    }
    frame
}

/// The borrowed path (the caller holds the previous frame) gives what the
/// copying one does, frame by frame, also when a map budget leaves commits
/// queued past their tick.
#[test]
fn a_borrowed_frame_maps_as_a_copied_one() {
    for budget in [None, Some(0)] {
        let config = || {
            let mut config = MapperConfig::new(TAG_SIDE, W, H);
            config.map_budget_us = budget;
            config
        };
        let mut copying = LiveMapper::new(config(), CameraSetup::Known(camera()));
        let mut borrowing = LiveMapper::new(config(), CameraSetup::Known(camera()));
        let pool: FramePool<()> = FramePool::host(3, BufferSize::new(W * H, 0)).expect("pool");
        let mut previous: Option<FrameLease> = None;
        for k in 0..40 {
            let t_ns = k as i64 * 33_333_333;
            let tags = detections(-0.5 + 0.03 * k as f64, &[(7, 0.0)]);
            let pixels = textured(k);
            let view = BorrowedLuma::grey(&pixels, W, H, W).expect("grey view");
            let copied = copying
                .process(FrameInput::copied(t_ns, view).with_tags(&tags))
                .expect("a valid frame")
                .pose;
            let current = frame_of(&pixels, k, &pool);
            let input = FrameInput::new(t_ns, &current).with_tags(&tags);
            let input = match &previous {
                Some(previous) => input.with_previous(previous),
                None => input,
            };
            let borrowed = borrowing.process(input).expect("a valid frame").pose;
            assert_eq!(copied, borrowed, "frame {k}, budget {budget:?}");
            previous = Some(current);
        }
        assert_eq!(
            copying.snapshot().points.len(),
            borrowing.snapshot().points.len()
        );
    }
}

/// A map with only one mapped tag holds only the fixed reference tag (zero
/// static targets to optimize): periodic `map optimize` at frame 150 must not
/// run and overwrite feature-backed keyframe poses with lone-tag 4-corner PnP.
#[test]
fn lone_tag_skips_tag_only_map_optimize() {
    let mut mapper = LiveMapper::new(
        MapperConfig::new(TAG_SIDE, W, H),
        CameraSetup::Known(camera()),
    );
    let pixels = blank();
    let view = BorrowedLuma::grey(&pixels, W, H, W).expect("grey view");
    for k in 0..160usize {
        let d = 1.0 + 0.005 * k as f64;
        let tags = detections_at(0.1 * (k as f64 * 0.04).sin(), d, &[(7, 0.0)]);
        let _ = mapper
            .process(
                FrameInput::copied(k as i64 * 33_333_333, view.as_borrowed()).with_tags(&tags),
            )
            .expect("valid frame");
    }
    let run = mapper.finish();
    assert!(
        run.map_runs.is_empty(),
        "single-tag map should not run tag-only map optimize: {:?}",
        run.map_runs
    );
    assert_eq!(run.tags.len(), 1);
}
