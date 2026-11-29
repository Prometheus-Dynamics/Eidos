//! Consistency of the tag pose covariances: runs the tag detector and the
//! single-tag and multi-tag pose solvers over a video, and writes one CSV row
//! per pose with the estimate, the reference pose (ground truth or an offline
//! map) and the covariance from the library's current model, for NEES
//! scoring (`eidos-session/nees/score.py`).
//!
//! ```text
//! pose_nees RAW[,RAW...] WIDTH HEIGHT --intrinsics FILE --reference FILE
//!     [--reference-kind synth|map] [--frames N] [--perturb] [--self-calibrate N]
//!     [--corner-sigma-px S] --out OUT.csv
//! ```
//!
//! Rows: `single` (best IPPE pose of each detection) and `multi` (the joint
//! pose of all known tags in the frame). Columns: kind, frame, id, the
//! estimated `camera_from_object` as a row-major 3x3 rotation and a
//! translation, the reference's, and the 6x6 row-major covariance in the
//! [`eidos_aruco::PoseCovarianceMatrix`] order (rotation increment, translation).
//!
//! - `--intrinsics FILE`: a `camera` object as the synthetic scenes and the
//!   offline maps hold it (fisheye, four distortion terms).
//! - `--perturb`: fx by +0.5%, fy by -0.5%, cx by +10 px, cy by -10 px, the
//!   error a self-calibration can leave behind.
//! - `--self-calibrate N`: calibrates from the tags of the first N frames
//!   instead, as `live_map_replay` does.
//! - `--reference-kind synth`: FILE is a scene.json; the reference poses are
//!   `gt_poses.json` next to it. `map`: FILE is an offline map with
//!   `smoothed` camera poses and `tags` in the map frame.
#![allow(unsafe_code)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufReader, Read, Write};
use std::time::{Duration, Instant};

use eidos_aruco::{
    ArucoDictionaryKind, IntrinsicsSigma, MultiTagCovarianceScratch, MultiTagPoseArgs,
    MultiTagPoseEstimator, PoseUncertainty, TagCornersArgs, TagPoseEstimator, TagPoseSolutions,
    multi_tag_covariance_with, multi_tag_covariance_with_scratch, pose_covariance_with,
};
use eidos_calibration::{
    CalibrationPointPair, CalibrationView, CameraCalibration, CameraCalibrationConfig,
    CameraIntrinsics, DistortionCoefficients, KnownTag, KnownTagPoses, LensModel, MultiTagPose,
    MultiTagPoseConfig, PixelCoordinate, Point2, RotationMatrix3, Se3Transform, Translation3,
    calibrate_camera, se3_compose, se3_inverse, square_object_corners,
};
use eidos_core::catalog::OpParams;
use eidos_core::{
    BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FrameLease, FramePool, MediaFormat,
    Resolution, packed_layouts,
};
use eidos_detectors::aruco::{TrackedTagArgs, TrackedTagOutput};
use eidos_detectors::catalog::TrackedDetectorParams;

type BoxError = Box<dyn std::error::Error>;

struct Args {
    raws: Vec<String>,
    width: usize,
    height: usize,
    intrinsics: String,
    reference: String,
    synth: bool,
    frames: usize,
    perturb: bool,
    self_calibrate: usize,
    out: String,
    models: Vec<(String, PoseUncertainty, Option<f64>)>,
    /// The multi-tag layout, when not the reference's tags: a live map's
    /// tags with their placement covariances.
    layout: Option<String>,
    /// Keeps the layout's tags placed at or before this frame.
    layout_until: usize,
    /// Drops the layout's placement covariances (the tags are taken exact).
    no_placement: bool,
    /// Times each stage per frame (detect, single solve and covariance,
    /// multi solve and covariance) with the node's calls and counts the heap
    /// allocations of each; writes no rows.
    timing: bool,
}

/// Counts heap allocation calls made on this thread.
struct CountingAllocator;

thread_local! {
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
}

fn note_allocation() {
    let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
}

// Forwards every call to the system allocator, counting the allocating ones.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        note_allocation();
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        note_allocation();
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        note_allocation();
        unsafe { System.realloc(ptr, layout, new_size) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: CountingAllocator = CountingAllocator;

fn allocations() -> u64 {
    ALLOCATIONS.try_with(Cell::get).unwrap_or(0)
}

/// Per-stage wall times and allocation counts, one sample per frame.
#[derive(Default)]
struct StageTimes {
    names: Vec<&'static str>,
    micros: Vec<Vec<f64>>,
    allocs: Vec<Vec<u64>>,
}

impl StageTimes {
    fn new(names: &[&'static str]) -> Self {
        Self {
            names: names.to_vec(),
            micros: vec![Vec::new(); names.len()],
            allocs: vec![Vec::new(); names.len()],
        }
    }

    /// Runs `body`, recording its time and allocations as stage `index`.
    fn timed<R>(&mut self, index: usize, body: impl FnOnce() -> R) -> R {
        let start = Instant::now();
        let before = allocations();
        let result = body();
        let spent: Duration = start.elapsed();
        self.micros[index].push(spent.as_secs_f64() * 1e6);
        self.allocs[index].push(allocations() - before);
        result
    }

    fn report(&self, warm: usize) {
        println!(
            "stage            n     p50 us     p90 us     p99 us     max us   allocs/frame mean  max"
        );
        for (i, name) in self.names.iter().enumerate() {
            let mut times: Vec<f64> = self.micros[i].iter().skip(warm).copied().collect();
            let allocs: Vec<u64> = self.allocs[i].iter().skip(warm).copied().collect();
            if times.is_empty() {
                continue;
            }
            times.sort_by(f64::total_cmp);
            let pct = |q: f64| times[((times.len() - 1) as f64 * q).round() as usize];
            let mean_allocs = allocs.iter().sum::<u64>() as f64 / allocs.len() as f64;
            println!(
                "{name:<14} {:>5} {:>10.1} {:>10.1} {:>10.1} {:>10.1} {:>12.2} {:>5}",
                times.len(),
                pct(0.5),
                pct(0.9),
                pct(0.99),
                times[times.len() - 1],
                mean_allocs,
                allocs.iter().max().copied().unwrap_or(0),
            );
            // Allocation calls per 500-frame block: a steady state reads zero
            // after the first blocks.
            let blocks: Vec<u64> = self.allocs[i]
                .chunks(500)
                .map(|block| block.iter().sum())
                .collect();
            println!("{:<14} allocs per 500 frames: {blocks:?}", "");
        }
    }
}

/// `NAME=FLOOR/INTRINSICS/SIZE[/PLACE_M/PLACE_RAD]`: the corner floor in px,
/// the intrinsics as `known`, `est` or `est*F` (the estimated sigmas times F),
/// the tag size relative sigma, and (multi-tag) the known tags' placement.
fn parse_model(spec: &str) -> Result<(String, PoseUncertainty, Option<f64>), BoxError> {
    let (name, rest) = spec.split_once('=').ok_or("model NAME=FLOOR/INT/SIZE")?;
    let parts: Vec<&str> = rest.split('/').collect();
    if parts.len() != 3 && parts.len() != 5 {
        return Err("model NAME=FLOOR/INT/SIZE[/PLACE_M/PLACE_RAD]".into());
    }
    let floor: f64 = parts[0].parse()?;
    let size: f64 = parts[2].parse()?;
    let (place_m, place_rad) = if parts.len() == 5 {
        (parts[3].parse()?, parts[4].parse()?)
    } else {
        (0.0, 0.0)
    };
    let scale = match parts[1] {
        "known" => None,
        "est" => Some(1.0),
        other => Some(
            other
                .strip_prefix("est*")
                .ok_or("INT is known, est or est*F")?
                .parse()?,
        ),
    };
    Ok((
        name.to_owned(),
        PoseUncertainty {
            corner_floor_px: floor,
            intrinsics: Some(IntrinsicsSigma::known()),
            tag_size_rel: size,
            placement_m: place_m,
            placement_rad: place_rad,
        },
        scale,
    ))
}

fn parse_args() -> Result<Args, BoxError> {
    let mut it = std::env::args().skip(1);
    let raws: Vec<String> = it
        .next()
        .ok_or("RAW")?
        .split(',')
        .map(str::to_owned)
        .collect();
    let width: usize = it.next().ok_or("WIDTH")?.parse()?;
    let height: usize = it.next().ok_or("HEIGHT")?.parse()?;
    let mut args = Args {
        raws,
        width,
        height,
        intrinsics: String::new(),
        reference: String::new(),
        synth: false,
        frames: usize::MAX,
        perturb: false,
        self_calibrate: 0,
        out: String::new(),
        models: Vec::new(),
        layout: None,
        layout_until: usize::MAX,
        no_placement: false,
        timing: false,
    };
    while let Some(flag) = it.next() {
        let mut value = || it.next().ok_or_else(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--intrinsics" => args.intrinsics = value()?,
            "--reference" => args.reference = value()?,
            "--reference-kind" => args.synth = value()? == "synth",
            "--frames" => args.frames = value()?.parse()?,
            "--perturb" => args.perturb = true,
            "--self-calibrate" => args.self_calibrate = value()?.parse()?,
            "--out" => args.out = value()?,
            "--model" => args.models.push(parse_model(&value()?)?),
            "--layout" => args.layout = Some(value()?),
            "--layout-placed-until" => args.layout_until = value()?.parse()?,
            "--no-placement" => args.no_placement = true,
            "--timing" => args.timing = true,
            other => return Err(format!("unknown flag {other}").into()),
        }
    }
    if args.intrinsics.is_empty() || args.reference.is_empty() || args.out.is_empty() {
        return Err("--intrinsics, --reference and --out are required".into());
    }
    if args.models.is_empty() {
        args.models.push(parse_model("legacy=0/known/0")?);
        args.models.push(parse_model("default=0.4/est/0.002")?);
    }
    Ok(args)
}

/// The tag frame of a square's corners (marker corner order): origin at the
/// centre, `x` along corner 0 to 1, `z` = `x` cross `y` (corner 0 to 3).
fn tag_from_corners(c: [[f64; 3]; 4]) -> Se3Transform {
    let sub = |a: [f64; 3], b: [f64; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let norm = |v: [f64; 3]| {
        let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        [v[0] / n, v[1] / n, v[2] / n]
    };
    let cross = |a: [f64; 3], b: [f64; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let x = norm(sub(c[1], c[0]));
    let y0 = norm(sub(c[3], c[0]));
    let z = norm(cross(x, y0));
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

/// `reference_from_camera` from the rotation (camera to reference) and the
/// camera centre in the reference frame.
fn camera_pose(rotation: &[[f64; 3]; 3], centre: [f64; 3]) -> Se3Transform {
    Se3Transform {
        rotation: RotationMatrix3 { m: *rotation },
        translation: Translation3 {
            x: centre[0],
            y: centre[1],
            z: centre[2],
        },
    }
}

fn corners3(value: &serde_json::Value) -> Result<[[f64; 3]; 4], BoxError> {
    let mut out = [[0.0; 3]; 4];
    for (k, corner) in value.as_array().ok_or("corners")?.iter().enumerate() {
        for (j, v) in corner.as_array().ok_or("corner")?.iter().enumerate() {
            out[k][j] = v.as_f64().ok_or("coordinate")?;
        }
    }
    Ok(out)
}

fn rotation_of(value: &serde_json::Value) -> Result<[[f64; 3]; 3], BoxError> {
    let mut out = [[0.0; 3]; 3];
    for (r, row) in value.as_array().ok_or("rotation")?.iter().enumerate() {
        for (c, v) in row.as_array().ok_or("row")?.iter().enumerate() {
            out[r][c] = v.as_f64().ok_or("value")?;
        }
    }
    Ok(out)
}

fn vec3(value: &serde_json::Value) -> Result<[f64; 3], BoxError> {
    let a = value.as_array().ok_or("vector")?;
    Ok([
        a[0].as_f64().ok_or("x")?,
        a[1].as_f64().ok_or("y")?,
        a[2].as_f64().ok_or("z")?,
    ])
}

/// The reference: the known tags in the reference frame, and the camera's
/// pose per frame (`reference_from_camera`).
struct Reference {
    tags: Vec<KnownTag>,
    cameras: BTreeMap<usize, Se3Transform>,
}

fn load_reference(args: &Args) -> Result<Reference, BoxError> {
    let json: serde_json::Value =
        serde_json::from_reader(BufReader::new(File::open(&args.reference)?))?;
    let mut tags = Vec::new();
    let mut cameras = BTreeMap::new();
    if args.synth {
        let dir = std::path::Path::new(&args.reference)
            .parent()
            .ok_or("scene directory")?;
        for tag in json["tags"]["list"].as_array().ok_or("tags")? {
            let id = tag["id"].as_u64().ok_or("id")? as u32;
            let corners = corners3(&tag["corners"])?;
            tags.push(KnownTag {
                id,
                side: distance(corners[0], corners[1]),
                reference_from_tag: tag_from_corners(corners),
                placement: None,
            });
        }
        let gt: serde_json::Value =
            serde_json::from_reader(BufReader::new(File::open(dir.join("gt_poses.json"))?))?;
        for pose in gt["poses"].as_array().ok_or("poses")? {
            let frame = pose["frame"].as_u64().ok_or("frame")? as usize;
            // The file holds the camera-to-world rotation and the centre.
            cameras.insert(
                frame,
                camera_pose(&rotation_of(&pose["rotation"])?, vec3(&pose["position"])?),
            );
        }
    } else {
        for tag in json["tags"].as_array().ok_or("tags")? {
            let id = tag["id"].as_u64().ok_or("id")? as u32;
            let corners = corners3(&tag["corners"])?;
            tags.push(KnownTag {
                id,
                side: distance(corners[0], corners[1]),
                reference_from_tag: tag_from_corners(corners),
                placement: None,
            });
        }
        for pose in json["smoothed"].as_array().ok_or("smoothed")? {
            let frame = pose["frame"].as_u64().ok_or("frame")? as usize;
            cameras.insert(
                frame,
                camera_pose(&rotation_of(&pose["rotation"])?, vec3(&pose["position"])?),
            );
        }
    }
    Ok(Reference { tags, cameras })
}

/// The multi-tag layout of a live map's output: `tags` with `id`, the
/// `corners` (in the map frame), `placed` (the frame that placed it) and
/// `placement_covariance` (36 values, row-major). Tags placed after
/// `layout_until` are left out.
fn load_layout(path: &str, args: &Args) -> Result<Vec<KnownTag>, BoxError> {
    let json: serde_json::Value = serde_json::from_reader(BufReader::new(File::open(path)?))?;
    let mut tags = Vec::new();
    for tag in json["tags"].as_array().ok_or("tags")? {
        let placed = tag["placed"].as_u64().unwrap_or(0) as usize;
        if placed > args.layout_until {
            continue;
        }
        let id = tag["id"].as_u64().ok_or("id")? as u32;
        let corners = corners3(&tag["corners"])?;
        let placement = match tag.get("placement_covariance").and_then(|v| v.as_array()) {
            Some(values) if !args.no_placement && values.len() == 36 => {
                let mut covariance = [[0.0; 6]; 6];
                for (k, value) in values.iter().enumerate() {
                    covariance[k / 6][k % 6] = value.as_f64().ok_or("covariance")?;
                }
                Some(covariance)
            }
            _ => None,
        };
        tags.push(KnownTag {
            id,
            side: distance(corners[0], corners[1]),
            reference_from_tag: tag_from_corners(corners),
            placement,
        });
    }
    Ok(tags)
}

/// The frames of the input files in order, read whole.
struct FrameSource {
    readers: Vec<BufReader<File>>,
    current: usize,
}

impl FrameSource {
    fn open(paths: &[String], size: usize) -> Result<Self, BoxError> {
        let readers = paths
            .iter()
            .map(|p| File::open(p).map(|f| BufReader::with_capacity(size * 2, f)))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            readers,
            current: 0,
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

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// The intrinsics: the file's `camera` object, perturbed if asked.
fn load_intrinsics(args: &Args) -> Result<CameraCalibration, BoxError> {
    let json: serde_json::Value =
        serde_json::from_reader(BufReader::new(File::open(&args.intrinsics)?))?;
    let camera = json.get("camera").unwrap_or(&json);
    let number = |v: &serde_json::Value| v.as_f64().ok_or("intrinsics value");
    let k = camera["k"].as_array().ok_or("intrinsics k")?;
    let (mut fx, mut fy, mut cx, mut cy) = (
        number(&camera["fx"])?,
        number(&camera["fy"])?,
        number(&camera["cx"])?,
        number(&camera["cy"])?,
    );
    if args.perturb {
        fx *= 1.005;
        fy *= 0.995;
        cx += 10.0;
        cy -= 10.0;
    }
    Ok(CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx,
            fy,
            cx,
            cy,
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
    })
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

/// Self-calibration from the tags of the first frames (as `live_map_replay`).
fn self_calibrate(
    sightings: &[(u32, [PixelCoordinate; 4])],
    tag_size: f64,
) -> Result<CameraCalibration, BoxError> {
    let object = square_object_corners(tag_size);
    let mut picked: Vec<&(u32, [PixelCoordinate; 4])> = sightings
        .iter()
        .filter(|(_, c)| side_px(c) >= 40.0)
        .collect();
    picked.sort_by(|a, b| side_px(&b.1).total_cmp(&side_px(&a.1)));
    let mut views = Vec::new();
    for (_, corners) in picked {
        views.push(CalibrationView {
            points: (0..4)
                .map(|i| CalibrationPointPair {
                    object: Point2 {
                        x: object[i].x,
                        y: object[i].y,
                    },
                    image: Point2 {
                        x: corners[i].u,
                        y: corners[i].v,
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
            lens_model: LensModel::Fisheye,
            min_points_per_view: 4,
            ..CameraCalibrationConfig::default()
        },
    )
    .map_err(|error| format!("calibration failed: {error:?}"))?;
    eprintln!(
        "self-calibrated from {} views: fx {:.1} fy {:.1} cx {:.1} cy {:.1}",
        views.len(),
        fit.calibration.intrinsics.fx,
        fit.calibration.intrinsics.fy,
        fit.calibration.intrinsics.cx,
        fit.calibration.intrinsics.cy
    );
    Ok(fit.calibration)
}

fn write_matrix(out: &mut impl Write, m: &[[f64; 3]; 3]) -> std::io::Result<()> {
    for row in m {
        for v in row {
            write!(out, ",{v:.12e}")?;
        }
    }
    Ok(())
}

fn write_pose(out: &mut impl Write, pose: &Se3Transform) -> std::io::Result<()> {
    write_matrix(out, &pose.rotation.m)?;
    let t = pose.translation;
    write!(out, ",{:.12e},{:.12e},{:.12e}", t.x, t.y, t.z)
}

fn write_cov(out: &mut impl Write, cov: Option<[[f64; 6]; 6]>) -> std::io::Result<()> {
    match cov {
        Some(c) => {
            for row in &c {
                for v in row {
                    write!(out, ",{v:.12e}")?;
                }
            }
        }
        None => {
            for _ in 0..36 {
                write!(out, ",nan")?;
            }
        }
    }
    Ok(())
}

fn main() -> Result<(), BoxError> {
    let args = parse_args()?;
    let reference = load_reference(&args)?;
    let tag_size = reference
        .tags
        .first()
        .map(|t| t.side)
        .ok_or("the reference has no tags")?;
    let mut calibration = load_intrinsics(&args)?;
    let pool: FramePool<()> =
        FramePool::host(6, BufferSize::new((args.width * args.height).max(1), 0))?;
    let size = args.width * args.height;
    let mut params = TrackedDetectorParams::from_params(&[]);
    params.dictionary = ArucoDictionaryKind::AprilTag36h11;
    let mut detector = params.detector();
    let mut out = TrackedTagOutput::default();

    let mut source = FrameSource::open(&args.raws, size)?;
    let mut pixels = vec![0u8; size];
    let lease = |pixels: &[u8], frame: usize| -> Result<(FrameLease, FrameLease), BoxError> {
        let format = MediaFormat::new(
            FourCc::GREY,
            Resolution::new(args.width as u32, args.height as u32).ok_or("size")?,
            ColorSpace::Unknown,
            ColorRange::Unknown,
        );
        let layouts = packed_layouts(
            FourCc::GREY,
            args.width as u32,
            args.height as u32,
            None,
            None,
        )?;
        let mut full =
            pool.acquire(FrameEntry::new(frame as u64, frame as u64, format, layouts))?;
        {
            let mut planes = full.write().ok_or("frame not writable")?;
            let plane = planes.plane(0).ok_or("missing plane 0")?;
            plane.data[..size].copy_from_slice(pixels);
        }
        let level = eidos_frame::pyramid::box_downscale_luma(&full, 1)?;
        Ok((full, level))
    };

    // Self-calibration reads its own opening frames, then the run starts over.
    if args.self_calibrate > 0 {
        let mut sightings = Vec::new();
        for frame in 0..args.self_calibrate {
            if !source.next(&mut pixels) {
                break;
            }
            let (l, level) = lease(&pixels, frame)?;
            detector.apply_into(
                TrackedTagArgs {
                    frame: (&l).into(),
                    level: (&level).into(),
                },
                &mut out,
            )?;
            for (d, r) in out.validated.kept.items.iter().zip(&out.refined.items) {
                sightings.push((
                    d.id,
                    r.corners.map(|p| PixelCoordinate {
                        u: f64::from(p.x),
                        v: f64::from(p.y),
                    }),
                ));
            }
        }
        calibration = self_calibrate(&sightings, f64::from(tag_size as f32))?;
        source = FrameSource::open(&args.raws, size)?;
        detector = params.detector();
    }

    let k = calibration.intrinsics;
    eprintln!(
        "intrinsics fx {:.2} fy {:.2} cx {:.2} cy {:.2}",
        k.fx, k.fy, k.cx, k.cy
    );

    let mut single = TagPoseEstimator::new(tag_size as f32);
    let mut solutions = TagPoseSolutions::default();
    let known = match &args.layout {
        Some(path) => KnownTagPoses::new(load_layout(path, &args)?),
        None => KnownTagPoses::new(reference.tags.clone()),
    };
    let mut multi = MultiTagPoseEstimator::new(known.clone(), MultiTagPoseConfig::default());
    let mut multi_out = MultiTagPose::default();

    let mut file = std::io::BufWriter::new(File::create(&args.out)?);
    writeln!(
        file,
        "kind,frame,id,r0,r1,r2,r3,r4,r5,r6,r7,r8,tx,ty,tz,g0,g1,g2,g3,g4,g5,g6,g7,g8,gx,gy,gz,{},rms_self,rms_other",
        (0..36)
            .map(|i| format!("c{i}"))
            .collect::<Vec<_>>()
            .join(",")
    )?;

    let mut frame = 0usize;
    let mut detections = 0usize;
    let mut scored_single = 0usize;
    const WARM_FRAMES: usize = 10;
    let mut stages = StageTimes::new(&[
        "detect",
        "single_solve",
        "single_cov",
        "multi_solve",
        "multi_cov",
    ]);
    let mut scratch = MultiTagCovarianceScratch::default();
    let mut multi_cov_frames = 0usize;
    while frame < args.frames && source.next(&mut pixels) {
        let (l, level) = lease(&pixels, frame)?;
        if args.timing {
            stages.timed(0, || {
                detector.apply_into(
                    TrackedTagArgs {
                        frame: (&l).into(),
                        level: (&level).into(),
                    },
                    &mut out,
                )
            })?;
            let detections_here = &out.validated.kept;
            let refined = &out.refined;
            stages.timed(1, || {
                single.apply_solutions_into(
                    TagCornersArgs {
                        detections: detections_here,
                        corners: Some(refined),
                        calibration: &calibration,
                    },
                    &mut solutions,
                )
            })?;
            let single_sigma: Vec<f64> = solutions
                .items
                .iter()
                .map(|item| item.residual_corner_sigma_px())
                .collect();
            for (item, sigma) in solutions.items.iter().zip(single_sigma) {
                stages.timed(2, || {
                    std::hint::black_box(item.covariances_with(
                        &calibration,
                        tag_size as f32,
                        sigma,
                        &PoseUncertainty::default(),
                    ))
                });
            }
            stages.timed(3, || {
                multi.apply_into(
                    MultiTagPoseArgs {
                        tags: TagCornersArgs {
                            detections: detections_here,
                            corners: Some(refined),
                            calibration: &calibration,
                        },
                        extrinsics: None,
                    },
                    &mut multi_out,
                )
            })?;
            if multi_out.valid {
                let sigma = multi_out.corner_sigma_px();
                multi_cov_frames += 1;
                stages.timed(4, || {
                    std::hint::black_box(multi_tag_covariance_with_scratch(
                        &multi_out,
                        &known,
                        &calibration,
                        sigma,
                        &PoseUncertainty::default(),
                        &mut scratch,
                    ))
                });
            }
            frame += 1;
            continue;
        }
        detector.apply_into(
            TrackedTagArgs {
                frame: (&l).into(),
                level: (&level).into(),
            },
            &mut out,
        )?;
        let detections_here = &out.validated.kept;
        let refined = &out.refined;
        detections += detections_here.items.len();
        let gt = reference.cameras.get(&frame).copied();
        // Single-tag: each detection's best pose.
        single.apply_solutions_into(
            TagCornersArgs {
                detections: detections_here,
                corners: Some(refined),
                calibration: &calibration,
            },
            &mut solutions,
        )?;
        for item in &solutions.items {
            let Some(cam) = gt else { continue };
            let Some(tag) = reference.tags.iter().find(|t| t.id == item.id) else {
                continue;
            };
            let truth = se3_compose(se3_inverse(cam), tag.reference_from_tag);
            let est = item.camera_from_tag_best();
            let estimated = IntrinsicsSigma::estimated(&calibration);
            let alt = item.camera_from_tag_alternative();
            let rms_best = item.reprojection_error_px();
            let rms_alt = item.alternative_reprojection_error_px().unwrap_or(f64::NAN);
            for (name, base, scale) in &args.models {
                let mut uncertainty = *base;
                uncertainty.intrinsics = Some(match scale {
                    None => IntrinsicsSigma::known(),
                    Some(f) => IntrinsicsSigma {
                        fx: f * estimated.fx,
                        fy: f * estimated.fy,
                        cx: f * estimated.cx,
                        cy: f * estimated.cy,
                        distortion: estimated.distortion.map(|k| f * k),
                        covariance: None,
                    },
                });
                let sigma = item.residual_corner_sigma_px();
                let cov = pose_covariance_with(
                    est,
                    f64::from(tag_size as f32),
                    &calibration,
                    sigma,
                    &uncertainty,
                );
                let mut row = Vec::new();
                write!(row, "single:{name},{frame},{}", item.id)?;
                write_pose(&mut row, &est)?;
                write_pose(&mut row, &truth)?;
                write_cov(&mut row, cov)?;
                writeln!(row, ",{rms_best:.12e},{rms_alt:.12e}")?;
                file.write_all(&row)?;
                // The library's own two-branch covariance of the better pose.
                let mixed =
                    item.covariance_best_with(&calibration, tag_size as f32, sigma, &uncertainty);
                let mut row = Vec::new();
                write!(row, "mix:{name},{frame},{}", item.id)?;
                write_pose(&mut row, &est)?;
                write_pose(&mut row, &truth)?;
                write_cov(&mut row, mixed)?;
                writeln!(row, ",{rms_best:.12e},{rms_alt:.12e}")?;
                file.write_all(&row)?;
                if let Some(alt) = alt {
                    let cov = pose_covariance_with(
                        alt,
                        f64::from(tag_size as f32),
                        &calibration,
                        sigma,
                        &uncertainty,
                    );
                    let mut row = Vec::new();
                    write!(row, "alt:{name},{frame},{}", item.id)?;
                    write_pose(&mut row, &alt)?;
                    write_pose(&mut row, &truth)?;
                    write_cov(&mut row, cov)?;
                    writeln!(row, ",{rms_alt:.12e},{rms_best:.12e}")?;
                    file.write_all(&row)?;
                }
            }
            scored_single += 1;
        }
        // Multi-tag: the joint pose of every known tag seen.
        multi.apply_into(
            MultiTagPoseArgs {
                tags: TagCornersArgs {
                    detections: detections_here,
                    corners: Some(refined),
                    calibration: &calibration,
                },
                extrinsics: None,
            },
            &mut multi_out,
        )?;
        if multi_out.valid
            && let Some(cam) = gt
        {
            let estimated = IntrinsicsSigma::estimated(&calibration);
            let sigma = multi_out.corner_sigma_px();
            let truth = se3_inverse(cam);
            for (name, base, scale) in &args.models {
                let mut uncertainty = *base;
                uncertainty.intrinsics = Some(match scale {
                    None => IntrinsicsSigma::known(),
                    Some(f) => IntrinsicsSigma {
                        fx: f * estimated.fx,
                        fy: f * estimated.fy,
                        cx: f * estimated.cx,
                        cy: f * estimated.cy,
                        distortion: estimated.distortion.map(|k| f * k),
                        covariance: None,
                    },
                });
                let cov = multi_tag_covariance_with(
                    &multi_out,
                    &known,
                    &calibration,
                    sigma,
                    &uncertainty,
                );
                let mut row = Vec::new();
                write!(row, "multi:{name},{frame},-1")?;
                write_pose(&mut row, &multi_out.camera_from_reference)?;
                write_pose(&mut row, &truth)?;
                write_cov(&mut row, cov)?;
                writeln!(row, ",{:.12e},nan", multi_out.rms_px)?;
                file.write_all(&row)?;
            }
        }
        frame += 1;
    }
    file.flush()?;
    if args.timing {
        println!(
            "frames {frame} (warm-up {WARM_FRAMES} skipped), multi covariance frames {multi_cov_frames}"
        );
        stages.report(WARM_FRAMES);
        return Ok(());
    }
    eprintln!("frames {frame}, detections {detections}, scored single poses {scored_single}");
    Ok(())
}
