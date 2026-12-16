//! Replays a recorded video through the live mapper (`eidos-mapping`): the
//! camera is calibrated from the opening frames (or read from a file), then
//! every frame goes through `LiveMapper::process`, and the run's record is
//! written as JSON.
//!
//! ```text
//! live_map_replay RAW[,RAW...] WIDTH HEIGHT --tag-size METRES
//!     [--dict 16h5|36h11] [--lens auto|pinhole|fisheye] [--calib-frames N]
//!     [--frames N] [--intrinsics FILE] [--prior FILE] [--reference LAYOUT.json]
//!     [--out live.json] [--stage-csv STAGES.csv] [--track-csv TRACKS.csv]
//! ```
//!
//! `--stage-csv FILE` writes the stage times per `process` call, in long
//! form: `call,frame,stage,ms`, one row per stage that ran in the call
//! (`frame` is the frame the stage is labelled with: a map step can run for
//! an earlier frame) and a `total` row with the call's time in `process`.
//! `window BA` is the whole window step and overlaps the `BA solve` steps of
//! its run. The output is unchanged.
//!
//! `--track-csv FILE` writes the feature tracks the mapper follows, from the
//! same run as `--out`: `frame,track,u,v,seen`, one row per track sighted in
//! the frame ([`eidos_mapping::FrameOutput::tracked`]), with `track` the
//! track's stable id, `u`/`v` its full-size input pixel and `seen` the frames
//! it has been sighted in so far, this one included.
//!
//! With the `stage-metrics` feature, `--stage-metrics OUT.csv` writes the
//! per-stage hardware counters, allocations and analytic bytes of the run
//! (`docs/stage-metrics.md`): the bench's pyramid (`map.levels`) and each
//! `process` call (`map.process`) with the mapper's stages inside it.
//!
//! `--intrinsics FILE` holds a fixed camera (`fx`, `fy`, `cx`, `cy`, `k`:
//! four distortion terms, as a live output's `camera` object) and skips the
//! self-calibration. `--prior FILE` starts the self-calibration from a prior
//! camera (see `load_prior`). `--reference LAYOUT.json` gives the mapper a known tag
//! layout (see [`load_reference`] for the format), so its output is in the
//! layout's frame. The mapper's behaviour is documented in `eidos-mapping`.
//!
//! Each `live` entry carries `covariance`: the exported 6x6 covariance of its
//! pose, 36 values row-major in the reference frame (the layout's frame, or
//! the map's own frame without a layout), the left perturbation
//! `exp([w, v]^) * reference_from_camera` with `w` (radians) first, then `v`
//! (metres). With `--reference` the entry also carries `reference_position`
//! and `reference_rotation`, the pose that covariance belongs to, and
//! `aligned`: whether the map was aligned to the layout then (a frame before
//! that is in the map's own frame); `position` and `rotation` stay in the map's frame.
//!
//! `predicted` lists the coasting frames ([`eidos_mapping::FrameOutput::predicted`]):
//! frames with no committed pose whose solve started from a motion
//! prediction, each with `source` `"predicted"`, the predicted
//! `reference_position` and `reference_rotation` (the reference frame, as a
//! live entry's), `aligned`, and `frames_since_pose`. A prediction is a
//! guess, never a measurement: it has no covariance, and its frame is in no
//! other list. A frame in no list at all is one the mapper could neither
//! pose nor predict.

use eidos_core::{
    BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FrameLease, FramePool, MediaFormat,
    Resolution, packed_layouts,
};
use eidos_frame::BorrowedLuma;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufReader, Read, Write};
use std::time::Instant;

use eidos_aruco::ArucoDictionaryKind;
use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, Point3, Quaternion,
    Se3Transform, rotation_matrix_from_quaternion, square_object_corners,
};
use eidos_detectors::aruco::TrackedTagOutput;
use eidos_mapping::{
    CalibrationConfig, CalibrationStep, CameraSetup, FrameInput, LiveMapper, MapRun, MapperConfig,
    PoseEstimate, StreamedTrajectory, TagCalibrator, TrajectoryRecord,
};

type BoxError = Box<dyn std::error::Error>;

#[cfg(all(feature = "stage-metrics", target_os = "linux"))]
#[global_allocator]
static ALLOC: eidos_benches::stage_metrics::CountingAlloc =
    eidos_benches::stage_metrics::CountingAlloc;

fn main() -> Result<(), BoxError> {
    run(parse()?)
}

struct Args {
    raws: Vec<String>,
    /// CSV of each frame's kept tags and corners (synth studies): frame, id, u0 v0 .. u3 v3.
    tag_log: Option<String>,
    /// Per-call stage times in long CSV form (see the module docs).
    stage_csv: Option<String>,
    /// The followed feature tracks per frame (see the module docs).
    track_csv: Option<String>,
    /// Per-stage hardware metrics (`stage-metrics` feature).
    stage_metrics: Option<String>,
    width: usize,
    height: usize,
    tag_size: f64,
    dictionary: ArucoDictionaryKind,
    /// The self-calibration's lens model; `None` chooses it from the views.
    lens: Option<LensModel>,
    calib_frames: usize,
    /// A fixed camera from a JSON file, instead of calibrating from the tags.
    intrinsics: Option<String>,
    /// A prior for the self-calibration: the JSON of `eidos:camera_calibration`'s
    /// `prior` (see `load_prior`).
    prior: Option<String>,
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
    /// Refine the intrinsics and lens online (the mapper's prototype hook).
    online_calib: bool,
    /// Coarser levels given to the mapper (`--pyramid`). The default `box`
    /// mimics the shipped input: the host's ISP attaches three half-size
    /// levels to every frame (the 2x2 box reduction, rounded; the ISP's own
    /// filter is not known to this repo, so this is the assumed one). `none`
    /// gives the mapper the bare frame, which builds the same levels itself.
    /// `box1` and `bilinear1` give only level 1 (the rest built by the
    /// mapper), `bilinear` a bilinear 2x downscale. Built outside the mapper's
    /// timing.
    pyramid: PyramidSource,
    /// `--pyramid-trust 0`: the mapper checks each level against the 2x2 box
    /// reduction and builds the rest itself at the first mismatch. The default
    /// trusts the levels, as the host's contract does.
    pyramid_trust: bool,
    /// The map work's budget per frame, microseconds (see `MapperConfig::map_budget_us`).
    map_budget_us: Option<u64>,
    /// The chain's per-frame placement step, metres and radians (see
    /// `MapperConfig::placement_step_m`); `None` keeps the mapper's default,
    /// as the Daedalus node does.
    placement_step_m: Option<f64>,
    placement_step_rad: Option<f64>,
    /// Seeds a tiny deterministic image noise (the low bit of one pixel in
    /// 1024 flips per frame), to sample the run-to-run spread of a change.
    noise_seed: Option<u64>,
    /// Frame rate of the timestamps (30 by default).
    fps: f64,
    /// A known tag layout from a JSON file (see [`load_reference`]).
    reference: Option<String>,
    /// Writes the map at the end of the run, in the map file format.
    save_map: Option<String>,
    /// Starts the mapper from a map file (see `LiveMapper::with_map`).
    load_map: Option<String>,
    /// Frames to skip before the run; the run's frame numbers start there.
    skip: usize,
    /// Start a new mapper when the mapper is lost with an empty map (as
    /// `mapping.live_map` does; `LiveMapper::lost_with_empty_map`). The new
    /// mapper numbers its frames from 0 again, so the output's frame keys
    /// after a restart are the new run's.
    restart_lost_empty: bool,
    /// Prints the process's resident memory and the mapper's sizes every this
    /// many frames (0: never), for the memory curve of a long run.
    rss_every: usize,
}

/// Flips the low bit of one pixel in every 1024, at an offset drawn from the
/// seed and the frame, so seeded runs differ by sub-grey-level noise only.
fn flip_low_bits(pixels: &mut [u8], seed: u64, frame: u64) {
    let mut h = seed ^ frame.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^= h >> 33;
    let start = (h % 1024) as usize;
    for p in pixels.iter_mut().skip(start).step_by(1024) {
        *p ^= 1;
    }
}

/// Parses the replay's command line.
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
        lens: Some(LensModel::Fisheye),
        calib_frames: 600,
        intrinsics: None,
        prior: None,
        frames: usize::MAX,
        out: "live_map.json".into(),
        tag_log: None,
        track_csv: None,
        stage_csv: None,
        stage_metrics: None,
        // 11x11 windows and 250 tracks pose as many frames as 21x21 and 350
        // on the test video, as close to the offline path, in half the time.
        lk_window: 11,
        lk_levels: 4,
        target_tracks: 250,
        max_corners: 450,
        tags_until: usize::MAX,
        tags_off: None,
        online_calib: false,
        pyramid: PyramidSource::Box(usize::MAX),
        pyramid_trust: true,
        map_budget_us: None,
        placement_step_m: None,
        placement_step_rad: None,
        noise_seed: None,
        fps: 30.0,
        reference: None,
        save_map: None,
        load_map: None,
        skip: 0,
        restart_lost_empty: false,
        rss_every: 0,
    };
    while let Some(flag) = it.next() {
        let value = it.next().ok_or("flag value")?;
        match flag.as_str() {
            "--tag-size" => args.tag_size = value.parse()?,
            "--frames" => args.frames = value.parse()?,
            "--calib-frames" => args.calib_frames = value.parse()?,
            "--intrinsics" => args.intrinsics = Some(value),
            "--prior" => args.prior = Some(value),
            "--out" => args.out = value,
            "--tag-log" => args.tag_log = Some(value),
            "--stage-csv" => args.stage_csv = Some(value),
            "--track-csv" => args.track_csv = Some(value),
            "--stage-metrics" => {
                if !cfg!(all(feature = "stage-metrics", target_os = "linux")) {
                    return Err("--stage-metrics needs the stage-metrics feature (Linux)".into());
                }
                args.stage_metrics = Some(value);
            }
            "--lk-window" => args.lk_window = value.parse()?,
            "--lk-levels" => args.lk_levels = value.parse()?,
            "--tracks" => args.target_tracks = value.parse()?,
            "--corners" => args.max_corners = value.parse()?,
            "--tags-until" => args.tags_until = value.parse()?,
            "--online-calib" => args.online_calib = value == "1",
            "--map-budget-us" => args.map_budget_us = Some(value.parse()?),
            "--placement-step-m" => args.placement_step_m = Some(value.parse()?),
            "--placement-step-rad" => args.placement_step_rad = Some(value.parse()?),
            "--noise-seed" => args.noise_seed = Some(value.parse()?),
            "--fps" => args.fps = value.parse()?,
            "--save-map" => args.save_map = Some(value),
            "--load-map" => args.load_map = Some(value),
            "--skip" => args.skip = value.parse()?,
            "--restart-lost-empty" => args.restart_lost_empty = value == "1",
            "--rss-every" => args.rss_every = value.parse()?,
            "--reference" => args.reference = Some(value),
            "--pyramid" => {
                args.pyramid = match value.as_str() {
                    "none" => PyramidSource::None,
                    "box" => PyramidSource::Box(usize::MAX),
                    "box1" => PyramidSource::Box(1),
                    "bilinear" => PyramidSource::Bilinear(usize::MAX),
                    "bilinear1" => PyramidSource::Bilinear(1),
                    _ => return Err("--pyramid none|box|box1|bilinear|bilinear1".into()),
                }
            }
            "--pyramid-trust" => args.pyramid_trust = value == "1",
            "--tags-off" => {
                let (a, b) = value.split_once('-').ok_or("--tags-off A-B")?;
                args.tags_off = Some((a.parse()?, b.parse()?));
            }
            "--lens" => {
                args.lens = match value.as_str() {
                    "auto" => None,
                    "pinhole" => Some(LensModel::Pinhole),
                    "fisheye" => Some(LensModel::Fisheye),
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

/// The input files' frames, in order. Each file is opened when it becomes
/// current and dropped once read, so only one read-ahead buffer is live.
struct FrameReader {
    paths: Vec<String>,
    /// The frame size in bytes, the read-ahead buffer's size is twice it.
    size: usize,
    current: usize,
    reader: Option<BufReader<File>>,
}

impl FrameReader {
    fn open(args: &Args) -> Result<Self, BoxError> {
        // Every file must open now, as before; the handles are closed until used.
        for p in &args.raws {
            File::open(p)?;
        }
        Ok(Self {
            paths: args.raws.clone(),
            size: args.width * args.height,
            current: 0,
            reader: None,
        })
    }

    fn next(&mut self, pixels: &mut [u8]) -> bool {
        while self.current < self.paths.len() {
            if self.reader.is_none() {
                match File::open(&self.paths[self.current]) {
                    Ok(f) => self.reader = Some(BufReader::with_capacity(self.size * 2, f)),
                    Err(_) => {
                        self.current += 1;
                        continue;
                    }
                }
            }
            if let Some(reader) = self.reader.as_mut()
                && reader.read_exact(pixels).is_ok()
            {
                return true;
            }
            self.reader = None;
            self.current += 1;
        }
        false
    }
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

/// A prior camera from `path` for the self-calibration, read the way
/// `eidos:camera_calibration`'s `prior` is (the JSON's `prior` object, or the
/// file itself): `fx`, `fy`, `cx`, `cy`, `k1` to `k4`, `p1`, `p2` at `width`
/// x `height` (0: the frame's size), `sigma` (relative focal, default 0.05),
/// `sigma_principal` (of the image size, default 0.02) and
/// `sigma_distortion` (default 0.05). The lens is `--lens`.
fn load_prior(
    path: &str,
    lens: LensModel,
    width: usize,
    height: usize,
) -> Result<eidos_calibration::CameraPrior, BoxError> {
    let json: serde_json::Value =
        serde_json::from_reader(std::io::BufReader::new(File::open(path)?))?;
    let spec = json.get("prior").unwrap_or(&json);
    let number =
        |key: &str, default: f64| spec.get(key).and_then(|v| v.as_f64()).unwrap_or(default);
    let (fx, fy) = (number("fx", 0.0), number("fy", 0.0));
    if !(fx > 0.0 && fy > 0.0) {
        return Err("prior needs fx and fy above 0".into());
    }
    let size = |key: &str, frame: usize| match number(key, 0.0) {
        given if given > 0.0 => given,
        _ => frame as f64,
    };
    let (pw, ph) = (size("width", width), size("height", height));
    let sigma_principal = number("sigma_principal", 0.02);
    let prior = eidos_calibration::CameraPrior {
        calibration: CameraCalibration {
            intrinsics: CameraIntrinsics {
                fx,
                fy,
                cx: number("cx", 0.0),
                cy: number("cy", 0.0),
                skew: 0.0,
            },
            distortion: DistortionCoefficients {
                k1: number("k1", 0.0),
                k2: number("k2", 0.0),
                k3: number("k3", 0.0),
                k4: number("k4", 0.0),
                p1: number("p1", 0.0),
                p2: number("p2", 0.0),
                ..Default::default()
            },
            undistort_iters: 5,
            lens_model: lens,
        },
        focal_sigma: number("sigma", 0.05),
        principal_sigma: [sigma_principal * pw, sigma_principal * ph],
        distortion_sigma: number("sigma_distortion", 0.05),
    };
    if !prior.is_valid() {
        return Err("prior sigmas must be positive".into());
    }
    Ok(prior.resized((pw, ph), (width as f64, height as f64)))
}

/// A known tag layout from `path`, for `--reference`: a JSON array (or an
/// object with a `tags` array) of tags, each
///
/// ```text
/// {"id": 8, "side": 0.1651,
///  "reference_from_tag": {"translation": {"x": 0, "y": 0, "z": 0},
///                         "rotation": {"w": 1, "x": 0, "y": 0, "z": 0}},
///  "placement_covariance": [36 values, optional, row-major]}
/// ```
///
/// This is the daedalus `eidos:known_tag_poses` form: the tag's pose in the
/// reference frame (a point of the tag, in the marker's frame of
/// `square_object_corners`, goes to `reference_from_tag * point`), the side in
/// the reference's length unit, and the rotation as a unit quaternion
/// `(w, x, y, z)`. `placement_covariance` is the left perturbation's 6x6
/// covariance (rotation first); absent means the tag is exact.
fn load_reference(path: &str) -> Result<eidos_calibration::KnownTagPoses, BoxError> {
    let json: serde_json::Value =
        serde_json::from_reader(std::io::BufReader::new(File::open(path)?))?;
    let list = json
        .as_array()
        .or_else(|| json["tags"].as_array())
        .ok_or("layout: a tag array")?;
    let number = |v: &serde_json::Value| v.as_f64().ok_or("layout: a number");
    let mut tags = Vec::with_capacity(list.len());
    for tag in list {
        let pose = &tag["reference_from_tag"];
        let t = &pose["translation"];
        let q = &pose["rotation"];
        let rotation = rotation_matrix_from_quaternion(Quaternion {
            w: number(&q["w"])?,
            x: number(&q["x"])?,
            y: number(&q["y"])?,
            z: number(&q["z"])?,
        });
        let placement = match tag.get("placement_covariance") {
            None => None,
            Some(v) if v.is_null() => None,
            Some(v) => {
                let values = v
                    .as_array()
                    .filter(|a| a.len() == 36)
                    .ok_or("layout: 36 placement values")?;
                let mut c = [[0.0; 6]; 6];
                for (k, value) in values.iter().enumerate() {
                    c[k / 6][k % 6] = number(value)?;
                }
                Some(c)
            }
        };
        tags.push(eidos_calibration::KnownTag {
            id: tag["id"].as_u64().ok_or("layout: id")? as u32,
            side: number(&tag["side"])?,
            reference_from_tag: Se3Transform {
                rotation,
                translation: eidos_calibration::Translation3 {
                    x: number(&t["x"])?,
                    y: number(&t["y"])?,
                    z: number(&t["z"])?,
                },
            },
            placement,
        });
    }
    Ok(eidos_calibration::KnownTagPoses::new(tags))
}

/// Replays the video through the live mapper and writes the JSON record.
fn run(args: Args) -> Result<(), BoxError> {
    let size = args.width * args.height;

    // The camera: fixed from a file, or estimated from the opening frames
    // (replayed below, since the live run starts again from frame 0).
    // The self-calibration kept for refits (with the index of its last opening
    // frame): the live run feeds it the frames after that one, as the node does.
    let mut refiner: Option<(TagCalibrator, usize)> = None;
    let setup = match &args.intrinsics {
        Some(path) => {
            let lens = args
                .lens
                .ok_or("--intrinsics takes --lens pinhole or fisheye")?;
            let calibration = load_intrinsics(path, lens)?;
            let k = calibration.intrinsics;
            eprintln!(
                "fixed intrinsics from {path} ({lens:?}): fx {:.1} fy {:.1} cx {:.1} cy {:.1}",
                k.fx, k.fy, k.cx, k.cy
            );
            CameraSetup::Known(calibration)
        }
        None => {
            let prior = match (&args.prior, args.lens) {
                (Some(path), Some(lens)) => Some(load_prior(path, lens, args.width, args.height)?),
                (Some(_), None) => return Err("--prior takes --lens pinhole or fisheye".into()),
                (None, _) => None,
            };
            if let Some(prior) = prior {
                let k = prior.calibration.intrinsics;
                eprintln!(
                    "prior ({:?}): fx {:.1} fy {:.1} cx {:.1} cy {:.1}, sigma {:.1}% focal, principal {:.1}/{:.1} px, distortion {}",
                    prior.calibration.lens_model,
                    k.fx,
                    k.fy,
                    k.cx,
                    k.cy,
                    100.0 * prior.focal_sigma,
                    prior.principal_sigma[0],
                    prior.principal_sigma[1],
                    prior.distortion_sigma
                );
            }
            let mut calibrator = TagCalibrator::new(CalibrationConfig {
                tag_size_m: args.tag_size,
                dictionary: args.dictionary,
                lens: args.lens,
                width: args.width,
                height: args.height,
                prior,
            });
            let mut reader = FrameReader::open(&args)?;
            let mut pixels = vec![0u8; size];
            // The window closes on the views' diversity; --calib-frames caps it.
            let mut fitted = None;
            let mut last_index = 0;
            for index in 0..args.calib_frames {
                if !reader.next(&mut pixels) {
                    break;
                }
                last_index = index;
                let t_ns = (index as f64 * 1e9 / args.fps).round() as i64;
                calibrator.observe(grey_view(&pixels, args.width, args.height), None, t_ns)?;
                let cap = index + 1 == args.calib_frames;
                if let CalibrationStep::Fitted(fit) = calibrator.step(cap)? {
                    fitted = Some(fit);
                    break;
                }
            }
            let d = calibrator.diversity();
            let fit = match fitted {
                Some(fit) => {
                    refiner = Some((calibrator, last_index));
                    fit
                }
                None => calibrator.finish()?,
            };
            let k = fit.calibration.intrinsics;
            eprintln!(
                "calibrated ({:?}) from {} tag views of the first {} frames ({:.2} s): fx {:.1} fy {:.1} cx {:.1} cy {:.1}, rms {:.3} px, focal sigma {:.2}%, held-out {:.3} px",
                fit.calibration.lens_model,
                fit.views,
                fit.frames,
                d.span_s,
                k.fx,
                k.fy,
                k.cx,
                k.cy,
                fit.rms_px,
                100.0 * fit.quality.focal_sigma,
                fit.quality.held_out_px
            );
            eprintln!(
                "window: {} views, {} cells, scale {:.2}, max tilt {:.0} deg, tilt spread {:.0} deg, roll spread {:.0} deg",
                d.views,
                d.cells,
                d.scale_ratio,
                d.max_tilt_deg,
                d.tilt_spread_deg,
                d.roll_spread_deg
            );
            CameraSetup::Estimated(fit)
        }
    };
    let calibration = setup.calibration();

    // The live run, from the first frame again.
    let mut config = MapperConfig::new(args.tag_size, args.width, args.height);
    config.tracker.dictionary = args.dictionary;
    config.tracker.lk_window = args.lk_window;
    config.tracker.lk_levels = args.lk_levels;
    config.tracker.target_tracks = args.target_tracks;
    config.tracker.max_corners = args.max_corners;
    config.evidence_ranges = parse_ranges(std::env::var("LIVE_EVIDENCE").ok().as_deref());
    config.online_calibration = args.online_calib;
    config.map_budget_us = args.map_budget_us;
    if let Some(step) = args.placement_step_m {
        config.placement_step_m = step;
    }
    if let Some(step) = args.placement_step_rad {
        config.placement_step_rad = step;
    }
    if let Some(path) = &args.reference {
        config.reference = Some(load_reference(path)?);
    }
    let mut mapper = match &args.load_map {
        Some(path) => LiveMapper::with_map(config.clone(), &mut BufReader::new(File::open(path)?))?,
        None => LiveMapper::new(config.clone(), setup.clone()),
    };
    let mut restarts = 0usize;
    let mut reader = FrameReader::open(&args)?;
    let mut pixels = vec![0u8; size];
    let frame_pool: FramePool<()> = FramePool::host(12, BufferSize::new(size.max(1), 0))?;
    let mut previous_frame: Option<FrameLease> = None;
    for _ in 0..args.skip {
        if !reader.next(&mut pixels) {
            return Err("--skip past the end of the input".into());
        }
    }
    let started = Instant::now();
    let mut build_s = 0.0f64;
    let mut frame = args.skip;
    // The posed frames' records wait here until no map step can still edit
    // them (a window step edits the pose of an earlier frame); then they go to
    // the part file that becomes the output's `live` array.
    let mut pending: Vec<PendingLive> = Vec::new();
    let mut live = JsonPart::create(format!("{}.live-part", args.out))?;
    let mut source_counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut frame_ms: Vec<f64> = Vec::new();
    let mut stages = StageHistory::default();
    // The whole trajectory, as a consumer holds it: the mapper streams each
    // newly mapped pose and the corrections of earlier ones.
    let mut trajectory = StreamedTrajectory::default();
    // Each frame's weak candidate (a lone small or ambiguous tag, beside the
    // main track), written as its own array.
    let mut weak = JsonPart::create(format!("{}.weak-part", args.out))?;
    // Each coasting frame's prediction (see the module docs).
    let mut predicted = JsonPart::create(format!("{}.predicted-part", args.out))?;
    // The detector's corners per frame, as CSV when --tag-log is given.
    let mut tag_log = match &args.tag_log {
        Some(path) => Some(std::io::BufWriter::new(File::create(path)?)),
        None => None,
    };
    let mut stage_csv = match &args.stage_csv {
        Some(path) => {
            let mut csv = std::io::BufWriter::new(File::create(path)?);
            writeln!(csv, "call,frame,stage,ms")?;
            Some(csv)
        }
        None => None,
    };
    // Tags are the mapper's own detections, or none (an empty detector output).
    let no_tags = TrackedTagOutput::default();
    let mut track_csv = match &args.track_csv {
        Some(path) => {
            let mut w = std::io::BufWriter::new(File::create(path)?);
            writeln!(w, "frame,track,u,v,seen")?;
            Some((w, BTreeMap::<u32, u32>::new()))
        }
        None => None,
    };
    #[cfg(all(feature = "stage-metrics", target_os = "linux"))]
    if args.stage_metrics.is_some() {
        let counted = eidos_benches::stage_metrics::start()?;
        eprintln!("stage metrics: counting {counted:?}");
    }
    while frame < args.frames && reader.next(&mut pixels) {
        if let Some(seed) = args.noise_seed {
            flip_low_bits(&mut pixels, seed, frame as u64);
        }
        let tags_off = args.tags_off.is_some_and(|(a, b)| (a..=b).contains(&frame));
        let tags = if frame > args.tags_until || tags_off {
            Some(&no_tags)
        } else {
            None
        };
        let levels = match args.pyramid {
            PyramidSource::None => None,
            source => {
                let t = Instant::now();
                eidos_core::stage_probe::enter("map.levels");
                let built = build_levels(source, &pixels, args.width, args.height, args.lk_levels)?;
                eidos_core::stage_probe::leave("map.levels");
                build_s += t.elapsed().as_secs_f64();
                Some(built)
            }
        };
        let views: Vec<BorrowedLuma<'_>> = levels
            .iter()
            .flatten()
            .map(|(data, width, height)| {
                BorrowedLuma::grey(data, *width, *height, *width).expect("grey view")
            })
            .collect();
        let t_ns = (frame as f64 * 1e9 / args.fps).round() as i64;
        // A frame of its own for the borrowed path (the mapper's default),
        // box levels attached to it as a camera stack attaches them; a level
        // that is not a box goes through the copying path, whose check the
        // bench's `--pyramid-trust` selects.
        let current = (!matches!(args.pyramid, PyramidSource::Bilinear(_)))
            .then(|| luma_frame(&pixels, args.width, args.height, frame, &frame_pool));
        let input = match (&current, args.pyramid_trust) {
            (Some(current), trusted) => {
                let input = FrameInput::new(t_ns, current);
                let input = match &previous_frame {
                    Some(previous) => input.with_previous(previous),
                    None => input,
                };
                if views.is_empty() {
                    input
                } else if trusted {
                    input.with_trusted_pyramid(&views)
                } else {
                    input.with_pyramid(&views)
                }
            }
            (None, trusted) => {
                let input = FrameInput::copied(t_ns, grey_view(&pixels, args.width, args.height));
                if trusted {
                    input.with_trusted_pyramid(&views)
                } else {
                    input.with_pyramid(&views)
                }
            }
        };
        let input = match tags {
            Some(detections) => input.with_tags(detections),
            None => input,
        };
        if let Some((calibrator, fitted_index)) = refiner.as_mut()
            && frame > *fitted_index
        {
            let t_ns = (frame as f64 * 1e9 / args.fps).round() as i64;
            calibrator.observe(grey_view(&pixels, args.width, args.height), None, t_ns)?;
            if calibrator.refit_due()
                && let Some(fit) = calibrator.refit()?
            {
                let k = fit.calibration.intrinsics;
                eprintln!(
                    "refit {} at frame {frame}: {} views, fx {:.1} fy {:.1} cx {:.1} cy {:.1}",
                    calibrator.revision(),
                    fit.views,
                    k.fx,
                    k.fy,
                    k.cx,
                    k.cy
                );
                mapper.update_calibration(fit.calibration);
            }
            if calibrator.converged() {
                eprintln!(
                    "converged at frame {frame} (revision {})",
                    calibrator.revision()
                );
                refiner = None;
            }
        }
        eidos_core::stage_probe::enter("map.process");
        let output = mapper.process(input)?;
        eidos_core::stage_probe::leave("map.process");
        #[cfg(all(feature = "stage-metrics", target_os = "linux"))]
        eidos_benches::stage_metrics::frame_done();
        if let Some((w, seen)) = track_csv.as_mut() {
            for t in output.tracked {
                let n = seen.entry(t.id).or_insert(0);
                *n += 1;
                writeln!(w, "{frame},{},{},{},{n}", t.id, t.u, t.v)?;
            }
        }
        if current.is_some() {
            previous_frame = current;
        }
        // The output's frame numbers are the mapper's (a map continues its own;
        // a cold start with --skip numbers from 0), so the records are keyed by it.
        let mapped = output.frame;
        if let Some(log) = tag_log.as_mut() {
            for t in output.observed {
                write!(log, "{mapped},{}", t.id)?;
                for c in &t.corners {
                    write!(log, ",{},{}", c.u, c.v)?;
                }
                writeln!(log)?;
            }
        }
        trajectory.apply(output.trajectory);
        let aligned = output.alignment.aligned;
        let estimate = output.pose.cloned();
        frame_ms.push(output.total_ms);
        if let Some(csv) = stage_csv.as_mut() {
            for ((name, ms), stage_frame) in output.stage_ms.iter().zip(output.stage_frames) {
                writeln!(csv, "{frame},{stage_frame},{name},{ms:.4}")?;
            }
            writeln!(csv, "{frame},{mapped},total,{:.4}", output.total_ms)?;
        }
        for ((name, ms), stage_frame) in output.stage_ms.iter().zip(output.stage_frames) {
            stages.record(*stage_frame, name, *ms);
        }
        for (revised_frame, pose) in output.revised {
            if let Some(p) = pending
                .iter_mut()
                .rev()
                .find(|p| p.record.frame == *revised_frame)
            {
                p.record.pose = *pose;
            }
        }
        if let (Some(record), Some(estimate)) = (output.record, estimate) {
            pending.push(PendingLive {
                record: record.clone(),
                estimate,
                aligned,
            });
        }
        if output.pending_map == 0 {
            flush_live(
                &mut pending,
                &mut live,
                args.reference.is_some(),
                &mut source_counts,
            )?;
        }
        if let Some(w) = output.weak {
            let r = &w.reference_from_camera;
            let mut entry = serde_json::json!({
                "frame": mapped,
                "reference_position": [r.translation.x, r.translation.y, r.translation.z],
                "reference_rotation": r.rotation.m,
                "covariance": w.covariance.iter().flatten().copied().collect::<Vec<f64>>(),
                "sigma_pos": w.sigma.position_m,
                "sigma_rot_deg": w.sigma.rotation_deg,
                "source": w.source,
                "tag": w.tag,
                "side_px": w.side_px,
                "view_deg": w.view_deg,
                "rms_px": w.rms_px,
                "aligned": aligned,
            });
            entry["frame"] = mapped.into();
            weak.push(&entry)?;
        }
        if let Some(p) = &output.predicted {
            let r = &p.reference_from_camera;
            predicted.push(&serde_json::json!({
                "frame": mapped,
                "source": "predicted",
                "reference_position": [r.translation.x, r.translation.y, r.translation.z],
                "reference_rotation": r.rotation.m,
                "aligned": aligned,
                "frames_since_pose": p.frames_since_pose,
            }))?;
        }
        if args.restart_lost_empty && mapper.lost_with_empty_map() {
            restarts += 1;
            eprintln!("frame {frame}: lost with an empty map, starting a new mapper");
            mapper = LiveMapper::new(config.clone(), setup.clone());
        }
        frame += 1;
        if args.rss_every > 0 && frame.is_multiple_of(args.rss_every) {
            let bench_bytes = frame_ms.capacity() * 8
                + stages.ms.iter().map(|m| m.capacity() * 16).sum::<usize>()
                + std::mem::size_of_val(trajectory.poses());
            memory_sample(frame, &mapper, bench_bytes);
        }
    }
    let total_s = started.elapsed().as_secs_f64() - build_s;
    if build_s > 0.0 {
        eprintln!(
            "companion build (CPU, outside the mapper's time): {:.1} ms per frame",
            1e3 * build_s / frame as f64
        );
    }
    if let Some(path) = &args.save_map {
        let mut out = std::io::BufWriter::new(File::create(path)?);
        mapper.save_map(&mut out)?;
        std::io::Write::flush(&mut out)?;
        eprintln!("map saved to {path} at frame {frame}");
    }
    let run = mapper.finish();
    let MapRun {
        ba_ms,
        revised,
        loop_closures,
        loop_edges,
        map_runs,
        online_runs,
        points_tracked,
        points_culled,
        points,
        trajectory: tail,
        tags: map_tags,
        evidence,
        failures,
        relocalized,
        calibration: calibration_info,
        ..
    } = run;
    trajectory.apply(&tail);
    let refined = trajectory.poses();
    for (revised_frame, pose) in &revised {
        if let Some(p) = pending
            .iter_mut()
            .rev()
            .find(|p| p.record.frame == *revised_frame)
        {
            p.record.pose = *pose;
        }
    }
    flush_live(
        &mut pending,
        &mut live,
        args.reference.is_some(),
        &mut source_counts,
    )?;
    let mut sorted = frame_ms.clone();
    sorted.sort_by(f64::total_cmp);
    let pct = |p: f64| sorted[((sorted.len() as f64 - 1.0) * p) as usize];
    let by_source = |name: &str| source_counts.get(name).copied().unwrap_or(0);
    eprintln!(
        "live run: {frame} frames in {total_s:.1} s; per frame p50 {:.1} ms p90 {:.1} ms ({}, one core)",
        pct(0.5),
        pct(0.9),
        std::env::consts::ARCH
    );
    eprintln!(
        "posed {} of {frame} frames: tags {}, tags and features {}, features only {}, relocalized on tags {}, on features {} ({relocalized} attempts kept)",
        live.count,
        by_source("tags"),
        by_source("tags and features"),
        by_source("features only"),
        by_source("tags (relocalized)"),
        by_source("features (relocalized)")
    );
    if restarts > 0 {
        eprintln!("restarts: {restarts} (lost with an empty map)");
    }
    eprintln!(
        "map: {} tags, {} points shown ({} tracked, {} culled)",
        map_tags.len(),
        points.len(),
        points_tracked,
        points_culled
    );
    eprintln!("failures: {failures:?}");
    eprintln!("stages ({}, one core):", std::env::consts::ARCH);
    stages.report(frame);
    stage_table(&stages, frame, &frame_ms);
    let map_total: f64 = map_runs.iter().map(|m| m.1).sum();
    eprintln!(
        "map optimizations: {} runs, {:.1} s in total, last rms {:.3} px",
        map_runs.len(),
        map_total / 1e3,
        map_runs.last().map_or(0.0, |m| m.2)
    );

    // Streamed record by record: the whole document is never held as one
    // value tree. Keys are written in the order a sorted object would have.
    let side = args.tag_size;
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
            "fx": calibration.intrinsics.fx, "fy": calibration.intrinsics.fy,
            "cx": calibration.intrinsics.cx, "cy": calibration.intrinsics.cy,
            "k": [calibration.distortion.k1, calibration.distortion.k2, calibration.distortion.k3, calibration.distortion.k4],
            "calibration_rms_px": calibration_info.rms_px,
            "calib_frames": calibration_info.frames,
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
    live.copy_into(&mut out)?;
    out.write_all(b"]")?;
    field(&mut out, "weak")?;
    out.write_all(b"[")?;
    weak.copy_into(&mut out)?;
    out.write_all(b"]")?;
    field(&mut out, "predicted")?;
    out.write_all(b"[")?;
    predicted.copy_into(&mut out)?;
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
    field(&mut out, "online_runs")?;
    serde_json::to_writer(
        &mut out,
        &online_runs
            .iter()
            .map(|r| {
                let i = r.calibration.intrinsics;
                let d = r.calibration.distortion;
                serde_json::json!({
                    "frame": r.frame, "ms": r.ms, "rms_px": r.rms_px, "views": r.views,
                    "keyframes": r.keyframes,
                    "fx": i.fx, "fy": i.fy, "cx": i.cx, "cy": i.cy,
                    "k": [d.k1, d.k2, d.k3, d.k4], "p": [d.p1, d.p2],
                })
            })
            .collect::<Vec<_>>(),
    )?;
    field(&mut out, "platform")?;
    serde_json::to_writer(&mut out, std::env::consts::ARCH)?;
    field(&mut out, "points")?;
    out.write_all(b"[")?;
    for (n, p) in points.iter().enumerate() {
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
    for (n, p) in refined.iter().enumerate() {
        if n > 0 {
            out.write_all(b",")?;
        }
        serde_json::to_writer(
            &mut out,
            &serde_json::json!({
                "frame": p.frame,
                "position": [p.pose.translation.x, p.pose.translation.y, p.pose.translation.z],
                "rotation": p.pose.rotation.m,
                "sigma_pos": p.sigma.position_m,
                "sigma_rot_deg": p.sigma.rotation_deg,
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
    for (n, t) in map_tags.iter().enumerate() {
        if n > 0 {
            out.write_all(b",")?;
        }
        serde_json::to_writer(
            &mut out,
            &serde_json::json!({
                "id": t.id,
                "placed": t.placed,
                "placement_covariance": t.covariance.iter().flatten().copied().collect::<Vec<f64>>(),
                "corners": square_object_corners(side).map(|c| apply(&t.pose, c)).iter().map(|p| [p.x, p.y, p.z]).collect::<Vec<_>>(),
            }),
        )?;
    }
    out.write_all(b"]")?;
    field(&mut out, "width")?;
    serde_json::to_writer(&mut out, &args.width)?;
    out.write_all(b"}")?;
    out.flush()?;
    if let (Some(mut csv), Some(path)) = (stage_csv, &args.stage_csv) {
        csv.flush()?;
        eprintln!("wrote {path}");
    }
    if let (Some(mut log), Some(path)) = (tag_log, &args.tag_log) {
        log.flush()?;
        eprintln!("wrote {path}");
    }
    #[cfg(all(feature = "stage-metrics", target_os = "linux"))]
    if let Some(path) = &args.stage_metrics {
        let label = format!("live_map_replay {}x{}", args.width, args.height);
        eidos_benches::stage_metrics::write_csv(path, &label)?;
        eprintln!("wrote {path}");
    }
    eprintln!("wrote {}", args.out);
    Ok(())
}

fn apply(t: &Se3Transform, p: Point3) -> Point3 {
    let m = t.rotation.m;
    Point3 {
        x: m[0][0] * p.x + m[0][1] * p.y + m[0][2] * p.z + t.translation.x,
        y: m[1][0] * p.x + m[1][1] * p.y + m[1][2] * p.z + t.translation.y,
        z: m[2][0] * p.x + m[2][1] * p.y + m[2][2] * p.z + t.translation.z,
    }
}

/// The replay's frames are dense: stride equals width.
/// Which coarser levels a replay gives the mapper.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PyramidSource {
    None,
    /// The 2x2 box reduction, as the camera stack's exact companions.
    Box(usize),
    /// A bilinear 2x downscale with 8-bit intermediate rounding (not exact).
    Bilinear(usize),
}

/// The companion levels (owned, tight rows) of one frame, finest first: at
/// most `levels - 1` of them (the tracker's count, the full size included).
fn build_levels(
    source: PyramidSource,
    pixels: &[u8],
    width: usize,
    height: usize,
    levels: u8,
) -> Result<Vec<(Vec<u8>, usize, usize)>, BoxError> {
    let (count, filter) = match source {
        PyramidSource::None => return Ok(Vec::new()),
        PyramidSource::Box(count) => (count, true),
        PyramidSource::Bilinear(count) => (count, false),
    };
    let count = count.min(usize::from(levels).saturating_sub(1));
    let mut out: Vec<(Vec<u8>, usize, usize)> = Vec::with_capacity(count);
    let (mut src, mut w, mut h): (Vec<u8>, usize, usize) =
        (pixels[..width * height].to_vec(), width, height);
    for _ in 0..count {
        let (nw, nh) = (w / 2, h / 2);
        let mut dst = vec![0u8; nw * nh];
        for y in 0..nh {
            let top = &src[2 * y * w..][..w];
            let bottom = &src[(2 * y + 1) * w..][..w];
            let out_row = &mut dst[y * nw..][..nw];
            if filter {
                for (x, o) in out_row.iter_mut().enumerate() {
                    let sum = u32::from(top[2 * x])
                        + u32::from(top[2 * x + 1])
                        + u32::from(bottom[2 * x])
                        + u32::from(bottom[2 * x + 1]);
                    *o = ((sum + 2) / 4) as u8;
                }
            } else {
                for (x, o) in out_row.iter_mut().enumerate() {
                    let a = (u32::from(top[2 * x]) + u32::from(top[2 * x + 1])).div_ceil(2);
                    let b = (u32::from(bottom[2 * x]) + u32::from(bottom[2 * x + 1])).div_ceil(2);
                    *o = (a + b).div_ceil(2) as u8;
                }
            }
        }
        out.push((dst.clone(), nw, nh));
        src = dst;
        w = nw;
        h = nh;
    }
    Ok(out)
}

/// The frame's pixels as a frame of their own, from `pool`.
fn luma_frame(
    pixels: &[u8],
    width: usize,
    height: usize,
    frame: usize,
    pool: &FramePool,
) -> FrameLease {
    let format = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(width as u32, height as u32).expect("frame size"),
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    let layouts = packed_layouts(FourCc::GREY, width as u32, height as u32, None, None)
        .expect("frame layout");
    let mut lease = pool
        .acquire(FrameEntry::new(frame as u64, frame as u64, format, layouts))
        .expect("frame pool acquire");
    {
        let mut planes = lease.write().expect("frame not writable");
        let plane = planes.plane(0).expect("missing plane 0");
        plane.data[..pixels.len()].copy_from_slice(pixels);
    }
    lease
}

fn grey_view(pixels: &[u8], width: usize, height: usize) -> BorrowedLuma<'_> {
    BorrowedLuma::grey(pixels, width, height, width).expect("grey view")
}

/// One posed frame's `live` entry, as the run record writes it.
fn live_entry(
    l: &TrajectoryRecord,
    estimate: &PoseEstimate,
    aligned: bool,
    reference: bool,
) -> serde_json::Value {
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
        "covariance": estimate.covariance.iter().flatten().copied().collect::<Vec<f64>>(),
    });
    if reference {
        let r = &estimate.reference_from_camera;
        entry["reference_rotation"] = r.rotation.m.into();
        entry["reference_position"] =
            serde_json::json!([r.translation.x, r.translation.y, r.translation.z]);
        // Before the map is aligned to the layout the pose is in the map's own frame.
        entry["aligned"] = aligned.into();
    }
    if l.hyps.len() >= 2 {
        entry["hyps"] = l
            .hyps
            .iter()
            .map(|h| {
                serde_json::json!({
                    "position": [h.pose.translation.x, h.pose.translation.y, h.pose.translation.z],
                    "rotation": h.pose.rotation.m,
                    "weight": h.weight,
                    "rms_px": h.rms_px,
                    "kept": h.kept,
                    "source": h.source,
                })
            })
            .collect::<Vec<_>>()
            .into();
    }
    if !l.why.is_empty() {
        entry["chosen"] = l.chosen.into();
        entry["why"] = l.why.clone().into();
    }
    entry
}

/// One posed frame waiting for its `live` entry: its record (which a window
/// step may still edit), and the output it was exported with.
struct PendingLive {
    record: TrajectoryRecord,
    estimate: PoseEstimate,
    aligned: bool,
}

/// Writes the records that no map step can still edit, in frame order, as the
/// `live` array's entries.
fn flush_live(
    pending: &mut Vec<PendingLive>,
    live: &mut JsonPart,
    reference: bool,
    sources: &mut BTreeMap<&'static str, usize>,
) -> Result<(), BoxError> {
    for p in pending.drain(..) {
        live.push(&live_entry(&p.record, &p.estimate, p.aligned, reference))?;
        *sources.entry(p.record.source).or_default() += 1;
    }
    Ok(())
}

/// A JSON array's elements, written as the run goes to a part file that the
/// output copies in later, so the replay keeps none of them in memory.
struct JsonPart {
    path: String,
    out: std::io::BufWriter<File>,
    count: usize,
}

impl JsonPart {
    fn create(path: String) -> Result<Self, BoxError> {
        let out = std::io::BufWriter::new(File::create(&path)?);
        Ok(Self {
            path,
            out,
            count: 0,
        })
    }

    fn push(&mut self, value: &serde_json::Value) -> Result<(), BoxError> {
        if self.count > 0 {
            self.out.write_all(b",")?;
        }
        serde_json::to_writer(&mut self.out, value)?;
        self.count += 1;
        Ok(())
    }

    /// Copies the elements (without brackets) into `out` and removes the part file.
    fn copy_into(mut self, out: &mut impl Write) -> Result<(), BoxError> {
        self.out.flush()?;
        std::io::copy(&mut File::open(&self.path)?, out)?;
        std::fs::remove_file(&self.path)?;
        Ok(())
    }
}

/// Each stage's `(frame, ms)` samples in the order the stages first ran: the
/// replay's own record of the mapper's per-frame stage times.
#[derive(Default)]
struct StageHistory {
    names: Vec<&'static str>,
    ms: Vec<Vec<(usize, f64)>>,
}

impl StageHistory {
    fn record(&mut self, frame: usize, name: &'static str, ms: f64) {
        match self.names.iter().position(|n| *n == name) {
            Some(i) => self.ms[i].push((frame, ms)),
            None => {
                self.names.push(name);
                self.ms.push(vec![(frame, ms)]);
            }
        }
    }

    /// Prints each stage's mean and median (stderr).
    pub fn report(&self, frames: usize) {
        for (name, ms) in self.names.iter().zip(&self.ms) {
            let mut sorted: Vec<f64> = ms.iter().map(|m| m.1).collect();
            sorted.sort_by(f64::total_cmp);
            let total: f64 = sorted.iter().sum();
            // The worst tick: a stage's times summed per frame.
            let mut per_tick: BTreeMap<usize, f64> = BTreeMap::new();
            for &(frame, t) in ms {
                *per_tick.entry(frame).or_insert(0.0) += t;
            }
            let worst = per_tick.values().copied().fold(0.0, f64::max);
            eprintln!(
                "  {name:<14} mean/frame {:7.2} ms   p50 when run {:7.2} ms   max per tick {:7.2} ms   runs {}",
                total / frames as f64,
                sorted[sorted.len() / 2],
                worst,
                ms.len()
            );
        }
    }

    /// Writes each stage's times as `[frame, ms]` pairs, as an object with
    /// its keys sorted.
    pub fn write_json(&self, out: &mut impl std::io::Write) -> Result<(), BoxError> {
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

/// The per-frame profile: each stage's milliseconds over every frame (a frame
/// the stage does not run in counts 0) and over the frames it runs in, as
/// p50, p90 and max, plus the frame total over the frames the mapper ran.
fn stage_table(stages: &StageHistory, frames: usize, frame_ms: &[f64]) {
    fn pct(sorted: &[f64], p: f64) -> f64 {
        if sorted.is_empty() {
            return 0.0;
        }
        sorted[((sorted.len() - 1) as f64 * p) as usize]
    }
    let row = |name: &str, all: &mut Vec<f64>, when: &mut Vec<f64>| {
        all.sort_by(f64::total_cmp);
        when.sort_by(f64::total_cmp);
        eprintln!(
            "  {name:<18} {:>8.3} {:>8.3} {:>8.3}   {:>8.3} {:>8.3} {:>8.3}   {:>6}",
            pct(all, 0.5),
            pct(all, 0.9),
            pct(all, 1.0),
            pct(when, 0.5),
            pct(when, 0.9),
            pct(when, 1.0),
            when.len()
        );
    };
    eprintln!("per-frame profile, ms (all frames | when the stage runs, runs):");
    eprintln!(
        "  {:<18} {:>8} {:>8} {:>8}   {:>8} {:>8} {:>8}   {:>6}",
        "stage", "p50", "p90", "max", "p50", "p90", "max", "runs"
    );
    let mut total_all = frame_ms.to_vec();
    let mut total_when = frame_ms.to_vec();
    row("frame total", &mut total_all, &mut total_when);
    for (name, samples) in stages.names.iter().zip(&stages.ms) {
        let mut all = vec![0.0; frames];
        for (f, ms) in samples {
            if let Some(slot) = all.get_mut(*f) {
                *slot += ms;
            }
        }
        let mut when: Vec<f64> = samples.iter().map(|s| s.1).collect();
        row(name, &mut all, &mut when);
    }
}

/// One line of the memory curve (`--rss-every`): VmRSS and VmHWM from
/// /proc/self/status (0 where it is not there), the replay's own per-frame
/// records (timings, which a camera does not keep, and the consumer's copy of
/// the whole trajectory) and the mapper's sizes.
fn memory_sample(frame: usize, mapper: &LiveMapper, bench_bytes: usize) {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let field = |key: &str| {
        status
            .lines()
            .find(|l| l.starts_with(key))
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0)
    };
    let s = mapper.sizes();
    eprintln!(
        "memory frame {frame} rss_kb {} hwm_kb {} bench_kb {} points {} valid {} poses {} covariances {} keyframes {} descriptors {} tracks {} cells {} cells_beyond_pool {}",
        field("VmRSS:"),
        field("VmHWM:"),
        bench_bytes / 1024,
        s.points,
        s.points_valid,
        s.poses,
        s.covariances,
        s.keyframes,
        s.descriptors,
        s.tracks,
        s.cells,
        s.cells_beyond_pool
    );
}
