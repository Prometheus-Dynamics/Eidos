//! Native acceptance replay. The input is a four-camera replay directory
//! (see the parent test), plus layout_eidos.json. Each detection must carry
//! the four full-resolution corners the solver saw, in marker order, and a
//! boolean `refined` flag. The recorded pose is deliberately ignored.

use super::*;
use eidos_calibration::{
    CameraExtrinsics, CameraIntrinsics, DistortionCoefficients, KnownTag, KnownTagPoses, LensModel,
    MultiTagPoseSolver, PixelCoordinate, TagCorners,
};
use std::collections::HashSet;

fn transform(value: &Value) -> Se3Transform {
    let t = &value["translation"];
    let q = &value["rotation"];
    se3(
        ["x", "y", "z"].map(|k| t[k].as_f64().unwrap()),
        ["w", "x", "y", "z"].map(|k| q[k].as_f64().unwrap()),
    )
}

#[test]
#[ignore = "needs the saved four-camera drive with refined corners"]
fn native_pose_and_fusion_on_the_four_camera_drive() {
    let dir = std::env::var_os("EIDOS_NATIVE_POSE_REPLAY_DIR").expect("native replay directory");
    let dir = Path::new(&dir);
    let replay = Replay::load(dir);
    let read = |name: &str| -> Value {
        serde_json::from_slice(&std::fs::read(dir.join(name)).unwrap()).unwrap()
    };
    let layout = read("layout_eidos.json");
    let known = KnownTagPoses::new(
        layout
            .as_array()
            .unwrap()
            .iter()
            .map(|tag| {
                KnownTag::new(
                    tag["id"].as_u64().unwrap() as u32,
                    tag["side"].as_f64().unwrap(),
                    transform(&tag["reference_from_tag"]),
                )
            })
            .collect(),
    );
    let mut solver = MultiTagPoseSolver::new(
        known,
        eidos_daedalus::aruco::MultiTagPoseConfig::default().solver_config(),
    );
    let drive = read("drive.json");
    let lens = &drive["lens"];
    assert_eq!(lens["lens"], "fisheye");
    let calibration = eidos_calibration::CameraCalibration {
        intrinsics: CameraIntrinsics::new(
            f(&lens["fx"]),
            f(&lens["fy"]),
            f(&lens["cx"]),
            f(&lens["cy"]),
        ),
        distortion: DistortionCoefficients {
            k1: f(&lens["k1"]),
            k2: f(&lens["k2"]),
            k3: f(&lens["k3"]),
            k4: f(&lens["k4"]),
            ..Default::default()
        },
        lens_model: LensModel::Fisheye,
        undistort_iters: 5,
    };
    let config = MultiPoseFuseConfig::default();
    let mut seen = HashSet::new();
    let mut single = [0; 4];
    let mut tags = [0; 4];
    let mut unresolved = 0;
    let mut poses = Vec::new();
    for result in &replay.results {
        let mut row = Vec::new();
        for (slot, camera) in result["cameras"].as_array().unwrap().iter().enumerate() {
            let Some(ts) = camera["timestamp_ns"].as_u64() else {
                row.push(MultiTagPose::default());
                continue;
            };
            let obs: Vec<_> = camera["detections"]
                .as_array()
                .unwrap()
                .iter()
                .map(|d| {
                    assert!(
                        d["refined"].is_boolean(),
                        "expected full-resolution corner stream"
                    );
                    TagCorners {
                        id: d["id"].as_u64().unwrap() as u32,
                        corners: std::array::from_fn(|i| {
                            let p = &d["corners"][i];
                            PixelCoordinate {
                                u: p[0].as_f64().unwrap(),
                                v: p[1].as_f64().unwrap(),
                            }
                        }),
                    }
                })
                .collect();
            let mount = transform(&camera["mount"]);
            let ext = CameraExtrinsics::new(mount);
            let mut pose = MultiTagPose {
                stamp: FrameStamp {
                    timestamp_ns: ts,
                    sequence: 0,
                },
                ..Default::default()
            };
            solver.solve_into(&obs, &calibration, Some(&ext), &mut pose.pose);
            if seen.insert((slot, ts)) {
                let classify = |counts: &mut [usize; 4], rig: &Se3Transform, ambiguity: f64| {
                    let (m, _) = replay.truth.error(rig, ts);
                    counts[0] += 1;
                    counts[1] += usize::from(m > 1.0);
                    if ambiguity < REFUSED_AMBIGUITY {
                        assert!(
                            m <= 1.0,
                            "camera {slot}, {ts} ns: {m} m at ambiguity {ambiguity}"
                        );
                        counts[2] += usize::from(m <= 0.3);
                        counts[3] += usize::from(m <= 0.3 && ambiguity <= config.max_ambiguity);
                    }
                };
                for tag in &pose.pose.tags {
                    let known = solver.known_tags().tag(tag.id).unwrap();
                    let cam = se3_compose(
                        known.reference_from_tag,
                        se3_inverse(tag.single.best.camera_from_object),
                    );
                    classify(
                        &mut tags,
                        &se3_compose(cam, se3_inverse(mount)),
                        tag.single.ambiguity,
                    );
                }
                if pose.pose.mirror == eidos_calibration::MirrorStatus::Ambiguous {
                    assert!(!pose.pose.valid && pose.pose.alternative.is_some());
                    unresolved += 1;
                }
                if pose.pose.valid && pose.pose.inlier_tags == 1 {
                    classify(
                        &mut single,
                        &pose.pose.reference_from_rig.unwrap(),
                        pose.pose.ambiguity,
                    );
                }
            }
            row.push(pose);
        }
        poses.push(row);
    }
    let mut fused = replay.fuse_using(config, |i, k, _| poses[i][k].clone());
    eprintln!(
        "total, >1 m, good below consumer cutoff, good within fusion limit: single {single:?}, individual tags {tags:?}, unresolved mirrors {unresolved}"
    );
    eprintln!("{}", fused.row.line("native fused", replay.results.len()));
    assert_eq!(fused.without_source, 0);
    assert!(fused.row.m.iter().all(|&m| m <= 0.3));
    assert!(unresolved > 0 && tags[1] > 0 && single[3] > 0);
    // Compare the score-only ablation with a second negative control
    // that also admits unresolved one-inlier mirrors. Both leave failed
    // solves, multi-tag decisions and production thresholds untouched.
    let ablate = |admit_mirrors| {
        let control = replay.fuse_using(config, |i, k, _| {
            let mut input = poses[i][k].clone();
            if input.pose.inlier_tags == 1 {
                if admit_mirrors && input.pose.mirror == eidos_calibration::MirrorStatus::Ambiguous
                {
                    input.pose.valid = true;
                    input.pose.mirror = eidos_calibration::MirrorStatus::Unique;
                }
                input.pose.ambiguity = 0.0;
            }
            input
        });
        let gross = control.row.m.iter().filter(|&&e| e > 1.0).count();
        eprintln!(
            "zero single-tag ambiguity, admit mirrors={admit_mirrors}: {} poses, {gross} over 1 m",
            control.posed
        );
        gross
    };
    ablate(false);
    let gross = ablate(true);
    assert!(gross > 0);
    assert!(
        fused.posed >= 434,
        "lost supported results on the reference drive"
    );
}
