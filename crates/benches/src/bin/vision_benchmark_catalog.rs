//! Reproducible end-to-end Eidos Vision Benchmark Catalog (320x240 up to 4K).
//!
//! Generates a deterministic NAPA-style multi-tag perspective video corpus and
//! stereo depth pairs across 6 standard resolutions (`320x240`, `640x480`,
//! `1280x720`, `1280x800`, `1920x1080`, `3840x2160`) and benchmarks:
//!
//! 1. **AprilTag 36h11 Full-Frame Acquisition** (1-thread & 4-thread)
//! 2. **AprilTag 36h11 Tracked (`TrackedTagDetector`)** (1-thread & 4-thread)
//! 3. **AprilTag 36h11 + 6-DOF IPPE Multi-Tag Pose** (1-thread & 4-thread)
//! 4. **Stereo SGBM & Stereo BM Depth** (`320x240`, `640x360`, `640x480` per eye)
//! 5. **Live 3D Mapping (`LiveMapper`)** (`640x400`, `640x480`)
//!
//! For every benchmark case it measures:
//! - **FPS** (`1000.0 / avg_ms`)
//! - **Latency**: **AVG / P50 / P90 / P99 / MAX (ms)**
//! - **Peak RSS** (`VmHWM` MiB from `/proc/self/status`) and current `VmRSS` (MiB)
//! - **Process CPU utilization (%)** (`(utime + stime) / wall_s * 100` from `/proc/self/stat`)
//!
//! Emits both Markdown tables and machine-readable JSON (`--json PATH`), and
//! optionally exports the exact deterministic PNG frames (`--dump-frames DIR`)
//! so `scripts/bench-vision-opencv-compare.py` can benchmark OpenCV on the exact
//! same pixels and hardware.
//!
//! Zero `unsafe` code; cross-compiles cleanly for `aarch64-unknown-linux-gnu`
//! and `aarch64-unknown-linux-musl` without Daedalus or GPU dependencies.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use eidos_aruco::{
    ArucoDetections, ArucoDictionaryKind, ArucoMaskPrep, ArucoMaskPrepConfig, ArucoQuads, BitGrid,
    CandidateQuadFinder, CandidateQuadFinderConfig, CompactRunImage, CornerRefineCornersArgs,
    CornerRefiner, CornerRefinerConfig, DecodeSubpixelQuadsArgs, KnownTag, KnownTagPoses,
    MarkerValidateSubpixelArgs, MarkerValidationConfig, MarkerValidator, MultiTagPose,
    MultiTagPoseArgs, MultiTagPoseConfig, MultiTagPoseEstimator, PnpRefineConfig, QuadDecodePolicy,
    QuadDetectionDecoder, RefinedCorners, SUBPIXEL_QUAD_EDGE_OFFSET, TagCornersArgs,
    ValidatedDetections, dictionary, rescale_quads_subpixel,
};
use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, RotationMatrix3,
    Se3Transform, Translation3,
};
use eidos_core::{
    BandExecutor, ColorRange, ColorSpace, EidosError, FourCc, FrameLease, FrameLeaseCompat as _,
    FrameRef, InlineExecutor, MediaFormat, Resolution, ScopedThreadExecutor,
    frame_from_visible_bytes,
};
use eidos_depth::{StereoBm, StereoBmConfig, StereoSgbm, StereoSgbmConfig};
use eidos_detectors::aruco::{
    TrackedTagConfig, TrackedTagDetector, TrackedTagOutput, TrackedTagStages,
};
use eidos_frame::BorrowedLuma;
use eidos_frame::pyramid::{box_downscale_luma_into_ref, box_downscale_luma_ref};
use eidos_mapping::{CameraSetup, FrameInput, LiveMapper, MapperConfig};
use serde_json::{Value, json};

type BoxError = Box<dyn std::error::Error>;

const DEFAULT_RESOLUTIONS: &[(u32, u32)] = &[
    (320, 240),
    (640, 480),
    (1280, 720),
    (1280, 800),
    (1920, 1080),
    (3840, 2160),
];

const DEFAULT_STEREO_RESOLUTIONS: &[(u32, u32)] = &[(320, 240), (640, 360), (640, 480)];
const DEFAULT_LIVE_MAP_RESOLUTIONS: &[(u32, u32)] = &[(640, 400), (640, 480)];
const FRAME_INTERVAL_NS: u64 = 33_333_333;

#[derive(Clone, Debug)]
struct Args {
    frames: usize,
    frames_4k: usize,
    warmup: usize,
    min_wall_ms: u64,
    tags_list: Vec<usize>,
    resolutions: Vec<(u32, u32)>,
    threads: Vec<usize>,
    suites: Vec<String>,
    json_out: Option<PathBuf>,
    markdown_out: Option<PathBuf>,
    dump_frames: Option<PathBuf>,
}

impl Default for Args {
    fn default() -> Self {
        Self {
            frames: 32,
            frames_4k: 12,
            warmup: 4,
            min_wall_ms: 250,
            tags_list: vec![4],
            resolutions: DEFAULT_RESOLUTIONS.to_vec(),
            threads: vec![1, 4],
            suites: vec![
                "apriltag_full".to_owned(),
                "apriltag_tracked".to_owned(),
                "apriltag_pose".to_owned(),
                "stereo".to_owned(),
                "live_map".to_owned(),
            ],
            json_out: None,
            markdown_out: None,
            dump_frames: None,
        }
    }
}

fn parse_resolutions(spec: &str) -> Result<Vec<(u32, u32)>, BoxError> {
    let mut out = Vec::new();
    for item in spec.split(',').filter(|s| !s.is_empty()) {
        let (ws, hs) = item
            .split_once('x')
            .or_else(|| item.split_once('X'))
            .ok_or_else(|| format!("invalid resolution '{item}', expected WxH"))?;
        out.push((ws.parse::<u32>()?, hs.parse::<u32>()?));
    }
    if out.is_empty() {
        return Err("empty resolution list".into());
    }
    Ok(out)
}

fn parse_args() -> Result<Args, BoxError> {
    let mut args = Args::default();
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        match flag.as_str() {
            "--frames" => {
                args.frames = it.next().ok_or("--frames needs a value")?.parse()?;
            }
            "--frames-4k" => {
                args.frames_4k = it.next().ok_or("--frames-4k needs a value")?.parse()?;
            }
            "--warmup" => {
                args.warmup = it.next().ok_or("--warmup needs a value")?.parse()?;
            }
            "--min-wall-ms" => {
                args.min_wall_ms = it.next().ok_or("--min-wall-ms needs a value")?.parse()?;
            }
            "--tags" => {
                let raw = it.next().ok_or("--tags needs a value")?;
                args.tags_list = raw
                    .split(',')
                    .filter(|s| !s.is_empty())
                    .map(|s| s.parse::<usize>())
                    .collect::<Result<Vec<_>, _>>()?;
            }
            "--resolutions" => {
                let raw = it.next().ok_or("--resolutions needs a value")?;
                args.resolutions = parse_resolutions(&raw)?;
            }
            "--threads" => {
                let raw = it.next().ok_or("--threads needs a value")?;
                args.threads = raw
                    .split(',')
                    .filter(|s| !s.is_empty())
                    .map(|s| s.parse::<usize>())
                    .collect::<Result<Vec<_>, _>>()?;
            }
            "--suites" => {
                let raw = it.next().ok_or("--suites needs a value")?;
                if raw == "all" {
                    args.suites = Args::default().suites;
                } else {
                    args.suites = raw
                        .split(',')
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned)
                        .collect();
                }
            }
            "--json" => {
                args.json_out = Some(PathBuf::from(it.next().ok_or("--json needs a path")?));
            }
            "--markdown" => {
                args.markdown_out =
                    Some(PathBuf::from(it.next().ok_or("--markdown needs a path")?));
            }
            "--dump-frames" => {
                args.dump_frames = Some(PathBuf::from(
                    it.next().ok_or("--dump-frames needs a directory")?,
                ));
            }
            "--help" | "-h" => {
                println!(
                    "Usage: vision_benchmark_catalog [OPTIONS]\n\
                     \nOptions:\n\
                     \x20 --frames N          Timed frames per case <4K (default: 32)\n\
                     \x20 --frames-4k N       Timed frames for 4K cases (default: 12)\n\
                     \x20 --warmup N          Warmup frames before timing (default: 4)\n\
                     \x20 --tags LIST         Comma-separated tag counts: 1,4,8 (default: 4)\n\
                     \x20 --resolutions LIST  Comma-separated WxH list (default: 320x240..3840x2160)\n\
                     \x20 --threads LIST      Comma-separated thread counts (default: 1,4)\n\
                     \x20 --suites LIST       all or subset of apriltag_full,apriltag_tracked,apriltag_pose,stereo,live_map\n\
                     \x20 --json PATH         Write JSON report\n\
                     \x20 --markdown PATH     Write Markdown report\n\
                     \x20 --dump-frames DIR   Export exact PNG frames + manifest.json for OpenCV comparison"
                );
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument: {other}").into()),
        }
    }
    Ok(args)
}

// ---------------------------------------------------------------------------
// Zero-unsafe Linux resource telemetry (/proc/self/status & /proc/self/stat)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default)]
struct MemStats {
    vm_hwm_mib: f64,
    vm_rss_mib: f64,
}

fn read_proc_mem() -> MemStats {
    let Ok(text) = fs::read_to_string("/proc/self/status") else {
        return MemStats::default();
    };
    let mut stats = MemStats::default();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("VmHWM:") {
            if let Some(kb) = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse::<u64>().ok())
            {
                stats.vm_hwm_mib = kb as f64 / 1024.0;
            }
        } else if let Some(rest) = line.strip_prefix("VmRSS:")
            && let Some(kb) = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse::<u64>().ok())
        {
            stats.vm_rss_mib = kb as f64 / 1024.0;
        }
    }
    stats
}

/// Returns cumulative process CPU time (user + system across all threads) in
/// seconds by reading `/proc/self/stat` (Linux USER_HZ = 100).
fn read_proc_cpu_seconds() -> f64 {
    let Ok(text) = fs::read_to_string("/proc/self/stat") else {
        return 0.0;
    };
    let Some(end_comm) = text.rfind(')') else {
        return 0.0;
    };
    let fields: Vec<&str> = text[end_comm + 1..].split_whitespace().collect();
    // After ") ", field[0] is state (field 3 overall); utime is field 14 (idx 11), stime is field 15 (idx 12).
    if fields.len() <= 12 {
        return 0.0;
    }
    let utime = fields[11].parse::<u64>().unwrap_or(0);
    let stime = fields[12].parse::<u64>().unwrap_or(0);
    (utime + stime) as f64 / 100.0
}

fn host_cpu_model() -> String {
    if let Ok(text) = fs::read_to_string("/proc/cpuinfo") {
        for key in ["model name", "Model", "Hardware", "CPU part"] {
            for line in text.lines() {
                if let Some(rest) = line.strip_prefix(key)
                    && let Some((_, val)) = rest.split_once(':')
                {
                    let trimmed = val.trim();
                    if !trimmed.is_empty() {
                        return trimmed.to_owned();
                    }
                }
            }
        }
    }
    std::env::consts::ARCH.to_owned()
}

// ---------------------------------------------------------------------------
// Percentile & record summaries (AVG / P50 / P90 / P99 / MAX — never min)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct BenchRecord {
    suite: String,
    variant: String,
    width: u32,
    height: u32,
    threads: usize,
    tags: usize,
    frames: usize,
    fps: f64,
    avg_ms: f64,
    p50_ms: f64,
    p90_ms: f64,
    p99_ms: f64,
    max_ms: f64,
    cpu_pct: f64,
    rss_mib: f64,
    peak_rss_mib: f64,
    note: String,
}

fn summarize_samples(
    suite: &str,
    variant: &str,
    width: u32,
    height: u32,
    threads: usize,
    tags: usize,
    samples_ms: &[f64],
    wall_s: f64,
    cpu_s: f64,
    note: String,
) -> BenchRecord {
    let mut s = samples_ms.to_vec();
    s.sort_by(f64::total_cmp);
    let n = s.len().max(1);
    let avg_ms = s.iter().sum::<f64>() / n as f64;
    let pct = |p: f64| -> f64 {
        let idx = ((p * n as f64).ceil() as usize)
            .saturating_sub(1)
            .min(n - 1);
        s[idx]
    };
    let p50_ms = pct(0.50);
    let p90_ms = pct(0.90);
    let p99_ms = pct(0.99);
    let max_ms = s[n - 1];
    let fps = if avg_ms > 0.0 { 1000.0 / avg_ms } else { 0.0 };
    let cpu_pct = if wall_s > 1e-6 {
        (cpu_s / wall_s) * 100.0
    } else {
        0.0
    };
    let mem = read_proc_mem();
    BenchRecord {
        suite: suite.to_owned(),
        variant: variant.to_owned(),
        width,
        height,
        threads,
        tags,
        frames: samples_ms.len(),
        fps,
        avg_ms,
        p50_ms,
        p90_ms,
        p99_ms,
        max_ms,
        cpu_pct,
        rss_mib: mem.vm_rss_mib,
        peak_rss_mib: mem.vm_hwm_mib,
        note,
    }
}

impl BenchRecord {
    fn to_json(&self) -> Value {
        json!({
            "suite": self.suite,
            "variant": self.variant,
            "resolution": format!("{}x{}", self.width, self.height),
            "width": self.width,
            "height": self.height,
            "threads": self.threads,
            "tags": self.tags,
            "frames": self.frames,
            "fps": (self.fps * 100.0).round() / 100.0,
            "avg_ms": (self.avg_ms * 1000.0).round() / 1000.0,
            "p50_ms": (self.p50_ms * 1000.0).round() / 1000.0,
            "p90_ms": (self.p90_ms * 1000.0).round() / 1000.0,
            "p99_ms": (self.p99_ms * 1000.0).round() / 1000.0,
            "max_ms": (self.max_ms * 1000.0).round() / 1000.0,
            "cpu_pct": (self.cpu_pct * 10.0).round() / 10.0,
            "rss_mib": (self.rss_mib * 10.0).round() / 10.0,
            "peak_rss_mib": (self.peak_rss_mib * 10.0).round() / 10.0,
            "note": self.note,
        })
    }
}

// ---------------------------------------------------------------------------
// Deterministic NAPA-style multi-tag perspective scene & stereo pair generator
// ---------------------------------------------------------------------------

struct TagLayout {
    tag_size_m: f64,
    tags: Vec<(u32, f64, f64)>, // (id, wall_x, wall_y) on Z = wall_z
    wall_z: f64,
}

fn tag_layout_for_count(tag_count: usize) -> TagLayout {
    let wall_z = 2.0;
    match tag_count {
        1 => TagLayout {
            tag_size_m: 0.36,
            tags: vec![(1, 0.0, 0.0)],
            wall_z,
        },
        4 => TagLayout {
            tag_size_m: 0.30,
            tags: vec![
                (1, -0.34, -0.22),
                (2, 0.34, -0.22),
                (3, -0.34, 0.22),
                (4, 0.34, 0.22),
            ],
            wall_z,
        },
        _ => {
            // 8-tag dense board (NAPA-style field wall).
            let mut tags = Vec::with_capacity(tag_count);
            let cols = 4usize;
            let rows = tag_count.div_ceil(cols);
            let xs = [-0.63, -0.21, 0.21, 0.63];
            let ys = [-0.21, 0.21, -0.52, 0.52];
            let mut id = 1u32;
            for r in 0..rows {
                for c in 0..cols {
                    if tags.len() >= tag_count {
                        break;
                    }
                    tags.push((id, xs[c], ys[r % ys.len()]));
                    id += 1;
                }
            }
            TagLayout {
                tag_size_m: 0.24,
                tags,
                wall_z,
            }
        }
    }
}

fn camera_calibration_for(w: u32, h: u32) -> CameraCalibration {
    let fx = f64::from(w) * 0.85;
    CameraCalibration {
        lens_model: LensModel::Pinhole,
        intrinsics: CameraIntrinsics {
            fx,
            fy: fx,
            cx: f64::from(w) * 0.5,
            cy: f64::from(h) * 0.5,
            skew: 0.0,
        },
        distortion: DistortionCoefficients::default(),
        undistort_iters: 10,
    }
}

fn known_tag_poses_for(layout: &TagLayout) -> KnownTagPoses {
    let id_rot = RotationMatrix3 {
        m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    };
    let tags = layout
        .tags
        .iter()
        .map(|&(id, x, y)| KnownTag {
            id,
            side: layout.tag_size_m,
            reference_from_tag: Se3Transform {
                rotation: id_rot,
                translation: Translation3 {
                    x,
                    y,
                    z: layout.wall_z,
                },
            },
            placement: None,
        })
        .collect();
    KnownTagPoses { tags }
}

#[inline]
fn value_noise(x: f64, y: f64, cell: f64, seed: u32) -> f64 {
    let lattice = |i: i64, j: i64| -> f64 {
        let mut h = (i as u32).wrapping_mul(0x9E37_79B1)
            ^ (j as u32).wrapping_mul(0x85EB_CA77)
            ^ seed.wrapping_mul(0xC2B2_AE3D);
        h ^= h >> 15;
        h = h.wrapping_mul(0x2C1B_3C6D);
        h ^= h >> 12;
        f64::from(h & 0xFF)
    };
    let (gx, gy) = (x / cell, y / cell);
    let (i, j) = (gx.floor() as i64, gy.floor() as i64);
    let smooth = |t: f64| t * t * (3.0 - 2.0 * t);
    let (u, v) = (smooth(gx - gx.floor()), smooth(gy - gy.floor()));
    let top = lattice(i, j) * (1.0 - u) + lattice(i + 1, j) * u;
    let bottom = lattice(i, j + 1) * (1.0 - u) + lattice(i + 1, j + 1) * u;
    top * (1.0 - v) + bottom * v
}

/// Generates a deterministic sequence of `count` grayscale frames with
/// perspective-tilted, smoothly panning AprilTag 36h11 markers over textured
/// NAPA-style background clutter.
fn generate_tag_sequence(
    w: u32,
    h: u32,
    layout: &TagLayout,
    count: usize,
) -> Result<Vec<(FrameLease, Vec<u8>)>, BoxError> {
    let dict = dictionary(ArucoDictionaryKind::AprilTag36h11);
    let cells = usize::from(dict.marker_size) + 2; // 8x8 border + payload
    let grids: Vec<(BitGrid, f64, f64)> = layout
        .tags
        .iter()
        .map(|&(id, tx, ty)| {
            let g = BitGrid::from_marker(dict, id, 0).expect("valid 36h11 id");
            (g, tx, ty)
        })
        .collect();

    let cal = camera_calibration_for(w, h);
    let (fx, fy, cx, cy) = (
        cal.intrinsics.fx,
        cal.intrinsics.fy,
        cal.intrinsics.cx,
        cal.intrinsics.cy,
    );
    let inv_fx = 1.0 / fx;
    let inv_fy = 1.0 / fy;

    // Mild fixed wall tilt (perspective foreshortening) + per-frame smooth pan/zoom.
    let tilt_x = 0.08_f64; // slight yaw slope dZ/dX
    let tilt_y = -0.05_f64; // slight pitch slope dZ/dY
    let half_tag = layout.tag_size_m * 0.5;
    let cell_m = layout.tag_size_m / cells as f64;
    let quiet_half = half_tag + cell_m;

    let format = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(w, h).ok_or("non-zero resolution")?,
        ColorSpace::Unknown,
        ColorRange::Full,
    );

    // Precompute a fast textured background LUT (256x256 tile) so even 4K frames
    // generate in milliseconds instead of seconds!
    let mut bg_tile = vec![0u8; 256 * 256];
    for ty in 0..256usize {
        for tx in 0..256usize {
            let n = 0.50 * value_noise(tx as f64, ty as f64, 32.0, 1)
                + 0.30 * value_noise(tx as f64, ty as f64, 11.0, 2)
                + 0.20 * value_noise(tx as f64, ty as f64, 4.0, 3);
            bg_tile[ty * 256 + tx] = (65.0 + n * 0.48).clamp(45.0, 195.0) as u8;
        }
    }

    let mut frames = Vec::with_capacity(count);
    for idx in 0..count {
        let phase = (idx as f64) * 0.14;
        let cam_x = 0.06 * phase.sin();
        let cam_y = 0.03 * phase.cos();
        let cam_z = 0.05 * (phase * 0.5).sin();
        let plane_d = layout.wall_z - cam_z;

        let mut buf = vec![0u8; (w as usize) * (h as usize)];
        for y in 0..h as usize {
            let ry = (y as f64 - cy) * inv_fy;
            let row = &mut buf[y * w as usize..(y + 1) * w as usize];
            for (x, dst) in row.iter_mut().enumerate() {
                let rx = (x as f64 - cx) * inv_fx;
                // Intersect camera ray (rx, ry, 1) with tilted wall Z = wall_z + tilt_x*X + tilt_y*Y.
                let denom = (1.0 - tilt_x * rx - tilt_y * ry).max(0.25);
                let z = (plane_d + tilt_x * cam_x + tilt_y * cam_y) / denom;
                let wx = cam_x + rx * z;
                let wy = cam_y + ry * z;

                let mut pixel: Option<u8> = None;
                for &(ref grid, tx, ty) in &grids {
                    let dx = wx - tx;
                    let dy = wy - ty;
                    if dx.abs() <= quiet_half && dy.abs() <= quiet_half {
                        if dx.abs() < half_tag && dy.abs() < half_tag {
                            let u = ((dx + half_tag) / cell_m) as usize;
                            let v = ((dy + half_tag) / cell_m) as usize;
                            let u = u.min(cells - 1);
                            let v = v.min(cells - 1);
                            let border = u == 0 || v == 0 || u == cells - 1 || v == cells - 1;
                            let white = !border && grid.bit(u - 1, v - 1);
                            pixel = Some(if white { 238 } else { 18 });
                        } else {
                            pixel = Some(238);
                        }
                        break;
                    }
                }
                *dst = match pixel {
                    Some(v) => v,
                    None => {
                        let bx = ((wx * 180.0).rem_euclid(256.0)) as usize & 255;
                        let by = ((wy * 180.0).rem_euclid(256.0)) as usize & 255;
                        bg_tile[by * 256 + bx]
                    }
                };
            }
        }
        let lease = frame_from_visible_bytes(format, (idx as u64 + 1) * FRAME_INTERVAL_NS, &buf)?;
        frames.push((lease, buf));
    }
    Ok(frames)
}

/// Generates a deterministic textured rectified stereo pair with two depth planes
/// (foreground shift `fg_shift`, background shift `bg_shift`).
fn generate_stereo_pair(w: u32, h: u32, fg_shift: usize, bg_shift: usize) -> (Vec<u8>, Vec<u8>) {
    let mut left = vec![0u8; (w * h) as usize];
    let mut right = vec![0u8; (w * h) as usize];
    let fg_x0 = (w as usize) / 4;
    let fg_x1 = (w as usize * 3) / 4;
    let fg_y0 = (h as usize) / 4;
    let fg_y1 = (h as usize * 3) / 4;
    for y in 0..h as usize {
        for x in 0..w as usize {
            let mut h1 =
                ((x as u32).wrapping_mul(0x9E37_79B1)) ^ ((y as u32).wrapping_mul(0x85EB_CA77));
            h1 ^= h1 >> 15;
            h1 = h1.wrapping_mul(0x2C1B_3C6D);
            let val = (36 + (h1 % 184)) as u8;
            left[y * w as usize + x] = val;
            let shift = if x >= fg_x0 && x < fg_x1 && y >= fg_y0 && y < fg_y1 {
                fg_shift
            } else {
                bg_shift
            };
            if x >= shift {
                right[y * w as usize + (x - shift)] = val;
            }
        }
    }
    (left, right)
}

fn save_grey_png(path: &Path, w: u32, h: u32, pixels: &[u8]) -> Result<(), BoxError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    image::save_buffer_with_format(
        path,
        pixels,
        w,
        h,
        image::ColorType::L8,
        image::ImageFormat::Png,
    )?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Eidos AprilTag Full-Frame Pipeline (exact production staged chain)
// ---------------------------------------------------------------------------

struct FullFrameDetector {
    mask: ArucoMaskPrep,
    quads: CandidateQuadFinder,
    decoder: QuadDetectionDecoder,
    validator: MarkerValidator,
    refiner: CornerRefiner,
    runs: CompactRunImage,
    quad_out: ArucoQuads,
    subpixel_quads: RefinedCorners,
    decoded: ArucoDetections,
    decoded_subpixel: RefinedCorners,
    validated: ValidatedDetections,
    kept_subpixel: RefinedCorners,
    refined: RefinedCorners,
    level_buf: Option<FrameLease>,
    pyramid_level: u8,
}

impl FullFrameDetector {
    fn new(pyramid_level: u8) -> Self {
        let dict = dictionary(ArucoDictionaryKind::AprilTag36h11);
        let decode_policy = QuadDecodePolicy {
            validation: None,
            ..QuadDecodePolicy::ADAPTIVE
        };
        Self {
            mask: ArucoMaskPrep::new(ArucoMaskPrepConfig::default()),
            quads: CandidateQuadFinder::new(CandidateQuadFinderConfig::default()),
            decoder: QuadDetectionDecoder::new_with_policy(
                dict,
                dict.max_correction_bits,
                decode_policy,
            ),
            validator: MarkerValidator::new(dict, MarkerValidationConfig::DEFAULT),
            refiner: CornerRefiner::new(CornerRefinerConfig::default())
                .with_marker_cells(dict.marker_size + 2),
            runs: CompactRunImage::default(),
            quad_out: ArucoQuads::default(),
            subpixel_quads: RefinedCorners::default(),
            decoded: ArucoDetections::default(),
            decoded_subpixel: RefinedCorners::default(),
            validated: ValidatedDetections::default(),
            kept_subpixel: RefinedCorners::default(),
            refined: RefinedCorners::default(),
            level_buf: None,
            pyramid_level,
        }
    }

    fn run_with_executor(
        &mut self,
        frame: FrameRef<'_>,
        exec: &impl BandExecutor,
    ) -> Result<usize, EidosError> {
        let res = frame.format().resolution;
        let (fw, fh) = (res.width.get(), res.height.get());
        let shift = self.pyramid_level;
        if shift >= 1 && fw >= (1 << shift) && fh >= (1 << shift) {
            let (lw, lh) = if (shift == 1 || shift == 2)
                && self.mask.radius() == 3
                && self
                    .mask
                    .apply_box_downscaled_runs_with_executor(
                        frame,
                        u32::from(shift),
                        &mut self.runs,
                        exec,
                    )
                    .is_ok()
            {
                (self.runs.width(), self.runs.height())
            } else {
                let need_alloc = self.level_buf.as_ref().is_none_or(|b| {
                    let r = b.format().resolution;
                    r.width.get() != (fw >> shift) || r.height.get() != (fh >> shift)
                });
                if need_alloc {
                    self.level_buf = Some(box_downscale_luma_ref(frame, usize::from(shift))?);
                } else if let Some(buf) = self.level_buf.as_mut() {
                    box_downscale_luma_into_ref(frame, buf)?;
                }
                let level = self.level_buf.as_ref().expect("level_buf");
                self.mask
                    .apply_runs_with_executor(level.frame_ref(), &mut self.runs, exec)?;
                let r = level.format().resolution;
                (r.width.get(), r.height.get())
            };
            self.quads
                .apply_runs_into_with_executor(&self.runs, &mut self.quad_out, exec)?;
            rescale_quads_subpixel(
                &self.quad_out,
                (lw as usize, lh as usize),
                (fw as usize, fh as usize),
                SUBPIXEL_QUAD_EDGE_OFFSET,
                &mut self.subpixel_quads,
            );
        } else {
            self.mask
                .apply_runs_with_executor(frame, &mut self.runs, exec)?;
            self.quads
                .apply_runs_into_with_executor(&self.runs, &mut self.quad_out, exec)?;
            rescale_quads_subpixel(
                &self.quad_out,
                (fw as usize, fh as usize),
                (fw as usize, fh as usize),
                SUBPIXEL_QUAD_EDGE_OFFSET,
                &mut self.subpixel_quads,
            );
        }

        self.decoder.apply_subpixel_into_with_executor(
            DecodeSubpixelQuadsArgs {
                frame,
                quads: &self.subpixel_quads,
            },
            &mut self.decoded,
            &mut self.decoded_subpixel,
            exec,
        )?;
        self.validator.apply_subpixel_into_with_executor(
            MarkerValidateSubpixelArgs {
                frame,
                detections: &self.decoded,
                corners: &self.decoded_subpixel,
            },
            &mut self.validated,
            &mut self.kept_subpixel,
            exec,
        )?;
        self.refiner.apply_corners_into_with_executor(
            CornerRefineCornersArgs {
                frame,
                corners: &self.kept_subpixel,
            },
            &mut self.refined,
            exec,
        )?;
        Ok(self.validated.kept.items.len())
    }
}

fn build_tracked_detector(pyramid_level: u8) -> TrackedTagDetector {
    let dict = dictionary(ArucoDictionaryKind::AprilTag36h11);
    let stages = TrackedTagStages {
        mask: ArucoMaskPrepConfig::default(),
        quads: CandidateQuadFinderConfig::default(),
        decoder: QuadDetectionDecoder::new_with_policy(
            dict,
            dict.max_correction_bits,
            QuadDecodePolicy {
                validation: None,
                ..QuadDecodePolicy::ADAPTIVE
            },
        ),
        validator: MarkerValidator::new(dict, MarkerValidationConfig::DEFAULT),
        refiner: CornerRefiner::new(CornerRefinerConfig::default()),
        edge_offset: SUBPIXEL_QUAD_EDGE_OFFSET,
    };
    let mut cfg = TrackedTagConfig::default();
    cfg.tracking.full_search_every = 8;
    TrackedTagDetector::new(stages, cfg).with_level_shift(pyramid_level)
}

// ---------------------------------------------------------------------------
// Benchmark Runners
// ---------------------------------------------------------------------------

fn run_apriltag_full(
    frames: &[(FrameLease, Vec<u8>)],
    w: u32,
    h: u32,
    tags: usize,
    threads: usize,
    warmup: usize,
    min_wall_ms: u64,
) -> Result<BenchRecord, BoxError> {
    let pyramid_level = if w >= 640 { 1 } else { 0 };
    let mut det = FullFrameDetector::new(pyramid_level);
    let scoped = (threads > 1).then(|| ScopedThreadExecutor::symmetric(threads));

    for i in 0..warmup.min(frames.len()) {
        let fref = frames[i % frames.len()].0.frame_ref();
        if let Some(exec) = scoped.as_ref() {
            det.run_with_executor(fref, exec)?;
        } else {
            det.run_with_executor(fref, &InlineExecutor)?;
        }
    }

    let min_wall_s = min_wall_ms as f64 * 1e-3;
    let mut samples_ms = Vec::with_capacity(frames.len());
    let mut total_detected = 0usize;
    let cpu0 = read_proc_cpu_seconds();
    let wall0 = Instant::now();
    loop {
        for (lease, _) in frames {
            let fref = lease.frame_ref();
            let t0 = Instant::now();
            let found = if let Some(exec) = scoped.as_ref() {
                det.run_with_executor(fref, exec)?
            } else {
                det.run_with_executor(fref, &InlineExecutor)?
            };
            samples_ms.push(t0.elapsed().as_secs_f64() * 1e3);
            total_detected += found;
        }
        if wall0.elapsed().as_secs_f64() >= min_wall_s {
            break;
        }
    }
    let wall_s = wall0.elapsed().as_secs_f64();
    let cpu_s = (read_proc_cpu_seconds() - cpu0).max(0.0);
    let mean_det = total_detected as f64 / samples_ms.len().max(1) as f64;
    Ok(summarize_samples(
        "apriltag_full",
        &format!("AprilTag 36h11 Full ({threads}T, L{pyramid_level})"),
        w,
        h,
        threads,
        tags,
        &samples_ms,
        wall_s,
        cpu_s,
        format!("{mean_det:.1}/{tags} tags/f"),
    ))
}

fn run_apriltag_tracked(
    frames: &[(FrameLease, Vec<u8>)],
    w: u32,
    h: u32,
    tags: usize,
    threads: usize,
    warmup: usize,
    min_wall_ms: u64,
) -> Result<BenchRecord, BoxError> {
    let pyramid_level = if w >= 640 { 1 } else { 0 };
    let mut det = build_tracked_detector(pyramid_level);
    let mut out = TrackedTagOutput::default();
    let scoped = (threads > 1).then(|| ScopedThreadExecutor::symmetric(threads));

    for i in 0..warmup.min(frames.len()) {
        let fref = frames[i % frames.len()].0.frame_ref();
        if let Some(exec) = scoped.as_ref() {
            det.apply_frame_into_with_executor(fref, &mut out, exec)?;
        } else {
            det.apply_frame_into_with_executor(fref, &mut out, &InlineExecutor)?;
        }
    }

    let min_wall_s = min_wall_ms as f64 * 1e-3;
    let mut samples_ms = Vec::with_capacity(frames.len());
    let mut total_detected = 0usize;
    let cpu0 = read_proc_cpu_seconds();
    let wall0 = Instant::now();
    loop {
        for (lease, _) in frames {
            let fref = lease.frame_ref();
            let t0 = Instant::now();
            if let Some(exec) = scoped.as_ref() {
                det.apply_frame_into_with_executor(fref, &mut out, exec)?;
            } else {
                det.apply_frame_into_with_executor(fref, &mut out, &InlineExecutor)?;
            }
            samples_ms.push(t0.elapsed().as_secs_f64() * 1e3);
            total_detected += out.validated.kept.items.len();
        }
        if wall0.elapsed().as_secs_f64() >= min_wall_s {
            break;
        }
    }
    let wall_s = wall0.elapsed().as_secs_f64();
    let cpu_s = (read_proc_cpu_seconds() - cpu0).max(0.0);
    let mean_det = total_detected as f64 / samples_ms.len().max(1) as f64;
    Ok(summarize_samples(
        "apriltag_tracked",
        &format!("AprilTag 36h11 Tracked ({threads}T, L{pyramid_level})"),
        w,
        h,
        threads,
        tags,
        &samples_ms,
        wall_s,
        cpu_s,
        format!("{mean_det:.1}/{tags} tags/f"),
    ))
}

fn run_apriltag_pose(
    frames: &[(FrameLease, Vec<u8>)],
    layout: &TagLayout,
    w: u32,
    h: u32,
    tags: usize,
    threads: usize,
    warmup: usize,
    min_wall_ms: u64,
) -> Result<BenchRecord, BoxError> {
    let pyramid_level = if w >= 640 { 1 } else { 0 };
    let mut det = build_tracked_detector(pyramid_level);
    let mut out = TrackedTagOutput::default();
    let cal = camera_calibration_for(w, h);
    let known = known_tag_poses_for(layout);
    let pose_cfg = MultiTagPoseConfig {
        tag_refine: PnpRefineConfig {
            max_iterations: 15,
            ..PnpRefineConfig::default()
        },
        max_iterations: 15,
        huber_delta_px: 1.5,
        inlier_threshold_px: 4.0,
        min_inlier_tags: 1,
        ..MultiTagPoseConfig::default()
    };
    let mut estimator = MultiTagPoseEstimator::new(known, pose_cfg);
    let mut pose_out = MultiTagPose::default();
    let scoped = (threads > 1).then(|| ScopedThreadExecutor::symmetric(threads));

    for i in 0..warmup.min(frames.len()) {
        let fref = frames[i % frames.len()].0.frame_ref();
        if let Some(exec) = scoped.as_ref() {
            det.apply_frame_into_with_executor(fref, &mut out, exec)?;
        } else {
            det.apply_frame_into_with_executor(fref, &mut out, &InlineExecutor)?;
        }
        estimator.apply_into(
            MultiTagPoseArgs {
                tags: TagCornersArgs {
                    detections: &out.validated.kept,
                    corners: Some(&out.refined),
                    calibration: &cal,
                },
                extrinsics: None,
            },
            &mut pose_out,
        )?;
    }

    let min_wall_s = min_wall_ms as f64 * 1e-3;
    let mut samples_ms = Vec::with_capacity(frames.len());
    let mut valid_poses = 0usize;
    let cpu0 = read_proc_cpu_seconds();
    let wall0 = Instant::now();
    loop {
        for (lease, _) in frames {
            let fref = lease.frame_ref();
            let t0 = Instant::now();
            if let Some(exec) = scoped.as_ref() {
                det.apply_frame_into_with_executor(fref, &mut out, exec)?;
            } else {
                det.apply_frame_into_with_executor(fref, &mut out, &InlineExecutor)?;
            }
            estimator.apply_into(
                MultiTagPoseArgs {
                    tags: TagCornersArgs {
                        detections: &out.validated.kept,
                        corners: Some(&out.refined),
                        calibration: &cal,
                    },
                    extrinsics: None,
                },
                &mut pose_out,
            )?;
            samples_ms.push(t0.elapsed().as_secs_f64() * 1e3);
            if pose_out.valid {
                valid_poses += 1;
            }
        }
        if wall0.elapsed().as_secs_f64() >= min_wall_s {
            break;
        }
    }
    let wall_s = wall0.elapsed().as_secs_f64();
    let cpu_s = (read_proc_cpu_seconds() - cpu0).max(0.0);
    let lock_pct = (valid_poses as f64 / samples_ms.len().max(1) as f64) * 100.0;
    Ok(summarize_samples(
        "apriltag_pose",
        &format!("AprilTag Tracked + 6-DOF IPPE ({threads}T)"),
        w,
        h,
        threads,
        tags,
        &samples_ms,
        wall_s,
        cpu_s,
        format!("{lock_pct:.0}% pose lock"),
    ))
}

fn run_stereo_benchmarks(
    frames_count: usize,
    warmup: usize,
    dump_dir: Option<&Path>,
    manifest_stereo: &mut Vec<Value>,
) -> Result<Vec<BenchRecord>, BoxError> {
    let mut out = Vec::new();
    for &(w, h) in DEFAULT_STEREO_RESOLUTIONS {
        let fg_shift = if w >= 640 { 32 } else { 16 };
        let bg_shift = if w >= 640 { 12 } else { 6 };
        let (left_px, right_px) = generate_stereo_pair(w, h, fg_shift, bg_shift);

        if let Some(dir) = dump_dir {
            let l_rel = format!("stereo_{w}x{h}_left.png");
            let r_rel = format!("stereo_{w}x{h}_right.png");
            save_grey_png(&dir.join(&l_rel), w, h, &left_px)?;
            save_grey_png(&dir.join(&r_rel), w, h, &right_px)?;
            manifest_stereo.push(json!({
                "width": w,
                "height": h,
                "left": l_rel,
                "right": r_rel,
                "num_disparities": 64,
                "sgbm_block_size": 5,
                "bm_block_size": 9,
                "frames": frames_count,
                "warmup": warmup,
            }));
        }

        let left = BorrowedLuma::tight_grey(&left_px, w as usize, h as usize)?;
        let right = BorrowedLuma::tight_grey(&right_px, w as usize, h as usize)?;

        // SGBM
        {
            let cfg = StereoSgbmConfig {
                num_disparities: 64,
                block_size: 5,
                ..StereoSgbmConfig::default()
            };
            let mut matcher = StereoSgbm::new(cfg);
            let mut disp = Vec::new();
            for _ in 0..warmup {
                matcher.compute(left.as_borrowed(), right.as_borrowed(), &mut disp)?;
            }
            let mut samples_ms = Vec::with_capacity(frames_count);
            let cpu0 = read_proc_cpu_seconds();
            let wall0 = Instant::now();
            for _ in 0..frames_count {
                let t0 = Instant::now();
                matcher.compute(left.as_borrowed(), right.as_borrowed(), &mut disp)?;
                samples_ms.push(t0.elapsed().as_secs_f64() * 1e3);
            }
            let wall_s = wall0.elapsed().as_secs_f64();
            let cpu_s = (read_proc_cpu_seconds() - cpu0).max(0.0);
            let valid_pct =
                (disp.iter().filter(|&&d| d > 0).count() as f64 / disp.len().max(1) as f64) * 100.0;
            out.push(summarize_samples(
                "stereo",
                "Stereo SGBM (64 disp, b=5)",
                w,
                h,
                1,
                0,
                &samples_ms,
                wall_s,
                cpu_s,
                format!("{valid_pct:.0}% valid disp"),
            ));
        }

        // BM
        {
            let cfg = StereoBmConfig {
                num_disparities: 64,
                block_size: 9,
                ..StereoBmConfig::default()
            };
            let mut matcher = StereoBm::new(cfg);
            let mut disp = Vec::new();
            for _ in 0..warmup {
                matcher.compute(left.as_borrowed(), right.as_borrowed(), &mut disp)?;
            }
            let mut samples_ms = Vec::with_capacity(frames_count);
            let cpu0 = read_proc_cpu_seconds();
            let wall0 = Instant::now();
            for _ in 0..frames_count {
                let t0 = Instant::now();
                matcher.compute(left.as_borrowed(), right.as_borrowed(), &mut disp)?;
                samples_ms.push(t0.elapsed().as_secs_f64() * 1e3);
            }
            let wall_s = wall0.elapsed().as_secs_f64();
            let cpu_s = (read_proc_cpu_seconds() - cpu0).max(0.0);
            let valid_pct =
                (disp.iter().filter(|&&d| d > 0).count() as f64 / disp.len().max(1) as f64) * 100.0;
            out.push(summarize_samples(
                "stereo",
                "Stereo BM (64 disp, b=9)",
                w,
                h,
                1,
                0,
                &samples_ms,
                wall_s,
                cpu_s,
                format!("{valid_pct:.0}% valid disp"),
            ));
        }
    }
    Ok(out)
}

fn run_live_map_benchmarks(
    frames_count: usize,
    warmup: usize,
) -> Result<Vec<BenchRecord>, BoxError> {
    let mut out = Vec::new();
    let layout = tag_layout_for_count(4);
    for &(w, h) in DEFAULT_LIVE_MAP_RESOLUTIONS {
        let total = frames_count + warmup;
        let seq = generate_tag_sequence(w, h, &layout, total)?;
        let cal = camera_calibration_for(w, h);
        let mut cfg = MapperConfig::new(layout.tag_size_m, w as usize, h as usize);
        cfg.reference = Some(known_tag_poses_for(&layout));
        let mut mapper = LiveMapper::new(cfg, CameraSetup::Known(cal));

        let mut samples_ms = Vec::with_capacity(frames_count);
        let mut tracked_ok = 0usize;
        let mut cpu0 = 0.0;
        let mut wall0 = Instant::now();

        for i in 0..total {
            if i == warmup {
                cpu0 = read_proc_cpu_seconds();
                wall0 = Instant::now();
            }
            let cur = seq[i].0.frame_ref();
            let prev = (i > 0).then(|| seq[i - 1].0.frame_ref());
            let mut input = FrameInput::new(((i as u64 + 1) * FRAME_INTERVAL_NS) as i64, cur);
            if let Some(p) = prev {
                input = input.with_previous(p);
            }
            let t0 = Instant::now();
            let res = mapper.process(input)?;
            let dt_ms = t0.elapsed().as_secs_f64() * 1e3;
            if i >= warmup {
                samples_ms.push(dt_ms);
                if res.pose.is_some() {
                    tracked_ok += 1;
                }
            }
        }
        let wall_s = wall0.elapsed().as_secs_f64();
        let cpu_s = (read_proc_cpu_seconds() - cpu0).max(0.0);
        let snap = mapper.snapshot();
        let lock_pct = (tracked_ok as f64 / frames_count.max(1) as f64) * 100.0;
        out.push(summarize_samples(
            "live_map",
            "Live 3D Mapping (SLAM)",
            w,
            h,
            1,
            4,
            &samples_ms,
            wall_s,
            cpu_s,
            format!("{lock_pct:.0}% lock, {} pts", snap.points.len()),
        ));
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// Markdown Formatting
// ---------------------------------------------------------------------------

fn render_markdown(records: &[BenchRecord], cpu_model: &str) -> String {
    let mut md = String::with_capacity(4096);
    let _ = writeln!(md, "# Eidos Vision Benchmark Catalog\n");
    let _ = writeln!(
        md,
        "- **Architecture**: `{}` (`{}`)\n- **CPU**: {}\n- **Latency**: AVG / P50 / P90 / P99 / MAX (ms)\n",
        std::env::consts::ARCH,
        std::env::consts::OS,
        cpu_model
    );
    let _ = writeln!(
        md,
        "| Suite | Benchmark | Resolution | Threads | Tags | FPS | AVG ms | P50 ms | P90 ms | P99 ms | MAX ms | CPU % | RSS MiB | Peak RSS MiB | Note |"
    );
    let _ = writeln!(
        md,
        "|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|"
    );
    for r in records {
        let _ = writeln!(
            md,
            "| `{}` | {} | `{}x{}` | {} | {} | {:.1} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} | {:.0}% | {:.1} | {:.1} | {} |",
            r.suite,
            r.variant,
            r.width,
            r.height,
            r.threads,
            r.tags,
            r.fps,
            r.avg_ms,
            r.p50_ms,
            r.p90_ms,
            r.p99_ms,
            r.max_ms,
            r.cpu_pct,
            r.rss_mib,
            r.peak_rss_mib,
            r.note
        );
    }
    md
}

fn main() -> Result<(), BoxError> {
    let args = parse_args()?;
    let cpu_model = host_cpu_model();
    let has_suite = |name: &str| args.suites.iter().any(|s| s == name);

    let mut records = Vec::new();
    let mut manifest_tags = Vec::new();
    let mut manifest_stereo = Vec::new();

    let need_tags =
        has_suite("apriltag_full") || has_suite("apriltag_tracked") || has_suite("apriltag_pose");

    if need_tags {
        for &tag_count in &args.tags_list {
            let layout = tag_layout_for_count(tag_count);
            for &(w, h) in &args.resolutions {
                let n_frames = if w >= 3840 {
                    args.frames_4k
                } else {
                    args.frames
                };
                eprintln!("[gen] {w}x{h} ({tag_count} tags, {n_frames} frames)...");
                let seq = generate_tag_sequence(w, h, &layout, n_frames)?;

                if let Some(dir) = args.dump_frames.as_deref() {
                    let subdir = format!("tags_{tag_count}_{w}x{h}");
                    let mut paths = Vec::with_capacity(seq.len());
                    for (idx, (_, pixels)) in seq.iter().enumerate() {
                        let rel = format!("{subdir}/frame_{idx:03}.png");
                        save_grey_png(&dir.join(&rel), w, h, pixels)?;
                        paths.push(rel);
                    }
                    let cal = camera_calibration_for(w, h);
                    manifest_tags.push(json!({
                        "width": w,
                        "height": h,
                        "tags": tag_count,
                        "tag_size_m": layout.tag_size_m,
                        "fx": cal.intrinsics.fx,
                        "fy": cal.intrinsics.fy,
                        "cx": cal.intrinsics.cx,
                        "cy": cal.intrinsics.cy,
                        "warmup": args.warmup,
                        "frames": paths,
                    }));
                }

                for &threads in &args.threads {
                    if has_suite("apriltag_full") {
                        let rec = run_apriltag_full(
                            &seq,
                            w,
                            h,
                            tag_count,
                            threads,
                            args.warmup,
                            args.min_wall_ms,
                        )?;
                        eprintln!(
                            "  {} {}x{} ({}T): {:.1} FPS (AVG {:.2} / P99 {:.2} ms, CPU {:.0}%, Peak RSS {:.1} MiB) [{}]",
                            rec.suite,
                            w,
                            h,
                            threads,
                            rec.fps,
                            rec.avg_ms,
                            rec.p99_ms,
                            rec.cpu_pct,
                            rec.peak_rss_mib,
                            rec.note
                        );
                        records.push(rec);
                    }
                    if has_suite("apriltag_tracked") {
                        let rec = run_apriltag_tracked(
                            &seq,
                            w,
                            h,
                            tag_count,
                            threads,
                            args.warmup,
                            args.min_wall_ms,
                        )?;
                        eprintln!(
                            "  {} {}x{} ({}T): {:.1} FPS (AVG {:.2} / P99 {:.2} ms, CPU {:.0}%, Peak RSS {:.1} MiB) [{}]",
                            rec.suite,
                            w,
                            h,
                            threads,
                            rec.fps,
                            rec.avg_ms,
                            rec.p99_ms,
                            rec.cpu_pct,
                            rec.peak_rss_mib,
                            rec.note
                        );
                        records.push(rec);
                    }
                    if has_suite("apriltag_pose") {
                        let rec = run_apriltag_pose(
                            &seq,
                            &layout,
                            w,
                            h,
                            tag_count,
                            threads,
                            args.warmup,
                            args.min_wall_ms,
                        )?;
                        eprintln!(
                            "  {} {}x{} ({}T): {:.1} FPS (AVG {:.2} / P99 {:.2} ms, CPU {:.0}%, Peak RSS {:.1} MiB) [{}]",
                            rec.suite,
                            w,
                            h,
                            threads,
                            rec.fps,
                            rec.avg_ms,
                            rec.p99_ms,
                            rec.cpu_pct,
                            rec.peak_rss_mib,
                            rec.note
                        );
                        records.push(rec);
                    }
                }
            }
        }
    }

    if has_suite("stereo") {
        eprintln!("[bench] stereo SGBM & BM...");
        let stereo_recs = run_stereo_benchmarks(
            args.frames,
            args.warmup,
            args.dump_frames.as_deref(),
            &mut manifest_stereo,
        )?;
        for rec in &stereo_recs {
            eprintln!(
                "  {} {}x{}: {:.1} FPS (AVG {:.2} / P99 {:.2} ms, CPU {:.0}%, Peak RSS {:.1} MiB) [{}]",
                rec.variant,
                rec.width,
                rec.height,
                rec.fps,
                rec.avg_ms,
                rec.p99_ms,
                rec.cpu_pct,
                rec.peak_rss_mib,
                rec.note
            );
        }
        records.extend(stereo_recs);
    }

    if has_suite("live_map") {
        eprintln!("[bench] live_map SLAM...");
        let map_recs = run_live_map_benchmarks(args.frames, args.warmup)?;
        for rec in &map_recs {
            eprintln!(
                "  {} {}x{}: {:.1} FPS (AVG {:.2} / P99 {:.2} ms, CPU {:.0}%, Peak RSS {:.1} MiB) [{}]",
                rec.variant,
                rec.width,
                rec.height,
                rec.fps,
                rec.avg_ms,
                rec.p99_ms,
                rec.cpu_pct,
                rec.peak_rss_mib,
                rec.note
            );
        }
        records.extend(map_recs);
    }

    if let Some(dir) = args.dump_frames.as_deref() {
        fs::create_dir_all(dir)?;
        let manifest = json!({
            "schema": "eidos-vision-benchmark-frames/1",
            "tag_sequences": manifest_tags,
            "stereo_pairs": manifest_stereo,
        });
        fs::write(
            dir.join("manifest.json"),
            serde_json::to_string_pretty(&manifest)?,
        )?;
    }

    let md = render_markdown(&records, &cpu_model);
    println!("{md}");

    if let Some(md_path) = args.markdown_out {
        if let Some(parent) = md_path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        fs::write(md_path, &md)?;
    }

    if let Some(json_path) = args.json_out {
        if let Some(parent) = json_path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        let doc = json!({
            "schema": "eidos-vision-benchmark-catalog/1",
            "arch": std::env::consts::ARCH,
            "os": std::env::consts::OS,
            "cpu_model": cpu_model,
            "records": records.iter().map(BenchRecord::to_json).collect::<Vec<_>>(),
        });
        fs::write(json_path, serde_json::to_string_pretty(&doc)?)?;
    }

    Ok(())
}
