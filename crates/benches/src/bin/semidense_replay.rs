//! Dense reconstruction of a recorded video with the semi-dense depth
//! filter (`eidos-depth`'s `SemiDenseFilter`) in place of the keyframe plane
//! sweep: the same TSDF fusion, mesh and JSON shape as `dense_map_replay`,
//! so the same scorers apply (`demo/agree.py`, `synth/eval_synth.py`).
//!
//! ```text
//! semidense_replay MAP_JSON RAW[,RAW] WIDTH HEIGHT [--out semi.json]
//!     [--halvings 2] [--key-every 6] [--key-baseline 0.0]
//!     [--max-pixels 2048] [--samples 5] [--passes 2] [--sigmas 2]
//!     [--pattern 2] [--gradient 12] [--min-ncc 0.7] [--geometry 0.3]
//!     [--photometry 1.0] [--converged 0.03] [--min-inlier 0.7] [--prior 5]
//!     [--min-depth 0.3] [--max-depth 8] [--voxel 0.04] [--snap-every 5]
//!     [--max-weight 16] [--min-weight 2] [--depth-weight 3] [--depth-out DIR]
//! ```
//!
//! Every posed frame refines the filter's seeds (`update`, a fixed pixel
//! budget per frame). A new reference keyframe starts when `--key-every`
//! posed frames have passed or, with `--key-baseline M`, when the camera has
//! moved `M` metres from the reference. The previous reference's converged
//! depth is fused into the volume at that moment, and its seeds carry into
//! the new one. Per-frame cost is `update`'s time; fusion is timed apart.
//! `--depth-out DIR` also writes each reference's converged depth as
//! `DIR/NNNNNN.f32` (little-endian f32 z-depth, row-major, 0 where none),
//! the layout of `synth_scene`'s ground-truth depth.

use eidos_frame::BorrowedLuma;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Read, Write};
use std::time::Instant;

use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, RotationMatrix3,
    Se3Transform, Translation3,
};
use eidos_core::{BufferPool, ColorSpace, FourCc, FrameLease, FrameMeta, MediaFormat, Resolution};
use eidos_depth::{DepthMap, SemiDenseConfig, SemiDenseFilter, downsample_half, half_calibration};
use eidos_reconstruction::{
    CloudConfig, DepthImage, ExtractionConfig, IntegrationConfig, MeshExtractor, PlyFormat,
    PointCloud, PostConfig, TriangleMesh, TsdfConfig, TsdfIntegrator, TsdfVolume,
    extract_surface_points, post_process, write_mesh_ply,
};

type BoxError = Box<dyn std::error::Error>;

struct Args {
    map: String,
    raws: Vec<String>,
    width: usize,
    height: usize,
    out: String,
    halvings: usize,
    key_every: usize,
    key_baseline: f64,
    voxel: f32,
    truncation: f32,
    max_weight: f32,
    min_weight: f32,
    snap_every: usize,
    /// Fusion weight `(M / depth)^2`, as in `dense_map_replay` (0: none).
    depth_weight: f32,
    /// Directory for each reference's converged depth (empty: none).
    depth_out: String,
    start: usize,
    end: usize,
    filter: SemiDenseConfig,
}

fn parse_args() -> Result<Args, BoxError> {
    let mut positional = std::env::args().skip(1);
    let map = positional.next().ok_or("MAP_JSON")?;
    let raws: Vec<String> = positional
        .next()
        .ok_or("RAW[,RAW]")?
        .split(',')
        .map(str::to_owned)
        .collect();
    let width: usize = positional.next().ok_or("WIDTH")?.parse()?;
    let height: usize = positional.next().ok_or("HEIGHT")?.parse()?;
    let mut filter = SemiDenseConfig::default();
    let mut args = Args {
        map,
        raws,
        width,
        height,
        out: "semidense.json".into(),
        halvings: 2,
        key_every: 6,
        key_baseline: 0.0,
        voxel: 0.04,
        truncation: 0.0,
        max_weight: 16.0,
        min_weight: 2.0,
        snap_every: 5,
        depth_weight: 3.0,
        depth_out: String::new(),
        start: 0,
        end: usize::MAX,
        filter,
    };
    let rest: Vec<String> = positional.collect();
    let mut i = 0;
    while i < rest.len() {
        let flag = rest[i].as_str();
        let value = rest.get(i + 1).ok_or("flag without a value")?;
        match flag {
            "--out" => args.out = value.clone(),
            "--halvings" => args.halvings = value.parse()?,
            "--key-every" => args.key_every = value.parse()?,
            "--key-baseline" => args.key_baseline = value.parse()?,
            "--voxel" => args.voxel = value.parse()?,
            "--truncation" => args.truncation = value.parse()?,
            "--max-weight" => args.max_weight = value.parse()?,
            "--min-weight" => args.min_weight = value.parse()?,
            "--snap-every" => args.snap_every = value.parse()?,
            "--depth-weight" => args.depth_weight = value.parse()?,
            "--depth-out" => args.depth_out = value.clone(),
            "--start" => args.start = value.parse()?,
            "--end" => args.end = value.parse()?,
            "--min-depth" => filter.min_depth = value.parse()?,
            "--max-depth" => filter.max_depth = value.parse()?,
            "--max-pixels" => filter.max_pixels = value.parse()?,
            "--samples" => filter.samples = value.parse()?,
            "--passes" => filter.passes = value.parse()?,
            "--sigmas" => filter.search_sigmas = value.parse()?,
            "--search-px" => filter.search_px = value.parse()?,
            "--pattern" => filter.pattern_px = value.parse()?,
            "--patch" => filter.patch = value.parse()?,
            "--gradient" => filter.gradient = value.parse()?,
            "--cell" => filter.cell_px = value.parse()?,
            "--min-ncc" => filter.min_ncc = value.parse()?,
            "--geometry" => filter.geometry_px = value.parse()?,
            "--photometry" => filter.photometry_px = value.parse()?,
            "--converged" => filter.converged_rel = value.parse()?,
            "--min-inlier" => filter.min_inlier = value.parse()?,
            "--prior" => filter.prior_shape = value.parse()?,
            "--reset-after" => filter.reset_after = value.parse()?,
            "--reset-inlier" => filter.reset_inlier = value.parse()?,
            "--carry-inlier" => filter.carry_inlier = value.parse()?,
            _ => return Err(format!("unknown flag {flag}").into()),
        }
        i += 2;
    }
    args.filter = filter;
    Ok(args)
}

/// The camera and the poses of a live or tag map (as `dense_map_replay`).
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

/// `pixels` (`width` x `height`) halved `halvings` times, tight, into `out`.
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
    Ok(())
}

/// The per-pixel fusion weights of a keyframe: `(M / depth)^2` (as in
/// `dense_map_replay`) times the converged depth's quality `(rel_0 / rel)^2`,
/// capped at 1, normalized to a mean of 1 over the valid pixels.
fn fusion_weights(
    map: &DepthMap,
    deviation: &[f32],
    config: &SemiDenseConfig,
    depth_weight: f32,
) -> Vec<f32> {
    let mut out = vec![0.0f32; map.depth.len()];
    for (i, &z) in map.depth.iter().enumerate() {
        if z <= 0.0 {
            continue;
        }
        let mut w = 1.0f32;
        if depth_weight > 0.0 {
            w *= ((depth_weight / z).powi(2)).min(1.0);
        }
        let rel = deviation[i].max(1e-6);
        w *= ((config.converged_rel / rel).powi(2)).min(1.0);
        out[i] = w;
    }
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

/// A depth map at quarter size as inverse depth in 8 bits (near is bright,
/// no depth is black), for a viewer and for `demo/agree.py`.
fn depth_preview(map: &DepthMap, max_depth: f64) -> (Vec<u8>, usize, usize) {
    let (w, h) = (map.width() / 2, map.height() / 2);
    let mut out = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            let d = map.depth[(2 * y) * map.width() + 2 * x];
            if d > 0.0 {
                let (far, near) = (1.0 / max_depth as f32, 1.0 / 0.8);
                out[y * w + x] =
                    (1.0 + 254.0 * ((1.0 / d - far) / (near - far)).clamp(0.0, 1.0)) as u8;
            }
        }
    }
    (out, w, h)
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

/// Records the surface's life (as `dense_map_replay`): `[x, y, z, grey,
/// appeared, gone]`, `gone` -1 while it lasts.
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

fn percentile(values: &[f64], p: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mut s = values.to_vec();
    s.sort_by(f64::total_cmp);
    let index = ((s.len() - 1) as f64 * p).round() as usize;
    s[index]
}

/// Peak resident memory of this process, in kB (`VmHWM`).
fn peak_rss_kb() -> f64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmHWM:"))
                .and_then(|l| l.split_whitespace().nth(1).and_then(|v| v.parse().ok()))
        })
        .unwrap_or(0.0)
}

/// The reference keyframe in progress: its frame, pose, grey and the frames
/// its filter has been updated with.
struct Reference {
    frame: usize,
    pose: Se3Transform,
    grey: Vec<u8>,
    neighbours: Vec<usize>,
    update_ms: f64,
    posed_since: usize,
}

fn main() -> Result<(), BoxError> {
    let args = parse_args()?;
    let (calibration, poses) = load_map(&args.map)?;
    let mut half = calibration;
    for _ in 0..args.halvings {
        half = half_calibration(&half);
    }
    let (hw, hh) = (args.width >> args.halvings, args.height >> args.halvings);
    let mut filter = SemiDenseFilter::new(args.filter);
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
    let mut integrator = TsdfIntegrator::new(IntegrationConfig {
        min_depth: args.filter.min_depth as f32,
        max_depth: args.filter.max_depth as f32,
        silhouette_weight: 1.0,
        free_space_carving: false,
        ..IntegrationConfig::default()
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
    let mut grey = Vec::new();
    let mut scratch = Vec::new();
    let mut depth = DepthMap::new();
    let mut deviation = Vec::new();
    let mut cloud = PointCloud::default();
    let mut extractor = MeshExtractor::new();
    let mut mesh = TriangleMesh::default();
    let mut surface: Vec<[f64; 6]> = Vec::new();
    let mut seen: HashMap<[i32; 3], usize> = HashMap::new();
    let keyframes_path = format!("{}.keyframes.tmp", args.out);
    let mut keyframe_out = std::io::BufWriter::new(File::create(&keyframes_path)?);
    let mut keyframe_count = 0usize;
    let mut reference: Option<Reference> = None;
    let (mut update_ms, mut key_ms, mut integrate_ms, mut snap_ms) =
        (Vec::new(), Vec::new(), Vec::new(), 0.0);
    let (mut refined, mut matched) = (0usize, 0usize);
    let (mut posed_count, mut frame) = (0usize, 0usize);
    let started = Instant::now();

    // Finalizes the reference: fuses its converged depth into the volume and
    // writes its record (the closure keeps the many borrows in one place).
    let mut finish = |key: Reference,
                      filter: &SemiDenseFilter,
                      keyframe_count: &mut usize,
                      keyframe_out: &mut std::io::BufWriter<File>,
                      volume: &mut TsdfVolume,
                      integrator: &mut TsdfIntegrator,
                      surface: &mut Vec<[f64; 6]>,
                      seen: &mut HashMap<[i32; 3], usize>,
                      cloud: &mut PointCloud,
                      snap_ms: &mut f64,
                      integrate_ms: &mut Vec<f64>|
     -> Result<(), BoxError> {
        filter.converged(&mut depth, &mut deviation);
        let mut ages_here: Vec<f64> = Vec::new();
        let active = filter.active_count().max(1);
        let converged = depth.valid_count();
        if !args.depth_out.is_empty() {
            let bytes: Vec<u8> = depth.depth.iter().flat_map(|d| d.to_le_bytes()).collect();
            std::fs::write(format!("{}/{:06}.f32", args.depth_out, key.frame), bytes)?;
        }
        for &index in filter.active_indices() {
            let index = index as usize;
            if let (true, Some(age)) = (depth.depth[index] > 0.0, filter.seed_age(index)) {
                ages_here.push(f64::from(age));
            }
        }
        let median_age = percentile(&ages_here, 0.5);
        let tick = Instant::now();
        let weights = fusion_weights(&depth, &deviation, &args.filter, args.depth_weight);
        let fused = DepthImage::tight(&depth.depth, hw, hh)
            .and_then(|d| d.with_weight(&weights))
            .and_then(|d| d.with_grey(&key.grey, hw))
            .map_err(|e| format!("{e:?}"))?;
        integrator
            .integrate(volume, &fused, &half, &key.pose)
            .map_err(|e| format!("{e:?}"))?;
        integrate_ms.push(tick.elapsed().as_secs_f64() * 1e3);
        let (preview, pw, ph) = depth_preview(&depth, args.filter.max_depth);
        let png = eidos_io::encode_png(&grey_lease(&preview, pw, ph, &pool)?)?;
        let record = serde_json::json!({
            "frame": key.frame,
            "neighbours": key.neighbours,
            "valid": converged as f64 / active as f64,
            "active": filter.active_count(),
            "seeded": filter.seeded_count(),
            "converged": converged,
            "age_median": median_age,
            "update_ms": key.update_ms,
            "integrate_ms": integrate_ms.last(),
            "depth_png": base64(&png),
        });
        if *keyframe_count > 0 {
            keyframe_out.write_all(b",")?;
        }
        serde_json::to_writer(&mut *keyframe_out, &record)?;
        *keyframe_count += 1;
        if keyframe_count.is_multiple_of(args.snap_every) {
            let tick = Instant::now();
            snapshot(
                volume,
                cloud,
                seen,
                surface,
                key.frame,
                args.voxel,
                args.min_weight,
            );
            *snap_ms += tick.elapsed().as_secs_f64() * 1e3;
        }
        Ok(())
    };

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
        if !more {
            break;
        }
        if frame < args.start {
            frame += 1;
            continue;
        }
        if let Some(&pose) = poses.get(&frame) {
            halve_into(
                &pixels,
                args.width,
                args.height,
                args.halvings,
                &mut grey,
                &mut scratch,
            )?;
            posed_count += 1;
            // A keyframe every `key-every` posed frames, or as soon as the
            // camera has moved `key-baseline` from the reference.
            let need_key = match &mut reference {
                None => true,
                Some(r) => {
                    r.posed_since += 1;
                    let moved =
                        args.key_baseline > 0.0 && distance(&r.pose, &pose) >= args.key_baseline;
                    moved || r.posed_since >= args.key_every.max(1)
                }
            };
            if need_key {
                if let Some(old) = reference.take() {
                    let tick = Instant::now();
                    finish(
                        old,
                        &filter,
                        &mut keyframe_count,
                        &mut keyframe_out,
                        &mut volume,
                        &mut integrator,
                        &mut surface,
                        &mut seen,
                        &mut cloud,
                        &mut snap_ms,
                        &mut integrate_ms,
                    )?;
                    key_ms.push(tick.elapsed().as_secs_f64() * 1e3);
                }
                let image = BorrowedLuma::tight_grey(&grey, hw, hh)?;
                let tick = Instant::now();
                filter.set_reference(&half, image, pose)?;
                key_ms.push(tick.elapsed().as_secs_f64() * 1e3);
                reference = Some(Reference {
                    frame,
                    pose,
                    grey: grey.clone(),
                    neighbours: Vec::new(),
                    update_ms: 0.0,
                    posed_since: 0,
                });
            } else if let Some(r) = reference.as_mut() {
                let image = BorrowedLuma::tight_grey(&grey, hw, hh)?;
                let tick = Instant::now();
                let report = filter.update(&half, image, pose)?;
                let elapsed = tick.elapsed().as_secs_f64() * 1e3;
                update_ms.push(elapsed);
                r.update_ms += elapsed;
                r.neighbours.push(frame);
                refined += report.refined;
                matched += report.matched;
            }
        }
        frame += 1;
    }
    if let Some(last) = reference.take() {
        finish(
            last,
            &filter,
            &mut keyframe_count,
            &mut keyframe_out,
            &mut volume,
            &mut integrator,
            &mut surface,
            &mut seen,
            &mut cloud,
            &mut snap_ms,
            &mut integrate_ms,
        )?;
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

    let tick = Instant::now();
    extractor.extract(
        &volume,
        &ExtractionConfig {
            min_weight: args.min_weight,
        },
        &mut mesh,
    );
    let post = PostConfig {
        min_component: 30,
        ..PostConfig::default()
    };
    let mut submap = vec![0u32; mesh.positions.len()];
    let report = post_process(&mut mesh, &mut submap, args.voxel, &post);
    eprintln!(
        "post-process: {} duplicate, {} small-piece triangles removed; {} holes filled",
        report.duplicate_triangles, report.component_triangles, report.fill.filled
    );
    let mesh_ms = tick.elapsed().as_secs_f64() * 1e3;
    let mut ply = Vec::new();
    write_mesh_ply(&mesh, PlyFormat::BinaryLittleEndian, &mut ply);
    let ply_path = args.out.trim_end_matches(".json").to_owned() + ".ply";
    std::fs::write(&ply_path, &ply)?;

    let median = |v: &[f64]| percentile(v, 0.5);
    let total_update: f64 = update_ms.iter().sum();
    let total_key: f64 = key_ms.iter().sum();
    eprintln!(
        "{frame} frames, {posed_count} posed, {keyframe_count} keyframes in {:.1} s; update median {:.3} ms p90 {:.3} ms mean {:.3} ms; set_reference median {:.2} ms; integrate median {:.1} ms; refined {refined}, matched {matched} ({})",
        started.elapsed().as_secs_f64(),
        median(&update_ms),
        percentile(&update_ms, 0.9),
        update_ms.iter().sum::<f64>() / update_ms.len().max(1) as f64,
        median(&key_ms),
        median(&integrate_ms),
        std::env::consts::ARCH
    );
    eprintln!(
        "mesh {} vertices, {} triangles ({:.0} ms); wrote {ply_path}",
        mesh.positions.len(),
        mesh.triangles.len(),
        mesh_ms
    );
    keyframe_out.flush()?;
    drop(keyframe_out);
    let r3 = |v: f32| (f64::from(v) * 1000.0).round() / 1000.0;
    let mut out = std::io::BufWriter::new(File::create(&args.out)?);
    out.write_all(b"{")?;
    let mut sep = "";
    let mut entry = |out: &mut std::io::BufWriter<File>, key: &str| -> Result<(), BoxError> {
        out.write_all(format!("{sep}\"{key}\":").as_bytes())?;
        sep = ",";
        Ok(())
    };
    entry(&mut out, "causal")?;
    serde_json::to_writer(&mut out, &false)?;
    entry(&mut out, "depth_size")?;
    serde_json::to_writer(&mut out, &[hw / 2, hh / 2])?;
    entry(&mut out, "frames")?;
    serde_json::to_writer(&mut out, &frame)?;
    entry(&mut out, "halvings")?;
    serde_json::to_writer(&mut out, &args.halvings)?;
    entry(&mut out, "keyframes")?;
    out.write_all(b"[")?;
    std::io::copy(&mut File::open(&keyframes_path)?, &mut out)?;
    out.write_all(b"]")?;
    std::fs::remove_file(&keyframes_path)?;
    entry(&mut out, "mesh")?;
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
    entry(&mut out, "platform")?;
    serde_json::to_writer(&mut out, std::env::consts::ARCH)?;
    entry(&mut out, "surface")?;
    serde_json::to_writer(&mut out, &surface)?;
    entry(&mut out, "sweep")?;
    serde_json::to_writer(
        &mut out,
        &serde_json::json!({
            "method": "semidense",
            "max_depth": args.filter.max_depth,
            "min_depth": args.filter.min_depth,
            "key_every": args.key_every,
            "key_baseline": args.key_baseline,
            "max_pixels": args.filter.max_pixels,
            "samples": args.filter.samples,
            "passes": args.filter.passes,
            "pattern_px": args.filter.pattern_px,
            "gradient": args.filter.gradient,
            "min_ncc": args.filter.min_ncc,
            "converged_rel": args.filter.converged_rel,
            "min_inlier": args.filter.min_inlier,
        }),
    )?;
    entry(&mut out, "timing_ms")?;
    serde_json::to_writer(
        &mut out,
        &serde_json::json!({
            "update_median": median(&update_ms),
            "update_p90": percentile(&update_ms, 0.9),
            "update_mean": update_ms.iter().sum::<f64>() / update_ms.len().max(1) as f64,
            "update_total": total_update,
            "set_reference_median": median(&key_ms),
            "set_reference_total": total_key,
            "integrate_median": median(&integrate_ms),
            "integrate_total": integrate_ms.iter().sum::<f64>(),
            "snapshots_total": snap_ms,
            "mesh": mesh_ms,
        }),
    )?;
    entry(&mut out, "memory")?;
    serde_json::to_writer(&mut out, &serde_json::json!({"peak_rss_kb": peak_rss_kb()}))?;
    entry(&mut out, "voxel")?;
    serde_json::to_writer(&mut out, &f64::from(args.voxel))?;
    out.write_all(b"}")?;
    out.flush()?;
    eprintln!("wrote {}", args.out);
    Ok(())
}
