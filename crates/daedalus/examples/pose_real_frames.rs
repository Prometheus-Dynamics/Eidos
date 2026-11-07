//! Tag pose robustness on real frames, without ground truth: the detector
//! template with its pose tail (`aruco.pose`) run on recorded frames.
//!
//! ```text
//! pose_real_frames video <frames.raw> <width> <height> <fx> <fy> <cx> <cy> <pinhole|fisheye> <tag_m>
//! pose_real_frames stills <dir> <fx> <fy> <cx> <cy> <pinhole|fisheye> <tag_m>
//! ```
//!
//! `video` reads concatenated 8-bit grey frames (AprilTag 36h11) and
//! reports, per tag track, the frame-to-frame change of the pose
//! (translation and rotation steps, and the second difference of the
//! translation, which slow motion leaves near zero and jitter does not),
//! rotation jumps past 15 degrees between consecutive frames (flips), the
//! reprojection-error and ambiguity distributions, and solve failures.
//! `stills` runs every `*.pgm` of a directory (AprilTag 16h5) and checks
//! that every detection solves, with finite poses and an ambiguity in
//! [0, 1].
//!
//! The calibration is given on the command line. With an assumed one the
//! numbers are plausibility checks, not accuracy: there is no ground truth.
#![allow(clippy::print_stdout, clippy::print_stderr)]

use std::collections::BTreeMap;
use std::sync::Arc;

use daedalus::engine::{Engine, EngineConfig, HostGraph};
use daedalus::runtime::handler_registry::HandlerRegistry;
use daedalus::runtime::plugins::PluginRegistry;
use eidos_core::{FourCc, FrameLease};
use eidos_daedalus::aruco::{Dictionary, Lens, PoseConfig};
use eidos_daedalus::templates::{CameraInput, DetectorTemplate, detector_graph, ports};
use eidos_daedalus::types::{CameraCalibration, Detections, RefinedCorners, TagPoseSolutions};
use styx_core::daedalus::shared_frame_payload;

fn compile(
    dictionary: Dictionary,
    pose: PoseConfig,
    camera: CameraCalibration,
) -> HostGraph<HandlerRegistry> {
    let mut registry = PluginRegistry::new();
    eidos_daedalus::install(&mut registry).expect("install plugins");
    let template = DetectorTemplate {
        pose: Some(pose),
        camera: CameraInput::Constant(camera),
        ..DetectorTemplate::aruco(dictionary)
    };
    Engine::new(EngineConfig::default())
        .expect("engine")
        .compile_registry(
            &registry,
            detector_graph(&registry, &template).expect("graph"),
        )
        .expect("compile")
}

/// What one frame produced.
struct FrameOutput {
    detections: eidos_aruco::ArucoDetections,
    refined: eidos_aruco::RefinedCorners,
    solutions: eidos_aruco::TagPoseSolutions,
}

/// One frame through the graph: detections, refined corners and pose
/// solutions.
fn run(
    host: &mut HostGraph<HandlerRegistry>,
    width: u32,
    height: u32,
    pixels: &[u8],
    timestamp: u64,
) -> FrameOutput {
    let mut frame = eidos_frame::from_bytes(FourCc::R8, width, height, pixels).expect("frame");
    frame.meta_mut().timestamp = timestamp;
    let frame: FrameLease = frame.with_box_pyramid(1, 1).expect("pyramid");
    host.push_payload(ports::FRAME, shared_frame_payload(Arc::new(frame)));
    let telemetry = host.tick().expect("tick");
    host.recycle_telemetry(telemetry);
    let detections = host
        .take_payload(ports::DETECTIONS)
        .and_then(|payload| {
            payload
                .get_ref::<Detections>()
                .map(|d| d.detections.clone())
        })
        .unwrap_or_default();
    let _ = host.take_payload(ports::REJECTED);
    let refined = host
        .take_payload(ports::REFINED_CORNERS)
        .and_then(|payload| {
            payload
                .get_ref::<RefinedCorners>()
                .map(|r| r.corners.clone())
        })
        .unwrap_or_default();
    let _ = host.take_payload(ports::POSES);
    let solutions = host
        .take_payload(ports::POSE_SOLUTIONS)
        .and_then(|payload| {
            payload
                .get_ref::<TagPoseSolutions>()
                .map(|s| s.solutions.clone())
        })
        .unwrap_or_default();
    FrameOutput {
        detections,
        refined,
        solutions,
    }
}

fn pose_config(args: &[String]) -> (PoseConfig, CameraCalibration) {
    let number = |index: usize| -> f64 { args[index].parse().expect("number") };
    let camera = CameraCalibration {
        fx: number(0),
        fy: number(1),
        cx: number(2),
        cy: number(3),
        lens: match args[4].as_str() {
            "fisheye" => Lens::Fisheye,
            _ => Lens::Pinhole,
        },
        ..CameraCalibration::default()
    };
    let pose = PoseConfig {
        tag_size_m: number(5),
        ..PoseConfig::default()
    };
    (pose, camera)
}

fn percentile(values: &mut [f64], q: f64) -> f64 {
    if values.is_empty() {
        return f64::NAN;
    }
    values.sort_by(f64::total_cmp);
    values[((values.len() - 1) as f64 * q).round() as usize]
}

fn summary(name: &str, values: &mut [f64], unit: &str) {
    println!(
        "  {name:<44} n {:>5}  p50 {:>9.4}  p90 {:>9.4}  p99 {:>9.4}  max {:>9.4} {unit}",
        values.len(),
        percentile(values, 0.5),
        percentile(values, 0.9),
        percentile(values, 0.99),
        percentile(values, 1.0)
    );
}

fn finite(solution: &eidos_aruco::TagPoseSolution) -> bool {
    let check = |pose: &eidos_aruco::TagPose| {
        pose.translation
            .iter()
            .chain(&pose.rotation)
            .all(|v| v.is_finite())
    };
    check(&solution.tag_pose())
        && solution.alternative_tag_pose().as_ref().is_none_or(check)
        && solution.reprojection_error_px().is_finite()
        && (0.0..=1.0).contains(&solution.ambiguity())
}

/// Rotation angle between two `x, y, z, w` quaternions, in degrees.
fn quaternion_angle_deg(a: [f32; 4], b: [f32; 4]) -> f64 {
    let dot: f64 = a
        .iter()
        .zip(&b)
        .map(|(x, y)| f64::from(*x) * f64::from(*y))
        .sum();
    (2.0 * dot.abs().min(1.0).acos()).to_degrees()
}

/// One frame of a tag track: frame index, translation, rotation
/// (`x, y, z, w`) and ambiguity.
type TrackPoint = (usize, [f32; 3], [f32; 4], f64);

fn video(args: &[String]) {
    let path = &args[0];
    let width: u32 = args[1].parse().expect("width");
    let height: u32 = args[2].parse().expect("height");
    let (pose, camera) = pose_config(&args[3..]);
    let frame_bytes = (width * height) as usize;
    let mut file = std::io::BufReader::new(std::fs::File::open(path).expect("video"));
    let mut pixels = vec![0u8; frame_bytes];
    let mut frames = 0;
    let mut solve_ns = Vec::new();
    let mut host = compile(Dictionary::AprilTag36h11, pose, camera);
    let mut detections_total = 0;
    let mut solved_total = 0;
    let mut non_finite = 0;
    let mut errors = Vec::new();
    let mut ambiguities = Vec::new();
    let mut alternative_errors = Vec::new();
    // Per id: (frame, translation, rotation, ambiguity) of the last frames.
    let mut tracks: BTreeMap<u32, Vec<TrackPoint>> = BTreeMap::new();
    let mut timer =
        eidos_aruco::TagPoseEstimator::new(pose.tag_size_m as f32).with_refine(pose.refine());
    let mut timed = eidos_aruco::TagPoseSolutions::default();
    while std::io::Read::read_exact(&mut file, &mut pixels).is_ok() {
        let index = frames;
        frames += 1;
        let output = run(&mut host, width, height, &pixels, index as u64 + 1);
        let detections = output.detections.items.len();
        let solutions = output.solutions;
        // The pose stage alone, timed on this frame's detections.
        if detections > 0 {
            let start = std::time::Instant::now();
            let _ = timer.apply_solutions_into(
                eidos_aruco::TagCornersArgs {
                    detections: &output.detections,
                    corners: Some(&output.refined),
                    calibration: &camera.calibration(),
                },
                &mut timed,
            );
            solve_ns.push(start.elapsed().as_nanos() as f64 / 1000.0 / detections as f64);
        }
        detections_total += detections;
        solved_total += solutions.items.len();
        for solution in &solutions.items {
            if !finite(solution) {
                non_finite += 1;
                continue;
            }
            errors.push(solution.reprojection_error_px());
            ambiguities.push(solution.ambiguity());
            if let Some(alternative) = solution.solution.alternative {
                alternative_errors.push(alternative.rms_px);
            }
            let pose = solution.tag_pose();
            tracks.entry(solution.id).or_default().push((
                index,
                pose.translation,
                pose.rotation,
                solution.ambiguity(),
            ));
        }
    }
    let mut translation_steps = Vec::new();
    let mut rotation_steps = Vec::new();
    let mut second_differences = Vec::new();
    let mut flips = 0;
    let mut flips_ambiguous = 0;
    let mut consecutive = 0;
    for track in tracks.values() {
        for pair in track.windows(2) {
            let (fa, ta, ra, aa) = pair[0];
            let (fb, tb, rb, ab) = pair[1];
            if fb != fa + 1 {
                continue;
            }
            consecutive += 1;
            let step: f64 = ta
                .iter()
                .zip(&tb)
                .map(|(a, b)| (f64::from(*b) - f64::from(*a)).powi(2))
                .sum::<f64>()
                .sqrt();
            translation_steps.push(step * 1000.0);
            let angle = quaternion_angle_deg(ra, rb);
            rotation_steps.push(angle);
            if angle > 15.0 {
                flips += 1;
                if aa.max(ab) > 0.5 {
                    flips_ambiguous += 1;
                }
            }
        }
        for triple in track.windows(3) {
            let (f0, t0, _, _) = triple[0];
            let (f1, t1, _, _) = triple[1];
            let (f2, t2, _, _) = triple[2];
            if f1 != f0 + 1 || f2 != f1 + 1 {
                continue;
            }
            let second: f64 = (0..3)
                .map(|k| (f64::from(t2[k]) - 2.0 * f64::from(t1[k]) + f64::from(t0[k])).powi(2))
                .sum::<f64>()
                .sqrt();
            second_differences.push(second * 1000.0);
        }
    }
    println!(
        "video {path}: {frames} frames {width}x{height}, camera fx {} fy {} cx {} cy {} lens {:?}, tag {} m (ASSUMED calibration: plausibility only, not ground truth)",
        camera.fx, camera.fy, camera.cx, camera.cy, camera.lens, pose.tag_size_m
    );
    println!(
        "  detections {detections_total}, solved {solved_total}, unsolved {}, non-finite or out-of-range {non_finite}, tag ids {:?}",
        detections_total - solved_total,
        tracks.keys().collect::<Vec<_>>()
    );
    summary("reprojection error (best pose)", &mut errors, "px");
    summary(
        "reprojection error (alternative pose)",
        &mut alternative_errors,
        "px",
    );
    summary("ambiguity", &mut ambiguities, "");
    summary("pose stage time per tag", &mut solve_ns, "us");
    summary(
        "translation step, consecutive frames",
        &mut translation_steps,
        "mm",
    );
    summary(
        "rotation step, consecutive frames",
        &mut rotation_steps,
        "deg",
    );
    summary(
        "translation second difference (jitter)",
        &mut second_differences,
        "mm",
    );
    println!(
        "  rotation jumps > 15 deg between consecutive frames: {flips} of {consecutive} ({flips_ambiguous} with ambiguity > 0.5 on either side)"
    );
}

fn read_pgm(path: &std::path::Path) -> Option<(u32, u32, Vec<u8>)> {
    let bytes = std::fs::read(path).ok()?;
    let mut fields = Vec::new();
    let mut at = 0;
    while fields.len() < 4 {
        while bytes.get(at)?.is_ascii_whitespace() {
            at += 1;
        }
        let start = at;
        while !bytes.get(at)?.is_ascii_whitespace() {
            at += 1;
        }
        fields.push(String::from_utf8_lossy(&bytes[start..at]).into_owned());
    }
    if fields[0] != "P5" {
        return None;
    }
    let width: u32 = fields[1].parse().ok()?;
    let height: u32 = fields[2].parse().ok()?;
    let pixels = bytes
        .get(at + 1..at + 1 + (width * height) as usize)?
        .to_vec();
    Some((width, height, pixels))
}

fn stills(args: &[String]) {
    let dir = std::path::Path::new(&args[0]);
    let (pose, camera) = pose_config(&args[1..]);
    let mut host = compile(Dictionary::AprilTag16h5, pose, camera);
    let mut paths: Vec<_> = std::fs::read_dir(dir)
        .expect("dir")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "pgm"))
        .collect();
    paths.sort();
    let mut detections_total = 0;
    let mut solved_total = 0;
    let mut non_finite = 0;
    let mut errors = Vec::new();
    let mut ambiguities = Vec::new();
    let mut without_alternative = 0;
    for (index, path) in paths.iter().enumerate() {
        let Some((width, height, pixels)) = read_pgm(path) else {
            eprintln!("skipping {}", path.display());
            continue;
        };
        let output = run(&mut host, width, height, &pixels, index as u64 + 1);
        detections_total += output.detections.items.len();
        solved_total += output.solutions.items.len();
        for solution in &output.solutions.items {
            if !finite(solution) {
                non_finite += 1;
                continue;
            }
            errors.push(solution.reprojection_error_px());
            ambiguities.push(solution.ambiguity());
            if solution.solution.alternative.is_none() {
                without_alternative += 1;
            }
        }
    }
    println!(
        "stills {}: {} images, camera fx {} fy {} cx {} cy {} lens {:?}, tag {} m (ASSUMED calibration: robustness only, no ground truth)",
        dir.display(),
        paths.len(),
        camera.fx,
        camera.fy,
        camera.cx,
        camera.cy,
        camera.lens,
        pose.tag_size_m
    );
    println!(
        "  detections {detections_total}, solved {solved_total}, unsolved {}, non-finite or out-of-range {non_finite}, without an alternative pose {without_alternative}",
        detections_total - solved_total
    );
    summary("reprojection error (best pose)", &mut errors, "px");
    let ambiguous = ambiguities.iter().filter(|a| **a > 0.5).count();
    summary("ambiguity", &mut ambiguities, "");
    println!("  ambiguity > 0.5: {ambiguous}");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("video") if args.len() >= 11 => video(&args[2..]),
        Some("stills") if args.len() >= 9 => stills(&args[2..]),
        _ => eprintln!(
            "usage: pose_real_frames video <raw> <w> <h> <fx> <fy> <cx> <cy> <lens> <tag_m> | stills <dir> <fx> <fy> <cx> <cy> <lens> <tag_m>"
        ),
    }
}
