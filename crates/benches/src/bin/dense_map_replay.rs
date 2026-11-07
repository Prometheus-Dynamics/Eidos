//! Dense reconstruction of a recorded single-camera video from its camera
//! poses: multi-view depth (`eidos-depth`) fused into a TSDF volume
//! (`eidos-reconstruction`).
//!
//! ```text
//! dense_map_replay MAP_JSON RAW[,RAW] WIDTH HEIGHT [--out dense.json]
//!     [--key-every 6] [--window 45] [--voxel 0.04] [--min-depth 0.3]
//!     [--max-depth 6] [--planes 64] [--causal] [--snap-every 5]
//!     [--halvings 1] [--sweep-dirs up,x,z] [--sweep-combine cost|margin]
//!     [--fill-planes] [--depth-dir DIR] [--sweep-repeat N] [--views N] [--coarse-band N]
//!     [--start N] [--end N]   (frames read but not used outside N..N)
//! ```
//!
//! `--halvings N` sweeps frames at `1/2^N` size. `--sweep-dirs` adds plane
//! families along scene directions in the map frame (`up`, `down`, `x`,
//! `z`), each swept in both orientations besides the fronto-parallel one;
//! `--sweep-combine` picks a pixel's plane across the families by least
//! aggregated cost (`cost`, the default) or by the largest margin
//! (`margin`). `--fill-planes` fills textureless regions from a plane
//! (`PlaneFill`) where the neighbour views agree. `--depth-dir DIR` writes
//! each keyframe's depth as 16-bit PGM (mm, 0 for none) at sweep size.
//! `--sweep-repeat N` runs each keyframe's sweep N times and reports the
//! fastest (timing only; the depth is the same every run).
//!
//! With the `gpu` feature, `--backend gpu` runs each keyframe's sweep on the
//! GPU (`eidos_daedalus::gpu::GpuSweep`, submitted and waited for), and
//! `--compare-sweep` runs both and prints per keyframe how many of the CPU
//! sweep's valid pixels the GPU's depth matches within one plane step in
//! inverse depth (`sweep_compare`), with the totals at the end. The sweep the
//! run continues with is `--backend`'s. `sweep_ms` is then the GPU path's
//! wall time (submit, wait and copy out) and `gpu_ms` its submit-to-ready.
//! `--gpu-form fragment|compute` picks the GPU sweep's form (fragment
//! passes by default) and `--gpu-sgm lanes|lines` its aggregation kernel
//! (the device's own by default); `--gpu-profile` prints its GPU time per stage
//! (timestamp queries). `--gpu-tsdf` runs the TSDF voxel update on the GPU
//! (`GpuTsdf`; the CPU walks the image and allocates), the updated blocks
//! read back after each keyframe for the bench's meshes.
//!
//! With the `stage-metrics` feature, `--stage-metrics OUT.csv` writes the
//! per-stage hardware counters, allocations and analytic bytes of the run
//! (`docs/stage-metrics.md`): each keyframe (`dense.keyframe`) with its
//! steps (`sweep`, `consistency`, `integrate`, ...) and the sweep's stages
//! (`sweep.planes`, `sweep.aggregate`, ...) inside them, and the frames'
//! halving (`read frame`); per-frame columns are per keyframe.
//!
//! `MAP_JSON` is the output of `live_map_replay` (its `live` poses) or of
//! `tag_map_replay` (its `smoothed` poses), with the camera it calibrated.
//! The frames are halved (`downsample_half`, `half_calibration`). Every
//! `--key-every`-th posed frame is a keyframe; its depth comes from a plane
//! sweep against up to four posed frames within `--window` frames of it,
//! chosen 10 to 80 cm away (two before and two after it, or four before with
//! `--causal`, which uses only frames up to the keyframe as a live system
//! would). With `--consistency REL`, only depths that one of the two
//! previous keyframes' depth maps agrees with (`ConsistencyFilter`, within 3
//! px and `REL` relative depth) are kept. The depth, weighted by its
//! confidence with `--confidence-weight` (else each depth counts once) and
//! with the frame's grey, is integrated into the volume. Surfaces are taken where the accumulated
//! weight is at least `--min-weight` (2: seen by two keyframes; 3 before). Every `--snap-every` keyframes the surface
//! is sampled (`extract_surface_points`) and each new surface voxel is kept
//! with the frame it first appeared at, so a viewer can show the space fill
//! in. At the end the surface is meshed (marching cubes) and written as
//! binary PLY next to the JSON, which also holds a quarter-size inverse
//! depth PNG per keyframe and the times of every step.

use eidos_frame::BorrowedLuma;
use std::collections::{HashMap, VecDeque};
use std::fs::File;
use std::io::{BufReader, Read, Write};
use std::time::Instant;

use eidos_benches::{HeapCallStats, HeapCounter, heap_counter};
use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, RotationMatrix3,
    Se3Transform, Translation3,
};
use eidos_core::{BufferPool, ColorSpace, FourCc, FrameLease, FrameMeta, MediaFormat, Resolution};
use eidos_depth::{
    CensusCost, CoarseToFine, ConsistencyConfig, ConsistencyFilter, DepthFilter, DepthFilterConfig,
    DepthMap, FamilyCombine, FillReport, MAX_SWEEP_DIRECTIONS, Plane, PlaneFill, PlaneFillConfig,
    PlanePrior, PlanePriorConfig, PlaneSweep, PlaneSweepConfig, PosedDepth, RansacConfig, SgmPaths,
    SweepView, downsample_half, fit_planes, half_calibration,
};
use eidos_reconstruction::{
    CloudConfig, DepthImage, ExtractionConfig, IntegrationConfig, MeshExtractor, PlanarConfig,
    PlyFormat, PointCloud, PostConfig, TriangleMesh, TsdfConfig, TsdfIntegrator, TsdfVolume,
    extract_surface_points, post_process, write_mesh_ply,
};

type BoxError = Box<dyn std::error::Error>;

#[cfg(all(feature = "stage-metrics", target_os = "linux"))]
#[global_allocator]
static ALLOC: eidos_benches::stage_metrics::CountingAlloc =
    eidos_benches::stage_metrics::CountingAlloc;

struct Args {
    map: String,
    raws: Vec<String>,
    width: usize,
    height: usize,
    out: String,
    key_every: usize,
    window: usize,
    voxel: f32,
    /// `--truncation M`: the TSDF truncation band in metres (0: four voxels).
    truncation: f32,
    min_depth: f64,
    max_depth: f64,
    planes: usize,
    causal: bool,
    snap_every: usize,
    /// Memory probe: a line per this-many keyframes (0: off).
    mem_every: usize,
    min_weight: f32,
    consistency: f64,
    confidence_weight: bool,
    census_radius: usize,
    /// `--sgm-eight`: aggregate along the four axes and the diagonals (the
    /// default aggregates along the four axes only).
    sgm_eight: bool,
    /// `--depth-weight M`: fusion weight `(M / depth)^2` (capped at 1), normalized
    /// to a mean of 1 per keyframe (3 m by default; 0 for none).
    depth_weight: f32,
    /// `--grazing-weight`: fusion weight `|cos|` of the angle between the
    /// surface normal (from the depth gradient) and the ray, normalized like
    /// `--depth-weight`.
    grazing_weight: bool,
    cost_radius: usize,
    p2: u16,
    min_margin: f32,
    silhouette_weight: f32,
    carving: bool,
    start: usize,
    end: usize,
    max_weight: f32,
    carve_every: usize,
    /// Halvings of the frame before the sweep: 1 is half size, 2 quarter.
    halvings: usize,
    /// Keyframes per submap (`--submap-keyframes`, 0: one volume for the
    /// whole video). A finished
    /// submap's surface and mesh are kept as they are, and a fresh volume
    /// starts, so views far apart in time, whose poses disagree by more than
    /// the truncation band, never average into one surface.
    submap_keyframes: usize,
    sweep_dirs: Vec<[f64; 3]>,
    /// Each sweep direction's opposite family too (`--opposite`).
    opposite: bool,
    sweep_combine: FamilyCombine,
    census_cost: CensusCost,
    slanted_cost: Option<CensusCost>,
    fill_planes: bool,
    depth_dir: String,
    /// Runs of each keyframe's sweep (the fastest is reported).
    sweep_repeat: usize,
    /// Per-stage hardware metrics (`stage-metrics` feature).
    stage_metrics: Option<String>,
    /// `--backend cpu|gpu`: where the sweep runs (the GPU needs the `gpu` feature).
    gpu_sweep: bool,
    /// `--compare-sweep`: run both sweeps and report their agreement.
    compare_sweep: bool,
    /// `--gpu-profile`: the GPU time of each stage of the GPU sweep.
    gpu_profile: bool,
    /// `--gpu-tsdf`: the TSDF voxel update on the GPU (the CPU walks).
    gpu_tsdf: bool,
    /// `--gpu-form fragment|compute`: the GPU sweep's per-pixel stages.
    #[cfg(feature = "gpu")]
    sweep_form: eidos_daedalus::gpu::SweepForm,
    /// `--gpu-sgm lines|lanes`: the GPU sweep's aggregation kernel (the
    /// device's own, `SgmKernel::for_device`, without).
    #[cfg(feature = "gpu")]
    sgm_kernel: Option<eidos_daedalus::gpu::SgmKernel>,
    /// `--pipeline-cache DIR`: Daedalus's disk pipeline cache for the GPU's
    /// pipelines, loaded before they are made and saved after.
    pipeline_cache: Option<String>,
    /// Coarse-to-fine band in planes (`--coarse-band N`, 0: a full search; 3 by default).
    coarse_band: usize,
    /// Halvings of the coarse level (1: half the sweep size, 2: quarter, the default).
    coarse_halvings: usize,
    /// Planes of the coarse sweep (0: half the sweep's; 24 by default).
    coarse_planes: usize,
    /// Neighbour views per keyframe (half before, half after; all before with `--causal`). Two by default.
    views: usize,
    /// `--min-component N`: connected mesh pieces of fewer triangles go (0: keep all; default 30).
    min_component: usize,
    /// Mesh post-processing (`post_process`): see `--dup`, `--planar`, `--smooth`, `--fill`.
    post: PostConfig,
    /// `--raw-mesh PATH`: the mesh before cleanup, with normals and each vertex's submap, as JSON for mesh_post.
    raw_mesh: String,
    /// `--plane-prior`: fills the depth still empty after the sweep and fill
    /// from planes fitted to the map's sparse points, where photo-consistent.
    plane_prior: bool,
    /// `--plane-tol`: largest mean grey difference a filled plane pixel may show.
    plane_tol: f64,
    /// `--temporal`: the per-pixel depth filter (`DepthFilter`) fuses only
    /// converged seeds instead of each keyframe's raw sweep.
    temporal: Option<DepthFilterConfig>,
    /// Weight of unconverged raw depth under `--temporal`.
    temporal_low: f32,
    /// `--temporal-fixed`: seeds use the fixed relative noise, not the plane spacing.
    temporal_fixed: bool,
}

/// A scene direction of the map frame by its name.
fn direction(name: &str) -> Result<[f64; 3], BoxError> {
    Ok(match name {
        "up" | "y" => [0.0, 1.0, 0.0],
        "down" => [0.0, -1.0, 0.0],
        "x" => [1.0, 0.0, 0.0],
        "z" => [0.0, 0.0, 1.0],
        _ => return Err(format!("unknown sweep direction {name}").into()),
    })
}

fn parse_args() -> Result<Args, BoxError> {
    let mut it = std::env::args().skip(1);
    let map = it.next().ok_or("MAP_JSON")?;
    let raws = it
        .next()
        .ok_or("RAW")?
        .split(',')
        .map(str::to_owned)
        .collect();
    let width = it.next().ok_or("WIDTH")?.parse()?;
    let height = it.next().ok_or("HEIGHT")?.parse()?;
    let mut args = Args {
        map,
        raws,
        width,
        height,
        out: "dense.json".into(),
        key_every: 6,
        window: 45,
        voxel: 0.04,
        truncation: 0.0,
        min_depth: 0.3,
        max_depth: 12.0,
        planes: 96,
        causal: false,
        snap_every: 5,
        mem_every: 0,
        min_weight: 2.0,
        consistency: 0.0,
        confidence_weight: false,
        census_radius: 3,
        sgm_eight: false,
        depth_weight: 3.0,
        grazing_weight: false,
        cost_radius: 2,
        p2: 240,
        min_margin: 0.25,
        silhouette_weight: 1.0,
        // Off by default: in submaps of 20 keyframes the weight cap revises
        // as much as carving does (31.7k surface voxels either way on the
        // test video), and fusion takes 161 ms instead of 294 ms.
        carving: false,
        start: 0,
        end: usize::MAX,
        max_weight: 16.0,
        carve_every: 3,
        // Quarter size: on the test video it keeps the surface of half-size
        // depth (census 3, 96 planes) at a sixteenth of the sweep time.
        halvings: 2,
        // On the test video one volume for the whole run keeps 15.5k surface
        // voxels (37.6k triangles); submaps of 20 keyframes keep 86k (154k).
        submap_keyframes: 20,
        sweep_dirs: Vec::new(),
        opposite: false,
        sweep_combine: FamilyCombine::Cost,
        census_cost: CensusCost::Warp,
        slanted_cost: None,
        fill_planes: false,
        depth_dir: String::new(),
        sweep_repeat: 1,
        stage_metrics: None,
        gpu_sweep: false,
        compare_sweep: false,
        gpu_profile: false,
        gpu_tsdf: false,
        #[cfg(feature = "gpu")]
        sweep_form: eidos_daedalus::gpu::SweepForm::Fragment,
        #[cfg(feature = "gpu")]
        sgm_kernel: None,
        pipeline_cache: None,
        views: 2,
        coarse_band: 3,
        coarse_halvings: 2,
        coarse_planes: 24,
        temporal: None,
        temporal_low: 0.25,
        temporal_fixed: false,
        min_component: 30,
        post: PostConfig::default(),
        raw_mesh: String::new(),
        plane_prior: false,
        plane_tol: 12.0,
    };
    while let Some(flag) = it.next() {
        if flag == "--causal" {
            args.causal = true;
            continue;
        }
        if flag == "--no-carving" {
            args.carving = false;
            continue;
        }
        if flag == "--carving" {
            args.carving = true;
            continue;
        }
        if flag == "--confidence-weight" {
            args.confidence_weight = true;
            continue;
        }
        if flag == "--grazing-weight" {
            args.grazing_weight = true;
            continue;
        }
        if flag == "--sgm-eight" {
            args.sgm_eight = true;
            continue;
        }
        if flag == "--gpu-tsdf" {
            args.gpu_tsdf = true;
            continue;
        }
        if flag == "--gpu-profile" {
            args.gpu_profile = true;
            continue;
        }
        if flag == "--compare-sweep" {
            args.compare_sweep = true;
            continue;
        }
        if flag == "--fill-planes" {
            args.fill_planes = true;
            continue;
        }
        if flag == "--plane-prior" {
            args.plane_prior = true;
            continue;
        }
        if flag == "--temporal-fixed" {
            args.temporal_fixed = true;
            continue;
        }
        if flag == "--temporal" {
            args.temporal.get_or_insert_with(DepthFilterConfig::default);
            continue;
        }
        let value = it.next().ok_or("flag value")?;
        match flag.as_str() {
            "--halvings" => args.halvings = value.parse()?,
            "--submap-keyframes" => args.submap_keyframes = value.parse()?,
            "--opposite" => args.opposite = value.parse()?,
            "--sweep-dirs" => {
                args.sweep_dirs = value
                    .split(',')
                    .filter(|s| !s.is_empty())
                    .map(direction)
                    .collect::<Result<_, _>>()?;
                if args.sweep_dirs.len() > MAX_SWEEP_DIRECTIONS {
                    return Err(format!("at most {MAX_SWEEP_DIRECTIONS} sweep directions").into());
                }
            }
            "--sweep-combine" => {
                args.sweep_combine = match value.as_str() {
                    "cost" => FamilyCombine::Cost,
                    "margin" => FamilyCombine::Margin,
                    _ => return Err("--sweep-combine is cost or margin".into()),
                }
            }
            "--depth-dir" => args.depth_dir = value,
            "--census-cost" => {
                args.census_cost = match value.as_str() {
                    "warp" => CensusCost::Warp,
                    "nearest" => CensusCost::Nearest,
                    "blend" => CensusCost::Blend,
                    "up2" => CensusCost::Upsampled,
                    _ => return Err("--census-cost is warp, nearest, blend or up2".into()),
                };
            }
            "--slanted-cost" => {
                args.slanted_cost = Some(match value.as_str() {
                    "warp" => CensusCost::Warp,
                    "nearest" => CensusCost::Nearest,
                    "blend" => CensusCost::Blend,
                    "up2" => CensusCost::Upsampled,
                    _ => return Err("--slanted-cost is warp, nearest, blend or up2".into()),
                });
            }
            "--sweep-repeat" => args.sweep_repeat = value.parse::<usize>()?.max(1),
            "--stage-metrics" => {
                if !cfg!(all(feature = "stage-metrics", target_os = "linux")) {
                    return Err("--stage-metrics needs the stage-metrics feature (Linux)".into());
                }
                args.stage_metrics = Some(value);
            }
            #[cfg(feature = "gpu")]
            "--gpu-form" => {
                args.sweep_form = match value.as_str() {
                    "fragment" => eidos_daedalus::gpu::SweepForm::Fragment,
                    "compute" => eidos_daedalus::gpu::SweepForm::Compute,
                    other => return Err(format!("--gpu-form {other}: fragment or compute").into()),
                }
            }
            "--pipeline-cache" => args.pipeline_cache = Some(value),
            #[cfg(feature = "gpu")]
            "--gpu-sgm" => {
                args.sgm_kernel = Some(match value.as_str() {
                    "lines" => eidos_daedalus::gpu::SgmKernel::Lines,
                    "lanes" => eidos_daedalus::gpu::SgmKernel::Lanes,
                    other => return Err(format!("--gpu-sgm {other}: lines or lanes").into()),
                })
            }
            "--backend" => {
                args.gpu_sweep = match value.as_str() {
                    "cpu" => false,
                    "gpu" => true,
                    other => return Err(format!("--backend {other}: cpu or gpu").into()),
                }
            }
            "--coarse-band" => args.coarse_band = value.parse()?,
            "--coarse-halvings" => args.coarse_halvings = value.parse()?,
            "--coarse-planes" => args.coarse_planes = value.parse()?,
            "--views" => args.views = value.parse::<usize>()?.clamp(1, 16),
            "--out" => args.out = value,
            "--key-every" => args.key_every = value.parse()?,
            "--window" => args.window = value.parse()?,
            "--voxel" => args.voxel = value.parse()?,
            "--truncation" => args.truncation = value.parse()?,
            "--min-depth" => args.min_depth = value.parse()?,
            "--max-depth" => args.max_depth = value.parse()?,
            "--planes" => args.planes = value.parse()?,
            "--snap-every" => args.snap_every = value.parse()?,
            "--mem-report" => args.mem_every = value.parse()?,
            "--min-weight" => args.min_weight = value.parse()?,
            "--consistency" => args.consistency = value.parse()?,
            "--census-radius" => args.census_radius = value.parse()?,
            "--depth-weight" => args.depth_weight = value.parse()?,
            "--cost-radius" => args.cost_radius = value.parse()?,
            "--p2" => args.p2 = value.parse()?,
            "--min-margin" => args.min_margin = value.parse()?,
            "--silhouette-weight" => args.silhouette_weight = value.parse()?,
            "--start" => args.start = value.parse()?,
            "--max-weight" => args.max_weight = value.parse()?,
            "--carve-every" => args.carve_every = value.parse()?,
            "--end" => args.end = value.parse()?,
            "--min-component" => args.min_component = value.parse()?,
            "--raw-mesh" => args.raw_mesh = value.clone(),
            "--dup" => args.post.duplicate_voxels = value.parse()?,
            "--dup-cos" => args.post.duplicate_cos = value.parse()?,
            "--planar" => {
                let tolerance: f32 = value.parse()?;
                args.post.planar = (tolerance > 0.0).then(|| PlanarConfig {
                    tolerance,
                    ..args.post.planar.unwrap_or_default()
                });
            }
            "--planar-cos" => {
                let min_cos: f32 = value.parse()?;
                args.post.planar = Some(PlanarConfig {
                    min_cos,
                    ..args.post.planar.unwrap_or_default()
                });
            }
            "--planar-min" => {
                let min_triangles: usize = value.parse()?;
                args.post.planar = Some(PlanarConfig {
                    min_triangles,
                    ..args.post.planar.unwrap_or_default()
                });
            }
            "--smooth" => args.post.smooth.iterations = value.parse()?,
            "--smooth-lambda" => args.post.smooth.lambda = value.parse()?,
            "--smooth-mu" => args.post.smooth.mu = value.parse()?,
            "--fill" => args.post.fill_edges = value.parse()?,
            "--temporal-low" => args.temporal_low = value.parse()?,
            "--plane-tol" => args.plane_tol = value.parse()?,
            "--temporal-rel" => {
                let config = args.temporal.get_or_insert_with(DepthFilterConfig::default);
                config.converged_rel = value.parse()?;
            }
            "--temporal-meas" => {
                let config = args.temporal.get_or_insert_with(DepthFilterConfig::default);
                config.measurement_rel = value.parse()?;
            }
            _ => return Err(format!("unknown flag {flag}").into()),
        }
    }
    Ok(args)
}

/// The camera and the posed frames of a mapper's JSON.
fn load_points(path: &str) -> Result<Vec<[f64; 3]>, BoxError> {
    let json: serde_json::Value = serde_json::from_reader(BufReader::new(File::open(path)?))?;
    let list = json
        .get("points")
        .and_then(serde_json::Value::as_array)
        .ok_or("no points")?;
    list.iter()
        .map(|p| {
            Ok([
                p[0].as_f64().ok_or("point")?,
                p[1].as_f64().ok_or("point")?,
                p[2].as_f64().ok_or("point")?,
            ])
        })
        .collect()
}

fn load_map(path: &str) -> Result<(CameraCalibration, HashMap<usize, Se3Transform>), BoxError> {
    let json: serde_json::Value = serde_json::from_reader(BufReader::new(File::open(path)?))?;
    let camera = &json["camera"];
    let number = |v: &serde_json::Value| v.as_f64().ok_or("camera value");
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
    let list = json
        .get("live")
        .or_else(|| json.get("smoothed"))
        .and_then(serde_json::Value::as_array)
        .ok_or("no live or smoothed poses")?;
    let mut poses = HashMap::new();
    for p in list {
        let frame = p["frame"].as_u64().ok_or("frame")? as usize;
        let mut m = [[0.0; 3]; 3];
        for (r, row) in m.iter_mut().enumerate() {
            for (c, v) in row.iter_mut().enumerate() {
                *v = number(&p["rotation"][r][c])?;
            }
        }
        let t = &p["position"];
        poses.insert(
            frame,
            Se3Transform {
                rotation: RotationMatrix3 { m },
                translation: Translation3 {
                    x: number(&t[0])?,
                    y: number(&t[1])?,
                    z: number(&t[2])?,
                },
            },
        );
    }
    Ok((calibration, poses))
}

fn distance(a: &Se3Transform, b: &Se3Transform) -> f64 {
    let (p, q) = (a.translation, b.translation);
    ((p.x - q.x).powi(2) + (p.y - q.y).powi(2) + (p.z - q.z).powi(2)).sqrt()
}

/// The angle between the two cameras' optical axes, in degrees.
fn axis_angle(a: &Se3Transform, b: &Se3Transform) -> f64 {
    let (ma, mb) = (a.rotation.m, b.rotation.m);
    let cos = ma[0][2] * mb[0][2] + ma[1][2] * mb[1][2] + ma[2][2] * mb[2][2];
    cos.clamp(-1.0, 1.0).acos().to_degrees()
}

/// Up to `count` frames from `candidates` (frames and poses), each 10 to 80
/// cm from the keyframe and within 25 degrees of its view, the ones nearest
/// 35 cm away first: at room depths a few centimetres of baseline give only a
/// few pixels of disparity over the whole depth range.
fn pick(
    key: &Se3Transform,
    candidates: impl Iterator<Item = (usize, Se3Transform)>,
    count: usize,
) -> Vec<usize> {
    let mut fit: Vec<(f64, usize)> = candidates
        .filter_map(|(frame, pose)| {
            let d = distance(key, &pose);
            ((0.10..=0.80).contains(&d) && axis_angle(key, &pose) < 25.0)
                .then_some(((d - 0.35).abs(), frame))
        })
        .collect();
    fit.sort_by(|a, b| a.0.total_cmp(&b.0));
    fit.into_iter().take(count).map(|f| f.1).collect()
}

fn grey_lease(
    pixels: &[u8],
    width: usize,
    height: usize,
    pool: &BufferPool,
) -> Result<FrameLease, BoxError> {
    let size = width * height;
    let mut buffer = pool.lease();
    buffer.resize(size);
    buffer.as_mut_slice().copy_from_slice(&pixels[..size]);
    let format = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(width as u32, height as u32).ok_or("size")?,
        ColorSpace::Unknown,
    );
    Ok(FrameLease::single_plane(
        FrameMeta::new(format, 0),
        buffer,
        size,
        width,
    ))
}

/// A depth map at half size again, as inverse depth in 8 bits (near is
/// bright, no depth is black), for a viewer.
/// The per-pixel fusion weights of a keyframe's depth (see `--depth-weight`,
/// `--grazing-weight`, and `--confidence-weight` for the confidence factor),
/// zero where there is no depth.
fn fusion_weights(
    map: &DepthMap,
    calibration: &CameraCalibration,
    width: usize,
    height: usize,
    args: &Args,
) -> Vec<f32> {
    let f = calibration.intrinsics.fx as f32;
    let mut out = vec![0.0f32; width * height];
    let depth = |x: usize, y: usize| map.depth[y * width + x];
    for y in 0..height {
        for x in 0..width {
            let z = depth(x, y);
            if z.is_nan() || z <= 0.0 {
                continue;
            }
            let mut w = if args.confidence_weight {
                map.confidence[y * width + x]
            } else {
                1.0
            };
            if args.depth_weight > 0.0 {
                w *= ((args.depth_weight / z).powi(2)).min(1.0);
            }
            if args.grazing_weight {
                // Depth slopes in metres per metre, with X = z u / f: dz/dX = dz/du f / z.
                let slope = |a: f32, b: f32| {
                    if a > 0.0 && b > 0.0 {
                        (b - a) / 2.0
                    } else {
                        0.0
                    }
                };
                let (zl, zr) = (
                    if x > 0 { depth(x - 1, y) } else { 0.0 },
                    if x + 1 < width { depth(x + 1, y) } else { 0.0 },
                );
                let (zu, zd) = (
                    if y > 0 { depth(x, y - 1) } else { 0.0 },
                    if y + 1 < height { depth(x, y + 1) } else { 0.0 },
                );
                let sx = slope(zl, zr) * f / z;
                let sy = slope(zu, zd) * f / z;
                w *= 1.0 / (1.0 + sx * sx + sy * sy).sqrt();
            }
            out[y * width + x] = w;
        }
    }
    // Normalize to a mean of 1 over the valid pixels, so the TSDF's weight
    // thresholds keep their meaning.
    let (sum, count) = out
        .iter()
        .filter(|w| **w > 0.0)
        .fold((0.0f64, 0usize), |(s, n), &w| (s + f64::from(w), n + 1));
    if count > 0 && sum > 0.0 {
        let scale = (count as f64 / sum) as f32;
        out.iter_mut().for_each(|w| *w *= scale);
    }
    out
}

fn depth_preview(map: &DepthMap, max_depth: f64) -> (Vec<u8>, usize, usize) {
    let (w, h) = (map.width() / 2, map.height() / 2);
    let mut out = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            let d = map.depth[(2 * y) * map.width() + 2 * x];
            if d > 0.0 {
                // Inverse depth from `max_depth` (1) to 0.8 m and nearer (255).
                let (far, near) = (1.0 / max_depth as f32, 1.0 / 0.8);
                out[y * w + x] =
                    (1.0 + 254.0 * ((1.0 / d - far) / (near - far)).clamp(0.0, 1.0)) as u8;
            }
        }
    }
    (out, w, h)
}

fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(TABLE[(n >> (18 - 6 * i)) as usize & 63] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// A half-size frame kept for the sweeps.
struct Kept {
    frame: usize,
    grey: Vec<u8>,
}

/// `pixels` (`width` x `height`) halved `halvings` times, tight, written
/// into `out` (`scratch` holds the intermediate sizes).
fn halve_into(
    pixels: &[u8],
    width: usize,
    height: usize,
    halvings: usize,
    out: &mut Vec<u8>,
    scratch: &mut Vec<u8>,
) -> Result<(), BoxError> {
    if halvings == 0 {
        out.clear();
        out.extend_from_slice(&pixels[..width * height]);
        return Ok(());
    }
    let (mut w, mut h) = (width, height);
    for step in 0..halvings {
        let src: &[u8] = if step == 0 { pixels } else { scratch };
        (w, h) = downsample_half(BorrowedLuma::tight_grey(src, w, h)?, out)?;
        if step + 1 < halvings {
            core::mem::swap(scratch, out);
        }
    }
    // The buffers swap between the sizes, so `out` may hold a larger one's
    // capacity: kept frames would hold it for their whole window.
    out.shrink_to_fit();
    Ok(())
}

/// Heap activity per stage, summed over the calls of each stage that were
/// measured (the warm ones, after the first keyframes).
#[derive(Default)]
struct HeapTally {
    /// Name, calls, allocation calls and the largest peak above the start.
    stages: Vec<(&'static str, u64, u64, u64)>,
}

impl HeapTally {
    fn add(&mut self, name: &'static str, stats: HeapCallStats) {
        let i = match self.stages.iter().position(|s| s.0 == name) {
            Some(i) => i,
            None => {
                self.stages.push((name, 0, 0, 0));
                self.stages.len() - 1
            }
        };
        let s = &mut self.stages[i];
        s.1 += 1;
        s.2 += stats.allocs;
        s.3 = s.3.max(stats.peak_extra_bytes);
    }

    fn report(&self) {
        if self.stages.is_empty() {
            return;
        }
        eprintln!("heap per call (warm calls):");
        for (name, calls, allocs, peak) in &self.stages {
            eprintln!(
                "  {name:<14} calls {calls:>6}  allocs/call {:>10.1}  largest peak above start {:>8.1} MB",
                *allocs as f64 / *calls as f64,
                *peak as f64 / 1e6
            );
        }
    }
}

/// Prints the process's resident and peak (high-water) memory at `stage`, from
/// `/proc/self/status`. The peak is the one `Maximum resident set size` reports.
fn rss_checkpoint(stage: &str, keyframes: usize) {
    let Ok(status) = std::fs::read_to_string("/proc/self/status") else {
        return;
    };
    let field = |name: &str| {
        status
            .lines()
            .find(|l| l.starts_with(name))
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|kb| kb.parse::<f64>().ok())
            .map_or(0.0, |kb| kb / 1024.0)
    };
    eprintln!(
        "rss at {stage} (keyframes {keyframes}): resident {:.0} MB, peak {:.0} MB",
        field("VmRSS:"),
        field("VmHWM:")
    );
}

/// Resident and peak memory in MB now, from `/proc/self/status`.
fn rss_now() -> (f64, f64) {
    let Ok(status) = std::fs::read_to_string("/proc/self/status") else {
        return (0.0, 0.0);
    };
    let field = |name: &str| {
        status
            .lines()
            .find(|l| l.starts_with(name))
            .and_then(|l| l.split_whitespace().nth(1))
            .and_then(|kb| kb.parse::<f64>().ok())
            .map_or(0.0, |kb| kb / 1024.0)
    };
    (field("VmRSS:"), field("VmHWM:"))
}

/// Runs `call`; when the heap shim is preloaded and `warm`, tallies its heap
/// activity under `name`.
fn measured<R>(
    heap: Option<HeapCounter>,
    tally: &mut HeapTally,
    name: &'static str,
    warm: bool,
    call: impl FnOnce() -> R,
) -> R {
    let _stage = eidos_core::stage_probe::StageScope::enter(name);
    match heap {
        Some(counter) => {
            let (result, stats) = counter.measure_call(call);
            if warm {
                tally.add(name, stats);
            }
            result
        }
        None => call(),
    }
}

/// A depth map as a 16-bit PGM in millimetres (0 for no depth).
fn write_depth_pgm(path: &str, map: &DepthMap) -> Result<(), BoxError> {
    let mut out = format!("P5\n{} {}\n65535\n", map.width(), map.height()).into_bytes();
    for &d in &map.depth {
        let mm = if d > 0.0 {
            (f64::from(d) * 1000.0).round().min(65535.0) as u16
        } else {
            0
        };
        out.extend_from_slice(&mm.to_be_bytes());
    }
    std::fs::write(path, out)?;
    Ok(())
}

/// How two sweeps' depths agree (`--compare-sweep`): over the pixels with a
/// CPU depth, those the GPU's matches within one plane step in inverse depth.
#[derive(Clone, Copy, Debug, Default)]
struct SweepCompare {
    cpu_valid: usize,
    gpu_valid: usize,
    both: usize,
    within: usize,
    cpu_only: usize,
    gpu_only: usize,
}

impl SweepCompare {
    fn of(cpu: &DepthMap, gpu: &DepthMap, inverse_step: f64) -> Self {
        let mut c = Self::default();
        for (&a, &b) in cpu.depth.iter().zip(&gpu.depth) {
            let (va, vb) = (a > 0.0, b > 0.0);
            c.cpu_valid += usize::from(va);
            c.gpu_valid += usize::from(vb);
            match (va, vb) {
                (true, true) => {
                    c.both += 1;
                    let off = (1.0 / f64::from(a) - 1.0 / f64::from(b)).abs();
                    c.within += usize::from(off <= inverse_step);
                }
                (true, false) => c.cpu_only += 1,
                (false, true) => c.gpu_only += 1,
                _ => {}
            }
        }
        c
    }

    fn add(&mut self, o: &Self) {
        self.cpu_valid += o.cpu_valid;
        self.gpu_valid += o.gpu_valid;
        self.both += o.both;
        self.within += o.within;
        self.cpu_only += o.cpu_only;
        self.gpu_only += o.gpu_only;
    }
}

fn main() -> Result<(), BoxError> {
    let args = parse_args()?;
    let (calibration, poses) = load_map(&args.map)?;
    let mut half = calibration;
    for _ in 0..args.halvings {
        half = half_calibration(&half);
    }
    let (hw, hh) = (args.width >> args.halvings, args.height >> args.halvings);
    if !args.depth_dir.is_empty() {
        std::fs::create_dir_all(&args.depth_dir)?;
    }
    let mut directions = [None; MAX_SWEEP_DIRECTIONS];
    for (slot, dir) in directions.iter_mut().zip(&args.sweep_dirs) {
        *slot = Some(*dir);
    }

    let mut sweep = PlaneSweep::new(PlaneSweepConfig {
        min_depth: args.min_depth,
        max_depth: args.max_depth,
        planes: args.planes,
        census_radius: args.census_radius,
        cost_radius: args.cost_radius,
        p2: args.p2,
        min_margin: args.min_margin,
        directions,
        opposite: args.opposite,
        combine: args.sweep_combine,
        census_cost: args.census_cost,
        slanted_cost: args.slanted_cost,
        paths: Some(if args.sgm_eight {
            SgmPaths::Eight
        } else {
            SgmPaths::Four
        }),
        ..PlaneSweepConfig::default()
    });
    let mut filler = PlaneFill::new(PlaneFillConfig::default());
    let mut prior = PlanePrior::new(PlanePriorConfig {
        min_depth: args.min_depth,
        max_depth: args.max_depth,
        photo_tolerance: args.plane_tol,
    });
    let planes: Vec<Plane> = if args.plane_prior {
        let points = load_points(&args.map)?;
        let planes = fit_planes(&points, [0.0, 1.0, 0.0], &RansacConfig::default());
        for p in &planes {
            eprintln!(
                "plane n=({:.3},{:.3},{:.3}) offset {:.3} inliers {} of {} points",
                p.normal[0],
                p.normal[1],
                p.normal[2],
                p.offset,
                p.inliers,
                points.len()
            );
        }
        planes
    } else {
        Vec::new()
    };
    // The sweep's planes are uniform in inverse depth: one plane spacing.
    let inverse_step = (1.0 / args.min_depth - 1.0 / args.max_depth) / args.planes as f64;
    let mut depth_filter = DepthFilter::new(DepthFilterConfig {
        min_depth: args.min_depth,
        max_depth: args.max_depth,
        inverse_step: if args.temporal_fixed {
            0.0
        } else {
            inverse_step
        },
        ..args.temporal.unwrap_or_default()
    });
    let mut converged = DepthMap::new();
    // A low weight cap keeps every surface open to revision: new views can
    // overturn what earlier ones put there.
    let mut volume = TsdfVolume::new(TsdfConfig {
        max_weight: args.max_weight,
        truncation: if args.truncation > 0.0 {
            args.truncation
        } else {
            4.0 * args.voxel
        },
        ..TsdfConfig::with_voxel_size(args.voxel)
    })
    .map_err(|e| format!("{e:?}"))?;
    let integration = IntegrationConfig {
        min_depth: args.min_depth as f32,
        max_depth: args.max_depth as f32,
        // Multi-view depth is noisy at almost every pixel: down-weighting
        // observations near depth edges would down-weight nearly all of them.
        silhouette_weight: args.silhouette_weight,
        free_space_carving: false,
        ..IntegrationConfig::default()
    };
    let mut integrator = TsdfIntegrator::new(integration).map_err(|e| format!("{e:?}"))?;
    // Free space seen through a surface clears it, on every
    // `--carve-every`-th keyframe (carving visits every block in view).
    let mut carver = TsdfIntegrator::new(IntegrationConfig {
        free_space_carving: true,
        ..integration
    })
    .map_err(|e| format!("{e:?}"))?;
    let pool = BufferPool::with_limits(4, hw * hh / 4 + 64, 4);

    let mut readers: Vec<BufReader<File>> = args
        .raws
        .iter()
        .map(|p| File::open(p).map(|f| BufReader::with_capacity(args.width * args.height * 2, f)))
        .collect::<Result<_, _>>()?;
    let mut reader = 0;
    let mut pixels = vec![0u8; args.width * args.height];
    let mut kept: VecDeque<Kept> = VecDeque::new();
    let mut pending: VecDeque<usize> = VecDeque::new();
    let mut map = DepthMap::new();
    // The other backend's depth with `--compare-sweep`, and the totals.
    let mut other_map = DepthMap::new();
    let mut compare_total = SweepCompare::default();
    #[allow(unused_mut)]
    let mut gpu_ms: Vec<f64> = Vec::new();
    #[allow(unused_mut)]
    let mut gpu_stages: Vec<(&'static str, Vec<f64>)> = Vec::new();
    #[allow(unused_mut)]
    let (mut gpu_cpu_ms, mut gpu_grid_ms, mut gpu_projected) =
        (Vec::<f64>::new(), Vec::<f64>::new(), Vec::<f64>::new());
    #[allow(unused_mut)]
    let (mut gpu_call_ms, mut gpu_polls) = (Vec::<f64>::new(), Vec::<f64>::new());
    #[allow(unused_mut)]
    let (mut gpu_submit_ms, mut gpu_take_ms) = (Vec::<f64>::new(), Vec::<f64>::new());
    #[allow(unused_mut)]
    let mut gpu_second_ms: Vec<[f64; 3]> = Vec::new();
    #[allow(unused_mut)]
    let mut gpu_step_ms: Vec<[f64; 3]> = Vec::new();
    // One device for the GPU sweep and the GPU TSDF, with the disk pipeline
    // cache installed on it before any pipeline is made.
    #[cfg(feature = "gpu")]
    let gpu_device = if args.gpu_sweep || args.compare_sweep || args.gpu_tsdf {
        Some(eidos_daedalus::gpu::GpuDevice::open()?)
    } else {
        None
    };
    #[cfg(feature = "gpu")]
    let pipeline_cache = match (&args.pipeline_cache, &gpu_device) {
        (Some(dir), Some(device)) => {
            let cache = daedalus::gpu::GpuPipelineCache::open(&device.context, dir)
                .map_err(|e| format!("pipeline cache {dir}: {e}"))?;
            eprintln!(
                "pipeline cache {}: {} bytes loaded",
                cache.path().display(),
                cache.loaded_bytes()
            );
            cache.install();
            Some(cache)
        }
        _ => None,
    };
    #[cfg(feature = "gpu")]
    let pipelines_start = Instant::now();
    #[cfg(feature = "gpu")]
    let mut gpu_sweep = match &gpu_device {
        Some(device) if args.gpu_sweep || args.compare_sweep => {
            let mut gpu =
                eidos_daedalus::gpu::GpuSweep::new(device, *sweep.config(), args.sweep_form)?;
            if let Some(kernel) = args.sgm_kernel {
                gpu.set_sgm_kernel(kernel);
            }
            eprintln!(
                "GPU sweep on {} ({:?}), {:?} form, {:?} aggregation",
                device.info.name,
                device.info.backend,
                args.sweep_form,
                gpu.sgm_kernel()
            );
            if args.gpu_profile {
                gpu.set_profile(true)?;
            }
            Some(gpu)
        }
        _ => None,
    };
    #[cfg(not(feature = "gpu"))]
    if args.gpu_sweep || args.compare_sweep {
        return Err("--backend gpu and --compare-sweep need the `gpu` feature".into());
    }
    // `--gpu-tsdf`: the voxel update on the GPU.
    #[cfg(feature = "gpu")]
    let mut gpu_tsdf = match &gpu_device {
        Some(device) if args.gpu_tsdf => {
            Some(eidos_daedalus::gpu::GpuTsdf::new(device, args.sweep_form)?)
        }
        _ => None,
    };
    #[cfg(feature = "gpu")]
    if gpu_device.is_some() {
        eprintln!(
            "GPU pipelines made in {:.1} ms (the line aggregation's on the first keyframe)",
            pipelines_start.elapsed().as_secs_f64() * 1e3
        );
    }
    #[cfg(not(feature = "gpu"))]
    if args.gpu_tsdf {
        return Err("--gpu-tsdf needs the `gpu` feature".into());
    }
    #[allow(unused_mut)]
    let (mut tsdf_walk_ms, mut tsdf_gpu_ms) = (Vec::<f64>::new(), Vec::<f64>::new());
    #[allow(unused_mut)]
    let mut tsdf_submit_ms = Vec::<f64>::new();
    #[allow(unused_variables)]
    let coarse = (args.coarse_band > 0).then_some(CoarseToFine {
        band: args.coarse_band,
        halvings: args.coarse_halvings,
        planes: args.coarse_planes,
    });
    let mut consistency = ConsistencyFilter::new(ConsistencyConfig {
        max_reprojection_px: 3.0,
        max_relative_depth: args.consistency,
        min_views: 1,
    });
    let mut agreeing = Vec::new();
    // The two previous keyframes' depth maps (before filtering) and poses.
    let mut previous: VecDeque<(DepthMap, Se3Transform)> = VecDeque::new();
    let mut cloud = PointCloud::default();
    let mut extractor = MeshExtractor::new();
    let (mut frozen, mut piece) = (TriangleMesh::default(), TriangleMesh::default());
    // Each frozen vertex's submap.
    let mut frozen_submap: Vec<u32> = Vec::new();
    let mut submaps = 0usize;
    let mut surface: Vec<[f64; 6]> = Vec::new();
    let mut seen: HashMap<[i32; 3], usize> = HashMap::new();
    // The keyframe records are streamed to a sidecar file as they are made
    // and copied into the JSON at the end, so the PNGs never sit in memory.
    let keyframes_path = format!("{}.keyframes.tmp", args.out);
    let mut keyframe_out = std::io::BufWriter::new(File::create(&keyframes_path)?);
    let mut keyframe_count = 0usize;
    let mut spare: Vec<Vec<u8>> = Vec::new();
    let mut frame_scratch: Vec<u8> = Vec::new();
    let heap = heap_counter();
    let mut tally = HeapTally::default();
    let (mut sweep_ms, mut integrate_ms, mut snap_ms) = (Vec::new(), Vec::new(), 0.0);
    // The CPU sweep's time per stage, per keyframe (the CPU backend).
    let mut cpu_stages: Vec<[(&'static str, f64); 10]> = Vec::new();
    // Cost evaluations (pixel-plane pairs over the families) and pixels, summed over the keyframes.
    let (mut plane_pairs, mut swept_pixels) = (0usize, 0usize);
    let mut posed_count = 0usize;
    let mut frame = 0usize;
    let started = Instant::now();
    #[cfg(all(feature = "stage-metrics", target_os = "linux"))]
    if args.stage_metrics.is_some() {
        let counted = eidos_benches::stage_metrics::start()?;
        eprintln!("stage metrics: counting {counted:?}");
    }
    loop {
        let more = loop {
            if reader >= readers.len() || frame >= args.end {
                break false;
            }
            if readers[reader].read_exact(&mut pixels).is_ok() {
                break true;
            }
            reader += 1;
        };
        if more && frame < args.start {
            frame += 1;
            continue;
        }
        if more {
            let mut grey = spare.pop().unwrap_or_default();
            measured(heap, &mut tally, "read frame", frame >= 100, || {
                halve_into(
                    &pixels,
                    args.width,
                    args.height,
                    args.halvings,
                    &mut grey,
                    &mut frame_scratch,
                )
            })?;
            kept.push_back(Kept { frame, grey });
            while kept
                .front()
                .is_some_and(|k| k.frame + 2 * args.window + 1 < frame)
            {
                if let Some(old) = kept.pop_front() {
                    spare.push(old.grey);
                }
            }
            if poses.contains_key(&frame) {
                if posed_count.is_multiple_of(args.key_every) {
                    pending.push_back(frame);
                }
                posed_count += 1;
            }
        }
        // A keyframe is swept once its later neighbours have been read (or
        // at once when causal).
        while let Some(&key) = pending.front() {
            let ready = args.causal || !more || frame >= key + args.window;
            if !ready {
                break;
            }
            pending.pop_front();
            let key_pose = poses[&key];
            let near = |f: usize| f != key && f + args.window >= key && f <= key + args.window;
            let candidates = |before: bool| {
                kept.iter()
                    .filter(move |k| near(k.frame) && (k.frame < key) == before)
                    .filter_map(|k| poses.get(&k.frame).map(|p| (k.frame, *p)))
            };
            let chosen = if args.causal {
                pick(&key_pose, candidates(true), args.views)
            } else {
                let before = args.views.div_ceil(2);
                let mut c = pick(&key_pose, candidates(true), before);
                c.extend(pick(&key_pose, candidates(false), args.views / 2));
                c
            };
            if chosen.is_empty() {
                continue;
            }
            eidos_core::stage_probe::enter("dense.keyframe");
            #[cfg(all(feature = "stage-metrics", target_os = "linux"))]
            {
                // The sweep reads the key and its neighbours once at sweep
                // size and writes the depth map (depth and confidence f32,
                // views u8) once.
                let pixels = (hw * hh) as u64;
                let read = pixels * (1 + chosen.len() as u64) * args.sweep_repeat as u64;
                eidos_benches::stage_metrics::needed("sweep", read, pixels * 9);
            }
            let image = |f: usize| -> Result<BorrowedLuma<'_>, BoxError> {
                let k = kept.iter().find(|k| k.frame == f).ok_or("frame not kept")?;
                Ok(BorrowedLuma::tight_grey(&k.grey, hw, hh)?)
            };
            let neighbours = chosen
                .iter()
                .map(|&f| {
                    Ok(SweepView {
                        image: image(f)?,
                        reference_from_camera: poses[&f],
                    })
                })
                .collect::<Result<Vec<_>, BoxError>>()?;
            let key_view = SweepView {
                image: image(key)?,
                reference_from_camera: key_pose,
            };
            let warm = keyframe_count >= 10;
            // The fastest of `--sweep-repeat` runs (the same inputs each time).
            let mut best_ms = f64::INFINITY;
            let mut runs = 0;
            let (report, filled) = loop {
                #[allow(unused_mut)]
                let mut tick = Instant::now();
                // The CPU sweep into `map`, or into `other_map` when the
                // run continues with the GPU's (and compares).
                let cpu_target = if args.gpu_sweep {
                    &mut other_map
                } else {
                    &mut map
                };
                let cpu_report = if !args.gpu_sweep || args.compare_sweep {
                    Some(measured(heap, &mut tally, "sweep", warm, || {
                        if args.coarse_band > 0 {
                            sweep.compute_coarse_to_fine(
                                &half,
                                key_view,
                                &neighbours,
                                cpu_target,
                                args.coarse_band,
                                args.coarse_halvings,
                                args.coarse_planes,
                            )
                        } else {
                            sweep.compute(&half, key_view, &neighbours, cpu_target)
                        }
                    })?)
                } else {
                    None
                };
                #[cfg(feature = "gpu")]
                let gpu_report = match gpu_sweep.as_mut() {
                    Some(gpu) => {
                        let target = if args.gpu_sweep {
                            &mut map
                        } else {
                            &mut other_map
                        };
                        let gpu_tick = Instant::now();
                        gpu.submit(&half, key_view, &neighbours, coarse)?;
                        gpu.wait()?;
                        let report = gpu.take(target).ok_or("GPU sweep not ready")??;
                        if args.gpu_sweep {
                            // The GPU path's own time, not the comparison's CPU sweep.
                            tick = gpu_tick;
                        }
                        let cost = gpu.cost();
                        gpu_ms.push(cost.gpu_ms);
                        for &(label, ms) in gpu.profile() {
                            match gpu_stages.iter_mut().find(|(l, _)| *l == label) {
                                Some(entry) => entry.1.push(ms),
                                None => gpu_stages.push((label, vec![ms])),
                            }
                        }
                        gpu_cpu_ms.push(cost.cpu_ms);
                        gpu_grid_ms.push(cost.grid_ms);
                        gpu_call_ms.push(cost.max_call_ms);
                        gpu_submit_ms.push(cost.submit_ms);
                        gpu_take_ms.push(cost.take_ms);
                        gpu_second_ms.push(cost.second_ms);
                        gpu_step_ms.push(cost.step_max_ms);
                        gpu_polls.push(cost.polls as f64);
                        gpu_projected.push(cost.projected as f64 / cost.grid_nodes.max(1) as f64);
                        Some(report)
                    }
                    None => None,
                };
                #[cfg(not(feature = "gpu"))]
                let gpu_report: Option<eidos_depth::SweepReport> = None;
                if args.compare_sweep {
                    let (cpu, gpu) = if args.gpu_sweep {
                        (&other_map, &map)
                    } else {
                        (&map, &other_map)
                    };
                    let step =
                        (1.0 / args.min_depth - 1.0 / args.max_depth) / (args.planes - 1) as f64;
                    let c = SweepCompare::of(cpu, gpu, step);
                    eprintln!(
                        "sweep_compare kf {keyframe_count} frame {key}: cpu valid {}, gpu valid {}, within 1 step {:.3}% of cpu valid, cpu only {}, gpu only {}, both but off {}",
                        c.cpu_valid,
                        c.gpu_valid,
                        100.0 * c.within as f64 / c.cpu_valid.max(1) as f64,
                        c.cpu_only,
                        c.gpu_only,
                        c.both - c.within,
                    );
                    compare_total.add(&c);
                }
                let report = if args.gpu_sweep {
                    gpu_report.ok_or("no GPU sweep")?
                } else {
                    cpu_report.ok_or("no CPU sweep")?
                };
                let filled = if args.fill_planes {
                    measured(heap, &mut tally, "fill planes", warm, || {
                        filler.fill(
                            &half,
                            key_view,
                            &neighbours,
                            (args.min_depth, args.max_depth),
                            &mut map,
                        )
                    })?
                } else {
                    FillReport::default()
                };
                best_ms = best_ms.min(tick.elapsed().as_secs_f64() * 1e3);
                runs += 1;
                if runs == args.sweep_repeat {
                    break (report, filled);
                }
            };
            plane_pairs += report.plane_pairs;
            swept_pixels += report.pixels;
            if args.temporal.is_some() {
                depth_filter.update(&half, key_pose, &map)?;
                depth_filter.fused(&map, args.temporal_low, &mut converged);
                core::mem::swap(&mut map, &mut converged);
            }
            let prior_filled = if args.plane_prior && !planes.is_empty() {
                prior.fill(&half, key_view, &neighbours, &planes, &mut map)?
            } else {
                0
            };
            let raw_map = map.clone();
            if args.consistency > 0.0 && !previous.is_empty() {
                let others: Vec<PosedDepth<'_>> = previous
                    .iter()
                    .map(|(m, p)| PosedDepth {
                        map: m,
                        reference_from_camera: *p,
                    })
                    .collect();
                measured(heap, &mut tally, "consistency", warm, || {
                    consistency.apply(&half, &mut map, key_pose, &others, &mut agreeing)
                })?;
            }
            previous.push_back((raw_map, key_pose));
            if previous.len() > 2 {
                previous.pop_front();
            }
            if !args.depth_dir.is_empty() {
                write_depth_pgm(&format!("{}/depth_{key:05}.pgm", args.depth_dir), &map)?;
            }
            sweep_ms.push(best_ms);
            if !args.gpu_sweep {
                cpu_stages.push(sweep.stage_ms());
            }
            let key_grey = &kept.iter().find(|k| k.frame == key).ok_or("key")?.grey;
            let tick = Instant::now();
            let fused = (args.depth_weight > 0.0 || args.grazing_weight)
                .then(|| fusion_weights(&map, &half, hw, hh, &args));
            let depth = DepthImage::tight(&map.depth, hw, hh)
                .and_then(|d| {
                    if let Some(w) = &fused {
                        d.with_weight(w)
                    } else if args.confidence_weight || args.temporal.is_some() {
                        d.with_weight(&map.confidence)
                    } else {
                        Ok(d)
                    }
                })
                .and_then(|d| d.with_grey(key_grey, hw))
                .map_err(|e| format!("{e:?}"))?;
            let carve = args.carving
                && args.carve_every > 0
                && keyframe_count.is_multiple_of(args.carve_every);
            let which = if carve { &mut carver } else { &mut integrator };
            #[cfg(feature = "gpu")]
            let on_gpu = gpu_tsdf.is_some() && !carve;
            #[cfg(not(feature = "gpu"))]
            let on_gpu = false;
            if on_gpu {
                // The CPU walk, the GPU voxel update, and the updated blocks
                // read back (the bench's meshes read the CPU volume).
                #[cfg(feature = "gpu")]
                if let Some(gpu) = gpu_tsdf.as_mut() {
                    which
                        .begin(&mut volume, &depth, &half, &key_pose)
                        .map_err(|e| format!("{e:?}"))?;
                    while !which
                        .advance_to_update(&mut volume, &depth, usize::MAX)
                        .map_err(|e| format!("{e:?}"))?
                    {}
                    let walk_ms = tick.elapsed().as_secs_f64() * 1e3;
                    let plan = which.update_plan();
                    let mut blocks: Vec<u32> = plan.visit.to_vec();
                    blocks.sort_unstable();
                    let submit_tick = Instant::now();
                    gpu.submit(&volume, &plan, &depth, &half)?;
                    tsdf_submit_ms.push(submit_tick.elapsed().as_secs_f64() * 1e3);
                    gpu.wait();
                    which.finish_update(0);
                    let words: Vec<u32> = gpu
                        .gather_blocking(&blocks, &[])?
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .map(|b| u32::from_le_bytes(*b))
                        .collect();
                    let per = 2 * eidos_reconstruction::BLOCK_VOXELS;
                    for (i, &b) in blocks.iter().enumerate() {
                        volume.set_block_words(b as usize, &words[i * per..(i + 1) * per]);
                    }
                    tsdf_walk_ms.push(walk_ms);
                    tsdf_gpu_ms.push(gpu.gpu_ms());
                }
            } else {
                measured(heap, &mut tally, "integrate", warm, || {
                    which.integrate(&mut volume, &depth, &half, &key_pose)
                })
                .map_err(|e| format!("{e:?}"))?;
            }
            integrate_ms.push(tick.elapsed().as_secs_f64() * 1e3);
            let (preview, pw, ph) = depth_preview(&map, args.max_depth);
            let png = eidos_io::encode_png(&grey_lease(&preview, pw, ph, &pool)?)?;
            let record = serde_json::json!({
                "frame": key,
                "neighbours": chosen,
                "valid": report.valid as f64 / report.pixels.max(1) as f64,
                "consistent": map.depth.iter().filter(|d| **d > 0.0).count() as f64 / report.pixels.max(1) as f64,
                "filled": filled.filled,
                "plane_prior": prior_filled,
                "fill_planes": filled.planes,
                "textureless": filled.textureless as f64 / report.pixels.max(1) as f64,
                "sweep_ms": sweep_ms.last(),
                "cpu_stages_ms": (!args.gpu_sweep).then(|| sweep.stage_ms().iter().map(|(n, ms)| ((*n).to_string(), *ms)).collect::<std::collections::BTreeMap<_, _>>()),
                "gpu_ms": gpu_ms.last(),
                "gpu_cpu_ms": gpu_cpu_ms.last(),
                "gpu_grid_ms": gpu_grid_ms.last(),
                "gpu_projected": gpu_projected.last(),
                "integrate_ms": integrate_ms.last(),
                "depth_png": base64(&png),
            });
            if keyframe_count > 0 {
                keyframe_out.write_all(b",")?;
            }
            serde_json::to_writer(&mut keyframe_out, &record)?;
            keyframe_count += 1;
            eidos_core::stage_probe::leave("dense.keyframe");
            #[cfg(all(feature = "stage-metrics", target_os = "linux"))]
            eidos_benches::stage_metrics::frame_done();
            if keyframe_count == 1 || keyframe_count == 50 || keyframe_count == 200 {
                rss_checkpoint("keyframe", keyframe_count);
            }
            if args.mem_every > 0
                && (keyframe_count == 1 || keyframe_count.is_multiple_of(args.mem_every))
            {
                let mb = |b: usize| b as f64 / 1048576.0;
                let live = heap.map_or(0, |h| h.snapshot().live_bytes as usize);
                let kept_bytes: usize = kept.iter().map(|k| k.grey.capacity()).sum::<usize>()
                    + spare.iter().map(|v| v.capacity()).sum::<usize>();
                let prev_bytes: usize = previous
                    .iter()
                    .map(|(m, _)| {
                        m.depth.capacity() * 4 + m.confidence.capacity() * 4 + m.views.capacity()
                    })
                    .sum();
                let mesh_bytes = |m: &TriangleMesh| {
                    m.positions.capacity() * 12
                        + m.normals.capacity() * 12
                        + m.grey.capacity()
                        + m.triangles.capacity() * 12
                };
                let known = volume.memory_bytes()
                    + extractor.memory_bytes()
                    + mesh_bytes(&frozen)
                    + mesh_bytes(&piece)
                    + kept_bytes
                    + prev_bytes
                    + surface.capacity() * 48
                    + cloud.positions.capacity() * 24
                    + seen.capacity() * 40;
                let (rss, hwm) = rss_now();
                eprintln!(
                    "mem kf {keyframe_count}: live {:.1} rss {:.1} hwm {:.1} | known {:.1}: volume {:.1} extractor {:.1} frozen {:.1} piece {:.1} kept {:.1} prev {:.1} surface {:.1} cloud {:.1} seen {:.1} | other {:.1} | submaps {submaps}",
                    mb(live),
                    rss,
                    hwm,
                    mb(known),
                    mb(volume.memory_bytes()),
                    mb(extractor.memory_bytes()),
                    mb(mesh_bytes(&frozen)),
                    mb(mesh_bytes(&piece)),
                    mb(kept_bytes),
                    mb(prev_bytes),
                    mb(surface.capacity() * 48),
                    mb(cloud.positions.capacity() * 24),
                    mb(seen.capacity() * 40),
                    mb(live.saturating_sub(known)),
                );
            }
            if keyframe_count.is_multiple_of(args.snap_every) {
                let tick = Instant::now();
                snapshot(
                    &volume,
                    &mut cloud,
                    &mut seen,
                    &mut surface,
                    key,
                    args.voxel,
                    args.min_weight,
                );
                snap_ms += tick.elapsed().as_secs_f64() * 1e3;
            }
            if args.submap_keyframes > 0 && keyframe_count.is_multiple_of(args.submap_keyframes) {
                // The submap is done: its surface stays as it is, its mesh
                // joins the frozen ones, and the next keyframe starts afresh.
                snapshot(
                    &volume,
                    &mut cloud,
                    &mut seen,
                    &mut surface,
                    key,
                    args.voxel,
                    args.min_weight,
                );
                extractor.extract(
                    &volume,
                    &ExtractionConfig {
                        min_weight: args.min_weight,
                    },
                    &mut piece,
                );
                append_mesh(&mut frozen, &piece);
                frozen_submap.resize(frozen.positions.len(), submaps as u32);
                // The submap's volume is done: give its memory back, and the
                // extractor's cached meshes of it (the next volume rebuilds
                // its own, as `DenseMapper` does).
                volume.release();
                #[cfg(feature = "gpu")]
                if let Some(gpu) = gpu_tsdf.as_mut() {
                    gpu.clear();
                }
                extractor = MeshExtractor::new();
                seen.clear();
                submaps += 1;
            }
        }
        if !more {
            break;
        }
        frame += 1;
    }
    snapshot(
        &volume,
        &mut cloud,
        &mut seen,
        &mut surface,
        frame,
        args.voxel,
        args.min_weight,
    );
    rss_checkpoint("end of frames", keyframe_count);
    #[cfg(all(feature = "stage-metrics", target_os = "linux"))]
    if let Some(path) = &args.stage_metrics {
        let label = format!("dense_map_replay {}x{}", args.width, args.height);
        eidos_benches::stage_metrics::write_csv(path, &label)?;
        eprintln!("wrote {path}");
    }
    let mut mesh = TriangleMesh::default();
    let tick = Instant::now();
    extractor.extract(
        &volume,
        &ExtractionConfig {
            min_weight: args.min_weight,
        },
        &mut mesh,
    );
    let final_vertices = mesh.positions.len();
    append_mesh(&mut mesh, &frozen);
    // Each vertex's submap, for the duplicate-surface steps and the raw dump.
    let mut submap = vec![submaps as u32; final_vertices];
    submap.extend_from_slice(&frozen_submap);
    if !args.raw_mesh.is_empty() {
        write_raw_mesh(&args.raw_mesh, &mesh, &submap)?;
    }
    let post = PostConfig {
        min_component: args.min_component,
        ..args.post
    };
    let report = post_process(&mut mesh, &mut submap, args.voxel, &post);
    eprintln!(
        "post-process: {} duplicate, {} small-piece triangles removed; planar {} regions ({} vertices); {} holes filled",
        report.duplicate_triangles,
        report.component_triangles,
        report.planar.regions,
        report.planar.snapped,
        report.fill.filled,
    );
    if submaps > 0 {
        eprintln!(
            "{} submaps of {} keyframes",
            submaps + 1,
            args.submap_keyframes
        );
    }
    let mesh_ms = tick.elapsed().as_secs_f64() * 1e3;
    rss_checkpoint("after meshing", keyframe_count);
    let mut ply = Vec::new();
    write_mesh_ply(&mesh, PlyFormat::BinaryLittleEndian, &mut ply);
    let ply_path = args.out.trim_end_matches(".json").to_owned() + ".ply";
    std::fs::write(&ply_path, &ply)?;

    let median = |v: &[f64]| {
        let mut s = v.to_vec();
        s.sort_by(f64::total_cmp);
        s.get(s.len() / 2).copied().unwrap_or(0.0)
    };
    if args.compare_sweep {
        let c = &compare_total;
        eprintln!(
            "sweep_compare total: cpu valid {}, gpu valid {}, within 1 step {} ({:.3}% of cpu valid), cpu only {}, gpu only {}, both but off {}",
            c.cpu_valid,
            c.gpu_valid,
            c.within,
            100.0 * c.within as f64 / c.cpu_valid.max(1) as f64,
            c.cpu_only,
            c.gpu_only,
            c.both - c.within,
        );
    }
    #[cfg(feature = "gpu")]
    if let Some(cache) = &pipeline_cache {
        let bytes = cache
            .save()
            .map_err(|e| format!("pipeline cache save: {e}"))?;
        eprintln!("pipeline cache saved: {bytes} bytes");
    }
    if !tsdf_gpu_ms.is_empty() {
        eprintln!(
            "GPU TSDF: CPU walk median {:.2} ms, submit median {:.2} max {:.2} ms, GPU update median {:.2} ms (submit to done) over {} keyframes",
            median(&tsdf_walk_ms),
            median(&tsdf_submit_ms),
            tsdf_submit_ms.iter().copied().fold(0.0, f64::max),
            median(&tsdf_gpu_ms),
            tsdf_gpu_ms.len()
        );
    }
    if !gpu_stages.is_empty() {
        let line: Vec<String> = gpu_stages
            .iter()
            .map(|(label, v)| format!("{label} {:.2}", median(&v[4.min(v.len())..])))
            .collect();
        eprintln!(
            "GPU sweep stages, ms per keyframe (median after the first 4): {}",
            line.join(", ")
        );
    }
    if !gpu_ms.is_empty() {
        eprintln!(
            "GPU sweep submit to ready: median {:.1} ms, max {:.1} ms over {} keyframes",
            median(&gpu_ms),
            gpu_ms.iter().copied().fold(0.0, f64::max),
            gpu_ms.len()
        );
        // The first keyframes compile and size the GPU state: reported apart.
        let warm = 4.min(gpu_cpu_ms.len());
        let steady = |v: &[f64]| median(&v[warm..]);
        eprintln!(
            "GPU sweep vision-core time (keyframes after the first {warm}): median {:.2} ms (f64 grid nodes {:.2} ms, {:.1}% of the full grid projected), max {:.2} ms; the first {warm}: {:?} ms",
            steady(&gpu_cpu_ms),
            steady(&gpu_grid_ms),
            100.0 * steady(&gpu_projected),
            gpu_cpu_ms[warm..].iter().copied().fold(0.0, f64::max),
            gpu_cpu_ms[..warm]
                .iter()
                .map(|v| (v * 10.0).round() / 10.0)
                .collect::<Vec<_>>(),
        );
    }
    if !gpu_call_ms.is_empty() {
        let warm = 4.min(gpu_call_ms.len());
        let mut calls = gpu_call_ms[warm..].to_vec();
        calls.sort_by(f64::total_cmp);
        let p99 = calls
            .get((calls.len().saturating_sub(1) as f64 * 0.99).round() as usize)
            .copied()
            .unwrap_or(0.0);
        eprintln!(
            "GPU sweep longest call per keyframe (after the first {warm}): median {:.2} ms, p99 {:.2} ms, max {:.2} ms (submit median {:.2} max {:.2}, take median {:.2} max {:.2}); polls per keyframe median {:.0}, max {:.0}; the first {warm}: {:?} ms",
            median(&gpu_call_ms[warm..]),
            p99,
            calls.last().copied().unwrap_or(0.0),
            median(&gpu_submit_ms[warm..]),
            gpu_submit_ms[warm..].iter().copied().fold(0.0, f64::max),
            median(&gpu_take_ms[warm..]),
            gpu_take_ms[warm..].iter().copied().fold(0.0, f64::max),
            median(&gpu_polls[warm..]),
            gpu_polls[warm..].iter().copied().fold(0.0, f64::max),
            gpu_call_ms[..warm]
                .iter()
                .map(|v| (v * 10.0).round() / 10.0)
                .collect::<Vec<_>>(),
        );
    }
    if gpu_second_ms.len() > 4 {
        let part = |k: usize| {
            let v: Vec<f64> = gpu_second_ms[4..].iter().map(|s| s[k]).collect();
            (median(&v), v.iter().copied().fold(0.0, f64::max))
        };
        let (e, s, r) = (part(0), part(1), part(2));
        eprintln!(
            "GPU sweep second submission (after the first 4): encode median {:.2} max {:.2} ms, submit median {:.2} max {:.2} ms, readback start median {:.2} max {:.2} ms",
            e.0, e.1, s.0, s.1, r.0, r.1
        );
        let step = |k: usize| {
            let v: Vec<f64> = gpu_step_ms[4..].iter().map(|s| s[k]).collect();
            (median(&v), v.iter().copied().fold(0.0, f64::max))
        };
        let (b, g, st) = (step(0), step(1), step(2));
        eprintln!(
            "GPU sweep longest step per keyframe: submission step (rays, coarse, census) median {:.2} max {:.2} ms, bands median {:.2} max {:.2} ms, grid slice (with the second submission after the last) median {:.2} max {:.2} ms",
            st.0, st.1, b.0, b.1, g.0, g.1
        );
    }
    let families = 1 + args.sweep_dirs.len() * if args.opposite { 2 } else { 1 };
    eprintln!(
        "planes per pixel per family {:.2} (of {})",
        plane_pairs as f64 / (swept_pixels.max(1) * families) as f64,
        args.planes
    );
    if !cpu_stages.is_empty() {
        let line: Vec<String> = (0..cpu_stages[0].len())
            .map(|i| {
                let v: Vec<f64> = cpu_stages.iter().map(|s| s[i].1).collect();
                format!("{} {:.2}", cpu_stages[0][i].0, median(&v))
            })
            .collect();
        eprintln!(
            "CPU sweep stages, ms per keyframe (median): {}",
            line.join(", ")
        );
    }
    eprintln!(
        "{frame} frames, {} keyframes in {:.1} s; sweep median {:.0} ms, integrate median {:.0} ms ({})",
        keyframe_count,
        started.elapsed().as_secs_f64(),
        median(&sweep_ms),
        median(&integrate_ms),
        std::env::consts::ARCH
    );
    eprintln!(
        "volume {} blocks ({:.0} MB); surface {} voxels at the end, {} ever, {} revised away; mesh {} vertices, {} triangles ({:.0} ms); wrote {ply_path}",
        volume.block_count(),
        volume.memory_bytes() as f64 / 1e6,
        surface.iter().filter(|p| p[5] < 0.0).count(),
        surface.len(),
        surface.iter().filter(|p| p[5] >= 0.0).count(),
        mesh.positions.len(),
        mesh.triangles.len(),
        mesh_ms
    );
    keyframe_out.flush()?;
    drop(keyframe_out);
    tally.report();
    let r3 = |v: f32| (f64::from(v) * 1000.0).round() / 1000.0;
    // The document is streamed with its keys in sorted order.
    let mut out = std::io::BufWriter::new(File::create(&args.out)?);
    out.write_all(b"{")?;
    let mut sep = "";
    let mut field = |out: &mut std::io::BufWriter<File>, key: &str| -> Result<(), BoxError> {
        out.write_all(format!("{sep}\"{key}\":").as_bytes())?;
        sep = ",";
        Ok(())
    };
    field(&mut out, "causal")?;
    serde_json::to_writer(&mut out, &args.causal)?;
    field(&mut out, "depth_size")?;
    serde_json::to_writer(&mut out, &[hw / 2, hh / 2])?;
    field(&mut out, "frames")?;
    serde_json::to_writer(&mut out, &frame)?;
    field(&mut out, "halvings")?;
    serde_json::to_writer(&mut out, &args.halvings)?;
    field(&mut out, "keyframes")?;
    out.write_all(b"[")?;
    let mut kept_records = File::open(&keyframes_path)?;
    std::io::copy(&mut kept_records, &mut out)?;
    out.write_all(b"]")?;
    std::fs::remove_file(&keyframes_path)?;
    field(&mut out, "mesh")?;
    out.write_all(b"{\"grey\":")?;
    serde_json::to_writer(&mut out, &mesh.grey)?;
    out.write_all(b",\"positions\":[")?;
    for (n, p) in mesh.positions.iter().enumerate() {
        if n > 0 {
            out.write_all(b",")?;
        }
        serde_json::to_writer(&mut out, &[r3(p[0]), r3(p[1]), r3(p[2])])?;
    }
    out.write_all(b"],\"normals\":[")?;
    for (n, v) in mesh.normals.iter().enumerate() {
        if n > 0 {
            out.write_all(b",")?;
        }
        serde_json::to_writer(&mut out, &[r3(v[0]), r3(v[1]), r3(v[2])])?;
    }
    out.write_all(b"],\"triangles\":")?;
    serde_json::to_writer(&mut out, &mesh.triangles)?;
    out.write_all(b"}")?;
    field(&mut out, "platform")?;
    serde_json::to_writer(&mut out, std::env::consts::ARCH)?;
    field(&mut out, "surface")?;
    serde_json::to_writer(&mut out, &surface)?;
    field(&mut out, "sweep")?;
    serde_json::to_writer(
        &mut out,
        &serde_json::json!({
            "directions": args.sweep_dirs,
            "combine": format!("{:?}", args.sweep_combine),
            "fill_planes": args.fill_planes,
            "planes": args.planes,
            "min_depth": args.min_depth,
            "max_depth": args.max_depth,
            "min_margin": args.min_margin,
            "p2": args.p2,
            "census_radius": args.census_radius,
        }),
    )?;
    field(&mut out, "timing_ms")?;
    serde_json::to_writer(
        &mut out,
        &serde_json::json!({
            "sweep_median": median(&sweep_ms),
            "integrate_median": median(&integrate_ms),
            "sweep_total": sweep_ms.iter().sum::<f64>(),
            "integrate_total": integrate_ms.iter().sum::<f64>(),
            "snapshots_total": snap_ms,
            "mesh": mesh_ms,
        }),
    )?;
    field(&mut out, "voxel")?;
    serde_json::to_writer(&mut out, &f64::from(args.voxel))?;
    out.write_all(b"}")?;
    out.flush()?;
    rss_checkpoint("after JSON", keyframe_count);
    eprintln!("wrote {}", args.out);
    Ok(())
}

/// Writes the mesh as JSON (positions, normals, grey, triangles and each
/// vertex's submap), for `mesh_post`.
fn write_raw_mesh(path: &str, mesh: &TriangleMesh, submap: &[u32]) -> Result<(), BoxError> {
    let mut out = std::io::BufWriter::new(File::create(path)?);
    out.write_all(b"{\"positions\":")?;
    serde_json::to_writer(&mut out, &mesh.positions)?;
    out.write_all(b",\"normals\":")?;
    serde_json::to_writer(&mut out, &mesh.normals)?;
    out.write_all(b",\"grey\":")?;
    serde_json::to_writer(&mut out, &mesh.grey)?;
    out.write_all(b",\"triangles\":")?;
    serde_json::to_writer(&mut out, &mesh.triangles)?;
    out.write_all(b",\"submap\":")?;
    serde_json::to_writer(&mut out, submap)?;
    out.write_all(b"}")?;
    Ok(())
}

/// Appends `piece` to `mesh`, renumbering its vertices.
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

/// Records the surface's life: a surface voxel that appears gets an entry
/// `[x, y, z, grey, appeared, gone]` (`gone` -1 while it lasts), and one
/// that later views carve away or overturn gets its `gone` frame. A voxel
/// that comes back gets a new entry.
fn snapshot(
    volume: &TsdfVolume,
    cloud: &mut PointCloud,
    alive: &mut HashMap<[i32; 3], usize>,
    surface: &mut Vec<[f64; 6]>,
    frame: usize,
    voxel: f32,
    min_weight: f32,
) {
    extract_surface_points(volume, &CloudConfig { min_weight }, cloud);
    let mut now: HashMap<[i32; 3], usize> = HashMap::with_capacity(cloud.positions.len());
    for (i, p) in cloud.positions.iter().enumerate() {
        let key = p.map(|v| (v / voxel).floor() as i32);
        let entry = match alive.get(&key) {
            Some(&entry) => entry,
            None => {
                let grey = cloud.grey.get(i).copied().unwrap_or(128);
                let r = |v: f32| (f64::from(v) * 1000.0).round() / 1000.0;
                surface.push([
                    r(p[0]),
                    r(p[1]),
                    r(p[2]),
                    f64::from(grey),
                    frame as f64,
                    -1.0,
                ]);
                surface.len() - 1
            }
        };
        now.insert(key, entry);
    }
    for (key, &entry) in alive.iter() {
        if !now.contains_key(key) {
            surface[entry][5] = frame as f64;
        }
    }
    *alive = now;
}
