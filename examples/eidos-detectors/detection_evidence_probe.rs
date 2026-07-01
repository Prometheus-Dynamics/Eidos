#![allow(clippy::print_stdout)]

use eidos::aruco::{
    ArucoDictionaryKind, ArucoQuad, PointI, detection_grid_evidence_score, dictionary, quad_area,
};
use std::{env, error::Error, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse()?;
    let lookup = dictionary(ArucoDictionaryKind::AprilTag16h5).compact_lookup_table();
    let mut reader = csv::Reader::from_path(&args.detections)?;
    println!(
        "label,index,id,rotation,hamming,total,border,p10,median,area,bbox_w,bbox_h,aspect_x100,cx_x100,cy_x100"
    );
    for row in reader.records() {
        let row = row?;
        let label = row.get(0).unwrap_or_default();
        if !args.labels.is_empty() && !args.labels.iter().any(|wanted| wanted == label) {
            continue;
        }
        let raw = args.frame_dir.join(format!("{label}.gray.raw"));
        let data = fs::read(raw)?;
        let quad = ArucoQuad {
            corners: [
                PointI {
                    x: parse_i32(&row, 5)?,
                    y: parse_i32(&row, 6)?,
                },
                PointI {
                    x: parse_i32(&row, 7)?,
                    y: parse_i32(&row, 8)?,
                },
                PointI {
                    x: parse_i32(&row, 9)?,
                    y: parse_i32(&row, 10)?,
                },
                PointI {
                    x: parse_i32(&row, 11)?,
                    y: parse_i32(&row, 12)?,
                },
            ],
        };
        let id = parse_u32(&row, 2)?;
        let rotation = parse_u8(&row, 3)?;
        let hamming = parse_u8(&row, 4)?;
        let score = detection_grid_evidence_score(
            &data,
            args.width,
            args.height,
            quad,
            id,
            rotation,
            &lookup,
        );
        let (min_x, max_x, min_y, max_y) = quad_bounds(quad);
        let bbox_w = max_x.saturating_sub(min_x).max(1);
        let bbox_h = max_y.saturating_sub(min_y).max(1);
        let aspect_x100 = bbox_w.max(bbox_h).saturating_mul(100) / bbox_w.min(bbox_h).max(1);
        let (cx_x100, cy_x100) = quad_center_x100(quad);
        println!(
            "{},{},{},{},{},{},{},{},{},{:.1},{},{},{},{},{}",
            label,
            row.get(1).unwrap_or_default(),
            id,
            rotation,
            hamming,
            score.total_correct,
            score.border_correct,
            score.p10_margin2,
            score.median_margin2,
            quad_area(&quad),
            bbox_w,
            bbox_h,
            aspect_x100,
            cx_x100,
            cy_x100
        );
    }
    Ok(())
}

fn parse_i32(row: &csv::StringRecord, index: usize) -> Result<i32, Box<dyn Error>> {
    Ok(row.get(index).ok_or("missing field")?.parse()?)
}

fn parse_u32(row: &csv::StringRecord, index: usize) -> Result<u32, Box<dyn Error>> {
    Ok(row.get(index).ok_or("missing field")?.parse()?)
}

fn parse_u8(row: &csv::StringRecord, index: usize) -> Result<u8, Box<dyn Error>> {
    Ok(row.get(index).ok_or("missing field")?.parse()?)
}

fn quad_bounds(quad: ArucoQuad) -> (i32, i32, i32, i32) {
    let mut min_x = i32::MAX;
    let mut max_x = i32::MIN;
    let mut min_y = i32::MAX;
    let mut max_y = i32::MIN;
    for point in quad.corners {
        min_x = min_x.min(point.x);
        max_x = max_x.max(point.x);
        min_y = min_y.min(point.y);
        max_y = max_y.max(point.y);
    }
    (min_x, max_x, min_y, max_y)
}

fn quad_center_x100(quad: ArucoQuad) -> (i32, i32) {
    let mut sx = 0i32;
    let mut sy = 0i32;
    for point in quad.corners {
        sx = sx.saturating_add(point.x);
        sy = sy.saturating_add(point.y);
    }
    (sx.saturating_mul(25), sy.saturating_mul(25))
}

struct Args {
    detections: PathBuf,
    frame_dir: PathBuf,
    width: usize,
    height: usize,
    labels: Vec<String>,
}

impl Args {
    fn parse() -> Result<Self, Box<dyn Error>> {
        let mut detections = None;
        let mut frame_dir = None;
        let mut width = None;
        let mut height = None;
        let mut labels = Vec::new();
        let mut args = env::args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--detections" => detections = args.next().map(PathBuf::from),
                "--frame-dir" => frame_dir = args.next().map(PathBuf::from),
                "--raw-luma" => {
                    let value = args.next().ok_or("--raw-luma needs WIDTHxHEIGHT")?;
                    let (w, h) = value
                        .split_once('x')
                        .ok_or("--raw-luma needs WIDTHxHEIGHT")?;
                    width = Some(w.parse()?);
                    height = Some(h.parse()?);
                }
                "--label" => labels.push(args.next().ok_or("--label needs a value")?),
                _ => return Err(format!("unknown argument: {arg}").into()),
            }
        }
        Ok(Self {
            detections: detections.ok_or("--detections is required")?,
            frame_dir: frame_dir.ok_or("--frame-dir is required")?,
            width: width.ok_or("--raw-luma is required")?,
            height: height.ok_or("--raw-luma is required")?,
            labels,
        })
    }
}
