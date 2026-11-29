//! Checks that the sliced mask and quad passes
//! (`ArucoMaskPrep::advance_runs_slices`, `CandidateQuadFinder::advance_runs_slices`
//! and `finish_runs_slices`) give the whole-frame runs and quads exactly on
//! recorded frames: every frame and its 2x2 box-averaged half level, cut
//! into three camera-like slices, 16-row slices, and on every 25th frame
//! one row at a time.
//!
//! With `--detector 16h5|36h11` it checks the tracked detector instead:
//! `TrackedTagDetector::begin_frame`, `rows_ready` and `finish` against
//! `apply_into`, frame by frame on detectors running side by side (each
//! still is a stream of its own), with the level's rows trailing the
//! frame's as a camera's ISP level does.
//!
//! ```text
//! aruco_slice_check [--detector DICT] (RAW WIDTH HEIGHT | STILL.pgm)... [--frames N]
//! ```
//!
//! Prints the frames, slicings and quads checked per input, and every
//! mismatch; exits non-zero on any.
use eidos_aruco::{
    ArucoDictionaryKind, CornerRefiner, MarkerValidationConfig, MarkerValidator, QuadDecodePolicy,
    QuadDetectionDecoder, SUBPIXEL_QUAD_EDGE_OFFSET, dictionary,
};
use eidos_aruco::{
    ArucoMaskPrep, ArucoMaskPrepConfig, ArucoQuads, CandidateQuadFinder, CandidateQuadFinderConfig,
    CompactRunImage, CompactRunSlices, RunQuadSlices,
};
use eidos_core::{
    BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FrameLease, FrameLeaseCompat as _,
    FramePool, MediaFormat, Resolution, packed_layouts,
};
use eidos_detectors::aruco::{
    TrackedTagArgs, TrackedTagConfig, TrackedTagDetector, TrackedTagOutput, TrackedTagSlices,
    TrackedTagStages,
};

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

/// Level rows final once frame rows `0..frame_rows` are: a 2:1 level two
/// rows behind (three frame rows of filter support), rounded down to even.
fn level_rows_for(frame_rows: usize, frame_height: usize, level_height: usize) -> usize {
    if frame_rows >= frame_height {
        return level_height;
    }
    (frame_rows.saturating_sub(6) / 2 / 2 * 2).min(level_height)
}

/// Overwrites every pixel of `frame` with a pattern unlike any image.
fn garble(frame: &mut FrameLease) {
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            for (x, value) in row.data().iter_mut().enumerate() {
                *value = ((x * 37 + y * 101) % 251) as u8;
            }
        });
}

/// Copies rows `rows` of `from` into `to` (same size).
fn copy_rows(from: &FrameLease, to: &mut FrameLease, rows: core::ops::Range<usize>) {
    if rows.is_empty() {
        return;
    }
    let source = from.visible_rows(0).expect("rows");
    let mut lines: Vec<Vec<u8>> = Vec::with_capacity(rows.len());
    for y in rows.clone() {
        lines.push(source.row(y).expect("row").data().to_vec());
    }
    to.visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            if rows.contains(&y) {
                let line = &lines[y - rows.start];
                let data = row.data();
                let len = data.len().min(line.len());
                data[..len].copy_from_slice(&line[..len]);
            }
        });
}

/// A whole-frame detector and sliced ones in lockstep.
struct DetectorCheck {
    whole: TrackedTagDetector,
    sliced: Vec<(TrackedTagDetector, &'static str)>,
    slices: TrackedTagSlices,
    expected: TrackedTagOutput,
    out: TrackedTagOutput,
}

impl DetectorCheck {
    fn new(kind: ArucoDictionaryKind) -> Self {
        Self {
            whole: detector(kind),
            sliced: vec![(detector(kind), "camera"), (detector(kind), "16-row")],
            slices: TrackedTagSlices::default(),
            expected: TrackedTagOutput::default(),
            out: TrackedTagOutput::default(),
        }
    }

    fn reset(&mut self) {
        self.whole.reset();
        for (detector, _) in &mut self.sliced {
            detector.reset();
        }
    }

    /// Returns (detections, mismatches) of one frame. The sliced detectors
    /// read `filling` and `filling_level`, which start as garbage and get
    /// the frame's rows slice by slice, so a read past the ready rows shows.
    fn check(
        &mut self,
        frame: &FrameLease,
        level: &FrameLease,
        filling: &mut FrameLease,
        filling_level: &mut FrameLease,
        label: &str,
    ) -> Result<(usize, usize), BoxError> {
        let args = TrackedTagArgs {
            frame: frame.into(),
            level: level.into(),
        };
        let report = self.whole.apply_into(args, &mut self.expected)?;
        let (height, level_height) = (
            frame.descriptor().height as usize,
            level.descriptor().height as usize,
        );
        let mut mismatches = 0;
        for (detector, name) in &mut self.sliced {
            let marks: Vec<usize> = if *name == "camera" {
                vec![height / 2, height * 86 / 100, height]
            } else {
                (1..=height.div_ceil(16))
                    .map(|k| (k * 16).min(height))
                    .collect()
            };
            garble(filling);
            garble(filling_level);
            detector.begin_frame(
                TrackedTagArgs {
                    frame: (&*filling).into(),
                    level: (&*filling_level).into(),
                },
                &mut self.slices,
            )?;
            let (mut copied, mut copied_level) = (0, 0);
            for &mark in &marks[..marks.len() - 1] {
                let level_mark = level_rows_for(mark, height, level_height);
                copy_rows(frame, filling, copied..mark);
                copy_rows(level, filling_level, copied_level..level_mark);
                (copied, copied_level) = (mark, level_mark);
                detector.rows_ready(
                    TrackedTagArgs {
                        frame: (&*filling).into(),
                        level: (&*filling_level).into(),
                    },
                    mark,
                    level_mark,
                    &mut self.slices,
                )?;
            }
            copy_rows(frame, filling, copied..height);
            copy_rows(level, filling_level, copied_level..level_height);
            let sliced_report = detector.finish(
                TrackedTagArgs {
                    frame: (&*filling).into(),
                    level: (&*filling_level).into(),
                },
                &mut self.slices,
                &mut self.out,
            )?;
            if sliced_report != report || self.out != self.expected {
                mismatches += 1;
                println!(
                    "MISMATCH {label} {name}: detections {} vs {}, report equal {}",
                    self.out.validated.kept.items.len(),
                    self.expected.validated.kept.items.len(),
                    sliced_report == report
                );
            }
        }
        Ok((self.expected.validated.kept.items.len(), mismatches))
    }
}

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

fn half(pixels: &[u8], width: usize, height: usize) -> (Vec<u8>, usize, usize) {
    let (w, h) = (width / 2, height / 2);
    let mut out = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            let at = |dx: usize, dy: usize| u32::from(pixels[(2 * y + dy) * width + 2 * x + dx]);
            out[y * w + x] = ((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1) + 2) / 4) as u8;
        }
    }
    (out, w, h)
}

struct Checker {
    prep: ArucoMaskPrep,
    finder: CandidateQuadFinder,
    mask_slices: CompactRunSlices,
    quad_slices: RunQuadSlices,
    runs: CompactRunImage,
    quads: ArucoQuads,
    expected_runs: CompactRunImage,
    expected_quads: ArucoQuads,
}

impl Checker {
    /// Checks `src` under each plan; returns (slicings, quads, mismatches).
    fn check(
        &mut self,
        src: &FrameLease,
        plans: &[Vec<usize>],
        label: &str,
    ) -> Result<(usize, usize, usize), BoxError> {
        self.prep
            .apply_runs_into(src.into(), &mut self.expected_runs)?;
        self.finder
            .apply_runs_into(&self.expected_runs, &mut self.expected_quads)?;
        let mut mismatches = 0;
        for plan in plans {
            self.prep
                .begin_runs_slices(src.into(), &mut self.runs, &mut self.mask_slices)?;
            self.finder.begin_runs_slices(&mut self.quad_slices);
            for &mark in plan {
                let done = self.prep.advance_runs_slices(
                    src.into(),
                    mark,
                    &mut self.runs,
                    &mut self.mask_slices,
                )?;
                self.finder
                    .advance_runs_slices(&self.runs, done, &mut self.quad_slices)?;
            }
            self.finder
                .finish_runs_slices(&self.runs, &mut self.quad_slices, &mut self.quads)?;
            let same = self.mask_slices.is_finished()
                && self.runs.row_offsets() == self.expected_runs.row_offsets()
                && self.runs.runs() == self.expected_runs.runs()
                && self.quads.items == self.expected_quads.items;
            if !same {
                mismatches += 1;
                println!(
                    "MISMATCH {label} plan {:?}: runs {} vs {}, quads {} vs {}",
                    &plan[..plan.len().min(6)],
                    self.runs.runs().len(),
                    self.expected_runs.runs().len(),
                    self.quads.items.len(),
                    self.expected_quads.items.len()
                );
            }
        }
        Ok((
            plans.len(),
            self.expected_quads.items.len() * plans.len(),
            mismatches,
        ))
    }
}

fn plans(height: usize, every_row: bool) -> Vec<Vec<usize>> {
    let mut plans = vec![
        // Three camera-like slices (0..400, 400..688, 688..800 of 800 rows).
        vec![height / 2, height * 86 / 100, height],
        (1..=height.div_ceil(16))
            .map(|k| (k * 16).min(height))
            .collect(),
    ];
    if every_row {
        plans.push((1..=height).collect());
    }
    plans
}

fn main() -> Result<(), BoxError> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut inputs: Vec<(String, usize, usize)> = Vec::new();
    let mut max_frames = usize::MAX;
    let mut detector_kind = None;
    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        if arg == "--detector" {
            detector_kind = Some(match args.get(index + 1).map(String::as_str) {
                Some("16h5") => ArucoDictionaryKind::AprilTag16h5,
                Some("36h11") => ArucoDictionaryKind::AprilTag36h11,
                _ => return Err("--detector takes 16h5 or 36h11".into()),
            });
            index += 2;
        } else if arg == "--frames" {
            max_frames = args.get(index + 1).ok_or("missing value")?.parse()?;
            index += 2;
        } else if arg.ends_with(".pgm") {
            inputs.push((arg.clone(), 0, 0));
            index += 1;
        } else {
            let width = args.get(index + 1).ok_or("missing width")?.parse()?;
            let height = args.get(index + 2).ok_or("missing height")?.parse()?;
            inputs.push((arg.clone(), width, height));
            index += 3;
        }
    }
    if inputs.is_empty() {
        return Err(
            "usage: aruco_slice_check (RAW WIDTH HEIGHT | STILL.pgm)... [--frames N]".into(),
        );
    }
    let mut checker = Checker {
        prep: ArucoMaskPrep::new(ArucoMaskPrepConfig::default()),
        finder: CandidateQuadFinder::new(CandidateQuadFinderConfig::default()),
        mask_slices: CompactRunSlices::default(),
        quad_slices: RunQuadSlices::default(),
        runs: CompactRunImage::default(),
        quads: ArucoQuads::default(),
        expected_runs: CompactRunImage::default(),
        expected_quads: ArucoQuads::default(),
    };
    let pool: FramePool<()> = FramePool::host(8, BufferSize::new(4096 * 4096, 0))?;
    let mut total_mismatches = 0;
    for (path, width, height) in inputs {
        let bytes = std::fs::read(&path)?;
        let (data, width, height, frames) = if path.ends_with(".pgm") {
            // Binary PGM: "P5", width, height, maxval, one whitespace byte.
            let mut fields = Vec::new();
            let mut at = 0;
            while fields.len() < 4 {
                while bytes[at].is_ascii_whitespace() {
                    at += 1;
                }
                let start = at;
                while !bytes[at].is_ascii_whitespace() {
                    at += 1;
                }
                fields.push(String::from_utf8_lossy(&bytes[start..at]).to_string());
            }
            let (w, h): (usize, usize) = (fields[1].parse()?, fields[2].parse()?);
            (bytes[at + 1..at + 1 + w * h].to_vec(), w, h, 1)
        } else {
            let frames = bytes.len() / (width * height);
            (bytes, width, height, frames)
        };
        let frames = frames.min(max_frames);
        if let Some(kind) = detector_kind {
            let mut check = DetectorCheck::new(kind);
            let (mut detections, mut mismatches) = (0, 0);
            for frame in 0..frames {
                let pixels = &data[frame * width * height..(frame + 1) * width * height];
                let full = lease(pixels, width, height, &pool)?;
                let (level, lw, lh) = half(pixels, width, height);
                let level = lease(&level, lw, lh, &pool)?;
                if frames == 1 {
                    check.reset();
                }
                let mut filling = lease(pixels, width, height, &pool)?;
                let mut filling_level = lease(&vec![0u8; lw * lh], lw, lh, &pool)?;
                let (d, m) = check.check(
                    &full,
                    &level,
                    &mut filling,
                    &mut filling_level,
                    &format!("{path} frame {frame}"),
                )?;
                detections += d;
                mismatches += m;
            }
            println!("{path}: {frames} frames, {detections} detections, {mismatches} mismatches");
            total_mismatches += mismatches;
            continue;
        }
        let (mut slicings, mut quads, mut mismatches) = (0, 0, 0);
        for frame in 0..frames {
            let pixels = &data[frame * width * height..(frame + 1) * width * height];
            let every_row = frame % 25 == 0;
            let full = lease(pixels, width, height, &pool)?;
            let (level, lw, lh) = half(pixels, width, height);
            let level = lease(&level, lw, lh, &pool)?;
            for (src, h, name) in [(&full, height, "L0"), (&level, lh, "L1")] {
                let (s, q, m) = checker.check(
                    src,
                    &plans(h, every_row),
                    &format!("{path} frame {frame} {name}"),
                )?;
                slicings += s;
                quads += q;
                mismatches += m;
            }
        }
        println!(
            "{path}: {frames} frames, {slicings} slicings, {quads} quads checked, {mismatches} mismatches"
        );
        total_mismatches += mismatches;
    }
    if total_mismatches > 0 {
        return Err(format!("{total_mismatches} mismatches").into());
    }
    println!("all identical");
    Ok(())
}
