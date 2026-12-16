//! Replays a recorded four-camera drive through `eidos:localization.multi_pose_fuse` and
//! scores it against the drive's truth. Off unless `EIDOS_FUSE_REPLAY_DIR` names a
//! directory holding the recording:
//!
//! - `score.results.jsonl`: one result per line; `cameras[]` carries each camera's newest
//!   `timestamp_ns` and `robot_pose` (`translation`, `quat` as `[w, x, y, z]`,
//!   `inlier_tags`, `inlier_ids`, `ambiguity`, `rms_px`, `valid`; null without a pose), its
//!   `mount` and its per-tag `poses` (camera from tag).
//! - `drive.json`: `truth`, a list of `{t, x, y, yaw}` (seconds, metres, radians).
//!
//! Delivery is the graph's: each camera's pose edge holds one value, newest wins, so a
//! camera's pose reaches the fuse once, on the first result whose `timestamp_ns` for that
//! camera differs from the previous result's. Its later results carry no value for it.
//! The new poses of a result reach the fuse in stamp order, those of one instant on one
//! tick, and the result shows the last tick's fused pose (the recording's own fused
//! column follows this: on most results it holds exactly the newest instant's cameras).
//!
//! Scored like the recording's own columns: a pose counts when it is valid and its
//! ambiguity is under 0.4 (the recording's consumer refuses 0.4 or more); position error
//! is the horizontal distance to truth interpolated at the pose's own stamp, yaw error the
//! wrapped difference of the rig's yaw and truth's.
//!
//! Asserts at the default (auto) window: the fuse places the robot on at least as many results as
//! the best single camera, and never on a result where no camera has a pose.

#![allow(clippy::print_stderr)] // the table is the output

use std::path::Path;

use eidos_calibration::{
    CalibrationStatus, MultiTagPose as InnerMultiTagPose, MultiTagTagPose, PoseCandidate,
    RotationMatrix3, Se3Transform, SquarePoseSolution, Translation3, se3_compose, se3_identity,
    se3_inverse,
};
use eidos_daedalus::localization::{MultiPoseFuseConfig, MultiPoseFuseState, multi_pose_fuse};
use eidos_daedalus::types::{FrameStamp, MultiTagPose};
use serde_json::Value;

#[path = "native_pose/mod.rs"]
mod native_pose;

const REFUSED_AMBIGUITY: f64 = 0.4;

fn rot_from_wxyz(q: [f64; 4]) -> RotationMatrix3 {
    let n = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    let [w, x, y, z] = q.map(|v| v / n);
    RotationMatrix3 {
        m: [
            [
                1.0 - 2.0 * (y * y + z * z),
                2.0 * (x * y - w * z),
                2.0 * (x * z + w * y),
            ],
            [
                2.0 * (x * y + w * z),
                1.0 - 2.0 * (x * x + z * z),
                2.0 * (y * z - w * x),
            ],
            [
                2.0 * (x * z - w * y),
                2.0 * (y * z + w * x),
                1.0 - 2.0 * (x * x + y * y),
            ],
        ],
    }
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

fn se3(t: [f64; 3], q_wxyz: [f64; 4]) -> Se3Transform {
    Se3Transform {
        rotation: rot_from_wxyz(q_wxyz),
        translation: Translation3 {
            x: t[0],
            y: t[1],
            z: t[2],
        },
    }
}

fn tag(id: u32, camera_from_tag: [f64; 3], inlier: bool) -> MultiTagTagPose {
    let mut pose = se3_identity();
    pose.translation = Translation3 {
        x: camera_from_tag[0],
        y: camera_from_tag[1],
        z: camera_from_tag[2],
    };
    MultiTagTagPose {
        id,
        single: SquarePoseSolution {
            best: PoseCandidate {
                camera_from_object: pose,
                rms_px: 0.0,
            },
            alternative: None,
            ambiguity: 0.0,
        },
        camera_from_tag: pose,
        rms_px: 0.0,
        inlier,
    }
}

/// The camera's pose as its node gives it: invalid without a `robot_pose`.
fn camera_pose(camera: &Value) -> MultiTagPose {
    let stamp = FrameStamp {
        timestamp_ns: camera["timestamp_ns"].as_u64().unwrap_or(0),
        sequence: 0,
    };
    let rp = &camera["robot_pose"];
    if rp.is_null() || rp["valid"] != Value::Bool(true) {
        return MultiTagPose {
            stamp,
            pose: InnerMultiTagPose {
                status: CalibrationStatus::Calibrated,
                valid: false,
                ..InnerMultiTagPose::default()
            },
            ..MultiTagPose::default()
        };
    }
    let t = [
        f(&rp["translation"][0]),
        f(&rp["translation"][1]),
        f(&rp["translation"][2]),
    ];
    let q = [
        f(&rp["quat"][0]),
        f(&rp["quat"][1]),
        f(&rp["quat"][2]),
        f(&rp["quat"][3]),
    ];
    let reference_from_rig = se3(t, q);
    let m = &camera["mount"];
    let rig_from_camera = se3(
        [
            f(&m["translation"]["x"]),
            f(&m["translation"]["y"]),
            f(&m["translation"]["z"]),
        ],
        [
            f(&m["rotation"]["w"]),
            f(&m["rotation"]["x"]),
            f(&m["rotation"]["y"]),
            f(&m["rotation"]["z"]),
        ],
    );
    let reference_from_camera = se3_compose(reference_from_rig, rig_from_camera);
    let inliers: Vec<u64> = rp["inlier_ids"]
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_u64).collect())
        .unwrap_or_default();
    let tags = camera["poses"]
        .as_array()
        .map(|poses| {
            poses
                .iter()
                .filter_map(|p| {
                    let id = p["id"].as_u64()?;
                    let t = [
                        f(&p["translation"][0]),
                        f(&p["translation"][1]),
                        f(&p["translation"][2]),
                    ];
                    Some(tag(id as u32, t, inliers.contains(&id)))
                })
                .collect()
        })
        .unwrap_or_default();
    MultiTagPose {
        stamp,
        pose: InnerMultiTagPose {
            status: CalibrationStatus::Calibrated,
            valid: true,
            camera_from_reference: se3_inverse(reference_from_camera),
            reference_from_camera,
            reference_from_rig: Some(reference_from_rig),
            rms_px: f(&rp["rms_px"]),
            inlier_tags: rp["inlier_tags"].as_u64().unwrap_or(0) as u32,
            ambiguity: f(&rp["ambiguity"]),
            tags,
            ..InnerMultiTagPose::default()
        },
        ..MultiTagPose::default()
    }
}

struct Truth {
    t: Vec<f64>,
    x: Vec<f64>,
    y: Vec<f64>,
    yaw: Vec<f64>,
}

fn wrap(a: f64) -> f64 {
    a.sin().atan2(a.cos())
}

impl Truth {
    fn at(&self, sec: f64) -> (f64, f64, f64) {
        let n = self.t.len();
        let i = self.t.partition_point(|&t| t <= sec).clamp(1, n - 1) - 1;
        let u = ((sec - self.t[i]) / (self.t[i + 1] - self.t[i])).clamp(0.0, 1.0);
        (
            self.x[i] + u * (self.x[i + 1] - self.x[i]),
            self.y[i] + u * (self.y[i + 1] - self.y[i]),
            self.yaw[i] + u * wrap(self.yaw[i + 1] - self.yaw[i]),
        )
    }

    /// Position (m) and yaw (deg) error of a rig pose at `stamp_ns`.
    fn error(&self, rig: &Se3Transform, stamp_ns: u64) -> (f64, f64) {
        let (x, y, yaw) = self.at(stamp_ns as f64 * 1e-9);
        let e = (rig.translation.x - x).hypot(rig.translation.y - y);
        let r = &rig.rotation.m;
        let d = wrap(r[1][0].atan2(r[0][0]) - yaw).abs().to_degrees();
        (e, d)
    }
}

#[derive(Default)]
struct Row {
    m: Vec<f64>,
    deg: Vec<f64>,
}

fn quantiles(v: &mut [f64]) -> (f64, f64, f64) {
    if v.is_empty() {
        return (f64::NAN, f64::NAN, f64::NAN);
    }
    v.sort_by(f64::total_cmp);
    let n = v.len();
    let median = if n % 2 == 1 {
        v[n / 2]
    } else {
        0.5 * (v[n / 2 - 1] + v[n / 2])
    };
    let p95 = v[((0.95 * n as f64).ceil() as usize).clamp(1, n) - 1];
    (median, p95, v[n - 1])
}

impl Row {
    fn line(&mut self, name: &str, of: usize) -> String {
        let posed = self.m.len();
        let m = quantiles(&mut self.m);
        let d = quantiles(&mut self.deg);
        format!(
            "{name:<22} {posed:>4}/{of}  m {:.3} / {:.3} / {:.2}  deg {:.2} / {:.2} / {:.1}",
            m.0, m.1, m.2, d.0, d.1, d.2
        )
    }
}

fn placed(pose: &MultiTagPose) -> bool {
    let ambiguity = pose.pose.ambiguity;
    pose.pose.valid && (ambiguity.is_nan() || ambiguity < REFUSED_AMBIGUITY)
}

struct Replay {
    results: Vec<Value>,
    truth: Truth,
}

struct Outcome {
    posed: usize,
    without_source: usize,
    row: Row,
    /// Position error (m), yaw error (deg), result index and status of the worst fused poses.
    worst: Vec<(f64, f64, usize, String)>,
    /// The pairing window of each tick, ns.
    windows: Vec<u64>,
}

impl Replay {
    fn load(dir: &Path) -> Self {
        let text = std::fs::read_to_string(dir.join("score.results.jsonl")).expect("results");
        let results: Vec<Value> = text
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| serde_json::from_str(l).expect("result line"))
            .collect();
        let drive: Value = serde_json::from_str(
            &std::fs::read_to_string(dir.join("drive.json")).expect("drive.json"),
        )
        .expect("drive json");
        let rows = drive["truth"].as_array().expect("truth");
        let truth = Truth {
            t: rows.iter().map(|r| f(&r["t"])).collect(),
            x: rows.iter().map(|r| f(&r["x"])).collect(),
            y: rows.iter().map(|r| f(&r["y"])).collect(),
            yaw: rows.iter().map(|r| f(&r["yaw"])).collect(),
        };
        Self { results, truth }
    }

    /// Each camera's own column: its newest pose on every result.
    fn singles(&self) -> Vec<(String, Row)> {
        let mut rows: Vec<(String, Row)> = Vec::new();
        for result in &self.results {
            for (k, camera) in result["cameras"]
                .as_array()
                .into_iter()
                .flatten()
                .enumerate()
            {
                if rows.len() <= k {
                    let name = camera["camera"].as_str().unwrap_or("?").to_owned();
                    rows.push((name, Row::default()));
                }
                let pose = camera_pose(camera);
                if placed(&pose) {
                    let (e, d) = self.truth.error(
                        &pose.pose.reference_from_rig.unwrap(),
                        pose.stamp.timestamp_ns,
                    );
                    rows[k].1.m.push(e);
                    rows[k].1.deg.push(d);
                }
            }
        }
        rows
    }

    fn fuse(&self, config: MultiPoseFuseConfig) -> Outcome {
        self.fuse_using(config, |_, _, camera| camera_pose(camera))
    }

    fn fuse_using(
        &self,
        config: MultiPoseFuseConfig,
        pose_at: impl Fn(usize, usize, &Value) -> MultiTagPose,
    ) -> Outcome {
        let mut state = MultiPoseFuseState::default();
        let mut shown: [Option<u64>; 4] = [None; 4];
        let mut out = Outcome {
            posed: 0,
            without_source: 0,
            row: Row::default(),
            worst: Vec::new(),
            windows: Vec::new(),
        };
        for (i, result) in self.results.iter().enumerate() {
            let mut with_source = false;
            let mut fresh: [Option<MultiTagPose>; 4] = Default::default();
            for (k, camera) in result["cameras"]
                .as_array()
                .into_iter()
                .flatten()
                .enumerate()
            {
                let ts = camera["timestamp_ns"].as_u64();
                let pose = pose_at(i, k, camera);
                with_source |= placed(&pose);
                if k < 4 && ts != shown[k] {
                    shown[k] = ts;
                    fresh[k] = Some(pose);
                }
            }
            // The new poses reach the fuse in stamp order, those of one instant on one
            // tick; the result shows the last tick's pose.
            let mut fused = None;
            while fresh.iter().any(Option::is_some) {
                let oldest = fresh
                    .iter()
                    .flatten()
                    .map(|p| p.stamp.timestamp_ns)
                    .min()
                    .unwrap();
                let mut tick: [Option<MultiTagPose>; 4] = Default::default();
                for (slot, pose) in tick.iter_mut().zip(fresh.iter_mut()) {
                    if pose
                        .as_ref()
                        .is_some_and(|p| p.stamp.timestamp_ns == oldest)
                    {
                        *slot = pose.take();
                    }
                }
                fused = Some(multi_pose_fuse(
                    tick[0].as_ref(),
                    tick[1].as_ref(),
                    tick[2].as_ref(),
                    tick[3].as_ref(),
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    None,
                    config,
                    &mut state,
                ));
                out.windows.push(state.sync_window_ns());
            }
            let Some((fused, status)) = fused else {
                continue;
            };
            if placed(&fused) {
                out.posed += 1;
                if !with_source {
                    out.without_source += 1;
                }
                let rig = fused
                    .pose
                    .reference_from_rig
                    .unwrap_or(fused.pose.reference_from_camera);
                let (e, d) = self.truth.error(&rig, fused.stamp.timestamp_ns);
                out.row.m.push(e);
                out.row.deg.push(d);
                out.worst.push((e, d, i, status.to_string()));
            }
        }
        out.worst.sort_by(|a, b| b.0.total_cmp(&a.0));
        out.worst.truncate(5);
        out
    }
}

fn config_with_window(window_ms: u32) -> MultiPoseFuseConfig {
    MultiPoseFuseConfig {
        sync_window_ms: window_ms,
        ..MultiPoseFuseConfig::default()
    }
}

#[test]
fn four_camera_drive_replay() {
    let Some(dir) = std::env::var_os("EIDOS_FUSE_REPLAY_DIR") else {
        eprintln!("EIDOS_FUSE_REPLAY_DIR unset: four-camera replay skipped");
        return;
    };
    let replay = Replay::load(Path::new(&dir));
    let of = replay.results.len();
    let mut singles = replay.singles();
    let best_single = singles.iter().map(|(_, r)| r.m.len()).max().unwrap_or(0);
    for (name, row) in &mut singles {
        eprintln!("{}", row.line(name, of));
    }
    for window_ms in [20u32, 35, 50, 100, 250] {
        let mut o = replay.fuse(config_with_window(window_ms));
        let name = format!("fused, window {window_ms} ms");
        eprintln!(
            "{}  (posed without a camera: {})",
            o.row.line(&name, of),
            o.without_source
        );
    }
    let mut o = replay.fuse(MultiPoseFuseConfig::default());
    eprintln!(
        "{}  (posed without a camera: {})",
        o.row.line("fused, auto window", of),
        o.without_source
    );
    let mut windows = o.windows.clone();
    windows.sort_unstable();
    let ms = |ns: u64| ns as f64 * 1e-6;
    eprintln!(
        "  auto window: {:.2} ms on {} of {} ticks (min {:.2}, max {:.2} ms)",
        ms(windows[windows.len() / 2]),
        windows
            .iter()
            .filter(|&&w| w == windows[windows.len() / 2])
            .count(),
        windows.len(),
        ms(windows[0]),
        ms(windows[windows.len() - 1])
    );
    for (e, d, i, status) in &o.worst {
        eprintln!("  worst: result {i}: {e:.2} m {d:.1} deg  {status}");
    }
    assert_eq!(
        o.without_source, 0,
        "the fuse placed the robot with no camera's pose"
    );
    assert!(
        o.posed >= best_single,
        "the fuse placed the robot on {} results, the best single camera on {best_single}",
        o.posed
    );
}
