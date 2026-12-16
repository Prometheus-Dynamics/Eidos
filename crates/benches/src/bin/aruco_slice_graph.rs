//! Replays recorded frames as sliced frames (`FrameLease::progress`, rows
//! landing at a camera's readout pace with the half-size level as a
//! companion that fills with them) into the tracked detector group, and
//! times the graph after the frame's last row: from the frame's
//! completion to the tick's outputs taken. Then the same frames complete,
//! timing the whole tick (push, tick, take).
//!
//! ```text
//! aruco_slice_graph RAW WIDTH HEIGHT [--dict 16h5|36h11] [--frames N]
//!     [--readout-ms F] [--slices ROWS[@MS],...]
//!     [--track-every N] [--cpu N] [--writer-cpu N]
//! ```
//!
//! The graph is `tracked_detector_graph`: the tracked group
//! (`eidos:detectors.*_tracked`). Each frame's rows land evenly
//! over `--readout-ms` (7.6, 1280x800 at 120 fps); the slices end at the
//! `--slices` rows (400,688; the last ends at the height) and the level's
//! rows trail the frame's by three rows. A slice may give its publish time
//! from the frame's start (`@MS`), as a camera service that delivers slices
//! reports them, e.g. `--slices 552@6.10,800@7.02`; an entry at the height
//! times the frame's completion. The graph is handed the frame once
//! its first slice has landed, as an engine hands sliced frames out. A
//! writer thread publishes the slices (pinned to `--writer-cpu`, spinning
//! between them, as a camera's would run apart from the detector); the
//! graph runs on the main thread (pinned to `--cpu`).
//!
//! Reported: the time after the last row (p50, p90, p99, max,
//! ms), the complete frames' tick (push, tick, take; same percentiles),
//! and the graph thread's cycles and instructions per frame, sliced and
//! complete (hardware counters of that thread, kernel included, so a wait
//! for the next row counts only what it spins; `n/a` where the kernel
//! offers no counters). The sliced frames' detections are checked equal
//! to the complete frames'; any difference fails the run.
#![allow(unsafe_code)]

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use daedalus::prelude::{Config, LoadOptions, LoadedHost, Registry, plan};
use daedalus_cpu::CpuBackend;
use eidos_core::{
    BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FrameLease, FramePool, MediaFormat,
    Resolution, packed_layouts,
};
use eidos_daedalus::aruco::Dictionary;
use eidos_daedalus::templates::{TrackedDetectorTemplate, ports, tracked_detector_graph};
use eidos_daedalus::types::{Detections, RefinedCorners};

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

/// Slice publication progress shared between the writer thread and the graph
/// thread (Styx `next` frames are complete on acquisition, so this tracks the
/// simulated readout pacing).
struct SliceProgress {
    rows: [AtomicU32; 2],
}

impl SliceProgress {
    fn new(initial: [u32; 2]) -> Self {
        Self {
            rows: [AtomicU32::new(initial[0]), AtomicU32::new(initial[1])],
        }
    }

    fn publish(&self, rows: [u32; 2]) {
        self.rows[0].store(rows[0], Ordering::Release);
        self.rows[1].store(rows[1], Ordering::Release);
    }

    fn complete(&self, rows: [u32; 2]) {
        self.publish(rows);
    }

    fn rows(&self, output: usize) -> u32 {
        self.rows[output].load(Ordering::Acquire)
    }
}

/// Pins the calling thread to `cpu`.
fn pin(cpu: Option<usize>) -> Result<(), BoxError> {
    let Some(cpu) = cpu else { return Ok(()) };
    // SAFETY: a zeroed cpu_set_t is a valid empty set; the call reads it.
    unsafe {
        let mut set: libc::cpu_set_t = core::mem::zeroed();
        libc::CPU_SET(cpu, &mut set);
        if libc::sched_setaffinity(0, size_of::<libc::cpu_set_t>(), &set) != 0 {
            return Err(format!("could not pin to cpu {cpu}").into());
        }
    }
    Ok(())
}

/// A hardware counter of the calling thread (`perf_event_open`), counting
/// from its creation; `None` where the kernel refuses it.
struct Counter(Option<i32>);

impl Counter {
    /// `config`: 0 CPU cycles, 1 instructions (`PERF_TYPE_HARDWARE`).
    fn new(config: u64) -> Self {
        // A `perf_event_attr` of the first published size (64 bytes): type
        // hardware (0) with its size in the first word, `config` in the
        // second, all flags off (enabled, kernel counted).
        let mut attr = [0u64; 8];
        attr[0] = 64u64 << 32;
        attr[1] = config;
        // SAFETY: `attr` outlives the call, which only reads it; the other
        // arguments select the calling thread on any CPU, no group, no flags.
        let fd = unsafe {
            libc::syscall(
                libc::SYS_perf_event_open,
                attr.as_ptr(),
                0 as libc::pid_t,
                -1 as libc::c_int,
                -1 as libc::c_int,
                0 as libc::c_ulong,
            )
        };
        Self((fd >= 0).then_some(fd as i32))
    }

    fn read(&self) -> u64 {
        let Some(fd) = self.0 else { return 0 };
        let mut value = 0u64;
        // SAFETY: `value` is 8 writable bytes, the size the counter reports.
        unsafe { libc::read(fd, (&raw mut value).cast(), 8) };
        value
    }
}

/// The median of the per-frame `cycles` and `instructions`.
fn counts(label: &str, what: &str, cycles: &[u64], instructions: &[u64], open: bool) {
    if !open {
        println!("  {label:<6} {what:<15} cycles n/a");
        return;
    }
    let median = |values: &[u64]| {
        let mut sorted = values.to_vec();
        sorted.sort_unstable();
        sorted[sorted.len() / 2]
    };
    let mean = |values: &[u64]| values.iter().sum::<u64>() as f64 / values.len() as f64;
    println!(
        "  {label:<6} {what:<15} cycles median {:.3} M mean {:.3} M, instructions mean {:.3} M, IPC {:.3}",
        median(cycles) as f64 * 1e-6,
        mean(cycles) * 1e-6,
        mean(instructions) * 1e-6,
        mean(instructions) / mean(cycles).max(1.0)
    );
}

fn spin_until(at: Instant) {
    while Instant::now() < at {
        core::hint::spin_loop();
    }
}

/// One frame for the writer: its progress, the rows of each slice and when
/// each lands.
struct Job {
    progress: Arc<SliceProgress>,
    slices: Vec<([u32; 2], Instant)>,
    complete: [u32; 2],
    complete_at: Instant,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Output {
    detections: Vec<eidos_aruco::ArucoDetection2d>,
    refined: Vec<eidos_aruco::RefinedQuad>,
}

fn take(host: &mut LoadedHost) -> Result<Output, BoxError> {
    let mut output = Output::default();
    if let Some(detections) = host
        .host()
        .take::<Detections>(ports::DETECTIONS)
        .map_err(|e| format!("{e:?}"))?
    {
        output.detections = detections.detections.items;
    }
    if let Some(refined) = host
        .host()
        .take::<RefinedCorners>(ports::REFINED_CORNERS)
        .map_err(|e| format!("{e:?}"))?
    {
        output.refined = refined.corners.items;
    }
    let _ = host
        .host()
        .take_value(ports::REJECTED)
        .map_err(|e| format!("{e:?}"))?;
    Ok(output)
}

fn percentiles(label: &str, what: &str, values: &[f64]) {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let p = |q: f64| sorted[((sorted.len() - 1) as f64 * q).round() as usize];
    println!(
        "  {label:<6} {what:<15} p50 {:.3} p90 {:.3} p99 {:.3} max {:.3} ms ({} frames)",
        p(0.5),
        p(0.9),
        p(0.99),
        sorted[sorted.len() - 1],
        sorted.len()
    );
}

fn main() -> Result<(), BoxError> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 3 {
        return Err("usage: aruco_slice_graph RAW WIDTH HEIGHT [--dict 16h5|36h11] [--frames N] [--readout-ms F] [--slices R1,R2] [--track-every N] [--cpu N] [--writer-cpu N]".into());
    }
    let (width, height) = (args[1].parse::<usize>()?, args[2].parse::<usize>()?);
    let (mut dictionary, mut max_frames, mut readout_ms) =
        (Dictionary::AprilTag36h11, 700usize, 7.6f64);
    let (mut track_every, mut cpu, mut writer_cpu) = (8u32, None, None);
    let mut ends: Vec<(usize, Option<f64>)> = vec![(400, None), (688, None)];
    let mut rest = args[3..].iter();
    while let Some(flag) = rest.next() {
        let value = rest.next().ok_or("missing value")?;
        match flag.as_str() {
            "--dict" => {
                dictionary = match value.as_str() {
                    "16h5" => Dictionary::AprilTag16h5,
                    "36h11" => Dictionary::AprilTag36h11,
                    _ => return Err("--dict takes 16h5 or 36h11".into()),
                }
            }
            "--frames" => max_frames = value.parse()?,
            "--readout-ms" => readout_ms = value.parse()?,
            "--track-every" => track_every = value.parse()?,
            "--cpu" => cpu = Some(value.parse()?),
            "--writer-cpu" => writer_cpu = Some(value.parse()?),
            "--slices" => {
                ends = value
                    .split(',')
                    .map(|entry| -> Result<_, BoxError> {
                        Ok(match entry.split_once('@') {
                            Some((rows, ms)) => (rows.parse()?, Some(ms.parse::<f64>()?)),
                            None => (entry.parse()?, None),
                        })
                    })
                    .collect::<Result<_, _>>()?
            }
            other => return Err(format!("unknown argument {other}").into()),
        }
    }
    pin(cpu)?;
    let bytes = std::fs::read(&args[0])?;
    let frames_n = (bytes.len() / (width * height)).min(max_frames);
    let pool: FramePool<()> = FramePool::host(
        (frames_n + 2).max(1),
        BufferSize::new((width * height).max(1), 0),
    )?;
    let mut frames = Vec::with_capacity(frames_n);
    for index in 0..frames_n {
        let pixels = &bytes[index * width * height..(index + 1) * width * height];
        let frame = lease(pixels, width, height, &pool)?;
        frames.push(Arc::new(frame));
    }
    drop(bytes);
    let level_height = height / 2;
    let level_rows = |rows: usize| {
        if rows >= height {
            level_height
        } else {
            (rows.saturating_sub(6) / 2 / 2 * 2).min(level_height)
        }
    };
    let row_time = readout_ms * 1e-3 / height as f64;
    let last_ms = ends
        .iter()
        .find(|&&(end, _)| end >= height)
        .and_then(|&(_, ms)| ms);
    ends.retain(|&(end, _)| end < height);
    ends.push((height, last_ms));
    let at = |start: Instant, (rows, ms): (usize, Option<f64>)| match ms {
        Some(ms) => start + Duration::from_secs_f64(ms * 1e-3),
        None => start + Duration::from_secs_f64(rows as f64 * row_time),
    };
    println!(
        "{width}x{height}, {frames_n} frames, readout {readout_ms} ms, slices end at {ends:?}, full search every {track_every}"
    );

    // The writer: publishes each job's slices at their times, then
    // completes the frame and reports when (ns since `base`).
    let base = Instant::now();
    let completed = Arc::new(AtomicU64::new(0));
    let (jobs, inbox) = mpsc::channel::<Job>();
    let (done_tx, done_rx) = mpsc::channel::<()>();
    let writer = {
        let completed = Arc::clone(&completed);
        std::thread::spawn(move || -> Result<(), String> {
            pin(writer_cpu).map_err(|error| error.to_string())?;
            for job in inbox {
                for (rows, at) in &job.slices {
                    spin_until(*at);
                    job.progress.publish(*rows);
                }
                spin_until(job.complete_at);
                job.progress.complete(job.complete);
                completed.store(base.elapsed().as_nanos() as u64, Ordering::Release);
                let _ = done_tx.send(());
            }
            Ok(())
        })
    };

    let mut registry = Registry::new();
    eidos_daedalus::register(&mut registry)?;
    let compile = || -> Result<LoadedHost, BoxError> {
        let template = TrackedDetectorTemplate::new(dictionary, track_every);
        let graph = tracked_detector_graph(&template)?;
        let planned = plan(&graph, &registry, &[&CpuBackend], &Config::default())
            .map_err(|e| format!("{e:?}"))?;
        LoadedHost::load(planned, LoadOptions::default()).map_err(|e| format!("{e:?}").into())
    };
    let cycles = Counter::new(0);
    let instructions = Counter::new(1);
    let counted = cycles.0.is_some() && instructions.0.is_some();
    let mut mismatches = 0usize;
    {
        let label = "group";
        // Complete frames: the whole tick.
        let mut host = compile()?;
        let mut ticks = Vec::with_capacity(frames_n);
        let mut outputs = Vec::with_capacity(frames_n);
        let (mut whole_cycles, mut whole_instructions) = (Vec::new(), Vec::new());
        for frame in &frames {
            let (cycles_before, instructions_before) = (cycles.read(), instructions.read());
            let start = Instant::now();
            host.host()
                .feed_foreign(
                    ports::FRAME,
                    eidos_daedalus::frames::styx_frame(frame.share())
                        .expect("frame value")
                        .into_handle(),
                )
                .map_err(|e| format!("{e:?}"))?;
            let _report = host.step().map_err(|e| format!("{e:?}"))?;
            if let Some(fault) = host.fault_reports().next() {
                return Err(format!("node {:?} failed: {}", fault.node(), fault.reason()).into());
            }
            let output = take(&mut host)?;
            ticks.push(start.elapsed().as_secs_f64() * 1e3);
            whole_cycles.push(cycles.read() - cycles_before);
            whole_instructions.push(instructions.read() - instructions_before);
            outputs.push(output);
        }
        // Sliced frames, on a fresh graph (same tracks from the start).
        let mut host = compile()?;
        let mut after_last = Vec::with_capacity(frames_n);
        let (mut sliced_cycles, mut sliced_instructions) = (Vec::new(), Vec::new());
        for (index, frame) in frames.iter().enumerate() {
            let progress = Arc::new(SliceProgress::new([0, 0]));
            let start = Instant::now() + Duration::from_micros(300);
            let slices = ends[..ends.len() - 1]
                .iter()
                .map(|&end| ([end.0 as u32, level_rows(end.0) as u32], at(start, end)))
                .collect::<Vec<_>>();
            let first_at = slices.first().map(|slice| slice.1);
            let last_at = at(start, ends[ends.len() - 1]);
            jobs.send(Job {
                progress: Arc::clone(&progress),
                slices,
                complete: [height as u32, level_height as u32],
                complete_at: last_at,
            })?;
            // Handed out once the first slice has landed.
            if let Some(first_at) = first_at {
                while Instant::now() < first_at || progress.rows(0) == 0 {
                    core::hint::spin_loop();
                }
            }
            let (cycles_before, instructions_before) = (cycles.read(), instructions.read());
            host.host()
                .feed_foreign(
                    ports::FRAME,
                    eidos_daedalus::frames::styx_frame(frame.share())
                        .expect("frame value")
                        .into_handle(),
                )
                .map_err(|e| format!("{e:?}"))?;
            let _report = host.step().map_err(|e| format!("{e:?}"))?;
            if let Some(fault) = host.fault_reports().next() {
                return Err(format!("node {:?} failed: {}", fault.node(), fault.reason()).into());
            }
            let output = take(&mut host)?;
            let end = base.elapsed().as_nanos() as u64;
            sliced_cycles.push(cycles.read() - cycles_before);
            sliced_instructions.push(instructions.read() - instructions_before);
            done_rx.recv()?;
            let completed_at = completed.load(Ordering::Acquire);
            after_last.push(end.saturating_sub(completed_at) as f64 * 1e-6);
            if output != outputs[index] {
                mismatches += 1;
            }
            // Wait out the rest of the frame interval so the next frame
            // starts from an idle writer.
            spin_until(last_at + Duration::from_micros(200));
        }
        println!("{label}:");
        percentiles(label, "after last row", &after_last);
        percentiles(label, "tick (complete)", &ticks);
        counts(
            label,
            "complete",
            &whole_cycles,
            &whole_instructions,
            counted,
        );
        counts(
            label,
            "sliced",
            &sliced_cycles,
            &sliced_instructions,
            counted,
        );
    }
    drop(jobs);
    writer.join().map_err(|_| "writer panicked")??;
    if mismatches > 0 {
        return Err(format!("{mismatches} frames differ (sliced vs complete)").into());
    }
    println!("detections identical");
    Ok(())
}
