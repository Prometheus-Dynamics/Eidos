//! Overlapping-FOV multi-camera dense depth and shared TSDF reconstruction
//! replay harness (`eidos-depth` + `eidos-reconstruction`).
//!
//! Discovers overlapping camera pairs from calibrated rig extrinsics via
//! [`eidos_depth::discover_rig_overlaps`], sweeps each camera against both
//! simultaneous overlapping sibling cameras (with per-view calibrations and
//! perpendicular-baseline parallax gating) and temporal frames, filters depth
//! with cross-camera + temporal [`ConsistencyFilter`], and fuses all cameras
//! into both a shared world-frame TSDF (`combined_dense.ply`) and per-camera
//! TSDFs (`<cam>/dense.ply`) alongside 16-bit depth and 8-bit view-count PGMs.

#![recursion_limit = "256"]

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::fs::{self, File};
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::Instant;

use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, RotationMatrix3,
    Se3Transform, Translation3,
};
use eidos_depth::{
    ConsistencyConfig, ConsistencyFilter, DepthMap, MAX_SWEEP_DIRECTIONS, MAX_SWEEP_VIEWS,
    PlaneFill, PlaneFillConfig, PlaneSweep, PlaneSweepConfig, PosedDepth, RigCameraSpec,
    RigOverlapConfig, RigOverlapPair, SgmPaths, SweepView, discover_rig_overlaps,
    downsample_halvings,
};
use eidos_frame::BorrowedLuma;
use eidos_reconstruction::{
    DepthImage, ExtractionConfig, IntegrationConfig, MeshExtractor, PlyFormat, PostConfig,
    TriangleMesh, TsdfConfig, TsdfIntegrator, TsdfVolume, post_process, write_mesh_ply,
};

type BoxError = Box<dyn std::error::Error>;

struct Args {
    rig: String,
    out_dir: String,
    halvings: usize,
    key_every: usize,
    window: usize,
    planes: usize,
    min_depth: f64,
    max_depth: f64,
    voxel: f32,
    truncation: f32,
    sweep_dirs: Vec<[f64; 3]>,
    opposite: bool,
    slanted_min_offset: f64,
    slanted_max_offset: f64,
    fill_planes: bool,
    fill_max_gradient: f32,
    fill_confidence: f32,
    fill_min_inlier_ratio: f32,
    fill_max_brightness_delta: f32,
    sgm_eight: bool,
    best_views: usize,
    temporal_views: usize,
    max_siblings: usize,
    min_perp_baseline: f64,
    grid_step: usize,
    plane_step: usize,
    coarse_band: usize,
    coarse_halvings: usize,
    coarse_planes: usize,
    min_margin: f32,
    speckle_max_size: usize,
    consistency_px: f64,
    consistency_rel: f64,
    consistency_radius: usize,
    depth_weight: f32,
    confidence_weight: bool,
    agreeing_weight: bool,
    carving: bool,
    carve_every: usize,
    min_weight: f32,
    max_weight: f32,
    submap_keyframes: usize,
    causal: bool,
    start: usize,
    end: usize,
    min_component: usize,
    no_siblings: bool,
    census_radius: usize,
    cost_radius: usize,
    p2: u16,
    min_overlap: f32,
    min_baseline: f64,
}

fn direction(name: &str) -> Result<[f64; 3], BoxError> {
    Ok(match name {
        "up" | "y" => [0.0, 1.0, 0.0],
        "down" | "-y" => [0.0, -1.0, 0.0],
        "x" => [1.0, 0.0, 0.0],
        "-x" => [-1.0, 0.0, 0.0],
        "z" => [0.0, 0.0, 1.0],
        "-z" | "world_down" => [0.0, 0.0, -1.0],
        _ => return Err(format!("unknown sweep direction `{name}`").into()),
    })
}

fn parse_args() -> Result<Args, BoxError> {
    let fill_defaults = PlaneFillConfig::default();
    let mut args = Args {
        rig: String::new(),
        out_dir: "rig_dense_out".into(),
        halvings: 2,
        key_every: 5,
        window: 45,
        planes: 96,
        min_depth: 0.35,
        max_depth: 9.0,
        voxel: 0.04,
        truncation: 0.0,
        sweep_dirs: Vec::new(),
        opposite: false,
        slanted_min_offset: 0.0,
        slanted_max_offset: 0.0,
        fill_planes: false,
        fill_max_gradient: fill_defaults.max_gradient,
        fill_confidence: fill_defaults.confidence,
        fill_min_inlier_ratio: fill_defaults.min_inlier_ratio,
        fill_max_brightness_delta: fill_defaults.max_brightness_delta,
        sgm_eight: false,
        best_views: 2,
        temporal_views: 2,
        max_siblings: 3,
        min_perp_baseline: 0.08,
        grid_step: 2,
        plane_step: 2,
        coarse_band: 3,
        coarse_halvings: 2,
        coarse_planes: 24,
        min_margin: 0.20,
        speckle_max_size: 40,
        consistency_px: 2.5,
        consistency_rel: 0.05,
        consistency_radius: 0,
        depth_weight: 3.0,
        confidence_weight: false,
        agreeing_weight: false,
        carving: false,
        carve_every: 4,
        min_weight: 2.0,
        max_weight: 16.0,
        submap_keyframes: 0,
        causal: false,
        start: 0,
        end: usize::MAX,
        min_component: 30,
        no_siblings: false,
        census_radius: 3,
        cost_radius: 2,
        p2: 240,
        min_overlap: 0.08,
        min_baseline: 0.05,
    };

    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        match flag.as_str() {
            "--fill-planes" => args.fill_planes = true,
            "--direction-down" => {
                let d = [0.0, 0.0, -1.0];
                if !args.sweep_dirs.contains(&d) {
                    if args.sweep_dirs.len() >= MAX_SWEEP_DIRECTIONS {
                        return Err(
                            format!("at most {MAX_SWEEP_DIRECTIONS} sweep directions").into()
                        );
                    }
                    args.sweep_dirs.push(d);
                }
            }
            "--sgm-eight" => args.sgm_eight = true,
            "--confidence-weight" => args.confidence_weight = true,
            "--agreeing-weight" => args.agreeing_weight = true,
            "--carving" => args.carving = true,
            "--no-carving" => args.carving = false,
            "--causal" => args.causal = true,
            "--no-siblings" => args.no_siblings = true,
            "--help" | "-h" => {
                eprintln!(
                    "usage: dense_map_rig_replay --rig MANIFEST.json [--out-dir DIR] [options]"
                );
                std::process::exit(0);
            }
            _ => {
                let value = it
                    .next()
                    .ok_or_else(|| format!("missing value for flag `{flag}`"))?;
                match flag.as_str() {
                    "--rig" => args.rig = value,
                    "--out-dir" => args.out_dir = value,
                    "--halvings" => args.halvings = value.parse()?,
                    "--key-every" => args.key_every = value.parse::<usize>()?.max(1),
                    "--window" => args.window = value.parse()?,
                    "--planes" => args.planes = value.parse()?,
                    "--min-depth" => args.min_depth = value.parse()?,
                    "--max-depth" => args.max_depth = value.parse()?,
                    "--voxel" => args.voxel = value.parse()?,
                    "--truncation" => args.truncation = value.parse()?,
                    "--sweep-dirs" => {
                        args.sweep_dirs = value
                            .split(',')
                            .filter(|s| !s.is_empty())
                            .map(direction)
                            .collect::<Result<_, _>>()?;
                        if args.sweep_dirs.len() > MAX_SWEEP_DIRECTIONS {
                            return Err(
                                format!("at most {MAX_SWEEP_DIRECTIONS} sweep directions").into()
                            );
                        }
                    }
                    "--opposite" => args.opposite = value.parse()?,
                    "--slanted-min-offset" => args.slanted_min_offset = value.parse()?,
                    "--slanted-max-offset" => args.slanted_max_offset = value.parse()?,
                    "--fill-max-gradient" => args.fill_max_gradient = value.parse()?,
                    "--fill-confidence" => args.fill_confidence = value.parse()?,
                    "--fill-min-inlier-ratio" => args.fill_min_inlier_ratio = value.parse()?,
                    "--fill-max-brightness-delta" => {
                        args.fill_max_brightness_delta = value.parse()?
                    }
                    "--best-views" => args.best_views = value.parse::<usize>()?.clamp(1, 16),
                    "--temporal-views" => args.temporal_views = value.parse()?,
                    "--max-siblings" => args.max_siblings = value.parse()?,
                    "--min-perp-baseline" => args.min_perp_baseline = value.parse()?,
                    "--grid-step" => args.grid_step = value.parse::<usize>()?.max(1),
                    "--plane-step" => args.plane_step = value.parse::<usize>()?.max(1),
                    "--coarse-band" => args.coarse_band = value.parse()?,
                    "--coarse-halvings" => args.coarse_halvings = value.parse()?,
                    "--coarse-planes" => args.coarse_planes = value.parse()?,
                    "--min-margin" => args.min_margin = value.parse()?,
                    "--speckle-max-size" => args.speckle_max_size = value.parse()?,
                    "--consistency-px" => args.consistency_px = value.parse()?,
                    "--consistency-rel" => args.consistency_rel = value.parse()?,
                    "--consistency-radius" => args.consistency_radius = value.parse()?,
                    "--depth-weight" => args.depth_weight = value.parse()?,
                    "--carve-every" => args.carve_every = value.parse()?,
                    "--min-weight" => args.min_weight = value.parse()?,
                    "--max-weight" => args.max_weight = value.parse()?,
                    "--submap-keyframes" => args.submap_keyframes = value.parse()?,
                    "--start" => args.start = value.parse()?,
                    "--end" => args.end = value.parse()?,
                    "--min-component" => args.min_component = value.parse()?,
                    "--census-radius" => args.census_radius = value.parse()?,
                    "--cost-radius" => args.cost_radius = value.parse()?,
                    "--p2" => args.p2 = value.parse()?,
                    "--min-overlap" => args.min_overlap = value.parse()?,
                    "--min-baseline" => args.min_baseline = value.parse()?,
                    _ => return Err(format!("unknown flag `{flag}`").into()),
                }
            }
        }
    }
    if args.rig.is_empty() {
        return Err("missing required --rig <rig_manifest.json>".into());
    }
    Ok(args)
}

enum FrameSource {
    Raw {
        files: Vec<(PathBuf, usize)>,
        frame_bytes: usize,
    },
    FramesDir {
        dir: PathBuf,
    },
}

struct CameraManifest {
    name: String,
    width: usize,
    height: usize,
    full_cal: CameraCalibration,
    sweep_cal: CameraCalibration,
    sweep_w: usize,
    sweep_h: usize,
    rig_from_camera: Se3Transform,
    source: FrameSource,
    poses: HashMap<usize, Se3Transform>,
}

fn parse_f64(v: &serde_json::Value, what: &str) -> Result<f64, BoxError> {
    v.as_f64()
        .ok_or_else(|| format!("expected f64 for {what}").into())
}

fn parse_se3(v: &serde_json::Value, what: &str) -> Result<Se3Transform, BoxError> {
    let mut m = [[0.0; 3]; 3];
    for (r, row) in m.iter_mut().enumerate() {
        for (c, cell) in row.iter_mut().enumerate() {
            *cell = parse_f64(&v["rotation"][r][c], &format!("{what}.rotation[{r}][{c}]"))?;
        }
    }
    let pos = &v["position"];
    Ok(Se3Transform {
        rotation: RotationMatrix3 { m },
        translation: Translation3 {
            x: parse_f64(&pos[0], &format!("{what}.position[0]"))?,
            y: parse_f64(&pos[1], &format!("{what}.position[1]"))?,
            z: parse_f64(&pos[2], &format!("{what}.position[2]"))?,
        },
    })
}

fn parse_calibration(v: &serde_json::Value, name: &str) -> Result<CameraCalibration, BoxError> {
    let fx = parse_f64(&v["fx"], &format!("{name}.calibration.fx"))?;
    let fy = parse_f64(&v["fy"], &format!("{name}.calibration.fy"))?;
    let cx = parse_f64(&v["cx"], &format!("{name}.calibration.cx"))?;
    let cy = parse_f64(&v["cy"], &format!("{name}.calibration.cy"))?;
    let skew = v
        .get("skew")
        .and_then(serde_json::Value::as_f64)
        .unwrap_or(0.0);

    let lens_model = match v
        .get("lens_model")
        .or_else(|| v.get("model"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("pinhole") => LensModel::Pinhole,
        Some("fisheye") | Some("equidistant") | None => LensModel::Fisheye,
        Some(other) => {
            return Err(format!("unknown lens_model `{other}` for camera `{name}`").into());
        }
    };

    let mut distortion = DistortionCoefficients::default();
    if let Some(k) = v.get("k").and_then(serde_json::Value::as_array) {
        if let Some(x) = k.first().and_then(serde_json::Value::as_f64) {
            distortion.k1 = x;
        }
        if let Some(x) = k.get(1).and_then(serde_json::Value::as_f64) {
            distortion.k2 = x;
        }
        if let Some(x) = k.get(2).and_then(serde_json::Value::as_f64) {
            distortion.k3 = x;
        }
        if let Some(x) = k.get(3).and_then(serde_json::Value::as_f64) {
            distortion.k4 = x;
        }
        if let Some(x) = k.get(4).and_then(serde_json::Value::as_f64) {
            distortion.k5 = x;
        }
        if let Some(x) = k.get(5).and_then(serde_json::Value::as_f64) {
            distortion.k6 = x;
        }
    }
    if let Some(x) = v.get("k1").and_then(serde_json::Value::as_f64) {
        distortion.k1 = x;
    }
    if let Some(x) = v.get("k2").and_then(serde_json::Value::as_f64) {
        distortion.k2 = x;
    }
    if let Some(x) = v.get("k3").and_then(serde_json::Value::as_f64) {
        distortion.k3 = x;
    }
    if let Some(x) = v.get("k4").and_then(serde_json::Value::as_f64) {
        distortion.k4 = x;
    }
    if let Some(x) = v.get("k5").and_then(serde_json::Value::as_f64) {
        distortion.k5 = x;
    }
    if let Some(x) = v.get("k6").and_then(serde_json::Value::as_f64) {
        distortion.k6 = x;
    }
    if let Some(x) = v.get("p1").and_then(serde_json::Value::as_f64) {
        distortion.p1 = x;
    }
    if let Some(x) = v.get("p2").and_then(serde_json::Value::as_f64) {
        distortion.p2 = x;
    }

    Ok(CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx,
            fy,
            cx,
            cy,
            skew,
        },
        distortion,
        undistort_iters: 20,
        lens_model,
    })
}

fn load_rig_manifest(path: &str, halvings: usize) -> Result<Vec<CameraManifest>, BoxError> {
    let manifest_dir = Path::new(path).parent().unwrap_or_else(|| Path::new("."));
    let json: serde_json::Value = serde_json::from_reader(BufReader::new(File::open(path)?))?;
    let list = json
        .get("cameras")
        .and_then(serde_json::Value::as_array)
        .ok_or("rig manifest missing `cameras` array")?;
    if list.is_empty() {
        return Err("rig manifest has no cameras".into());
    }

    let resolve_path = |raw_path: &str| -> PathBuf {
        let p = Path::new(raw_path);
        if p.is_absolute() {
            p.to_path_buf()
        } else {
            manifest_dir.join(p)
        }
    };

    let mut cameras = Vec::with_capacity(list.len());
    for entry in list {
        let name = entry
            .get("name")
            .and_then(serde_json::Value::as_str)
            .ok_or("camera missing `name`")?
            .to_owned();
        let width = entry["width"]
            .as_u64()
            .ok_or_else(|| format!("camera `{name}` missing `width`"))?
            as usize;
        let height = entry["height"]
            .as_u64()
            .ok_or_else(|| format!("camera `{name}` missing `height`"))?
            as usize;
        let full_cal = parse_calibration(&entry["calibration"], &name)?;
        let sweep_cal = full_cal.halved(halvings as u32);
        let sweep_w = width >> halvings;
        let sweep_h = height >> halvings;
        if sweep_w < 4 || sweep_h < 4 {
            return Err(format!(
                "camera `{name}` sweep size {sweep_w}x{sweep_h} too small for halvings={halvings}"
            )
            .into());
        }
        let rig_from_camera = parse_se3(
            &entry["rig_from_camera"],
            &format!("{name}.rig_from_camera"),
        )?;

        let source = if let Some(dir) = entry
            .get("frames_dir")
            .and_then(serde_json::Value::as_str)
            .filter(|s| !s.is_empty())
        {
            FrameSource::FramesDir {
                dir: resolve_path(dir),
            }
        } else if let Some(raw) = entry
            .get("raw")
            .and_then(serde_json::Value::as_str)
            .filter(|s| !s.is_empty())
        {
            let frame_bytes = width * height;
            let mut files = Vec::new();
            for part in raw.split(',').filter(|s| !s.is_empty()) {
                let p = resolve_path(part);
                let len = fs::metadata(&p)?.len() as usize;
                let count = len / frame_bytes;
                files.push((p, count));
            }
            FrameSource::Raw { files, frame_bytes }
        } else {
            return Err(
                format!("camera `{name}` must specify either `frames_dir` or `raw`").into(),
            );
        };

        let pose_list = entry
            .get("poses")
            .and_then(serde_json::Value::as_array)
            .ok_or_else(|| format!("camera `{name}` missing `poses` array"))?;
        let mut poses = HashMap::with_capacity(pose_list.len());
        for p in pose_list {
            let frame = p["frame"]
                .as_u64()
                .ok_or_else(|| format!("camera `{name}` pose missing `frame`"))?
                as usize;
            let se3 = parse_se3(p, &format!("{name}.poses[{frame}]"))?;
            poses.insert(frame, se3);
        }

        cameras.push(CameraManifest {
            name,
            width,
            height,
            full_cal,
            sweep_cal,
            sweep_w,
            sweep_h,
            rig_from_camera,
            source,
            poses,
        });
    }
    Ok(cameras)
}

/// Bounded per-camera frame cache storing already-halved greyscale frames.
struct FrameCache {
    entries: BTreeMap<usize, Vec<u8>>,
    scratch_raw: Vec<u8>,
    scratch_half: Vec<u8>,
}

impl FrameCache {
    fn new() -> Self {
        Self {
            entries: BTreeMap::new(),
            scratch_raw: Vec::new(),
            scratch_half: Vec::new(),
        }
    }

    /// Drops frames strictly older than `min_keep_frame` to keep memory bounded.
    fn prune_before(&mut self, min_keep_frame: usize) {
        self.entries.retain(|&f, _| f >= min_keep_frame);
    }

    fn load_halved(
        &mut self,
        cam: &CameraManifest,
        frame: usize,
        halvings: usize,
    ) -> Result<Option<&[u8]>, BoxError> {
        if self.entries.contains_key(&frame) {
            return Ok(self.entries.get(&frame).map(Vec::as_slice));
        }

        let loaded = match &cam.source {
            FrameSource::Raw { files, frame_bytes } => {
                let mut rem = frame;
                let mut found = None;
                for (path, count) in files {
                    if rem < *count {
                        found = Some((path, rem));
                        break;
                    }
                    rem -= *count;
                }
                let Some((path, local_idx)) = found else {
                    return Ok(None);
                };
                self.scratch_raw.resize(*frame_bytes, 0);
                let mut f = File::open(path)?;
                f.seek(SeekFrom::Start((local_idx * frame_bytes) as u64))?;
                f.read_exact(&mut self.scratch_raw)?;
                true
            }
            FrameSource::FramesDir { dir } => {
                let candidates = [
                    dir.join(format!("f{frame:05}.png")),
                    dir.join(format!("{frame:05}.png")),
                    dir.join(format!("f{frame:05}.pgm")),
                    dir.join(format!("{frame:05}.pgm")),
                    dir.join(format!("f{frame:05}.jpg")),
                    dir.join(format!("{frame:05}.jpg")),
                ];
                let Some(path) = candidates.into_iter().find(|p| p.exists()) else {
                    return Ok(None);
                };
                let img = image::open(&path)?.into_luma8();
                if img.width() as usize != cam.width || img.height() as usize != cam.height {
                    return Err(format!(
                        "{}: expected {}x{}, got {}x{}",
                        path.display(),
                        cam.width,
                        cam.height,
                        img.width(),
                        img.height()
                    )
                    .into());
                }
                self.scratch_raw.clear();
                self.scratch_raw.extend_from_slice(img.as_raw());
                true
            }
        };

        if !loaded {
            return Ok(None);
        }

        let mut halved = Vec::new();
        downsample_halvings(
            BorrowedLuma::tight_grey(&self.scratch_raw, cam.width, cam.height)?,
            halvings,
            &mut self.scratch_half,
            &mut halved,
        )?;
        halved.shrink_to_fit();
        self.entries.insert(frame, halved);
        Ok(self.entries.get(&frame).map(Vec::as_slice))
    }

    fn get(&self, frame: usize) -> Option<&[u8]> {
        self.entries.get(&frame).map(Vec::as_slice)
    }
}

fn distance(a: &Se3Transform, b: &Se3Transform) -> f64 {
    let (p, q) = (a.translation, b.translation);
    ((p.x - q.x).powi(2) + (p.y - q.y).powi(2) + (p.z - q.z).powi(2)).sqrt()
}

fn axis_angle_deg(a: &Se3Transform, b: &Se3Transform) -> f64 {
    let (ma, mb) = (a.rotation.m, b.rotation.m);
    let cos = ma[0][2] * mb[0][2] + ma[1][2] * mb[1][2] + ma[2][2] * mb[2][2];
    cos.clamp(-1.0, 1.0).acos().to_degrees()
}

/// Selects up to `count` temporal frames of the same camera with 12–85 cm
/// baseline and < 25° optical-axis angle, ranked closest to 35 cm.
fn pick_temporal(
    key_pose: &Se3Transform,
    candidates: impl Iterator<Item = (usize, Se3Transform)>,
    count: usize,
) -> Vec<usize> {
    if count == 0 {
        return Vec::new();
    }
    let mut fit: Vec<(f64, usize)> = candidates
        .filter_map(|(frame, pose)| {
            let d = distance(key_pose, &pose);
            ((0.12..=0.85).contains(&d) && axis_angle_deg(key_pose, &pose) < 25.0)
                .then_some(((d - 0.35).abs(), frame))
        })
        .collect();
    fit.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    fit.into_iter().take(count).map(|(_, f)| f).collect()
}

fn select_temporal_frames(
    cam: &CameraManifest,
    key_frame: usize,
    key_pose: &Se3Transform,
    window: usize,
    temporal_views: usize,
    causal: bool,
) -> Vec<usize> {
    if temporal_views == 0 {
        return Vec::new();
    }
    let lo = key_frame.saturating_sub(window);
    let hi = key_frame.saturating_add(window);
    let before = cam
        .poses
        .iter()
        .filter(|&(&f, _)| f >= lo && f < key_frame)
        .map(|(&f, &p)| (f, p));
    if causal {
        return pick_temporal(key_pose, before, temporal_views);
    }
    let after = cam
        .poses
        .iter()
        .filter(|&(&f, _)| f > key_frame && f <= hi)
        .map(|(&f, &p)| (f, p));
    let half = temporal_views.div_ceil(2);
    let mut chosen = pick_temporal(key_pose, before, half);
    let rem = temporal_views.saturating_sub(chosen.len());
    chosen.extend(pick_temporal(key_pose, after, rem));
    if chosen.len() < temporal_views {
        // Fill any remaining slots from whichever side had more valid frames.
        let need = temporal_views - chosen.len();
        let all = cam
            .poses
            .iter()
            .filter(|&(&f, _)| f >= lo && f <= hi && f != key_frame && !chosen.contains(&f))
            .map(|(&f, &p)| (f, p));
        chosen.extend(pick_temporal(key_pose, all, need));
    }
    chosen
}

fn fusion_weights(
    map: &DepthMap,
    agreeing: Option<&[u8]>,
    depth_weight: f32,
    confidence_weight: bool,
) -> Vec<f32> {
    let mut out = vec![0.0f32; map.depth.len()];
    if let Some(ag) = agreeing {
        // Multi-view consistency + local inverse-depth planarity weighting in [0, 1]:
        // - Smooth interior planar pixels (linear in 1/z across 4-neighbours) verified
        //   by >= 2 independent views receive full certainty with linear range decay,
        //   preserving grazing-angle floors and flat walls at fine TSDF resolutions.
        // - Edge/discontinuity or single-view pixels are sharply attenuated so flying
        //   silhouette halos and underground bleeds stay below TSDF `min_weight`.
        let w_img = map.width();
        let h_img = map.height();
        let depth = &map.depth;
        for y in 0..h_img {
            let row = y * w_img;
            for x in 0..w_img {
                let i = row + x;
                let z = depth[i];
                if z.is_nan() || z <= 0.0 {
                    continue;
                }
                let n_agree = ag.get(i).copied().unwrap_or(0);
                if n_agree == 0 {
                    continue;
                }
                // Check local planarity in inverse depth (exact for any 3D plane,
                // including grazing horizontal floors and oblique walls) and
                // measure surface grazing obliquity from smooth depth slope.
                let inv_z = 1.0 / z;
                let (planar_interior, rel_grad) =
                    if x > 0 && x + 1 < w_img && y > 0 && y + 1 < h_img {
                        let zl = depth[i - 1];
                        let zr = depth[i + 1];
                        let zu = depth[i - w_img];
                        let zd = depth[i + w_img];
                        if zl > 0.0 && zr > 0.0 && zu > 0.0 && zd > 0.0 {
                            let curv_x = (1.0 / zl + 1.0 / zr - 2.0 * inv_z).abs();
                            let curv_y = (1.0 / zu + 1.0 / zd - 2.0 * inv_z).abs();
                            let jump_ok = (zl - z).abs() <= 0.08 * z
                                && (zr - z).abs() <= 0.08 * z
                                && (zu - z).abs() <= 0.14 * z
                                && (zd - z).abs() <= 0.14 * z;
                            let is_planar =
                                jump_ok && curv_x <= 0.04 * inv_z && curv_y <= 0.06 * inv_z;
                            let gx = (zr - zl).abs() * (0.5 * inv_z);
                            let gy = (zd - zu).abs() * (0.5 * inv_z);
                            (is_planar, gx.max(gy))
                        } else {
                            (false, 0.0)
                        }
                    } else {
                        (false, 0.0)
                    };
                let conf = map.confidence[i];
                let mut w = if planar_interior {
                    // Grazing planar surfaces verified by >=2 independent views
                    // project fewer rays per voxel than fronto-parallel walls;
                    // compensate gently by smooth depth slope (`rel_grad`).
                    let grazing_boost = if n_agree >= 2 {
                        1.0 + ((rel_grad - 0.012) / 0.038).clamp(0.0, 1.0) * 1.5
                    } else {
                        1.0
                    };
                    match n_agree {
                        1 => {
                            let base = if confidence_weight {
                                conf.clamp(0.35, 1.0)
                            } else {
                                1.0
                            };
                            (0.16 * base).min(0.16)
                        }
                        2 => 0.90 * grazing_boost,
                        _ => 1.0 * grazing_boost,
                    }
                } else {
                    // Silhouette / depth-discontinuity pixel: require strong multi-view
                    // confirmation to prevent halo extrusion and underground bleed.
                    let base = if confidence_weight {
                        conf.clamp(0.35, 1.0)
                    } else {
                        1.0
                    };
                    match n_agree {
                        1 => 0.12 * base,
                        2 => 0.40 * base,
                        _ => 0.70 * base,
                    }
                };
                if depth_weight > 0.0 {
                    let ratio = (depth_weight / z).min(1.0);
                    w *= if planar_interior && n_agree >= 2 {
                        ratio
                    } else {
                        ratio * ratio
                    };
                }
                out[i] = w;
            }
        }
        return out;
    }
    for (dst, (&z, &conf)) in out.iter_mut().zip(map.depth.iter().zip(&map.confidence)) {
        if z.is_nan() || z <= 0.0 {
            continue;
        }
        let mut w = if confidence_weight {
            conf.max(0.30)
        } else {
            1.0
        };
        if depth_weight > 0.0 {
            w *= ((depth_weight / z).powi(2)).min(1.0);
        }
        *dst = w;
    }
    let (sum, count) = out
        .iter()
        .filter(|w| **w > 0.0)
        .fold((0.0f64, 0usize), |(s, n), &w| (s + f64::from(w), n + 1));
    if count > 0 && sum > 0.0 {
        // Normalize frame weights while strictly capping each individual pixel
        // at 1.0 so any `min_weight > 1.0` requires >= 2 agreeing observations
        // (eliminating single-frame floating ghosts without starving floor/far pixels).
        let scale = (count as f64 / sum) as f32;
        out.iter_mut().for_each(|w| *w = (*w * scale).min(1.0));
    }
    out
}

fn write_depth_pgm(path: &Path, map: &DepthMap) -> Result<(), BoxError> {
    let mut out = format!("P5\n{} {}\n65535\n", map.width(), map.height()).into_bytes();
    out.reserve(map.depth.len() * 2);
    for &d in &map.depth {
        let mm = if d > 0.0 && d.is_finite() {
            (f64::from(d) * 1000.0).round().clamp(0.0, 65535.0) as u16
        } else {
            0
        };
        out.extend_from_slice(&mm.to_be_bytes());
    }
    fs::write(path, out)?;
    Ok(())
}

fn write_views_pgm(path: &Path, map: &DepthMap) -> Result<(), BoxError> {
    let mut out = format!("P5\n{} {}\n255\n", map.width(), map.height()).into_bytes();
    out.extend_from_slice(&map.views);
    fs::write(path, out)?;
    Ok(())
}

fn append_mesh(mesh: &mut TriangleMesh, piece: &TriangleMesh) {
    let offset = mesh.positions.len() as u32;
    mesh.positions.extend_from_slice(&piece.positions);
    mesh.normals.extend_from_slice(&piece.normals);
    mesh.grey.extend_from_slice(&piece.grey);
    mesh.triangles.extend(
        piece
            .triangles
            .iter()
            .map(|t| [t[0] + offset, t[1] + offset, t[2] + offset]),
    );
}

struct ManagedVolume {
    volume: TsdfVolume,
    extractor: MeshExtractor,
    frozen: TriangleMesh,
    frozen_submap: Vec<u32>,
    submaps: usize,
    piece: TriangleMesh,
}

impl ManagedVolume {
    fn new(cfg: TsdfConfig) -> Result<Self, BoxError> {
        Ok(Self {
            volume: TsdfVolume::new(cfg).map_err(|e| format!("{e:?}"))?,
            extractor: MeshExtractor::new(),
            frozen: TriangleMesh::default(),
            frozen_submap: Vec::new(),
            submaps: 0,
            piece: TriangleMesh::default(),
        })
    }

    fn freeze_submap(&mut self, min_weight: f32) {
        self.extractor.extract(
            &self.volume,
            &ExtractionConfig { min_weight },
            &mut self.piece,
        );
        append_mesh(&mut self.frozen, &self.piece);
        self.frozen_submap
            .resize(self.frozen.positions.len(), self.submaps as u32);
        self.volume.release();
        self.extractor = MeshExtractor::new();
        self.submaps += 1;
    }

    fn finish(
        mut self,
        voxel: f32,
        min_weight: f32,
        min_component: usize,
    ) -> (TriangleMesh, usize, usize) {
        let blocks = self.volume.block_count();
        let mem_bytes = self.volume.memory_bytes();
        let mut mesh = TriangleMesh::default();
        self.extractor
            .extract(&self.volume, &ExtractionConfig { min_weight }, &mut mesh);
        let final_verts = mesh.positions.len();
        append_mesh(&mut mesh, &self.frozen);
        let mut submap = vec![self.submaps as u32; final_verts];
        submap.extend_from_slice(&self.frozen_submap);
        let post = PostConfig {
            min_component,
            ..PostConfig::default()
        };
        let _ = post_process(&mut mesh, &mut submap, voxel, &post);
        (mesh, blocks, mem_bytes)
    }
}

#[derive(Default)]
struct CameraStats {
    frames_swept: usize,
    raw_cov_sum: f64,
    filt_cov_sum: f64,
    valid_px_total: u64,
    views_sum_total: u64,
    multi_view_px_total: u64,
    siblings_used_sum: usize,
    temporal_used_sum: usize,
    sweep_ms: Vec<f64>,
    consistency_ms_total: f64,
    integrate_ms_total: f64,
}

fn median(values: &[f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mut s = values.to_vec();
    s.sort_by(f64::total_cmp);
    s[s.len() / 2]
}

struct FloorMeshStats {
    floor_vertices: usize,
    floor_vertex_fraction: f64,
    floor_abs_z_median_m: f64,
    floor_abs_z_p90_m: f64,
    underground_vertices: usize,
    high_vertices: usize,
}

fn floor_mesh_stats(mesh: &TriangleMesh) -> FloorMeshStats {
    let total = mesh.positions.len();
    let mut floor_abs_z = Vec::new();
    let mut underground = 0usize;
    let mut high = 0usize;
    for p in &mesh.positions {
        let z = f64::from(p[2]);
        if (-0.10..=0.08).contains(&z) {
            floor_abs_z.push(z.abs());
        } else if z < -0.10 {
            underground += 1;
        } else if z > 2.5 {
            high += 1;
        }
    }
    floor_abs_z.sort_by(f64::total_cmp);
    let floor_vertices = floor_abs_z.len();
    let floor_vertex_fraction = if total > 0 {
        floor_vertices as f64 / total as f64
    } else {
        0.0
    };
    let floor_abs_z_median_m = if floor_vertices > 0 {
        floor_abs_z[floor_vertices / 2]
    } else {
        0.0
    };
    let floor_abs_z_p90_m = if floor_vertices > 0 {
        floor_abs_z[(floor_vertices * 9 / 10).min(floor_vertices - 1)]
    } else {
        0.0
    };
    FloorMeshStats {
        floor_vertices,
        floor_vertex_fraction,
        floor_abs_z_median_m,
        floor_abs_z_p90_m,
        underground_vertices: underground,
        high_vertices: high,
    }
}

fn main() -> Result<(), BoxError> {
    let wall_start = Instant::now();
    let args = parse_args()?;
    let cameras = load_rig_manifest(&args.rig, args.halvings)?;
    let n_cams = cameras.len();

    let out_dir = PathBuf::from(&args.out_dir);
    fs::create_dir_all(&out_dir)?;
    for cam in &cameras {
        fs::create_dir_all(out_dir.join(&cam.name).join("depth"))?;
    }

    // 1. Discover overlapping-FOV pairs once at startup.
    let specs: Vec<RigCameraSpec> = cameras
        .iter()
        .map(|c| RigCameraSpec {
            calibration: c.sweep_cal,
            width: c.sweep_w,
            height: c.sweep_h,
            rig_from_camera: c.rig_from_camera,
        })
        .collect();
    let overlap_cfg = RigOverlapConfig {
        min_baseline_m: args.min_baseline,
        min_overlap: args.min_overlap,
        ..RigOverlapConfig::default()
    };
    let overlaps: Vec<RigOverlapPair> = discover_rig_overlaps(&specs, &overlap_cfg);
    eprintln!(
        "discovered {} overlapping camera pairs across {} cameras (halvings={}, no_siblings={}):",
        overlaps.len(),
        n_cams,
        args.halvings,
        args.no_siblings
    );
    for p in &overlaps {
        eprintln!(
            "  {} -> {}: baseline {:.3} m, axis {:.1} deg, overlap {:.1}%, tri {:.1} deg, score {:.4}",
            cameras[p.reference].name,
            cameras[p.neighbour].name,
            p.baseline_m,
            p.optical_axis_angle_rad.to_degrees(),
            p.overlap_fraction * 100.0,
            p.mean_triangulation_angle_rad.to_degrees(),
            p.stereo_score()
        );
    }

    let mut sibling_order: Vec<Vec<usize>> = vec![Vec::new(); n_cams];
    for p in &overlaps {
        sibling_order[p.reference].push(p.neighbour);
    }

    // Collect sorted union of posed frames in [start, end], then sample every key_every-th.
    let mut posed_frames_set = BTreeSet::new();
    for cam in &cameras {
        for &f in cam.poses.keys() {
            if f >= args.start && f <= args.end {
                posed_frames_set.insert(f);
            }
        }
    }
    let keyframes: Vec<usize> = posed_frames_set
        .into_iter()
        .step_by(args.key_every)
        .collect();
    eprintln!(
        "processing {} synchronized keyframes (key_every={}, range={}..={})",
        keyframes.len(),
        args.key_every,
        args.start,
        args.end
    );

    // Build shared PlaneSweepConfig template.
    let mut directions = [None; MAX_SWEEP_DIRECTIONS];
    for (slot, &d) in directions.iter_mut().zip(&args.sweep_dirs) {
        *slot = Some(d);
    }
    let sweep_cfg = PlaneSweepConfig {
        min_depth: args.min_depth,
        max_depth: args.max_depth,
        planes: args.planes,
        census_radius: args.census_radius,
        cost_radius: args.cost_radius,
        best_views: args.best_views,
        min_views: 1,
        paths: Some(if args.sgm_eight {
            SgmPaths::Eight
        } else {
            SgmPaths::Four
        }),
        p2: args.p2,
        min_margin: args.min_margin,
        grid_step: args.grid_step,
        plane_step: args.plane_step,
        directions,
        opposite: args.opposite,
        slanted_min_offset: (args.slanted_min_offset > 0.0).then_some(args.slanted_min_offset),
        slanted_max_offset: (args.slanted_max_offset > 0.0).then_some(args.slanted_max_offset),
        speckle_max_size: args.speckle_max_size,
        min_perp_baseline_m: args.min_perp_baseline,
        ..PlaneSweepConfig::default()
    };

    let fill_cfg = PlaneFillConfig {
        max_gradient: args.fill_max_gradient,
        confidence: args.fill_confidence,
        min_inlier_ratio: args.fill_min_inlier_ratio,
        max_brightness_delta: args.fill_max_brightness_delta,
        ..PlaneFillConfig::default()
    };
    // Share one PlaneSweep, PlaneFill, and ConsistencyFilter across all rig
    // cameras (Rays caches per-camera tables in O(1)), cutting ~4x scratch RAM.
    let mut sweep = PlaneSweep::new(sweep_cfg);
    let mut filler = PlaneFill::new(fill_cfg);
    let mut filter = ConsistencyFilter::new(ConsistencyConfig {
        max_reprojection_px: args.consistency_px,
        max_relative_depth: args.consistency_rel,
        min_views: 1,
        search_radius: args.consistency_radius,
    });
    let mut caches: Vec<FrameCache> = (0..n_cams).map(|_| FrameCache::new()).collect();
    let mut previous: Vec<VecDeque<(DepthMap, Se3Transform)>> =
        (0..n_cams).map(|_| VecDeque::new()).collect();
    let mut cam_stats: Vec<CameraStats> = (0..n_cams).map(|_| CameraStats::default()).collect();

    // Keep at least a 16 cm physical truncation band even at finer 2-3 cm voxels
    // so distant/grazing obstacles don't lose multi-view SDF overlap.
    let truncation = if args.truncation > 0.0 {
        args.truncation
    } else {
        (args.voxel * 4.0).max(0.16)
    };
    let tsdf_cfg = TsdfConfig {
        voxel_size: args.voxel,
        truncation,
        max_weight: args.max_weight,
        store_grey: true,
        ..TsdfConfig::default()
    };
    let mut shared_vol = ManagedVolume::new(tsdf_cfg)?;
    let mut cam_vols: Vec<ManagedVolume> = (0..n_cams)
        .map(|_| ManagedVolume::new(tsdf_cfg))
        .collect::<Result<_, _>>()?;

    let int_cfg = IntegrationConfig {
        min_depth: args.min_depth as f32,
        max_depth: args.max_depth as f32,
        free_space_carving: false,
        ..IntegrationConfig::default()
    };
    let carve_cfg = IntegrationConfig {
        free_space_carving: true,
        ..int_cfg
    };
    let mut integrator = TsdfIntegrator::new(int_cfg).map_err(|e| format!("{e:?}"))?;
    let mut carver = TsdfIntegrator::new(carve_cfg).map_err(|e| format!("{e:?}"))?;

    let mut agreeing = Vec::new();
    let mut shared_integrate_ms_total = 0.0f64;

    for (kf_idx, &frame) in keyframes.iter().enumerate() {
        // Prune frames outside the temporal window of the current keyframe.
        let min_keep = frame.saturating_sub(args.window);
        for cache in &mut caches {
            cache.prune_before(min_keep);
        }

        // Preload current keyframe's image for every posed camera at `frame`,
        // plus any selected temporal frames for each camera.
        let mut has_key_img = vec![false; n_cams];
        let mut temporal_chosen: Vec<Vec<usize>> = vec![Vec::new(); n_cams];
        for c in 0..n_cams {
            let Some(&pose) = cameras[c].poses.get(&frame) else {
                continue;
            };
            if caches[c]
                .load_halved(&cameras[c], frame, args.halvings)?
                .is_some()
            {
                has_key_img[c] = true;
            } else {
                continue;
            }
            let cand_temporal = select_temporal_frames(
                &cameras[c],
                frame,
                &pose,
                args.window,
                args.temporal_views,
                args.causal,
            );
            for tf in cand_temporal {
                if caches[c]
                    .load_halved(&cameras[c], tf, args.halvings)?
                    .is_some()
                {
                    temporal_chosen[c].push(tf);
                }
            }
        }

        // Step A: Run PlaneSweep (+ optional PlaneFill) for each camera at `frame`.
        let mut raw_maps: Vec<Option<DepthMap>> = vec![None; n_cams];
        for c in 0..n_cams {
            if !has_key_img[c] {
                continue;
            }
            let key_pose = cameras[c].poses[&frame];
            let mut neighbours: Vec<SweepView<'_>> = Vec::new();
            let mut siblings_used = 0usize;
            if !args.no_siblings {
                for &sib in &sibling_order[c] {
                    if siblings_used >= args.max_siblings || neighbours.len() >= MAX_SWEEP_VIEWS {
                        break;
                    }
                    if !has_key_img[sib] {
                        continue;
                    }
                    if let (Some(img), Some(&sib_pose)) =
                        (caches[sib].get(frame), cameras[sib].poses.get(&frame))
                    {
                        neighbours.push(SweepView::with_calibration(
                            BorrowedLuma::tight_grey(
                                img,
                                cameras[sib].sweep_w,
                                cameras[sib].sweep_h,
                            )?,
                            sib_pose,
                            &cameras[sib].sweep_cal,
                        ));
                        siblings_used += 1;
                    }
                }
            }
            let mut temporal_used = 0usize;
            for &tf in &temporal_chosen[c] {
                if neighbours.len() >= MAX_SWEEP_VIEWS {
                    break;
                }
                if let (Some(img), Some(&tpose)) = (caches[c].get(tf), cameras[c].poses.get(&tf)) {
                    neighbours.push(SweepView::new(
                        BorrowedLuma::tight_grey(img, cameras[c].sweep_w, cameras[c].sweep_h)?,
                        tpose,
                    ));
                    temporal_used += 1;
                }
            }
            if neighbours.is_empty() {
                continue;
            }

            let key_grey = caches[c].get(frame).ok_or("missing keyframe grey")?;
            let make_ref = || -> Result<SweepView<'_>, BoxError> {
                Ok(SweepView::new(
                    BorrowedLuma::tight_grey(key_grey, cameras[c].sweep_w, cameras[c].sweep_h)?,
                    key_pose,
                ))
            };
            let mut map = DepthMap::new();
            let t0 = Instant::now();
            if args.coarse_band > 0 {
                sweep.compute_coarse_to_fine(
                    &cameras[c].sweep_cal,
                    make_ref()?,
                    &neighbours,
                    &mut map,
                    args.coarse_band,
                    args.coarse_halvings,
                    args.coarse_planes,
                )?;
            } else {
                sweep.compute(&cameras[c].sweep_cal, make_ref()?, &neighbours, &mut map)?;
            }
            if args.fill_planes {
                let _ = filler.fill(
                    &cameras[c].sweep_cal,
                    make_ref()?,
                    &neighbours,
                    (args.min_depth, args.max_depth),
                    &mut map,
                )?;
            }
            let sweep_ms = t0.elapsed().as_secs_f64() * 1e3;
            let st = &mut cam_stats[c];
            st.frames_swept += 1;
            st.raw_cov_sum += map.coverage();
            st.siblings_used_sum += siblings_used;
            st.temporal_used_sum += temporal_used;
            st.sweep_ms.push(sweep_ms);
            raw_maps[c] = Some(map);
        }

        // Step B: Cross-camera + temporal geometric consistency filtering.
        let mut filtered_maps: Vec<Option<DepthMap>> = raw_maps.clone();
        let mut agreeing_maps: Vec<Option<Vec<u8>>> = vec![None; n_cams];
        if args.consistency_rel > 0.0 {
            for c in 0..n_cams {
                let Some(mut filt) = filtered_maps[c].take() else {
                    continue;
                };
                let key_pose = cameras[c].poses[&frame];
                let mut others: Vec<PosedDepth<'_>> = Vec::new();
                if !args.no_siblings {
                    for s in 0..n_cams {
                        if s == c {
                            continue;
                        }
                        if let (Some(sib_map), Some(&sib_pose)) =
                            (raw_maps[s].as_ref(), cameras[s].poses.get(&frame))
                        {
                            others.push(PosedDepth::with_calibration(
                                sib_map,
                                sib_pose,
                                &cameras[s].sweep_cal,
                            ));
                        }
                    }
                }
                for (prev_map, prev_pose) in &previous[c] {
                    others.push(PosedDepth::new(prev_map, *prev_pose));
                }
                if !others.is_empty() {
                    let t0 = Instant::now();
                    filter.apply(
                        &cameras[c].sweep_cal,
                        &mut filt,
                        key_pose,
                        &others,
                        &mut agreeing,
                    )?;
                    cam_stats[c].consistency_ms_total += t0.elapsed().as_secs_f64() * 1e3;
                    if args.agreeing_weight {
                        agreeing_maps[c] = Some(agreeing.clone());
                    }
                }
                filtered_maps[c] = Some(filt);
            }
        }

        for c in 0..n_cams {
            if let Some(raw) = raw_maps[c].take() {
                let key_pose = cameras[c].poses[&frame];
                previous[c].push_back((raw, key_pose));
                if previous[c].len() > 2 {
                    previous[c].pop_front();
                }
            }
        }

        // Step C: Write PGMs and fuse into shared + per-camera TSDF volumes.
        let carve = args.carving && args.carve_every > 0 && kf_idx.is_multiple_of(args.carve_every);
        for c in 0..n_cams {
            let Some(map) = filtered_maps[c].as_ref() else {
                continue;
            };
            let key_pose = cameras[c].poses[&frame];
            let key_grey = caches[c].get(frame).ok_or("missing keyframe grey")?;

            let st = &mut cam_stats[c];
            st.filt_cov_sum += map.coverage();
            for (&d, &v) in map.depth.iter().zip(&map.views) {
                if d > 0.0 {
                    st.valid_px_total += 1;
                    st.views_sum_total += u64::from(v);
                    if v >= 2 {
                        st.multi_view_px_total += 1;
                    }
                }
            }

            let depth_dir = out_dir.join(&cameras[c].name).join("depth");
            write_depth_pgm(&depth_dir.join(format!("depth_{frame:05}.pgm")), map)?;
            write_views_pgm(&depth_dir.join(format!("views_{frame:05}.pgm")), map)?;

            let ag_slice = if args.agreeing_weight {
                agreeing_maps[c].as_deref()
            } else {
                None
            };
            let weights = (args.depth_weight > 0.0 || args.confidence_weight || ag_slice.is_some())
                .then(|| fusion_weights(map, ag_slice, args.depth_weight, args.confidence_weight));
            let depth_img = DepthImage::tight(&map.depth, cameras[c].sweep_w, cameras[c].sweep_h)
                .and_then(|d| {
                    if let Some(w) = &weights {
                        d.with_weight(w)
                    } else {
                        Ok(d)
                    }
                })
                .and_then(|d| d.with_grey(key_grey, cameras[c].sweep_w))
                .map_err(|e| format!("{e:?}"))?;

            let which = if carve { &mut carver } else { &mut integrator };
            let t0 = Instant::now();
            which
                .integrate(
                    &mut shared_vol.volume,
                    &depth_img,
                    &cameras[c].sweep_cal,
                    &key_pose,
                )
                .map_err(|e| format!("{e:?}"))?;
            shared_integrate_ms_total += t0.elapsed().as_secs_f64() * 1e3;

            let t1 = Instant::now();
            which
                .integrate(
                    &mut cam_vols[c].volume,
                    &depth_img,
                    &cameras[c].sweep_cal,
                    &key_pose,
                )
                .map_err(|e| format!("{e:?}"))?;
            cam_stats[c].integrate_ms_total += t1.elapsed().as_secs_f64() * 1e3;
        }

        if args.submap_keyframes > 0 && (kf_idx + 1).is_multiple_of(args.submap_keyframes) {
            shared_vol.freeze_submap(args.min_weight);
            for vol in &mut cam_vols {
                vol.freeze_submap(args.min_weight);
            }
        }
    }

    // Release sweep/fill/filter/frame scratch before mesh extraction to minimize peak RSS.
    drop(sweep);
    drop(filler);
    drop(filter);
    drop(caches);
    drop(previous);
    drop(integrator);
    drop(carver);

    // Extract & write combined mesh + per-camera meshes.
    let mesh_start = Instant::now();
    let (combined_mesh, combined_blocks, combined_mem_bytes) =
        shared_vol.finish(args.voxel, args.min_weight, args.min_component);
    let combined_ply_path = out_dir.join("combined_dense.ply");
    let mut ply_buf = Vec::new();
    write_mesh_ply(&combined_mesh, PlyFormat::BinaryLittleEndian, &mut ply_buf);
    fs::write(&combined_ply_path, &ply_buf)?;
    let combined_mesh_ms = mesh_start.elapsed().as_secs_f64() * 1e3;
    let combined_floor = floor_mesh_stats(&combined_mesh);

    let mut cam_summaries = Vec::with_capacity(n_cams);
    for (c, cam_vol) in cam_vols.into_iter().enumerate() {
        let (mesh, blocks, mem_bytes) =
            cam_vol.finish(args.voxel, args.min_weight, args.min_component);
        let cam_floor = floor_mesh_stats(&mesh);
        let ply_path = out_dir.join(&cameras[c].name).join("dense.ply");
        ply_buf.clear();
        write_mesh_ply(&mesh, PlyFormat::BinaryLittleEndian, &mut ply_buf);
        fs::write(&ply_path, &ply_buf)?;

        let st = &cam_stats[c];
        let denom = st.frames_swept.max(1) as f64;
        let mean_views = if st.valid_px_total > 0 {
            st.views_sum_total as f64 / st.valid_px_total as f64
        } else {
            0.0
        };
        let multi_view_frac = if st.valid_px_total > 0 {
            st.multi_view_px_total as f64 / st.valid_px_total as f64
        } else {
            0.0
        };
        eprintln!(
            "camera {}: {} kf, raw_cov {:.1}%, filt_cov {:.1}%, multi_view {:.1}%, mean_views {:.2}, sibs {:.1}, temp {:.1}, sweep_med {:.0} ms, mesh {} v / {} tri (floor {} v = {:.1}%, |z| med {:.3} m / p90 {:.3} m)",
            cameras[c].name,
            st.frames_swept,
            st.raw_cov_sum / denom * 100.0,
            st.filt_cov_sum / denom * 100.0,
            multi_view_frac * 100.0,
            mean_views,
            st.siblings_used_sum as f64 / denom,
            st.temporal_used_sum as f64 / denom,
            median(&st.sweep_ms),
            mesh.positions.len(),
            mesh.triangles.len(),
            cam_floor.floor_vertices,
            cam_floor.floor_vertex_fraction * 100.0,
            cam_floor.floor_abs_z_median_m,
            cam_floor.floor_abs_z_p90_m,
        );
        cam_summaries.push(serde_json::json!({
            "name": cameras[c].name,
            "full_size": [cameras[c].width, cameras[c].height],
            "sweep_size": [cameras[c].sweep_w, cameras[c].sweep_h],
            "lens_model": format!("{:?}", cameras[c].full_cal.lens_model),
            "frames_swept": st.frames_swept,
            "mean_raw_coverage": st.raw_cov_sum / denom,
            "mean_filtered_coverage": st.filt_cov_sum / denom,
            "mean_views_per_valid_pixel": mean_views,
            "multi_view_pixel_fraction": multi_view_frac,
            "mean_siblings_used": st.siblings_used_sum as f64 / denom,
            "mean_temporal_used": st.temporal_used_sum as f64 / denom,
            "sweep_ms_median": median(&st.sweep_ms),
            "sweep_ms_total": st.sweep_ms.iter().sum::<f64>(),
            "consistency_ms_total": st.consistency_ms_total,
            "integrate_ms_total": st.integrate_ms_total,
            "volume_blocks": blocks,
            "volume_memory_mb": mem_bytes as f64 / 1e6,
            "mesh_vertices": mesh.positions.len(),
            "mesh_triangles": mesh.triangles.len(),
            "floor_vertices": cam_floor.floor_vertices,
            "floor_vertex_fraction": cam_floor.floor_vertex_fraction,
            "floor_abs_z_median_m": cam_floor.floor_abs_z_median_m,
            "floor_abs_z_p90_m": cam_floor.floor_abs_z_p90_m,
            "underground_vertices": cam_floor.underground_vertices,
            "high_vertices": cam_floor.high_vertices,
            "ply": ply_path.display().to_string(),
        }));
    }

    let mesh_total_ms = mesh_start.elapsed().as_secs_f64() * 1e3;
    let sweep_total_ms: f64 = cam_stats
        .iter()
        .flat_map(|s| s.sweep_ms.iter().copied())
        .sum();
    let consistency_total_ms: f64 = cam_stats.iter().map(|s| s.consistency_ms_total).sum();
    let integrate_total_ms =
        shared_integrate_ms_total + cam_stats.iter().map(|s| s.integrate_ms_total).sum::<f64>();
    let total_wall_s = wall_start.elapsed().as_secs_f64();

    let overlap_json: Vec<serde_json::Value> = overlaps
        .iter()
        .map(|p| {
            serde_json::json!({
                "reference": cameras[p.reference].name,
                "neighbour": cameras[p.neighbour].name,
                "reference_index": p.reference,
                "neighbour_index": p.neighbour,
                "baseline_m": p.baseline_m,
                "optical_axis_angle_deg": p.optical_axis_angle_rad.to_degrees(),
                "overlap_fraction": p.overlap_fraction,
                "mean_triangulation_angle_deg": p.mean_triangulation_angle_rad.to_degrees(),
                "stereo_score": p.stereo_score(),
            })
        })
        .collect();

    let summary = serde_json::json!({
        "rig": args.rig,
        "keyframes": keyframes.len(),
        "config": {
            "halvings": args.halvings,
            "key_every": args.key_every,
            "window": args.window,
            "planes": args.planes,
            "min_depth": args.min_depth,
            "max_depth": args.max_depth,
            "voxel": args.voxel,
            "truncation": truncation,
            "best_views": args.best_views,
            "temporal_views": args.temporal_views,
            "max_siblings": args.max_siblings,
            "min_perp_baseline_m": args.min_perp_baseline,
            "grid_step": args.grid_step,
            "plane_step": args.plane_step,
            "coarse_band": args.coarse_band,
            "coarse_halvings": args.coarse_halvings,
            "coarse_planes": args.coarse_planes,
            "min_margin": args.min_margin,
            "speckle_max_size": args.speckle_max_size,
            "consistency_px": args.consistency_px,
            "consistency_rel": args.consistency_rel,
            "consistency_radius": args.consistency_radius,
            "slanted_min_offset": (args.slanted_min_offset > 0.0).then_some(args.slanted_min_offset),
            "slanted_max_offset": (args.slanted_max_offset > 0.0).then_some(args.slanted_max_offset),
            "fill_max_gradient": args.fill_max_gradient,
            "fill_confidence": args.fill_confidence,
            "fill_min_inlier_ratio": args.fill_min_inlier_ratio,
            "fill_max_brightness_delta": args.fill_max_brightness_delta,
            "depth_weight": args.depth_weight,
            "confidence_weight": args.confidence_weight,
            "carving": args.carving,
            "carve_every": args.carve_every,
            "min_weight": args.min_weight,
            "max_weight": args.max_weight,
            "submap_keyframes": args.submap_keyframes,
            "causal": args.causal,
            "no_siblings": args.no_siblings,
            "fill_planes": args.fill_planes,
            "sgm_eight": args.sgm_eight,
        },
        "overlaps": overlap_json,
        "cameras": cam_summaries,
        "combined": {
            "volume_blocks": combined_blocks,
            "volume_memory_mb": combined_mem_bytes as f64 / 1e6,
            "mesh_vertices": combined_mesh.positions.len(),
            "mesh_triangles": combined_mesh.triangles.len(),
            "floor_vertices": combined_floor.floor_vertices,
            "floor_vertex_fraction": combined_floor.floor_vertex_fraction,
            "floor_abs_z_median_m": combined_floor.floor_abs_z_median_m,
            "floor_abs_z_p90_m": combined_floor.floor_abs_z_p90_m,
            "underground_vertices": combined_floor.underground_vertices,
            "high_vertices": combined_floor.high_vertices,
            "mesh_ms": combined_mesh_ms,
            "integrate_ms_total": shared_integrate_ms_total,
            "ply": combined_ply_path.display().to_string(),
        },
        "timing_s": {
            "total_wall_s": total_wall_s,
            "sweep_total_s": sweep_total_ms / 1e3,
            "consistency_total_s": consistency_total_ms / 1e3,
            "integrate_total_s": integrate_total_ms / 1e3,
            "mesh_total_s": mesh_total_ms / 1e3,
        },
    });
    let summary_path = out_dir.join("summary.json");
    fs::write(&summary_path, serde_json::to_string_pretty(&summary)?)?;
    eprintln!(
        "combined mesh: {} vertices, {} triangles (floor {} v = {:.1}%, |z| med {:.3} m / p90 {:.3} m, underground {} v, >2.5m {} v; {} blocks, {:.1} MB) in {:.1} s wall; wrote {} and {}",
        combined_mesh.positions.len(),
        combined_mesh.triangles.len(),
        combined_floor.floor_vertices,
        combined_floor.floor_vertex_fraction * 100.0,
        combined_floor.floor_abs_z_median_m,
        combined_floor.floor_abs_z_p90_m,
        combined_floor.underground_vertices,
        combined_floor.high_vertices,
        combined_blocks,
        combined_mem_bytes as f64 / 1e6,
        total_wall_s,
        combined_ply_path.display(),
        summary_path.display(),
    );
    Ok(())
}
