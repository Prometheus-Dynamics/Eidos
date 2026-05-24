use std::{
    fs,
    path::{Path, PathBuf},
};

use eidos_aruco::{
    ArucoDictionaryKind, ArucoQuad, ArucoQuads, DecodeQuadsArgs, QuadDetectionDecoder, dictionary,
};
use eidos_core::{ColorSpace, FourCc, FrameLease, LumaFrame, MediaFormat, Resolution};
use eidos_geometry::PointI;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let root = arg_value(&args, "--root")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("metrics/current/apriltag36h11_debug/opencv_frames"));
    let selected = fs::read_to_string(root.join("opencv_selected.json"))?;
    let dictionary = dictionary(ArucoDictionaryKind::AprilTag36h11);
    let mut decoder = QuadDetectionDecoder::new(dictionary, dictionary.max_correction_bits);
    let mut summary = String::new();
    summary.push_str("frame,opencv_id,eidos_count,eidos_ids\n");

    for object in selected.split("\"frame\":").skip(1) {
        let frame = parse_usize_prefix(object)?;
        let base = parse_json_string_field(object, "base").ok_or("missing base")?;
        let gray_path = root.join(format!("{base}_gray.png"));
        let raw = load_gray_with_python(&gray_path)?;
        let mut image = luma_frame(raw.width, raw.height)?;
        copy_gray_to_frame(&raw.data, &mut image)?;

        for det in object.split("\"id\":").skip(1) {
            let id = parse_usize_prefix(det)?;
            let Some(corners_text) = det.split("\"corners\":").nth(1) else {
                continue;
            };
            let corners = parse_corners(corners_text)?;
            let quads = ArucoQuads {
                items: vec![ArucoQuad { corners }],
            };
            let mut detections = eidos_aruco::ArucoDetections::default();
            decoder.apply_into(
                DecodeQuadsArgs {
                    frame: image.as_frame(),
                    quads: &quads,
                },
                &mut detections,
            )?;
            let ids = detections
                .items
                .iter()
                .map(|d| d.id.to_string())
                .collect::<Vec<_>>()
                .join("|");
            summary.push_str(&format!(
                "{frame},{id},{},{}\n",
                detections.items.len(),
                ids
            ));
        }
    }

    let out = arg_value(&args, "--out")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(
                "metrics/current/apriltag36h11_debug/eidos_frames/opencv_quad_decode_summary.csv",
            )
        });
    if let Some(parent) = out.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&out, summary)?;
    println!("{}", out.display());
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
    let stderr = String::from_utf8(output.stderr)?;
    let dims = stderr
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

/*
    let newline = output
        .stderr
        .iter()
        .position(|b| *b == b'\n')
        .ok_or("missing dimension line")?;
    let dims = std::str::from_utf8(&output.stdout[..newline])?
        .split_whitespace()
        .map(str::parse::<usize>)
        .collect::<Result<Vec<_>, _>>()?;
    if dims.len() != 2 {
        return Err("invalid dimension line".into());
    }
    Ok(RawGray {
        width: dims[0],
        height: dims[1],
        data: output.stdout[newline + 1..].to_vec(),
    })
}
*/

fn parse_usize_prefix(text: &str) -> Result<usize, Box<dyn std::error::Error>> {
    let value = text
        .trim_start()
        .chars()
        .take_while(|ch| ch.is_ascii_digit())
        .collect::<String>()
        .parse::<usize>()?;
    Ok(value)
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
