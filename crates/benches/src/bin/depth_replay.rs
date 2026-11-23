//! Dense depth maps for keyframes of a recorded single-camera video, from
//! the camera poses `tag_map_replay` solved for it.
//!
//! ```text
//! depth_replay MAP.json RAW[,RAW...] [--keyframes N] [--neighbours K]
//!     [--scale 1|2] [--planes D] [--paths 4|8] [--range NEAR,FAR]
//!     [--out DIR] [--frame F] [--p1 P] [--p2 P] [--census R] [--box R]
//!     [--best K] [--margin M] [--agree-px P] [--agree-depth D]
//! ```
//!
//! `MAP.json` is `tag_map_replay`'s output: the intrinsics (pinhole or
//! fisheye), the smoothed per-frame poses and the sparse point cloud. The
//! frames are tight GREY at the map's `width x height`, numbered across the
//! raw files in order.
//!
//! 1. `N` keyframes are spread over the confidently posed frames.
//! 2. Each keyframe gets `K` neighbours among the posed frames within 60
//!    frames of it: baselines of 3 to 40 cm, looking within 25 degrees of
//!    the keyframe, spread from the shortest baseline to the longest.
//! 3. The depth range is the sparse cloud's depths in the keyframe (2nd to
//!    98th percentile, widened by a quarter), unless `--range` gives it.
//! 4. The frames are halved (`--scale 2`, the default) and `PlaneSweep`
//!    runs on them: inverse-depth planes, census costs of the best two
//!    neighbours, SGM.
//! 5. The keyframe's first two neighbours get depth maps the same way, and
//!    the keyframe's map keeps the depths that one of them agrees with
//!    (`ConsistencyFilter`, within 2 px and 5 % by default).
//!
//! Per keyframe it prints the coverage (pixels with a depth) before and
//! after the consistency check and the time of each step (`--frame` runs
//! only the first posed frame from F; the other flags set the
//! `PlaneSweepConfig` settings), and with `--out`
//! writes the depth (16-bit PGM, millimetres, 0 for none; `raw_` before
//! the consistency check), the confidence
//! (16-bit PGM, `65535 * margin`) and the frame itself (8-bit PGM).
use eidos_frame::BorrowedLuma;
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::time::Instant;

use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, Point3,
    RotationMatrix3, Se3Transform, Translation3, project_camera_point_checked, se3_inverse,
    transform_point,
};
use eidos_core::{BufferPool, ColorSpace, FourCc, FrameLease, FrameMeta, MediaFormat, Resolution};
use eidos_depth::{
    ConsistencyConfig, ConsistencyFilter, DepthMap, PlaneSweep, PlaneSweepConfig, PosedDepth,
    SgmPaths, SweepView, downsample_half, half_calibration,
};
use eidos_io::{PnmEncoding, write_pnm};

type BoxError = Box<dyn std::error::Error>;

struct Args {
    map: String,
    raws: Vec<String>,
    keyframes: usize,
    neighbours: usize,
    scale: usize,
    planes: usize,
    paths: SgmPaths,
    range: Option<(f64, f64)>,
    out: Option<PathBuf>,
    sweep: PlaneSweepConfig,
    consistency: ConsistencyConfig,
    min_baseline: f64,
    only: Option<usize>,
}

fn parse_args() -> Result<Args, BoxError> {
    let mut it = std::env::args().skip(1);
    let usage = "usage: depth_replay MAP.json RAW[,RAW...] [--keyframes N] [--neighbours K] \
                 [--scale 1|2] [--planes D] [--paths 4|8] [--range NEAR,FAR] [--out DIR]";
    let map = it.next().ok_or(usage)?;
    let raws = it
        .next()
        .ok_or(usage)?
        .split(',')
        .map(str::to_owned)
        .collect();
    let mut args = Args {
        map,
        raws,
        keyframes: 4,
        neighbours: 4,
        scale: 2,
        planes: 96,
        paths: SgmPaths::Eight,
        range: None,
        out: None,
        sweep: PlaneSweepConfig::default(),
        // Looser than the library default: on the recorded video the
        // depths of different keyframes spread by a few percent.
        consistency: ConsistencyConfig {
            max_reprojection_px: 2.0,
            max_relative_depth: 0.05,
            min_views: 1,
        },
        min_baseline: 0.03,
        only: None,
    };
    while let Some(flag) = it.next() {
        let value = it.next().ok_or(usage)?;
        match flag.as_str() {
            "--keyframes" => args.keyframes = value.parse()?,
            "--neighbours" => args.neighbours = value.parse()?,
            "--scale" => args.scale = value.parse()?,
            "--planes" => args.planes = value.parse()?,
            "--paths" => {
                args.paths = match value.as_str() {
                    "4" => SgmPaths::Four,
                    "8" => SgmPaths::Eight,
                    _ => return Err("--paths is 4 or 8".into()),
                }
            }
            "--range" => {
                let (a, b) = value.split_once(',').ok_or("--range NEAR,FAR")?;
                args.range = Some((a.parse()?, b.parse()?));
            }
            "--out" => args.out = Some(PathBuf::from(value)),
            "--p1" => args.sweep.p1 = value.parse()?,
            "--p2" => args.sweep.p2 = value.parse()?,
            "--census" => args.sweep.census_radius = value.parse()?,
            "--box" => args.sweep.cost_radius = value.parse()?,
            "--best" => args.sweep.best_views = value.parse()?,
            "--margin" => args.sweep.min_margin = value.parse()?,
            "--frame" => args.only = Some(value.parse()?),
            "--min-baseline" => args.min_baseline = value.parse()?,
            "--agree-px" => args.consistency.max_reprojection_px = value.parse()?,
            "--agree-depth" => args.consistency.max_relative_depth = value.parse()?,
            _ => return Err(usage.into()),
        }
    }
    if !matches!(args.scale, 1 | 2) || args.keyframes == 0 || args.neighbours == 0 {
        return Err("--scale is 1 or 2; --keyframes and --neighbours are positive".into());
    }
    Ok(args)
}

/// Frames of the input files, by index across them.
struct Frames {
    readers: Vec<BufReader<File>>,
    counts: Vec<usize>,
    size: usize,
}

impl Frames {
    fn open(raws: &[String], size: usize) -> Result<Self, BoxError> {
        let mut readers = Vec::new();
        let mut counts = Vec::new();
        for path in raws {
            let file = File::open(path)?;
            counts.push(file.metadata()?.len() as usize / size);
            readers.push(BufReader::with_capacity(size, file));
        }
        Ok(Self {
            readers,
            counts,
            size,
        })
    }

    fn read(&mut self, mut index: usize, pixels: &mut Vec<u8>) -> Result<(), BoxError> {
        pixels.resize(self.size, 0);
        for (reader, &count) in self.readers.iter_mut().zip(&self.counts) {
            if index < count {
                reader.seek(SeekFrom::Start((index * self.size) as u64))?;
                reader.read_exact(pixels)?;
                return Ok(());
            }
            index -= count;
        }
        Err("frame out of range".into())
    }
}

struct Posed {
    frame: usize,
    pose: Se3Transform,
}

fn number(value: &serde_json::Value) -> Result<f64, BoxError> {
    value.as_f64().ok_or_else(|| "expected a number".into())
}

/// What `depth_replay` reads from the map: the camera, the frame size,
/// the confident poses and the sparse cloud.
struct Recording {
    calibration: CameraCalibration,
    width: usize,
    height: usize,
    posed: Vec<Posed>,
    points: Vec<Point3>,
}

fn load_map(path: &str) -> Result<Recording, BoxError> {
    let json: serde_json::Value = serde_json::from_reader(BufReader::new(File::open(path)?))?;
    let camera = &json["camera"];
    let k = camera["k"].as_array().ok_or("camera.k")?;
    let coefficient = |i: usize| k.get(i).map_or(Ok(0.0), number);
    let lens = match json["lens"].as_str() {
        Some("Fisheye") => LensModel::Fisheye,
        Some("Pinhole") => LensModel::Pinhole,
        _ => return Err("lens is Fisheye or Pinhole".into()),
    };
    let distortion = match lens {
        LensModel::Fisheye => DistortionCoefficients {
            k1: coefficient(0)?,
            k2: coefficient(1)?,
            k3: coefficient(2)?,
            k4: coefficient(3)?,
            ..DistortionCoefficients::default()
        },
        // OpenCV's order: k1, k2, p1, p2, k3, k4, k5, k6.
        LensModel::Pinhole => DistortionCoefficients {
            k1: coefficient(0)?,
            k2: coefficient(1)?,
            p1: coefficient(2)?,
            p2: coefficient(3)?,
            k3: coefficient(4)?,
            k4: coefficient(5)?,
            k5: coefficient(6)?,
            k6: coefficient(7)?,
        },
    };
    let calibration = CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: number(&camera["fx"])?,
            fy: number(&camera["fy"])?,
            cx: number(&camera["cx"])?,
            cy: number(&camera["cy"])?,
            skew: 0.0,
        },
        distortion,
        undistort_iters: 10,
        lens_model: lens,
    };
    let width = json["width"].as_u64().ok_or("width")? as usize;
    let height = json["height"].as_u64().ok_or("height")? as usize;
    let mut posed = Vec::new();
    for entry in json["smoothed"].as_array().ok_or("smoothed")? {
        let used = entry["used"].as_array().map_or(0, Vec::len);
        let ambiguity = entry["ambiguity"].as_f64().unwrap_or(1.0);
        // The poses tag_map_replay calls confident.
        if used < 2 && ambiguity >= 0.3 {
            continue;
        }
        let rows = entry["rotation"].as_array().ok_or("rotation")?;
        let mut m = [[0.0; 3]; 3];
        for (i, row) in rows.iter().enumerate().take(3) {
            for (j, value) in row
                .as_array()
                .ok_or("rotation row")?
                .iter()
                .enumerate()
                .take(3)
            {
                m[i][j] = number(value)?;
            }
        }
        let p = entry["position"].as_array().ok_or("position")?;
        posed.push(Posed {
            frame: entry["frame"].as_u64().ok_or("frame")? as usize,
            pose: Se3Transform {
                rotation: RotationMatrix3 { m },
                translation: Translation3 {
                    x: number(&p[0])?,
                    y: number(&p[1])?,
                    z: number(&p[2])?,
                },
            },
        });
    }
    let mut points = Vec::new();
    for point in json["points"].as_array().map_or(&[][..], Vec::as_slice) {
        let p = point.as_array().ok_or("point")?;
        points.push(Point3 {
            x: number(&p[0])?,
            y: number(&p[1])?,
            z: number(&p[2])?,
        });
    }
    Ok(Recording {
        calibration,
        width,
        height,
        posed,
        points,
    })
}

fn centre(pose: &Se3Transform) -> [f64; 3] {
    [pose.translation.x, pose.translation.y, pose.translation.z]
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// The angle between two cameras' optical axes, in degrees.
fn axis_angle(a: &Se3Transform, b: &Se3Transform) -> f64 {
    let dot: f64 = (0..3)
        .map(|i| a.rotation.m[i][2] * b.rotation.m[i][2])
        .sum();
    dot.clamp(-1.0, 1.0).acos().to_degrees()
}

/// Up to `count` neighbours of posed frame `key`, spread over the baselines.
fn neighbours_of(posed: &[Posed], key: usize, count: usize, min_baseline: f64) -> Vec<usize> {
    let k = &posed[key];
    let mut candidates: Vec<(f64, usize)> = posed
        .iter()
        .enumerate()
        .filter(|&(i, p)| {
            let baseline = distance(centre(&p.pose), centre(&k.pose));
            i != key
                && p.frame.abs_diff(k.frame) <= 60
                && (min_baseline..=0.4).contains(&baseline)
                && axis_angle(&p.pose, &k.pose) < 25.0
        })
        .map(|(i, p)| (distance(centre(&p.pose), centre(&k.pose)), i))
        .collect();
    candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
    if candidates.len() <= count {
        return candidates.into_iter().map(|(_, i)| i).collect();
    }
    (0..count)
        .map(|j| candidates[j * (candidates.len() - 1) / (count - 1).max(1)].1)
        .collect()
}

/// The depth range of the sparse cloud in the camera at `pose`.
fn cloud_range(
    points: &[Point3],
    pose: &Se3Transform,
    calibration: &CameraCalibration,
    width: usize,
    height: usize,
) -> Option<(f64, f64)> {
    let camera_from_reference = se3_inverse(*pose);
    let mut depths: Vec<f64> = points
        .iter()
        .map(|&p| transform_point(&camera_from_reference, p))
        .filter(|p| {
            project_camera_point_checked(*p, calibration).is_some_and(|px| {
                px.u >= 0.0 && px.v >= 0.0 && px.u < width as f64 && px.v < height as f64
            })
        })
        .map(|p| p.z)
        .collect();
    if depths.len() < 20 {
        return None;
    }
    depths.sort_by(f64::total_cmp);
    let near = depths[depths.len() / 50];
    let far = depths[depths.len() * 49 / 50];
    Some(((near * 0.75).max(0.1), far * 1.25))
}

/// A frame at the matching resolution.
fn load(
    frames: &mut Frames,
    frame: usize,
    scale: usize,
    width: usize,
    height: usize,
    raw: &mut Vec<u8>,
) -> Result<Vec<u8>, BoxError> {
    frames.read(frame, raw)?;
    if scale == 1 {
        return Ok(raw.clone());
    }
    let mut half = Vec::new();
    downsample_half(BorrowedLuma::tight_grey(raw, width, height)?, &mut half)?;
    Ok(half)
}

fn write_pgm16(
    path: &PathBuf,
    width: usize,
    height: usize,
    samples: &[u16],
) -> Result<(), BoxError> {
    let bytes: Vec<u8> = samples.iter().flat_map(|v| v.to_le_bytes()).collect();
    let pool = BufferPool::with_limits(1, bytes.len(), 1);
    let mut buffer = pool.lease();
    buffer.resize(bytes.len());
    buffer.as_mut_slice().copy_from_slice(&bytes);
    let format = MediaFormat::new(
        FourCc::R16,
        ColorRange::Unknown,
        Resolution::new(width as u32, height as u32).ok_or("size")?,
        ColorSpace::Unknown,
    );
    let lease = FrameLease::single_plane(FrameMeta::new(format, 0), buffer, bytes.len(), width * 2);
    let mut file = BufWriter::new(File::create(path)?);
    write_pnm(&lease, PnmEncoding::Binary, &mut file)?;
    file.flush()?;
    Ok(())
}

fn main() -> Result<(), BoxError> {
    let args = parse_args()?;
    let Recording {
        calibration,
        width,
        height,
        posed,
        points,
    } = load_map(&args.map)?;
    let mut frames = Frames::open(&args.raws, width * height)?;
    let (camera, w, h) = if args.scale == 2 {
        (half_calibration(&calibration), width / 2, height / 2)
    } else {
        (calibration, width, height)
    };
    if let Some(dir) = &args.out {
        std::fs::create_dir_all(dir)?;
    }
    let mut out = std::io::stdout().lock();
    writeln!(
        out,
        "{} posed frames, {} cloud points; matching at {w}x{h}, {} planes, {:?} paths",
        posed.len(),
        points.len(),
        args.planes,
        args.paths
    )?;
    // Keyframes spread over the posed frames, skipping the ends.
    let keys: Vec<usize> = match args.only {
        Some(frame) => vec![
            posed
                .iter()
                .position(|p| p.frame >= frame)
                .ok_or("--frame")?,
        ],
        None => (0..args.keyframes)
            .map(|i| (i + 1) * posed.len() / (args.keyframes + 1))
            .collect(),
    };
    let mut sweep = PlaneSweep::default();
    let mut filter = ConsistencyFilter::new(args.consistency);
    let mut raw = Vec::new();
    let mut agreeing = Vec::new();
    let mut totals = (0.0, 0.0, 0usize);
    for &key in &keys {
        let k = &posed[key];
        let neighbours = neighbours_of(&posed, key, args.neighbours, args.min_baseline);
        if neighbours.len() < 2 {
            writeln!(out, "frame {}: too few neighbours, skipped", k.frame)?;
            continue;
        }
        let range = args
            .range
            .or_else(|| cloud_range(&points, &k.pose, &calibration, width, height))
            .unwrap_or((0.3, 10.0));
        sweep.set_config(PlaneSweepConfig {
            min_depth: range.0,
            max_depth: range.1,
            planes: args.planes,
            paths: Some(args.paths),
            ..args.sweep
        });
        // The keyframe's map, then those of its first two neighbours.
        let mut ids = vec![key];
        ids.extend(neighbours.iter().take(2));
        let mut maps: Vec<DepthMap> = Vec::new();
        let mut sweep_seconds = Vec::new();
        // Every frame this keyframe uses, by posed index.
        let mut images: Vec<(usize, Vec<u8>)> = Vec::new();
        for &i in std::iter::once(&key).chain(&neighbours) {
            images.push((
                i,
                load(
                    &mut frames,
                    posed[i].frame,
                    args.scale,
                    width,
                    height,
                    &mut raw,
                )?,
            ));
        }
        let image_of =
            |i: usize| -> &[u8] { &images.iter().find(|(j, _)| *j == i).expect("loaded").1 };
        for &reference in &ids {
            // The reference's own neighbours: the keyframe's set, with the
            // keyframe in place of the reference.
            let others: Vec<usize> = std::iter::once(key)
                .chain(neighbours.iter().copied())
                .filter(|&i| i != reference)
                .collect();
            let views: Vec<SweepView<'_>> = others
                .iter()
                .map(|&i| {
                    Ok(SweepView {
                        image: BorrowedLuma::tight_grey(image_of(i), w, h)?,
                        reference_from_camera: posed[i].pose,
                    })
                })
                .collect::<Result<_, BoxError>>()?;
            let view = SweepView {
                image: BorrowedLuma::tight_grey(image_of(reference), w, h)?,
                reference_from_camera: posed[reference].pose,
            };
            let mut map = DepthMap::new();
            let start = Instant::now();
            sweep.compute(&camera, view, &views, &mut map)?;
            sweep_seconds.push(start.elapsed().as_secs_f64());
            maps.push(map);
        }
        let before = maps[0].coverage();
        let unfiltered = maps[0].clone();
        let (first, rest) = maps.split_at_mut(1);
        let others: Vec<PosedDepth<'_>> = rest
            .iter()
            .zip(&ids[1..])
            .map(|(map, &i)| PosedDepth {
                map,
                reference_from_camera: posed[i].pose,
            })
            .collect();
        let start = Instant::now();
        filter.apply(&camera, &mut first[0], k.pose, &others, &mut agreeing)?;
        let filter_seconds = start.elapsed().as_secs_f64();
        let map = &first[0];
        let after = map.coverage();
        let baselines: Vec<String> = neighbours
            .iter()
            .map(|&i| {
                format!(
                    "{:.0}",
                    100.0 * distance(centre(&posed[i].pose), centre(&k.pose))
                )
            })
            .collect();
        writeln!(
            out,
            "frame {:4}: {} neighbours (baselines {} cm), range {:.2}..{:.2} m, \
             coverage {:.1} % -> {:.1} % consistent, sweep {:.0} ms (median of {}), check {:.0} ms",
            k.frame,
            neighbours.len(),
            baselines.join("/"),
            range.0,
            range.1,
            100.0 * before,
            100.0 * after,
            1e3 * median(&mut sweep_seconds.clone()),
            sweep_seconds.len(),
            1e3 * filter_seconds,
        )?;
        totals.0 += median(&mut sweep_seconds);
        totals.1 += after;
        totals.2 += 1;
        if let Some(dir) = &args.out {
            let millimetres: Vec<u16> = map
                .depth
                .iter()
                .map(|&d| (d * 1000.0).round().clamp(0.0, 65535.0) as u16)
                .collect();
            write_pgm16(
                &dir.join(format!("depth_{:04}.pgm", k.frame)),
                w,
                h,
                &millimetres,
            )?;
            let millimetres: Vec<u16> = unfiltered
                .depth
                .iter()
                .map(|&d| (d * 1000.0).round().clamp(0.0, 65535.0) as u16)
                .collect();
            write_pgm16(
                &dir.join(format!("raw_{:04}.pgm", k.frame)),
                w,
                h,
                &millimetres,
            )?;
            let confidence: Vec<u16> = map
                .confidence
                .iter()
                .map(|&c| (c * 65535.0).round().clamp(0.0, 65535.0) as u16)
                .collect();
            write_pgm16(
                &dir.join(format!("confidence_{:04}.pgm", k.frame)),
                w,
                h,
                &confidence,
            )?;
            let mut grey =
                BufWriter::new(File::create(dir.join(format!("frame_{:04}.pgm", k.frame)))?);
            write!(grey, "P5\n{w} {h}\n255\n")?;
            grey.write_all(image_of(key))?;
        }
    }
    if totals.2 > 0 {
        writeln!(
            out,
            "mean over {} keyframes: sweep {:.0} ms, consistent coverage {:.1} %",
            totals.2,
            1e3 * totals.0 / totals.2 as f64,
            100.0 * totals.1 / totals.2 as f64
        )?;
    }
    Ok(())
}

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}
