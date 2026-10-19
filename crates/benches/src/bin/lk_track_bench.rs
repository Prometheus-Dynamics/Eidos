//! Timing of sparse pyramidal Lucas-Kanade on two consecutive frames of a
//! raw grey recording, at the live mapper's configuration: about 500 good
//! features of the previous frame tracked into the current one, with a
//! 21 x 21 window, four pyramid levels and 15 Newton iterations at most.
//!
//! Each call of `track_into` runs on a warm tracker (the first call builds
//! its buffers); the table gives the minimum, median, p99 and mean per call
//! in milliseconds, then the tracked count and the mean error of the
//! tracked points. `--dump` writes every observation as one text line so
//! two builds can be compared point by point.
//!
//! ```text
//! lk_track_bench RAW [--width 1280] [--height 800] [--frame 300]
//!                [--corners 500] [--window 10] [--levels 4]
//!                [--max-iter 15] [--iterations 200] [--warmup 20]
//!                [--dump OBSERVATIONS.txt]
//! ```
//!
//! `RAW` is a file of consecutive grey frames of `WIDTH x HEIGHT` bytes;
//! the tracked pair is frames `--frame` and `--frame + 1`.

#![allow(clippy::print_stdout, clippy::print_stderr)] // the table is the output

use std::error::Error;
use std::fmt::Write as _;
use std::fs::File;
use std::hint::black_box;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::time::Instant;

use eidos_core::{BufferPool, ColorSpace, FourCc, FrameLease, FrameMeta, MediaFormat, Resolution};
use eidos_features::{GoodFeatures, GoodFeaturesConfig, KeyPoint};
use eidos_motion::{
    SparseFlowObservation, SparseFlowStatus, SparseLucasKanade, SparseLucasKanadeArgs,
    SparseLucasKanadeConfig,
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
}

fn parse_args() -> BenchResult<Args> {
    let mut raw = None;
    let mut args = Args {
        raw: PathBuf::new(),
        width: 1280,
        height: 800,
        frame: 300,
        corners: 500,
        window: 10,
        levels: 4,
        max_iter: 15,
        iterations: 200,
        warmup: 20,
        dump: None,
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
            "--help" | "-h" => {
                println!(
                    "lk_track_bench RAW [--width W] [--height H] [--frame N] [--corners N] \
                     [--window R] [--levels L] [--max-iter N] [--iterations N] [--warmup N] \
                     [--dump FILE]"
                );
                std::process::exit(0);
            }
            other if other.starts_with("--") => {
                return Err(format!("unknown argument {other}").into());
            }
            other => raw = Some(PathBuf::from(other)),
        }
    }
    args.raw = raw.ok_or("a raw recording is required")?;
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
fn lease(args: &Args, pool: &BufferPool, pixels: &[u8], frame: u64) -> BenchResult<FrameLease> {
    let size = args.width * args.height;
    let mut buffer = pool.lease();
    buffer.resize(size);
    buffer.as_mut_slice().copy_from_slice(pixels);
    let format = MediaFormat::new(
        FourCc::GREY,
        Resolution::new(args.width as u32, args.height as u32).ok_or("size")?,
        ColorSpace::Unknown,
    );
    Ok(
        FrameLease::single_plane(FrameMeta::new(format, frame), buffer, size, args.width)
            .with_box_pyramid(1, 1)?,
    )
}

fn main() -> BenchResult<()> {
    let args = parse_args()?;
    let size = args.width * args.height;
    let (prev_pixels, current_pixels) = read_pair(&args)?;
    let pool = BufferPool::with_limits(6, size, 6);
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
    let points: Vec<eidos_motion::MotionPoint> = corners
        .iter()
        .map(|k| eidos_motion::MotionPoint { x: k.x, y: k.y })
        .collect();

    let config = SparseLucasKanadeConfig {
        window_radius: args.window,
        pyramid_levels: args.levels,
        max_iterations: args.max_iter,
        ..SparseLucasKanadeConfig::default()
    };
    let mut tracker = SparseLucasKanade::new(config);
    let mut out: Vec<SparseFlowObservation> = Vec::new();
    let run = |tracker: &mut SparseLucasKanade, out: &mut Vec<SparseFlowObservation>| {
        tracker
            .track_into(
                SparseLucasKanadeArgs {
                    prev: &prev,
                    current: &current,
                    points: &points,
                },
                out,
            )
            .map_err(|e| format!("track_into: {e:?}"))
    };

    for _ in 0..args.warmup {
        run(&mut tracker, &mut out)?;
    }
    let mut times_ms = Vec::with_capacity(args.iterations);
    for _ in 0..args.iterations {
        let started = Instant::now();
        run(&mut tracker, &mut out)?;
        black_box(&out);
        times_ms.push(started.elapsed().as_secs_f64() * 1e3);
    }
    times_ms.sort_by(f64::total_cmp);
    let min = times_ms[0];
    let median = times_ms[times_ms.len() / 2];
    let p99 = times_ms[(times_ms.len() * 99 / 100).min(times_ms.len() - 1)];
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

    println!(
        "lk_track_bench {}x{} frame {}->{}: {} points, window {}x{}, {} levels, {} iterations",
        args.width,
        args.height,
        args.frame,
        args.frame + 1,
        points.len(),
        2 * args.window + 1,
        2 * args.window + 1,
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
