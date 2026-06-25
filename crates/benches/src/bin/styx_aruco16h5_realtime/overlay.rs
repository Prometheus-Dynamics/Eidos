use super::*;

pub(super) fn draw_rois_and_candidate_quads(
    frame: &mut FrameLease,
    rois: &[FrameRoi],
    quads: &ArucoQuads,
) -> Result<(), Box<dyn Error>> {
    let roi_color = Rgba8 {
        r: 0,
        g: 180,
        b: 255,
        a: 255,
    };
    let quad_color = Rgba8 {
        r: 255,
        g: 220,
        b: 0,
        a: 255,
    };
    let mut primitives = Vec::with_capacity(rois.len() + quads.items.len());
    for roi in rois {
        let x0 = roi.x as i32;
        let y0 = roi.y as i32;
        let x1 = roi.x.saturating_add(roi.width.saturating_sub(1)) as i32;
        let y1 = roi.y.saturating_add(roi.height.saturating_sub(1)) as i32;
        primitives.push(DrawPrimitive::Polyline {
            points: vec![
                PointI { x: x0, y: y0 },
                PointI { x: x1, y: y0 },
                PointI { x: x1, y: y1 },
                PointI { x: x0, y: y1 },
            ],
            closed: true,
            color: roi_color,
        });
    }
    primitives.extend(quads.items.iter().map(|quad| DrawPrimitive::Polyline {
        points: quad.corners.to_vec(),
        closed: true,
        color: quad_color,
    }));
    eidos_draw::PrimitiveDrawer::new(DrawConfig::default()).apply(DrawArgs {
        frame,
        primitives: &primitives,
    })?;
    Ok(())
}

pub(super) fn draw_detection_corner_points(
    frame: &mut FrameLease,
    detections: &ArucoDetections,
) -> Result<(), Box<dyn Error>> {
    let corner_colors = [
        Rgba8::RED,
        Rgba8 {
            r: 0,
            g: 255,
            b: 255,
            a: 255,
        },
        Rgba8 {
            r: 255,
            g: 220,
            b: 0,
            a: 255,
        },
        Rgba8 {
            r: 255,
            g: 0,
            b: 255,
            a: 255,
        },
    ];
    let mut primitives = Vec::with_capacity(detections.items.len() * 4);
    for detection in &detections.items {
        for (index, corner) in detection.quad.corners.iter().enumerate() {
            if index == 0 {
                primitives.push(DrawPrimitive::Crosshair {
                    center: *corner,
                    arm: 5,
                    color: corner_colors[index],
                });
            } else {
                primitives.push(DrawPrimitive::Circle {
                    center: *corner,
                    radius: 3,
                    color: corner_colors[index],
                    filled: true,
                });
            }
        }
    }
    eidos_draw::PrimitiveDrawer::new(DrawConfig::default()).apply(DrawArgs {
        frame,
        primitives: &primitives,
    })?;
    Ok(())
}

pub(super) fn draw_detection_ids(
    frame: &mut FrameLease,
    detections: &ArucoDetections,
) -> Result<(), Box<dyn Error>> {
    if detections.items.is_empty() {
        return Ok(());
    }
    let descriptor = frame.descriptor();
    if descriptor.fourcc != FourCc::RG24 {
        return Err("detection ID overlay must be RG24".into());
    }
    let width = descriptor.width as usize;
    let height = descriptor.height as usize;
    let row_bytes = width.saturating_mul(3);
    let mut planes = frame.planes_mut();
    let Some(mut plane) = planes.pop() else {
        return Err("detection ID overlay frame has no planes".into());
    };
    let stride = plane.stride();
    let data = plane.data();
    require_rows(data, stride, row_bytes, height, "detection ID overlay")?;

    for detection in &detections.items {
        let mut min_x = i32::MAX;
        let mut min_y = i32::MAX;
        for corner in detection.quad.corners {
            min_x = min_x.min(corner.x);
            min_y = min_y.min(corner.y);
        }
        let label = detection.id.to_string();
        let (label_width, label_height) = text_5x7_size(&label, DETECTION_ID_TEXT_SCALE);
        if label_width == 0 || label_height == 0 {
            continue;
        }
        let label_width_i32 = label_width as i32;
        let label_height_i32 = label_height as i32;
        let max_x = (width as i32)
            .saturating_sub(label_width_i32)
            .saturating_sub(DETECTION_ID_TEXT_PADDING * 2 + 1);
        let max_y = (height as i32)
            .saturating_sub(label_height_i32)
            .saturating_sub(DETECTION_ID_TEXT_PADDING * 2 + 1);
        let x = min_x
            .saturating_sub(DETECTION_ID_TEXT_PADDING)
            .clamp(0, max_x.max(0));
        let above_y = min_y
            .saturating_sub(label_height_i32)
            .saturating_sub(DETECTION_ID_TEXT_PADDING * 3);
        let fallback_y = min_y.saturating_add(DETECTION_ID_TEXT_PADDING * 2);
        let y = if above_y >= 0 { above_y } else { fallback_y }.clamp(0, max_y.max(0));
        let box_width = label_width + (DETECTION_ID_TEXT_PADDING as usize) * 2;
        let box_height = label_height + (DETECTION_ID_TEXT_PADDING as usize) * 2;
        fill_rect_rg24(
            data,
            stride,
            width,
            height,
            x as usize,
            y as usize,
            box_width,
            box_height,
            [0, 0, 0],
        );
        draw_text_5x7_rg24(
            data,
            stride,
            width,
            height,
            x.saturating_add(DETECTION_ID_TEXT_PADDING) as usize,
            y.saturating_add(DETECTION_ID_TEXT_PADDING) as usize,
            &label,
            DETECTION_ID_TEXT_SCALE,
            [255, 245, 0],
        );
    }

    Ok(())
}

const DETECTION_ID_TEXT_SCALE: usize = 2;
const DETECTION_ID_TEXT_PADDING: i32 = 2;

fn text_5x7_size(text: &str, scale: usize) -> (usize, usize) {
    let glyphs = text.chars().count();
    if glyphs == 0 {
        return (0, 0);
    }
    let width = glyphs
        .saturating_mul(5 * scale)
        .saturating_add(glyphs.saturating_sub(1).saturating_mul(scale));
    (width, 7 * scale)
}

fn draw_text_5x7_rg24(
    data: &mut [u8],
    stride: usize,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    text: &str,
    scale: usize,
    color: [u8; 3],
) {
    let mut cursor_x = x;
    for ch in text.chars() {
        let glyph = glyph_5x7(ch);
        for (row, bits) in glyph.iter().enumerate() {
            for col in 0..5 {
                if bits & (1 << (4 - col)) == 0 {
                    continue;
                }
                fill_rect_rg24(
                    data,
                    stride,
                    width,
                    height,
                    cursor_x + col * scale,
                    y + row * scale,
                    scale,
                    scale,
                    color,
                );
            }
        }
        cursor_x = cursor_x.saturating_add(6 * scale);
    }
}

fn fill_rect_rg24(
    data: &mut [u8],
    stride: usize,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    rect_width: usize,
    rect_height: usize,
    color: [u8; 3],
) {
    let x_end = x.saturating_add(rect_width).min(width);
    let y_end = y.saturating_add(rect_height).min(height);
    if x >= x_end || y >= y_end {
        return;
    }
    for row in y..y_end {
        let row_start = row.saturating_mul(stride);
        for col in x..x_end {
            let offset = row_start + col.saturating_mul(3);
            if offset + 2 < data.len() {
                data[offset] = color[0];
                data[offset + 1] = color[1];
                data[offset + 2] = color[2];
            }
        }
    }
}

fn glyph_5x7(ch: char) -> [u8; 7] {
    match ch {
        '0' => [
            0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110,
        ],
        '1' => [
            0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        '2' => [
            0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111,
        ],
        '3' => [
            0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        '4' => [
            0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
        ],
        '5' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b00001, 0b00001, 0b11110,
        ],
        '6' => [
            0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110,
        ],
        '7' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
        ],
        '8' => [
            0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
        ],
        '9' => [
            0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100,
        ],
        _ => [
            0b11111, 0b10001, 0b00010, 0b00100, 0b00100, 0b00000, 0b00100,
        ],
    }
}

pub(super) fn detection_ids(detections: &ArucoDetections) -> String {
    if detections.items.is_empty() {
        return "-".to_string();
    }
    let mut ids = String::new();
    for (index, detection) in detections.items.iter().enumerate() {
        if index > 0 {
            ids.push(',');
        }
        ids.push_str(&detection.id.to_string());
    }
    ids
}

pub(super) fn save_luma_capture(
    args: &Args,
    source_fourcc: FourCc,
    width: usize,
    height: usize,
    frame_index: usize,
    capture_index: usize,
    raw_luma: &[u8],
    detections: &ArucoDetections,
) -> Result<PathBuf, Box<dyn Error>> {
    if raw_luma.len() != width.saturating_mul(height) {
        return Err("raw luma size does not match active camera resolution".into());
    }
    fs::create_dir_all(&args.capture_dir)?;
    let timestamp_ms = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
    let dictionary = dictionary_label(args.dictionary);
    let stem = format!(
        "eidos_live_{timestamp_ms}_frame{frame_index:06}_cap{capture_index:03}_{width}x{height}_{dictionary}"
    );
    let raw_path = args.capture_dir.join(format!("{stem}.gray.raw"));
    let pgm_path = args.capture_dir.join(format!("{stem}.pgm"));
    let meta_path = args.capture_dir.join(format!("{stem}.txt"));

    fs::write(&raw_path, raw_luma)?;
    write_pgm(&pgm_path, width, height, raw_luma)?;
    let ids = detection_ids(detections);
    let profile = args.profile.label();
    let raw_runner_profile = args.profile.raw_runner_profile();
    let detector = args.profile.detector_label();
    let metadata = format!(
        "mode=SINGLE_DETECTOR_PROFILE\n\
         detector={detector}\n\
         profile={profile}\n\
         hybrid_wrapper=false\n\
         width={width}\n\
         height={height}\n\
         format=R8\n\
         source_fourcc={source_fourcc}\n\
         dictionary={dictionary}\n\
         frame_index={frame_index}\n\
         capture_index={capture_index}\n\
         detections={}\n\
         ids={ids}\n\
         raw={}\n\
         pgm={}\n\
         replay_command=target/release/styx_aruco16h5_realtime --width {width} --height {height} --dictionary {dictionary} --profile {profile}\n\
         component_bench_command=cargo run --release -p eidos-benches --features rayon --bin video_aruco_component_prefilter -- --raw-gray {} --width {width} --height {height} --dictionary {dictionary} --profile {raw_runner_profile} --total-only\n",
        detections.items.len(),
        raw_path.display(),
        pgm_path.display(),
        raw_path.display(),
    );
    fs::write(meta_path, metadata)?;
    Ok(raw_path)
}

fn write_pgm(
    path: &Path,
    width: usize,
    height: usize,
    raw_luma: &[u8],
) -> Result<(), Box<dyn Error>> {
    let mut bytes = format!("P5\n{width} {height}\n255\n").into_bytes();
    bytes.extend_from_slice(raw_luma);
    fs::write(path, bytes)?;
    Ok(())
}

pub(super) fn dictionary_label(dictionary: ArucoDictionaryKind) -> &'static str {
    match dictionary {
        ArucoDictionaryKind::Aruco4x4_50 => "aruco4x4_50",
        ArucoDictionaryKind::Aruco4x4_100 => "aruco4x4_100",
        ArucoDictionaryKind::Aruco4x4_250 => "aruco4x4_250",
        ArucoDictionaryKind::Aruco4x4_1000 => "aruco4x4_1000",
        ArucoDictionaryKind::Aruco5x5_50 => "aruco5x5_50",
        ArucoDictionaryKind::Aruco5x5_100 => "aruco5x5_100",
        ArucoDictionaryKind::Aruco5x5_250 => "aruco5x5_250",
        ArucoDictionaryKind::Aruco5x5_1000 => "aruco5x5_1000",
        ArucoDictionaryKind::Aruco6x6_50 => "aruco6x6_50",
        ArucoDictionaryKind::Aruco6x6_100 => "aruco6x6_100",
        ArucoDictionaryKind::Aruco6x6_250 => "aruco6x6_250",
        ArucoDictionaryKind::Aruco6x6_1000 => "aruco6x6_1000",
        ArucoDictionaryKind::Aruco7x7_50 => "aruco7x7_50",
        ArucoDictionaryKind::Aruco7x7_100 => "aruco7x7_100",
        ArucoDictionaryKind::Aruco7x7_250 => "aruco7x7_250",
        ArucoDictionaryKind::Aruco7x7_1000 => "aruco7x7_1000",
        ArucoDictionaryKind::ArucoOriginal => "aruco_original",
        ArucoDictionaryKind::ArucoMip36h12 => "aruco_mip36h12",
        ArucoDictionaryKind::AprilTag16h5 => "apriltag16h5",
        ArucoDictionaryKind::AprilTag25h9 => "apriltag25h9",
        ArucoDictionaryKind::AprilTag36h10 => "apriltag36h10",
        ArucoDictionaryKind::AprilTag36h11 => "apriltag36h11",
    }
}
