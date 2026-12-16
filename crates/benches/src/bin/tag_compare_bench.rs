//! Per-frame timing and detections of the shipping tag detector, in the
//! shape the external detector runners of `benches/napa-compare` write, so
//! every detector is scored and timed the same way.
//!
//! The input is headerless 8-bit grey, `--height` rows of `--width` bytes per
//! frame. Each frame is copied into a reused buffer before the timer starts,
//! as the C runners do. The timed region is the half-size box level
//! (`with_box_pyramid_in`, which the other detectors don't need) plus the
//! detector call; the level's share is written separately. In `--mode full`
//! (raw grey in, `apply_still_frame_into`) the detector builds its levels as
//! it thresholds them, and in `--mode tracked` (raw grey in,
//! `apply_frame_into`) it builds the half level only where the frame's
//! passes read it, so the whole call is timed and `level_ms` is 0.
//!
//! The detector is the tracked detector node's default
//! (`eidos_daedalus::aruco::TrackedGroupConfig::default()`), reading tag36h11
//! unless `--dictionary` names another dictionary by its config name
//! (`aruco_mip_36h12`, `aruco_6x6_250`, ...; `apriltag_36h11` is the default):
//!
//! - `--mode full`: every frame is a single image (`apply_still_into`: full
//!   search and the coarse pass on the same frame, no tracks carried over);
//! - `--mode search`: every frame is a plain full search (`reset`, then
//!   `apply_into`), without the coarse pass a single image adds;
//! - `--mode tracked`: every frame through `apply_into`, the stream path
//!   (full search on its schedule, windows around predicted tags between).
//!
//! ```text
//! tag_compare_bench --raw RAW --width W --height H --mode full|search|tracked
//!     [--frames N] [--warmup N] [--companion on|off] [--fine-start B]
//!     [--dictionary NAME] [--corner-bits OUT.txt] [--color-space unknown|srgb]
//!     --jsonl OUT.jsonl --ms-csv OUT.csv
//! ```
//!
//! `--companion on` builds the half-size level before the timer starts and
//! attaches it to the frame, as a camera ISP supplies it on the live path
//! (the Daedalus mask node takes a companion level when the frame carries
//! one). The timed region is then the detector call alone; `level_ms` still
//! records the level's build, untimed. The level is the same box level, so
//! the detections are those of `--companion off` (the default).
//!
//! `--level LEVEL` attaches a recorded half-size level instead (headerless
//! grey, `--height / 2` rows of `--width / 2` bytes per frame, in step with
//! `--raw`): a camera ISP's own level, such as a recording of the PiSP's
//! half-size output with its luma. The timed region is the detector call
//! alone and `level_ms` is 0.
//!
//! `--cold on` writes through a buffer larger than the caches before each
//! frame's timer starts (untimed), so the frame and its level are read from
//! DRAM, as a camera's frame arrives, rather than from the cache the copy
//! into the frame warmed.
//!
//! `--frames 0` (or none) reads every frame.
//!
//! `--pose FX,FY,CX,CY,SIZE_M` also solves each kept tag's 6-DOF pose
//! (`eidos_aruco::estimate_tag_pose_from_corners`: square IPPE with the
//! default refinement, a pinhole camera of those intrinsics, tags `SIZE_M`
//! metres wide) inside the timed region, so `ms` is detection plus pose.
//! The summary line counts the poses solved.
//!
//! `--fine-start B` starts the tracked detector's full-resolution band
//! sweep at band `B` (0 by default; `fine_band_count` bands). Which band the
//! sweep is on when a tag enters decides how soon it is found, so the
//! recording's tracked count moves with the start alone: the comparison
//! runs every start (`eidos_tracked_pB` in `benches/napa-compare`) and
//! quotes the median.
//!
//! `OUT.jsonl` has one line per frame, `{"frame":i,"markers":[{"id":..,
//! "corners":[[x,y] x4]}]}`, refined corners in the detector's own order
//! and pixel convention. `OUT.csv` has `frame,ms,detections,level_ms`.
//! `--corner-bits OUT.txt` writes each frame's detections again, the corners
//! as the bits of their `f32` values, one line per frame (`frame id:corners
//! ...`). Run it on two machines over one recording and `cmp` the files:
//! equal files are the same detections with the same corners, exactly.
//! `--color-space srgb` declares the frames sRGB (full range), so the
//! refiner locates edges in linear light (`input_transfer` `from_frame`);
//! `unknown` (the default) reads codes, as before.
//! `--warmup N` runs the first N frames once, untimed, before the timed pass
//! (in tracked mode the detector is reset afterwards). Prints one summary
//! line: frames, p50, p99, max and the detection count.
//!
//! With the `stage-metrics` feature, `--stage-metrics OUT.csv` writes the
//! timed pass's per-stage hardware counters, allocations and analytic bytes
//! (`docs/stage-metrics.md`): the frame (`tag.frame`), its level
//! (`tag.level`) and the detector call (`tag.detect`) with the detector's
//! own stages inside it.
#![allow(clippy::print_stdout, clippy::print_stderr)]

use std::{
    fs,
    hint::black_box,
    io::{BufWriter, Read, Seek, SeekFrom, Write},
    path::PathBuf,
    time::Instant,
};

use eidos_core::stage_probe::StageScope;
use eidos_core::{
    BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FramePool, Layouts, MediaFormat,
    Resolution, packed_layouts,
};
use eidos_daedalus::aruco::{Dictionary, TrackedGroupConfig};
use eidos_detectors::aruco::{TrackedTagArgs, TrackedTagDetector, TrackedTagOutput};

type BoxResult<T> = Result<T, Box<dyn std::error::Error>>;

#[cfg(all(feature = "stage-metrics", target_os = "linux"))]
#[global_allocator]
static ALLOC: eidos_benches::stage_metrics::CountingAlloc =
    eidos_benches::stage_metrics::CountingAlloc;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Full,
    Search,
    Tracked,
}

struct Args {
    raw: PathBuf,
    width: usize,
    height: usize,
    mode: Mode,
    frames: Option<usize>,
    warmup: usize,
    companion: bool,
    level: Option<PathBuf>,
    cold: bool,
    jsonl: PathBuf,
    ms_csv: PathBuf,
    corner_bits: Option<PathBuf>,
    fine_start: usize,
    dictionary: Dictionary,
    stage_metrics: Option<String>,
    pose: Option<([f64; 4], f32)>,
    color: (ColorSpace, ColorRange),
}

const USAGE: &str = "tag_compare_bench --raw RAW --width W --height H --mode full|search|tracked \
[--frames N] [--warmup N] [--companion on|off] [--level LEVEL] [--cold on|off] \
[--fine-start B] [--dictionary NAME] [--stage-metrics OUT.csv] [--pose FX,FY,CX,CY,SIZE_M] \
[--color-space unknown|srgb] --jsonl OUT.jsonl --ms-csv OUT.csv";

fn parse_args() -> BoxResult<Args> {
    let (mut raw, mut width, mut height, mut mode) = (None, None, None, None);
    let (mut frames, mut warmup, mut jsonl, mut ms_csv) = (None, 0, None, None);
    let mut pose = None;
    let (mut companion, mut level, mut cold) = (false, None, false);
    let mut fine_start = 0;
    let mut dictionary = Dictionary::AprilTag36h11;
    let mut stage_metrics = None;
    let mut corner_bits = None;
    let mut color = (ColorSpace::Unknown, ColorRange::Unknown);
    let mut iter = std::env::args().skip(1);
    while let Some(arg) = iter.next() {
        let mut value = || iter.next().ok_or_else(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--raw" => raw = Some(PathBuf::from(value()?)),
            "--width" => width = Some(value()?.parse()?),
            "--height" => height = Some(value()?.parse()?),
            "--mode" => {
                mode = Some(match value()?.as_str() {
                    "full" => Mode::Full,
                    "search" => Mode::Search,
                    "tracked" => Mode::Tracked,
                    other => {
                        return Err(format!("--mode takes full|search|tracked, not {other}").into());
                    }
                })
            }
            "--frames" => frames = Some(value()?.parse()?),
            "--warmup" => warmup = value()?.parse()?,
            "--companion" => {
                companion = match value()?.as_str() {
                    "on" => true,
                    "off" => false,
                    other => return Err(format!("--companion takes on|off, not {other}").into()),
                }
            }
            "--level" => level = Some(PathBuf::from(value()?)),
            "--cold" => {
                cold = match value()?.as_str() {
                    "on" => true,
                    "off" => false,
                    other => return Err(format!("--cold takes on|off, not {other}").into()),
                }
            }
            "--jsonl" => jsonl = Some(PathBuf::from(value()?)),
            "--ms-csv" => ms_csv = Some(PathBuf::from(value()?)),
            "--corner-bits" => corner_bits = Some(PathBuf::from(value()?)),
            "--pose" => {
                let v: Vec<f64> = value()?
                    .split(',')
                    .map(str::parse)
                    .collect::<Result<_, _>>()
                    .map_err(|e| format!("--pose: {e}"))?;
                let [fx, fy, cx, cy, size] = v[..] else {
                    return Err("--pose takes FX,FY,CX,CY,SIZE_M".into());
                };
                pose = Some(([fx, fy, cx, cy], size as f32));
            }
            "--fine-start" => fine_start = value()?.parse()?,
            "--stage-metrics" => {
                if !cfg!(all(feature = "stage-metrics", target_os = "linux")) {
                    return Err("--stage-metrics needs the stage-metrics feature (Linux)".into());
                }
                stage_metrics = Some(value()?);
            }
            "--color-space" => {
                color = match value()?.as_str() {
                    "unknown" => (ColorSpace::Unknown, ColorRange::Unknown),
                    "srgb" => (ColorSpace::Srgb, ColorRange::Full),
                    other => {
                        return Err(format!("--color-space takes unknown|srgb, not {other}").into());
                    }
                };
            }
            "--dictionary" => {
                let name = value()?;
                dictionary = serde_json::from_value(serde_json::Value::String(name.clone()))
                    .map_err(|_| format!("--dictionary: unknown dictionary {name}"))?;
            }
            "--help" | "-h" => {
                println!("{USAGE}");
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument {other}\n{USAGE}").into()),
        }
    }
    let missing = |name: &str| format!("{name} is required\n{USAGE}");
    Ok(Args {
        raw: raw.ok_or_else(|| missing("--raw"))?,
        width: width.ok_or_else(|| missing("--width"))?,
        height: height.ok_or_else(|| missing("--height"))?,
        mode: mode.ok_or_else(|| missing("--mode"))?,
        frames,
        warmup,
        companion,
        level,
        cold,
        jsonl: jsonl.ok_or_else(|| missing("--jsonl"))?,
        ms_csv: ms_csv.ok_or_else(|| missing("--ms-csv"))?,
        corner_bits,
        pose,
        fine_start,
        dictionary,
        stage_metrics,
        color,
    })
}

fn detector(dictionary: Dictionary) -> TrackedTagDetector {
    TrackedGroupConfig {
        dictionary,
        ..TrackedGroupConfig::default()
    }
    .detector()
}

/// The sample nearest to position `(n - 1) * q` of sorted `values`, as the
/// other benches and the C runners print it (published percentiles come
/// from `scripts/run_percentiles.py` on the CSV).
fn percentile(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    sorted[((sorted.len() - 1) as f64 * q).round() as usize]
}

struct Runner {
    pool: FramePool,
    level_pool: FramePool,
    format: MediaFormat,
    layouts: Layouts,
    detector: TrackedTagDetector,
    out: TrackedTagOutput,
    mode: Mode,
    companion: bool,
    /// The level's format and layouts, with `--level`.
    level_format: Option<(MediaFormat, Layouts)>,
    /// Pre-allocated level layouts for software box downscale.
    half_format: MediaFormat,
    half_layouts: Layouts,
    /// Written through before each frame with `--cold` (empty otherwise).
    evict: Vec<u8>,
}

/// Larger than the CM5's caches (512 KB L2 per core, 2 MB L3).
const EVICT_BYTES: usize = 16 << 20;

impl Runner {
    /// Copies `pixels` (and `level`, the recorded level) into pooled frames
    /// (untimed), then times the level and the detector call, or with
    /// `companion` or a recorded level the detector call alone. Returns
    /// (timed ms, level ms).
    fn frame(&mut self, index: usize, pixels: &[u8], level: &[u8]) -> BoxResult<(f64, f64)> {
        let mut frame = self.pool.acquire(FrameEntry::new(
            index as u64,
            index as u64,
            self.format,
            self.layouts,
        ))?;
        {
            let mut planes = frame.write().ok_or("frame not writable")?;
            let plane = planes.plane(0).ok_or("missing plane 0")?;
            plane.data[..pixels.len()].copy_from_slice(pixels);
        }
        let preloaded_level = if let Some((format, layouts)) = self.level_format {
            let mut plane_frame = self.level_pool.acquire(FrameEntry::new(
                index as u64,
                index as u64,
                format,
                layouts,
            ))?;
            {
                let mut planes = plane_frame.write().ok_or("level not writable")?;
                let plane = planes.plane(0).ok_or("missing level plane 0")?;
                plane.data[..level.len()].copy_from_slice(level);
            }
            Some(plane_frame)
        } else {
            None
        };
        for byte in self.evict.iter_mut().step_by(64) {
            *byte = byte.wrapping_add(1);
        }
        black_box(&mut self.evict);
        let _frame_stage = StageScope::enter("tag.frame");
        let t0 = Instant::now();
        if matches!(self.mode, Mode::Full) && !self.companion && self.level_format.is_none() {
            // Raw grey in: the detector builds its levels as it thresholds them.
            let _detect_stage = StageScope::enter("tag.detect");
            self.detector
                .apply_still_frame_into(&frame, &mut self.out)?;
            return Ok((t0.elapsed().as_secs_f64() * 1e3, 0.0));
        }
        if matches!(self.mode, Mode::Tracked) && !self.companion && self.level_format.is_none() {
            // Raw grey in: the detector builds the level where it reads it.
            let _detect_stage = StageScope::enter("tag.detect");
            self.detector.apply_frame_into(&frame, &mut self.out)?;
            return Ok((t0.elapsed().as_secs_f64() * 1e3, 0.0));
        }
        let level_stage = StageScope::enter("tag.level");
        let level_frame = match preloaded_level {
            Some(level_frame) => level_frame,
            None => {
                let mut dst = self.level_pool.acquire(FrameEntry::new(
                    index as u64,
                    index as u64,
                    self.half_format,
                    self.half_layouts,
                ))?;
                eidos_frame::pyramid::box_downscale_luma_into(&frame, &mut dst)?;
                dst
            }
        };
        drop(level_stage);
        let t1 = Instant::now();
        let args = TrackedTagArgs {
            frame: (&frame).into(),
            level: (&level_frame).into(),
        };
        let detect_stage = StageScope::enter("tag.detect");
        let report = match self.mode {
            Mode::Full => self.detector.apply_still_into(args, &mut self.out)?,
            Mode::Search => {
                self.detector.reset();
                self.detector.apply_into(args, &mut self.out)?
            }
            Mode::Tracked => self.detector.apply_into(args, &mut self.out)?,
        };
        drop(detect_stage);
        let t2 = Instant::now();
        #[cfg(all(feature = "stage-metrics", target_os = "linux"))]
        {
            use eidos_benches::stage_metrics::needed;
            // The level reads the frame once and writes a quarter of it; the
            // mask passes threshold every searched pixel of the level, the
            // coarse level and the frame windows once.
            let pixels = pixels.len() as u64;
            needed("tag.level", pixels, pixels / 4);
            needed(
                "tag.mask",
                report.level_pixels + report.coarse_pixels + report.fine_pixels,
                0,
            );
        }
        #[cfg(not(all(feature = "stage-metrics", target_os = "linux")))]
        let _ = report;
        let start = if self.companion || self.level_format.is_some() {
            t1
        } else {
            t0
        };
        Ok((
            (t2 - start).as_secs_f64() * 1e3,
            (t1 - t0).as_secs_f64() * 1e3,
        ))
    }
}

fn main() -> BoxResult<()> {
    let args = parse_args()?;
    let frame_bytes = args.width * args.height;
    let resolution =
        Resolution::new(args.width as u32, args.height as u32).ok_or("invalid resolution")?;
    let (level_width, level_height) = (args.width / 2, args.height / 2);
    let level_bytes = if args.level.is_some() {
        level_width * level_height
    } else {
        0
    };
    let half_format = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(level_width as u32, level_height as u32)
            .ok_or("invalid level resolution")?,
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    let half_layouts = packed_layouts(
        FourCc::GREY,
        level_width as u32,
        level_height as u32,
        None,
        None,
    )?;
    let level_format = args.level.as_ref().map(|_| (half_format, half_layouts));
    let layouts = packed_layouts(
        FourCc::GREY,
        args.width as u32,
        args.height as u32,
        None,
        None,
    )?;
    let mut runner = Runner {
        pool: FramePool::host(2, BufferSize::new(frame_bytes.max(1), 0))?,
        level_pool: FramePool::host(2, BufferSize::new((level_width * level_height).max(1), 0))?,
        format: MediaFormat::new(FourCc::GREY, resolution, args.color.0, args.color.1),
        layouts,
        detector: detector(args.dictionary),
        out: TrackedTagOutput::default(),
        mode: args.mode,
        companion: args.companion,
        level_format,
        half_format,
        half_layouts,
        evict: if args.cold {
            vec![0; EVICT_BYTES]
        } else {
            Vec::new()
        },
    };
    runner.detector.start_fine_sweep_at(args.fine_start);
    // Frames are read one at a time (untimed), so a long recording never has
    // to fit in memory.
    let mut file = fs::File::open(&args.raw)?;
    let mut count = (file.metadata()?.len() as usize) / frame_bytes;
    if let Some(limit) = args.frames.filter(|&limit| limit > 0) {
        count = count.min(limit);
    }
    let mut levels = match &args.level {
        Some(path) => {
            let levels = fs::File::open(path)?;
            if levels.metadata()?.len() < (count * level_bytes) as u64 {
                return Err(format!("{} holds fewer levels than frames", path.display()).into());
            }
            Some(levels)
        }
        None => None,
    };
    let mut pixels = vec![0u8; frame_bytes];
    let mut level = vec![0u8; level_bytes];
    for index in 0..args.warmup.min(count) {
        file.read_exact(&mut pixels)?;
        if let Some(levels) = &mut levels {
            levels.read_exact(&mut level)?;
        }
        runner.frame(index, &pixels, &level)?;
    }
    runner.detector.reset();
    runner.detector.start_fine_sweep_at(args.fine_start);
    file.seek(SeekFrom::Start(0))?;
    if let Some(levels) = &mut levels {
        levels.seek(SeekFrom::Start(0))?;
    }

    let mut jsonl = BufWriter::new(fs::File::create(&args.jsonl)?);
    let mut csv = BufWriter::new(fs::File::create(&args.ms_csv)?);
    writeln!(csv, "frame,ms,detections,level_ms")?;
    let mut corner_bits = match &args.corner_bits {
        Some(path) => Some(BufWriter::new(fs::File::create(path)?)),
        None => None,
    };
    let mut times = Vec::with_capacity(count);
    let mut total = 0usize;
    let mut posed = 0usize;
    let calibration = args.pose.map(|([fx, fy, cx, cy], size)| {
        let calibration = eidos_aruco::CameraCalibration {
            intrinsics: eidos_aruco::CameraIntrinsics::new(fx, fy, cx, cy),
            distortion: eidos_aruco::DistortionCoefficients::default(),
            undistort_iters: 5,
            lens_model: eidos_aruco::LensModel::Pinhole,
        };
        (calibration, size)
    });
    #[cfg(all(feature = "stage-metrics", target_os = "linux"))]
    if args.stage_metrics.is_some() {
        let counted = eidos_benches::stage_metrics::start()?;
        eprintln!("stage metrics: counting {counted:?}");
    }
    for index in 0..count {
        file.read_exact(&mut pixels)?;
        if let Some(levels) = &mut levels {
            levels.read_exact(&mut level)?;
        }
        let (mut ms, level_ms) = runner.frame(index, &pixels, &level)?;
        if let Some((calibration, size)) = calibration {
            let start = Instant::now();
            for (detection, quad) in runner
                .out
                .validated
                .kept
                .items
                .iter()
                .zip(&runner.out.refined.items)
            {
                let pose = eidos_aruco::estimate_tag_pose_from_corners(
                    detection.id,
                    quad.corners,
                    calibration,
                    size,
                );
                posed += usize::from(black_box(pose).is_some());
            }
            ms += start.elapsed().as_secs_f64() * 1e3;
        }
        #[cfg(all(feature = "stage-metrics", target_os = "linux"))]
        eidos_benches::stage_metrics::frame_done();
        times.push(ms);
        let kept = &runner.out.validated.kept.items;
        total += kept.len();
        writeln!(csv, "{index},{ms:.4},{},{level_ms:.4}", kept.len())?;
        write!(jsonl, "{{\"frame\":{index},\"markers\":[")?;
        for (i, (detection, quad)) in kept.iter().zip(&runner.out.refined.items).enumerate() {
            if i > 0 {
                write!(jsonl, ",")?;
            }
            write!(jsonl, "{{\"id\":{},\"corners\":[", detection.id)?;
            for (j, corner) in quad.corners.iter().enumerate() {
                if j > 0 {
                    write!(jsonl, ",")?;
                }
                write!(jsonl, "[{:.4},{:.4}]", corner.x, corner.y)?;
            }
            write!(jsonl, "]}}")?;
        }
        writeln!(jsonl, "]}}")?;
        if let Some(out) = &mut corner_bits {
            write!(out, "{index}")?;
            for (detection, quad) in kept.iter().zip(&runner.out.refined.items) {
                write!(out, " {}:", detection.id)?;
                for corner in quad.corners {
                    write!(out, "{:08x}{:08x}", corner.x.to_bits(), corner.y.to_bits())?;
                }
            }
            writeln!(out)?;
        }
    }
    if let Some(out) = &mut corner_bits {
        out.flush()?;
    }
    jsonl.flush()?;
    csv.flush()?;
    #[cfg(all(feature = "stage-metrics", target_os = "linux"))]
    if let Some(path) = &args.stage_metrics {
        let mode = match args.mode {
            Mode::Full => "full",
            Mode::Search => "search",
            Mode::Tracked => "tracked",
        };
        let label = format!("tag_compare_bench {mode} {}x{}", args.width, args.height);
        eidos_benches::stage_metrics::write_csv(path, &label)?;
    }
    times.sort_by(f64::total_cmp);
    println!(
        "frames {count} mode {} companion {}{}{} p50 {:.4} p99 {:.4} max {:.4} detections {total} avg {:.4}{}",
        match args.mode {
            Mode::Full => "full",
            Mode::Search => "search",
            Mode::Tracked => "tracked",
        },
        if args.companion { "on" } else { "off" },
        if args.level.is_some() {
            " level recorded"
        } else {
            ""
        },
        if args.cold { " cold" } else { "" },
        percentile(&times, 0.50),
        percentile(&times, 0.99),
        times.last().copied().unwrap_or(0.0),
        times.iter().sum::<f64>() / times.len().max(1) as f64,
        if calibration.is_some() {
            format!(" poses {posed}")
        } else {
            String::new()
        },
    );
    Ok(())
}
