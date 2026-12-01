//! ArUco quad-stage bench: mask prep and candidate quads on a half-size luma
//! plane, single thread.
//!
//! ```text
//! aruco_quad_stage <4x4_50|36h11> <runs> [--truth truth.json] [--dump] files.pgm...
//! ```
//!
//! Each 8-bit PGM is downsized 2x with a rounded 2x2 box average
//! (`(sum + 2) >> 2`), the plane a camera ISP typically provides next to the
//! full frame. Per frame it times
//!
//! - `old`: `ArucoMaskPrep::apply` into a byte mask, then
//!   `CandidateQuadFinder::apply` on that mask;
//! - `new`: `ArucoMaskPrep::apply_runs_into` into foreground runs, then
//!   `CandidateQuadFinder::apply_runs_into` on those runs.
//!
//! It checks that the runs equal the byte mask's runs and that both paths
//! return the same quads, decodes both quad sets on the full frame with
//! `Mean3x3` sampling, and, with `--truth`, scores the decoded ids (and
//! corners, when present) against a JSON object keyed by file path:
//! `{ "<path>": { "placed": [ids], "corners": { "<id>": [[x, y] x 4] } } }`.
//! With the heap counter shim preloaded it also reports heap allocations per
//! steady-state call.
use std::{collections::BTreeMap, path::Path, time::Instant};

use eidos_aruco::{
    ArucoDetections, ArucoDictionaryKind, ArucoQuads, BitGridSampleMode, BitGridSamplerConfig,
    CompactRunImage, DecodeQuadsArgs, QuadDetectionDecoder, QuadDetectionDecoderConfig, dictionary,
    scale_coord_between_levels,
};
use eidos_benches::heap_counter;
use eidos_core::{
    ColorRange, ColorSpace, FourCc, FrameLease, MaskFrame, MediaFormat, Resolution,
    allocate_host_frame, frame_from_visible_bytes,
};
use eidos_detectors::aruco::{
    ArucoMaskPrep, ArucoMaskPrepArgs, ArucoMaskPrepConfig, CandidateQuadFinder,
    CandidateQuadFinderArgs, CandidateQuadFinderConfig,
};

type BoxError = Box<dyn std::error::Error>;

struct Gray {
    width: usize,
    height: usize,
    data: Vec<u8>,
}

#[derive(Default)]
struct Truth {
    placed: Vec<u32>,
    corners: BTreeMap<u32, [[f64; 2]; 4]>,
}

#[derive(Default)]
struct Score {
    placed: usize,
    found: usize,
    false_positives: usize,
    corner_errors: Vec<f64>,
}

fn main() -> Result<(), BoxError> {
    let mut args = std::env::args().skip(1);
    let kind = match args.next().as_deref() {
        Some("4x4_50") => ArucoDictionaryKind::Aruco4x4_50,
        Some("36h11") => ArucoDictionaryKind::AprilTag36h11,
        other => return Err(format!("unknown dictionary {other:?}").into()),
    };
    let runs: usize = args.next().ok_or("missing <runs>")?.parse()?;
    let mut truth_path = None;
    let mut dump = false;
    let mut files = Vec::new();
    while let Some(arg) = args.next() {
        if arg == "--truth" {
            truth_path = Some(args.next().ok_or("missing --truth path")?);
        } else if arg == "--dump" {
            dump = true;
        } else {
            files.push(arg);
        }
    }
    if files.is_empty() {
        return Err("no input files".into());
    }
    let truth = match &truth_path {
        Some(path) => parse_truth(&std::fs::read_to_string(path)?)?,
        None => BTreeMap::new(),
    };

    let images = files
        .iter()
        .map(|file| read_pgm(file))
        .collect::<Result<Vec<_>, _>>()?;
    let full = images
        .iter()
        .map(gray_frame)
        .collect::<Result<Vec<_>, _>>()?;
    let half_images: Vec<Gray> = images.iter().map(downscale2).collect();
    let half = half_images
        .iter()
        .map(gray_frame)
        .collect::<Result<Vec<_>, _>>()?;
    let (full_w, full_h) = (images[0].width, images[0].height);
    let (half_w, half_h) = (half_images[0].width, half_images[0].height);

    let dict = dictionary(kind);
    let mut mask_prep = ArucoMaskPrep::new(ArucoMaskPrepConfig::default());
    let mut quad_finder = CandidateQuadFinder::new(CandidateQuadFinderConfig::default());
    let mut decoder = QuadDetectionDecoder::new_with_config(
        dict,
        QuadDetectionDecoderConfig {
            max_correction_bits: dict.max_correction_bits,
            sampler: BitGridSamplerConfig {
                marker_size: dict.marker_size,
                threshold: 128,
                border_bits: 1,
                sample_mode: BitGridSampleMode::Mean3x3,
            },
        },
    );
    let mut mask = mask_frame(half_w, half_h)?;
    let mut runs_image = CompactRunImage::default();
    let mut mask_runs = CompactRunImage::default();
    let mut old_quads = ArucoQuads::default();
    let mut new_quads = ArucoQuads::default();
    let mut scaled = ArucoQuads::default();
    let mut detections = ArucoDetections::default();

    // Correctness: same quads, same decoded markers.
    let mut mismatched_frames = 0usize;
    let mut mismatched_runs = 0usize;
    let mut quad_counts = (0usize, 0usize);
    let mut old_score = Score::default();
    let mut new_score = Score::default();
    for (k, file) in files.iter().enumerate() {
        mask_prep.apply(ArucoMaskPrepArgs {
            src: (&half[k]).into(),
            dst: &mut mask,
        })?;
        let (quads, _) = quad_finder.apply(CandidateQuadFinderArgs { mask: &mask })?;
        old_quads.items.clone_from(&quads.items);
        mask_prep.apply_runs_into((&half[k]).into(), &mut runs_image)?;
        mask_runs.rebuild_from_mask(&mask)?;
        if mask_runs.runs() != runs_image.runs()
            || mask_runs.row_offsets() != runs_image.row_offsets()
        {
            mismatched_runs += 1;
            eprintln!("run mismatch in {file}");
        }
        let report = quad_finder.apply_runs_into(&runs_image, &mut new_quads)?;
        if k == 0 {
            println!(
                "first frame: runs {} components {} traced {} contours {} quads {}",
                runs_image.runs().len(),
                report.component_count,
                report.traced_component_count,
                report.contour_count,
                report.accepted_count
            );
        }
        quad_counts.0 += old_quads.items.len();
        quad_counts.1 += new_quads.items.len();
        if old_quads != new_quads {
            mismatched_frames += 1;
            eprintln!(
                "quad mismatch in {file}: old {} new {}",
                old_quads.items.len(),
                new_quads.items.len()
            );
            if dump {
                eprintln!("  old {:?}", old_quads.items);
                eprintln!("  new {:?}", new_quads.items);
            }
        }
        let frame_truth = truth_for(&truth, file);
        for (quads, score) in [(&old_quads, &mut old_score), (&new_quads, &mut new_score)] {
            scale_quads(quads, &mut scaled, (full_w, full_h), (half_w, half_h));
            decoder.apply_into(
                DecodeQuadsArgs {
                    frame: (&full[k]).into(),
                    quads: &scaled,
                },
                &mut detections,
            )?;
            if let Some(frame_truth) = frame_truth {
                score_frame(frame_truth, &detections, score);
            }
        }
    }
    println!(
        "frames {} half {}x{} quads/frame old {:.2} new {:.2} mismatched_frames {} mismatched_runs {}",
        files.len(),
        half_w,
        half_h,
        quad_counts.0 as f64 / files.len() as f64,
        quad_counts.1 as f64 / files.len() as f64,
        mismatched_frames,
        mismatched_runs
    );
    if !truth.is_empty() {
        print_score("old", &old_score);
        print_score("new", &new_score);
    }

    // Timing: interleave old and new per frame so both see the same caches.
    let mut t_old_mask = Vec::with_capacity(runs * files.len());
    let mut t_old_quads = Vec::with_capacity(runs * files.len());
    let mut t_new_runs = Vec::with_capacity(runs * files.len());
    let mut t_new_quads = Vec::with_capacity(runs * files.len());
    for _ in 0..runs {
        for k in 0..files.len() {
            let t0 = Instant::now();
            mask_prep.apply(ArucoMaskPrepArgs {
                src: (&half[k]).into(),
                dst: &mut mask,
            })?;
            let t1 = Instant::now();
            let (quads, _) = quad_finder.apply(CandidateQuadFinderArgs { mask: &mask })?;
            std::hint::black_box(quads.items.len());
            let t2 = Instant::now();
            mask_prep.apply_runs_into((&half[k]).into(), &mut runs_image)?;
            let t3 = Instant::now();
            quad_finder.apply_runs_into(&runs_image, &mut new_quads)?;
            std::hint::black_box(new_quads.items.len());
            let t4 = Instant::now();
            t_old_mask.push(ms(t1 - t0));
            t_old_quads.push(ms(t2 - t1));
            t_new_runs.push(ms(t3 - t2));
            t_new_quads.push(ms(t4 - t3));
        }
    }
    let mut t_old_total: Vec<f64> = t_old_mask
        .iter()
        .zip(&t_old_quads)
        .map(|(a, b)| a + b)
        .collect();
    let mut t_new_total: Vec<f64> = t_new_runs
        .iter()
        .zip(&t_new_quads)
        .map(|(a, b)| a + b)
        .collect();
    report("old mask_prep", &mut t_old_mask);
    report("old quads", &mut t_old_quads);
    report("old total", &mut t_old_total);
    report("new runs", &mut t_new_runs);
    report("new quads", &mut t_new_quads);
    report("new total", &mut t_new_total);

    if let Some(counter) = heap_counter() {
        let mut allocs = [0u64; 4];
        for k in 0..files.len() {
            let (result, stats) = counter.measure_call(|| {
                mask_prep.apply(ArucoMaskPrepArgs {
                    src: (&half[k]).into(),
                    dst: &mut mask,
                })
            });
            result?;
            allocs[0] += stats.allocs;
            let (result, stats) = counter.measure_call(|| {
                quad_finder
                    .apply(CandidateQuadFinderArgs { mask: &mask })
                    .map(|_| ())
            });
            result?;
            allocs[1] += stats.allocs;
            let (result, stats) = counter
                .measure_call(|| mask_prep.apply_runs_into((&half[k]).into(), &mut runs_image));
            result?;
            allocs[2] += stats.allocs;
            let (result, stats) =
                counter.measure_call(|| quad_finder.apply_runs_into(&runs_image, &mut new_quads));
            result?;
            allocs[3] += stats.allocs;
        }
        println!(
            "heap allocs over {} steady-state frames: old mask_prep {} old quads {} new runs {} new quads {}",
            files.len(),
            allocs[0],
            allocs[1],
            allocs[2],
            allocs[3]
        );
    } else {
        println!("heap counter shim not preloaded; skipping heap counts");
    }
    Ok(())
}

fn ms(duration: std::time::Duration) -> f64 {
    duration.as_secs_f64() * 1e3
}

fn report(name: &str, values: &mut [f64]) {
    values.sort_by(f64::total_cmp);
    let at = |q: f64| values[((values.len() - 1) as f64 * q).round() as usize];
    let avg = values.iter().sum::<f64>() / values.len() as f64;
    println!(
        "{name:<14} avg {avg:.3} p50 {:.3} p95 {:.3} p99 {:.3} ms",
        at(0.5),
        at(0.95),
        at(0.99)
    );
}

fn scale_quads(
    src: &ArucoQuads,
    dst: &mut ArucoQuads,
    (full_w, full_h): (usize, usize),
    (half_w, half_h): (usize, usize),
) {
    dst.items.clear();
    for quad in &src.items {
        let mut quad = *quad;
        for corner in &mut quad.corners {
            corner.x = scale_coord_between_levels(corner.x, full_w, half_w);
            corner.y = scale_coord_between_levels(corner.y, full_h, half_h);
        }
        dst.items.push(quad);
    }
}

fn score_frame(truth: &Truth, detections: &ArucoDetections, score: &mut Score) {
    score.placed += truth.placed.len();
    let mut seen = Vec::new();
    for detection in &detections.items {
        if !truth.placed.contains(&detection.id) {
            score.false_positives += 1;
            continue;
        }
        if seen.contains(&detection.id) {
            continue;
        }
        seen.push(detection.id);
        score.found += 1;
        if let Some(corners) = truth.corners.get(&detection.id) {
            let found = detection
                .quad
                .corners
                .map(|corner| [f64::from(corner.x), f64::from(corner.y)]);
            let mut best = f64::INFINITY;
            let mut best_errors = [0.0; 4];
            for shift in 0..4 {
                let mut errors = [0.0; 4];
                for (i, error) in errors.iter_mut().enumerate() {
                    let a = found[(i + shift) % 4];
                    let b = corners[i];
                    *error = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
                }
                let sum: f64 = errors.iter().sum();
                if sum < best {
                    best = sum;
                    best_errors = errors;
                }
            }
            score.corner_errors.extend_from_slice(&best_errors);
        }
    }
}

fn print_score(name: &str, score: &Score) {
    let mut errors = score.corner_errors.clone();
    errors.sort_by(f64::total_cmp);
    let corner = if errors.is_empty() {
        "n/a".to_string()
    } else {
        let at = |q: f64| errors[((errors.len() - 1) as f64 * q).round() as usize];
        format!("median {:.2} p95 {:.2} px", at(0.5), at(0.95))
    };
    println!(
        "{name} decode: recall {}/{} false_positives {} corner_error {corner}",
        score.found, score.placed, score.false_positives
    );
}

fn truth_for<'a>(truth: &'a BTreeMap<String, Truth>, file: &str) -> Option<&'a Truth> {
    let name = Path::new(file).file_name()?.to_str()?;
    truth.get(name)
}

fn read_pgm(path: &str) -> Result<Gray, BoxError> {
    let bytes = std::fs::read(path)?;
    let mut fields = Vec::new();
    let mut i = 0;
    while fields.len() < 4 {
        while bytes
            .get(i)
            .ok_or("truncated PGM header")?
            .is_ascii_whitespace()
        {
            i += 1;
        }
        let start = i;
        while !bytes
            .get(i)
            .ok_or("truncated PGM header")?
            .is_ascii_whitespace()
        {
            i += 1;
        }
        fields.push(String::from_utf8_lossy(&bytes[start..i]).to_string());
    }
    if fields[0] != "P5" || fields[3] != "255" {
        return Err(format!("{path}: only 8-bit P5 PGM is supported").into());
    }
    let (width, height): (usize, usize) = (fields[1].parse()?, fields[2].parse()?);
    let data = bytes
        .get(i + 1..i + 1 + width * height)
        .ok_or("truncated PGM data")?
        .to_vec();
    Ok(Gray {
        width,
        height,
        data,
    })
}

/// 2x downsize by a rounded 2x2 box average.
fn downscale2(image: &Gray) -> Gray {
    let (width, height) = (image.width / 2, image.height / 2);
    let mut data = vec![0u8; width * height];
    for y in 0..height {
        let top = &image.data[2 * y * image.width..];
        let bottom = &image.data[(2 * y + 1) * image.width..];
        for x in 0..width {
            let sum = u16::from(top[2 * x])
                + u16::from(top[2 * x + 1])
                + u16::from(bottom[2 * x])
                + u16::from(bottom[2 * x + 1]);
            data[y * width + x] = ((sum + 2) >> 2) as u8;
        }
    }
    Gray {
        width,
        height,
        data,
    }
}

fn gray_frame(image: &Gray) -> Result<FrameLease, BoxError> {
    let resolution =
        Resolution::new(image.width as u32, image.height as u32).ok_or("invalid resolution")?;
    let format = MediaFormat::new(
        FourCc::R8,
        resolution,
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    Ok(frame_from_visible_bytes(format, 0, &image.data)?)
}

fn mask_frame(width: usize, height: usize) -> Result<MaskFrame, BoxError> {
    let resolution = Resolution::new(width as u32, height as u32).ok_or("invalid resolution")?;
    let format = MediaFormat::new(
        FourCc::R8,
        resolution,
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    Ok(MaskFrame::from_frame_unchecked(allocate_host_frame(
        format, 0, None, None,
    )?))
}

/// Parses the replay `truth.json`: `{ "<path>": { "placed": [ids],
/// "corners": { "<id>": [[x, y] x 4] } } }`, keyed here by file name.
fn parse_truth(text: &str) -> Result<BTreeMap<String, Truth>, BoxError> {
    let value = Json::parse(text)?;
    let Json::Object(entries) = value else {
        return Err("truth.json must be an object".into());
    };
    let mut truth = BTreeMap::new();
    for (path, entry) in entries {
        let name = Path::new(&path)
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or("truth key is not a path")?
            .to_string();
        let mut frame = Truth::default();
        if let Some(Json::Array(ids)) = entry.get("placed") {
            for id in ids {
                frame
                    .placed
                    .push(id.as_f64().ok_or("placed id is not a number")? as u32);
            }
        }
        if let Some(Json::Object(corners)) = entry.get("corners") {
            for (id, points) in corners {
                let Json::Array(points) = points else {
                    continue;
                };
                let mut quad = [[0.0; 2]; 4];
                for (slot, point) in quad.iter_mut().zip(points) {
                    if let Json::Array(xy) = point {
                        slot[0] = xy.first().and_then(Json::as_f64).unwrap_or(f64::NAN);
                        slot[1] = xy.get(1).and_then(Json::as_f64).unwrap_or(f64::NAN);
                    }
                }
                frame.corners.insert(id.parse()?, quad);
            }
        }
        truth.insert(name, frame);
    }
    Ok(truth)
}

/// Just enough JSON for `truth.json`.
enum Json {
    Number(f64),
    Text(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
    Other,
}

impl Json {
    fn parse(text: &str) -> Result<Self, BoxError> {
        let bytes = text.as_bytes();
        let mut at = 0;
        let value = Self::value(bytes, &mut at)?;
        Ok(value)
    }

    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Self::Object(entries) => entries
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Number(value) => Some(*value),
            _ => None,
        }
    }

    fn skip_space(bytes: &[u8], at: &mut usize) {
        while bytes.get(*at).is_some_and(u8::is_ascii_whitespace) {
            *at += 1;
        }
    }

    fn value(bytes: &[u8], at: &mut usize) -> Result<Self, BoxError> {
        Self::skip_space(bytes, at);
        match bytes.get(*at).ok_or("unexpected end of JSON")? {
            b'{' => {
                *at += 1;
                let mut entries = Vec::new();
                loop {
                    Self::skip_space(bytes, at);
                    if bytes.get(*at) == Some(&b'}') {
                        *at += 1;
                        return Ok(Self::Object(entries));
                    }
                    let Self::Text(key) = Self::value(bytes, at)? else {
                        return Err("JSON object key is not a string".into());
                    };
                    Self::skip_space(bytes, at);
                    if bytes.get(*at) != Some(&b':') {
                        return Err("expected ':' in JSON object".into());
                    }
                    *at += 1;
                    let value = Self::value(bytes, at)?;
                    entries.push((key, value));
                    Self::skip_space(bytes, at);
                    if bytes.get(*at) == Some(&b',') {
                        *at += 1;
                    }
                }
            }
            b'[' => {
                *at += 1;
                let mut items = Vec::new();
                loop {
                    Self::skip_space(bytes, at);
                    if bytes.get(*at) == Some(&b']') {
                        *at += 1;
                        return Ok(Self::Array(items));
                    }
                    items.push(Self::value(bytes, at)?);
                    Self::skip_space(bytes, at);
                    if bytes.get(*at) == Some(&b',') {
                        *at += 1;
                    }
                }
            }
            b'"' => {
                *at += 1;
                let start = *at;
                while bytes.get(*at).ok_or("unterminated JSON string")? != &b'"' {
                    *at += 1;
                }
                let text = String::from_utf8_lossy(&bytes[start..*at]).to_string();
                *at += 1;
                Ok(Self::Text(text))
            }
            b'-' | b'0'..=b'9' => {
                let start = *at;
                while bytes
                    .get(*at)
                    .is_some_and(|b| matches!(b, b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9'))
                {
                    *at += 1;
                }
                Ok(Self::Number(
                    std::str::from_utf8(&bytes[start..*at])?.parse()?,
                ))
            }
            _ => {
                while bytes
                    .get(*at)
                    .is_some_and(|b| !matches!(b, b',' | b']' | b'}'))
                {
                    *at += 1;
                }
                Ok(Self::Other)
            }
        }
    }
}
