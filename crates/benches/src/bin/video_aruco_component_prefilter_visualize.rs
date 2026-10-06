use std::{
    fs::{self, File},
    io::{Read, Write},
    path::PathBuf,
    process::{Command, Stdio},
};

use eidos_aruco::{
    ArucoDetection2d, ArucoDetections, ArucoDictionaryKind, ArucoQuad, ArucoQuads, DecodeQuadsArgs,
    QuadDetectionDecoder, dictionary,
};
use eidos_core::{ColorSpace, FourCc, FrameLease, LumaFrame, MaskFrame, MediaFormat, Resolution};
use eidos_detectors::aruco::{
    ArucoMaskPrep, ArucoMaskPrepArgs, ArucoMaskPrepConfig, CandidateQuadFinder,
    CandidateQuadFinderConfig, CandidateQuadFinderRoiArgs,
};
use eidos_frame::FrameRoi;
use eidos_mask::{
    Component, ConnectedComponents, ConnectedComponentsAlgorithm, ConnectedComponentsArgs,
};

#[derive(Clone, Copy)]
struct Args {
    width: usize,
    height: usize,
    frame_index: Option<usize>,
    min_width: u32,
    min_height: u32,
    min_area: u32,
    roi_pad: u32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw = std::env::args().skip(1).collect::<Vec<_>>();
    let video = arg_value(&raw, "--video")
        .map(PathBuf::from)
        .ok_or("--video is required")?;
    let out_dir = arg_value(&raw, "--out-dir")
        .map(PathBuf::from)
        .ok_or("--out-dir is required")?;
    let args = Args {
        width: arg_value(&raw, "--width")
            .ok_or("--width is required")?
            .parse()?,
        height: arg_value(&raw, "--height")
            .ok_or("--height is required")?
            .parse()?,
        frame_index: arg_value(&raw, "--frame")
            .map(|value| value.parse())
            .transpose()?,
        min_width: arg_value(&raw, "--min-width")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(20),
        min_height: arg_value(&raw, "--min-height")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(20),
        min_area: arg_value(&raw, "--min-area")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(300),
        roi_pad: arg_value(&raw, "--roi-pad")
            .map(|value| value.parse())
            .transpose()?
            .unwrap_or(2),
    };
    fs::create_dir_all(&out_dir)?;

    let frame_pixels = args.width.saturating_mul(args.height);
    let rgb_bytes = frame_pixels.saturating_mul(3);
    let mut input = Command::new("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(&video)
        .args(["-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
        .stdout(Stdio::piped())
        .spawn()?;
    let mut input_stdout = input.stdout.take().ok_or("failed to open ffmpeg stdout")?;

    let mut rgb = vec![0u8; rgb_bytes];
    let mut gray = vec![0u8; frame_pixels];
    let mut src = luma_frame(args.width, args.height)?;
    let mut mask = mask_frame(args.width, args.height)?;
    let mut mask_prep = ArucoMaskPrep::new(ArucoMaskPrepConfig::default());
    let mut ccl =
        ConnectedComponents::with_algorithm(ConnectedComponentsAlgorithm::Block2x2RunLength);
    let mut quad_finder = CandidateQuadFinder::new(CandidateQuadFinderConfig {
        min_width: args.min_width,
        min_height: args.min_height,
        min_points: 4,
        contour_algorithm: eidos_contour::ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
        ..CandidateQuadFinderConfig::default()
    });
    let dictionary = dictionary(ArucoDictionaryKind::AprilTag36h11);
    let mut decoder = QuadDetectionDecoder::new(dictionary, dictionary.max_correction_bits);
    let mut roi_quads = ArucoQuads::default();
    let mut detections = ArucoDetections::default();

    let mut frame = 0usize;
    let selected = loop {
        match input_stdout.read_exact(&mut rgb) {
            Ok(()) => {}
            Err(err) if err.kind() == std::io::ErrorKind::UnexpectedEof => break None,
            Err(err) => return Err(err.into()),
        }
        rgb_to_gray(&rgb, &mut gray);
        copy_gray_to_frame(&gray, &mut src)?;
        mask_prep.apply(ArucoMaskPrepArgs {
            src: src.as_frame(),
            dst: &mut mask,
        })?;
        ccl.apply_without_label_image(ConnectedComponentsArgs { mask: &mask })?;
        let survivors = ccl
            .components()
            .items
            .iter()
            .copied()
            .filter(|component| component_passes(*component, args))
            .collect::<Vec<_>>();

        roi_quads.items.clear();
        for component in &survivors {
            let roi = component_roi(*component, args);
            let (quads, _) =
                quad_finder.apply_roi(CandidateQuadFinderRoiArgs { mask: &mask, roi })?;
            roi_quads.items.extend(quads.items.iter().copied());
        }
        decoder.apply_into(
            DecodeQuadsArgs {
                frame: src.as_frame(),
                quads: &roi_quads,
            },
            &mut detections,
        )?;

        let wanted_frame = args.frame_index.is_some_and(|target| target == frame);
        let auto_select = args.frame_index.is_none() && !detections.items.is_empty();
        if wanted_frame || auto_select {
            break Some((
                frame,
                rgb.clone(),
                gray.clone(),
                mask_to_rgb(&mask, args.width, args.height)?,
                ccl.components().items.len(),
                survivors,
                roi_quads.clone(),
                detections.clone(),
            ));
        }
        frame = frame.saturating_add(1);
    };
    drop(input_stdout);
    let _ = input.kill();
    let _ = input.wait();

    let Some((frame, original, gray, mask_rgb, component_count, survivors, quads, detections)) =
        selected
    else {
        return Err("no frame selected; no detections found and no matching --frame".into());
    };

    write_ppm(
        &out_dir.join("01_original.ppm"),
        args.width,
        args.height,
        &original,
    )?;
    write_ppm(
        &out_dir.join("02_gray.ppm"),
        args.width,
        args.height,
        &gray_to_rgb(&gray),
    )?;
    write_ppm(
        &out_dir.join("03_adaptive_mask.ppm"),
        args.width,
        args.height,
        &mask_rgb,
    )?;

    let mut components_overlay = original.clone();
    for component in &survivors {
        let roi = component_roi(*component, args);
        draw_rect(
            &mut components_overlay,
            args.width,
            args.height,
            roi,
            [0, 255, 0],
        );
    }
    write_ppm(
        &out_dir.join("04_prefilter_component_rois.ppm"),
        args.width,
        args.height,
        &components_overlay,
    )?;

    let mut quads_overlay = original.clone();
    for quad in &quads.items {
        draw_quad(
            &mut quads_overlay,
            args.width,
            args.height,
            quad,
            [255, 220, 0],
        );
    }
    write_ppm(
        &out_dir.join("05_roi_quad_candidates.ppm"),
        args.width,
        args.height,
        &quads_overlay,
    )?;

    let mut detections_overlay = original.clone();
    draw_detections(
        &mut detections_overlay,
        args.width,
        args.height,
        &detections.items,
    );
    write_ppm(
        &out_dir.join("06_decoded_detections.ppm"),
        args.width,
        args.height,
        &detections_overlay,
    )?;

    let mut report = String::new();
    report.push_str("# Component Prefilter Visualization\n\n");
    report.push_str(&format!("- frame: `{frame}`\n"));
    report.push_str(&format!("- raw components: `{component_count}`\n"));
    report.push_str(&format!(
        "- surviving component ROIs: `{}`\n",
        survivors.len()
    ));
    report.push_str(&format!("- ROI quad candidates: `{}`\n", quads.items.len()));
    report.push_str(&format!(
        "- decoded detections: `{}`\n",
        detections.items.len()
    ));
    fs::write(out_dir.join("README.md"), report)?;

    convert_ppms_to_pngs(&out_dir)?;
    println!(
        "frame={frame} components={component_count} survivors={} quads={} detections={} out_dir={}",
        survivors.len(),
        quads.items.len(),
        detections.items.len(),
        out_dir.display()
    );
    Ok(())
}

fn component_passes(component: Component, args: Args) -> bool {
    component.width() >= args.min_width
        && component.height() >= args.min_height
        && component.area >= args.min_area
}

fn convert_ppms_to_pngs(out_dir: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    for entry in fs::read_dir(out_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("ppm") {
            continue;
        }
        let png = path.with_extension("png");
        let status = Command::new("ffmpeg")
            .args(["-v", "error", "-y", "-i"])
            .arg(&path)
            .arg(&png)
            .status()?;
        if !status.success() {
            return Err(format!("failed to convert {}", path.display()).into());
        }
    }
    Ok(())
}

fn rgb_to_gray(rgb: &[u8], gray: &mut [u8]) {
    for (pixel, dst) in rgb.as_chunks::<3>().0.iter().zip(gray.iter_mut()) {
        let r = pixel[0] as u16;
        let g = pixel[1] as u16;
        let b = pixel[2] as u16;
        *dst = ((77 * r + 150 * g + 29 * b + 128) >> 8) as u8;
    }
}

fn gray_to_rgb(gray: &[u8]) -> Vec<u8> {
    let mut rgb = Vec::with_capacity(gray.len() * 3);
    for value in gray {
        rgb.extend_from_slice(&[*value, *value, *value]);
    }
    rgb
}

fn mask_to_rgb(
    mask: &MaskFrame,
    width: usize,
    height: usize,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let rows = mask.as_frame().visible_rows(0)?;
    let mut rgb = vec![0u8; width * height * 3];
    for y in 0..height {
        let row = rows.row(y).ok_or("mask row missing")?;
        for x in 0..width {
            let value = if row.data()[x] == 0 { 0 } else { 255 };
            let offset = (y * width + x) * 3;
            rgb[offset..offset + 3].copy_from_slice(&[value, value, value]);
        }
    }
    Ok(rgb)
}

fn write_ppm(
    path: &std::path::Path,
    width: usize,
    height: usize,
    rgb: &[u8],
) -> Result<(), Box<dyn std::error::Error>> {
    let mut file = File::create(path)?;
    write!(file, "P6\n{width} {height}\n255\n")?;
    file.write_all(rgb)?;
    Ok(())
}

fn draw_detections(rgb: &mut [u8], width: usize, height: usize, detections: &[ArucoDetection2d]) {
    for detection in detections {
        draw_quad(rgb, width, height, &detection.quad, [255, 0, 0]);
        for corner in detection.quad.corners {
            draw_cross(rgb, width, height, corner.x, corner.y, [255, 0, 0]);
        }
    }
}

fn draw_quad(rgb: &mut [u8], width: usize, height: usize, quad: &ArucoQuad, color: [u8; 3]) {
    for edge in 0..4 {
        let a = quad.corners[edge];
        let b = quad.corners[(edge + 1) & 3];
        draw_line(
            rgb,
            width,
            height,
            DrawPoint { x: a.x, y: a.y },
            DrawPoint { x: b.x, y: b.y },
            color,
        );
        draw_line(
            rgb,
            width,
            height,
            DrawPoint { x: a.x + 1, y: a.y },
            DrawPoint { x: b.x + 1, y: b.y },
            color,
        );
    }
}

fn draw_rect(rgb: &mut [u8], width: usize, height: usize, roi: FrameRoi, color: [u8; 3]) {
    let x0 = roi.x as i32;
    let y0 = roi.y as i32;
    let x1 = roi.x.saturating_add(roi.width.saturating_sub(1)) as i32;
    let y1 = roi.y.saturating_add(roi.height.saturating_sub(1)) as i32;
    draw_line(
        rgb,
        width,
        height,
        DrawPoint { x: x0, y: y0 },
        DrawPoint { x: x1, y: y0 },
        color,
    );
    draw_line(
        rgb,
        width,
        height,
        DrawPoint { x: x1, y: y0 },
        DrawPoint { x: x1, y: y1 },
        color,
    );
    draw_line(
        rgb,
        width,
        height,
        DrawPoint { x: x1, y: y1 },
        DrawPoint { x: x0, y: y1 },
        color,
    );
    draw_line(
        rgb,
        width,
        height,
        DrawPoint { x: x0, y: y1 },
        DrawPoint { x: x0, y: y0 },
        color,
    );
}

fn draw_cross(rgb: &mut [u8], width: usize, height: usize, x: i32, y: i32, color: [u8; 3]) {
    draw_line(
        rgb,
        width,
        height,
        DrawPoint { x: x - 4, y },
        DrawPoint { x: x + 4, y },
        color,
    );
    draw_line(
        rgb,
        width,
        height,
        DrawPoint { x, y: y - 4 },
        DrawPoint { x, y: y + 4 },
        color,
    );
}

#[derive(Clone, Copy)]
struct DrawPoint {
    x: i32,
    y: i32,
}

fn draw_line(
    rgb: &mut [u8],
    width: usize,
    height: usize,
    start: DrawPoint,
    end: DrawPoint,
    color: [u8; 3],
) {
    let mut x0 = start.x;
    let mut y0 = start.y;
    let x1 = end.x;
    let y1 = end.y;
    let dx = (x1 - x0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let dy = -(y1 - y0).abs();
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    loop {
        put_pixel(rgb, width, height, x0, y0, color);
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = err.saturating_mul(2);
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
}

fn put_pixel(rgb: &mut [u8], width: usize, height: usize, x: i32, y: i32, color: [u8; 3]) {
    if x < 0 || y < 0 || x as usize >= width || y as usize >= height {
        return;
    }
    let offset = (y as usize * width + x as usize) * 3;
    rgb[offset..offset + 3].copy_from_slice(&color);
}

fn component_roi(component: Component, args: Args) -> FrameRoi {
    let x0 = component.min_x.saturating_sub(args.roi_pad);
    let y0 = component.min_y.saturating_sub(args.roi_pad);
    let x1 = component
        .max_x
        .saturating_add(args.roi_pad)
        .min(args.width.saturating_sub(1) as u32);
    let y1 = component
        .max_y
        .saturating_add(args.roi_pad)
        .min(args.height.saturating_sub(1) as u32);
    FrameRoi {
        x: x0,
        y: y0,
        width: x1.saturating_sub(x0).saturating_add(1),
        height: y1.saturating_sub(y0).saturating_add(1),
    }
}

fn luma_frame(width: usize, height: usize) -> Result<LumaFrame, Box<dyn std::error::Error>> {
    let resolution = Resolution::new(width as u32, height as u32).ok_or("invalid resolution")?;
    let format = MediaFormat::new(FourCc::R8, resolution, ColorSpace::Unknown);
    Ok(LumaFrame::from_frame_unchecked(
        FrameLease::allocate_host_owned(format, 0)?,
    ))
}

fn mask_frame(width: usize, height: usize) -> Result<MaskFrame, Box<dyn std::error::Error>> {
    let resolution = Resolution::new(width as u32, height as u32).ok_or("invalid resolution")?;
    let format = MediaFormat::new(FourCc::R8, resolution, ColorSpace::Unknown);
    Ok(MaskFrame::from_frame_unchecked(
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
