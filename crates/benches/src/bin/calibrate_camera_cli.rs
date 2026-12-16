//! Calibrates a camera from a planar target: the calibration session of the
//! `calibration.camera` node, on the same code, run over a raw video, an image
//! folder, or detected corners.
//!
//! ```text
//! calibrate_camera_cli SOURCE --size WIDTHxHEIGHT --target KIND [target flags]
//!     [--lens auto|pinhole|fisheye] [--prior FILE] [--max-views N]
//!     [--min-size PX] [--min-sharpness S] [--frames N]
//!     [--out calibration.json] [--report report.json]
//!
//! SOURCE: --raw A.raw[,B.raw...] (8-bit grey frames, back to back)
//!         --images DIR (PNG or JPEG, in name order, the size of --size)
//!         --corners FILE.jsonl (one JSON object per frame:
//!           {"tags": [{"id": 1, "corners": [[u, v], [u, v], [u, v], [u, v]]}]},
//!           corners in tag order: top-left, top-right, bottom-right, bottom-left)
//!
//! KIND chessboard: --cols N --rows N (inner corners) --square M
//!      charuco:   --squares-x N --squares-y N --square M --marker M --dict NAME
//!      tags:      --tag-size M --dict NAME [--layout FILE.json]
//! ```
//!
//! `--out` writes the `eidos:camera_calibration` JSON (the solve's
//! calibration, with its uncertainty, at the frame size); `--report` the
//! solve's report. Both are written when the solve has a fit; the report is
//! written either way. Without `--prior`, the lens is `auto` by held-out error.

use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};

use eidos_calibration::{
    CalibrationPointPair, PixelCoordinate, Point2, TargetSession, TargetView, square_object_corners,
};
use eidos_core::{
    BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FrameLease, FramePool, Layouts,
    MediaFormat, Resolution, layouts_from_slice, plane_layout_with_stride,
};
use eidos_daedalus::calibration::{
    CalibrationConfig, CalibrationTarget, TargetKind, camera_of, judge_views, layout_of, report_of,
    session_config, spec_of,
};
use eidos_daedalus::mapping::LensSetting;
use eidos_daedalus::types::{CameraPrior, KnownTagPoses};
use eidos_detectors::calibration_target::{LayoutTag, TargetDetector};

type BoxResult<T> = Result<T, Box<dyn std::error::Error>>;

#[derive(Clone, Copy, PartialEq)]
enum Source {
    Raw,
    Images,
    Corners,
}

struct Args {
    source: Source,
    inputs: Vec<PathBuf>,
    width: u32,
    height: u32,
    target: CalibrationTarget,
    lens: LensSetting,
    prior: Option<PathBuf>,
    max_views: u32,
    min_size: f64,
    min_sharpness: f64,
    frames: usize,
    out: Option<PathBuf>,
    report: Option<PathBuf>,
}

const USAGE: &str = "usage: calibrate_camera_cli (--raw A[,B] | --images DIR | --corners FILE) --size WxH --target chessboard|charuco|tags [flags]";

fn parse_args() -> BoxResult<Args> {
    let mut source = None;
    let mut inputs = Vec::new();
    let mut size = None;
    let mut target = CalibrationTarget::default();
    let mut kind = None;
    let mut lens = LensSetting::Auto;
    let mut prior = None;
    let mut max_views = 400u32;
    let mut min_size = 0.0f64;
    let mut min_sharpness = 0.0f64;
    let mut frames = usize::MAX;
    let mut out = None;
    let mut report = None;
    let mut layout = None;
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        let mut value = |name: &str| it.next().ok_or_else(|| format!("{name} needs a value"));
        match flag.as_str() {
            "--raw" => {
                source = Some(Source::Raw);
                inputs = value("--raw")?.split(',').map(PathBuf::from).collect();
            }
            "--images" => {
                source = Some(Source::Images);
                inputs = vec![PathBuf::from(value("--images")?)];
            }
            "--corners" => {
                source = Some(Source::Corners);
                inputs = vec![PathBuf::from(value("--corners")?)];
            }
            "--size" => {
                let v = value("--size")?;
                let (w, h) = v.split_once('x').ok_or("--size WIDTHxHEIGHT")?;
                size = Some((w.parse::<u32>()?, h.parse::<u32>()?));
            }
            "--target" => {
                kind = Some(match value("--target")?.as_str() {
                    "chessboard" => TargetKind::Chessboard,
                    "charuco" => TargetKind::Charuco,
                    "tags" => TargetKind::Tags,
                    other => return Err(format!("unknown target {other}").into()),
                });
            }
            "--cols" => target.cols = value("--cols")?.parse()?,
            "--rows" => target.rows = value("--rows")?.parse()?,
            "--squares-x" => target.squares_x = value("--squares-x")?.parse()?,
            "--squares-y" => target.squares_y = value("--squares-y")?.parse()?,
            "--square" => target.square_m = value("--square")?.parse()?,
            "--marker" => target.marker_m = value("--marker")?.parse()?,
            "--tag-size" => target.tag_size_m = value("--tag-size")?.parse()?,
            "--dict" => {
                let name = value("--dict")?;
                target.dictionary = serde_json::from_value(serde_json::Value::String(name))
                    .map_err(|_| "unknown --dict (e.g. apriltag_36h11, aruco_4x4_50)")?;
            }
            "--layout" => layout = Some(value("--layout")?),
            "--lens" => {
                lens = match value("--lens")?.as_str() {
                    "auto" => LensSetting::Auto,
                    "pinhole" => LensSetting::Pinhole,
                    "fisheye" => LensSetting::Fisheye,
                    other => return Err(format!("unknown lens {other}").into()),
                }
            }
            "--prior" => prior = Some(PathBuf::from(value("--prior")?)),
            "--max-views" => max_views = value("--max-views")?.parse()?,
            "--min-size" => min_size = value("--min-size")?.parse()?,
            "--min-sharpness" => min_sharpness = value("--min-sharpness")?.parse()?,
            "--frames" => frames = value("--frames")?.parse()?,
            "--out" => out = Some(PathBuf::from(value("--out")?)),
            "--report" => report = Some(PathBuf::from(value("--report")?)),
            other => return Err(format!("unknown argument {other}\n{USAGE}").into()),
        }
    }
    let source = source.ok_or(USAGE)?;
    let (width, height) = size.ok_or("--size WIDTHxHEIGHT is required")?;
    target.kind = kind.ok_or("--target is required")?;
    if let Some(path) = layout {
        let file: KnownTagPoses = serde_json::from_reader(BufReader::new(File::open(path)?))?;
        target.layout = Some(file);
    }
    Ok(Args {
        source,
        inputs,
        width,
        height,
        target,
        lens,
        prior,
        max_views,
        min_size,
        min_sharpness,
        frames,
        out,
        report,
    })
}

/// The camera prior of `path` (the file itself, or its `prior` object).
fn load_prior(path: &Path) -> BoxResult<CameraPrior> {
    let json: serde_json::Value = serde_json::from_reader(BufReader::new(File::open(path)?))?;
    let spec = json.get("prior").cloned().unwrap_or(json);
    Ok(serde_json::from_value(spec)?)
}

/// Reads the frames of a raw video or an image folder as grey leases.
struct Frames {
    source: Source,
    width: usize,
    height: usize,
    raw: Vec<BufReader<File>>,
    raw_current: usize,
    images: Vec<PathBuf>,
    next: usize,
    corners: Option<std::io::Lines<BufReader<File>>>,
    pool: FramePool,
    format: MediaFormat,
    layouts: Layouts,
}

impl Frames {
    fn open(args: &Args) -> BoxResult<Self> {
        let (width, height) = (args.width as usize, args.height as usize);
        let resolution = Resolution::new(args.width, args.height).ok_or("invalid resolution")?;
        let format = MediaFormat::new(
            FourCc::GREY,
            resolution,
            ColorSpace::Unknown,
            ColorRange::Unknown,
        );
        let layout = plane_layout_with_stride(resolution.width, resolution.height, width);
        let layouts = layouts_from_slice(&[layout])?;
        let mut frames = Self {
            source: args.source,
            width,
            height,
            raw: Vec::new(),
            raw_current: 0,
            images: Vec::new(),
            next: 0,
            corners: None,
            pool: FramePool::host(
                2,
                BufferSize::new((width * height).max(layout.len).max(1), 0),
            )?,
            format,
            layouts,
        };
        match args.source {
            Source::Raw => {
                for path in &args.inputs {
                    frames.raw.push(BufReader::with_capacity(
                        width * height * 2,
                        File::open(path)?,
                    ));
                }
            }
            Source::Images => {
                let mut paths: Vec<PathBuf> = fs::read_dir(&args.inputs[0])?
                    .filter_map(|e| e.ok().map(|e| e.path()))
                    .filter(|p| {
                        matches!(
                            p.extension()
                                .and_then(|e| e.to_str())
                                .map(str::to_lowercase)
                                .as_deref(),
                            Some("png" | "jpg" | "jpeg")
                        )
                    })
                    .collect();
                paths.sort();
                frames.images = paths;
            }
            Source::Corners => {
                frames.corners = Some(BufReader::new(File::open(&args.inputs[0])?).lines());
            }
        }
        Ok(frames)
    }

    /// The next frame as a one-plane grey lease and its half-size level, or `None` at the end.
    fn next_lease(&mut self) -> BoxResult<Option<(FrameLease, FrameLease)>> {
        let len = self.width * self.height;
        let id = self.next as u64;
        let mut frame = self
            .pool
            .acquire(FrameEntry::new(id, id, self.format, self.layouts))?;
        {
            let mut planes = frame.write().ok_or("frame not writable")?;
            let plane = planes.plane(0).ok_or("missing plane 0")?;
            let buf = &mut plane.data[..len];
            match self.source {
                Source::Raw => {
                    while self.raw_current < self.raw.len() {
                        if self.raw[self.raw_current].read_exact(buf).is_ok() {
                            break;
                        }
                        self.raw_current += 1;
                    }
                    if self.raw_current == self.raw.len() {
                        return Ok(None);
                    }
                }
                Source::Images => {
                    let Some(path) = self.images.get(self.next) else {
                        return Ok(None);
                    };
                    let grey = image::ImageReader::open(path)?.decode()?.to_luma8();
                    if grey.width() as usize != self.width || grey.height() as usize != self.height
                    {
                        return Err(format!(
                            "{} is {}x{}, --size says {}x{}",
                            path.display(),
                            grey.width(),
                            grey.height(),
                            self.width,
                            self.height
                        )
                        .into());
                    }
                    buf.copy_from_slice(grey.as_raw());
                }
                Source::Corners => return Ok(None),
            }
        }
        self.next += 1;
        let level = eidos_frame::pyramid::box_downscale_luma(&frame, 1)?;
        Ok(Some((frame, level)))
    }
}

/// The views of one line of a corners file: one view per tag (each tag its
/// own square, of `tag_size`), or with a layout one view of all the layout's
/// tags. Sharpness is not measured for corners; it is 1.
fn corner_views(
    line: &str,
    tag_size: f64,
    layout: Option<&[LayoutTag]>,
) -> BoxResult<Vec<TargetView>> {
    let json: serde_json::Value = serde_json::from_str(line)?;
    let mut views = Vec::new();
    let mut layout_points: Vec<CalibrationPointPair> = Vec::new();
    for tag in json["tags"].as_array().map_or(&[][..], Vec::as_slice) {
        let id = tag["id"].as_u64().ok_or("tag id")? as u32;
        let corners: Vec<PixelCoordinate> = tag["corners"]
            .as_array()
            .ok_or("tag corners")?
            .iter()
            .map(|c| PixelCoordinate {
                u: c[0].as_f64().unwrap_or(f64::NAN),
                v: c[1].as_f64().unwrap_or(f64::NAN),
            })
            .collect();
        if corners.len() != 4 {
            return Err("a tag has four corners".into());
        }
        match layout {
            None => {
                let object = square_object_corners(tag_size);
                let points = (0..4)
                    .map(|i| CalibrationPointPair {
                        object: Point2 {
                            x: object[i].x,
                            y: object[i].y,
                        },
                        image: Point2 {
                            x: corners[i].u,
                            y: corners[i].v,
                        },
                    })
                    .collect();
                views.push(TargetView {
                    tag: id,
                    points,
                    sharpness: 1.0,
                });
            }
            Some(layout) => {
                if let Some(t) = layout.iter().find(|t| t.id == id) {
                    layout_points.extend((0..4).map(|i| CalibrationPointPair {
                        object: t.corners[i],
                        image: Point2 {
                            x: corners[i].u,
                            y: corners[i].v,
                        },
                    }));
                }
            }
        }
    }
    if layout.is_some() && !layout_points.is_empty() {
        views.push(TargetView {
            tag: 0,
            points: layout_points,
            sharpness: 1.0,
        });
    }
    Ok(views)
}

fn run() -> BoxResult<()> {
    let args = parse_args()?;
    let config = CalibrationConfig {
        lens_model: args.lens,
        ..CalibrationConfig::default()
    };
    let spec = spec_of(&args.target).map_err(|e| format!("{e:?}"))?;
    let prior: Option<CameraPrior> = match &args.prior {
        Some(path) => Some(load_prior(path)?),
        None => None,
    };
    let settings = session_config(
        &config,
        Some(&args.target),
        prior.as_ref(),
        args.width,
        args.height,
    )
    .map_err(|e| format!("{e:?}"))?;
    // The view limits are the bench's own flags (the node's are fixed): a
    // zero minimum size keeps the target's automatic spacing.
    let mut settings = settings;
    settings.max_views = args.max_views as usize;
    settings.min_sharpness = args.min_sharpness;
    if args.min_size > 0.0 {
        settings.min_cell_px = args.min_size;
    }
    let mut session = TargetSession::new(settings);
    let mut detector = TargetDetector::new(spec);
    let layout_tags = match &args.target.layout {
        Some(layout) => Some(layout_of(layout).map_err(|e| format!("{e:?}"))?),
        None => None,
    };

    let mut frames = Frames::open(&args)?;
    let mut refusals = std::collections::BTreeMap::<&'static str, usize>::new();
    let (mut seen, mut kept) = (0usize, 0usize);
    let mut corner_lines = frames.corners.take();
    loop {
        if seen >= args.frames {
            break;
        }
        let found: Vec<TargetView> = match args.source {
            Source::Corners => {
                let Some(lines) = corner_lines.as_mut() else {
                    break;
                };
                let Some(line) = lines.next() else {
                    break;
                };
                corner_views(&line?, args.target.tag_size_m, layout_tags.as_deref())?
            }
            _ => {
                let Some((frame, level)) = frames.next_lease()? else {
                    break;
                };
                detector
                    .detect(&frame, &level)
                    .map_err(|e| format!("{e:?}"))?
            }
        };
        let (view, _) = judge_views(&mut session, &found, true, Default::default());
        seen += 1;
        if view.accepted {
            kept += 1;
        } else if let Some(reason) = view.reason.as_deref() {
            let name: &'static str = match reason {
                "not_detected" => "not_detected",
                "too_few_corners" => "too_few_corners",
                "too_small" => "too_small",
                "blurry" => "blurry",
                "degenerate" => "degenerate",
                "duplicate_pose" => "duplicate_pose",
                _ => "redundant",
            };
            *refusals.entry(name).or_default() += 1;
        }
    }
    println!(
        "frames {seen}, views kept {kept} (store {}), refused {refusals:?}",
        session.views()
    );
    let coverage = session.coverage();
    println!(
        "coverage: {} of 64 cells, tilt max {:.1} deg, spread {:.1} deg",
        coverage.cells,
        session.tilt().max_deg,
        session.tilt().spread_deg
    );

    match session.solve() {
        Ok(solution) => {
            let camera = camera_of(&solution, args.width, args.height);
            let report = report_of(&solution, args.width, args.height);
            let k = solution.calibration.intrinsics;
            let d = solution.calibration.distortion;
            println!(
                "lens {} ({}), fx {:.2} fy {:.2} cx {:.2} cy {:.2}, distortion k1 {:.4} k2 {:.4} k3 {:.4} p1 {:.5} p2 {:.5}",
                report.lens,
                report.lens_source,
                k.fx,
                k.fy,
                k.cx,
                k.cy,
                d.k1,
                d.k2,
                d.k3,
                d.p1,
                d.p2
            );
            println!(
                "rms {:.3} px, held-out {:?} px, focal sigma {:?}, principal sigma {:?} px, pass {}",
                report.rms_px,
                report.held_out_px,
                report.focal_sigma,
                report.principal_sigma_px,
                report.pass
            );
            for reason in &report.reasons {
                println!("  refused: {reason}");
            }
            if let Some(out) = &args.out {
                fs::write(out, serde_json::to_string_pretty(&camera)?)?;
                println!("wrote {}", out.display());
            }
            if let Some(path) = &args.report {
                fs::write(path, serde_json::to_string_pretty(&report)?)?;
                println!("wrote {}", path.display());
            }
        }
        Err(error) => {
            println!("no fit: {error}");
            if let Some(path) = &args.report {
                let report = eidos_daedalus::calibration::CalibrationReport {
                    error: Some(error),
                    ..Default::default()
                };
                fs::write(path, serde_json::to_string_pretty(&report)?)?;
                println!("wrote {}", path.display());
            }
        }
    }
    Ok(())
}

fn main() -> BoxResult<()> {
    run()
}
