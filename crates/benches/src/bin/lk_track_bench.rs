//! Timing of sparse pyramidal Lucas-Kanade on two consecutive frames of a
//! raw grey recording, at the live mapper's configuration: about 500 good
//! features of the previous frame tracked into the current one.
//!
//! Each call of `track_into` runs on a warm tracker (the first call builds
//! its buffers); the table gives the minimum, median, p99 and mean per call
//! in milliseconds, then the tracked count and the mean error of the
//! tracked points. `--dump` writes every observation as one text line so
//! two builds can be compared point by point. `--stages` prints where the
//! time went (build, window preparation, iterations, error) and how many
//! iterations the points used per level; the nanoseconds need the
//! `lk-stage-timing` feature of this crate.
//!
//! ```text
//! lk_track_bench RAW [--width 1280] [--height 800] [--frame 300]
//!                [--corners 500] [--window 21] [--levels 4]
//!                [--max-iter 15] [--iterations 200] [--warmup 20]
//!                [--dump OBSERVATIONS.txt] [--stages]
//! ```
//!
//! - `RAW` is a file of consecutive grey frames of `WIDTH x HEIGHT` bytes;
//!   the tracked pair is frames `--frame` and `--frame + 1`.
//! - `--window` is the window SIZE in pixels, OpenCV's `winSize` (not its
//!   radius): a `SIZE x SIZE` window, and an even size takes the next odd
//!   one. The default 21 is the live mapper's window (radius 10).
//! - `--levels` is the number of pyramid levels including the full-size one
//!   (OpenCV's `maxLevel + 1`).
//! - `--max-iter` is the Newton iteration limit per point and level.

#![allow(clippy::print_stdout, clippy::print_stderr)] // the table is the output

use std::error::Error;
use std::fmt::Write as _;
use std::fs::File;
use std::hint::black_box;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::time::Instant;

use eidos_core::{
    BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FrameLease, FramePool, MediaFormat,
    Resolution, packed_layouts,
};
use eidos_features::{GoodFeatures, GoodFeaturesConfig, KeyPoint};
use eidos_motion::{
    FrameGeneration, MotionPoint, SparseFlowObservation, SparseFlowStatus, SparseLucasKanade,
    SparseLucasKanadeArgs, SparseLucasKanadeConfig,
};

type BenchResult<T> = Result<T, Box<dyn Error>>;

struct Args {
    raw: PathBuf,
    width: usize,
    height: usize,
    frame: usize,
    corners: u32,
    window: u32,
    levels: u8,
    max_iter: u16,
    iterations: usize,
    warmup: usize,
    dump: Option<PathBuf>,
    stages: bool,
    chain: bool,
}

const USAGE: &str = "lk_track_bench RAW [--width W] [--height H] [--frame N] [--corners N] \
[--window SIZE] [--levels L] [--max-iter N] [--iterations N] [--warmup N] [--dump FILE] [--stages] [--chain]

  RAW          raw grey frames, WIDTH x HEIGHT bytes each
  --window     window SIZE in pixels (OpenCV winSize, not the radius); even sizes take the next odd one
  --levels     pyramid levels including the full-size one (OpenCV maxLevel + 1)
  --max-iter   Newton iterations per point and level
  --stages     print the stage split (nanoseconds need the lk-stage-timing feature)
  --chain      alternate the direction and chain the pyramids: track_chained_into";

fn parse_args() -> BenchResult<Args> {
    let mut raw = None;
    let mut args = Args {
        raw: PathBuf::new(),
        width: 1280,
        height: 800,
        frame: 300,
        corners: 500,
        window: 21,
        levels: 4,
        max_iter: 15,
        iterations: 200,
        warmup: 20,
        dump: None,
        stages: false,
        chain: false,
    };
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        let mut value = || it.next().ok_or_else(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--width" => args.width = value()?.parse()?,
            "--height" => args.height = value()?.parse()?,
            "--frame" => args.frame = value()?.parse()?,
            "--corners" => args.corners = value()?.parse()?,
            "--window" => args.window = value()?.parse()?,
            "--levels" => args.levels = value()?.parse()?,
            "--max-iter" => args.max_iter = value()?.parse()?,
            "--iterations" => args.iterations = value()?.parse()?,
            "--warmup" => args.warmup = value()?.parse()?,
            "--dump" => args.dump = Some(PathBuf::from(value()?)),
            "--stages" => args.stages = true,
            "--chain" => args.chain = true,
            "--help" | "-h" => {
                println!("{USAGE}");
                std::process::exit(0);
            }
            other if other.starts_with("--") => {
                return Err(format!("unknown argument {other}\n{USAGE}").into());
            }
            other => raw = Some(PathBuf::from(other)),
        }
    }
    args.raw = raw.ok_or_else(|| format!("a raw recording is required\n{USAGE}"))?;
    Ok(args)
}

/// Reads frames `frame` and `frame + 1` of the raw recording.
fn read_pair(args: &Args) -> BenchResult<(Vec<u8>, Vec<u8>)> {
    let size = args.width * args.height;
    let mut file = File::open(&args.raw)?;
    file.seek(SeekFrom::Start((args.frame * size) as u64))?;
    let mut prev = vec![0u8; size];
    let mut current = vec![0u8; size];
    file.read_exact(&mut prev)?;
    file.read_exact(&mut current)?;
    Ok((prev, current))
}

/// A grey frame lease over `pixels`, built as the live mapper builds its
/// frames.
fn lease(args: &Args, pool: &FramePool, pixels: &[u8], frame: u64) -> BenchResult<FrameLease> {
    let size = args.width * args.height;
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
    let mut lease = pool.acquire(FrameEntry::new(frame, frame, format, layouts))?;
    {
        let mut planes = lease.write().ok_or("frame not writable")?;
        let plane = planes.plane(0).ok_or("missing plane 0")?;
        plane.data[..size].copy_from_slice(&pixels[..size]);
    }
    Ok(lease)
}

fn main() -> BenchResult<()> {
    let args = parse_args()?;
    let size = args.width * args.height;
    let (prev_pixels, current_pixels) = read_pair(&args)?;
    let pool: FramePool<()> = FramePool::host(6, BufferSize::new(size.max(1), 0))?;
    let prev = lease(&args, &pool, &prev_pixels, args.frame as u64)?;
    let current = lease(&args, &pool, &current_pixels, args.frame as u64 + 1)?;

    // The corners the live mapper seeds its tracks with.
    let mut good = GoodFeatures::new(GoodFeaturesConfig {
        max_corners: args.corners,
        quality_level: 0.01,
        min_distance: 14.0,
        ..GoodFeaturesConfig::default()
    });
    let mut corners: Vec<KeyPoint> = Vec::new();
    good.detect_frame(&prev, &mut corners)?;
    let points: Vec<MotionPoint> = corners
        .iter()
        .map(|k| MotionPoint { x: k.x, y: k.y })
        .collect();

    // OpenCV's `winSize`, `maxLevel`, `maxCount`, `epsilon` and
    // `minEigThreshold` (the defaults of the live mapper's configuration).
    let config = SparseLucasKanadeConfig::opencv(
        args.window,
        args.levels.saturating_sub(1),
        args.max_iter,
        0.01,
        1e-4,
    );
    let mut tracker = SparseLucasKanade::new(config);
    let mut out: Vec<SparseFlowObservation> = Vec::new();
    // One call of the timed loop. With `--chain` the calls alternate
    // direction (the frames swap roles) and hand their current pyramid to the
    // next call as its previous frame, so every call after the first reuses
    // it; otherwise each call is a `track_into` of the same pair.
    let call = |tracker: &mut SparseLucasKanade,
                out: &mut Vec<SparseFlowObservation>,
                index: usize|
     -> Result<(), String> {
        let backward = args.chain && index % 2 == 1;
        let (from, to) = if backward {
            (&current, &prev)
        } else {
            (&prev, &current)
        };
        let frames = SparseLucasKanadeArgs {
            prev: from.into(),
            current: to.into(),
            points: &points,
        };
        let result = if args.chain {
            let generations = if backward { (2, 1) } else { (1, 2) };
            tracker.track_chained_into(
                frames,
                FrameGeneration(generations.0),
                FrameGeneration(generations.1),
                out,
            )
        } else {
            tracker.track_into(frames, out)
        };
        result.map_err(|e| format!("track: {e:?}"))
    };

    if args.chain {
        // The chained calls must agree bit for bit with plain `track_into`
        // in both directions, reused pyramid and all.
        let mut plain = SparseLucasKanade::new(config);
        let (mut want_fwd, mut want_bwd) = (Vec::new(), Vec::new());
        plain.track_into(
            SparseLucasKanadeArgs {
                prev: (&prev).into(),
                current: (&current).into(),
                points: &points,
            },
            &mut want_fwd,
        )?;
        plain.track_into(
            SparseLucasKanadeArgs {
                prev: (&current).into(),
                current: (&prev).into(),
                points: &points,
            },
            &mut want_bwd,
        )?;
        let (mut got_fwd, mut got_bwd) = (Vec::new(), Vec::new());
        call(&mut tracker, &mut got_fwd, 0)?;
        call(&mut tracker, &mut got_bwd, 1)?;
        if got_fwd != want_fwd || got_bwd != want_bwd {
            return Err("chained tracking differs from track_into".into());
        }
        println!("chained tracking matches track_into bit for bit in both directions");
    }

    let mut index = 0usize;
    for _ in 0..args.warmup {
        call(&mut tracker, &mut out, index)?;
        index += 1;
    }
    tracker.reset_stage_stats();
    let mut times_ms = Vec::with_capacity(args.iterations);
    for _ in 0..args.iterations {
        let started = Instant::now();
        call(&mut tracker, &mut out, index)?;
        index += 1;
        black_box(&out);
        times_ms.push(started.elapsed().as_secs_f64() * 1e3);
    }
    let stages = tracker.stage_stats();
    times_ms.sort_by(f64::total_cmp);
    let min = times_ms[0];
    let median = times_ms[times_ms.len() / 2];
    let p99 = times_ms[((times_ms.len() - 1) as f64 * 0.99).round() as usize];
    let mean = times_ms.iter().sum::<f64>() / times_ms.len() as f64;

    let tracked = out
        .iter()
        .filter(|o| o.status == SparseFlowStatus::Tracked)
        .count();
    let tracked_error: f64 = out
        .iter()
        .filter(|o| o.status == SparseFlowStatus::Tracked)
        .map(|o| f64::from(o.error))
        .sum::<f64>()
        / tracked.max(1) as f64;

    let side = 2 * config.window_radius + 1;
    println!(
        "lk_track_bench {}x{} frame {}->{}: {} points, window {side}x{side}, {} levels, {} iterations",
        args.width,
        args.height,
        args.frame,
        args.frame + 1,
        points.len(),
        args.levels,
        args.max_iter,
    );
    println!(
        "{:>10} {:>10} {:>10} {:>10}  tracked",
        "min ms", "median", "p99", "mean"
    );
    println!(
        "{min:>10.3} {median:>10.3} {p99:>10.3} {mean:>10.3}  {tracked}/{} (mean error {tracked_error:.3})",
        out.len()
    );

    if args.stages {
        let per_call_ms = |ns: u64| ns as f64 / 1e6 / stages.calls.max(1) as f64;
        println!(
            "stages per call (ms): build {:.3}, window prep {:.3}, iterations {:.3}, error {:.3}",
            per_call_ms(stages.build_ns),
            per_call_ms(stages.prep_ns),
            per_call_ms(stages.iterate_ns),
            per_call_ms(stages.error_ns),
        );
        println!(
            "{:>6} {:>12} {:>12} {:>12}",
            "level", "points", "mean iters", "at limit"
        );
        for level in 0..usize::from(args.levels).min(16) {
            let n = stages.point_levels[level];
            if n == 0 {
                continue;
            }
            println!(
                "{level:>6} {:>12.1} {:>12.2} {:>12.1}",
                n as f64 / stages.calls.max(1) as f64,
                stages.iterations[level] as f64 / n as f64,
                stages.full_iterations[level] as f64 / stages.calls.max(1) as f64,
            );
        }
    }

    if let Some(path) = &args.dump {
        let mut text = String::new();
        for o in &out {
            let _ = writeln!(
                text,
                "{:.6} {:.6} {:?} {:.6} {:.6} {:.6}",
                o.flow.end.x, o.flow.end.y, o.status, o.flow.dx, o.flow.dy, o.error
            );
        }
        std::fs::write(path, text)?;
    }
    Ok(())
}
