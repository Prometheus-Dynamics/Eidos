//! Maps the square tags of a recorded single-camera video, follows the
//! camera through it, and triangulates a sparse point cloud of the scene,
//! with nothing known up front but the tag size.
//!
//! ```text
//! tag_map_replay RAW[,RAW...] WIDTH HEIGHT --tag-size METRES
//!     [--dict 16h5|36h11] [--lens pinhole|fisheye] [--frames N]
//!     [--out map.json] [--thumbs N] [--cache-out DIR | --cache-in DIR]
//! ```
//!
//! `--cache-out DIR` saves what the stages after detection read (the tag
//! sightings and the pixels of the frames ORB runs on) and what the camera
//! calibration and the bundle adjustment solved; `--cache-in DIR` replays
//! from it without the video (for a board with too little space for it),
//! skipping detection (`RAW` is then ignored). With `--cache-in`,
//! `--skip-solvers 1` also takes the calibration and the bundle adjustment's
//! result from the cache instead of solving them (to time the other stages
//! of a build whose solvers are too slow to run).
//!
//! 1. Every frame (tight GREY, `WIDTH` x `HEIGHT`) runs through the default
//!    tracked detector with its 2x2 box level.
//! 2. The camera is calibrated from the tags themselves: each sighting of a
//!    tag is a view of a planar square of the given size
//!    (`calibrate_camera`, the `--lens` model, fisheye by default).
//! 3. A first map grows frame by frame: the first tag seen clearly is the
//!    reference frame; a frame that sees mapped tags gets its camera pose
//!    from them (`RigPoseSolver`) and places the new tags it sees.
//! 4. Bundle adjustment treats every tag as a rigid square of the known size
//!    at an unknown pose (`calibrate_rig` with static targets, the reference
//!    tag known at the identity), solves the keyframe poses with them,
//!    refines the intrinsics, and drops outlier corners.
//! 5. Every frame's camera pose is solved against the final map on its own.
//! 6. The trajectory is smoothed as one problem (`eidos-estimation`): every
//!    posed frame, every corner it saw of the now fixed tags, and a loose
//!    relative-pose constraint between consecutive frames (the camera moves
//!    a little from one frame to the next), each with a robust loss.
//! 7. ORB features of nearby keyframes are matched and triangulated with the
//!    smoothed poses into a sparse point cloud (matches that disagree with
//!    the poses, sit behind a camera, or see too little parallax are
//!    dropped).
//!
//! The output JSON holds the intrinsics, the map before and after bundle
//! adjustment (with the frame each tag was first seen), the per-frame and
//! smoothed trajectories with the tags each pose used, the keyframes, the
//! point cloud (with the frame each point was first triangulated), and,
//! with `--thumbs N`, every Nth frame as a 1/8-size PNG (`encode_png`) with
//! its tag outlines, for a viewer. The reference frame is the reference
//! tag's: for upright tags `x` points right along it, `y` up, and `z` out of
//! its face.
use eidos_frame::BorrowedLuma;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::time::Instant;

use eidos_aruco::ArucoDictionaryKind;
use eidos_calibration::{
    CalibrationPointPair, CalibrationView, CameraCalibration, CameraCalibrationConfig, KnownTag,
    KnownTagPoses, LensModel, PixelCoordinate, PnpRefineConfig, Point2, Point3,
    ProjectionMatrix3x4, Rig, RigCalibrationConfig, RigCamera, RigPoseConfig, RigPoseEstimate,
    RigPoseSolver, RigTagObservation, RigTarget, RigTargetView, Se3Transform, TagCorners,
    calibrate_camera, calibrate_rig, se3_compose, se3_identity, se3_inverse, solve_square_pnp,
    square_object_corners, triangulate_point, unproject_pixel,
};
use eidos_core::catalog::OpParams;
use eidos_core::{
    BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FrameLease, FramePool, MediaFormat,
    Resolution, packed_layouts,
};
use eidos_detectors::aruco::{TrackedTagArgs, TrackedTagOutput};
use eidos_detectors::catalog::TrackedDetectorParams;
use eidos_estimation::{
    FactorGraph, PixelObservation, RelativePoseConstraint, RigCamera as GraphCamera, RobustLoss,
    Solver, SolverConfig, Timestamp, pose_information,
};
use eidos_features::{
    BinaryDescriptors, BruteForceMatcher, DMatch, KeyPoint, KnnMatches, Orb, OrbConfig, ratio_test,
};

type BoxError = Box<dyn std::error::Error>;

/// Wall and CPU time per stage, printed at the end and written to the
/// JSON. CPU time is this thread's (`/proc/thread-self/schedstat`, 0 where
/// that is missing): on a busy host it is the steadier figure.
#[derive(Default)]
struct Stages(Vec<(&'static str, f64, f64)>);

fn cpu_seconds() -> f64 {
    std::fs::read_to_string("/proc/thread-self/schedstat")
        .ok()
        .and_then(|text| text.split_whitespace().next()?.parse::<u64>().ok())
        .map_or(0.0, |ns| ns as f64 * 1e-9)
}

/// A stage clock: wall and CPU time at its start.
struct Lap(Instant, f64);

impl Lap {
    fn now() -> Self {
        Self(Instant::now(), cpu_seconds())
    }
}

impl Stages {
    /// Records the time since `start` under `name` and restarts `start`.
    fn lap(&mut self, name: &'static str, start: &mut Lap) {
        let now = Lap::now();
        self.0.push((
            name,
            now.0.duration_since(start.0).as_secs_f64(),
            now.1 - start.1,
        ));
        *start = now;
    }
}

/// One detected tag in one frame.
#[derive(Clone, Copy)]
struct Sighting {
    frame: usize,
    id: u32,
    corners: [PixelCoordinate; 4],
}

/// One posed frame.
#[derive(Clone)]
struct Posed {
    frame: usize,
    pose: Se3Transform,
    rms_px: f64,
    used: Vec<u32>,
    ambiguity: f64,
}

struct Args {
    raws: Vec<String>,
    width: usize,
    height: usize,
    tag_size: f64,
    dictionary: ArucoDictionaryKind,
    lens: LensModel,
    frames: usize,
    out: String,
    thumbs: usize,
    cache_out: Option<String>,
    cache_in: Option<String>,
    skip_solvers: bool,
}

fn parse() -> Result<Args, BoxError> {
    let mut it = std::env::args().skip(1);
    let raws = it
        .next()
        .ok_or("RAW")?
        .split(',')
        .map(str::to_owned)
        .collect();
    let width = it.next().ok_or("WIDTH")?.parse()?;
    let height = it.next().ok_or("HEIGHT")?.parse()?;
    let mut args = Args {
        raws,
        width,
        height,
        tag_size: 0.0,
        dictionary: ArucoDictionaryKind::AprilTag36h11,
        lens: LensModel::Fisheye,
        frames: usize::MAX,
        out: "tag_map.json".into(),
        thumbs: 0,
        cache_out: None,
        cache_in: None,
        skip_solvers: false,
    };
    while let Some(flag) = it.next() {
        let value = it.next().ok_or("flag value")?;
        match flag.as_str() {
            "--tag-size" => args.tag_size = value.parse()?,
            "--frames" => args.frames = value.parse()?,
            "--out" => args.out = value,
            "--thumbs" => args.thumbs = value.parse()?,
            "--cache-out" => args.cache_out = Some(value),
            "--cache-in" => args.cache_in = Some(value),
            "--skip-solvers" => args.skip_solvers = value == "1",
            "--lens" => {
                args.lens = match value.as_str() {
                    "pinhole" => LensModel::Pinhole,
                    "fisheye" => LensModel::Fisheye,
                    other => return Err(format!("unknown lens model {other}").into()),
                }
            }
            "--dict" => {
                args.dictionary = match value.as_str() {
                    "16h5" => ArucoDictionaryKind::AprilTag16h5,
                    "36h11" => ArucoDictionaryKind::AprilTag36h11,
                    other => return Err(format!("unknown dictionary {other}").into()),
                }
            }
            other => return Err(format!("unknown flag {other}").into()),
        }
    }
    if args.tag_size.is_nan() || args.tag_size <= 0.0 {
        return Err("--tag-size METRES is required".into());
    }
    Ok(args)
}

/// Frames of the input files, by index across them, or of a cache.
struct Frames {
    readers: Vec<BufReader<File>>,
    counts: Vec<usize>,
    size: usize,
    /// With `--cache-in`: the cached frames' indices, in file order.
    cached: Option<Vec<usize>>,
    /// With `--cache-out`: the frames read after detection and their pixels.
    saved: Option<Vec<(usize, Vec<u8>)>>,
}

impl Frames {
    fn open(args: &Args) -> Result<Self, BoxError> {
        let size = args.width * args.height;
        if let Some(dir) = &args.cache_in {
            let index = std::fs::read_to_string(format!("{dir}/frames.txt"))?;
            let cached = index
                .split_whitespace()
                .map(str::parse)
                .collect::<Result<Vec<usize>, _>>()?;
            let file = File::open(format!("{dir}/frames.raw"))?;
            return Ok(Self {
                readers: vec![BufReader::with_capacity(size * 2, file)],
                counts: vec![usize::MAX],
                size,
                cached: Some(cached),
                saved: None,
            });
        }
        let mut readers = Vec::new();
        let mut counts = Vec::new();
        for path in &args.raws {
            let file = File::open(path)?;
            counts.push(file.metadata()?.len() as usize / size);
            readers.push(BufReader::with_capacity(size * 2, file));
        }
        Ok(Self {
            readers,
            counts,
            size,
            cached: None,
            saved: None,
        })
    }

    fn total(&self) -> usize {
        self.counts.iter().sum()
    }

    /// Frame `index` into `pixels`.
    fn read(&mut self, mut index: usize, pixels: &mut [u8]) -> Result<(), BoxError> {
        if let Some(cached) = &self.cached {
            let at = cached
                .iter()
                .position(|&f| f == index)
                .ok_or_else(|| format!("frame {index} is not in the cache"))?;
            self.readers[0].seek(SeekFrom::Start((at * self.size) as u64))?;
            self.readers[0].read_exact(pixels)?;
            return Ok(());
        }
        if let Some(saved) = &mut self.saved {
            let size = self.size;
            let mut tmp = vec![0u8; size];
            let mut i = index;
            for (reader, &count) in self.readers.iter_mut().zip(&self.counts) {
                if i < count {
                    reader.seek(SeekFrom::Start((i * size) as u64))?;
                    reader.read_exact(&mut tmp)?;
                    pixels.copy_from_slice(&tmp);
                    saved.push((index, tmp));
                    return Ok(());
                }
                i -= count;
            }
            return Err("frame out of range".into());
        }
        for (reader, &count) in self.readers.iter_mut().zip(&self.counts) {
            if index < count {
                reader.seek(SeekFrom::Start((index * self.size) as u64))?;
                reader.read_exact(pixels)?;
                return Ok(());
            }
            index -= count;
        }
        Err("frame out of range".into())
    }
}

fn grey_lease(
    pixels: &[u8],
    width: usize,
    height: usize,
    pool: &FramePool,
    frame: usize,
) -> Result<FrameLease, BoxError> {
    let size = width * height;
    let format = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(width as u32, height as u32).ok_or("size")?,
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    let layouts = packed_layouts(FourCc::GREY, width as u32, height as u32, None, None)?;
    let mut lease = pool.acquire(FrameEntry::new(frame as u64, frame as u64, format, layouts))?;
    {
        let mut planes = lease.write().ok_or("frame not writable")?;
        let plane = planes.plane(0).ok_or("missing plane 0")?;
        plane.data[..size].copy_from_slice(&pixels[..size]);
    }
    Ok(lease)
}

/// A frame shrunk by `factor` in each axis (box mean), for the viewer.
fn thumbnail(pixels: &[u8], width: usize, height: usize, factor: usize) -> Vec<u8> {
    let (w, h) = (width / factor, height / factor);
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let mut sum = 0u32;
            for dy in 0..factor {
                let row = &pixels[(y * factor + dy) * width + x * factor..];
                sum += row[..factor].iter().map(|&p| u32::from(p)).sum::<u32>();
            }
            out.push((sum / (factor * factor) as u32) as u8);
        }
    }
    out
}

/// The sightings, the frame count and the viewer's thumbnails by frame.
type Detected = (Vec<Sighting>, usize, BTreeMap<usize, Vec<u8>>);

/// Step 1: every frame's tags, and the viewer's thumbnails (PNG).
fn detect(args: &Args, frames: &mut Frames) -> Result<Detected, BoxError> {
    let mut params = TrackedDetectorParams::from_params(&[]);
    params.dictionary = args.dictionary;
    let mut detector = params.detector();
    let mut out = TrackedTagOutput::default();
    let pool: FramePool<()> = FramePool::host(4, BufferSize::new(frames.size.max(1), 0))?;
    let thumb_pool: FramePool<()> =
        FramePool::host(4, BufferSize::new((frames.size / 64 + 64).max(1), 0))?;
    let mut pixels = vec![0u8; frames.size];
    let mut sightings = Vec::new();
    let mut thumbs = BTreeMap::new();
    let total = frames.total().min(args.frames);
    for frame in 0..total {
        frames.read(frame, &mut pixels)?;
        let lease = grey_lease(&pixels, args.width, args.height, &pool, frame)?;
        let level = eidos_frame::pyramid::box_downscale_luma(&lease, 1)?;
        detector.apply_into(
            TrackedTagArgs {
                frame: (&lease).into(),
                level: (&level).into(),
            },
            &mut out,
        )?;
        for (detection, refined) in out.validated.kept.items.iter().zip(&out.refined.items) {
            sightings.push(Sighting {
                frame,
                id: detection.id,
                corners: refined.corners.map(|p| PixelCoordinate {
                    u: f64::from(p.x),
                    v: f64::from(p.y),
                }),
            });
        }
        if args.thumbs > 0 && frame % args.thumbs == 0 {
            let small = thumbnail(&pixels, args.width, args.height, 8);
            let thumb = grey_lease(&small, args.width / 8, args.height / 8, &thumb_pool, frame)?;
            thumbs.insert(frame, eidos_io::encode_png(&thumb)?);
        }
    }
    Ok((sightings, total, thumbs))
}

/// Pixel side of a tag sighting: the mean of its four edges.
fn side_px(corners: &[PixelCoordinate; 4]) -> f64 {
    (0..4)
        .map(|i| {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            ((a.u - b.u).powi(2) + (a.v - b.v).powi(2)).sqrt()
        })
        .sum::<f64>()
        / 4.0
}

/// Step 2: intrinsics from the tags, each sighting a planar view.
fn calibrate(
    args: &Args,
    sightings: &[Sighting],
) -> Result<(CameraCalibration, f64, usize), BoxError> {
    let object = square_object_corners(args.tag_size);
    // The larger tags constrain the intrinsics best; one view per tag every
    // few frames keeps the problem small and the views varied.
    let mut picked: Vec<&Sighting> = sightings
        .iter()
        .filter(|s| side_px(&s.corners) >= 40.0)
        .collect();
    picked.sort_by(|a, b| side_px(&b.corners).total_cmp(&side_px(&a.corners)));
    let mut last: BTreeMap<u32, usize> = BTreeMap::new();
    let mut views = Vec::new();
    for s in picked {
        if last.get(&s.id).is_some_and(|&f| f.abs_diff(s.frame) < 8) {
            continue;
        }
        last.insert(s.id, s.frame);
        views.push(CalibrationView {
            points: (0..4)
                .map(|i| CalibrationPointPair {
                    object: Point2 {
                        x: object[i].x,
                        y: object[i].y,
                    },
                    image: Point2 {
                        x: s.corners[i].u,
                        y: s.corners[i].v,
                    },
                })
                .collect(),
        });
        if views.len() >= 300 {
            break;
        }
    }
    let fit = calibrate_camera(
        &views,
        CameraCalibrationConfig {
            lens_model: args.lens,
            min_points_per_view: 4,
            ..CameraCalibrationConfig::default()
        },
    )
    .map_err(|error| format!("calibration failed: {error:?}"))?;
    Ok((fit.calibration, fit.rms, views.len()))
}

fn apply(t: &Se3Transform, p: Point3) -> Point3 {
    let m = t.rotation.m;
    Point3 {
        x: m[0][0] * p.x + m[0][1] * p.y + m[0][2] * p.z + t.translation.x,
        y: m[1][0] * p.x + m[1][1] * p.y + m[1][2] * p.z + t.translation.y,
        z: m[2][0] * p.x + m[2][1] * p.y + m[2][2] * p.z + t.translation.z,
    }
}

fn known(map: &BTreeMap<u32, Se3Transform>, side: f64) -> KnownTagPoses {
    KnownTagPoses::new(
        map.iter()
            .map(|(&id, &reference_from_tag)| KnownTag {
                id,
                side,
                reference_from_tag,
                placement: None,
            })
            .collect(),
    )
}

fn by_frame(sightings: &[Sighting], frames: usize) -> Vec<Vec<Sighting>> {
    let mut out = vec![Vec::new(); frames];
    for s in sightings {
        out[s.frame].push(*s);
    }
    out
}

fn solve_frame(
    solver: &mut RigPoseSolver,
    rig: &Rig,
    map: &KnownTagPoses,
    frame: &[Sighting],
    index: usize,
    estimate: &mut RigPoseEstimate,
) -> bool {
    let observations: Vec<RigTagObservation> = frame
        .iter()
        .map(|s| RigTagObservation {
            camera: 0,
            tag: TagCorners {
                id: s.id,
                corners: s.corners,
            },
        })
        .collect();
    solver.solve_into(&observations, rig, map, index as u64, estimate)
}

/// The tag corners of `map` in the reference frame, for the viewer.
fn corners_json(map: &BTreeMap<u32, Se3Transform>, side: f64) -> Vec<serde_json::Value> {
    map.iter()
        .map(|(id, pose)| {
            serde_json::json!({
                "id": id,
                "corners": square_object_corners(side)
                    .map(|p| apply(pose, p))
                    .iter()
                    .map(|p| [p.x, p.y, p.z])
                    .collect::<Vec<_>>(),
            })
        })
        .collect()
}

fn trajectory_json(trajectory: &[Posed]) -> Vec<serde_json::Value> {
    trajectory
        .iter()
        .map(|p| {
            serde_json::json!({
                "frame": p.frame,
                "rotation": p.pose.rotation.m,
                "position": [p.pose.translation.x, p.pose.translation.y, p.pose.translation.z],
                "rms_px": p.rms_px,
                "used": p.used,
                "ambiguity": p.ambiguity,
            })
        })
        .collect()
}

/// `camera_from_reference` as a 3x4 projection to normalized coordinates.
fn projection(reference_from_camera: &Se3Transform) -> ProjectionMatrix3x4 {
    let t = se3_inverse(*reference_from_camera);
    let r = t.rotation.m;
    ProjectionMatrix3x4::new([
        [r[0][0], r[0][1], r[0][2], t.translation.x],
        [r[1][0], r[1][1], r[1][2], t.translation.y],
        [r[2][0], r[2][1], r[2][2], t.translation.z],
    ])
}

/// One keyframe's ORB features: keypoints, descriptors, their undistorted
/// normalized rays, and the frame's pixels (for the points' shade).
struct KeyframeFeatures {
    frame: usize,
    pose: Se3Transform,
    keypoints: Vec<KeyPoint>,
    descriptors: BinaryDescriptors,
    rays: Vec<Option<Point2>>,
    grey: Vec<u8>,
}

/// Step 6: the whole trajectory as one problem.
fn smooth(
    calibration: CameraCalibration,
    map: &KnownTagPoses,
    frames_tags: &[Vec<Sighting>],
    trajectory: &[Posed],
) -> Result<(Vec<Posed>, String), BoxError> {
    let mut graph = FactorGraph::new();
    let camera = graph.add_camera(GraphCamera::at_body_origin(calibration));
    let mut corners = BTreeMap::new();
    for tag in &map.tags {
        let ids = tag.reference_corners().map(|p| graph.add_landmark(p));
        for &l in &ids {
            graph.set_landmark_fixed(l, true)?;
        }
        corners.insert(tag.id, ids);
    }
    let mut ids = Vec::with_capacity(trajectory.len());
    for (n, posed) in trajectory.iter().enumerate() {
        let pose = graph.add_pose(posed.pose);
        ids.push(pose);
        let time = Timestamp::from_nanos(posed.frame as i64);
        for s in &frames_tags[posed.frame] {
            let Some(landmarks) = corners.get(&s.id) else {
                continue;
            };
            for (corner, &landmark) in s.corners.iter().zip(landmarks) {
                graph.add_reprojection(
                    pose,
                    camera,
                    landmark,
                    PixelObservation::isotropic(time, *corner, 1.0),
                    RobustLoss::Huber { delta: 1.5 },
                )?;
            }
        }
        // Between consecutive posed frames the camera moves a little: a loose
        // constraint (2 cm and 1 degree per frame of gap), Cauchy so a real
        // fast move is not held back.
        if n > 0 {
            let previous = &trajectory[n - 1];
            let gap = (posed.frame - previous.frame) as f64;
            if gap <= 5.0 {
                graph.add_relative_pose(
                    ids[n - 1],
                    pose,
                    RelativePoseConstraint::new(
                        Timestamp::from_nanos(previous.frame as i64),
                        time,
                        se3_identity(),
                        pose_information(0.02 * gap, (1.0f64).to_radians() * gap),
                    ),
                    RobustLoss::Cauchy { c: 2.0 },
                )?;
            }
        }
    }
    let report = Solver::new().solve(
        &mut graph,
        &SolverConfig {
            max_iterations: 60,
            ..SolverConfig::default()
        },
    );
    let smoothed = trajectory
        .iter()
        .zip(&ids)
        .map(|(posed, &id)| Posed {
            pose: graph.pose(id).unwrap_or(posed.pose),
            ..posed.clone()
        })
        .collect();
    Ok((
        smoothed,
        format!(
            "{} poses, {} factors, {:?} after {} iterations",
            graph.pose_count(),
            graph.factor_count(),
            report.termination,
            report.iterations
        ),
    ))
}

fn main() -> Result<(), BoxError> {
    let args = parse()?;
    let mut frames_in = Frames::open(&args)?;
    let mut stages = Stages::default();
    let mut lap = Lap::now();
    let start = Instant::now();
    let (sightings, frames, thumbs) = match &args.cache_in {
        Some(dir) => {
            let (sightings, frames) = load_sightings(dir)?;
            (sightings, frames, BTreeMap::new())
        }
        None => detect(&args, &mut frames_in)?,
    };
    if let Some(dir) = &args.cache_out {
        std::fs::create_dir_all(dir)?;
        save_sightings(dir, &sightings, frames)?;
        // From here on every frame read goes into the cache.
        frames_in.saved = Some(Vec::new());
    }
    stages.lap("detect", &mut lap);
    eprintln!(
        "detected {} tag sightings in {frames} frames ({:.1} s)",
        sightings.len(),
        start.elapsed().as_secs_f64()
    );

    let solved = match (&args.cache_in, args.skip_solvers) {
        (Some(dir), true) => Some(load_solved(dir)?),
        (None, true) => return Err("--skip-solvers needs --cache-in".into()),
        _ => None,
    };
    let (first_calibration, calib_rms, views) = match &solved {
        Some(solved) => (solved.first, solved.first_rms, 0),
        None => calibrate(&args, &sightings)?,
    };
    stages.lap(
        if solved.is_some() {
            "calibrate_skipped"
        } else {
            "calibrate"
        },
        &mut lap,
    );
    let k = first_calibration.intrinsics;
    eprintln!(
        "calibrated ({:?}) from {views} tag views: fx {:.1} fy {:.1} cx {:.1} cy {:.1}, rms {calib_rms:.3} px",
        args.lens, k.fx, k.fy, k.cx, k.cy
    );

    let frames_tags = by_frame(&sightings, frames);
    let refine = PnpRefineConfig::default();

    // Step 3: grow the first map.
    let first_rig = Rig::new(vec![RigCamera::new(first_calibration, se3_identity())]);
    let mut solver = RigPoseSolver::new(RigPoseConfig::default());
    let mut estimate = RigPoseEstimate::default();
    let mut map: BTreeMap<u32, Se3Transform> = BTreeMap::new();
    let mut first_seen: BTreeMap<u32, usize> = BTreeMap::new();
    let mut reference_tag = None;
    let mut first_poses: BTreeMap<usize, Se3Transform> = BTreeMap::new();
    for (index, frame) in frames_tags.iter().enumerate() {
        if frame.is_empty() {
            continue;
        }
        if map.is_empty() {
            let Some(s) = frame
                .iter()
                .filter(|s| side_px(&s.corners) >= 30.0)
                .max_by(|a, b| side_px(&a.corners).total_cmp(&side_px(&b.corners)))
            else {
                continue;
            };
            let Some(solution) =
                solve_square_pnp(&s.corners, args.tag_size, &first_calibration, refine)
            else {
                continue;
            };
            if solution.ambiguity > 0.5 {
                continue;
            }
            map.insert(s.id, se3_identity());
            first_seen.insert(s.id, index);
            reference_tag = Some(s.id);
            first_poses.insert(index, se3_inverse(solution.best.camera_from_object));
        } else {
            let tags = known(&map, args.tag_size);
            if !solve_frame(&mut solver, &first_rig, &tags, frame, index, &mut estimate) {
                continue;
            }
            first_poses.insert(index, estimate.pose.reference_from_rig);
        }
        let reference_from_camera = first_poses[&index];
        for s in frame {
            if map.contains_key(&s.id) || side_px(&s.corners) < 20.0 {
                continue;
            }
            let Some(solution) =
                solve_square_pnp(&s.corners, args.tag_size, &first_calibration, refine)
            else {
                continue;
            };
            if solution.ambiguity > 0.3 {
                continue;
            }
            map.insert(
                s.id,
                se3_compose(reference_from_camera, solution.best.camera_from_object),
            );
            first_seen.insert(s.id, index);
        }
    }
    let reference_tag =
        reference_tag.ok_or("no tag was ever seen clearly enough to start a map")?;
    stages.lap("first_map", &mut lap);
    eprintln!(
        "first map: {} tags, {} frames placed",
        map.len(),
        first_poses.len()
    );

    // Step 4: bundle adjustment with every tag a rigid square of the known
    // size, over the keyframes (every placed frame, thinned to ~600).
    let target_ids: Vec<u32> = map.keys().copied().collect();
    let targets: Vec<RigTarget> = target_ids
        .iter()
        .map(|&id| {
            if id == reference_tag {
                RigTarget::Known(se3_identity())
            } else {
                RigTarget::Static
            }
        })
        .collect();
    let object: Vec<Point3> = square_object_corners(args.tag_size).to_vec();
    let stride = (first_poses.len() / 600).max(1);
    let keyframes: Vec<usize> = first_poses
        .keys()
        .copied()
        .enumerate()
        .filter(|(n, _)| n % stride == 0)
        .map(|(_, f)| f)
        .collect();
    let mut views = Vec::new();
    for &index in &keyframes {
        for s in &frames_tags[index] {
            let Ok(target) = target_ids.binary_search(&s.id) else {
                continue;
            };
            views.push(RigTargetView {
                frame: index,
                camera: 0,
                target,
                object: object.clone(),
                image: s.corners.to_vec(),
            });
        }
    }
    stages.lap("ba_setup", &mut lap);
    let ba_start = Instant::now();
    let (calibration, final_tags, bundle_rms) = match &solved {
        Some(solved) => (solved.calibration, solved.tags.clone(), solved.bundle_rms),
        None => {
            let fit = calibrate_rig(
                &[first_calibration],
                &targets,
                &views,
                RigCalibrationConfig {
                    refine_intrinsics: true,
                    loss: RobustLoss::Huber { delta: 1.5 },
                    max_iterations: 200,
                    outlier_threshold_px: 3.0,
                    ..RigCalibrationConfig::default()
                },
            )
            .map_err(|error| format!("bundle adjustment failed: {error:?}"))?;
            eprintln!(
                "bundle adjustment: {} keyframes, {} tag views used, {} corners dropped, rms {:.3} px, {} iterations (converged {}), {:.2} s",
                keyframes.len(),
                fit.used_views,
                fit.rejected_points,
                fit.rms,
                fit.iterations,
                fit.converged,
                ba_start.elapsed().as_secs_f64(),
            );
            let mut final_tags: BTreeMap<u32, Se3Transform> = BTreeMap::new();
            final_tags.insert(reference_tag, se3_identity());
            for target in &fit.static_targets {
                final_tags.insert(target_ids[target.target], target.reference_from_target);
            }
            (
                fit.rig.camera(0).ok_or("camera")?.calibration,
                final_tags,
                fit.rms,
            )
        }
    };
    let k = calibration.intrinsics;
    stages.lap(
        if solved.is_some() {
            "bundle_skipped"
        } else {
            "bundle"
        },
        &mut lap,
    );
    if let Some(dir) = &args.cache_out {
        save_solved(
            dir,
            &Solved {
                first: first_calibration,
                first_rms: calib_rms,
                calibration,
                tags: final_tags.clone(),
                bundle_rms,
            },
        )?;
    }
    eprintln!(
        "refined intrinsics: fx {:.1} fy {:.1} cx {:.1} cy {:.1}, k {:.4} {:.4} {:.4} {:.4}",
        k.fx,
        k.fy,
        k.cx,
        k.cy,
        calibration.distortion.k1,
        calibration.distortion.k2,
        calibration.distortion.k3,
        calibration.distortion.k4
    );

    // Step 5: every frame against the final map, on its own.
    let rig = Rig::new(vec![RigCamera::new(calibration, se3_identity())]);
    let final_map = known(&final_tags, args.tag_size);
    let mut trajectory = Vec::new();
    for (index, frame) in frames_tags.iter().enumerate() {
        if frame.is_empty() {
            continue;
        }
        if solve_frame(&mut solver, &rig, &final_map, frame, index, &mut estimate) {
            trajectory.push(Posed {
                frame: index,
                pose: estimate.pose.reference_from_rig,
                rms_px: estimate.rms_px,
                used: estimate.used_tags().map(|(_, id)| id).collect(),
                ambiguity: estimate.ambiguity,
            });
        }
    }
    stages.lap("per_frame", &mut lap);
    let mean_rms =
        trajectory.iter().map(|t| t.rms_px).sum::<f64>() / trajectory.len().max(1) as f64;
    eprintln!(
        "per-frame poses: {} tags, camera pose on {} of {frames} frames, mean rms {mean_rms:.2} px",
        final_tags.len(),
        trajectory.len()
    );

    // Step 6: the trajectory smoothed as one problem.
    let smooth_start = Instant::now();
    let (smoothed, smooth_report) = smooth(calibration, &final_map, &frames_tags, &trajectory)?;
    stages.lap("smooth", &mut lap);
    eprintln!(
        "smoothed: {smooth_report}, {:.2} s",
        smooth_start.elapsed().as_secs_f64()
    );

    // Step 7: a sparse point cloud from ORB matches between nearby
    // keyframes with confident poses.
    let cloud_start = Instant::now();
    let confident: Vec<(usize, Se3Transform)> = smoothed
        .iter()
        .filter(|t| t.used.len() >= 2 || t.ambiguity < 0.3)
        .map(|t| (t.frame, t.pose))
        .collect();
    let mut orb = Orb::new(OrbConfig {
        n_features: 1500,
        ..OrbConfig::default()
    });
    let pool: FramePool<()> = FramePool::host(4, BufferSize::new(frames_in.size.max(1), 0))?;
    let mut pixels = vec![0u8; frames_in.size];
    let mut keyframe_features: Vec<KeyframeFeatures> = Vec::new();
    let mut last_frame: Option<usize> = None;
    for &(frame, pose) in &confident {
        if last_frame.is_some_and(|f| frame < f + 6) {
            continue;
        }
        last_frame = Some(frame);
        frames_in.read(frame, &mut pixels)?;
        let lease = grey_lease(&pixels, args.width, args.height, &pool, frame)?;
        let mut keypoints = Vec::new();
        let mut descriptors = BinaryDescriptors::default();
        orb.detect_and_compute(
            BorrowedLuma::from_frame(&lease)?,
            &mut keypoints,
            &mut descriptors,
        )?;
        let rays = keypoints
            .iter()
            .map(|kp| {
                unproject_pixel(
                    PixelCoordinate {
                        u: f64::from(kp.x),
                        v: f64::from(kp.y),
                    },
                    &calibration,
                )
            })
            .collect();
        keyframe_features.push(KeyframeFeatures {
            frame,
            pose,
            keypoints,
            descriptors,
            rays,
            grey: pixels.clone(),
        });
    }
    let orb_seconds = cloud_start.elapsed().as_secs_f64();
    // Tracks: ORB matches chained from each keyframe to the next. A track
    // becomes a point only when it is seen in at least three keyframes, its
    // widest pair of views sees it at least 3 degrees apart, and it sits in
    // front of every view, within 8 m, reprojecting within 2 px in all of
    // them; far, low-parallax points, whose depth is poorly fixed, are left
    // out.
    stages.lap("orb", &mut lap);
    let (mut match_seconds, mut match_cpu) = (0.0, 0.0);
    let mut matcher = BruteForceMatcher::new(false);
    let mut knn = KnnMatches::default();
    let mut good: Vec<DMatch> = Vec::new();
    let mut tracks: Vec<Vec<(usize, usize)>> = Vec::new();
    let mut track_of: Vec<BTreeMap<usize, usize>> = vec![BTreeMap::new(); keyframe_features.len()];
    for i in 0..keyframe_features.len().saturating_sub(1) {
        let (a, b) = (&keyframe_features[i], &keyframe_features[i + 1]);
        if b.frame - a.frame > 30 || a.descriptors.is_empty() || b.descriptors.is_empty() {
            continue;
        }
        let match_start = Lap::now();
        matcher.knn_match_hamming(&a.descriptors, &b.descriptors, 2, &mut knn)?;
        ratio_test(&knn, 0.75, &mut good);
        match_seconds += match_start.0.elapsed().as_secs_f64();
        match_cpu += cpu_seconds() - match_start.1;
        for m in &good {
            let (q, t) = (m.query_index as usize, m.train_index as usize);
            match track_of[i].get(&q).copied() {
                Some(track) => {
                    tracks[track].push((i + 1, t));
                    track_of[i + 1].insert(t, track);
                }
                None => {
                    tracks.push(vec![(i, q), (i + 1, t)]);
                    track_of[i].insert(q, tracks.len() - 1);
                    track_of[i + 1].insert(t, tracks.len() - 1);
                }
            }
        }
    }
    let camera = RigCamera::new(calibration, se3_identity());
    let mut points = Vec::new();
    for track in &tracks {
        if track.len() < 3 {
            continue;
        }
        let (first, last) = (track[0], track[track.len() - 1]);
        let (a, b) = (&keyframe_features[first.0], &keyframe_features[last.0]);
        let (Some(ra), Some(rb)) = (a.rays[first.1], b.rays[last.1]) else {
            continue;
        };
        let Ok(tri) = triangulate_point(projection(&a.pose), projection(&b.pose), ra, rb) else {
            continue;
        };
        let point = tri.point;
        let dir = |c: &Se3Transform| {
            let (x, y, z) = (
                point.x - c.translation.x,
                point.y - c.translation.y,
                point.z - c.translation.z,
            );
            let n = (x * x + y * y + z * z).sqrt();
            [x / n, y / n, z / n]
        };
        let (da, db) = (dir(&a.pose), dir(&b.pose));
        if da[0] * db[0] + da[1] * db[1] + da[2] * db[2] > (3.0f64).to_radians().cos() {
            continue;
        }
        let consistent = track.iter().all(|&(k, kp)| {
            let view = &keyframe_features[k];
            let in_camera = apply(&se3_inverse(view.pose), point);
            if in_camera.z < 0.15 || in_camera.z > 8.0 {
                return false;
            }
            let observed = view.keypoints[kp];
            camera.project(in_camera).is_some_and(|px| {
                ((px.u - f64::from(observed.x)).powi(2) + (px.v - f64::from(observed.y)).powi(2))
                    .sqrt()
                    < 2.0
            })
        });
        if !consistent {
            continue;
        }
        let kp = a.keypoints[first.1];
        let (x, y) = (kp.x as usize, kp.y as usize);
        let grey = a.grey[y.min(args.height - 1) * args.width + x.min(args.width - 1)];
        points.push((point, grey, a.frame, track.len()));
    }
    stages.lap("cloud", &mut lap);
    stages.0.push(("cloud_matching", match_seconds, match_cpu));
    eprintln!(
        "point cloud: {} keyframes (ORB {:.1} s), {} points ({:.1} s)",
        keyframe_features.len(),
        orb_seconds,
        points.len(),
        cloud_start.elapsed().as_secs_f64()
    );

    let thumb_json: Vec<serde_json::Value> = thumbs
        .iter()
        .map(|(frame, png)| {
            serde_json::json!({
                "frame": frame,
                "png": base64(png),
                "tags": frames_tags[*frame].iter().map(|s| serde_json::json!({
                    "id": s.id,
                    "c": s.corners.iter().map(|c| [c.u / 8.0, c.v / 8.0]).collect::<Vec<_>>(),
                })).collect::<Vec<_>>(),
            })
        })
        .collect();

    let json = serde_json::json!({
        "tag_size": args.tag_size,
        "frames": frames,
        "width": args.width,
        "height": args.height,
        "lens": format!("{:?}", args.lens),
        "camera": {
            "fx": k.fx, "fy": k.fy, "cx": k.cx, "cy": k.cy,
            "k": [calibration.distortion.k1, calibration.distortion.k2, calibration.distortion.k3, calibration.distortion.k4],
            "calibration_rms_px": calib_rms,
            "bundle_rms_px": bundle_rms,
        },
        "timing_s": stages.0.iter().map(|(name, wall, cpu)| (name.to_string(), serde_json::json!({"wall": wall, "cpu": cpu}))).collect::<serde_json::Map<_, _>>(),
        "reference_tag": reference_tag,
        "first_seen": first_seen,
        "tags_before": corners_json(&map, args.tag_size),
        "tags": corners_json(&final_tags, args.tag_size),
        "keyframes": keyframes,
        "trajectory": trajectory_json(&trajectory),
        "smoothed": trajectory_json(&smoothed),
        "points": points.iter().map(|(p, grey, frame, views)| [p.x, p.y, p.z, f64::from(*grey), *frame as f64, *views as f64]).collect::<Vec<_>>(),
        "thumb_scale": 8,
        "thumbs": thumb_json,
    });
    std::fs::write(&args.out, serde_json::to_string(&json)?)?;
    if let (Some(dir), Some(saved)) = (&args.cache_out, &frames_in.saved) {
        let mut index = String::new();
        let mut raw = Vec::with_capacity(saved.len() * frames_in.size);
        for (frame, pixels) in saved {
            index.push_str(&format!("{frame}\n"));
            raw.extend_from_slice(pixels);
        }
        std::fs::write(format!("{dir}/frames.txt"), index)?;
        std::fs::write(format!("{dir}/frames.raw"), raw)?;
    }
    stages.lap("write", &mut lap);
    for (name, wall, cpu) in &stages.0 {
        eprintln!("stage {name:<15} wall {wall:9.3} s  cpu {cpu:9.3} s");
    }
    eprintln!("wrote {}", args.out);
    Ok(())
}

/// The sightings and frame count, as `--cache-out` writes them: one line
/// per frame count, then `frame id u0 v0 ... u3 v3` per sighting (exact:
/// the `f64` bits in hex).
fn save_sightings(dir: &str, sightings: &[Sighting], frames: usize) -> Result<(), BoxError> {
    let mut text = format!("{frames}\n");
    for s in sightings {
        text.push_str(&format!("{} {}", s.frame, s.id));
        for c in &s.corners {
            text.push_str(&format!(" {:x} {:x}", c.u.to_bits(), c.v.to_bits()));
        }
        text.push('\n');
    }
    std::fs::write(format!("{dir}/sightings.txt"), text)?;
    Ok(())
}

fn load_sightings(dir: &str) -> Result<(Vec<Sighting>, usize), BoxError> {
    let text = std::fs::read_to_string(format!("{dir}/sightings.txt"))?;
    let mut lines = text.lines();
    let frames = lines.next().ok_or("empty cache")?.parse()?;
    let mut out = Vec::new();
    for line in lines {
        let f: Vec<&str> = line.split_whitespace().collect();
        let bits = |i: usize| -> Result<f64, BoxError> {
            Ok(f64::from_bits(u64::from_str_radix(f[i], 16)?))
        };
        let mut corners = [PixelCoordinate { u: 0.0, v: 0.0 }; 4];
        for (k, c) in corners.iter_mut().enumerate() {
            *c = PixelCoordinate {
                u: bits(2 + 2 * k)?,
                v: bits(3 + 2 * k)?,
            };
        }
        out.push(Sighting {
            frame: f[0].parse()?,
            id: f[1].parse()?,
            corners,
        });
    }
    Ok((out, frames))
}

/// What the calibration and the bundle adjustment solved (`--cache-out`).
struct Solved {
    first: CameraCalibration,
    first_rms: f64,
    calibration: CameraCalibration,
    tags: BTreeMap<u32, Se3Transform>,
    bundle_rms: f64,
}

fn calibration_values(c: &CameraCalibration) -> [f64; 13] {
    let (k, d) = (c.intrinsics, c.distortion);
    [
        k.fx, k.fy, k.cx, k.cy, k.skew, d.k1, d.k2, d.k3, d.k4, d.k5, d.k6, d.p1, d.p2,
    ]
}

fn calibration_from(v: &[f64], template: CameraCalibration) -> CameraCalibration {
    let mut c = template;
    let k = &mut c.intrinsics;
    (k.fx, k.fy, k.cx, k.cy, k.skew) = (v[0], v[1], v[2], v[3], v[4]);
    let d = &mut c.distortion;
    (d.k1, d.k2, d.k3, d.k4, d.k5, d.k6, d.p1, d.p2) =
        (v[5], v[6], v[7], v[8], v[9], v[10], v[11], v[12]);
    c
}

fn hex_line(values: &[f64]) -> String {
    values
        .iter()
        .map(|v| format!("{:x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(" ")
}

fn parse_hex(line: &str) -> Result<Vec<f64>, BoxError> {
    line.split_whitespace()
        .map(|v| Ok(f64::from_bits(u64::from_str_radix(v, 16)?)))
        .collect()
}

/// Lines: the first and the refined calibration (with `undistort_iters` and
/// the lens model), the two RMS values, then `id` and the 12 pose values of
/// every tag; values as `f64` bits in hex.
fn save_solved(dir: &str, solved: &Solved) -> Result<(), BoxError> {
    let mut text = String::new();
    for c in [&solved.first, &solved.calibration] {
        text.push_str(&format!(
            "{} {} {}\n",
            c.undistort_iters,
            matches!(c.lens_model, LensModel::Fisheye) as u8,
            hex_line(&calibration_values(c))
        ));
    }
    text.push_str(&hex_line(&[solved.first_rms, solved.bundle_rms]));
    text.push('\n');
    for (id, pose) in &solved.tags {
        let r = pose.rotation.m;
        let t = pose.translation;
        let mut values: Vec<f64> = r.iter().flatten().copied().collect();
        values.extend([t.x, t.y, t.z]);
        text.push_str(&format!("{id} {}\n", hex_line(&values)));
    }
    std::fs::write(format!("{dir}/solved.txt"), text)?;
    Ok(())
}

fn load_solved(dir: &str) -> Result<Solved, BoxError> {
    let text = std::fs::read_to_string(format!("{dir}/solved.txt"))?;
    let mut lines = text.lines();
    let mut calibration = || -> Result<CameraCalibration, BoxError> {
        let line = lines.next().ok_or("solved.txt: calibration")?;
        let (iters, rest) = line.split_once(' ').ok_or("solved.txt")?;
        let (lens, values) = rest.split_once(' ').ok_or("solved.txt")?;
        let mut template = placeholder_calibration();
        template.undistort_iters = iters.parse()?;
        template.lens_model = if lens == "1" {
            LensModel::Fisheye
        } else {
            LensModel::Pinhole
        };
        Ok(calibration_from(&parse_hex(values)?, template))
    };
    let first = calibration()?;
    let refined = calibration()?;
    let rms = parse_hex(lines.next().ok_or("solved.txt: rms")?)?;
    let mut tags = BTreeMap::new();
    for line in lines {
        let (id, values) = line.split_once(' ').ok_or("solved.txt: tag")?;
        let v = parse_hex(values)?;
        let mut pose = se3_identity();
        for r in 0..3 {
            for c in 0..3 {
                pose.rotation.m[r][c] = v[3 * r + c];
            }
        }
        pose.translation.x = v[9];
        pose.translation.y = v[10];
        pose.translation.z = v[11];
        tags.insert(id.parse()?, pose);
    }
    Ok(Solved {
        first,
        first_rms: rms[0],
        calibration: refined,
        tags,
        bundle_rms: rms[1],
    })
}

/// A calibration whose every value is then overwritten.
fn placeholder_calibration() -> CameraCalibration {
    CameraCalibration {
        intrinsics: eidos_calibration::CameraIntrinsics::new(1.0, 1.0, 0.0, 0.0),
        distortion: eidos_calibration::DistortionCoefficients::default(),
        undistort_iters: 0,
        lens_model: LensModel::Pinhole,
    }
}

/// Standard base64 of `bytes`.
fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        for (i, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            if i <= chunk.len() {
                out.push(TABLE[(n >> shift & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}
