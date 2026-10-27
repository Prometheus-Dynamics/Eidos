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
use eidos_detectors::aruco::TrackedTagOutput;
use eidos_mapping::{
    CameraSetup, FrameInput, GreyView, LiveMapper, MapSnapshot, MapperConfig, TrackingState,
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
    let intrinsics = camera().intrinsics;
    let mut kept = Vec::new();
    let mut refined = Vec::new();
    for &(id, offset) in tags {
        let corners = square_object_corners(TAG_SIDE).map(|c| {
            let (dx, dy, dz) = (c.x + offset - x, c.y, c.z + 1.0);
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
                FrameInput::new(
                    k * 33_333_333,
                    GreyView {
                        data: &pixels,
                        width: W,
                        height: H,
                        stride: W,
                    },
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
    assert_eq!(snapshot.trajectory.len(), 30);
}

#[test]
fn bad_frames_are_recoverable_and_the_mapper_stays_usable() {
    let mut mapper = LiveMapper::new(
        MapperConfig::new(TAG_SIDE, W, H),
        CameraSetup::Known(camera()),
    );
    let pixels = blank();
    let tags = detections(0.0, &[(7, 0.0)]);
    let short = GreyView {
        data: &pixels[..W],
        width: W,
        height: H,
        stride: W,
    };
    let err = mapper
        .process(FrameInput::new(0, short).with_tags(&tags))
        .expect_err("a short buffer is refused");
    assert!(err.is_recoverable());
    let ok = GreyView {
        data: &pixels,
        width: W,
        height: H,
        stride: W,
    };
    assert!(
        mapper
            .process(FrameInput::new(0, ok).with_tags(&tags))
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
                FrameInput::new(
                    k * 33_333_333,
                    GreyView {
                        data: &pixels,
                        width: W,
                        height: H,
                        stride: W,
                    },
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
        let input = FrameInput::new(
            k * 33_333_333,
            GreyView {
                data: &pixels,
                width: W,
                height: H,
                stride: W,
            },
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
    let view = || GreyView {
        data: &pixels,
        width: W,
        height: H,
        stride: W,
    };
    let mut last_posed = 0;
    for k in 0..30usize {
        let tags = detections(-0.5 + 0.01 * k as f64, &[(7, 0.0)]);
        let out = mapper
            .process(FrameInput::new(k as i64 * 33_333_333, view()).with_tags(&tags))
            .expect("a valid frame");
        if out.pose.is_some() {
            last_posed = k;
        }
    }
    assert_eq!(last_posed, 29, "the tag poses the camera");
    for k in 30..100usize {
        let out = mapper
            .process(FrameInput::new(k as i64 * 33_333_333, view()).with_tags(&none))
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
    for k in 0..30 {
        let x = -0.5 + 0.03 * k as f64;
        let tags = detections(x, &[(7, 0.0)]);
        let view = GreyView {
            data: &pixels,
            width: W,
            height: H,
            stride: W,
        };
        mapper
            .process(FrameInput::new(k * 33_333_333, view).with_tags(&tags))
            .expect("a valid frame");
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
    let x = 0.2;
    let tags = detections(x, &[(7, 0.0)]);
    let view = GreyView {
        data: &pixels,
        width: W,
        height: H,
        stride: W,
    };
    let out = loaded
        .process(FrameInput::new(0, view).with_tags(&tags))
        .expect("a valid frame");
    assert_eq!(out.frame, 30, "frame numbers continue from the map");
    let pose = out.pose.expect("the loaded tag poses the first frame");
    let t = pose.reference_from_camera.translation;
    assert!((t.x - x).abs() < 0.05, "x {} vs {x}", t.x);
    assert!((t.z + 1.0).abs() < 0.05, "z {}", t.z);
    let snapshot = loaded.snapshot();
    assert_eq!(snapshot.tags.len(), 1);
    // The saved keyframes stay, and the new run adds its own after them.
    assert!(snapshot.keyframes.starts_with(&mapper.snapshot().keyframes));
    assert_eq!(snapshot.keyframes.last(), Some(&30));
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
