//! Accuracy of `features.track` on a synthetic ground-truth scene
//! (`synth_scene` output): how far each track is from where the scene
//! says its point is, and how many tracks are lost.
//!
//! Every quarter-size depth map (`gt_depth/NNNNNN.f32`, every sixth frame)
//! anchors the tracks alive in that frame: each track's pixel is
//! back-projected with the depth and the frame's ground-truth pose, into
//! the world. The point is then projected into the next `--lag` frames with
//! their ground-truth poses; the drift is the distance (pixels) between the
//! track's own position in that frame and the projection. A track that is
//! not listed in a later frame is lost.
//!
//! ```text
//! feature_track_quality SCENE_DIR [--frames N] [--lag K] [--detector D]
//!                       [--max-points N] [--window-radius R]
//!                       [--pyramid-levels L] [--max-iter N] [--epsilon E]
//!                       [--detect-cells N] [--companions N]
//! ```
//!
//! The tracker is the node's implementation (`features_track_impl`), fed the
//! frames in order with the default cadence unless flags change it.

#![allow(clippy::print_stdout, clippy::print_stderr)] // the report is the output

use std::collections::HashMap;
use std::error::Error;
use std::fs::File;
use std::io::{Read, Seek};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use eidos_core::{
    BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FrameLease, FramePool, MediaFormat,
    Resolution, packed_layouts,
};
use eidos_daedalus::feature_tracks::{
    FeatureDetector, FeatureLkConfig, FeaturePointsConfig, FeatureTracksState, ReplenishConfig,
    features_track_impl,
};
use serde_json::Value;

type BenchResult<T> = Result<T, Box<dyn Error>>;

const WIDTH: usize = 1280;
const HEIGHT: usize = 800;
const DEPTH_W: usize = 320;
const DEPTH_H: usize = 200;

struct Args {
    scene: PathBuf,
    frames: usize,
    start: usize,
    lag: usize,
    detect: FeaturePointsConfig,
    follow: FeatureLkConfig,
    replenish: ReplenishConfig,
    companions: u8,
}

fn parse_args() -> BenchResult<Args> {
    let mut words = std::env::args().skip(1);
    let scene = PathBuf::from(words.next().ok_or("SCENE_DIR")?);
    let mut args = Args {
        scene,
        frames: 600,
        start: 0,
        lag: 30,
        detect: FeaturePointsConfig::default(),
        follow: FeatureLkConfig::default(),
        replenish: ReplenishConfig::default(),
        companions: 0,
    };
    while let Some(flag) = words.next() {
        let mut value = || words.next().ok_or_else(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--frames" => args.frames = value()?.parse()?,
            "--lag" => args.lag = value()?.parse()?,
            "--start" => args.start = value()?.parse()?,
            "--detector" => {
                args.detect.detector = match value()?.as_str() {
                    "shi_tomasi" => FeatureDetector::ShiTomasi,
                    "harris" => FeatureDetector::Harris,
                    "fast" => FeatureDetector::Fast,
                    other => return Err(format!("unknown detector {other}").into()),
                }
            }
            "--max-points" => args.detect.max_points = value()?.parse()?,
            "--window-radius" => args.follow.window_radius = value()?.parse()?,
            "--pyramid-levels" => args.follow.pyramid_levels = value()?.parse()?,
            "--max-iter" => args.follow.max_iterations = value()?.parse()?,
            "--epsilon" => args.follow.epsilon = value()?.parse()?,
            "--detect-cells" => args.replenish.detect_cells = value()?.parse()?,
            "--companions" => args.companions = value()?.parse()?,
            "--quality" => args.detect.quality_level = value()?.parse()?,
            "--min-eigen" => args.follow.min_eigenvalue = value()?.parse()?,
            other => return Err(format!("unknown flag {other}").into()),
        }
    }
    Ok(args)
}

/// Camera model of the scene (equidistant fisheye, `synth_scene`'s).
struct Camera {
    fx: f64,
    fy: f64,
    cx: f64,
    cy: f64,
    k: [f64; 4],
}

impl Camera {
    fn load(scene: &Path) -> BenchResult<Self> {
        let json: Value =
            serde_json::from_str(&std::fs::read_to_string(scene.join("scene.json"))?)?;
        let c = &json["camera"];
        let k = c["k"].as_array().ok_or("k")?;
        Ok(Self {
            fx: c["fx"].as_f64().ok_or("fx")?,
            fy: c["fy"].as_f64().ok_or("fy")?,
            cx: c["cx"].as_f64().ok_or("cx")?,
            cy: c["cy"].as_f64().ok_or("cy")?,
            k: [
                k[0].as_f64().ok_or("k0")?,
                k[1].as_f64().ok_or("k1")?,
                k[2].as_f64().ok_or("k2")?,
                k[3].as_f64().ok_or("k3")?,
            ],
        })
    }

    /// Unit ray through pixel `(u, v)`, camera frame.
    fn ray(&self, u: f64, v: f64) -> [f64; 3] {
        let xd = (u - self.cx) / self.fx;
        let yd = (v - self.cy) / self.fy;
        let rd = xd.hypot(yd);
        if rd < 1e-12 {
            return [0.0, 0.0, 1.0];
        }
        let k = self.k;
        let mut theta = rd;
        for _ in 0..25 {
            let t2 = theta * theta;
            let f = theta
                * (1.0
                    + k[0] * t2
                    + k[1] * t2 * t2
                    + k[2] * t2 * t2 * t2
                    + k[3] * t2 * t2 * t2 * t2)
                - rd;
            let df = 1.0
                + 3.0 * k[0] * t2
                + 5.0 * k[1] * t2 * t2
                + 7.0 * k[2] * t2 * t2 * t2
                + 9.0 * k[3] * t2 * t2 * t2 * t2;
            theta -= f / df;
        }
        [theta.sin() * xd / rd, theta.sin() * yd / rd, theta.cos()]
    }

    /// Pixel of a camera-frame point.
    fn project(&self, p: [f64; 3]) -> (f64, f64) {
        let rho = p[0].hypot(p[1]);
        if rho < 1e-12 {
            return (self.cx, self.cy);
        }
        let theta = rho.atan2(p[2]);
        let k = self.k;
        let t2 = theta * theta;
        let thd = theta
            * (1.0 + k[0] * t2 + k[1] * t2 * t2 + k[2] * t2 * t2 * t2 + k[3] * t2 * t2 * t2 * t2);
        (
            self.cx + self.fx * thd * p[0] / rho,
            self.cy + self.fy * thd * p[1] / rho,
        )
    }
}

/// A frame's ground-truth pose: camera centre and camera-to-world rotation.
struct Pose {
    centre: [f64; 3],
    rotation: [[f64; 3]; 3],
}

fn load_poses(scene: &Path) -> BenchResult<Vec<Pose>> {
    let json: Value = serde_json::from_str(&std::fs::read_to_string(scene.join("gt_poses.json"))?)?;
    let mut poses = Vec::new();
    for entry in json["poses"].as_array().ok_or("poses")? {
        let v3 = |value: &Value| -> BenchResult<[f64; 3]> {
            let a = value.as_array().ok_or("vector")?;
            Ok([
                a[0].as_f64().ok_or("x")?,
                a[1].as_f64().ok_or("y")?,
                a[2].as_f64().ok_or("z")?,
            ])
        };
        let rows = entry["rotation"].as_array().ok_or("rotation")?;
        poses.push(Pose {
            centre: v3(&entry["position"])?,
            rotation: [v3(&rows[0])?, v3(&rows[1])?, v3(&rows[2])?],
        });
    }
    Ok(poses)
}

/// Camera-frame point to world: `R X + C`.
fn to_world(pose: &Pose, p: [f64; 3]) -> [f64; 3] {
    let r = &pose.rotation;
    let mut out = pose.centre;
    for (i, row) in r.iter().enumerate() {
        out[i] += row[0] * p[0] + row[1] * p[1] + row[2] * p[2];
    }
    out
}

/// World point to camera frame: `Rᵀ (X - C)`.
fn to_camera(pose: &Pose, w: [f64; 3]) -> [f64; 3] {
    let d = [
        w[0] - pose.centre[0],
        w[1] - pose.centre[1],
        w[2] - pose.centre[2],
    ];
    let r = &pose.rotation;
    [
        r[0][0] * d[0] + r[1][0] * d[1] + r[2][0] * d[2],
        r[0][1] * d[0] + r[1][1] * d[1] + r[2][1] * d[2],
        r[0][2] * d[0] + r[1][2] * d[1] + r[2][2] * d[2],
    ]
}

/// The quarter-size depth map of frame `index`, z along the optical axis.
fn load_depth(scene: &Path, index: usize) -> BenchResult<Vec<f32>> {
    let mut bytes = Vec::new();
    File::open(scene.join(format!("gt_depth/{index:06}.f32")))?.read_to_end(&mut bytes)?;
    Ok(bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| f32::from_le_bytes(*b))
        .collect())
}

fn lease(pixels: &[u8], index: u64, pool: &FramePool, _companions: u8) -> BenchResult<FrameLease> {
    let format = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(WIDTH as u32, HEIGHT as u32).ok_or("size")?,
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    let layouts = packed_layouts(FourCc::GREY, WIDTH as u32, HEIGHT as u32, None, None)?;
    let mut frame = pool.acquire(FrameEntry::new(index, index, format, layouts))?;
    {
        let mut planes = frame.write().ok_or("frame not writable")?;
        let plane = planes.plane(0).ok_or("missing plane 0")?;
        plane.data[..pixels.len()].copy_from_slice(pixels);
    }
    Ok(frame)
}

/// Nearest-rank percentile of `sorted` (ascending).
fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return f64::NAN;
    }
    let rank = ((p / 100.0) * sorted.len() as f64).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}

fn main() -> BenchResult<()> {
    let args = parse_args()?;
    let camera = Camera::load(&args.scene)?;
    let poses = load_poses(&args.scene)?;
    let frames = args.frames.min(poses.len());

    // Run the node over the frames, keeping each frame's tracks by id.
    let mut raw = File::open(args.scene.join("frames.raw"))?;
    let pool: FramePool<()> = FramePool::host(8, BufferSize::new(WIDTH * HEIGHT, 0))?;
    let mut state = FeatureTracksState::default();
    let mut pixels = vec![0u8; WIDTH * HEIGHT];
    // Frames before `start` are skipped; the tracks index frames by number,
    // so the earlier entries stay empty.
    let mut tracks_at: Vec<HashMap<u64, (f64, f64)>> = vec![HashMap::new(); args.start];
    raw.seek(std::io::SeekFrom::Start(
        (args.start * WIDTH * HEIGHT) as u64,
    ))?;
    for index in args.start..frames {
        raw.read_exact(&mut pixels)?;
        let frame = Arc::new(lease(&pixels, index as u64, &pool, args.companions)?);
        let out = features_track_impl(
            &frame,
            None,
            args.detect,
            args.follow,
            args.replenish,
            &mut state,
        )
        .map_err(|error| format!("frame {index}: {error}"))?;
        tracks_at.push(out.tracks.iter().map(|t| (t.id, (t.x, t.y))).collect());
    }

    // Anchor the tracks of each depth frame and follow them with the truth.
    let mut drift: Vec<f64> = Vec::new();
    let mut lag1: Vec<f64> = Vec::new();
    let mut lag1_signed: Vec<(f64, f64)> = Vec::new();
    let mut anchored = 0usize;
    let mut lost = 0usize;
    let mut depth_frames = 0usize;
    for depth_index in (args.start..frames).step_by(6) {
        let depth_path = args.scene.join(format!("gt_depth/{depth_index:06}.f32"));
        if !depth_path.exists() || depth_index + args.lag >= frames {
            continue;
        }
        let depth = load_depth(&args.scene, depth_index)?;
        depth_frames += 1;
        let pose = &poses[depth_index];
        // Each live track: its world point from the depth and the frame's pose.
        let mut world = Vec::new();
        for (&id, &(u, v)) in &tracks_at[depth_index] {
            // The renderer samples each depth cell at its centre, full-size pixel 4q + 1.5.
            let (qu, qv) = (
                (((u - 1.5) / 4.0).round().max(0.0) as usize).min(DEPTH_W - 1),
                (((v - 1.5) / 4.0).round().max(0.0) as usize).min(DEPTH_H - 1),
            );
            let z = f64::from(depth[qv * DEPTH_W + qu]);
            if z <= 0.05 {
                continue;
            }
            let ray = camera.ray(u, v);
            let p = [ray[0] * z / ray[2], ray[1] * z / ray[2], z];
            world.push((id, to_world(pose, p)));
        }
        for (id, point) in world {
            anchored += 1;
            // Lost: not listed in some frame up to `lag` after the anchor.
            let mut ended = false;
            for lag in 1..=args.lag {
                let t = depth_index + lag;
                let Some(&(u, v)) = tracks_at[t].get(&id) else {
                    ended = true;
                    break;
                };
                let (pu, pv) = camera.project(to_camera(&poses[t], point));
                let d = ((u - pu).powi(2) + (v - pv).powi(2)).sqrt();
                if lag == 1 {
                    lag1.push(d);
                    lag1_signed.push((u - pu, v - pv));
                }
                drift.push(d);
            }
            if ended {
                lost += 1;
            }
        }
    }

    drift.sort_by(f64::total_cmp);
    lag1.sort_by(f64::total_cmp);
    if !lag1_signed.is_empty() {
        let mut dx: Vec<f64> = lag1_signed.iter().map(|p| p.0).collect();
        let mut dy: Vec<f64> = lag1_signed.iter().map(|p| p.1).collect();
        dx.sort_by(f64::total_cmp);
        dy.sort_by(f64::total_cmp);
        println!(
            "  lag 1 signed residual (track - GT): median dx {:.3}, dy {:.3} px; p10..p90 dx {:.2}..{:.2}, dy {:.2}..{:.2}",
            percentile(&dx, 50.0),
            percentile(&dy, 50.0),
            percentile(&dx, 10.0),
            percentile(&dx, 90.0),
            percentile(&dy, 10.0),
            percentile(&dy, 90.0)
        );
    }
    println!(
        "  lag 1: n {}, drift median {:.3} px, p90 {:.3} px, < 0.5 px {:.1} %",
        lag1.len(),
        percentile(&lag1, 50.0),
        percentile(&lag1, 90.0),
        100.0 * lag1.iter().filter(|&&d| d < 0.5).count() as f64 / lag1.len().max(1) as f64
    );
    let over =
        |px: f64| drift.iter().filter(|&&d| d > px).count() as f64 / drift.len().max(1) as f64;
    println!(
        "feature_track_quality: {frames} frames, {depth_frames} depth frames, {anchored} anchored tracks, \
         lag {} (detector {:?}, max_points {}, window radius {}, {} pyramid levels, {} iterations, epsilon {})",
        args.lag,
        args.detect.detector,
        args.detect.max_points,
        args.follow.window_radius,
        args.follow.pyramid_levels,
        args.follow.max_iterations,
        args.follow.epsilon
    );
    println!(
        "  drift px over {} track-frames: median {:.3}, p90 {:.3}, p99 {:.3}",
        drift.len(),
        percentile(&drift, 50.0),
        percentile(&drift, 90.0),
        percentile(&drift, 99.0)
    );
    println!(
        "  drift > 1 px {:.1} %, > 3 px {:.1} %",
        100.0 * over(1.0),
        100.0 * over(3.0)
    );
    println!(
        "  lost within {} frames: {:.1} % of anchored tracks ({} of {})",
        args.lag,
        100.0 * lost as f64 / anchored.max(1) as f64,
        lost,
        anchored
    );
    Ok(())
}
