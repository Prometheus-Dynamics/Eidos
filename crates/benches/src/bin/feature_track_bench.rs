//! Per-tick timing of `features.track` (`eidos_daedalus::feature_tracks`) on
//! a raw grey recording, one node call per frame, as a graph runs it.
//!
//! Each tick is one call of the node's implementation on the next frame; the
//! first `--warmup` ticks fill the buffers and are not counted. The table
//! gives p50, p90 and mean per tick in milliseconds for each stage the node
//! reports (its `FeatureTrackStages`), the LK build and iteration split (the
//! nanoseconds need the `lk-stage-timing` feature), and the tracks alive,
//! born and lost per tick.
//!
//! ```text
//! feature_track_bench RAW[,RAW...] WIDTH HEIGHT [--frames N] [--warmup N]
//!                     [--max-points N] [--min-distance PX] [--cell PX]
//!                     [--max-per-cell N] [--detector shi_tomasi|harris|fast]
//!                     [--window-radius R] [--pyramid-levels L]
//!                     [--max-iter N] [--epsilon E] [--dump TRACKS.csv] [--replenish-below F]
//!                     [--replenish-every N] [--detect-cells N] [--stride BYTES]
//!                     [--companions N]
//! ```
//!
//! `RAW` files are consecutive grey frames of `WIDTH x HEIGHT` bytes; several
//! files are read one after another.

#![allow(clippy::print_stdout, clippy::print_stderr)] // the table is the output

use std::error::Error;
use std::fs::File;
use std::hint::black_box;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use eidos_core::{
    BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FrameLease, FramePool, MediaFormat,
    Resolution, layouts_from_slice, plane_layout_with_stride,
};
use eidos_daedalus::feature_tracks::{
    FeatureDetector, FeatureLkConfig, FeaturePointsConfig, FeatureTracksState, ReplenishConfig,
    features_track_impl,
};

type BenchResult<T> = Result<T, Box<dyn Error>>;

struct Args {
    raws: Vec<PathBuf>,
    width: usize,
    height: usize,
    frames: usize,
    warmup: usize,
    detect: FeaturePointsConfig,
    follow: FeatureLkConfig,
    replenish: ReplenishConfig,
    /// Row stride in bytes; the width when it is not larger.
    stride: usize,
    /// Half-size pyramid companions attached to each frame (0 for none); built
    /// before the timed call.
    companions: u8,
    /// Where to write every tick's tracks as `frame,id,x,y,age` lines.
    dump: Option<PathBuf>,
}

const USAGE: &str = "feature_track_bench RAW[,RAW...] WIDTH HEIGHT [--frames N] [--warmup N] \
[--max-points N] [--min-distance PX] [--cell PX] [--max-per-cell N] \
[--detector shi_tomasi|harris|fast] [--window-radius R] [--pyramid-levels L] \
[--max-iter N] [--epsilon E] [--dump TRACKS.csv] [--replenish-below F] [--replenish-every N] [--detect-cells N] [--stride BYTES] [--companions N]";

fn parse_args() -> BenchResult<Args> {
    let mut words = std::env::args().skip(1);
    let raw_list = words.next().ok_or(USAGE)?;
    let raws = raw_list.split(',').map(PathBuf::from).collect();
    let width: usize = words.next().ok_or(USAGE)?.parse()?;
    let height: usize = words.next().ok_or(USAGE)?.parse()?;
    let mut args = Args {
        raws,
        width,
        height,
        frames: 300,
        warmup: 20,
        detect: FeaturePointsConfig::default(),
        follow: FeatureLkConfig::default(),
        replenish: ReplenishConfig::default(),
        stride: 0,
        companions: 0,
        dump: None,
    };
    while let Some(flag) = words.next() {
        let mut value = || words.next().ok_or_else(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--frames" => args.frames = value()?.parse()?,
            "--warmup" => args.warmup = value()?.parse()?,
            "--max-points" => args.detect.max_points = value()?.parse()?,
            "--min-distance" => args.detect.min_distance = value()?.parse()?,
            "--cell" => args.detect.cell_size = value()?.parse()?,
            "--max-per-cell" => args.detect.max_per_cell = value()?.parse()?,
            "--detector" => {
                args.detect.detector = match value()?.as_str() {
                    "shi_tomasi" => FeatureDetector::ShiTomasi,
                    "harris" => FeatureDetector::Harris,
                    "fast" => FeatureDetector::Fast,
                    other => return Err(format!("unknown detector {other}").into()),
                }
            }
            "--window-radius" => args.follow.window_radius = value()?.parse()?,
            "--pyramid-levels" => args.follow.pyramid_levels = value()?.parse()?,
            "--max-iter" => args.follow.max_iterations = value()?.parse()?,
            "--epsilon" => args.follow.epsilon = value()?.parse()?,
            "--replenish-below" => args.replenish.replenish_below = value()?.parse()?,
            "--replenish-every" => args.replenish.replenish_every = value()?.parse()?,
            "--detect-cells" => args.replenish.detect_cells = value()?.parse()?,
            "--stride" => args.stride = value()?.parse()?,
            "--companions" => args.companions = value()?.parse()?,
            "--dump" => args.dump = Some(PathBuf::from(value()?)),
            other => return Err(format!("unknown flag {other}\n{USAGE}").into()),
        }
    }
    Ok(args)
}

/// Reads the frames of the raw files in order.
struct Frames {
    files: Vec<PathBuf>,
    next_file: usize,
    current: Option<File>,
}

impl Frames {
    fn read(&mut self, buf: &mut [u8]) -> BenchResult<bool> {
        loop {
            if let Some(file) = self.current.as_mut() {
                match file.read_exact(buf) {
                    Ok(()) => return Ok(true),
                    Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => {
                        self.current = None;
                    }
                    Err(error) => return Err(error.into()),
                }
            }
            let Some(path) = self.files.get(self.next_file) else {
                return Ok(false);
            };
            self.next_file += 1;
            self.current = Some(File::open(path)?);
        }
    }
}

/// A grey frame lease over `pixels` (tight rows), as the live mapper builds
/// its frames; with `--stride` the rows are copied into a padded buffer, so the
/// node reads a stride larger than the width.
fn lease(args: &Args, pool: &FramePool, pixels: &[u8], index: u64) -> BenchResult<FrameLease> {
    let stride = args.stride.max(args.width);
    let resolution = Resolution::new(args.width as u32, args.height as u32).ok_or("size")?;
    let format = MediaFormat::new(
        FourCc::GREY,
        resolution,
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    let layout = plane_layout_with_stride(resolution.width, resolution.height, stride);
    let layouts = layouts_from_slice(&[layout])?;
    let mut frame = pool.acquire(FrameEntry::new(index, index, format, layouts))?;
    {
        let mut planes = frame.write().ok_or("frame not writable")?;
        let plane = planes.plane(0).ok_or("missing plane 0")?;
        for (row, src) in pixels.chunks_exact(args.width).enumerate() {
            plane.data[row * stride..row * stride + args.width].copy_from_slice(src);
        }
    }
    Ok(frame)
}

/// Nearest-rank percentile of `sorted` (ascending), in the same unit.
fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let rank = ((p / 100.0) * sorted.len() as f64).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}

/// One stage's per-tick samples, in milliseconds.
struct Series {
    name: &'static str,
    samples: Vec<f64>,
}

impl Series {
    fn row(&mut self) -> String {
        let mut sorted = self.samples.clone();
        sorted.sort_by(f64::total_cmp);
        let mean = sorted.iter().sum::<f64>() / sorted.len().max(1) as f64;
        format!(
            "  {:<22} {:>9.3} {:>9.3} {:>9.3}",
            self.name,
            percentile(&sorted, 50.0),
            percentile(&sorted, 90.0),
            mean
        )
    }
}

fn main() -> BenchResult<()> {
    let args = parse_args()?;
    let size = args.width * args.height;
    let mut frames = Frames {
        files: args.raws.clone(),
        next_file: 0,
        current: None,
    };
    let pool: FramePool<()> = FramePool::host(
        8,
        BufferSize::new(size.max(args.stride * args.height).max(1), 0),
    )?;
    let mut state = FeatureTracksState::default();
    let mut pixels = vec![0u8; size];

    let mut stage_ms: Vec<Series> = [
        "follow (LK, build incl.)",
        "survive",
        "detect",
        "spread",
        "output",
        "node total",
    ]
    .into_iter()
    .map(|name| Series {
        name,
        samples: Vec::new(),
    })
    .collect();
    let mut alive = Vec::new();
    let mut born = Vec::new();
    let mut lost = Vec::new();
    let mut lk_build_ms = 0.0f64;
    let mut lk_iterate_ms = 0.0f64;
    let mut lk_calls = 0u64;
    let mut counted = 0usize;

    let mut dump = match &args.dump {
        Some(path) => Some(std::io::BufWriter::new(std::fs::File::create(path)?)),
        None => None,
    };
    let mut index = 0u64;
    while index < (args.frames + args.warmup) as u64 {
        if !frames.read(&mut pixels)? {
            break;
        }
        let frame = Arc::new(lease(&args, &pool, &pixels, index)?);
        let before = state.follow_stats();
        let started = Instant::now();
        let out = features_track_impl(
            &frame,
            None,
            args.detect,
            args.follow,
            args.replenish,
            &mut state,
        )
        .map_err(|error| format!("tick {index}: {error}"))?;
        let total = started.elapsed();
        black_box(&out);
        if let Some(dump) = dump.as_mut() {
            for track in &out.tracks {
                writeln!(
                    dump,
                    "{index},{},{:.2},{:.2},{}",
                    track.id, track.x, track.y, track.age
                )?;
            }
        }
        let after = state.follow_stats();
        if index as usize >= args.warmup {
            let s = state.stages;
            let ms = |ns: u64| ns as f64 / 1e6;
            let values = [
                ms(s.follow_ns),
                ms(s.survive_ns),
                ms(s.detect_ns),
                ms(s.spread_ns),
                ms(s.output_ns),
                total.as_secs_f64() * 1e3,
            ];
            for (series, value) in stage_ms.iter_mut().zip(values) {
                series.samples.push(value);
            }
            alive.push(f64::from(s.alive));
            born.push(f64::from(s.born));
            lost.push(f64::from(s.lost));
            lk_build_ms += ms(after.build_ns - before.build_ns);
            lk_iterate_ms += ms(after.iterate_ns - before.iterate_ns);
            lk_calls += after.calls - before.calls;
            counted += 1;
        }
        drop(out);
        index += 1;
    }
    if counted == 0 {
        return Err("no ticks counted: the clip is shorter than --warmup".into());
    }

    println!(
        "feature_track_bench: {} ticks counted ({}x{}, max_points {}, detector {:?}, \
         window radius {}, {} pyramid levels)",
        counted,
        args.width,
        args.height,
        args.detect.max_points,
        args.detect.detector,
        args.follow.window_radius,
        args.follow.pyramid_levels
    );
    println!(
        "  {:<22} {:>9} {:>9} {:>9}   (ms per tick)",
        "stage", "p50", "p90", "mean"
    );
    for series in stage_ms.iter_mut() {
        println!("{}", series.row());
    }
    let counts = |name: &str, mut samples: Vec<f64>| {
        samples.sort_by(f64::total_cmp);
        println!(
            "  {:<22} {:>9.0} {:>9.0} {:>9.1}",
            name,
            percentile(&samples, 50.0),
            percentile(&samples, 90.0),
            samples.iter().sum::<f64>() / samples.len() as f64
        );
    };
    println!(
        "  {:<22} {:>9} {:>9} {:>9}   (tracks per tick)",
        "", "p50", "p90", "mean"
    );
    counts("alive", alive);
    counts("born", born);
    counts("lost", lost);
    if lk_calls > 0 {
        println!(
            "  LK per call: build {:.3} ms, iterate {:.3} ms (needs --features lk-stage-timing)",
            lk_build_ms / lk_calls as f64,
            lk_iterate_ms / lk_calls as f64
        );
    }
    Ok(())
}
