use std::{
    fs::{self, File},
    io::{BufReader, Read, Write},
    path::PathBuf,
};

use eidos_aruco::{
    ArucoDictionaryKind, ArucoQuad, ArucoQuads, BitGridSampleMode, BitGridSamplerConfig,
    DecodeQuadsArgs, PointI, QuadDetectionDecoder, QuadDetectionDecoderConfig, dictionary,
};
use eidos_contour::{
    Contour, ContourApproximationMode, ContourFinder, ContourFinderConfig, ContourFinderRoiArgs,
    ContourOutputFilterConfig, min_area_rect,
};
use eidos_core::{ColorSpace, FourCc, FrameLease, LumaFrame, MaskFrame, MediaFormat, Resolution};
use eidos_frame::FrameRoi;
use eidos_mask::{
    BoxLocalHighPassThreshold, BoxLocalHighPassThresholdConfig, Component, ConnectedComponents,
    ConnectedComponentsAlgorithm, RunImage,
};

#[derive(Clone, Copy)]
struct Args {
    width: usize,
    height: usize,
    frame: usize,
    min_width: u32,
    min_height: u32,
    min_area: u32,
    max_area: u32,
    min_extent_percent: u32,
    rescue_min_extent_percent: Option<u32>,
    rescue_min_side: u32,
    rescue_min_area: u32,
    max_extent_percent: u32,
    max_aspect_x100: u32,
    roi_pad: u32,
    roi_pad_max: u32,
    roi_pad_divisor: u32,
    rescue_roi_pad: Option<u32>,
    rescue_roi_pad_max: Option<u32>,
    rescue_roi_pad_divisor: Option<u32>,
    mask_radius: usize,
    mask_offset: i16,
    quad_dp_fraction_x1000: u32,
    quad_dp_min_x100: u32,
    decode_corrections: Option<u8>,
    decode_sample_mode: BitGridSampleMode,
    roi_fill: RoiFill,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RoiFill {
    None,
    Close3x3,
    OpenClose3x3,
    DespeckleClose3x3,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw = std::env::args().skip(1).collect::<Vec<_>>();
    let raw_gray = PathBuf::from(arg_value(&raw, "--raw-gray").ok_or("--raw-gray is required")?);
    let out_dir = PathBuf::from(arg_value(&raw, "--out-dir").ok_or("--out-dir is required")?);
    let args = Args {
        width: arg_value(&raw, "--width")
            .ok_or("--width is required")?
            .parse()?,
        height: arg_value(&raw, "--height")
            .ok_or("--height is required")?
            .parse()?,
        frame: arg_value(&raw, "--frame")
            .ok_or("--frame is required")?
            .parse()?,
        min_width: arg_value(&raw, "--min-width")
            .map(|v| v.parse())
            .transpose()?
            .unwrap_or(20),
        min_height: arg_value(&raw, "--min-height")
            .map(|v| v.parse())
            .transpose()?
            .unwrap_or(20),
        min_area: arg_value(&raw, "--min-area")
            .map(|v| v.parse())
            .transpose()?
            .unwrap_or(300),
        max_area: arg_value(&raw, "--max-area")
            .map(|v| v.parse())
            .transpose()?
            .unwrap_or(u32::MAX),
        min_extent_percent: arg_value(&raw, "--min-extent-percent")
            .map(|v| v.parse())
            .transpose()?
            .unwrap_or(30),
        rescue_min_extent_percent: arg_value(&raw, "--rescue-min-extent-percent")
            .map(|v| v.parse())
            .transpose()?,
        rescue_min_side: arg_value(&raw, "--rescue-min-side")
            .map(|v| v.parse())
            .transpose()?
            .unwrap_or(30),
        rescue_min_area: arg_value(&raw, "--rescue-min-area")
            .map(|v| v.parse())
            .transpose()?
            .unwrap_or(900),
        max_extent_percent: arg_value(&raw, "--max-extent-percent")
            .map(|v| v.parse())
            .transpose()?
            .unwrap_or(90),
        max_aspect_x100: arg_value(&raw, "--max-aspect-x100")
            .map(|v| v.parse())
            .transpose()?
            .unwrap_or(220),
        roi_pad: arg_value(&raw, "--roi-pad")
            .map(|v| v.parse())
            .transpose()?
            .unwrap_or(0),
        roi_pad_max: arg_value(&raw, "--roi-pad-max")
            .map(|v| v.parse())
            .transpose()?
            .unwrap_or(0),
        roi_pad_divisor: arg_value(&raw, "--roi-pad-divisor")
            .map(|v| v.parse())
            .transpose()?
            .unwrap_or(8),
        rescue_roi_pad: arg_value(&raw, "--rescue-roi-pad")
            .map(|v| v.parse())
            .transpose()?,
        rescue_roi_pad_max: arg_value(&raw, "--rescue-roi-pad-max")
            .map(|v| v.parse())
            .transpose()?,
        rescue_roi_pad_divisor: arg_value(&raw, "--rescue-roi-pad-divisor")
            .map(|v| v.parse())
            .transpose()?,
        mask_radius: arg_value(&raw, "--mask-radius")
            .map(|v| v.parse())
            .transpose()?
            .unwrap_or(8),
        mask_offset: arg_value(&raw, "--mask-offset")
            .map(|v| v.parse())
            .transpose()?
            .unwrap_or(7),
        quad_dp_fraction_x1000: arg_value(&raw, "--quad-dp-fraction-x1000")
            .map(|v| v.parse())
            .transpose()?
            .unwrap_or(80),
        quad_dp_min_x100: arg_value(&raw, "--quad-dp-min-x100")
            .map(|v| v.parse())
            .transpose()?
            .unwrap_or(100),
        decode_corrections: arg_value(&raw, "--decode-corrections")
            .map(|v| v.parse())
            .transpose()?,
        decode_sample_mode: parse_decode_sample_mode(
            arg_value(&raw, "--decode-sample-mode")
                .unwrap_or_else(|| "mean3x3-border-sweep3".to_string())
                .as_str(),
        )?,
        roi_fill: parse_roi_fill(
            arg_value(&raw, "--roi-fill")
                .unwrap_or_else(|| "none".to_string())
                .as_str(),
        )?,
    };
    fs::create_dir_all(&out_dir)?;

    let frame_pixels = args.width.saturating_mul(args.height);
    let mut gray = vec![0u8; frame_pixels];
    let mut reader = BufReader::new(File::open(raw_gray)?);
    reader.read_exact(&mut vec![0u8; frame_pixels * args.frame])?;
    reader.read_exact(&mut gray)?;

    let mut src = luma_frame(args.width, args.height)?;
    copy_gray_to_frame(&gray, &mut src)?;
    let mut runs = RunImage::new(args.width as u32, args.height as u32);
    let mut threshold = BoxLocalHighPassThreshold::new(BoxLocalHighPassThresholdConfig {
        radius: args.mask_radius,
        dark_contrast: args.mask_offset,
    });
    threshold.apply_runs(src.as_frame(), &mut runs)?;
    let mut ccl = ConnectedComponents::with_algorithm(ConnectedComponentsAlgorithm::RunLength);
    ccl.apply_run_image_without_label_image(&runs)?;
    let components = ccl.components().items.clone();
    let survivors = components
        .iter()
        .copied()
        .filter(|component| component_passes(*component, args))
        .collect::<Vec<_>>();

    let mut mask = mask_frame(args.width, args.height)?;
    materialize_run_image(&runs, &mut mask)?;
    let mut contour_mask = mask_frame(args.width, args.height)?;
    materialize_run_image(&runs, &mut contour_mask)?;
    write_pgm(&out_dir.join("frame.pgm"), args.width, args.height, &gray)?;
    write_mask_pgm(&out_dir.join("mask.pgm"), args.width, args.height, &mask)?;

    let mut contours = ContourFinder::new(ContourFinderConfig {
        external_only: true,
        algorithm: eidos_contour::ContourTraceAlgorithm::SuzukiAbeExternalBorderFollowing,
        approximation: ContourApproximationMode::None,
        output_filter: Some(ContourOutputFilterConfig {
            min_width: args.min_width,
            min_height: args.min_height,
            min_points: 4,
        }),
        ..ContourFinderConfig::default()
    });
    let dictionary = dictionary(ArucoDictionaryKind::AprilTag36h11);
    let mut decoder = QuadDetectionDecoder::new_with_config(
        dictionary,
        QuadDetectionDecoderConfig {
            max_correction_bits: args
                .decode_corrections
                .unwrap_or(dictionary.max_correction_bits),
            sampler: BitGridSamplerConfig {
                marker_size: dictionary.marker_size,
                threshold: 128,
                border_bits: 1,
                sample_mode: args.decode_sample_mode,
            },
        },
    );

    let mut csv = File::create(out_dir.join("debug.csv"))?;
    writeln!(
        csv,
        "roi_index,component,roi,rescue_only,contour_index,contour_points,dp_epsilon,dp_len,dp_points,side_quad,side_decode,minrect_quad,minrect_decode"
    )?;
    let mut summary = File::create(out_dir.join("summary.md"))?;
    writeln!(summary, "# Frame {} ArUco Failure Debug\n", args.frame)?;
    writeln!(summary, "- components: {}", components.len())?;
    writeln!(summary, "- survivor_rois: {}", survivors.len())?;

    for (roi_index, component) in survivors.iter().copied().enumerate() {
        let roi = component_roi(component, args);
        let rescue_only = component_is_rescue_only(component, args);
        restore_roi_from_mask(&mask, &mut contour_mask, roi)?;
        if args.roi_fill == RoiFill::Close3x3 {
            close3x3_roi(&mut contour_mask, roi)?;
        } else if args.roi_fill == RoiFill::OpenClose3x3 {
            open3x3_close3x3_roi(&mut contour_mask, roi)?;
        } else if args.roi_fill == RoiFill::DespeckleClose3x3 {
            despeckle_close3x3_roi(&mut contour_mask, roi)?;
        }
        let (roi_contours, _) = contours.apply_roi_with_measurements(ContourFinderRoiArgs {
            mask: &contour_mask,
            roi,
        })?;
        writeln!(
            summary,
            "- roi {roi_index}: component={}, roi={}, rescue_only={}, contours={}",
            component_csv(component),
            roi_csv(roi),
            rescue_only,
            roi_contours.items.len()
        )?;
        for (contour_index, contour) in roi_contours.items.iter().enumerate() {
            let epsilon = dp_epsilon(&contour.points, args);
            let dp_points = douglas_peucker_closed(&contour.points, epsilon);
            let side_quad = contour_side_line_fit_quad(contour);
            let minrect_quad = min_area_rect(contour).map(|rect| ArucoQuad {
                corners: rect.corners().map(|point| PointI {
                    x: point.x.round() as i32,
                    y: point.y.round() as i32,
                }),
            });
            let side_decode = side_quad
                .and_then(|quad| decode_quad(&mut decoder, &src, quad).ok())
                .unwrap_or_else(|| "-".to_string());
            let minrect_decode = minrect_quad
                .and_then(|quad| decode_quad(&mut decoder, &src, quad).ok())
                .unwrap_or_else(|| "-".to_string());
            writeln!(
                csv,
                "{roi_index},{},{},{},{contour_index},{},{epsilon:.2},{},{},{},{},{},{}",
                component_csv(component),
                roi_csv(roi),
                rescue_only,
                points_csv(&contour.points),
                dp_points.len(),
                points_csv(&dp_points),
                side_quad.map(quad_csv).unwrap_or_else(|| "-".to_string()),
                side_decode,
                minrect_quad
                    .map(quad_csv)
                    .unwrap_or_else(|| "-".to_string()),
                minrect_decode
            )?;
        }
    }
    if args.roi_fill != RoiFill::None {
        write_mask_pgm(
            &out_dir.join("contour_mask.pgm"),
            args.width,
            args.height,
            &contour_mask,
        )?;
    }
    Ok(())
}

fn decode_quad(
    decoder: &mut QuadDetectionDecoder,
    src: &LumaFrame,
    quad: ArucoQuad,
) -> Result<String, Box<dyn std::error::Error>> {
    let quads = ArucoQuads { items: vec![quad] };
    let mut detections = eidos_aruco::ArucoDetections::default();
    decoder.apply_into(
        DecodeQuadsArgs {
            frame: src.as_frame(),
            quads: &quads,
        },
        &mut detections,
    )?;
    let Some(detection) = detections.items.first() else {
        return Ok("-".to_string());
    };
    Ok(format!("id{}h{}", detection.id, detection.hamming_distance))
}

fn dp_epsilon(points: &[PointI], args: Args) -> f32 {
    let mut perimeter = 0.0f32;
    for index in 0..points.len() {
        let a = points[index];
        let b = points[(index + 1) % points.len()];
        let dx = (b.x - a.x) as f32;
        let dy = (b.y - a.y) as f32;
        perimeter += (dx * dx + dy * dy).sqrt();
    }
    (perimeter * args.quad_dp_fraction_x1000 as f32 / 1000.0)
        .max(args.quad_dp_min_x100 as f32 / 100.0)
}

fn douglas_peucker_closed(points: &[PointI], epsilon: f32) -> Vec<PointI> {
    if points.len() < 3 {
        return points.to_vec();
    }
    let mut closed = points.to_vec();
    closed.push(points[0]);
    let mut out = Vec::new();
    douglas_peucker_open(&closed, epsilon, &mut out);
    out.dedup();
    if out.last() == out.first() {
        out.pop();
    }
    out
}

fn douglas_peucker_open(points: &[PointI], epsilon: f32, out: &mut Vec<PointI>) {
    if points.len() <= 2 {
        if let Some(first) = points.first() {
            out.push(*first);
        }
        if let Some(last) = points.last() {
            out.push(*last);
        }
        return;
    }
    let first = points[0];
    let last = points[points.len() - 1];
    let mut max_distance = 0.0f32;
    let mut split = 0usize;
    for (index, point) in points.iter().enumerate().take(points.len() - 1).skip(1) {
        let distance = point_line_distance(*point, first, last);
        if distance > max_distance {
            max_distance = distance;
            split = index;
        }
    }
    if max_distance > epsilon {
        douglas_peucker_open(&points[..=split], epsilon, out);
        out.pop();
        douglas_peucker_open(&points[split..], epsilon, out);
    } else {
        out.push(first);
        out.push(last);
    }
}

fn point_line_distance(point: PointI, a: PointI, b: PointI) -> f32 {
    let px = point.x as f32;
    let py = point.y as f32;
    let ax = a.x as f32;
    let ay = a.y as f32;
    let bx = b.x as f32;
    let by = b.y as f32;
    let dx = bx - ax;
    let dy = by - ay;
    let len = (dx * dx + dy * dy).sqrt();
    if len <= f32::EPSILON {
        return ((px - ax).powi(2) + (py - ay).powi(2)).sqrt();
    }
    ((dy * px - dx * py + bx * ay - by * ax).abs()) / len
}

fn contour_side_line_fit_quad(contour: &Contour) -> Option<ArucoQuad> {
    if contour.points.len() < 8 {
        return None;
    }
    let rect = min_area_rect(contour)?;
    let rect_corners = rect.corners();
    let mut side_points: [Vec<(f32, f32)>; 4] = std::array::from_fn(|_| Vec::new());
    for point in &contour.points {
        let p = (point.x as f32, point.y as f32);
        let mut best_side = 0usize;
        let mut best_distance = f32::INFINITY;
        for i in 0..4 {
            let a = rect_corners[i];
            let b = rect_corners[(i + 1) & 3];
            let distance = point_segment_distance2(p, (a.x, a.y), (b.x, b.y));
            if distance < best_distance {
                best_distance = distance;
                best_side = i;
            }
        }
        side_points[best_side].push(p);
    }
    let mut lines = [FitLine::default(); 4];
    for i in 0..4 {
        if side_points[i].len() < 2 {
            return None;
        }
        lines[i] = fit_line_pca(&side_points[i])?;
    }
    let mut corners = [PointI { x: 0, y: 0 }; 4];
    for i in 0..4 {
        let point = intersect_fit_lines(lines[(i + 3) & 3], lines[i])?;
        corners[i] = PointI {
            x: point.0.round() as i32,
            y: point.1.round() as i32,
        };
    }
    Some(ArucoQuad { corners })
}

#[derive(Clone, Copy, Default)]
struct FitLine {
    point: (f32, f32),
    dir: (f32, f32),
}

fn fit_line_pca(points: &[(f32, f32)]) -> Option<FitLine> {
    let inv_len = 1.0 / points.len() as f32;
    let mut cx = 0.0;
    let mut cy = 0.0;
    for point in points {
        cx += point.0;
        cy += point.1;
    }
    cx *= inv_len;
    cy *= inv_len;
    let mut sxx = 0.0;
    let mut sxy = 0.0;
    let mut syy = 0.0;
    for point in points {
        let x = point.0 - cx;
        let y = point.1 - cy;
        sxx += x * x;
        sxy += x * y;
        syy += y * y;
    }
    let angle = 0.5 * (2.0 * sxy).atan2(sxx - syy);
    Some(FitLine {
        point: (cx, cy),
        dir: (angle.cos(), angle.sin()),
    })
}

fn intersect_fit_lines(a: FitLine, b: FitLine) -> Option<(f32, f32)> {
    let cross = a.dir.0 * b.dir.1 - a.dir.1 * b.dir.0;
    if cross.abs() <= 1.0e-4 {
        return None;
    }
    let dx = b.point.0 - a.point.0;
    let dy = b.point.1 - a.point.1;
    let t = (dx * b.dir.1 - dy * b.dir.0) / cross;
    Some((a.point.0 + t * a.dir.0, a.point.1 + t * a.dir.1))
}

fn point_segment_distance2(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let vx = b.0 - a.0;
    let vy = b.1 - a.1;
    let wx = p.0 - a.0;
    let wy = p.1 - a.1;
    let len2 = vx * vx + vy * vy;
    if len2 <= f32::EPSILON {
        return (p.0 - a.0).powi(2) + (p.1 - a.1).powi(2);
    }
    let t = ((wx * vx + wy * vy) / len2).clamp(0.0, 1.0);
    let q = (a.0 + vx * t, a.1 + vy * t);
    (p.0 - q.0).powi(2) + (p.1 - q.1).powi(2)
}

fn materialize_run_image(
    runs: &RunImage,
    dst: &mut MaskFrame,
) -> Result<(), Box<dyn std::error::Error>> {
    let shape = dst.as_frame().plane_shape(0)?;
    let mut planes = dst.as_frame_mut().planes_mut();
    let plane = planes.get_mut(0).ok_or("destination mask has no plane")?;
    let stride = plane.stride();
    let data = plane.data();
    for y in 0..shape.height {
        let row = &mut data[y * stride..y * stride + shape.width];
        row.fill(0);
        for run in runs.row_runs(y as u32) {
            row[run.start_x as usize..run.end_x as usize].fill(255);
        }
    }
    Ok(())
}

fn restore_roi_from_mask(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    roi: FrameRoi,
) -> Result<(), Box<dyn std::error::Error>> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let mut dst_planes = dst.as_frame_mut().planes_mut();
    let dst_plane = dst_planes
        .get_mut(0)
        .ok_or("destination mask has no plane")?;
    let dst_stride = dst_plane.stride();
    let dst_data = dst_plane.data();
    let x0 = roi.x as usize;
    let x1 = roi.x.saturating_add(roi.width) as usize;
    let y0 = roi.y as usize;
    let y1 = roi.y.saturating_add(roi.height) as usize;
    for y in y0..y1 {
        let src_row = src_rows.row(y).ok_or("source mask row outside plane")?;
        let dst_row = &mut dst_data[y * dst_stride..y * dst_stride + x1];
        dst_row[x0..x1].copy_from_slice(&src_row.data()[x0..x1]);
    }
    Ok(())
}

fn close3x3_roi(mask: &mut MaskFrame, roi: FrameRoi) -> Result<(), Box<dyn std::error::Error>> {
    morph3x3_roi(mask, roi, false)?;
    morph3x3_roi(mask, roi, true)
}

fn open3x3_close3x3_roi(
    mask: &mut MaskFrame,
    roi: FrameRoi,
) -> Result<(), Box<dyn std::error::Error>> {
    morph3x3_roi(mask, roi, true)?;
    morph3x3_roi(mask, roi, false)?;
    morph3x3_roi(mask, roi, false)?;
    morph3x3_roi(mask, roi, true)
}

fn despeckle_close3x3_roi(
    mask: &mut MaskFrame,
    roi: FrameRoi,
) -> Result<(), Box<dyn std::error::Error>> {
    remove_isolated_foreground_roi(mask, roi)?;
    close3x3_roi(mask, roi)
}

fn remove_isolated_foreground_roi(
    mask: &mut MaskFrame,
    roi: FrameRoi,
) -> Result<(), Box<dyn std::error::Error>> {
    let shape = mask.as_frame().plane_shape(0)?;
    let rows = mask.as_frame().visible_rows(0)?;
    let mut src = vec![0u8; shape.width * shape.height];
    for y in 0..shape.height {
        let row = rows.row(y).ok_or("mask row outside plane")?;
        src[y * shape.width..y * shape.width + shape.width]
            .copy_from_slice(&row.data()[..shape.width]);
    }
    let x0 = roi.x as usize;
    let y0 = roi.y as usize;
    let x1 = roi.x.saturating_add(roi.width).min(shape.width as u32) as usize;
    let y1 = roi.y.saturating_add(roi.height).min(shape.height as u32) as usize;
    let mut out_roi = vec![0u8; (x1 - x0).saturating_mul(y1 - y0)];
    for y in y0..y1 {
        let ny0 = y.saturating_sub(1);
        let ny1 = y.saturating_add(1).min(shape.height - 1);
        for x in x0..x1 {
            let idx = y * shape.width + x;
            if src[idx] == 0 {
                out_roi[(y - y0) * (x1 - x0) + (x - x0)] = 0;
                continue;
            }
            let nx0 = x.saturating_sub(1);
            let nx1 = x.saturating_add(1).min(shape.width - 1);
            let mut neighbors = 0usize;
            for ny in ny0..=ny1 {
                for nx in nx0..=nx1 {
                    if nx == x && ny == y {
                        continue;
                    }
                    neighbors += (src[ny * shape.width + nx] != 0) as usize;
                }
            }
            out_roi[(y - y0) * (x1 - x0) + (x - x0)] = if neighbors == 0 { 0 } else { 255 };
        }
    }
    let mut planes = mask.as_frame_mut().planes_mut();
    let plane = planes.get_mut(0).ok_or("mask has no writable plane")?;
    let stride = plane.stride();
    let data = plane.data();
    for y in y0..y1 {
        let dst = &mut data[y * stride + x0..y * stride + x1];
        let src = &out_roi[(y - y0) * (x1 - x0)..(y - y0 + 1) * (x1 - x0)];
        dst.copy_from_slice(src);
    }
    Ok(())
}

fn morph3x3_roi(
    mask: &mut MaskFrame,
    roi: FrameRoi,
    erode: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let shape = mask.as_frame().plane_shape(0)?;
    let rows = mask.as_frame().visible_rows(0)?;
    let mut src = vec![0u8; shape.width * shape.height];
    for y in 0..shape.height {
        let row = rows.row(y).ok_or("mask row outside plane")?;
        src[y * shape.width..y * shape.width + shape.width]
            .copy_from_slice(&row.data()[..shape.width]);
    }

    let x0 = roi.x as usize;
    let y0 = roi.y as usize;
    let x1 = roi.x.saturating_add(roi.width).min(shape.width as u32) as usize;
    let y1 = roi.y.saturating_add(roi.height).min(shape.height as u32) as usize;
    let mut out_roi = vec![0u8; (x1 - x0).saturating_mul(y1 - y0)];
    for y in y0..y1 {
        let ny0 = y.saturating_sub(1);
        let ny1 = y.saturating_add(1).min(shape.height - 1);
        for x in x0..x1 {
            let nx0 = x.saturating_sub(1);
            let nx1 = x.saturating_add(1).min(shape.width - 1);
            let mut hit = erode;
            'scan: for ny in ny0..=ny1 {
                for nx in nx0..=nx1 {
                    let on = src[ny * shape.width + nx] != 0;
                    if erode {
                        if !on {
                            hit = false;
                            break 'scan;
                        }
                    } else if on {
                        hit = true;
                        break 'scan;
                    }
                }
            }
            out_roi[(y - y0) * (x1 - x0) + (x - x0)] = if hit { 255 } else { 0 };
        }
    }

    let mut planes = mask.as_frame_mut().planes_mut();
    let plane = planes.get_mut(0).ok_or("mask has no writable plane")?;
    let stride = plane.stride();
    let data = plane.data();
    for y in y0..y1 {
        let dst = &mut data[y * stride + x0..y * stride + x1];
        let src = &out_roi[(y - y0) * (x1 - x0)..(y - y0 + 1) * (x1 - x0)];
        dst.copy_from_slice(src);
    }
    Ok(())
}

fn component_passes(component: Component, args: Args) -> bool {
    if component.width() < args.min_width || component.height() < args.min_height {
        return false;
    }
    if component.area < args.min_area || component.area > args.max_area {
        return false;
    }
    let extent = component_extent_percent(component);
    if extent < args.min_extent_percent && !component_passes_rescue(component, args, extent) {
        return false;
    }
    if extent > args.max_extent_percent {
        return false;
    }
    let min_side = component.width().min(component.height()).max(1);
    let max_side = component.width().max(component.height());
    max_side.saturating_mul(100) / min_side <= args.max_aspect_x100
}

fn component_extent_percent(component: Component) -> u32 {
    let bbox_area = component.width().saturating_mul(component.height()).max(1);
    component.area.saturating_mul(100) / bbox_area
}

fn component_passes_rescue(component: Component, args: Args, extent_percent: u32) -> bool {
    let Some(rescue_min_extent) = args.rescue_min_extent_percent else {
        return false;
    };
    extent_percent >= rescue_min_extent
        && component.width().min(component.height()) >= args.rescue_min_side
        && component.area >= args.rescue_min_area
}

fn component_is_rescue_only(component: Component, args: Args) -> bool {
    let extent = component_extent_percent(component);
    extent < args.min_extent_percent && component_passes_rescue(component, args, extent)
}

fn component_roi(component: Component, args: Args) -> FrameRoi {
    let pad = component_roi_pad(component, args);
    let x0 = component.min_x.saturating_sub(pad);
    let y0 = component.min_y.saturating_sub(pad);
    let x1 = component
        .max_x
        .saturating_add(pad)
        .min(args.width.saturating_sub(1) as u32);
    let y1 = component
        .max_y
        .saturating_add(pad)
        .min(args.height.saturating_sub(1) as u32);
    FrameRoi {
        x: x0,
        y: y0,
        width: x1.saturating_sub(x0).saturating_add(1),
        height: y1.saturating_sub(y0).saturating_add(1),
    }
}

fn component_roi_pad(component: Component, args: Args) -> u32 {
    let rescue = component_is_rescue_only(component, args);
    let min_pad = if rescue {
        args.rescue_roi_pad.unwrap_or(args.roi_pad)
    } else {
        args.roi_pad
    };
    let max_pad = if rescue {
        args.rescue_roi_pad_max.unwrap_or(args.roi_pad_max)
    } else {
        args.roi_pad_max
    }
    .max(min_pad);
    let divisor = if rescue {
        args.rescue_roi_pad_divisor.unwrap_or(args.roi_pad_divisor)
    } else {
        args.roi_pad_divisor
    }
    .max(1);
    (component.width().min(component.height()) / divisor).clamp(min_pad, max_pad)
}

fn component_csv(component: Component) -> String {
    format!(
        "{}:{}:{}:{}:area{}:extent{}",
        component.min_x,
        component.min_y,
        component.max_x,
        component.max_y,
        component.area,
        component_extent_percent(component)
    )
}

fn roi_csv(roi: FrameRoi) -> String {
    format!("{}:{}:{}:{}", roi.x, roi.y, roi.width, roi.height)
}

fn points_csv(points: &[PointI]) -> String {
    points
        .iter()
        .map(|p| format!("{}:{}", p.x, p.y))
        .collect::<Vec<_>>()
        .join("|")
}

fn quad_csv(quad: ArucoQuad) -> String {
    points_csv(&quad.corners)
}

fn write_pgm(
    path: &std::path::Path,
    width: usize,
    height: usize,
    data: &[u8],
) -> Result<(), Box<dyn std::error::Error>> {
    let mut file = File::create(path)?;
    write!(file, "P5\n{width} {height}\n255\n")?;
    file.write_all(data)?;
    Ok(())
}

fn write_mask_pgm(
    path: &std::path::Path,
    width: usize,
    height: usize,
    mask: &MaskFrame,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut out = vec![0u8; width * height];
    let rows = mask.as_frame().visible_rows(0)?;
    for y in 0..height {
        let row = rows.row(y).ok_or("mask row outside plane")?;
        out[y * width..y * width + width].copy_from_slice(&row.data()[..width]);
    }
    write_pgm(path, width, height, &out)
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

fn parse_decode_sample_mode(value: &str) -> Result<BitGridSampleMode, Box<dyn std::error::Error>> {
    match value {
        "point" => Ok(BitGridSampleMode::Point),
        "mean3x3" => Ok(BitGridSampleMode::Mean3x3),
        "mean3x3-border-sweep3" | "mean3x3_border_sweep3" | "border-sweep3" => {
            Ok(BitGridSampleMode::Mean3x3BorderSweep3)
        }
        _ => Err("unsupported --decode-sample-mode for debug binary".into()),
    }
}

fn parse_roi_fill(value: &str) -> Result<RoiFill, Box<dyn std::error::Error>> {
    match value {
        "none" | "off" | "false" => Ok(RoiFill::None),
        "close3x3" | "close-3x3" | "close" => Ok(RoiFill::Close3x3),
        "open3x3-close3x3" | "open-close3x3" | "open-close" | "despeckle-close" => {
            Ok(RoiFill::OpenClose3x3)
        }
        "isolated-close3x3" | "isolated-close" | "despeckle1-close" => {
            Ok(RoiFill::DespeckleClose3x3)
        }
        _ => {
            Err("--roi-fill must be none, close3x3, open3x3-close3x3, or isolated-close3x3".into())
        }
    }
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.windows(2)
        .find_map(|pair| (pair[0] == name).then(|| pair[1].clone()))
}
