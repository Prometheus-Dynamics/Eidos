//! Candidate-quad stage replay: the quad search of the staged ArUco pipeline
//! (`CandidateQuadFinder::apply_runs_into`) timed on the stored foreground
//! runs of every frame of a raw grey video, single-threaded.
//!
//! ```text
//! aruco_quads_replay --video RAW --width W --height H [--stride S]
//!     [--frames N] [--start N] [--passes P]
//!     [--min-size PX] [--solid-max-side PX] [--hull-fallback-min-side PX]
//! ```
//!
//! The frames are read once: each one's half-size level is box-downscaled
//! and `ArucoMaskPrep::apply_runs_into` turns it into runs, which are kept
//! (about 30 KB per frame). Then every pass runs the quad search on every
//! frame in video order, and each frame keeps its fastest pass. A frame is
//! timed once per pass, between all the others, so branch predictors and
//! caches see a busy video rather than one frame repeated, while the
//! per-frame minimum filters out a loaded host.
//!
//! It prints p50/p90/p99/max/mean of the per-frame minima, the mean of the
//! slowest 2% of frames, the sub-steps of the fastest pass with the
//! `stage-timing` feature, the work counts (components, traced components,
//! contours, quads) of those frames, and an FNV-1a checksum of every
//! frame's quads, so two builds can be checked for the same output.
//! Pin it to one core (`taskset -c N`).

use std::{
    fs,
    io::{BufReader, Read},
    path::PathBuf,
    time::Instant,
};

use eidos_aruco::{ArucoQuads, CompactRunImage};
use eidos_core::{
    BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FramePool, MediaFormat, Resolution,
    layouts_from_slice, plane_layout_with_stride,
};
use eidos_detectors::aruco::{ArucoMaskPrep, CandidateQuadFinder, CandidateQuadFinderConfig};

type BoxResult<T> = Result<T, Box<dyn std::error::Error>>;

const USAGE: &str = "aruco_quads_replay --video RAW --width W --height H [--stride S] \
[--frames N] [--start N] [--passes P] [--min-size PX] [--solid-max-side PX] \
[--hull-fallback-min-side PX]";

struct Args {
    video: PathBuf,
    width: usize,
    height: usize,
    stride: usize,
    frames: Option<usize>,
    start: usize,
    passes: usize,
    quads: CandidateQuadFinderConfig,
}

fn parse_args() -> BoxResult<Args> {
    let mut args = Args {
        video: PathBuf::new(),
        width: 0,
        height: 0,
        stride: 0,
        frames: None,
        start: 0,
        passes: 5,
        quads: CandidateQuadFinderConfig::default(),
    };
    let mut iter = std::env::args().skip(1);
    while let Some(arg) = iter.next() {
        let mut value = |name: &str| iter.next().ok_or(format!("{name} needs a value"));
        match arg.as_str() {
            "--video" => args.video = PathBuf::from(value("--video")?),
            "--width" => args.width = value("--width")?.parse()?,
            "--height" => args.height = value("--height")?.parse()?,
            "--stride" => args.stride = value("--stride")?.parse()?,
            "--frames" => args.frames = Some(value("--frames")?.parse()?),
            "--start" => args.start = value("--start")?.parse()?,
            "--passes" => args.passes = value("--passes")?.parse()?,
            "--min-size" => {
                let size = value("--min-size")?.parse()?;
                args.quads.min_width = size;
                args.quads.min_height = size;
            }
            "--solid-max-side" => args.quads.solid_max_side = value("--solid-max-side")?.parse()?,
            "--hull-fallback-min-side" => {
                args.quads.dp_hull_fallback_min_side = value("--hull-fallback-min-side")?.parse()?
            }
            "--help" | "-h" => {
                println!("{USAGE}");
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument {other}\n{USAGE}").into()),
        }
    }
    if args.video.as_os_str().is_empty() || args.width == 0 || args.height == 0 {
        return Err(format!("--video, --width and --height are required\n{USAGE}").into());
    }
    if args.stride == 0 {
        args.stride = args.width;
    }
    if args.stride < args.width || args.passes == 0 {
        return Err("need stride >= width and --passes >= 1".into());
    }
    Ok(args)
}

/// One frame's stored input and its fastest pass.
struct Frame {
    index: usize,
    runs: CompactRunImage,
    quads_ns: u64,
    phases: eidos_contour::RunQuadsSubstageNs,
    components: usize,
    traced: usize,
    contours: usize,
    quads: usize,
}

fn fnv1a(hash: &mut u64, value: i32) {
    for byte in value.to_le_bytes() {
        *hash ^= u64::from(byte);
        *hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
}

fn percentile(sorted: &[f64], q: f64) -> f64 {
    sorted[((sorted.len() - 1) as f64 * q).round() as usize]
}

fn print_us(name: &str, values: impl Iterator<Item = f64>) {
    let mut values: Vec<f64> = values.collect();
    if values.is_empty() {
        return;
    }
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    values.sort_by(f64::total_cmp);
    println!(
        "  {name:<10} p50 {:8.1} p90 {:8.1} p99 {:8.1} max {:8.1} mean {:8.1} us",
        percentile(&values, 0.5),
        percentile(&values, 0.9),
        percentile(&values, 0.99),
        values[values.len() - 1],
        mean
    );
}

fn main() -> BoxResult<()> {
    let args = parse_args()?;
    let frame_bytes = args.stride * args.height;
    let resolution =
        Resolution::new(args.width as u32, args.height as u32).ok_or("invalid resolution")?;
    let format = MediaFormat::new(
        FourCc::GREY,
        resolution,
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    let layout = plane_layout_with_stride(resolution.width, resolution.height, args.stride);
    let layouts = layouts_from_slice(&[layout])?;
    let frame_pool: FramePool<()> =
        FramePool::host(2, BufferSize::new(frame_bytes.max(layout.len).max(1), 0))?;
    let mut mask_prep = ArucoMaskPrep::new(Default::default());
    let mut finder = CandidateQuadFinder::new(args.quads);
    let mut quads = ArucoQuads::default();

    let mut file = BufReader::with_capacity(frame_bytes * 2, fs::File::open(&args.video)?);
    let mut frames = Vec::new();
    let mut index = 0usize;
    loop {
        if args.frames.is_some_and(|limit| frames.len() >= limit) {
            break;
        }
        let mut frame =
            frame_pool.acquire(FrameEntry::new(index as u64, index as u64, format, layouts))?;
        let read_ok = {
            let mut planes = frame.write().ok_or("frame not writable")?;
            let plane = planes.plane(0).ok_or("missing plane 0")?;
            read_frame(&mut file, &mut plane.data[..frame_bytes])?
        };
        if !read_ok {
            break;
        }
        if index < args.start {
            index += 1;
            continue;
        }
        let level = eidos_frame::pyramid::box_downscale_luma(&frame, 1)?;
        let mut runs = CompactRunImage::default();
        mask_prep.apply_runs_into((&level).into(), &mut runs)?;
        frames.push(Frame {
            index,
            runs,
            quads_ns: u64::MAX,
            phases: Default::default(),
            components: 0,
            traced: 0,
            contours: 0,
            quads: 0,
        });
        index += 1;
    }
    if frames.is_empty() {
        return Err("no frames".into());
    }

    let mut checksum = 0xcbf2_9ce4_8422_2325u64;
    for pass in 0..args.passes {
        for frame in &mut frames {
            let t0 = Instant::now();
            let report = finder.apply_runs_into(&frame.runs, &mut quads)?;
            let ns = t0.elapsed().as_nanos() as u64;
            if ns < frame.quads_ns {
                frame.quads_ns = ns;
                frame.phases = report.substage_ns;
            }
            if pass == 0 {
                frame.components = report.component_count;
                frame.traced = report.traced_component_count;
                frame.contours = report.contour_count;
                frame.quads = quads.items.len();
                fnv1a(&mut checksum, frame.index as i32);
                for quad in &quads.items {
                    for corner in quad.corners {
                        fnv1a(&mut checksum, corner.x);
                        fnv1a(&mut checksum, corner.y);
                    }
                }
            }
        }
    }

    let total_quads: usize = frames.iter().map(|frame| frame.quads).sum();
    println!(
        "frames {} (from {}) passes {} quads {} checksum {checksum:016x}",
        frames.len(),
        args.start,
        args.passes,
        total_quads
    );
    println!("per-frame minimum over the passes:");
    print_us("quads", frames.iter().map(|f| f.quads_ns as f64 / 1e3));
    let phase = |f: &Frame, k: usize| {
        let p = f.phases;
        [
            p.join,
            p.bounds,
            p.paint,
            p.trace,
            p.douglas_peucker,
            p.hull_fallback,
            p.extract,
        ][k] as f64
            / 1e3
    };
    const PHASES: [&str; 7] = ["join", "bounds", "paint", "trace", "dp", "hull", "extract"];
    if eidos_aruco::STAGE_TIMING {
        for (k, name) in PHASES.iter().enumerate() {
            print_us(name, frames.iter().map(|f| phase(f, k)));
        }
    }
    let mut order: Vec<usize> = (0..frames.len()).collect();
    order.sort_by_key(|&k| frames[k].quads_ns);
    let tail = &order[order.len() - (frames.len() / 50).max(1)..];
    let mean = |value: &dyn Fn(&Frame) -> f64| {
        tail.iter().map(|&k| value(&frames[k])).sum::<f64>() / tail.len() as f64
    };
    let all_mean =
        |value: &dyn Fn(&Frame) -> f64| frames.iter().map(value).sum::<f64>() / frames.len() as f64;
    println!("slowest 2% ({} frames) against all, means:", tail.len());
    println!(
        "  quads us {:.1} / {:.1}  runs {:.0} / {:.0}  components {:.0} / {:.0}  traced {:.0} / {:.0}  contours {:.0} / {:.0}  quads {:.1} / {:.1}",
        mean(&|f| f.quads_ns as f64 / 1e3),
        all_mean(&|f| f.quads_ns as f64 / 1e3),
        mean(&|f| f.runs.runs().len() as f64),
        all_mean(&|f| f.runs.runs().len() as f64),
        mean(&|f| f.components as f64),
        all_mean(&|f| f.components as f64),
        mean(&|f| f.traced as f64),
        all_mean(&|f| f.traced as f64),
        mean(&|f| f.contours as f64),
        all_mean(&|f| f.contours as f64),
        mean(&|f| f.quads as f64),
        all_mean(&|f| f.quads as f64),
    );
    if eidos_aruco::STAGE_TIMING {
        let parts: Vec<String> = PHASES
            .iter()
            .enumerate()
            .map(|(k, name)| {
                format!(
                    "{name} {:.1} / {:.1}",
                    mean(&|f| phase(f, k)),
                    all_mean(&|f| phase(f, k))
                )
            })
            .collect();
        println!("  {}", parts.join("  "));
    }
    Ok(())
}

fn read_frame(file: &mut impl Read, buffer: &mut [u8]) -> BoxResult<bool> {
    let mut filled = 0;
    while filled < buffer.len() {
        match file.read(&mut buffer[filled..])? {
            0 if filled == 0 => return Ok(false),
            0 => return Err("truncated frame".into()),
            read => filled += read,
        }
    }
    Ok(true)
}
