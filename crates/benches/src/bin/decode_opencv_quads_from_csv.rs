use std::{
    fs::{self, File},
    io::{BufReader, BufWriter, Read, Write},
    path::PathBuf,
};

use eidos_aruco::{
    ArucoDictionaryKind, ArucoQuad, ArucoQuads, BitGridSampleMode, BitGridSamplerConfig,
    DecodeQuadsArgs, QuadDetectionDecoder, QuadDetectionDecoderConfig, dictionary,
};
use eidos_core::{ColorSpace, FourCc, FrameLease, LumaFrame, MediaFormat, Resolution};
use eidos_geometry::PointI;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw = std::env::args().skip(1).collect::<Vec<_>>();
    let raw_gray = arg_value(&raw, "--raw-gray")
        .map(PathBuf::from)
        .ok_or("--raw-gray is required")?;
    let detections_csv = arg_value(&raw, "--detections-csv")
        .map(PathBuf::from)
        .ok_or("--detections-csv is required")?;
    let out = arg_value(&raw, "--out")
        .map(PathBuf::from)
        .ok_or("--out is required")?;
    let width = arg_value(&raw, "--width")
        .ok_or("--width is required")?
        .parse::<usize>()?;
    let height = arg_value(&raw, "--height")
        .ok_or("--height is required")?
        .parse::<usize>()?;
    let decode_threshold = arg_value(&raw, "--decode-threshold")
        .map(|value| value.parse())
        .transpose()?
        .unwrap_or(128);
    let decode_sample_mode = parse_decode_sample_mode(
        arg_value(&raw, "--decode-sample-mode")
            .unwrap_or_else(|| "point".to_string())
            .as_str(),
    )?;
    let decode_corrections = arg_value(&raw, "--decode-corrections")
        .map(|value| value.parse())
        .transpose()?;
    let dictionary_kind = parse_aruco_dictionary_kind(
        arg_value(&raw, "--dictionary")
            .unwrap_or_else(|| "apriltag36h11".to_string())
            .as_str(),
    )?;

    let detections = read_detection_rows(&detections_csv)?;
    let frame_bytes = width.saturating_mul(height);
    let mut reader = BufReader::new(File::open(raw_gray)?);
    let mut raw_frame = vec![0u8; frame_bytes];
    let mut frame = luma_frame(width, height)?;
    let dictionary = dictionary(dictionary_kind);
    let mut decoder = QuadDetectionDecoder::new_with_config(
        dictionary,
        QuadDetectionDecoderConfig {
            max_correction_bits: decode_corrections.unwrap_or(dictionary.max_correction_bits),
            sampler: BitGridSamplerConfig {
                marker_size: dictionary.marker_size,
                threshold: decode_threshold,
                border_bits: 1,
                sample_mode: decode_sample_mode,
            },
        },
    );
    let mut quads = ArucoQuads::default();
    let mut decoded = eidos_aruco::ArucoDetections::default();

    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut writer = BufWriter::new(File::create(out)?);
    writeln!(
        writer,
        "frame,opencv_index,opencv_id,decoded_count,decoded_ids"
    )?;

    for row in detections {
        reader.read_exact(&mut raw_frame)?;
        copy_gray_to_frame(&raw_frame, &mut frame)?;
        for (index, detection) in row.detections.iter().enumerate() {
            quads.items.clear();
            quads.items.push(ArucoQuad {
                corners: detection.corners,
            });
            decoder.apply_into(
                DecodeQuadsArgs {
                    frame: frame.as_frame(),
                    quads: &quads,
                },
                &mut decoded,
            )?;
            let ids = decoded
                .items
                .iter()
                .map(|detection| detection.id.to_string())
                .collect::<Vec<_>>()
                .join("|");
            writeln!(
                writer,
                "{},{},{},{},{}",
                row.frame,
                index,
                detection.id,
                decoded.items.len(),
                ids
            )?;
        }
    }

    Ok(())
}

#[derive(Clone)]
struct DetectionRow {
    frame: usize,
    detections: Vec<Detection>,
}

#[derive(Clone)]
struct Detection {
    id: u32,
    corners: [PointI; 4],
}

fn read_detection_rows(path: &PathBuf) -> Result<Vec<DetectionRow>, Box<dyn std::error::Error>> {
    let text = fs::read_to_string(path)?;
    let mut rows = Vec::new();
    for line in text.lines().skip(1) {
        let mut parts = line.splitn(4, ',');
        let frame = parts.next().ok_or("missing frame")?.parse::<usize>()?;
        let _count = parts.next().ok_or("missing detections")?;
        let ids = parts.next().unwrap_or("");
        let corners = parts.next().unwrap_or("");
        let ids = ids
            .split(';')
            .filter(|id| !id.is_empty())
            .map(str::parse::<u32>)
            .collect::<Result<Vec<_>, _>>()?;
        let corner_sets = corners
            .split(';')
            .filter(|corners| !corners.is_empty())
            .map(parse_corners)
            .collect::<Result<Vec<_>, _>>()?;
        let detections = ids
            .into_iter()
            .zip(corner_sets.into_iter())
            .map(|(id, corners)| Detection { id, corners })
            .collect();
        rows.push(DetectionRow { frame, detections });
    }
    Ok(rows)
}

fn parse_corners(text: &str) -> Result<[PointI; 4], Box<dyn std::error::Error>> {
    let points = text
        .split('|')
        .map(|point| {
            let mut parts = point.split(':');
            let x = parts.next().ok_or("missing x")?.parse::<f32>()?.round() as i32;
            let y = parts.next().ok_or("missing y")?.parse::<f32>()?.round() as i32;
            Ok(PointI { x, y })
        })
        .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?;
    if points.len() != 4 {
        return Err("expected four corners".into());
    }
    Ok([points[0], points[1], points[2], points[3]])
}

fn luma_frame(width: usize, height: usize) -> Result<LumaFrame, Box<dyn std::error::Error>> {
    let resolution = Resolution::new(width as u32, height as u32).ok_or("invalid resolution")?;
    let format = MediaFormat::new(FourCc::R8, resolution, ColorSpace::Unknown);
    Ok(LumaFrame::from_frame_unchecked(
        FrameLease::allocate_host_owned(format, 0)?,
    ))
}

fn copy_gray_to_frame(raw: &[u8], frame: &mut LumaFrame) -> Result<(), Box<dyn std::error::Error>> {
    let descriptor = frame.as_frame().descriptor();
    let width = descriptor.width as usize;
    let mut rows = frame.as_frame_mut().visible_rows_mut(0)?;
    rows.for_each_row_mut(|y, mut row| {
        row.data()[..width].copy_from_slice(&raw[y * width..y * width + width]);
    });
    Ok(())
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find_map(|pair| (pair[0] == name).then(|| pair[1].clone()))
}

fn parse_decode_sample_mode(value: &str) -> Result<BitGridSampleMode, Box<dyn std::error::Error>> {
    match value {
        "point" | "single" => Ok(BitGridSampleMode::Point),
        "cross5" | "cross-5" | "cross" => Ok(BitGridSampleMode::Cross5Mean),
        "mean3x3" | "mean-3x3" | "3x3" => Ok(BitGridSampleMode::Mean3x3),
        "mean3x3-otsu" | "mean3x3_otsu" | "otsu" => Ok(BitGridSampleMode::Mean3x3Otsu),
        "mean3x3-border" | "mean3x3_border" | "border-adaptive" | "border_adaptive" => {
            Ok(BitGridSampleMode::Mean3x3BorderAdaptive)
        }
        "mean3x3-border-sweep3" | "mean3x3_border_sweep3" | "border-sweep3"
        | "border_sweep3" => Ok(BitGridSampleMode::Mean3x3BorderSweep3),
        "mean3x3-minmax" | "mean3x3_minmax" | "minmax" | "min-max" => {
            Ok(BitGridSampleMode::Mean3x3MinMax)
        }
        "mean3x3-sweep5" | "mean3x3_sweep5" | "sweep5" | "threshold-sweep5" => {
            Ok(BitGridSampleMode::Mean3x3ThresholdSweep5)
        }
        "mean3x3-sweep7" | "mean3x3_sweep7" | "sweep7" | "threshold-sweep7" => {
            Ok(BitGridSampleMode::Mean3x3ThresholdSweep7)
        }
        "mean3x3-best-hamming" | "mean3x3_best_hamming" | "best-hamming" | "best_hamming" => {
            Ok(BitGridSampleMode::Mean3x3BestHamming)
        }
        _ => Err("--decode-sample-mode must be point, cross5, mean3x3, mean3x3-otsu, mean3x3-border, mean3x3-border-sweep3, mean3x3-minmax, mean3x3-sweep5, mean3x3-sweep7, or mean3x3-best-hamming".into()),
    }
}

fn parse_aruco_dictionary_kind(
    value: &str,
) -> Result<ArucoDictionaryKind, Box<dyn std::error::Error>> {
    match value.to_ascii_lowercase().replace(['_', '-'], "").as_str() {
        "apriltag16h5" | "tag16h5" | "16h5" => Ok(ArucoDictionaryKind::AprilTag16h5),
        "apriltag25h9" | "tag25h9" | "25h9" => Ok(ArucoDictionaryKind::AprilTag25h9),
        "apriltag36h10" | "tag36h10" | "36h10" => Ok(ArucoDictionaryKind::AprilTag36h10),
        "apriltag36h11" | "tag36h11" | "36h11" => Ok(ArucoDictionaryKind::AprilTag36h11),
        "aruco4x450" => Ok(ArucoDictionaryKind::Aruco4x4_50),
        "aruco4x4100" => Ok(ArucoDictionaryKind::Aruco4x4_100),
        "aruco4x4250" => Ok(ArucoDictionaryKind::Aruco4x4_250),
        "aruco4x41000" => Ok(ArucoDictionaryKind::Aruco4x4_1000),
        "aruco5x550" => Ok(ArucoDictionaryKind::Aruco5x5_50),
        "aruco5x5100" => Ok(ArucoDictionaryKind::Aruco5x5_100),
        "aruco5x5250" => Ok(ArucoDictionaryKind::Aruco5x5_250),
        "aruco5x51000" => Ok(ArucoDictionaryKind::Aruco5x5_1000),
        "aruco6x650" => Ok(ArucoDictionaryKind::Aruco6x6_50),
        "aruco6x6100" => Ok(ArucoDictionaryKind::Aruco6x6_100),
        "aruco6x6250" => Ok(ArucoDictionaryKind::Aruco6x6_250),
        "aruco6x61000" => Ok(ArucoDictionaryKind::Aruco6x6_1000),
        "aruco7x750" => Ok(ArucoDictionaryKind::Aruco7x7_50),
        "aruco7x7100" => Ok(ArucoDictionaryKind::Aruco7x7_100),
        "aruco7x7250" => Ok(ArucoDictionaryKind::Aruco7x7_250),
        "aruco7x71000" => Ok(ArucoDictionaryKind::Aruco7x7_1000),
        "arucooriginal" => Ok(ArucoDictionaryKind::ArucoOriginal),
        "arucomip36h12" | "mip36h12" => Ok(ArucoDictionaryKind::ArucoMip36h12),
        _ => Err("--dictionary must be a known ArUco/AprilTag dictionary".into()),
    }
}
