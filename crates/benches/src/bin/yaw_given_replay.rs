//! The given-rotation multi-tag pose against ground truth: runs the tag
//! detector over a rendered `synth_scene` video and solves every frame's
//! camera pose from its known tags three ways, scored against the scene's
//! true camera poses:
//!
//! - `free`: [`MultiTagPoseSolver::solve_into`], the tags alone;
//! - `given`: [`MultiTagPoseSolver::solve_with_rotation_into`] with the true
//!   rotation turned about the vertical by a heading error drawn from
//!   N(0, `--yaw-sigma-deg`), the rotation an inertial heading gives;
//! - `same`: the given-rotation solve with the `free` pose's own rotation,
//!   which must return the `free` pose.
//!
//! ```text
//! yaw_given_replay SCENE_DIR [--yaw-sigma-deg S] [--seed N] [--frames N]
//!     [--repeats N] [--csv OUT.csv] [--corners-out CORNERS.txt]
//! ```
//!
//! `SCENE_DIR` holds `frames.raw`, `scene.json` and `gt_poses.json` (as
//! `synth_scene` writes them; the frame size is the scene's). Prints the
//! camera position error (median and 90th percentile, metres) by distance
//! to the nearest seen tag, the largest `same` - `free` difference, and the
//! time of each solve per frame (each repeated `--repeats` times on the
//! frame's corners; one core, microseconds). `--csv` writes one row per
//! frame; `--corners-out` the corners solved (`frame id u0 v0 .. u3 v3`).

use std::fs::File;
use std::io::{BufReader, Read, Write};
use std::time::Instant;

use eidos_aruco::ArucoDictionaryKind;
use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, KnownTag, KnownTagPoses,
    LensModel, MultiTagPose, MultiTagPoseConfig, MultiTagPoseSolver, PixelCoordinate,
    RotationMatrix3, Se3Transform, TagCorners, Translation3,
};
use eidos_core::catalog::OpParams;
use eidos_core::{
    BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FramePool, MediaFormat, Resolution,
    packed_layouts,
};
use eidos_detectors::aruco::{TrackedTagArgs, TrackedTagOutput};
use eidos_detectors::catalog::TrackedDetectorParams;

type BoxError = Box<dyn std::error::Error>;

struct Args {
    dir: std::path::PathBuf,
    yaw_sigma_deg: f64,
    seed: u64,
    frames: usize,
    repeats: usize,
    csv: Option<String>,
    corners_out: Option<String>,
}

fn parse_args() -> Result<Args, BoxError> {
    let mut it = std::env::args().skip(1);
    let mut args = Args {
        dir: it
            .next()
            .ok_or("usage: yaw_given_replay SCENE_DIR [options]")?
            .into(),
        yaw_sigma_deg: 1.0,
        seed: 1,
        frames: usize::MAX,
        repeats: 50,
        csv: None,
        corners_out: None,
    };
    while let Some(flag) = it.next() {
        let mut value = || it.next().ok_or_else(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--yaw-sigma-deg" => args.yaw_sigma_deg = value()?.parse()?,
            "--seed" => args.seed = value()?.parse()?,
            "--frames" => args.frames = value()?.parse()?,
            "--repeats" => args.repeats = value()?.parse::<usize>()?.max(1),
            "--csv" => args.csv = Some(value()?),
            "--corners-out" => args.corners_out = Some(value()?),
            other => return Err(format!("unknown argument {other}").into()),
        }
    }
    Ok(args)
}

/// xorshift64* with Box-Muller normals: the heading errors, reproducible.
struct Rng(u64);

impl Rng {
    fn uniform(&mut self) -> f64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        (x.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 11) as f64 / (1u64 << 53) as f64
    }

    fn normal(&mut self) -> f64 {
        let u1 = self.uniform().max(1e-300);
        let u2 = self.uniform();
        (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
    }
}

fn json(path: &std::path::Path) -> Result<serde_json::Value, BoxError> {
    Ok(serde_json::from_reader(BufReader::new(File::open(path)?))?)
}

fn number(value: &serde_json::Value) -> Result<f64, BoxError> {
    value.as_f64().ok_or_else(|| "expected a number".into())
}

fn vec3(value: &serde_json::Value) -> Result<[f64; 3], BoxError> {
    let a = value.as_array().ok_or("expected a 3-vector")?;
    Ok([number(&a[0])?, number(&a[1])?, number(&a[2])?])
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn norm(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

/// A tag's pose (x right, y down, z into the tag) from its four corners
/// (top-left, top-right, bottom-right, bottom-left).
fn tag_from_corners(c: [[f64; 3]; 4]) -> Se3Transform {
    let unit = |v: [f64; 3]| {
        let n = norm(v);
        [v[0] / n, v[1] / n, v[2] / n]
    };
    let cross = |a: [f64; 3], b: [f64; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let x = unit(sub(c[1], c[0]));
    let z = unit(cross(x, unit(sub(c[3], c[0]))));
    let y = cross(z, x);
    let centre = [0, 1, 2].map(|k| (c[0][k] + c[1][k] + c[2][k] + c[3][k]) / 4.0);
    Se3Transform {
        rotation: RotationMatrix3 {
            m: [[x[0], y[0], z[0]], [x[1], y[1], z[1]], [x[2], y[2], z[2]]],
        },
        translation: Translation3 {
            x: centre[0],
            y: centre[1],
            z: centre[2],
        },
    }
}

struct Scene {
    width: usize,
    height: usize,
    calibration: CameraCalibration,
    tags: Vec<KnownTag>,
    /// `reference_from_camera` per frame.
    cameras: Vec<Se3Transform>,
}

fn load_scene(dir: &std::path::Path) -> Result<Scene, BoxError> {
    let scene = json(&dir.join("scene.json"))?;
    let camera = &scene["camera"];
    let k = camera["k"].as_array().ok_or("camera k")?;
    let calibration = CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: number(&camera["fx"])?,
            fy: number(&camera["fy"])?,
            cx: number(&camera["cx"])?,
            cy: number(&camera["cy"])?,
            skew: 0.0,
        },
        distortion: DistortionCoefficients {
            k1: number(&k[0])?,
            k2: number(&k[1])?,
            k3: number(&k[2])?,
            k4: number(&k[3])?,
            ..Default::default()
        },
        undistort_iters: 20,
        lens_model: LensModel::Fisheye,
    };
    let mut tags = Vec::new();
    for tag in scene["tags"]["list"].as_array().ok_or("tags")? {
        let mut corners = [[0.0; 3]; 4];
        for (k, corner) in tag["corners"]
            .as_array()
            .ok_or("corners")?
            .iter()
            .enumerate()
        {
            corners[k] = vec3(corner)?;
        }
        tags.push(KnownTag {
            id: tag["id"].as_u64().ok_or("id")? as u32,
            side: norm(sub(corners[1], corners[0])),
            reference_from_tag: tag_from_corners(corners),
            placement: None,
        });
    }
    let gt = json(&dir.join("gt_poses.json"))?;
    let mut cameras = Vec::new();
    for pose in gt["poses"].as_array().ok_or("poses")? {
        let mut m = [[0.0; 3]; 3];
        for (r, row) in pose["rotation"]
            .as_array()
            .ok_or("rotation")?
            .iter()
            .enumerate()
        {
            m[r] = vec3(row)?;
        }
        let c = vec3(&pose["position"])?;
        cameras.push(Se3Transform {
            rotation: RotationMatrix3 { m },
            translation: Translation3 {
                x: c[0],
                y: c[1],
                z: c[2],
            },
        });
    }
    let image = &scene["image"];
    let size = (
        image["width"].as_u64().ok_or("image width")?,
        image["height"].as_u64().ok_or("image height")?,
    );
    Ok(Scene {
        width: size.0 as usize,
        height: size.1 as usize,
        calibration,
        tags,
        cameras,
    })
}

fn yawed(rotation: &RotationMatrix3, yaw: f64) -> RotationMatrix3 {
    let (s, c) = yaw.sin_cos();
    let z = [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]];
    let mut m = [[0.0; 3]; 3];
    for r in 0..3 {
        for k in 0..3 {
            m[r][k] = (0..3).map(|j| z[r][j] * rotation.m[j][k]).sum();
        }
    }
    RotationMatrix3 { m }
}

fn position_error(a: &Se3Transform, b: &Se3Transform) -> f64 {
    norm(sub(
        [a.translation.x, a.translation.y, a.translation.z],
        [b.translation.x, b.translation.y, b.translation.z],
    ))
}

/// Median and 90th percentile.
fn quantiles(values: &mut [f64]) -> (f64, f64) {
    if values.is_empty() {
        return (f64::NAN, f64::NAN);
    }
    values.sort_by(f64::total_cmp);
    (values[values.len() / 2], values[values.len() * 9 / 10])
}

/// Mean time of one call of `body` over `repeats` calls, microseconds.
fn time_us(repeats: usize, mut body: impl FnMut() -> bool) -> f64 {
    let start = Instant::now();
    for _ in 0..repeats {
        std::hint::black_box(body());
    }
    start.elapsed().as_secs_f64() * 1e6 / repeats as f64
}

struct Row {
    distance: f64,
    tags: usize,
    free: f64,
    given: f64,
    same: f64,
    free_us: f64,
    given_us: f64,
    free_inliers: u32,
    given_inliers: u32,
    given_rms: f64,
}

fn main() -> Result<(), BoxError> {
    let args = parse_args()?;
    let scene = load_scene(&args.dir)?;
    let size = scene.width * scene.height;
    let known = KnownTagPoses::new(scene.tags.clone());
    let mut solver = MultiTagPoseSolver::new(known.clone(), MultiTagPoseConfig::default());
    let mut rng = Rng(args.seed.max(1));
    let yaw_sigma = args.yaw_sigma_deg.to_radians();

    let pool: FramePool<()> = FramePool::host(4, BufferSize::new(size.max(1), 0))?;
    let mut params = TrackedDetectorParams::from_params(&[]);
    params.dictionary = ArucoDictionaryKind::AprilTag36h11;
    let mut detector = params.detector();
    let mut detected = TrackedTagOutput::default();
    let format = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(scene.width as u32, scene.height as u32).ok_or("size")?,
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );

    let mut raw = BufReader::with_capacity(2 * size, File::open(args.dir.join("frames.raw"))?);
    let mut pixels = vec![0u8; size];
    let mut csv = match &args.csv {
        Some(path) => {
            let mut file = std::io::BufWriter::new(File::create(path)?);
            writeln!(
                file,
                "frame,tags,distance_m,free_err_m,given_err_m,same_diff_m,free_us,given_us"
            )?;
            Some(file)
        }
        None => None,
    };
    let mut corners_out = match &args.corners_out {
        Some(path) => Some(std::io::BufWriter::new(File::create(path)?)),
        None => None,
    };

    let mut rows = Vec::new();
    let mut observations = Vec::new();
    let (mut free, mut given, mut same) = (
        MultiTagPose::default(),
        MultiTagPose::default(),
        MultiTagPose::default(),
    );
    let mut frame = 0usize;
    let (mut free_failed, mut given_failed) = (0usize, 0usize);
    while frame < args.frames.min(scene.cameras.len()) && raw.read_exact(&mut pixels).is_ok() {
        let layouts = packed_layouts(
            FourCc::GREY,
            scene.width as u32,
            scene.height as u32,
            None,
            None,
        )?;
        let mut lease =
            pool.acquire(FrameEntry::new(frame as u64, frame as u64, format, layouts))?;
        {
            let mut planes = lease.write().ok_or("frame not writable")?;
            planes.plane(0).ok_or("plane 0")?.data[..size].copy_from_slice(&pixels);
        }
        let level = eidos_frame::pyramid::box_downscale_luma(&lease, 1)?;
        detector.apply_into(
            TrackedTagArgs {
                frame: (&lease).into(),
                level: (&level).into(),
            },
            &mut detected,
        )?;
        observations.clear();
        for (d, r) in detected
            .validated
            .kept
            .items
            .iter()
            .zip(&detected.refined.items)
        {
            if known.tag(d.id).is_some() {
                observations.push(TagCorners {
                    id: d.id,
                    corners: r.corners.map(|p| PixelCoordinate {
                        u: f64::from(p.x),
                        v: f64::from(p.y),
                    }),
                });
            }
        }
        let truth = scene.cameras[frame];
        let heading = yawed(&truth.rotation, yaw_sigma * rng.normal());
        frame += 1;
        if observations.is_empty() {
            continue;
        }
        if let Some(out) = corners_out.as_mut() {
            for o in &observations {
                write!(out, "{} {}", frame - 1, o.id)?;
                for c in &o.corners {
                    write!(out, " {} {}", c.u, c.v)?;
                }
                writeln!(out)?;
            }
        }
        let calibration = &scene.calibration;
        let free_ok = solver.solve_into(&observations, calibration, None, &mut free);
        let given_ok =
            solver.solve_with_rotation_into(&observations, calibration, None, &heading, &mut given);
        free_failed += usize::from(!free_ok);
        given_failed += usize::from(!given_ok);
        if !free_ok || !given_ok {
            continue;
        }
        let free_rotation = free.reference_from_camera.rotation;
        let same_ok = solver.solve_with_rotation_into(
            &observations,
            calibration,
            None,
            &free_rotation,
            &mut same,
        );
        let free_us = time_us(args.repeats, || {
            solver.solve_into(&observations, calibration, None, &mut free)
        });
        let given_us = time_us(args.repeats, || {
            solver.solve_with_rotation_into(&observations, calibration, None, &heading, &mut given)
        });
        let centre = [
            truth.translation.x,
            truth.translation.y,
            truth.translation.z,
        ];
        let distance = observations
            .iter()
            .filter_map(|o| known.tag(o.id))
            .map(|tag| {
                let t = tag.reference_from_tag.translation;
                norm(sub([t.x, t.y, t.z], centre))
            })
            .fold(f64::INFINITY, f64::min);
        let row = Row {
            distance,
            tags: observations.len(),
            free: position_error(&free.reference_from_camera, &truth),
            given: position_error(&given.reference_from_camera, &truth),
            same: if same_ok {
                position_error(&same.reference_from_camera, &free.reference_from_camera)
            } else {
                f64::INFINITY
            },
            free_us,
            given_us,
            free_inliers: free.inlier_tags,
            given_inliers: given.inlier_tags,
            given_rms: given.rms_px,
        };
        if let Some(file) = csv.as_mut() {
            writeln!(
                file,
                "{},{},{:.4},{:.6},{:.6},{:.3e},{:.2},{:.2}",
                frame - 1,
                row.tags,
                row.distance,
                row.free,
                row.given,
                row.same,
                row.free_us,
                row.given_us
            )?;
        }
        rows.push(row);
    }

    println!(
        "{} frames, {} solved by both; failed: free {}, given {}; heading error sigma {} deg; {} repeats per timing",
        frame,
        rows.len(),
        free_failed,
        given_failed,
        args.yaw_sigma_deg,
        args.repeats
    );
    println!(
        "{:>11} {:>5} {:>5} | {:>9} {:>9} | {:>9} {:>9} | position error, m (median, p90)",
        "distance", "tags", "n", "free p50", "free p90", "given p50", "given p90"
    );
    let mut lo = 0.0f64;
    while lo < 8.0 {
        let hi = lo + 1.0;
        for tags in [1usize, 2] {
            let pick = |r: &&Row| {
                r.distance >= lo
                    && r.distance < hi
                    && if tags == 1 { r.tags == 1 } else { r.tags > 1 }
            };
            let mut f: Vec<f64> = rows.iter().filter(pick).map(|r| r.free).collect();
            let mut g: Vec<f64> = rows.iter().filter(pick).map(|r| r.given).collect();
            if f.is_empty() {
                continue;
            }
            let (f50, f90) = quantiles(&mut f);
            let (g50, g90) = quantiles(&mut g);
            println!(
                "{:>4.1}-{:<4.1} m {:>5} {:>5} | {:>9.4} {:>9.4} | {:>9.4} {:>9.4}",
                lo,
                hi,
                if tags == 1 { "1" } else { "2+" },
                f.len(),
                f50,
                f90,
                g50,
                g90
            );
        }
        lo = hi;
    }
    let same_max = rows.iter().map(|r| r.same).fold(0.0f64, f64::max);
    println!("given the free pose's own rotation: largest position difference {same_max:.3e} m");
    let fewer = rows
        .iter()
        .filter(|r| r.given_inliers < r.free_inliers)
        .count();
    let mut rms: Vec<f64> = rows.iter().map(|r| r.given_rms).collect();
    let (rms50, rms90) = quantiles(&mut rms);
    println!(
        "given: fewer inlier tags than free on {fewer} frames; rms px median {rms50:.2} p90 {rms90:.2}"
    );
    let mut free_us: Vec<f64> = rows.iter().map(|r| r.free_us).collect();
    let mut given_us: Vec<f64> = rows.iter().map(|r| r.given_us).collect();
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
    let (fm, gm) = (mean(&free_us), mean(&given_us));
    let (f50, _) = quantiles(&mut free_us);
    let (g50, _) = quantiles(&mut given_us);
    let p99 = |v: &[f64]| v.get(v.len() * 99 / 100).copied().unwrap_or(f64::NAN);
    println!(
        "solve time per frame, us: free mean {fm:.2} p50 {f50:.2} p99 {:.2}; given mean {gm:.2} p50 {g50:.2} p99 {:.2}",
        p99(&free_us),
        p99(&given_us)
    );
    Ok(())
}
