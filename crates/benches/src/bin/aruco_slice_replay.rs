//! Replays recorded frames at a camera's readout pace and times the tracked
//! detector after each frame's last row: sliced (`TrackedTagDetector::begin_frame`,
//! `rows_ready` as each slice's rows land, then `finish`) against
//! whole-frame (`apply_into` once the last row lands). One thread; the
//! wait between slices spins, as a dedicated core would idle.
//!
//! ```text
//! aruco_slice_replay RAW WIDTH HEIGHT [--dict 16h5|36h11] [--frames N]
//!     [--readout-ms F] [--slices ROWS[:LEVEL][@MS],...] [--rounds N]
//! ```
//!
//! Each frame's rows land evenly over `--readout-ms` (7.6, 1280x800 at
//! 120 fps); the slices end at the `--slices` rows (400,688; the last
//! slice ends at the height) and the level's rows trail the frame's by
//! three rows. The level is the frame's 2x2 box average, made before
//! timing. A slice may give its level rows (`:LEVEL`) and its publish
//! time from the frame's start (`@MS`), as a camera that delivers slices
//! reports them, e.g. `--slices 552:274@6.15,800@7.02`; an entry at the
//! height times the whole frame's delivery. Reported per mode: the time
//! from the last row to the result (p50, p90, p99, max, ms), the
//! detector's busy time per frame, and the frames whose result came over
//! 0.5 ms after the last row. Both modes give the same detections
//! (checked).
use std::time::{Duration, Instant};

use eidos_aruco::{
    ArucoDictionaryKind, ArucoMaskPrepConfig, CandidateQuadFinderConfig, CornerRefiner,
    MarkerValidationConfig, MarkerValidator, QuadDecodePolicy, QuadDetectionDecoder,
    SUBPIXEL_QUAD_EDGE_OFFSET, dictionary,
};
use eidos_core::{
    BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FrameLease, FramePool, MediaFormat,
    Resolution, packed_layouts,
};
use eidos_detectors::aruco::{
    TrackedTagArgs, TrackedTagConfig, TrackedTagDetector, TrackedTagOutput, TrackedTagSlices,
    TrackedTagStages,
};

type BoxError = Box<dyn std::error::Error>;

fn lease(
    pixels: &[u8],
    width: usize,
    height: usize,
    pool: &FramePool,
) -> Result<FrameLease, BoxError> {
    let resolution = Resolution::new(width as u32, height as u32).ok_or("invalid size")?;
    let format = MediaFormat::new(
        FourCc::GREY,
        resolution,
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    let layouts = packed_layouts(FourCc::GREY, width as u32, height as u32, None, None)?;
    let mut frame = pool.acquire(FrameEntry::new(0, 0, format, layouts))?;
    {
        let mut planes = frame.write().ok_or("frame not writable")?;
        let plane = planes.plane(0).ok_or("missing plane 0")?;
        plane.data[..pixels.len()].copy_from_slice(pixels);
    }
    Ok(frame)
}

fn half(pixels: &[u8], width: usize, height: usize) -> Vec<u8> {
    let (w, h) = (width / 2, height / 2);
    let mut out = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            let at = |dx: usize, dy: usize| u32::from(pixels[(2 * y + dy) * width + 2 * x + dx]);
            out[y * w + x] = ((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1) + 2) / 4) as u8;
        }
    }
    out
}

fn detector(kind: ArucoDictionaryKind) -> TrackedTagDetector {
    let dict = dictionary(kind);
    TrackedTagDetector::new(
        TrackedTagStages {
            mask: ArucoMaskPrepConfig::default(),
            quads: CandidateQuadFinderConfig::default(),
            decoder: QuadDetectionDecoder::new_with_policy(
                dict,
                dict.max_correction_bits,
                QuadDecodePolicy::ADAPTIVE,
            ),
            validator: MarkerValidator::new(dict, MarkerValidationConfig::DEFAULT),
            refiner: CornerRefiner::default(),
            edge_offset: SUBPIXEL_QUAD_EDGE_OFFSET,
        },
        TrackedTagConfig::DEFAULT,
    )
}

fn spin_until(at: Instant) {
    while Instant::now() < at {
        core::hint::spin_loop();
    }
}

struct Times {
    after_last: Vec<f64>,
    busy: Vec<f64>,
    full: Vec<bool>,
}

fn report(label: &str, times: &mut Times) {
    let over = times.after_last.iter().filter(|&&t| t > 0.5).count();
    let mut sorted = times.after_last.clone();
    sorted.sort_by(f64::total_cmp);
    let p = |q: f64| sorted[((sorted.len() - 1) as f64 * q).round() as usize];
    let mut busy = times.busy.clone();
    busy.sort_by(f64::total_cmp);
    let split = |full: bool| {
        let mut v: Vec<f64> = times
            .after_last
            .iter()
            .zip(&times.full)
            .filter(|&(_, &f)| f == full)
            .map(|(&t, _)| t)
            .collect();
        v.sort_by(f64::total_cmp);
        if v.is_empty() {
            (0.0, 0.0)
        } else {
            (v[v.len() / 2], v[v.len() - 1])
        }
    };
    let ((full_p50, full_max), (tracked_p50, tracked_max)) = (split(true), split(false));
    println!(
        "  {label:<7} after last row p50 {:.3} p90 {:.3} p99 {:.3} max {:.3} ms | full p50 {:.3} max {:.3} | tracked p50 {:.3} max {:.3} | busy p50 {:.3} ms | >0.5 ms {over}/{}",
        p(0.5),
        p(0.9),
        p(0.99),
        sorted[sorted.len() - 1],
        full_p50,
        full_max,
        tracked_p50,
        tracked_max,
        busy[busy.len() / 2],
        sorted.len()
    );
}

fn main() -> Result<(), BoxError> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 3 {
        return Err("usage: aruco_slice_replay RAW WIDTH HEIGHT [--dict 16h5|36h11] [--frames N] [--readout-ms F] [--slices R1,R2] [--rounds N]".into());
    }
    let (width, height) = (args[1].parse::<usize>()?, args[2].parse::<usize>()?);
    let (mut kind, mut max_frames, mut readout_ms, mut rounds) =
        (ArucoDictionaryKind::AprilTag36h11, 200usize, 7.6f64, 1usize);
    // Slices as (frame rows, level rows if given, publish time in ms if
    // given): `--slices 552:274@6.0,800@6.92`.
    let mut slice_ends: Vec<(usize, Option<usize>, Option<f64>)> =
        vec![(400, None, None), (688, None, None)];
    let mut rest = args[3..].iter();
    while let Some(flag) = rest.next() {
        let value = rest.next().ok_or("missing value")?;
        match flag.as_str() {
            "--dict" => {
                kind = match value.as_str() {
                    "16h5" => ArucoDictionaryKind::AprilTag16h5,
                    "36h11" => ArucoDictionaryKind::AprilTag36h11,
                    _ => return Err("--dict takes 16h5 or 36h11".into()),
                }
            }
            "--frames" => max_frames = value.parse()?,
            "--readout-ms" => readout_ms = value.parse()?,
            "--rounds" => rounds = value.parse()?,
            "--slices" => {
                slice_ends = value
                    .split(',')
                    .map(|entry| -> Result<_, BoxError> {
                        let (rows, at) = match entry.split_once('@') {
                            Some((rows, at)) => (rows, Some(at.parse::<f64>()?)),
                            None => (entry, None),
                        };
                        let (rows, level) = match rows.split_once(':') {
                            Some((rows, level)) => (rows, Some(level.parse::<usize>()?)),
                            None => (rows, None),
                        };
                        Ok((rows.parse::<usize>()?, level, at))
                    })
                    .collect::<Result<_, _>>()?
            }
            other => return Err(format!("unknown argument {other}").into()),
        }
    }
    let bytes = std::fs::read(&args[0])?;
    let frames_n = (bytes.len() / (width * height)).min(max_frames);
    let pool: FramePool<()> = FramePool::host(
        2 * frames_n + 2,
        BufferSize::new((width * height).max(1), 0),
    )?;
    let mut frames = Vec::with_capacity(frames_n);
    for index in 0..frames_n {
        let pixels = &bytes[index * width * height..(index + 1) * width * height];
        let level = half(pixels, width, height);
        frames.push((
            lease(pixels, width, height, &pool)?,
            lease(&level, width / 2, height / 2, &pool)?,
        ));
    }
    drop(bytes);
    let (level_height, row_time) = (height / 2, readout_ms * 1e-3 / height as f64);
    let level_rows = |rows: usize| {
        if rows >= height {
            level_height
        } else {
            (rows.saturating_sub(6) / 2 / 2 * 2).min(level_height)
        }
    };
    println!(
        "{width}x{height}, {frames_n} frames x {rounds}, readout {readout_ms} ms, slices (rows, level rows, ms) {slice_ends:?}"
    );
    let mut sliced_out = TrackedTagOutput::default();
    let mut whole_out = TrackedTagOutput::default();
    let mut mismatches = 0usize;
    for round in 0..rounds {
        let mut sliced = detector(kind);
        let mut whole = detector(kind);
        let mut slices = TrackedTagSlices::default();
        let (mut s_times, mut w_times) = (
            Times {
                after_last: Vec::new(),
                busy: Vec::new(),
                full: Vec::new(),
            },
            Times {
                after_last: Vec::new(),
                busy: Vec::new(),
                full: Vec::new(),
            },
        );
        for (frame, level) in &frames {
            let args = TrackedTagArgs {
                frame: frame.into(),
                level: level.into(),
            };
            // Sliced: each slice's work starts when its last row lands.
            let start = Instant::now() + Duration::from_micros(200);
            let lands = |rows: usize| start + Duration::from_secs_f64(rows as f64 * row_time);
            spin_until(start);
            let mut busy = Duration::ZERO;
            let t = Instant::now();
            sliced.begin_frame(args, &mut slices)?;
            busy += t.elapsed();
            let at = |rows: usize, ms: Option<f64>| match ms {
                Some(ms) => start + Duration::from_secs_f64(ms * 1e-3),
                None => lands(rows),
            };
            for &(end, level, ms) in slice_ends.iter().filter(|&&(end, _, _)| end < height) {
                spin_until(at(end, ms));
                let t = Instant::now();
                let level = level.unwrap_or_else(|| level_rows(end));
                sliced.rows_ready(args, end, level, &mut slices)?;
                busy += t.elapsed();
            }
            // The whole frame lands at its own publish time when given.
            let last_ms = slice_ends
                .iter()
                .find(|&&(end, _, _)| end >= height)
                .and_then(|&(_, _, ms)| ms);
            let last = at(height, last_ms);
            spin_until(last);
            let t = Instant::now();
            let sliced_report = sliced.finish(args, &mut slices, &mut sliced_out)?;
            let done = Instant::now();
            busy += done - t;
            s_times.after_last.push((done - last).as_secs_f64() * 1e3);
            s_times.busy.push(busy.as_secs_f64() * 1e3);
            s_times.full.push(sliced_report.plan.full_search.is_some());
            if std::env::var_os("SLICE_REPLAY_SLOW").is_some()
                && (done - last).as_secs_f64() > 0.4e-3
            {
                eprintln!(
                    "slow frame: {:.3} ms after last row, plan {:?}, tracked {} recovery {} coarse {} band {:?} fine px {} level px {}",
                    (done - last).as_secs_f64() * 1e3,
                    sliced_report.plan.full_search,
                    sliced_report.tracked_pass,
                    sliced_report.recovery_pass,
                    sliced_report.coarse_pixels,
                    sliced_report.fine_band,
                    sliced_report.fine_pixels,
                    sliced_report.level_pixels
                );
            }
            // Whole-frame: all of it after the last row.
            let t = Instant::now();
            let whole_report = whole.apply_into(args, &mut whole_out)?;
            let elapsed = t.elapsed().as_secs_f64() * 1e3;
            w_times.after_last.push(elapsed);
            w_times.busy.push(elapsed);
            w_times.full.push(whole_report.plan.full_search.is_some());
            if whole_report != sliced_report || whole_out != sliced_out {
                mismatches += 1;
            }
        }
        println!("round {round}:");
        report("whole", &mut w_times);
        report("sliced", &mut s_times);
    }
    if mismatches > 0 {
        return Err(format!("{mismatches} frames differ between the modes").into());
    }
    println!("detections identical");
    Ok(())
}
