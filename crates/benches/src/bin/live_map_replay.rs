//! Replays a recorded single-camera video through a live (causal) tag and
//! feature mapper: every frame is processed once, in order, using only
//! itself and the frames before it, as a camera in a running system would.
//!
//! ```text
//! live_map_replay RAW[,RAW...] WIDTH HEIGHT --tag-size METRES
//!     [--dict 16h5|36h11] [--lens pinhole|fisheye] [--calib-frames N]
//!     [--frames N] [--intrinsics FILE] [--out live.json]
//! ```
//!
//! `--intrinsics FILE` holds a fixed camera (`fx`, `fy`, `cx`, `cy`, `k`:
//! four distortion terms, as a live output's `camera` object) and skips the
//! self-calibration, so no opening frames are read for it.
//!
//! - **Calibration.** The camera is calibrated once from the tags of the
//!   first `--calib-frames` frames (600 by default), then held fixed, the
//!   way a deployed camera is calibrated before it runs.
//! - **Front end, every frame.** Corners are tracked from the previous frame
//!   (pyramidal Lucas-Kanade) and topped up with new good features where
//!   the image has few. The pose is predicted at constant velocity and
//!   refined (`refine_pose_lm`, Huber) against every mapped tag corner and
//!   every tracked corner with a triangulated point; points left more than
//!   4 px off are dropped and the pose refined again. With mapped tags in
//!   view and no usable prediction, the pose comes from the tags alone
//!   (`RigPoseSolver`), which relocalizes a lost camera.
//! - **Mapping.** The first clear tag is the reference frame. A tag that is
//!   not yet mapped is placed once five sightings from posed frames agree on
//!   its position. A track gets a 3D point once two posed sightings of it
//!   see it from directions at least 3 degrees apart.
//! - **Back end, every 5th frame.** The last 8 keyframes and the points
//!   they see are bundle-adjusted together (`eidos-estimation`, the tags'
//!   corners fixed, the oldest keyframe fixed), and the points kept.
//!
//! The output JSON holds the live trajectory (one pose per frame, with what
//! it used), the tag map as it grew (each tag's placing frame), the point
//! map (each point's creating frame and observation count) and per-frame
//! timings, for a viewer.
use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::{BufReader, Read, Write};
use std::time::Instant;

use eidos_aruco::ArucoDictionaryKind;
use eidos_benches::{HeapCounter, HeapCounterStats, heap_counter};
use eidos_calibration::{
    CalibrationPointPair, CalibrationView, CameraCalibration, CameraCalibrationConfig,
    CameraIntrinsics, DistortionCoefficients, KnownTag, KnownTagPoses, LensModel, PixelCoordinate,
    PnpRansacConfig, PnpRefineConfig, Point2, Point3, ProjectionMatrix3x4, Rig,
    RigCalibrationConfig, RigCamera, RigPoseConfig, RigPoseEstimate, RigPoseSolver,
    RigTagObservation, RigTarget, RigTargetView, RobustLoss, Se3Transform, TagCorners,
    Translation3, calibrate_camera, calibrate_rig, refine_pose_covariance, refine_pose_lm,
    se3_compose, se3_identity, se3_inverse, solve_pnp_ransac, solve_square_pnp,
    square_object_corners, triangulate_point, unproject_pixel,
};
use eidos_core::catalog::OpParams;
use eidos_core::{BufferPool, ColorSpace, FourCc, FrameLease, FrameMeta, MediaFormat, Resolution};
use eidos_detectors::aruco::{TrackedTagArgs, TrackedTagOutput};
use eidos_detectors::catalog::TrackedDetectorParams;
use eidos_estimation::{
    FactorGraph, LandmarkId, PixelObservation, PoseId, PoseSigma, RigCamera as GraphCamera,
    Sim3Config, Sim3Constraint, Sim3NodeId, Sim3PoseGraph, Solver, SolverConfig, Timestamp,
    pose_sigma, reference_pose_covariance, sim3_from_se3,
};

use eidos_features::{
    BinaryDescriptors, Brief, BriefConfig, BruteForceMatcher, DMatch, GoodFeatures,
    GoodFeaturesConfig, GreyImage, KeyPoint, KnnMatches, ratio_test,
};
use eidos_motion::{
    FrameGeneration, MotionPoint, SparseFlowObservation, SparseFlowStatus, SparseLucasKanade,
    SparseLucasKanadeArgs, SparseLucasKanadeConfig,
};

type BoxError = Box<dyn std::error::Error>;

const KEYFRAME_EVERY: usize = 5;
const WINDOW_KEYFRAMES: usize = 8;
const MIN_TRACK_SPACING: f32 = 14.0;
/// Frames without an unambiguous tag view after which seeing tags again
/// closes a loop.
const LOOP_GAP: usize = 60;
/// Frames a pose prediction outlives the last posed frame.
const COAST: usize = 10;
const INLIER_PX: f64 = 4.0;
/// Shadow alternates kept at once, and the frames an alternate must lead over
/// the committed pose before it takes over.
/// The best alternate takes over at `COMMIT_RATIO` (likelihood ratio); one
/// `PRUNE_RATIO` behind is dropped.
const COMMIT_RATIO: f64 = 20.0;
const PRUNE_RATIO: f64 = 50.0;
const MAX_ALTERNATES: usize = 8;
/// Whether an alternate may take over from the committed pose. Off: the
/// committed pose is main's, and the alternates are only scored and reported.
/// On, it regresses the tags-off 400-1100 run and the all-tags jumps (see the
/// CHANGELOG).
const ALTERNATE_TAKEOVER: bool = true;
/// A takeover needs this many frames without a mapped tag in view (the
/// feature-only stretches, where it helps); with tags in view main decides.
const TAKEOVER_TAG_GAP: usize = 5;
const SWITCH_FRAMES: usize = 3;
/// Poses closer than this (metres, pose distance) are the same hypothesis.
const MERGE_DISTANCE: f64 = 0.01;
/// The motion prior: a pose `d` metres from the prediction has log-likelihood
/// `-(d / MOTION_SIGMA_M)^2 / 2`.
const MOTION_SIGMA_M: f64 = 0.05;
/// Pixel noise of a correspondence, and the share of correspondences that
/// are outliers (a uniform density over the image).
/// Most evidence per frame an alternate can gain or lose, in nats: a frame
/// is one observation of the scene, not one per point.
const LEAD_CAP: f64 = 3.0;
/// EM rounds for a frame's inlier share and scale.
const EM_ROUNDS: usize = 5;

struct Args {
    raws: Vec<String>,
    width: usize,
    height: usize,
    tag_size: f64,
    dictionary: ArucoDictionaryKind,
    lens: LensModel,
    calib_frames: usize,
    /// A fixed camera from a JSON file, instead of calibrating from the tags.
    intrinsics: Option<String>,
    frames: usize,
    out: String,
    /// Lucas-Kanade window size (OpenCV's `winSize`), pyramid levels, the
    /// number of tracks kept alive and the corners detected to top them up.
    lk_window: u32,
    lk_levels: u8,
    target_tracks: usize,
    max_corners: u32,
    /// Tags are used up to this frame only; after it the camera is tracked
    /// on features alone (the tags already mapped stay in the map).
    tags_until: usize,
    /// Frames `A-B` (inclusive) in which tags are ignored, to test a stretch
    /// on features alone followed by tags coming back.
    tags_off: Option<(usize, usize)>,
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
        calib_frames: 600,
        intrinsics: None,
        frames: usize::MAX,
        out: "live_map.json".into(),
        // 11x11 windows and 250 tracks pose as many frames as 21x21 and 350
        // on the test video, as close to the offline path, in half the time.
        lk_window: 11,
        lk_levels: 4,
        target_tracks: 250,
        max_corners: 450,
        tags_until: usize::MAX,
        tags_off: None,
    };
    while let Some(flag) = it.next() {
        let value = it.next().ok_or("flag value")?;
        match flag.as_str() {
            "--tag-size" => args.tag_size = value.parse()?,
            "--frames" => args.frames = value.parse()?,
            "--calib-frames" => args.calib_frames = value.parse()?,
            "--intrinsics" => args.intrinsics = Some(value),
            "--out" => args.out = value,
            "--lk-window" => args.lk_window = value.parse()?,
            "--lk-levels" => args.lk_levels = value.parse()?,
            "--tracks" => args.target_tracks = value.parse()?,
            "--corners" => args.max_corners = value.parse()?,
            "--tags-until" => args.tags_until = value.parse()?,
            "--tags-off" => {
                let (a, b) = value.split_once('-').ok_or("--tags-off A-B")?;
                args.tags_off = Some((a.parse()?, b.parse()?));
            }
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

/// The input files' frames, in order.
struct FrameReader {
    readers: Vec<BufReader<File>>,
    current: usize,
    size: usize,
}

impl FrameReader {
    fn open(args: &Args) -> Result<Self, BoxError> {
        let size = args.width * args.height;
        let readers = args
            .raws
            .iter()
            .map(|p| File::open(p).map(|f| BufReader::with_capacity(size * 2, f)))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            readers,
            current: 0,
            size,
        })
    }

    fn next(&mut self, pixels: &mut [u8]) -> bool {
        while self.current < self.readers.len() {
            if self.readers[self.current].read_exact(pixels).is_ok() {
                return true;
            }
            self.current += 1;
        }
        false
    }
}

fn lease(
    args: &Args,
    pixels: &[u8],
    pool: &BufferPool,
    frame: usize,
) -> Result<FrameLease, BoxError> {
    let size = args.width * args.height;
    let mut buffer = pool.lease();
    buffer.resize(size);
    buffer.as_mut_slice().copy_from_slice(pixels);
    let format = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(args.width as u32, args.height as u32).ok_or("size")?,
        ColorSpace::Unknown,
    );
    Ok(FrameLease::single_plane(
        FrameMeta::new(format, frame as u64),
        buffer,
        size,
        args.width,
    )
    .with_box_pyramid(1, 1)?)
}

#[derive(Clone, Copy)]
struct Sighting {
    id: u32,
    corners: [PixelCoordinate; 4],
}

fn side_px(corners: &[PixelCoordinate; 4]) -> f64 {
    (0..4)
        .map(|i| {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            ((a.u - b.u).powi(2) + (a.v - b.v).powi(2)).sqrt()
        })
        .sum::<f64>()
        / 4.0
}

/// A fixed camera from `path`: its `camera` object if it has one, else the
/// file's own `fx`, `fy`, `cx`, `cy` and `k` (four distortion terms).
fn load_intrinsics(path: &str, lens: LensModel) -> Result<CameraCalibration, BoxError> {
    let json: serde_json::Value =
        serde_json::from_reader(std::io::BufReader::new(File::open(path)?))?;
    let camera = json.get("camera").unwrap_or(&json);
    let number = |v: &serde_json::Value| v.as_f64().ok_or("intrinsics value");
    let k = camera["k"].as_array().ok_or("intrinsics k")?;
    Ok(CameraCalibration {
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
        lens_model: lens,
    })
}

/// Intrinsics from the tag sightings of the opening frames.
fn calibrate(
    args: &Args,
    sightings: &[(usize, Sighting)],
) -> Result<(CameraCalibration, f64, usize), BoxError> {
    let object = square_object_corners(args.tag_size);
    let mut picked: Vec<&(usize, Sighting)> = sightings
        .iter()
        .filter(|(_, s)| side_px(&s.corners) >= 40.0)
        .collect();
    picked.sort_by(|a, b| side_px(&b.1.corners).total_cmp(&side_px(&a.1.corners)));
    let mut last: BTreeMap<u32, usize> = BTreeMap::new();
    let mut views = Vec::new();
    for (frame, s) in picked {
        if last.get(&s.id).is_some_and(|&f| f.abs_diff(*frame) < 6) {
            continue;
        }
        last.insert(s.id, *frame);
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
        if views.len() >= 250 {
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

fn distance(a: Translation3, b: Translation3) -> f64 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)).sqrt()
}

fn projection(reference_from_camera: &Se3Transform) -> ProjectionMatrix3x4 {
    let t = se3_inverse(*reference_from_camera);
    let r = t.rotation.m;
    ProjectionMatrix3x4::new([
        [r[0][0], r[0][1], r[0][2], t.translation.x],
        [r[1][0], r[1][1], r[1][2], t.translation.y],
        [r[2][0], r[2][1], r[2][2], t.translation.z],
    ])
}

/// Time per frame in each stage, for the breakdown.
#[derive(Default)]
struct Stages {
    names: Vec<&'static str>,
    ms: Vec<Vec<(usize, f64)>>,
    /// Heap counter from the `tools/heap_counter` shim, when preloaded. Each
    /// stage's allocations are those made since the previous `add`.
    heap: Option<HeapCounter>,
    heap_mark: HeapCounterStats,
    /// Per stage: (frame, allocation calls, peak live bytes above the mark).
    heap_ms: Vec<Vec<(usize, u64, u64)>>,
}

impl Stages {
    fn new() -> Self {
        let heap = heap_counter();
        let heap_mark = heap.map(|h| h.snapshot()).unwrap_or_default();
        Self {
            heap,
            heap_mark,
            ..Self::default()
        }
    }

    fn add(&mut self, frame: usize, name: &'static str, since: Instant) {
        let ms = since.elapsed().as_secs_f64() * 1e3;
        let (mut allocs, mut peak) = (0, 0);
        if let Some(heap) = self.heap {
            let now = heap.snapshot();
            allocs = now.allocs.saturating_sub(self.heap_mark.allocs);
            peak = now
                .peak_live_bytes
                .saturating_sub(self.heap_mark.live_bytes);
            heap.reset_peak();
            self.heap_mark = heap.snapshot();
        }
        match self.names.iter().position(|n| *n == name) {
            Some(i) => {
                self.ms[i].push((frame, ms));
                self.heap_ms[i].push((frame, allocs, peak));
            }
            None => {
                self.names.push(name);
                self.ms.push(vec![(frame, ms)]);
                self.heap_ms.push(vec![(frame, allocs, peak)]);
            }
        }
    }

    /// Steady-state heap: allocation calls per frame (summed over the
    /// frames after the first 100, divided by their number) and per call of
    /// the stage (stages that run on some frames only, such as the window
    /// adjustment, also show their mean per call).
    fn report_heap(&self, frames: usize) {
        if self.heap.is_none() {
            return;
        }
        let steady_frames = frames.saturating_sub(100).max(1) as f64;
        eprintln!("heap, steady state (frames >= 100):");
        eprintln!(
            "  {:<14} {:>12} {:>12} {:>14}",
            "stage", "allocs/frame", "calls", "allocs/call"
        );
        let mut total = 0.0;
        for (name, rows) in self.names.iter().zip(&self.heap_ms) {
            let steady: Vec<&(usize, u64, u64)> = rows.iter().filter(|r| r.0 >= 100).collect();
            if steady.is_empty() {
                continue;
            }
            let calls = steady.len() as f64;
            let allocs: f64 = steady.iter().map(|r| r.1 as f64).sum();
            total += allocs / steady_frames;
            eprintln!(
                "  {name:<14} {:>12.1} {calls:>12.0} {:>14.1}",
                allocs / steady_frames,
                allocs / calls
            );
        }
        eprintln!("  {:<14} {total:>12.1}", "total");
        if let Some(heap) = self.heap {
            let now = heap.snapshot();
            eprintln!(
                "  heap at end: live {:.1} MB, peak live {:.1} MB",
                now.live_bytes as f64 / 1e6,
                now.peak_live_bytes as f64 / 1e6
            );
        }
    }

    fn report(&self, frames: usize) {
        for (name, ms) in self.names.iter().zip(&self.ms) {
            let mut sorted: Vec<f64> = ms.iter().map(|m| m.1).collect();
            sorted.sort_by(f64::total_cmp);
            let total: f64 = sorted.iter().sum();
            eprintln!(
                "  {name:<14} mean/frame {:7.2} ms   p50 when run {:7.2} ms   runs {}",
                total / frames as f64,
                sorted[sorted.len() / 2],
                ms.len()
            );
        }
    }

    /// Writes each stage's times as `[frame, ms]` pairs, as an object with
    /// its keys sorted.
    fn write_json(&self, out: &mut impl std::io::Write) -> Result<(), BoxError> {
        let mut order: Vec<usize> = (0..self.names.len()).collect();
        order.sort_by_key(|&i| self.names[i]);
        out.write_all(b"{")?;
        for (n, &i) in order.iter().enumerate() {
            if n > 0 {
                out.write_all(b",")?;
            }
            serde_json::to_writer(&mut *out, self.names[i])?;
            out.write_all(b":[")?;
            for (m, (frame, ms)) in self.ms[i].iter().enumerate() {
                if m > 0 {
                    out.write_all(b",")?;
                }
                serde_json::to_writer(&mut *out, &(frame, ms))?;
            }
            out.write_all(b"]")?;
        }
        out.write_all(b"}")?;
        Ok(())
    }
}

/// Keyframe poses and scales after a loop correction.
struct LoopFix {
    poses: Vec<Se3Transform>,
    scales: Vec<f64>,
}

/// How far apart two camera poses are: metres of translation plus half a
/// metre per radian of rotation.
fn pose_distance(a: &Se3Transform, b: &Se3Transform) -> f64 {
    let (p, q) = (a.translation, b.translation);
    let t = ((p.x - q.x).powi(2) + (p.y - q.y).powi(2) + (p.z - q.z).powi(2)).sqrt();
    let (ra, rb) = (a.rotation.m, b.rotation.m);
    let trace: f64 = (0..3)
        .map(|i| (0..3).map(|k| ra[k][i] * rb[k][i]).sum::<f64>())
        .sum();
    t + 0.5 * ((trace - 1.0) / 2.0).clamp(-1.0, 1.0).acos()
}

/// The window's pose variable of keyframe `frame`, if it is in the window.
fn ba_pose(window: &[(usize, PoseId)], frame: usize) -> Option<PoseId> {
    window.iter().find(|(f, _)| *f == frame).map(|(_, id)| *id)
}

/// Working storage of [`refine_start`]: one refinement's correspondences and
/// which of all the correspondences are still kept.
#[derive(Default)]
struct GateScratch {
    object: Vec<Point3>,
    image: Vec<PixelCoordinate>,
    keep: Vec<bool>,
}

impl GateScratch {
    fn subset(&mut self, object: &[Point3], image: &[PixelCoordinate]) {
        self.object.clear();
        self.image.clear();
        for n in 0..object.len() {
            if self.keep[n] {
                self.object.push(object[n]);
                self.image.push(image[n]);
            }
        }
    }
}

/// One sighting of a tracked corner. Every pixel is an `f32` detection or
/// flow result widened to `f64`, so storing the `f32` is exact and halves
/// the memory of a long track.
#[derive(Clone, Copy)]
struct Obs {
    frame: u32,
    u: f32,
    v: f32,
}

impl Obs {
    fn new(frame: usize, p: PixelCoordinate) -> Self {
        Self {
            frame: frame as u32,
            u: p.u as f32,
            v: p.v as f32,
        }
    }

    fn px(self) -> PixelCoordinate {
        PixelCoordinate {
            u: f64::from(self.u),
            v: f64::from(self.v),
        }
    }
}

/// One tracked image corner.
struct Track {
    /// Every sighting: frame and pixel.
    obs: Vec<Obs>,
    point: Option<usize>,
    alive: bool,
}

/// Drops the tracks that are dead and whose last sighting has left the
/// window bundle adjustment looks at: they can no longer change anything,
/// and the rest keep their order, so the adjustment is unchanged.
fn prune_tracks(tracks: &mut Vec<Track>, frame: usize) {
    let horizon = 2 * KEYFRAME_EVERY * WINDOW_KEYFRAMES;
    tracks.retain(|t| {
        t.alive
            || t.obs
                .last()
                .is_some_and(|o| o.frame as usize + horizon > frame)
    });
}

/// One triangulated map point.
struct MapPoint {
    p: Point3,
    created: usize,
    grey: u8,
    /// False once culled (behind a camera or far off its sightings).
    valid: bool,
    /// Well enough constrained to show: wide parallax, near, and within
    /// 2 px of its sightings after each window adjustment. Tracking uses
    /// every valid point.
    confident: bool,
}

/// A pose's solution at one frame: fit, tracked points kept, and its
/// standard deviations (`None` where they were not needed this frame).
#[derive(Clone, Copy)]
struct Solution {
    rms_px: f64,
    kept: usize,
    sigma: Option<PoseSigma>,
}

/// The standard deviations of a pose without a usable covariance: a loud
/// 1 m and 90 deg.
const UNKNOWN_SIGMA: PoseSigma = PoseSigma {
    position_m: [1.0; 3],
    rotation_deg: [90.0; 3],
};

/// A start the committed pose did not take, carried and re-scored each
/// frame with the frame's full evidence. `lead` is its accumulated
/// log-likelihood over the committed pose's.
#[derive(Clone)]
struct Alternate {
    pose: Se3Transform,
    source: &'static str,
    lead: f64,
    frames: usize,
    solution: Solution,
}

/// One scored hypothesis, as the viewer shows it.
#[derive(Clone)]
struct HypRecord {
    pose: Se3Transform,
    weight: f64,
    rms_px: f64,
    kept: usize,
    source: &'static str,
}

/// One start's refinement this frame.
struct FrameCand {
    label: &'static str,
    pose: Se3Transform,
    rms_px: f64,
    keep: Vec<bool>,
    loglik: f64,
    /// Tags, tracks and motion parts of `loglik`.
    parts: [f64; 3],
}

/// The correspondences of one frame's pose problem and how to score a pose.
struct PoseProblem<'a> {
    object: &'a [Point3],
    image: &'a [PixelCoordinate],
    tag_points: usize,
    camera: RigCamera,
    calibration: &'a CameraCalibration,
    refine: PnpRefineConfig,
    area_px: f64,
}

/// Refines `start` the way the mapper always has: refine on everything, keep
/// what lies within 12 px, refine, keep what lies within 4 px, refine. Tag
/// corners are always kept.
fn refine_start(
    problem: &PoseProblem,
    start: Se3Transform,
    gate: &mut GateScratch,
) -> Option<(Se3Transform, f64, Vec<bool>)> {
    let (object, image, tag_points) = (problem.object, problem.image, problem.tag_points);
    let enough = |n: usize| n >= 6 || (tag_points >= 4 && n >= 4);
    let mut camera_from_reference = se3_inverse(start);
    gate.keep.clear();
    gate.keep.resize(object.len(), true);
    for radius in [12.0, INLIER_PX] {
        gate.subset(object, image);
        if !enough(gate.object.len()) {
            return None;
        }
        let result = refine_pose_lm(
            &gate.object,
            &gate.image,
            problem.calibration,
            camera_from_reference,
            problem.refine,
        )?;
        camera_from_reference = result.camera_from_object;
        for n in 0..object.len() {
            gate.keep[n] = n < tag_points
                || problem
                    .camera
                    .project(apply(&camera_from_reference, object[n]))
                    .is_some_and(|px| {
                        ((px.u - image[n].u).powi(2) + (px.v - image[n].v).powi(2)).sqrt() < radius
                    });
        }
    }
    gate.subset(object, image);
    if !enough(gate.object.len()) {
        return None;
    }
    let result = refine_pose_lm(
        &gate.object,
        &gate.image,
        problem.calibration,
        camera_from_reference,
        problem.refine,
    )?;
    Some((
        se3_inverse(result.camera_from_object),
        result.rms_px,
        gate.keep.clone(),
    ))
}

/// A frame's residual model: the inlier share of its correspondences and
/// the scale of the inlier residuals (pixels), fitted by EM with a uniform
/// outlier density over the image.
#[derive(Clone, Copy)]
struct FrameModel {
    inlier: f64,
    scale_px: f64,
}

impl Default for FrameModel {
    fn default() -> Self {
        Self {
            inlier: 0.9,
            scale_px: 1.0,
        }
    }
}

/// Student-t density (3 degrees of freedom, two dimensions) of a squared
/// pixel residual, per square pixel.
fn student_density(r2: f64, scale_px: f64) -> f64 {
    let s2 = scale_px * scale_px;
    (0.5 / (std::f64::consts::PI * s2)) * (1.0 + r2 / (3.0 * s2)).powf(-2.5)
}

/// The frame's model, from the residuals of `pose` over every
/// correspondence: the scale starts from the median residual (a 2-D Gaussian's
/// median radius is 1.177 sigma) and both are refined by EM.
fn frame_model(problem: &PoseProblem, pose: &Se3Transform) -> FrameModel {
    let camera_from_reference = se3_inverse(*pose);
    let r2s: Vec<f64> = (0..problem.object.len())
        .filter_map(|n| {
            problem
                .camera
                .project(apply(&camera_from_reference, problem.object[n]))
                .map(|px| (px.u - problem.image[n].u).powi(2) + (px.v - problem.image[n].v).powi(2))
        })
        .collect();
    if r2s.len() < 4 {
        return FrameModel::default();
    }
    let mut radii: Vec<f64> = r2s.iter().map(|r2| r2.sqrt()).collect();
    radii.sort_by(f64::total_cmp);
    let mut scale = (radii[radii.len() / 2] / 1.177).clamp(0.5, 1.5);
    let mut inlier = 0.8;
    let outlier = 1.0 / problem.area_px;
    for _ in 0..EM_ROUNDS {
        let (mut share, mut weighted) = (0.0, 0.0);
        for &r2 in &r2s {
            let a = inlier * student_density(r2, scale);
            let g = a / (a + (1.0 - inlier) * outlier);
            share += g;
            weighted += g * r2;
        }
        // At most 95 %: the outlier share never falls below 5 %.
        inlier = (share / r2s.len() as f64).clamp(0.05, 0.95);
        scale = (weighted / (2.0 * share.max(1e-9))).sqrt().clamp(0.5, 1.5);
    }
    FrameModel {
        inlier,
        scale_px: scale,
    }
}

/// The log-likelihood of a pose's correspondences under the frame's model,
/// split into the tags' and the tracks' parts. Each tag's four corners are one
/// observation of one tag (their mean), and each track is one point.
fn point_loglik(problem: &PoseProblem, model: &FrameModel, pose: &Se3Transform) -> (f64, f64) {
    let camera_from_reference = se3_inverse(*pose);
    let outlier = 1.0 / problem.area_px;
    let point = |n: usize| -> f64 {
        match problem
            .camera
            .project(apply(&camera_from_reference, problem.object[n]))
        {
            Some(px) => {
                let r2 = (px.u - problem.image[n].u).powi(2) + (px.v - problem.image[n].v).powi(2);
                (model.inlier * student_density(r2, model.scale_px)
                    + (1.0 - model.inlier) * outlier)
                    .ln()
            }
            None => ((1.0 - model.inlier) * outlier).ln(),
        }
    };
    let tags: f64 = (0..problem.tag_points)
        .step_by(4)
        .map(|g| (g..(g + 4).min(problem.tag_points)).map(point).sum::<f64>() / 4.0)
        .sum();
    let tracks: f64 = (problem.tag_points..problem.object.len()).map(point).sum();
    (tags, tracks)
}

/// A short reading of a log-likelihood ratio: the odds, never inf.
fn odds_text(lead: f64) -> String {
    let odds = lead.exp();
    if odds.is_finite() && odds < 1000.0 {
        format!("{odds:.0}x")
    } else {
        ">999x".to_string()
    }
}

/// Whether two poses are the same to within 1 cm and half a degree: an
/// alternate that close to the committed pose is not evidence against it.
fn same_pose(a: &Se3Transform, b: &Se3Transform) -> bool {
    let (p, q) = (a.translation, b.translation);
    let d = ((p.x - q.x).powi(2) + (p.y - q.y).powi(2) + (p.z - q.z).powi(2)).sqrt();
    d < 0.01
        && eidos_calibration::rotation_angle_between(&a.rotation, &b.rotation) < 0.5f64.to_radians()
}

/// Whether a pose agrees with the motion prediction, for the viewer.
fn motion_text(pose: &Se3Transform, predicted: Option<Se3Transform>) -> &'static str {
    match predicted {
        Some(p) if pose_distance(pose, &p) < 0.05 => "motion agrees",
        Some(_) => "motion disagrees",
        None => "no motion prediction",
    }
}

/// Parses `LIVE_EVIDENCE` ("1299,1865,400-1100") into inclusive frame ranges.
fn parse_ranges(spec: Option<&str>) -> Vec<(usize, usize)> {
    spec.unwrap_or("")
        .split(',')
        .filter_map(|part| {
            let (a, b) = part.split_once('-').unwrap_or((part, part));
            Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
        })
        .collect()
}

/// Log-likelihood of a pose under the motion prior (nothing without a
/// prediction).
fn motion_loglik(predicted: Option<Se3Transform>, pose: &Se3Transform) -> f64 {
    predicted.map_or(0.0, |p| {
        let d = pose_distance(pose, &p) / MOTION_SIGMA_M;
        -0.5 * d * d
    })
}

/// A pose's total log-likelihood this frame: the evidence under the frame's
/// model, and the motion prior.
fn candidate_loglik(
    problem: &PoseProblem,
    model: &FrameModel,
    predicted: Option<Se3Transform>,
    pose: &Se3Transform,
) -> (f64, [f64; 3]) {
    let (tags, tracks) = point_loglik(problem, model, pose);
    let motion = motion_loglik(predicted, pose);
    (tags + tracks + motion, [tags, tracks, motion])
}

/// A pose's solution: its standard deviations from the normal matrix of the
/// kept correspondences (a loud 1 m and 90 deg without one).
fn solution_of(problem: &PoseProblem, pose: Se3Transform, rms_px: f64, keep: &[bool]) -> Solution {
    let mut solution = kept_solution(problem, rms_px, keep);
    let (o, i): (Vec<Point3>, Vec<PixelCoordinate>) = (0..problem.object.len())
        .filter(|&n| keep[n])
        .map(|n| (problem.object[n], problem.image[n]))
        .unzip();
    let sigma = refine_pose_covariance(
        &o,
        &i,
        problem.calibration,
        se3_inverse(pose),
        problem.refine.loss,
    )
    .map_or(UNKNOWN_SIGMA, |cov| {
        pose_sigma(&reference_pose_covariance(&cov.covariance, &pose))
    });
    solution.sigma = Some(sigma);
    solution
}

/// A pose's fit and kept count, without its standard deviations (`None`).
fn kept_solution(problem: &PoseProblem, rms_px: f64, keep: &[bool]) -> Solution {
    Solution {
        rms_px,
        kept: (problem.tag_points..keep.len())
            .filter(|&n| keep[n])
            .count(),
        sigma: None,
    }
}

/// What the live system knew about frame `frame` when it processed it.
struct LivePose {
    frame: usize,
    pose: Se3Transform,
    tags: Vec<u32>,
    points: usize,
    rms_px: f64,
    source: &'static str,
    sigma: PoseSigma,
    /// The committed pose and the alternates, when there were two or more
    /// hypotheses; `chosen` indexes them and `why` says what decided.
    hyps: Vec<HypRecord>,
    chosen: usize,
    why: String,
}

fn main() -> Result<(), BoxError> {
    let args = parse()?;
    let side = args.tag_size;
    let mut reader = FrameReader::open(&args)?;
    let pool = BufferPool::with_limits(6, reader.size, 6);
    let mut pixels = vec![0u8; reader.size];

    // Calibration from the opening frames.
    let mut params = TrackedDetectorParams::from_params(&[]);
    params.dictionary = args.dictionary;
    let mut detector = params.detector();
    let mut out = TrackedTagOutput::default();
    let detect = |detector: &mut eidos_detectors::aruco::TrackedTagDetector,
                  out: &mut TrackedTagOutput,
                  frame: &FrameLease|
     -> Result<Vec<Sighting>, BoxError> {
        let level = frame.pyramid_level(1).ok_or("level")?;
        detector.apply_into(TrackedTagArgs { frame, level }, out)?;
        Ok(out
            .validated
            .kept
            .items
            .iter()
            .zip(&out.refined.items)
            .map(|(d, r)| Sighting {
                id: d.id,
                corners: r.corners.map(|p| PixelCoordinate {
                    u: f64::from(p.x),
                    v: f64::from(p.y),
                }),
            })
            .collect())
    };
    let mut opening = Vec::new();
    let opening_frames = if args.intrinsics.is_some() {
        0
    } else {
        args.calib_frames
    };
    for frame in 0..opening_frames {
        if !reader.next(&mut pixels) {
            break;
        }
        let lease = lease(&args, &pixels, &pool, frame)?;
        for s in detect(&mut detector, &mut out, &lease)? {
            opening.push((frame, s));
        }
    }
    let (calibration, calib_rms, views) = match &args.intrinsics {
        Some(path) => (load_intrinsics(path, args.lens)?, 0.0, 0),
        None => calibrate(&args, &opening)?,
    };
    let k = calibration.intrinsics;
    match &args.intrinsics {
        Some(path) => eprintln!(
            "fixed intrinsics from {path} ({:?}): fx {:.1} fy {:.1} cx {:.1} cy {:.1}",
            args.lens, k.fx, k.fy, k.cx, k.cy
        ),
        None => eprintln!(
            "calibrated ({:?}) from {views} tag views of the first {} frames: fx {:.1} fy {:.1} cx {:.1} cy {:.1}, rms {calib_rms:.3} px",
            args.lens, args.calib_frames, k.fx, k.fy, k.cx, k.cy
        ),
    }

    // The live run, from the first frame again.
    let mut reader = FrameReader::open(&args)?;
    let mut detector = params.detector();
    let rig = Rig::new(vec![RigCamera::new(calibration, se3_identity())]);
    let camera = *rig.camera(0).ok_or("camera")?;
    let mut tag_solver = RigPoseSolver::new(RigPoseConfig::default());
    let mut estimate = RigPoseEstimate::default();
    let mut good = GoodFeatures::new(GoodFeaturesConfig {
        max_corners: args.max_corners,
        quality_level: 0.01,
        min_distance: f64::from(MIN_TRACK_SPACING),
        ..GoodFeaturesConfig::default()
    });
    let mut flow = SparseLucasKanade::new(SparseLucasKanadeConfig {
        window_radius: args.lk_window / 2,
        pyramid_levels: args.lk_levels,
        ..SparseLucasKanadeConfig::default()
    });
    let refine = PnpRefineConfig {
        max_iterations: 15,
        loss: RobustLoss::Huber { delta: 2.0 },
    };

    let mut tags: BTreeMap<u32, (Se3Transform, usize)> = BTreeMap::new();
    let mut reference_tag = u32::MAX;
    let mut pending: HashMap<u32, Vec<(Se3Transform, [PixelCoordinate; 4])>> = HashMap::new();
    let mut tracks: Vec<Track> = Vec::new();
    let mut points: Vec<MapPoint> = Vec::new();
    let mut poses: BTreeMap<usize, Se3Transform> = BTreeMap::new();
    let mut live: Vec<LivePose> = Vec::new();
    let mut keyframes: Vec<usize> = Vec::new();
    let mut keyframe_sightings: BTreeMap<usize, Vec<Sighting>> = BTreeMap::new();
    let mut prev: Option<FrameLease> = None;
    let mut corners_buf: Vec<KeyPoint> = Vec::new();
    let mut alive_idx: Vec<usize> = Vec::new();
    let mut ba_graph = FactorGraph::new();
    let mut gate = GateScratch::default();
    let mut taken: Vec<PixelCoordinate> = Vec::new();
    let mut observations: Vec<RigTagObservation> = Vec::new();
    let mut alternates: Vec<(&'static str, Se3Transform)> = Vec::new();
    let mut ba_poses: Vec<(usize, PoseId)> = Vec::new();
    let mut ba_points: Vec<Option<LandmarkId>> = Vec::new();
    let mut starts: Vec<MotionPoint> = Vec::new();
    let mut flow_out: Vec<SparseFlowObservation> = Vec::new();
    let mut frame_ms = Vec::new();
    let mut stages = Stages::new();
    // Relocalization: a BRIEF descriptor per map point, taken where the
    // point was made; a lost camera matches the frame's corners to them and
    // solves its pose with PnP and RANSAC.
    let mut brief = Brief::new(BriefConfig::default());
    let mut map_desc = BinaryDescriptors::new(32);
    let mut desc_point: Vec<usize> = Vec::new();
    let mut pending_desc: Vec<KeyPoint> = Vec::new();
    let mut reloc_corners: Vec<KeyPoint> = Vec::new();
    // The frame's raw detection, kept for the top-up when the reloc ran on it.
    let mut detected: Vec<KeyPoint> = Vec::new();
    let mut detected_frame: Option<usize> = None;
    let mut reloc_desc = BinaryDescriptors::new(32);
    let mut described = BinaryDescriptors::new(32);
    let mut matcher = BruteForceMatcher::new(false);
    let mut knn = KnnMatches::default();
    let mut good_matches: Vec<DMatch> = Vec::new();
    let mut row = [0u8; 32];
    let mut relocalized = 0usize;
    // Frames in a row whose pose was held back as a jump.
    let mut doubted = 0usize;
    // Shadow alternates, the standard deviations of each published pose, and
    // the loop closures' edges.
    let mut alternates_carried: Vec<Alternate> = Vec::new();
    let mut sigma_of: BTreeMap<usize, PoseSigma> = BTreeMap::new();
    let mut loop_edges: Vec<(usize, usize, bool, f64)> = Vec::new();
    // Per-candidate evidence for the frames named by LIVE_EVIDENCE.
    let evidence_ranges = parse_ranges(std::env::var("LIVE_EVIDENCE").ok().as_deref());
    let mut evidence: Vec<serde_json::Value> = Vec::new();
    // The last frame a mapped tag was in view: a takeover is only allowed in
    // a feature-only stretch.
    let mut last_mapped_view: Option<usize> = None;
    // Loop closure: the last frame posed on an unambiguous tag view, and the
    // corrections made when tags came back after a stretch without them.
    let mut last_tag_frame: Option<usize> = None;
    let mut loop_closures: Vec<(usize, usize, f64)> = Vec::new();
    let mut ba_ms = Vec::new();
    let mut map_runs: Vec<(usize, f64, f64)> = Vec::new();
    let mut solver = Solver::new();
    let mut frame = 0usize;
    let mut failures: BTreeMap<&'static str, usize> = BTreeMap::new();
    let started = Instant::now();
    while frame < args.frames && reader.next(&mut pixels) {
        let tick = Instant::now();
        let t = Instant::now();
        let current = lease(&args, &pixels, &pool, frame)?;
        stages.add(frame, "frame+level", t);
        let t = Instant::now();
        let tags_off = args.tags_off.is_some_and(|(a, b)| (a..=b).contains(&frame));
        let sightings = if frame <= args.tags_until && !tags_off {
            detect(&mut detector, &mut out, &current)?
        } else {
            Vec::new()
        };
        stages.add(frame, "tag detect", t);
        let t_track = Instant::now();

        // Track corners from the previous frame.
        if let Some(prev) = prev.as_ref() {
            alive_idx.clear();
            alive_idx.extend((0..tracks.len()).filter(|&i| tracks[i].alive));
            starts.clear();
            starts.extend(alive_idx.iter().map(|&i| {
                let p = tracks[i].obs.last().expect("observed").px();
                MotionPoint {
                    x: p.u as f32,
                    y: p.v as f32,
                }
            }));
            if !starts.is_empty() {
                // The previous frame's pyramid is reused when it was this
                // tracker's last current frame.
                flow.track_chained_into(
                    SparseLucasKanadeArgs {
                        prev,
                        current: &current,
                        points: &starts,
                    },
                    FrameGeneration(frame as u64 - 1),
                    FrameGeneration(frame as u64),
                    &mut flow_out,
                )?;
                for (&i, o) in alive_idx.iter().zip(&flow_out) {
                    let (x, y) = (o.flow.end.x, o.flow.end.y);
                    let inside = x >= 4.0
                        && y >= 4.0
                        && x < args.width as f32 - 4.0
                        && y < args.height as f32 - 4.0;
                    if o.status == SparseFlowStatus::Tracked && o.error < 25.0 && inside {
                        tracks[i].obs.push(Obs::new(
                            frame,
                            PixelCoordinate {
                                u: f64::from(x),
                                v: f64::from(y),
                            },
                        ));
                    } else {
                        tracks[i].alive = false;
                    }
                }
            }
        }

        stages.add(frame, "track (LK)", t_track);
        let t_pose = Instant::now();
        // The pose: predicted at constant velocity, or from the tags when
        // there is no prediction; then refined on everything mapped in view.
        // Constant velocity from the last two live outputs (the poses the
        // front end published, which map optimization does not rewrite).
        let mut previous = [(0usize, se3_identity()); 2];
        let mut previous_len = 0;
        for l in live.iter().rev().take(2) {
            previous[previous_len] = (l.frame, l.pose);
            previous_len += 1;
        }
        let previous = &previous[..previous_len];
        // Coasting: a prediction survives up to `COAST` frames without a
        // pose, so a few blurred frames do not lose the camera.
        let last_pose = previous
            .first()
            .filter(|(f, _)| frame - f <= COAST)
            .map(|(_, p)| *p);
        let mut predicted = match previous {
            [(f1, p1), (f0, p0)] if frame - f1 <= COAST && f1 - f0 <= 3 => {
                // The last motion per frame, carried over the frames since.
                let step = se3_compose(se3_inverse(*p0), *p1);
                let mut pose = *p1;
                for _ in 0..((frame - f1) / (f1 - f0).max(1)).clamp(1, COAST) {
                    pose = se3_compose(pose, step);
                }
                Some(pose)
            }
            [(f1, p1), ..] if frame - f1 <= COAST => Some(*p1),
            _ => None,
        };
        let mapped = KnownTagPoses::new(
            tags.iter()
                .map(|(&id, &(reference_from_tag, _))| KnownTag {
                    id,
                    side,
                    reference_from_tag,
                })
                .collect(),
        );
        let visible_count = sightings
            .iter()
            .filter(|s| tags.contains_key(&s.id))
            .count();
        let mut source = "predicted";
        let mut initial = predicted;
        alternates.clear();
        // The multi-tag joint solve, the square-PnP solutions of ambiguous
        // tags, and the bootstrap or relocalized pose: the starts of this
        // frame's pose hypotheses, labelled by where they came from.
        let mut joint: Option<Se3Transform> = None;
        let mut bootstrap_pose: Option<Se3Transform> = None;
        let mut reloc_pose: Option<Se3Transform> = None;
        // The tags' own pose this frame when they leave no doubt: two tags
        // or more, or one that is not ambiguous.
        let mut tag_pose: Option<Se3Transform> = None;
        if visible_count > 0 {
            observations.clear();
            observations.extend(
                sightings
                    .iter()
                    .filter(|s| tags.contains_key(&s.id))
                    .map(|s| RigTagObservation {
                        camera: 0,
                        tag: TagCorners {
                            id: s.id,
                            corners: s.corners,
                        },
                    }),
            );
            if tag_solver.solve_into(&observations, &rig, &mapped, frame as u64, &mut estimate) {
                initial = Some(estimate.pose.reference_from_rig);
                joint = initial;
                if estimate.inlier_tags >= 2 || estimate.ambiguity < 0.25 {
                    tag_pose = Some(estimate.pose.reference_from_rig);
                }
                // One tag seen nearly head-on fits two poses about equally:
                // both become starting guesses, and the motion so far
                // breaks the tie (below).
                if visible_count == 1
                    && estimate.ambiguity > 0.25
                    && let Some(s) = sightings.iter().find(|s| tags.contains_key(&s.id))
                    && let Some(&(reference_from_tag, _)) = tags.get(&s.id)
                    && let Some(sol) = solve_square_pnp(&s.corners, side, &calibration, refine)
                {
                    let to_reference = |c: eidos_calibration::PoseCandidate| {
                        se3_compose(reference_from_tag, se3_inverse(c.camera_from_object))
                    };
                    alternates.push(("tag_a", to_reference(sol.best)));
                    if let Some(alt) = sol.alternative {
                        alternates.push(("tag_b", to_reference(alt)));
                    }
                }
                if predicted.is_none() {
                    source = "tags (relocalized)";
                }
            }
        }
        if tags.is_empty() {
            // Bootstrap: the first clear tag is the reference frame.
            if let Some(s) = sightings
                .iter()
                .filter(|s| side_px(&s.corners) >= 30.0)
                .max_by(|a, b| side_px(&a.corners).total_cmp(&side_px(&b.corners)))
                && let Some(sol) = solve_square_pnp(&s.corners, side, &calibration, refine)
                && sol.ambiguity < 0.5
            {
                tags.insert(s.id, (se3_identity(), frame));
                reference_tag = s.id;
                initial = Some(se3_inverse(sol.best.camera_from_object));
                bootstrap_pose = initial;
                source = "bootstrap";
            }
        }
        if initial.is_none() && map_desc.len() >= 50 {
            let t_reloc = Instant::now();
            good.detect_frame(&current, &mut detected)?;
            detected_frame = Some(frame);
            reloc_corners.clone_from(&detected);
            brief.compute(
                GreyImage::from_frame(&current)?,
                &mut reloc_corners,
                &mut reloc_desc,
            )?;
            if !reloc_desc.is_empty() {
                matcher.knn_match_hamming(&reloc_desc, &map_desc, 2, &mut knn)?;
                ratio_test(&knn, 0.8, &mut good_matches);
                let (mut object, mut image, mut owner) = (Vec::new(), Vec::new(), Vec::new());
                for m in &good_matches {
                    let point = desc_point[m.train_index as usize];
                    if !points[point].valid {
                        continue;
                    }
                    let kp = reloc_corners[m.query_index as usize];
                    object.push(points[point].p);
                    image.push(PixelCoordinate {
                        u: f64::from(kp.x),
                        v: f64::from(kp.y),
                    });
                    owner.push(point);
                }
                if object.len() >= 10
                    && let Ok(found) = solve_pnp_ransac(
                        &object,
                        &image,
                        &calibration,
                        PnpRansacConfig {
                            threshold_px: 6.0,
                            max_iterations: 400,
                            ..PnpRansacConfig::default()
                        },
                    )
                    && found.inliers.len() >= 12
                    && found.rms_px < 3.5
                {
                    initial = Some(se3_inverse(found.camera_from_object));
                    reloc_pose = initial;
                    source = "features (relocalized)";
                    relocalized += 1;
                    // The inliers become tracks of their points again.
                    for &i in &found.inliers {
                        tracks.push(Track {
                            obs: vec![Obs::new(frame, image[i])],
                            point: Some(owner[i]),
                            alive: true,
                        });
                    }
                }
            }
            stages.add(frame, "relocalize", t_reloc);
        }
        // Tags back after a stretch without them close a loop, before this
        // frame's pose is solved: the
        // keyframes since the last tag view are corrected (Sim(3), scale
        // free) so the chain ends at the tags' pose, and the poses, points
        // and tags made on the way move with their keyframes.
        // The tags' pose for the loop: an unambiguous one, else the
        // candidate of an ambiguous single tag nearest the prediction.
        let closing = tag_pose.or_else(|| {
            let prediction = predicted?;
            alternates.iter().map(|a| a.1).min_by(|a, b| {
                pose_distance(a, &prediction).total_cmp(&pose_distance(b, &prediction))
            })
        });
        if let (Some(tag_pose), Some(last), Some(reached)) = (closing, last_tag_frame, predicted)
            && visible_count > 0
            && frame - last > LOOP_GAP
            && let Some(&anchor) = poses.get(&last)
        {
            let mut nodes = vec![last];
            nodes.extend(
                keyframes
                    .iter()
                    .copied()
                    .filter(|&k| k > last && k < frame && poses.contains_key(&k)),
            );
            nodes.push(frame);
            // The closing frame enters the chain where the motion put it,
            // before the tags pull it anywhere.
            let mut old: Vec<Se3Transform> =
                nodes[..nodes.len() - 1].iter().map(|f| poses[f]).collect();
            old.push(reached);
            let miss = pose_distance(&reached, &tag_pose);
            if nodes.len() >= 3 && miss > 0.03 {
                // Each step of the chain is held by its measured motion,
                // looser over longer gaps. Where the pose snapped (a
                // re-acquisition, not motion), the step is the motion the
                // camera was making: the snap is the drift showing, and it
                // is spread back over the stretch it built up in.
                let mut graph = Sim3PoseGraph::new();
                let mut choice = None;
                for p in &old {
                    graph.add_node(sim3_from_se3(*p));
                }
                let mut ok = graph.set_fixed(Sim3NodeId(0), true).is_ok();
                let mut previous_step: Option<Se3Transform> = None;
                for k in 0..old.len() - 1 {
                    let measured = se3_compose(se3_inverse(old[k]), old[k + 1]);
                    let gap = (nodes[k + 1] - nodes[k]).max(1) as f64;
                    let t = measured.translation;
                    let moved = (t.x * t.x + t.y * t.y + t.z * t.z).sqrt();
                    let snap = moved > 0.1 + 0.05 * gap;
                    let step = if snap {
                        previous_step.unwrap_or_else(se3_identity)
                    } else {
                        measured
                    };
                    if !snap {
                        previous_step = Some(measured);
                    }
                    let f = if snap { 3.0 } else { 1.0 } * (gap / 5.0).max(1.0).sqrt();
                    ok &= graph
                        .add_constraint(
                            Sim3NodeId(k),
                            Sim3NodeId(k + 1),
                            Sim3Constraint::isotropic(
                                sim3_from_se3(step),
                                0.01 * f,
                                0.005 * f,
                                0.01 * f,
                            ),
                            RobustLoss::L2,
                        )
                        .is_ok();
                }
                // The closing edge may be wrong (an ambiguous tag view): a
                // mixture of its own Gaussian and a broad null, chosen by
                // max-mixture so a wrong edge stops pulling the chain.
                ok &= graph
                    .add_mixture_constraint(
                        Sim3NodeId(0),
                        Sim3NodeId(old.len() - 1),
                        Sim3Constraint::isotropic(
                            sim3_from_se3(se3_compose(se3_inverse(anchor), tag_pose)),
                            0.02,
                            0.01,
                            0.05,
                        ),
                        RobustLoss::L2,
                        1e-4,
                        0.5,
                    )
                    .is_ok();
                if ok {
                    choice = graph
                        .optimize_max_mixture(&Sim3Config::default(), 10)
                        .first()
                        .copied();
                }
                let fix = ok.then(|| LoopFix {
                    poses: graph
                        .nodes()
                        .iter()
                        .map(|n| Se3Transform {
                            rotation: n.rotation,
                            translation: n.translation,
                        })
                        .collect(),
                    scales: graph.nodes().iter().map(|n| n.scale).collect(),
                });
                // A correction that did not converge to finite poses is dropped.
                let finite = |p: &Se3Transform| {
                    let t = p.translation;
                    t.x.is_finite() && t.y.is_finite() && t.z.is_finite()
                };
                let fix = fix.filter(|f| {
                    f.poses.iter().all(finite) && f.scales.iter().all(|s| s.is_finite() && *s > 0.0)
                });
                // The loop is closed once, whether or not this frame then solves.
                last_tag_frame = Some(frame);
                if let Some(c) = choice {
                    loop_edges.push((last, frame, c.accepted, c.probability));
                }
                if let Some(fix) = fix {
                    // The keyframe each frame hangs from.
                    let node_of = |f: usize| nodes.iter().rposition(|&n| n <= f).unwrap_or(0);
                    let moved = |k: usize, world: Point3| -> Point3 {
                        let local = apply(&se3_inverse(old[k]), world);
                        let s = fix.scales[k];
                        apply(
                            &fix.poses[k],
                            Point3 {
                                x: s * local.x,
                                y: s * local.y,
                                z: s * local.z,
                            },
                        )
                    };
                    for (&f, p) in poses.range_mut(last..=frame) {
                        let k = node_of(f);
                        let relative = se3_compose(se3_inverse(old[k]), *p);
                        let s = fix.scales[k];
                        let t = relative.translation;
                        *p = se3_compose(
                            fix.poses[k],
                            Se3Transform {
                                rotation: relative.rotation,
                                translation: Translation3 {
                                    x: s * t.x,
                                    y: s * t.y,
                                    z: s * t.z,
                                },
                            },
                        );
                    }
                    for point in points
                        .iter_mut()
                        .filter(|p| p.created > last && p.created <= frame)
                    {
                        point.p = moved(node_of(point.created), point.p);
                    }
                    for (tag, placed) in tags.values_mut() {
                        if *placed > last && *placed <= frame {
                            let k = node_of(*placed);
                            let relative = se3_compose(se3_inverse(old[k]), *tag);
                            let s = fix.scales[k];
                            let t = relative.translation;
                            *tag = se3_compose(
                                fix.poses[k],
                                Se3Transform {
                                    rotation: relative.rotation,
                                    translation: Translation3 {
                                        x: s * t.x,
                                        y: s * t.y,
                                        z: s * t.z,
                                    },
                                },
                            );
                        }
                    }
                    loop_closures.push((last, frame, miss));
                    // The motion's guess for this frame moves with the loop.
                    predicted = fix.poses.last().copied();
                }
            }
        }
        let mut solved = None;
        let mut why: (&'static str, f64, usize) = ("no starting pose", 0.0, 0);
        let mut frame_sigma = PoseSigma {
            position_m: [1.0; 3],
            rotation_deg: [90.0; 3],
        };
        // The committed pose's hypotheses for the viewer, and the alternate
        // that took over this frame, if any.
        let mut frame_hyps: Vec<HypRecord> = Vec::new();
        let mut frame_chosen = 0usize;
        let mut frame_why = String::new();
        if let Some(initial) = initial {
            // Correspondences: mapped tag corners and tracked points.
            let mut object = Vec::new();
            let mut image = Vec::new();
            let mut owners: Vec<Option<usize>> = Vec::new();
            for s in &sightings {
                if let Some((reference_from_tag, _)) = tags.get(&s.id) {
                    for (corner, pixel) in square_object_corners(side).iter().zip(&s.corners) {
                        object.push(apply(reference_from_tag, *corner));
                        image.push(*pixel);
                        owners.push(None);
                    }
                }
            }
            let tag_points = object.len();
            for (i, t) in tracks.iter().enumerate() {
                if !t.alive || t.obs.last().map(|o| o.frame as usize) != Some(frame) {
                    continue;
                }
                if let Some(p) = t.point {
                    object.push(points[p].p);
                    image.push(t.obs.last().expect("observed").px());
                    owners.push(Some(i));
                }
            }
            why = ("too few correspondences", 0.0, object.len());
            // Enough to solve: one tag's four corners, or six points.
            let enough = |n: usize, tag_points: usize| n >= 6 || (tag_points >= 4 && n >= 4);
            if enough(object.len(), tag_points) {
                // From each starting guess (the tags' or the predicted pose,
                // and the last pose), refine on everything, keep what lies
                // within 12 px, refine, keep what lies within 4 px, refine.
                // Tag corners are always kept. The guess that keeps the most
                // points (then the smaller error) wins; only its rejects lose
                // their 3D point. The other guesses are kept as alternates.
                let problem = PoseProblem {
                    object: &object,
                    image: &image,
                    tag_points,
                    camera,
                    calibration: &calibration,
                    refine,
                    area_px: (args.width * args.height) as f64,
                };
                // The most points kept wins; then the error plus 5 px per
                // metre away from the prediction, which decides between the
                // near-equal fits of an ambiguous view.
                let score = |pose: &Se3Transform, rms_px: f64, keep: &[bool]| {
                    let motion = predicted.map_or(0.0, |p| 5.0 * pose_distance(pose, &p));
                    (keep.iter().filter(|&&x| x).count(), -(rms_px + motion))
                };
                let initial_label = if reloc_pose.is_some() {
                    "reloc"
                } else if bootstrap_pose.is_some() {
                    "tag_a"
                } else if joint.is_some() {
                    "joint"
                } else {
                    "prediction"
                };
                let starts: Vec<(&'static str, Se3Transform)> = [
                    Some((initial_label, initial)),
                    last_pose.map(|p| ("last", p)),
                    predicted.map(|p| ("prediction", p)),
                ]
                .into_iter()
                .flatten()
                .chain(alternates.iter().copied())
                .collect();
                let mut raw: Vec<(&'static str, Se3Transform, f64, Vec<bool>)> = Vec::new();
                let mut best_index: Option<usize> = None;
                let mut tried: Vec<Se3Transform> = Vec::new();
                for (label, start) in starts {
                    // A start equal to an earlier one refines to the same
                    // pose, which the earlier one already offers.
                    if tried.contains(&start) {
                        continue;
                    }
                    tried.push(start);
                    let Some((pose, rms_px, keep)) = refine_start(&problem, start, &mut gate)
                    else {
                        continue;
                    };
                    // Only acceptable fits compete: a closer pose that fits
                    // badly must not beat a good fit.
                    if rms_px < 4.0
                        && best_index.is_none_or(|b: usize| {
                            score(&pose, rms_px, &keep) > score(&raw[b].1, raw[b].2, &raw[b].3)
                        })
                    {
                        best_index = Some(raw.len());
                    }
                    raw.push((label, pose, rms_px, keep));
                }
                // The frame's model comes from the committed pose's residuals.
                let model =
                    best_index.map_or(FrameModel::default(), |b| frame_model(&problem, &raw[b].1));
                let cands: Vec<FrameCand> = raw
                    .into_iter()
                    .map(|(label, pose, rms_px, keep)| {
                        let (loglik, parts) = candidate_loglik(&problem, &model, predicted, &pose);
                        FrameCand {
                            label,
                            pose,
                            rms_px,
                            keep,
                            loglik,
                            parts,
                        }
                    })
                    .collect();
                why = (
                    "error too large",
                    best_index.map_or(f64::INFINITY, |b| cands[b].rms_px),
                    object.len(),
                );
                if let Some(bi) = best_index {
                    let (pose, rms, keep) = (cands[bi].pose, cands[bi].rms_px, &cands[bi].keep);
                    for (n, owner) in owners.iter().enumerate() {
                        if !keep[n]
                            && let Some(track) = owner
                        {
                            tracks[*track].point = None;
                        }
                    }
                    let used_points = owners
                        .iter()
                        .zip(keep)
                        .filter(|(o, k)| o.is_some() && **k)
                        .count();
                    frame_sigma = solution_of(&problem, pose, rms, keep)
                        .sigma
                        .unwrap_or(UNKNOWN_SIGMA);
                    if rms < 4.0 {
                        solved = Some((pose, rms, used_points));
                    }
                }
                // Shadow alternates: the committed pose's rivals, carried and
                // re-scored with this frame's evidence. Each accumulates its
                // log-likelihood lead over the committed pose.
                let main_ll = best_index.map(|bi| cands[bi].loglik);
                let mut frame_inc: Vec<serde_json::Value> = Vec::new();
                // Carried alternates are re-scored every frame; their lead only
                // grows on frames with a committed pose to compare against.
                let mut carried: Vec<Alternate> = Vec::new();
                for mut a in std::mem::take(&mut alternates_carried) {
                    let Some((p, rms, keep)) = refine_start(&problem, a.pose, &mut gate) else {
                        continue;
                    };
                    if rms >= 4.0 {
                        continue;
                    }
                    if let Some(main_ll) = main_ll {
                        let (ll, _) = candidate_loglik(&problem, &model, predicted, &p);
                        let increment = (ll - main_ll).clamp(-LEAD_CAP, LEAD_CAP);
                        frame_inc
                            .push(serde_json::json!({"source": a.source, "increment": increment}));
                        a.lead += increment;
                        a.frames += 1;
                    }
                    a.pose = p;
                    // The covariance is read only by a takeover this frame,
                    // and a takeover needs the lead and frames checked here.
                    a.solution = if a.lead >= COMMIT_RATIO.ln() && a.frames >= SWITCH_FRAMES {
                        solution_of(&problem, p, rms, &keep)
                    } else {
                        kept_solution(&problem, rms, &keep)
                    };
                    if a.lead >= -PRUNE_RATIO.ln() {
                        carried.push(a);
                    }
                }
                if let Some(bi) = best_index {
                    let main = &cands[bi];
                    let (main_pose, main_ll) = (main.pose, main.loglik);
                    for (i, c) in cands.iter().enumerate() {
                        if i == bi
                            || c.rms_px >= 4.0
                            || pose_distance(&c.pose, &main_pose) < MERGE_DISTANCE
                            || carried
                                .iter()
                                .any(|a| pose_distance(&a.pose, &c.pose) < MERGE_DISTANCE)
                        {
                            continue;
                        }
                        let sol = kept_solution(&problem, c.rms_px, &c.keep);
                        carried.push(Alternate {
                            pose: c.pose,
                            source: c.label,
                            lead: (c.loglik - main_ll).clamp(-LEAD_CAP, LEAD_CAP),
                            frames: 1,
                            solution: sol,
                        });
                    }
                    carried.sort_by(|a, b| b.lead.total_cmp(&a.lead));
                    carried.truncate(MAX_ALTERNATES);
                    // The committed pose first, then the alternates.
                    let main_kept = (tag_points..cands[bi].keep.len())
                        .filter(|&n| cands[bi].keep[n])
                        .count();
                    let mut leads = vec![0.0];
                    let mut records = vec![HypRecord {
                        pose: main_pose,
                        weight: 0.0,
                        rms_px: cands[bi].rms_px,
                        kept: main_kept,
                        source: cands[bi].label,
                    }];
                    for a in &carried {
                        leads.push(a.lead);
                        records.push(HypRecord {
                            pose: a.pose,
                            weight: 0.0,
                            rms_px: a.solution.rms_px,
                            kept: a.solution.kept,
                            source: a.source,
                        });
                    }
                    let top = leads.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                    let total: f64 = leads.iter().map(|l| (l - top).exp()).sum();
                    for (r, l) in records.iter_mut().zip(&leads) {
                        r.weight = (l - top).exp() / total;
                    }
                    if records.len() >= 2 {
                        frame_hyps = records;
                        let mapped_in_view = sightings.iter().any(|s| tags.contains_key(&s.id));
                        if mapped_in_view {
                            frame_why = "tags in view: committed pose kept".to_string();
                        } else if let Some(a) =
                            carried.iter().max_by(|x, y| x.lead.total_cmp(&y.lead))
                        {
                            frame_why = if same_pose(&a.pose, &cands[bi].pose) {
                                "agrees with committed pose".to_string()
                            } else if a.lead > 0.0 {
                                format!(
                                    "{} {} likelier over {} frames; {}",
                                    a.source,
                                    odds_text(a.lead),
                                    a.frames,
                                    motion_text(&a.pose, predicted)
                                )
                            } else {
                                format!(
                                    "{} rejected: {:.1} px vs {:.1} px",
                                    a.source, a.solution.rms_px, cands[bi].rms_px
                                )
                            };
                        }
                    }
                }
                if evidence_ranges
                    .iter()
                    .any(|&(a, b)| (a..=b).contains(&frame))
                {
                    evidence.push(serde_json::json!({
                        "frame": frame,
                        "model": {"inlier": model.inlier, "scale_px": model.scale_px},
                        "committed": best_index,
                        "candidates": cands.iter().map(|c| serde_json::json!({
                            "source": c.label,
                            "rms_px": c.rms_px,
                            "kept": c.keep[tag_points..].iter().filter(|&&k| k).count(),
                            "tags_loglik": c.parts[0],
                            "tracks_loglik": c.parts[1],
                            "motion_loglik": c.parts[2],
                            "loglik": c.loglik,
                            "position": [c.pose.translation.x, c.pose.translation.y, c.pose.translation.z],
                        })).collect::<Vec<_>>(),
                        "increments": frame_inc,
                        "alternates": carried.iter().map(|a| serde_json::json!({
                            "source": a.source,
                            "lead": a.lead,
                            "frames": a.frames,
                            "rms_px": a.solution.rms_px,
                        })).collect::<Vec<_>>(),
                    }));
                }
                alternates_carried = carried;
            }
        }
        stages.add(frame, "pose solve", t_pose);
        let t_map = Instant::now();
        let tags_in_view: Vec<u32> = sightings
            .iter()
            .filter(|s| tags.contains_key(&s.id))
            .map(|s| s.id)
            .collect();
        // A pose far from the prediction on weak evidence (at most one tag
        // and few points) is held back, and the camera coasts, unless the
        // next frames confirm it.
        if let (Some(prediction), Some((pose, _, used_points))) = (predicted, solved)
            && tags_in_view.len() <= 1
            && used_points < 15
        {
            let jump = pose_distance(&pose, &prediction);
            if jump > 0.3 && doubted < 2 {
                doubted += 1;
                solved = None;
                why = ("jump not confirmed", jump, used_points);
            } else if jump <= 0.3 {
                doubted = 0;
            }
        } else if solved.is_some() {
            doubted = 0;
        }
        // An alternate that has led by COMMIT_RATIO for SWITCH_FRAMES frames
        // takes over: its own trail re-anchors the frames it was carried
        // through, and the switch is logged in `why`.
        if let Some(w) = alternates_carried
            .iter()
            .enumerate()
            .filter(|(_, a)| {
                ALTERNATE_TAKEOVER
                    && last_mapped_view.is_none_or(|f| frame - f > TAKEOVER_TAG_GAP)
                    && solved.is_none()
                    && a.lead >= COMMIT_RATIO.ln()
                    && a.frames >= SWITCH_FRAMES
                    && a.solution.sigma.is_some()
            })
            .max_by(|x, y| x.1.lead.total_cmp(&y.1.lead))
            .map(|(i, _)| i)
        {
            let a = alternates_carried[w].clone();
            solved = Some((a.pose, a.solution.rms_px, a.solution.kept));
            frame_sigma = a.solution.sigma.unwrap_or(UNKNOWN_SIGMA);
            frame_chosen = 1 + w;
            frame_why = format!(
                "switch to {}: {} likelier over {} frames; {}",
                a.source,
                odds_text(a.lead),
                a.frames,
                motion_text(&a.pose, predicted)
            );
            alternates_carried.clear();
        }
        if !tags_in_view.is_empty() {
            last_mapped_view = Some(frame);
        }
        if solved.is_none() {
            *failures.entry(why.0).or_default() += 1;
        }
        if let Some((pose, rms, used_points)) = solved {
            poses.insert(frame, pose);
            sigma_of.insert(frame, frame_sigma);
            if !tags_in_view.is_empty() {
                last_tag_frame = Some(frame);
            }
            if source == "predicted" {
                source = match (tags_in_view.is_empty(), used_points) {
                    (false, 0) => "tags",
                    (false, _) => "tags and features",
                    (true, _) => "features only",
                };
            }
            live.push(LivePose {
                frame,
                pose,
                tags: tags_in_view.clone(),
                points: used_points,
                rms_px: rms,
                source,
                sigma: frame_sigma,
                hyps: frame_hyps.clone(),
                chosen: frame_chosen,
                why: frame_why.clone(),
            });

            // New tags: placed from six posed sightings at once. Each
            // sighting's camera is one camera of a "rig" whose frame is the
            // reference frame, and the tag is the one known tag at the
            // identity: the solved rig pose is the tag's pose seen from the
            // reference frame (`tag_from_reference`), fitted to every
            // sighting together with RANSAC over them.
            for s in &sightings {
                if tags.contains_key(&s.id) || side_px(&s.corners) < 20.0 {
                    continue;
                }
                let seen = pending.entry(s.id).or_default();
                if seen
                    .last()
                    .is_some_and(|(p, _)| distance(p.translation, pose.translation) < 0.02)
                {
                    continue;
                }
                seen.push((pose, s.corners));
                if seen.len() < 6 {
                    continue;
                }
                let cameras: Vec<RigCamera> = seen
                    .iter()
                    .map(|(reference_from_camera, _)| {
                        RigCamera::new(calibration, se3_inverse(*reference_from_camera))
                    })
                    .collect();
                let sighting_rig = Rig::new(cameras);
                let observations: Vec<RigTagObservation> = seen
                    .iter()
                    .enumerate()
                    .map(|(camera, (_, corners))| RigTagObservation {
                        camera,
                        tag: TagCorners {
                            id: s.id,
                            corners: *corners,
                        },
                    })
                    .collect();
                let single = KnownTagPoses::new(vec![KnownTag {
                    id: s.id,
                    side,
                    reference_from_tag: se3_identity(),
                }]);
                let mut fit = RigPoseEstimate::default();
                let mut placer = RigPoseSolver::new(RigPoseConfig {
                    min_inlier_tags: 4,
                    ..RigPoseConfig::default()
                });
                if placer.solve_into(
                    &observations,
                    &sighting_rig,
                    &single,
                    frame as u64,
                    &mut fit,
                ) && fit.rms_px < 2.0
                {
                    tags.insert(s.id, (se3_inverse(fit.pose.reference_from_rig), frame));
                    pending.remove(&s.id);
                } else if seen.len() > 12 {
                    seen.remove(0);
                }
            }

            // New points: tracks seen from two posed frames far enough apart.
            for t in tracks.iter_mut() {
                if !t.alive || t.point.is_some() || t.obs.len() < 6 {
                    continue;
                }
                let last = *t.obs.last().expect("observed");
                let (f1, p1) = (last.frame as usize, last.px());
                if f1 != frame {
                    continue;
                }
                let Some((f0, p0)) = t
                    .obs
                    .iter()
                    .map(|o| (o.frame as usize, o.px()))
                    .find(|o| poses.contains_key(&o.0))
                else {
                    continue;
                };
                let (a, b) = (poses[&f0], pose);
                if distance(a.translation, b.translation) < 0.04 {
                    continue;
                }
                let (Some(r0), Some(r1)) = (
                    unproject_pixel(p0, &calibration),
                    unproject_pixel(p1, &calibration),
                ) else {
                    continue;
                };
                let Ok(tri) = triangulate_point(projection(&a), projection(&b), r0, r1) else {
                    continue;
                };
                if tri.mean_reprojection_error > 1.5 / k.fx {
                    continue;
                }
                let point = tri.point;
                let (in_a, in_b) = (apply(&se3_inverse(a), point), apply(&se3_inverse(b), point));
                if in_a.z < 0.15 || in_b.z < 0.15 || in_a.z > 10.0 || in_b.z > 10.0 {
                    continue;
                }
                let dir = |c: &Se3Transform| {
                    let (x, y, z) = (
                        point.x - c.translation.x,
                        point.y - c.translation.y,
                        point.z - c.translation.z,
                    );
                    let n = (x * x + y * y + z * z).sqrt();
                    [x / n, y / n, z / n]
                };
                let (da, db) = (dir(&a), dir(&b));
                let cos_parallax = da[0] * db[0] + da[1] * db[1] + da[2] * db[2];
                if cos_parallax > (3.0f64).to_radians().cos() {
                    continue;
                }
                let confident =
                    cos_parallax <= (5.0f64).to_radians().cos() && in_a.z <= 6.0 && in_b.z <= 6.0;
                let (x, y) = (p1.u as usize, p1.v as usize);
                points.push(MapPoint {
                    p: point,
                    created: frame,
                    grey: pixels[y.min(args.height - 1) * args.width + x.min(args.width - 1)],
                    valid: true,
                    confident,
                });
                t.point = Some(points.len() - 1);
                pending_desc.push(KeyPoint {
                    x: p1.u as f32,
                    y: p1.v as f32,
                    size: 31.0,
                    angle: -1.0,
                    response: 0.0,
                    octave: 0,
                    class_id: (points.len() - 1) as i32,
                });
            }
            if !pending_desc.is_empty() {
                brief.compute(
                    GreyImage::from_frame(&current)?,
                    &mut pending_desc,
                    &mut described,
                )?;
                for (k, kp) in pending_desc.iter().enumerate() {
                    described.row_bytes(k, &mut row);
                    map_desc.push_bytes(&row)?;
                    desc_point.push(kp.class_id as usize);
                }
                pending_desc.clear();
            }

            stages.add(frame, "map update", t_map);
            // The back end: bundle-adjust the recent keyframes.
            if frame.is_multiple_of(KEYFRAME_EVERY) {
                keyframes.push(frame);
                keyframe_sightings.insert(frame, sightings.clone());
                let ba_tick = Instant::now();
                let window: Vec<usize> = keyframes
                    .iter()
                    .rev()
                    .take(WINDOW_KEYFRAMES)
                    .rev()
                    .copied()
                    .collect();
                if window.len() >= 3 {
                    ba_graph.clear();
                    let graph = &mut ba_graph;
                    let cam = graph.add_camera(GraphCamera::at_body_origin(calibration));
                    ba_poses.clear();
                    for (n, &f) in window.iter().enumerate() {
                        let id = graph.add_pose(poses[&f]);
                        if n == 0 {
                            graph.set_pose_fixed(id, true)?;
                        }
                        ba_poses.push((f, id));
                    }
                    ba_points.clear();
                    ba_points.resize(points.len(), None);
                    for t in tracks.iter() {
                        let Some(p) = t.point else { continue };
                        let seen = t
                            .obs
                            .iter()
                            .filter(|o| ba_pose(&ba_poses, o.frame as usize).is_some())
                            .count();
                        if seen < 2 {
                            continue;
                        }
                        let id = match ba_points[p] {
                            Some(id) => id,
                            None => {
                                let id = graph.add_landmark(points[p].p);
                                ba_points[p] = Some(id);
                                id
                            }
                        };
                        for o in &t.obs {
                            let f = o.frame as usize;
                            let Some(pose) = ba_pose(&ba_poses, f) else {
                                continue;
                            };
                            graph.add_reprojection(
                                pose,
                                cam,
                                id,
                                PixelObservation::isotropic(
                                    Timestamp::from_nanos(f as i64),
                                    o.px(),
                                    1.0,
                                ),
                                RobustLoss::Huber { delta: 2.0 },
                            )?;
                        }
                    }
                    // The tags' corners, seen from every keyframe of the window,
                    // all fixed: they hold the window's frame and scale, and the
                    // map optimization below refines them.
                    let mut tag_corner_ids = HashMap::new();
                    for (&id, (reference_from_tag, _)) in &tags {
                        let mut ids = Vec::with_capacity(4);
                        for c in square_object_corners(side) {
                            let at = apply(reference_from_tag, c);
                            let l = graph.add_landmark(at);
                            // Fixed: the multi-view placement and the map
                            // optimization are the tag's best estimate, and
                            // fixed tags hold the window's scale and frame.
                            graph.set_landmark_fixed(l, true)?;
                            ids.push(l);
                        }
                        tag_corner_ids.insert(id, ids);
                    }
                    for &f in &window {
                        let Some(seen) = keyframe_sightings.get(&f) else {
                            continue;
                        };
                        for s in seen {
                            if let Some(ids) = tag_corner_ids.get(&s.id) {
                                for (px, &l) in s.corners.iter().zip(ids) {
                                    graph.add_reprojection(
                                        ba_pose(&ba_poses, f).expect("window pose"),
                                        cam,
                                        l,
                                        PixelObservation::isotropic(
                                            Timestamp::from_nanos(f as i64),
                                            *px,
                                            1.0,
                                        ),
                                        RobustLoss::Huber { delta: 2.0 },
                                    )?;
                                }
                            }
                        }
                    }
                    stages.add(frame, "BA graph", ba_tick);
                    let solve_tick = Instant::now();
                    solver.solve(
                        graph,
                        &SolverConfig {
                            max_iterations: 8,
                            ..SolverConfig::default()
                        },
                    );
                    stages.add(frame, "BA solve", solve_tick);
                    for &(f, id) in &ba_poses {
                        if let Some(p) = graph.pose(id) {
                            poses.insert(f, p);
                        }
                    }
                    for (p, id) in ba_points.iter().enumerate() {
                        if let Some(v) = id.and_then(|id| graph.landmark(id)) {
                            points[p].p = v;
                        }
                    }
                    // Cull what the adjustment left behind a camera of the
                    // window or more than 8 px off one of its sightings there;
                    // anything more than 2 px off is no longer shown.
                    for t in tracks.iter_mut() {
                        let Some(p) = t.point else { continue };
                        if ba_points[p].is_none() {
                            continue;
                        }
                        let point = points[p].p;
                        let worst = t
                            .obs
                            .iter()
                            .filter(|o| ba_pose(&ba_poses, o.frame as usize).is_some())
                            .map(|o| {
                                let (f, px) = (o.frame as usize, o.px());
                                let in_camera = apply(&se3_inverse(poses[&f]), point);
                                if in_camera.z <= 0.15 {
                                    return f64::INFINITY;
                                }
                                camera.project(in_camera).map_or(f64::INFINITY, |q| {
                                    ((q.u - px.u).powi(2) + (q.v - px.v).powi(2)).sqrt()
                                })
                            })
                            .fold(0.0, f64::max);
                        if worst >= 2.0 {
                            points[p].confident = false;
                        }
                        if worst >= 8.0 {
                            points[p].valid = false;
                            t.point = None;
                        }
                    }
                    if let Some(last) = live.last_mut() {
                        last.pose = poses[&frame];
                    }
                }
                ba_ms.push(ba_tick.elapsed().as_secs_f64() * 1e3);
                stages.add(frame, "window BA", ba_tick);
            }
        }

        // Map optimization: when a tag was just placed, and every 150
        // frames, the whole tag map is bundle-adjusted over the keyframes so
        // far (thinned to 150), every tag a rigid square (`calibrate_rig`,
        // as offline), the reference tag fixed. A running system does this
        // on a second thread; here it runs inline and its time is reported.
        let placed_now = tags.values().any(|&(_, placed)| placed == frame);
        if !tags.is_empty() && keyframes.len() >= 10 && (placed_now || frame.is_multiple_of(150)) {
            let map_tick = Instant::now();
            let ids: Vec<u32> = tags.keys().copied().collect();
            let targets: Vec<RigTarget> = ids
                .iter()
                .map(|&id| {
                    if id == reference_tag {
                        RigTarget::Known(se3_identity())
                    } else {
                        RigTarget::Static
                    }
                })
                .collect();
            let object: Vec<Point3> = square_object_corners(side).to_vec();
            let stride = (keyframes.len() / 150).max(1);
            let mut views = Vec::new();
            for (n, &f) in keyframes.iter().enumerate() {
                if n % stride != 0 {
                    continue;
                }
                for s in keyframe_sightings.get(&f).into_iter().flatten() {
                    if let Ok(target) = ids.binary_search(&s.id) {
                        views.push(RigTargetView {
                            frame: f,
                            camera: 0,
                            target,
                            object: object.clone(),
                            image: s.corners.to_vec(),
                        });
                    }
                }
            }
            stages.add(frame, "map views", map_tick);
            if let Ok(fit) = calibrate_rig(
                &[calibration],
                &targets,
                &views,
                RigCalibrationConfig {
                    loss: RobustLoss::Huber { delta: 1.5 },
                    max_iterations: 50,
                    outlier_threshold_px: 3.0,
                    ..RigCalibrationConfig::default()
                },
            ) {
                // A tag the optimization moves far from its current pose had
                // too few sightings to pin it: it keeps its pose, and the
                // keyframe poses are left alone, until more sightings come.
                let consistent = fit.static_targets.iter().all(|target| {
                    tags.get(&ids[target.target]).is_some_and(|(current, _)| {
                        distance(
                            current.translation,
                            target.reference_from_target.translation,
                        ) < 0.15
                    })
                });
                for target in &fit.static_targets {
                    if let Some(entry) = tags.get_mut(&ids[target.target])
                        && distance(
                            entry.0.translation,
                            target.reference_from_target.translation,
                        ) < 0.15
                    {
                        entry.0 = target.reference_from_target;
                    }
                }
                if consistent {
                    for frame_pose in &fit.frame_poses {
                        poses.insert(frame_pose.frame, frame_pose.reference_from_rig);
                    }
                }
                map_runs.push((frame, map_tick.elapsed().as_secs_f64() * 1e3, fit.rms));
                stages.add(frame, "map optimize", map_tick);
            }
        }

        if frame.is_multiple_of(10) {
            prune_tracks(&mut tracks, frame);
        }
        // Top up the tracks where the image has few.
        taken.clear();
        taken.extend(
            tracks
                .iter()
                .filter(|t| t.alive)
                .map(|t| t.obs.last().expect("observed").px()),
        );
        let t_new = Instant::now();
        if taken.len() < args.target_tracks {
            if detected_frame == Some(frame) {
                corners_buf.clone_from(&detected);
            } else {
                good.detect_frame(&current, &mut corners_buf)?;
            }
            let spacing = f64::from(MIN_TRACK_SPACING);
            for kp in &corners_buf {
                if taken.len() >= args.target_tracks + 100 {
                    break;
                }
                let p = PixelCoordinate {
                    u: f64::from(kp.x),
                    v: f64::from(kp.y),
                };
                if taken
                    .iter()
                    .all(|q| (q.u - p.u).abs() > spacing || (q.v - p.v).abs() > spacing)
                {
                    taken.push(p);
                    // Eight sightings fit the first frames of a track without
                    // regrowing its list.
                    let mut obs = Vec::with_capacity(8);
                    obs.push(Obs::new(frame, p));
                    tracks.push(Track {
                        obs,
                        point: None,
                        alive: true,
                    });
                }
            }
        }
        stages.add(frame, "new corners", t_new);
        prev = Some(current);
        frame_ms.push(tick.elapsed().as_secs_f64() * 1e3);
        frame += 1;
    }
    let total_s = started.elapsed().as_secs_f64();
    let mut sorted = frame_ms.clone();
    sorted.sort_by(f64::total_cmp);
    let pct = |p: f64| sorted[((sorted.len() as f64 - 1.0) * p) as usize];
    let by_source = |name: &str| live.iter().filter(|l| l.source == name).count();
    eprintln!(
        "live run: {frame} frames in {total_s:.1} s; per frame p50 {:.1} ms p90 {:.1} ms ({}, one core)",
        pct(0.5),
        pct(0.9),
        std::env::consts::ARCH
    );
    eprintln!(
        "posed {} of {frame} frames: tags {}, tags and features {}, features only {}, relocalized on tags {}, on features {} ({relocalized} attempts kept)",
        live.len(),
        by_source("tags"),
        by_source("tags and features"),
        by_source("features only"),
        by_source("tags (relocalized)"),
        by_source("features (relocalized)")
    );
    eprintln!(
        "map: {} tags, {} points shown ({} tracked, {} culled)",
        tags.len(),
        points.iter().filter(|p| p.valid && p.confident).count(),
        points.iter().filter(|p| p.valid).count(),
        points.iter().filter(|p| !p.valid).count()
    );
    eprintln!("failures: {failures:?}");
    eprintln!("stages ({}, one core):", std::env::consts::ARCH);
    stages.report(frame);
    stages.report_heap(frame);
    let map_total: f64 = map_runs.iter().map(|m| m.1).sum();
    eprintln!(
        "map optimizations: {} runs, {:.1} s in total, last rms {:.3} px",
        map_runs.len(),
        map_total / 1e3,
        map_runs.last().map_or(0.0, |m| m.2)
    );

    // Streamed record by record: the whole document is never held as one
    // value tree. Keys are written in the order a sorted object would have.
    let mut out = std::io::BufWriter::new(File::create(&args.out)?);
    out.write_all(b"{")?;
    let mut sep = "";
    let mut field = |out: &mut std::io::BufWriter<File>, key: &str| -> Result<(), BoxError> {
        out.write_all(format!("{sep}\"{key}\":").as_bytes())?;
        sep = ",";
        Ok(())
    };
    field(&mut out, "ba_ms")?;
    serde_json::to_writer(&mut out, &ba_ms)?;
    field(&mut out, "camera")?;
    serde_json::to_writer(
        &mut out,
        &serde_json::json!({
            "fx": k.fx, "fy": k.fy, "cx": k.cx, "cy": k.cy,
            "k": [calibration.distortion.k1, calibration.distortion.k2, calibration.distortion.k3, calibration.distortion.k4],
            "calibration_rms_px": calib_rms,
            "calib_frames": opening_frames,
        }),
    )?;
    field(&mut out, "evidence")?;
    serde_json::to_writer(&mut out, &evidence)?;
    field(&mut out, "frame_ms")?;
    serde_json::to_writer(&mut out, &frame_ms)?;
    field(&mut out, "frames")?;
    serde_json::to_writer(&mut out, &frame)?;
    field(&mut out, "height")?;
    serde_json::to_writer(&mut out, &args.height)?;
    field(&mut out, "live")?;
    out.write_all(b"[")?;
    for (n, l) in live.iter().enumerate() {
        if n > 0 {
            out.write_all(b",")?;
        }
        let mut entry = serde_json::json!({
            "frame": l.frame,
            "rotation": l.pose.rotation.m,
            "position": [l.pose.translation.x, l.pose.translation.y, l.pose.translation.z],
            "tags": l.tags,
            "points": l.points,
            "rms_px": l.rms_px,
            "source": l.source,
            "sigma_pos": l.sigma.position_m,
            "sigma_rot_deg": l.sigma.rotation_deg,
        });
        if l.hyps.len() >= 2 {
            entry["hyps"] = l.hyps.iter().map(|h| serde_json::json!({
                "position": [h.pose.translation.x, h.pose.translation.y, h.pose.translation.z],
                "rotation": h.pose.rotation.m,
                "weight": h.weight,
                "rms_px": h.rms_px,
                "kept": h.kept,
                "source": h.source,
            })).collect::<Vec<_>>().into();
        }
        if !l.why.is_empty() {
            entry["chosen"] = l.chosen.into();
            entry["why"] = l.why.clone().into();
        }
        serde_json::to_writer(&mut out, &entry)?;
    }
    out.write_all(b"]")?;
    field(&mut out, "loop_closures")?;
    serde_json::to_writer(&mut out, &loop_closures)?;
    field(&mut out, "loop_edges")?;
    serde_json::to_writer(
        &mut out,
        &loop_edges
            .iter()
            .map(|&(from, to, accepted, weight)| {
                serde_json::json!({"from": from, "to": to, "accepted": accepted, "weight": weight})
            })
            .collect::<Vec<_>>(),
    )?;
    field(&mut out, "map_runs")?;
    serde_json::to_writer(&mut out, &map_runs)?;
    field(&mut out, "platform")?;
    serde_json::to_writer(&mut out, std::env::consts::ARCH)?;
    field(&mut out, "points")?;
    out.write_all(b"[")?;
    for (n, p) in points.iter().filter(|p| p.valid && p.confident).enumerate() {
        if n > 0 {
            out.write_all(b",")?;
        }
        serde_json::to_writer(
            &mut out,
            &[p.p.x, p.p.y, p.p.z, f64::from(p.grey), p.created as f64],
        )?;
    }
    out.write_all(b"]")?;
    field(&mut out, "refined")?;
    out.write_all(b"[")?;
    for (n, (f, p)) in poses.iter().enumerate() {
        if n > 0 {
            out.write_all(b",")?;
        }
        let sigma = sigma_of.get(f).copied().unwrap_or(PoseSigma {
            position_m: [1.0; 3],
            rotation_deg: [90.0; 3],
        });
        serde_json::to_writer(
            &mut out,
            &serde_json::json!({
                "frame": f,
                "position": [p.translation.x, p.translation.y, p.translation.z],
                "rotation": p.rotation.m,
                "sigma_pos": sigma.position_m,
                "sigma_rot_deg": sigma.rotation_deg,
            }),
        )?;
    }
    out.write_all(b"]")?;
    field(&mut out, "stage_ms")?;
    stages.write_json(&mut out)?;
    field(&mut out, "tag_size")?;
    serde_json::to_writer(&mut out, &side)?;
    field(&mut out, "tags")?;
    out.write_all(b"[")?;
    for (n, (id, (pose, placed))) in tags.iter().enumerate() {
        if n > 0 {
            out.write_all(b",")?;
        }
        serde_json::to_writer(
            &mut out,
            &serde_json::json!({
                "id": id,
                "placed": placed,
                "corners": square_object_corners(side).map(|c| apply(pose, c)).iter().map(|p| [p.x, p.y, p.z]).collect::<Vec<_>>(),
            }),
        )?;
    }
    out.write_all(b"]")?;
    field(&mut out, "width")?;
    serde_json::to_writer(&mut out, &args.width)?;
    out.write_all(b"}")?;
    out.flush()?;
    eprintln!("wrote {}", args.out);
    Ok(())
}
