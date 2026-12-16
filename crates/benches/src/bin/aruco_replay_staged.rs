//! Replay harness for the staged ArUco pipeline.
//!
//! The pyramid pattern of the staged video path: `ArucoMaskPrep` and
//! `CandidateQuadFinder` run on a 2x box-downsized plane (what a camera ISP
//! can provide), the quads are rescaled with `scale_coord_between_levels`, and
//! `QuadDetectionDecoder::apply_into` decodes them on the full frame. Scratch
//! and outputs are reused across frames and everything runs on one thread.
//!
//! Each replay set is a directory of PGM frames plus a `truth.json` mapping
//! each frame to the marker ids that were composited into it (`placed`) and,
//! for some sets, their corners (`corners`, pixel centres at integer
//! coordinates). The report gives recall, false positives, per-stage p50/p95
//! and corner error against truth.
//!
//! ```text
//! aruco_replay_staged [--dict auto|4x4_50|36h11] [--runs N] [--warmup N]
//!     [--sampler default|point|mean3x3|otsu|best-hamming|...] [--threshold T]
//!     [--verify|--no-verify] [--validate-stage] [--refine] [--subpixel] [--reference SET:JSON]
//!     [--stride-pad BYTES] [--jsonl OUT] SET_DIR...
//! ```
//!
//! `--verify` turns the decoder's built-in marker validation on, `--no-verify`
//! off. `--validate-stage` turns it off and runs `MarkerValidator` as its own
//! stage after decode instead, reporting the rejection reasons.
//! `--subpixel` hands sub-pixel corners (`rescale_quads_subpixel`) from the
//! quad search to decode, validation and refinement.
//! `--refine` adds the `CornerRefiner` stage on the full frame and reports
//! the refined corner error. `--reference SET:JSON` compares corners with a
//! reference detector's for the set whose directory name is `SET`, for
//! example OpenCV ArUco with `cornerSubPix`; the JSON maps each frame file
//! name to `{"<id>": [[x, y]; 4]}`.
//!
//! Pin it to one core (`taskset -c 4`) for timing. When the
//! `tools/heap_counter` shim is preloaded, one steady-state call of every stage
//! is measured for heap activity after the timed runs.

use std::{
    collections::HashMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::Instant,
};

use eidos_aruco::{
    ArucoDetections, ArucoDictionaryKind, ArucoQuads, BitGridSampleMode, BitGridSamplerConfig,
    CornerRefineArgs, CornerRefineCornersArgs, CornerRefiner, DecodeQuadsArgs,
    DecodeSubpixelQuadsArgs, MarkerValidateArgs, MarkerValidateSubpixelArgs,
    MarkerValidationConfig, MarkerValidator, QuadDetectionDecoder, QuadDetectionDecoderConfig,
    RefinedCorners, SUBPIXEL_QUAD_EDGE_OFFSET, ValidatedDetections, dictionary,
    parse_bit_grid_sample_mode, rescale_quads_subpixel, scale_coord_between_levels,
};
use eidos_benches::{HeapCallStats, heap_counter};
use eidos_core::{
    ColorRange, ColorSpace, FourCc, FrameLease, MaskFrame, MediaFormat, Resolution,
    allocate_host_frame,
};
use eidos_detectors::aruco::{
    ArucoMaskPrep, ArucoMaskPrepArgs, ArucoMaskPrepConfig, CandidateQuadFinder,
    CandidateQuadFinderArgs, CandidateQuadFinderConfig,
};

#[path = "aruco_replay_staged/inputs.rs"]
mod inputs;

use inputs::{Quad, TruthEntry, downscale2, load_reference, load_truth, luma_frame, read_pgm};

type BoxResult<T> = Result<T, Box<dyn std::error::Error>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DictChoice {
    Auto,
    Fixed(ArucoDictionaryKind),
}

#[derive(Clone, Copy, Debug)]
enum SamplerChoice {
    /// `QuadDetectionDecoder::new` defaults.
    Default,
    Mode(BitGridSampleMode),
}

struct Args {
    dict: DictChoice,
    runs: usize,
    warmup: usize,
    sampler: SamplerChoice,
    threshold: u8,
    stride_pad: usize,
    /// `Some(true)` adds the default decode verification, `Some(false)`
    /// removes it, `None` keeps the sampler choice's own setting.
    verify: Option<bool>,
    validate_stage: bool,
    refine: bool,
    /// Sub-pixel corners from the quad search to decode, validation and
    /// refinement (`rescale_quads_subpixel`).
    subpixel: bool,
    references: Vec<(String, PathBuf)>,
    jsonl: Option<PathBuf>,
    sets: Vec<PathBuf>,
}

struct Frame {
    name: String,
    full: FrameLease,
    half: FrameLease,
    width: usize,
    height: usize,
    truth: TruthEntry,
    reference: HashMap<u32, Quad>,
}

#[derive(Default)]
struct Timings {
    mask: Vec<f64>,
    quads: Vec<f64>,
    decode: Vec<f64>,
    validate: Vec<f64>,
    refine: Vec<f64>,
    total: Vec<f64>,
}

#[derive(Default)]
struct Accuracy {
    placed: usize,
    found: usize,
    duplicates: usize,
    false_positives: usize,
    coarse_vs_truth: Vec<f64>,
    refined_vs_truth: Vec<f64>,
    coarse_vs_reference: Vec<f64>,
    refined_vs_reference: Vec<f64>,
    reference_vs_truth: Vec<f64>,
    unrefined: usize,
    /// Rejections of the separate validation stage, by reason.
    rejections: Vec<(String, usize)>,
    /// Counts of (decoded rotation, cyclic shift that aligns the corners
    /// with truth), to check the corner order convention.
    rotation_shift: [[usize; 4]; 4],
}

fn main() -> BoxResult<()> {
    let args = parse_args()?;
    for set in &args.sets {
        run_set(&args, set)?;
    }
    Ok(())
}

fn parse_args() -> BoxResult<Args> {
    let mut args = Args {
        dict: DictChoice::Auto,
        runs: 20,
        warmup: 2,
        sampler: SamplerChoice::Default,
        threshold: 128,
        stride_pad: 0,
        verify: None,
        validate_stage: false,
        refine: false,
        subpixel: false,
        references: Vec::new(),
        jsonl: None,
        sets: Vec::new(),
    };
    let mut iter = std::env::args().skip(1);
    while let Some(arg) = iter.next() {
        let mut value = |name: &str| iter.next().ok_or(format!("{name} needs a value"));
        match arg.as_str() {
            "--dict" => {
                args.dict = match value("--dict")?.as_str() {
                    "auto" => DictChoice::Auto,
                    "4x4_50" => DictChoice::Fixed(ArucoDictionaryKind::Aruco4x4_50),
                    "36h11" => DictChoice::Fixed(ArucoDictionaryKind::AprilTag36h11),
                    other => return Err(format!("unknown dictionary {other}").into()),
                }
            }
            "--runs" => args.runs = value("--runs")?.parse()?,
            "--warmup" => args.warmup = value("--warmup")?.parse()?,
            "--sampler" => {
                let name = value("--sampler")?;
                args.sampler = if name == "default" {
                    SamplerChoice::Default
                } else {
                    SamplerChoice::Mode(parse_bit_grid_sample_mode(&name)?)
                };
            }
            "--threshold" => args.threshold = value("--threshold")?.parse()?,
            "--stride-pad" => args.stride_pad = value("--stride-pad")?.parse()?,
            "--verify" => args.verify = Some(true),
            "--no-verify" => args.verify = Some(false),
            "--validate-stage" => args.validate_stage = true,
            "--refine" => args.refine = true,
            "--subpixel" => args.subpixel = true,
            "--reference" => {
                let spec = value("--reference")?;
                let (set, path) = spec.split_once(':').ok_or("--reference needs SET:JSON")?;
                args.references.push((set.to_owned(), PathBuf::from(path)));
            }
            "--jsonl" => args.jsonl = Some(PathBuf::from(value("--jsonl")?)),
            "--help" | "-h" => {
                println!(
                    "aruco_replay_staged [--dict auto|4x4_50|36h11] [--runs N] [--warmup N] \
                     [--sampler default|MODE] [--threshold T] [--verify|--no-verify] \
                     [--validate-stage] [--refine] [--subpixel] [--reference SET:JSON] \
                     [--stride-pad BYTES] \
                     [--jsonl OUT] SET_DIR..."
                );
                std::process::exit(0);
            }
            other if other.starts_with("--") => return Err(format!("unknown flag {other}").into()),
            other => args.sets.push(PathBuf::from(other)),
        }
    }
    if args.sets.is_empty() {
        return Err("give at least one replay set directory".into());
    }
    if args.runs == 0 {
        return Err("--runs must be at least 1".into());
    }
    Ok(args)
}

fn run_set(args: &Args, set: &Path) -> BoxResult<()> {
    let truth = load_truth(&set.join("truth.json"))?;
    let kind = match args.dict {
        DictChoice::Fixed(kind) => kind,
        DictChoice::Auto => {
            let max_id = truth
                .values()
                .flat_map(|t| t.placed.iter().copied())
                .max()
                .unwrap_or(0);
            if max_id >= 50 {
                ArucoDictionaryKind::AprilTag36h11
            } else {
                ArucoDictionaryKind::Aruco4x4_50
            }
        }
    };
    let set_name = set
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    let mut reference = match args.references.iter().find(|(name, _)| name == set_name) {
        Some((_, path)) => load_reference(path)?,
        None => HashMap::new(),
    };
    let mut names: Vec<&String> = truth.keys().collect();
    names.sort();
    let mut frames = Vec::with_capacity(names.len());
    for name in names {
        let image = read_pgm(&set.join(name))?;
        let half = downscale2(&image);
        frames.push(Frame {
            name: name.clone(),
            full: luma_frame(&image, args.stride_pad)?,
            half: luma_frame(&half, args.stride_pad)?,
            width: image.width,
            height: image.height,
            truth: truth[name].clone(),
            reference: reference.remove(name.as_str()).unwrap_or_default(),
        });
    }
    let Some(first) = frames.first() else {
        return Err(format!("{} has no frames", set.display()).into());
    };
    let (half_w, half_h) = (first.width / 2, first.height / 2);

    let dict = dictionary(kind);
    let mut mask_prep = ArucoMaskPrep::new(ArucoMaskPrepConfig::default());
    let mut quad_finder = CandidateQuadFinder::new(CandidateQuadFinderConfig::default());
    let mut decoder = match args.sampler {
        SamplerChoice::Default => QuadDetectionDecoder::new(dict, dict.max_correction_bits),
        SamplerChoice::Mode(sample_mode) => QuadDetectionDecoder::new_with_config(
            dict,
            QuadDetectionDecoderConfig {
                max_correction_bits: dict.max_correction_bits,
                sampler: BitGridSamplerConfig {
                    marker_size: dict.marker_size,
                    threshold: args.threshold,
                    border_bits: 1,
                    sample_mode,
                },
            },
        ),
    };
    decoder = match args.verify {
        Some(true) => decoder.with_validation(Some(MarkerValidationConfig::default())),
        Some(false) => decoder.with_validation(None),
        None => decoder,
    };
    if args.validate_stage {
        decoder = decoder.with_validation(None);
    }
    let mut validator = MarkerValidator::new(dict, MarkerValidationConfig::default());
    let mut validated = ValidatedDetections::default();
    let mask_format = MediaFormat::new(
        FourCc::R8,
        Resolution::new(half_w as u32, half_h as u32).ok_or("invalid half resolution")?,
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    let mut mask =
        MaskFrame::from_frame_unchecked(allocate_host_frame(mask_format, 0, None, None)?);
    let mut scaled = ArucoQuads::default();
    let mut detections = ArucoDetections::default();
    let mut refiner = CornerRefiner::default();
    let mut refined = RefinedCorners::default();
    let mut subpixel = RefinedCorners::default();
    let mut detection_corners = RefinedCorners::default();
    let mut kept_corners = RefinedCorners::default();

    let mut timings = Timings::default();
    let mut accuracy = Accuracy::default();
    let mut quad_count = 0usize;
    let mut jsonl = match &args.jsonl {
        Some(path) => Some(fs::File::create(path)?),
        None => None,
    };
    for run in 0..args.warmup + args.runs {
        let timed = run >= args.warmup;
        for frame in &frames {
            let t0 = Instant::now();
            mask_prep.apply(ArucoMaskPrepArgs {
                src: (&frame.half).into(),
                dst: &mut mask,
            })?;
            let t1 = Instant::now();
            let (low, _) = quad_finder.apply(CandidateQuadFinderArgs { mask: &mask })?;
            rescale_quads(low, &mut scaled, frame.width, frame.height, half_w, half_h);
            if args.subpixel {
                rescale_quads_subpixel(
                    low,
                    (half_w, half_h),
                    (frame.width, frame.height),
                    SUBPIXEL_QUAD_EDGE_OFFSET,
                    &mut subpixel,
                );
            }
            let t2 = Instant::now();
            if args.subpixel {
                decoder.apply_subpixel_into(
                    DecodeSubpixelQuadsArgs {
                        frame: (&frame.full).into(),
                        quads: &subpixel,
                    },
                    &mut detections,
                    &mut detection_corners,
                )?;
            } else {
                decoder.apply_into(
                    DecodeQuadsArgs {
                        frame: (&frame.full).into(),
                        quads: &scaled,
                    },
                    &mut detections,
                )?;
            }
            let t3 = Instant::now();
            if args.validate_stage {
                if args.subpixel {
                    validator.apply_subpixel_into(
                        MarkerValidateSubpixelArgs {
                            frame: (&frame.full).into(),
                            detections: &detections,
                            corners: &detection_corners,
                        },
                        &mut validated,
                        &mut kept_corners,
                    )?;
                    std::mem::swap(&mut detection_corners, &mut kept_corners);
                } else {
                    validator.apply_into(
                        MarkerValidateArgs {
                            frame: (&frame.full).into(),
                            detections: &detections,
                        },
                        &mut validated,
                    )?;
                }
                std::mem::swap(&mut detections, &mut validated.kept);
            }
            let t3v = Instant::now();
            if args.refine {
                if args.subpixel {
                    refiner.apply_corners_into(
                        CornerRefineCornersArgs {
                            frame: (&frame.full).into(),
                            corners: &detection_corners,
                        },
                        &mut refined,
                    )?;
                } else {
                    refiner.apply_into(
                        CornerRefineArgs {
                            frame: (&frame.full).into(),
                            detections: &detections,
                        },
                        &mut refined,
                    )?;
                }
            }
            let t4 = Instant::now();
            if timed {
                timings.mask.push(ms(t1 - t0));
                timings.quads.push(ms(t2 - t1));
                timings.decode.push(ms(t3 - t2));
                if args.validate_stage {
                    timings.validate.push(ms(t3v - t3));
                }
                if args.refine {
                    timings.refine.push(ms(t4 - t3v));
                }
                timings.total.push(ms(t4 - t0));
            }
            if run == 0 {
                quad_count += scaled.items.len();
                if args.validate_stage {
                    for rejected in &validated.rejected {
                        let reason = format!("{:?}", rejected.reason);
                        match accuracy
                            .rejections
                            .iter_mut()
                            .find(|(name, _)| *name == reason)
                        {
                            Some((_, count)) => *count += 1,
                            None => accuracy.rejections.push((reason, 1)),
                        }
                    }
                }
                let refined = args.refine.then_some(&refined);
                score_frame(frame, &detections, refined, &mut accuracy);
                if let Some(out) = jsonl.as_mut() {
                    write_jsonl(out, frame, &detections)?;
                }
            }
        }
    }

    let sampler_name = match args.sampler {
        SamplerChoice::Default => "default".to_owned(),
        SamplerChoice::Mode(mode) => format!("{mode:?}"),
    };
    println!(
        "== {} ({kind:?}) sampler {sampler_name} verify {} stride_pad {} ==",
        set.display(),
        decoder.validation().is_some(),
        args.stride_pad
    );
    println!(
        "{} frames x {} runs, {:.1} candidate quads/frame",
        frames.len(),
        args.runs,
        quad_count as f64 / frames.len() as f64
    );
    println!(
        "recall {}/{}  false_positives {}  duplicates {}",
        accuracy.found, accuracy.placed, accuracy.false_positives, accuracy.duplicates
    );
    print_errors("coarse_vs_truth", &mut accuracy.coarse_vs_truth);
    if args.refine {
        print_errors("refined_vs_truth", &mut accuracy.refined_vs_truth);
        println!("refine_fallbacks {}", accuracy.unrefined);
    }
    if !accuracy.coarse_vs_reference.is_empty() {
        print_errors("coarse_vs_reference", &mut accuracy.coarse_vs_reference);
        if args.refine {
            print_errors("refined_vs_reference", &mut accuracy.refined_vs_reference);
        }
        print_errors("reference_vs_truth", &mut accuracy.reference_vs_truth);
    }
    if accuracy
        .rotation_shift
        .iter()
        .flatten()
        .any(|count| *count > 0)
    {
        println!("rotation_vs_truth_shift {:?}", accuracy.rotation_shift);
    }
    print_times("mask_prep", &mut timings.mask);
    print_times("quads", &mut timings.quads);
    print_times("decode", &mut timings.decode);
    if args.validate_stage {
        println!("validation_rejections {:?}", accuracy.rejections);
    }
    print_times("validate", &mut timings.validate);
    print_times("refine", &mut timings.refine);
    print_times("total", &mut timings.total);

    if let Some(counter) = heap_counter() {
        let frame = &frames[0];
        let (_, mask_heap) = counter.measure_call(|| {
            mask_prep.apply(ArucoMaskPrepArgs {
                src: (&frame.half).into(),
                dst: &mut mask,
            })
        });
        let (_, quads_heap) = counter.measure_call(|| {
            quad_finder
                .apply(CandidateQuadFinderArgs { mask: &mask })
                .map(|(low, _)| {
                    rescale_quads(low, &mut scaled, frame.width, frame.height, half_w, half_h)
                })
        });
        let (_, decode_heap) = counter.measure_call(|| {
            decoder.apply_into(
                DecodeQuadsArgs {
                    frame: (&frame.full).into(),
                    quads: &scaled,
                },
                &mut detections,
            )
        });
        print_heap("mask_prep", mask_heap);
        print_heap("quads", quads_heap);
        print_heap("decode", decode_heap);
        if args.validate_stage {
            let (_, validate_heap) = counter.measure_call(|| {
                validator.apply_into(
                    MarkerValidateArgs {
                        frame: (&frame.full).into(),
                        detections: &detections,
                    },
                    &mut validated,
                )
            });
            print_heap("validate", validate_heap);
        }
        if args.refine {
            let (_, refine_heap) = counter.measure_call(|| {
                refiner.apply_into(
                    CornerRefineArgs {
                        frame: (&frame.full).into(),
                        detections: &detections,
                    },
                    &mut refined,
                )
            });
            print_heap("refine", refine_heap);
        }
    }
    let status = fs::read_to_string("/proc/self/status").unwrap_or_default();
    println!(
        "threads {}",
        status
            .lines()
            .find_map(|line| line.strip_prefix("Threads:"))
            .unwrap_or("?")
            .trim()
    );
    Ok(())
}

fn rescale_quads(
    low: &ArucoQuads,
    scaled: &mut ArucoQuads,
    width: usize,
    height: usize,
    half_w: usize,
    half_h: usize,
) {
    scaled.items.clear();
    for quad in &low.items {
        let mut quad = *quad;
        for corner in &mut quad.corners {
            corner.x = scale_coord_between_levels(corner.x, width, half_w);
            corner.y = scale_coord_between_levels(corner.y, height, half_h);
        }
        scaled.items.push(quad);
    }
}

fn score_frame(
    frame: &Frame,
    detections: &ArucoDetections,
    refined: Option<&RefinedCorners>,
    accuracy: &mut Accuracy,
) {
    accuracy.placed += frame.truth.placed.len();
    let mut seen = Vec::with_capacity(detections.items.len());
    for (index, detection) in detections.items.iter().enumerate() {
        if !frame.truth.placed.contains(&detection.id) {
            accuracy.false_positives += 1;
            continue;
        }
        if seen.contains(&detection.id) {
            accuracy.duplicates += 1;
            continue;
        }
        seen.push(detection.id);
        accuracy.found += 1;
        let coarse = detection
            .quad
            .corners
            .map(|corner| [corner.x as f32, corner.y as f32]);
        let fine = refined
            .and_then(|refined| refined.items.get(index))
            .map(|item| {
                if !item.refined {
                    accuracy.unrefined += 1;
                }
                item.corners.map(|corner| [corner.x, corner.y])
            });
        if let Some(truth) = frame.truth.corners.get(&detection.id) {
            let shift = push_corner_errors(&coarse, truth, &mut accuracy.coarse_vs_truth);
            accuracy.rotation_shift[usize::from(detection.rotation) % 4][shift] += 1;
            if let Some(fine) = &fine {
                push_corner_errors(fine, truth, &mut accuracy.refined_vs_truth);
            }
        }
        if let Some(reference) = frame.reference.get(&detection.id) {
            push_corner_errors(&coarse, reference, &mut accuracy.coarse_vs_reference);
            if let Some(fine) = &fine {
                push_corner_errors(fine, reference, &mut accuracy.refined_vs_reference);
            }
            if let Some(truth) = frame.truth.corners.get(&detection.id) {
                push_corner_errors(reference, truth, &mut accuracy.reference_vs_truth);
            }
        }
    }
}

/// Per-corner distances after the cyclic shift that best aligns `corners`
/// with `truth` (the decoder reports corners in candidate order and the
/// rotation separately).
/// Returns that shift.
fn push_corner_errors(corners: &Quad, truth: &Quad, out: &mut Vec<f64>) -> usize {
    let distance = |a: [f32; 2], b: [f32; 2]| f64::from((a[0] - b[0]).hypot(a[1] - b[1]));
    let mut best = (f64::INFINITY, 0usize);
    for shift in 0..4 {
        let sum: f64 = (0..4)
            .map(|i| distance(corners[(i + shift) % 4], truth[i]))
            .sum();
        if sum < best.0 {
            best = (sum, shift);
        }
    }
    for i in 0..4 {
        out.push(distance(corners[(i + best.1) % 4], truth[i]));
    }
    best.1
}

fn write_jsonl(out: &mut fs::File, frame: &Frame, detections: &ArucoDetections) -> BoxResult<()> {
    let markers: Vec<String> = detections
        .items
        .iter()
        .map(|d| {
            let corners: Vec<String> = d
                .quad
                .corners
                .iter()
                .map(|c| format!("[{},{}]", c.x, c.y))
                .collect();
            format!("[{},{}]", d.id, corners.join(","))
        })
        .collect();
    writeln!(
        out,
        "{{\"file\":\"{}\",\"markers\":[{}]}}",
        frame.name,
        markers.join(",")
    )?;
    Ok(())
}

fn ms(duration: std::time::Duration) -> f64 {
    duration.as_secs_f64() * 1e3
}

fn percentile(sorted: &[f64], q: f64) -> f64 {
    sorted[((sorted.len() - 1) as f64 * q).round() as usize]
}

fn print_times(name: &str, values: &mut [f64]) {
    if values.is_empty() {
        return;
    }
    values.sort_by(f64::total_cmp);
    println!(
        "{name:<10} p50 {:.3} p95 {:.3} max {:.3} ms",
        percentile(values, 0.5),
        percentile(values, 0.95),
        values[values.len() - 1]
    );
}

fn print_errors(name: &str, values: &mut [f64]) {
    if values.is_empty() {
        println!("{name} n/a (no truth corners)");
        return;
    }
    values.sort_by(f64::total_cmp);
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    println!(
        "{name} median {:.3} p90 {:.3} mean {:.3} px (n={})",
        percentile(values, 0.5),
        percentile(values, 0.9),
        mean,
        values.len()
    );
}

fn print_heap(name: &str, stats: HeapCallStats) {
    println!(
        "heap {name:<10} allocs {} bytes {} peak_extra {} retained {}",
        stats.allocs, stats.alloc_bytes, stats.peak_extra_bytes, stats.retained_bytes
    );
}
