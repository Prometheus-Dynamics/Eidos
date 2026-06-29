use std::{
    fs::{self, File},
    io::{BufReader, BufWriter, Read, Write},
    path::PathBuf,
};

use eidos_aruco::{
    ArucoDictionaryKind, ArucoQuad, ArucoQuads, BitGridSampleMode, BitGridSamplerConfig,
    DecodeQuadsArgs, PointI, QuadDetectionDecoder, QuadDetectionDecoderConfig, dictionary,
    variant_grid_evidence_passes,
};
use eidos_core::{ColorSpace, FourCc, FrameLease, LumaFrame, MediaFormat, Resolution};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw = std::env::args().skip(1).collect::<Vec<_>>();
    let raw_gray = arg_path(&raw, "--raw-gray")?;
    let quads_csv = arg_path(&raw, "--quads-csv")?;
    let out = arg_path(&raw, "--out")?;
    let label = arg_value(&raw, "--label").ok_or("--label is required")?;
    let width = arg_value(&raw, "--width")
        .ok_or("--width is required")?
        .parse::<usize>()?;
    let height = arg_value(&raw, "--height")
        .ok_or("--height is required")?
        .parse::<usize>()?;
    let modes = arg_value(&raw, "--modes")
        .unwrap_or_else(|| "mean3x3-best-hamming,mean3x3-minmax,mean3x3-sweep7,point".to_string())
        .split(',')
        .map(parse_decode_sample_mode)
        .collect::<Result<Vec<_>, _>>()?;
    let corrections = arg_value(&raw, "--corrections")
        .unwrap_or_else(|| "0,1".to_string())
        .split(',')
        .map(str::parse::<u8>)
        .collect::<Result<Vec<_>, _>>()?;
    let scales_x100 = arg_value(&raw, "--scales-x100")
        .unwrap_or_else(|| "100".to_string())
        .split(',')
        .map(str::parse::<i32>)
        .collect::<Result<Vec<_>, _>>()?;
    let offsets = arg_value(&raw, "--offsets")
        .unwrap_or_else(|| "0".to_string())
        .split(',')
        .map(str::parse::<i32>)
        .collect::<Result<Vec<_>, _>>()?;

    let quads = read_quads(&quads_csv, &label)?;
    let mut frame_bytes = vec![0u8; width.saturating_mul(height)];
    BufReader::new(File::open(&raw_gray)?).read_exact(&mut frame_bytes)?;
    let mut frame = luma_frame(width, height)?;
    copy_gray_to_frame(&frame_bytes, &mut frame)?;

    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut writer = BufWriter::new(File::create(out)?);
    writeln!(
        writer,
        "label,quad_index,mode,corrections,scale_x100,dx,dy,decoded_count,id,rotation,hamming,evidence_30_16,corners"
    )?;

    let dictionary = dictionary(ArucoDictionaryKind::AprilTag16h5);
    let mut one_quad = ArucoQuads::default();
    let mut decoded = eidos_aruco::ArucoDetections::default();
    for (quad_index, quad) in quads.iter().copied().enumerate() {
        for mode in modes.iter().copied() {
            for corrections in corrections.iter().copied() {
                let mut decoder = QuadDetectionDecoder::new_with_config(
                    dictionary,
                    QuadDetectionDecoderConfig {
                        max_correction_bits: corrections,
                        sampler: BitGridSamplerConfig {
                            marker_size: dictionary.marker_size,
                            threshold: 128,
                            border_bits: 1,
                            sample_mode: mode,
                        },
                    },
                );
                for scale_x100 in scales_x100.iter().copied() {
                    for dx in offsets.iter().copied() {
                        for dy in offsets.iter().copied() {
                            let candidate = transform_quad(quad, scale_x100, dx, dy);
                            one_quad.items.clear();
                            one_quad.items.push(candidate);
                            decoder.apply_into(
                                DecodeQuadsArgs {
                                    frame: frame.as_frame(),
                                    quads: &one_quad,
                                },
                                &mut decoded,
                            )?;
                            if decoded.items.is_empty() {
                                writeln!(
                                    writer,
                                    "{label},{quad_index},{},{corrections},{scale_x100},{dx},{dy},0,,,,,{}",
                                    mode_name(mode),
                                    corners_text(candidate.corners)
                                )?;
                            } else {
                                let lookup = dictionary.compact_lookup_table();
                                for detection in decoded.items.iter() {
                                    let evidence_passes = variant_grid_evidence_passes(
                                        &frame_bytes,
                                        width,
                                        height,
                                        detection.quad,
                                        detection.id,
                                        detection.rotation,
                                        &lookup,
                                        30,
                                        16,
                                    );
                                    writeln!(
                                        writer,
                                        "{label},{quad_index},{},{corrections},{scale_x100},{dx},{dy},{},{},{},{},{},{}",
                                        mode_name(mode),
                                        decoded.items.len(),
                                        detection.id,
                                        detection.rotation,
                                        detection.hamming_distance,
                                        u8::from(evidence_passes),
                                        corners_text(candidate.corners)
                                    )?;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(())
}

fn transform_quad(quad: ArucoQuad, scale_x100: i32, dx: i32, dy: i32) -> ArucoQuad {
    let sum_x: i32 = quad.corners.iter().map(|point| point.x).sum();
    let sum_y: i32 = quad.corners.iter().map(|point| point.y).sum();
    let cx4 = sum_x;
    let cy4 = sum_y;
    let mut corners = quad.corners;
    for point in &mut corners {
        let rel_x4 = point.x.saturating_mul(4).saturating_sub(cx4);
        let rel_y4 = point.y.saturating_mul(4).saturating_sub(cy4);
        let x4 = cx4 + rel_x4.saturating_mul(scale_x100) / 100;
        let y4 = cy4 + rel_y4.saturating_mul(scale_x100) / 100;
        point.x = ((x4 + 2) / 4).saturating_add(dx);
        point.y = ((y4 + 2) / 4).saturating_add(dy);
    }
    ArucoQuad { corners }
}

fn read_quads(path: &PathBuf, label: &str) -> Result<Vec<ArucoQuad>, Box<dyn std::error::Error>> {
    let text = fs::read_to_string(path)?;
    let mut quads = Vec::new();
    for line in text.lines().skip(1) {
        let fields = parse_csv_row(line);
        if fields.len() < 6 || fields[0] != label || fields[1] != "0" {
            continue;
        }
        quads.push(ArucoQuad {
            corners: parse_corners(&fields[5])?,
        });
    }
    Ok(quads)
}

fn parse_csv_row(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '"' if quoted && chars.peek() == Some(&'"') => {
                field.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => {
                fields.push(std::mem::take(&mut field));
            }
            _ => field.push(ch),
        }
    }
    fields.push(field);
    fields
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

fn corners_text(corners: [PointI; 4]) -> String {
    corners
        .iter()
        .map(|point| format!("{}:{}", point.x, point.y))
        .collect::<Vec<_>>()
        .join("|")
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

fn arg_path(args: &[String], name: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    Ok(PathBuf::from(
        arg_value(args, name).ok_or_else(|| format!("{name} is required"))?,
    ))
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
        "mean3x3-border-adaptive" | "mean3x3_border_adaptive" | "border-adaptive" => {
            Ok(BitGridSampleMode::Mean3x3BorderAdaptive)
        }
        "mean3x3-border-sweep3" | "mean3x3_border_sweep3" | "border-sweep3" => {
            Ok(BitGridSampleMode::Mean3x3BorderSweep3)
        }
        "mean3x3-minmax" | "mean3x3_minmax" | "minmax" | "min-max" => {
            Ok(BitGridSampleMode::Mean3x3MinMax)
        }
        "mean3x3-sweep5" | "mean3x3_sweep5" | "sweep5" | "threshold-sweep5" => {
            Ok(BitGridSampleMode::Mean3x3ThresholdSweep5)
        }
        "mean3x3-sweep7" | "mean3x3_sweep7" | "sweep7" | "threshold-sweep7" => {
            Ok(BitGridSampleMode::Mean3x3ThresholdSweep7)
        }
        "mean3x3-best-hamming" | "mean3x3_best_hamming" | "best-hamming" => {
            Ok(BitGridSampleMode::Mean3x3BestHamming)
        }
        "mean3x3-best-hamming-perspective"
        | "mean3x3_best_hamming_perspective"
        | "best-hamming-perspective" => Ok(BitGridSampleMode::Mean3x3BestHammingPerspective),
        _ => Err("--modes contains an unknown decode sample mode".into()),
    }
}

fn mode_name(mode: BitGridSampleMode) -> &'static str {
    match mode {
        BitGridSampleMode::Point => "point",
        BitGridSampleMode::Cross5Mean => "cross5",
        BitGridSampleMode::Mean3x3 => "mean3x3",
        BitGridSampleMode::Mean3x3Otsu => "mean3x3-otsu",
        BitGridSampleMode::Mean3x3BorderAdaptive => "mean3x3-border-adaptive",
        BitGridSampleMode::Mean3x3BorderSweep3 => "mean3x3-border-sweep3",
        BitGridSampleMode::Mean3x3MinMax => "mean3x3-minmax",
        BitGridSampleMode::Mean3x3ThresholdSweep5 => "mean3x3-sweep5",
        BitGridSampleMode::Mean3x3ThresholdSweep7 => "mean3x3-sweep7",
        BitGridSampleMode::Mean3x3BestHamming => "mean3x3-best-hamming",
        BitGridSampleMode::Mean3x3BestHammingPerspective => "mean3x3-best-hamming-perspective",
    }
}
