use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};

use eidos_aruco::{
    ArucoDetections, ArucoDictionaryKind, ArucoQuad, ArucoQuads, DecodeQuadsArgs,
    QuadDetectionDecoder, dictionary,
};
use eidos_core::{
    ColorSpace, EidosError, FourCc, FrameLease, LumaFrame, MaskFrame, MediaFormat, Resolution,
};
use eidos_detectors::aruco::{
    ArucoDetectorConfig, ArucoMaskPrep, ArucoMaskPrepArgs, CandidateQuadFinder,
    CandidateQuadFinderArgs,
};
use eidos_geometry::PointI;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let root = arg_value(&args, "--root")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("metrics/current/apriltag36h11_debug/opencv_frames"));
    let out_dir = arg_value(&args, "--out-dir")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("metrics/current/apriltag36h11_debug/eidos_frames"));
    fs::create_dir_all(&out_dir)?;

    let selected = fs::read_to_string(root.join("opencv_selected.json"))?;
    let dictionary = dictionary(ArucoDictionaryKind::AprilTag36h11);
    let config = ArucoDetectorConfig {
        dictionary: ArucoDictionaryKind::AprilTag36h11,
        max_correction_bits: dictionary.max_correction_bits,
        ..ArucoDetectorConfig::default()
    };
    let mut mask_prep = ArucoMaskPrep::new(config.mask);
    let mut quad_finder = CandidateQuadFinder::new(config.quads);
    let mut decoder = QuadDetectionDecoder::new(dictionary, dictionary.max_correction_bits);
    let mut decoded = ArucoDetections::default();

    let mut stage_csv = String::from(
        "frame,opencv_id,eidos_candidates,eidos_detections,closest_center_px,closest_corner_mean_px,closest_decodes,closest_ids\n",
    );
    let mut candidate_csv = String::from("frame,index,decoded_count,ids,x0,y0,x1,y1,x2,y2,x3,y3\n");

    for object in selected.split("\"frame\":").skip(1) {
        let frame = parse_usize_prefix(object)?;
        let base = parse_json_string_field(object, "base").ok_or("missing base")?;
        let raw = load_gray_with_python(&root.join(format!("{base}_gray.png")))?;
        let mut image = luma_frame(raw.width, raw.height)?;
        copy_gray_to_frame(&raw.data, &mut image)?;
        let mut mask = mask_frame(raw.width, raw.height)?;
        mask_prep.apply(ArucoMaskPrepArgs {
            src: image.as_frame(),
            dst: &mut mask,
        })?;
        let (quads_ref, _) = quad_finder.apply(CandidateQuadFinderArgs { mask: &mask })?;
        let quads = ArucoQuads {
            items: quads_ref.items.clone(),
        };
        decoder.apply_into(
            DecodeQuadsArgs {
                frame: image.as_frame(),
                quads: &quads,
            },
            &mut decoded,
        )?;

        for (index, quad) in quads.items.iter().enumerate() {
            let one = ArucoQuads { items: vec![*quad] };
            let mut one_decoded = ArucoDetections::default();
            decoder.apply_into(
                DecodeQuadsArgs {
                    frame: image.as_frame(),
                    quads: &one,
                },
                &mut one_decoded,
            )?;
            let ids = one_decoded
                .items
                .iter()
                .map(|d| d.id.to_string())
                .collect::<Vec<_>>()
                .join("|");
            candidate_csv.push_str(&format!(
                "{frame},{index},{},{ids},{},{},{},{},{},{},{},{}\n",
                one_decoded.items.len(),
                quad.corners[0].x,
                quad.corners[0].y,
                quad.corners[1].x,
                quad.corners[1].y,
                quad.corners[2].x,
                quad.corners[2].y,
                quad.corners[3].x,
                quad.corners[3].y
            ));
        }

        for det in object.split("\"id\":").skip(1) {
            let id = parse_usize_prefix(det)?;
            let Some(corners_text) = det.split("\"corners\":").nth(1) else {
                continue;
            };
            let opencv_quad = ArucoQuad {
                corners: parse_corners(corners_text)?,
            };
            let closest = quads
                .items
                .iter()
                .enumerate()
                .map(|(index, quad)| {
                    (
                        index,
                        center_distance(&opencv_quad, quad),
                        mean_corner_distance(&opencv_quad, quad),
                    )
                })
                .min_by(|lhs, rhs| lhs.1.total_cmp(&rhs.1));
            let (center, corner, closest_decodes, closest_ids) =
                if let Some((index, center, corner)) = closest {
                    let one = ArucoQuads {
                        items: vec![quads.items[index]],
                    };
                    let mut one_decoded = ArucoDetections::default();
                    decoder.apply_into(
                        DecodeQuadsArgs {
                            frame: image.as_frame(),
                            quads: &one,
                        },
                        &mut one_decoded,
                    )?;
                    let ids = one_decoded
                        .items
                        .iter()
                        .map(|d| d.id.to_string())
                        .collect::<Vec<_>>()
                        .join("|");
                    (center, corner, one_decoded.items.len(), ids)
                } else {
                    (f32::NAN, f32::NAN, 0, String::new())
                };
            stage_csv.push_str(&format!(
                "{frame},{id},{},{},{center:.2},{corner:.2},{closest_decodes},{closest_ids}\n",
                quads.items.len(),
                decoded.items.len(),
            ));
        }
    }

    fs::write(out_dir.join("eidos_full_stage_summary.csv"), stage_csv)?;
    fs::write(out_dir.join("eidos_full_candidates.csv"), candidate_csv)?;
    write_overlay_script(&out_dir)?;
    println!("{}", out_dir.display());
    Ok(())
}

struct RawGray {
    width: usize,
    height: usize,
    data: Vec<u8>,
}

fn load_gray_with_python(path: &Path) -> Result<RawGray, Box<dyn std::error::Error>> {
    let output = std::process::Command::new("python3")
        .arg("-")
        .arg(path)
        .output_from_stdin(
            "import cv2,sys\nimg=cv2.imread(sys.argv[1],cv2.IMREAD_GRAYSCALE)\nprint(img.shape[1], img.shape[0], file=sys.stderr)\nsys.stdout.buffer.write(img.tobytes())\n",
        )?;
    if !output.status.success() {
        return Err("python image load failed".into());
    }
    let dims = String::from_utf8(output.stderr)?
        .split_whitespace()
        .map(str::parse::<usize>)
        .collect::<Result<Vec<_>, _>>()?;
    if dims.len() != 2 {
        return Err("invalid dimension line".into());
    }
    Ok(RawGray {
        width: dims[0],
        height: dims[1],
        data: output.stdout,
    })
}

trait CommandInput {
    fn output_from_stdin(self, stdin: &str) -> std::io::Result<std::process::Output>;
}

impl CommandInput for &mut std::process::Command {
    fn output_from_stdin(self, stdin: &str) -> std::io::Result<std::process::Output> {
        use std::io::Write;
        use std::process::Stdio;
        let mut child = self
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        child.stdin.as_mut().unwrap().write_all(stdin.as_bytes())?;
        child.wait_with_output()
    }
}

fn parse_usize_prefix(text: &str) -> Result<usize, Box<dyn std::error::Error>> {
    Ok(text
        .trim_start()
        .chars()
        .take_while(|ch| ch.is_ascii_digit())
        .collect::<String>()
        .parse::<usize>()?)
}

fn parse_json_string_field(text: &str, field: &str) -> Option<String> {
    let needle = format!("\"{field}\": \"");
    let start = text.find(&needle)? + needle.len();
    let end = text[start..].find('"')?;
    Some(text[start..start + end].to_string())
}

fn parse_corners(text: &str) -> Result<[PointI; 4], Box<dyn std::error::Error>> {
    let mut values = Vec::new();
    let mut current = String::new();
    for ch in text.chars() {
        if ch.is_ascii_digit() || ch == '-' || ch == '.' {
            current.push(ch);
        } else if !current.is_empty() {
            values.push(current.parse::<f32>()?);
            current.clear();
            if values.len() == 8 {
                break;
            }
        }
    }
    if values.len() != 8 {
        return Err("expected eight corner coordinates".into());
    }
    Ok([
        PointI {
            x: values[0].round() as i32,
            y: values[1].round() as i32,
        },
        PointI {
            x: values[2].round() as i32,
            y: values[3].round() as i32,
        },
        PointI {
            x: values[4].round() as i32,
            y: values[5].round() as i32,
        },
        PointI {
            x: values[6].round() as i32,
            y: values[7].round() as i32,
        },
    ])
}

fn luma_frame(width: usize, height: usize) -> Result<LumaFrame, EidosError> {
    let resolution =
        Resolution::new(width as u32, height as u32).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "invalid debug frame resolution",
        })?;
    let format = MediaFormat::new(FourCc::R8, resolution, ColorSpace::Unknown);
    Ok(LumaFrame::from_frame_unchecked(
        FrameLease::allocate_host_owned(format, 0)?,
    ))
}

fn mask_frame(width: usize, height: usize) -> Result<MaskFrame, EidosError> {
    let resolution =
        Resolution::new(width as u32, height as u32).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "invalid debug mask resolution",
        })?;
    let format = MediaFormat::new(FourCc::R8, resolution, ColorSpace::Unknown);
    Ok(MaskFrame::from_frame_unchecked(
        FrameLease::allocate_host_owned(format, 0)?,
    ))
}

fn copy_gray_to_frame(raw: &[u8], frame: &mut LumaFrame) -> Result<(), EidosError> {
    let descriptor = frame.as_frame().descriptor();
    let width = descriptor.width as usize;
    let mut rows = frame.as_frame_mut().visible_rows_mut(0)?;
    rows.for_each_row_mut(|y, mut row| {
        row.data()[..width].copy_from_slice(&raw[y * width..y * width + width]);
    });
    Ok(())
}

fn center_distance(lhs: &ArucoQuad, rhs: &ArucoQuad) -> f32 {
    let lhs_center = center(lhs);
    let rhs_center = center(rhs);
    let dx = lhs_center.0 - rhs_center.0;
    let dy = lhs_center.1 - rhs_center.1;
    (dx * dx + dy * dy).sqrt()
}

fn mean_corner_distance(lhs: &ArucoQuad, rhs: &ArucoQuad) -> f32 {
    let mut best = f32::MAX;
    for shift in 0..4 {
        let mut total = 0.0;
        for index in 0..4 {
            let a = lhs.corners[index];
            let b = rhs.corners[(index + shift) & 3];
            let dx = (a.x - b.x) as f32;
            let dy = (a.y - b.y) as f32;
            total += (dx * dx + dy * dy).sqrt();
        }
        best = best.min(total / 4.0);
    }
    best
}

fn center(quad: &ArucoQuad) -> (f32, f32) {
    let mut x = 0i32;
    let mut y = 0i32;
    for corner in quad.corners {
        x += corner.x;
        y += corner.y;
    }
    (x as f32 / 4.0, y as f32 / 4.0)
}

fn write_overlay_script(out_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let mut file = File::create(out_dir.join("draw_eidos_stage_overlays.py"))?;
    file.write_all(
        br#"import csv, cv2, os
root = "metrics/current/apriltag36h11_debug/opencv_frames"
out = "metrics/current/apriltag36h11_debug/eidos_frames"
by_frame = {}
with open(os.path.join(out, "eidos_full_candidates.csv"), newline="") as f:
    for row in csv.DictReader(f):
        by_frame.setdefault(int(row["frame"]), []).append(row)
for frame, rows in by_frame.items():
    base = f"frame_{frame:04d}"
    img = cv2.imread(os.path.join(root, base + "_bgr.png"))
    if img is None:
        continue
    for row in rows:
        pts = [(int(row[f"x{i}"]), int(row[f"y{i}"])) for i in range(4)]
        color = (0, 255, 255)
        if int(row["decoded_count"]) > 0:
            color = (0, 0, 255)
        for i in range(4):
            cv2.line(img, pts[i], pts[(i + 1) % 4], color, 2)
    cv2.imwrite(os.path.join(out, base + "_eidos_candidates_overlay.png"), img)
"#,
    )?;
    Ok(())
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find_map(|pair| (pair[0] == name).then(|| pair[1].clone()))
}
