//! Wide-angle fisheye, tilted close-up, and outlier-marker tests for ChArUco.

use super::render::{Pose, charuco_shade, pose};
use super::{CharucoBoard, CharucoDetector, CharucoLayout};
use eidos_aruco::{ArucoDictionaryKind as Kind, BitGrid, dictionary};
use eidos_calibration::{
    CameraCalibration, CameraIntrinsics, DistortionCoefficients, LensModel, Point2, distort_norm,
};
use eidos_core::prelude::*;
use eidos_test_fixtures::{FixtureSize, FrameFixture};

/// Raze-like wide-angle fisheye camera (`fx = 557` at `1280` wide, >120 deg FOV).
fn wide_fisheye_camera(width: usize, height: usize) -> CameraCalibration {
    let scale = width as f64 / 1280.0;
    CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: 557.0 * scale,
            fy: 557.0 * scale,
            cx: width as f64 * 0.5,
            cy: height as f64 * 0.5,
            skew: 0.0,
        },
        distortion: DistortionCoefficients {
            k1: -0.04,
            k2: 0.012,
            k3: -0.004,
            k4: 0.0008,
            ..DistortionCoefficients::default()
        },
        undistort_iters: 8,
        lens_model: LensModel::Fisheye,
    }
}

fn frame_of_size(luma: &[u8], width: usize, height: usize) -> eidos_core::FrameLease {
    let mut frame = FrameFixture::new(FixtureSize {
        width: width as u32,
        height: height as u32,
    })
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            row.data()[..width].copy_from_slice(&luma[y * width..(y + 1) * width]);
        });
    frame
}

fn project_fisheye(cal: &CameraCalibration, p: &Pose, x: f64, y: f64) -> Option<(f64, f64)> {
    let r = p.matrix;
    let cam = [
        r[0][0] * x + r[0][1] * y + p.t[0],
        r[1][0] * x + r[1][1] * y + p.t[1],
        r[2][0] * x + r[2][1] * y + p.t[2],
    ];
    if cam[2] <= 1e-9 {
        return None;
    }
    let norm = Point2 {
        x: cam[0] / cam[2],
        y: cam[1] / cam[2],
    };
    let d = distort_norm(norm, cal.distortion, cal.lens_model);
    let k = cal.intrinsics;
    Some((k.fx * d.x + k.cx, k.fy * d.y + k.cy))
}

/// Exact inverse of equidistant fisheye `distort_norm` via 1D Newton on `theta`.
fn undistort_fisheye_exact(distorted: Point2, d: DistortionCoefficients) -> Point2 {
    let rd = (distorted.x * distorted.x + distorted.y * distorted.y).sqrt();
    if rd < 1e-12 {
        return distorted;
    }
    let mut theta = rd.min(1.45);
    for _ in 0..10 {
        let t2 = theta * theta;
        let t4 = t2 * t2;
        let t6 = t4 * t2;
        let t8 = t4 * t4;
        let f = theta * (1.0 + d.k1 * t2 + d.k2 * t4 + d.k3 * t6 + d.k4 * t8) - rd;
        let df = 1.0 + 3.0 * d.k1 * t2 + 5.0 * d.k2 * t4 + 7.0 * d.k3 * t6 + 9.0 * d.k4 * t8;
        if df.abs() < 1e-12 {
            break;
        }
        let step = f / df;
        theta = (theta - step).clamp(0.0, 1.52);
        if step.abs() < 1e-13 {
            break;
        }
    }
    let rp = theta.tan();
    let scale = rp / rd;
    Point2 {
        x: distorted.x * scale,
        y: distorted.y * scale,
    }
}

/// Fast 2x2 supersampled wide-angle fisheye renderer (keeps 1280x800 fast in tests).
fn render_fisheye(
    cal: &CameraCalibration,
    width: usize,
    height: usize,
    p: &Pose,
    shade: &dyn Fn(f64, f64) -> u8,
    noise_amplitude: f64,
    seed: u64,
) -> Vec<u8> {
    let r = p.matrix;
    let t = p.t;
    let k = cal.intrinsics;
    let mut out = vec![200u8; width * height];
    const OFFSETS: [(f64, f64); 4] = [(-0.25, -0.25), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25)];
    for y in 0..height {
        for x in 0..width {
            let mut acc = 0.0f64;
            for &(ox, oy) in &OFFSETS {
                let u = x as f64 + ox;
                let v = y as f64 + oy;
                let distorted = Point2 {
                    x: (u - k.cx) / k.fx,
                    y: (v - k.cy) / k.fy,
                };
                let ray = undistort_fisheye_exact(distorted, cal.distortion);
                // Solve [r0, r1, -ray] * [bx, by, lambda]^T = -t.
                let a00 = r[0][0];
                let a01 = r[0][1];
                let a02 = -ray.x;
                let a10 = r[1][0];
                let a11 = r[1][1];
                let a12 = -ray.y;
                let a20 = r[2][0];
                let a21 = r[2][1];
                let a22 = -1.0;
                let det = a00 * (a11 * a22 - a12 * a21) - a01 * (a10 * a22 - a12 * a20)
                    + a02 * (a10 * a21 - a11 * a20);
                let val = if det.abs() > 1e-12 {
                    let b0 = -t[0];
                    let b1 = -t[1];
                    let b2 = -t[2];
                    let lambda = (a00 * (a11 * b2 - b1 * a21) - a01 * (a10 * b2 - b1 * a20)
                        + b0 * (a10 * a21 - a11 * a20))
                        / det;
                    if lambda > 0.0 {
                        let bx = (b0 * (a11 * a22 - a12 * a21) - a01 * (b1 * a22 - a12 * b2)
                            + a02 * (b1 * a21 - a11 * b2))
                            / det;
                        let by = (a00 * (b1 * a22 - a12 * b2) - b0 * (a10 * a22 - a12 * a20)
                            + a02 * (a10 * b2 - b1 * a20))
                            / det;
                        f64::from(shade(bx, by))
                    } else {
                        200.0
                    }
                } else {
                    200.0
                };
                acc += val;
            }
            out[y * width + x] = (acc * 0.25).round().clamp(0.0, 255.0) as u8;
        }
    }
    if noise_amplitude > 0.0 {
        let mut state = seed | 1;
        for value in &mut out {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let unit = (state % 10_000) as f64 / 10_000.0 * 2.0 - 1.0;
            *value = (f64::from(*value) + unit * noise_amplitude)
                .round()
                .clamp(0.0, 255.0) as u8;
        }
    }
    out
}

/// Stamps a crisp square ArUco marker (with white quiet zone) onto `luma` at `(x0, y0)`.
fn stamp_marker(
    luma: &mut [u8],
    width: usize,
    height: usize,
    kind: Kind,
    id: u32,
    x0: usize,
    y0: usize,
    size_px: usize,
) {
    let dict = dictionary(kind);
    let grid = BitGrid::from_marker(dict, id, 0).expect("valid marker id");
    let cells = usize::from(dict.marker_size) + 2;
    let quiet = (size_px / 6).max(4);
    let y_start = y0.saturating_sub(quiet);
    let x_start = x0.saturating_sub(quiet);
    let y_end = (y0 + size_px + quiet).min(height);
    let x_end = (x0 + size_px + quiet).min(width);
    for y in y_start..y_end {
        for x in x_start..x_end {
            luma[y * width + x] = 235;
        }
    }
    for y in y0..(y0 + size_px).min(height) {
        let cj = ((y - y0) * cells) / size_px;
        for x in x0..(x0 + size_px).min(width) {
            let ci = ((x - x0) * cells) / size_px;
            let white =
                ci > 0 && cj > 0 && ci + 1 < cells && cj + 1 < cells && grid.bit(ci - 1, cj - 1);
            luma[y * width + x] = if white { 235 } else { 25 };
        }
    }
}

#[test]
fn charuco_wide_fisheye_tilted_keeps_outer_corners() {
    // 8x6 ChArUco board viewed through Raze's wide-angle fisheye lens (fx=557 @ 1280x800).
    let width = 1280usize;
    let height = 800usize;
    let cal = wide_fisheye_camera(width, height);
    let board = CharucoBoard::new(8, 6, 0.04, 0.03, Kind::Aruco4x4_50)
        .expect("board")
        .with_layout(CharucoLayout::Standard);
    let shade = charuco_shade(&board);
    let mut detector = CharucoDetector::new(board.clone());

    // Board center in board coordinates: ((8-2)/2 * 0.04, (6-2)/2 * 0.04) = (0.12, 0.08).
    // Close-up & tilted views spanning deep into the wide-angle fisheye periphery.
    let poses: [(&str, [f64; 3], [f64; 3]); 4] = [
        (
            "close-up centered",
            [0.08, -0.06, 0.02],
            [-0.12, -0.08, 0.24],
        ),
        (
            "tilted pitch+yaw",
            [0.52, -0.35, 0.08],
            [-0.14, -0.07, 0.27],
        ),
        (
            "tilted toward right edge",
            [-0.25, 0.55, -0.10],
            [-0.02, -0.09, 0.28],
        ),
        (
            "tilted toward top-left",
            [0.40, 0.42, 0.15],
            [-0.20, -0.13, 0.28],
        ),
    ];

    let outer_ids: Vec<u32> = (0..board.corner_count() as u32)
        .filter(|&id| {
            let cols = board.squares_x() - 1;
            let rows = board.squares_y() - 1;
            let r = id / cols;
            let c = id % cols;
            r == 0 || r + 1 == rows || c == 0 || c + 1 == cols
        })
        .collect();

    for (idx, (label, rvec, t)) in poses.iter().enumerate() {
        let p = pose(*rvec, *t);
        let luma = render_fisheye(&cal, width, height, &p, &shade, 2.5, 500 + idx as u64);
        let frame = frame_of_size(&luma, width, height);
        let det = detector
            .detect(&frame)
            .expect("detect")
            .unwrap_or_else(|| panic!("{label}: wide-angle fisheye board was dropped (None)"));

        let visible_total = (0..board.corner_count() as u32)
            .filter(|&id| {
                let obj = board.object_point(id).expect("obj");
                project_fisheye(&cal, &p, obj.x, obj.y).is_some_and(|(u, v)| {
                    u >= 20.0 && v >= 20.0 && u < (width - 20) as f64 && v < (height - 20) as f64
                })
            })
            .count();

        let outer_found = det
            .corners
            .iter()
            .filter(|c| outer_ids.contains(&c.id))
            .count();

        let mut worst_px = 0.0f64;
        for c in &det.corners {
            let (u, v) = project_fisheye(&cal, &p, c.object.x, c.object.y).expect("in front");
            let err = ((c.position.u - u).powi(2) + (c.position.v - v).powi(2)).sqrt();
            worst_px = worst_px.max(err);
        }

        assert!(
            det.corners.len() * 10 >= visible_total * 8 && det.corners.len() >= 25,
            "{label}: only {}/{} corners detected (outer {outer_found}/{})",
            det.corners.len(),
            visible_total,
            outer_ids.len()
        );
        assert!(
            outer_found >= outer_ids.len() * 7 / 10,
            "{label}: too few outer-edge corners kept ({outer_found}/{})",
            outer_ids.len()
        );
        assert!(
            worst_px < 0.75,
            "{label}: worst corner error {worst_px:.3} px"
        );
    }
}

#[test]
fn charuco_single_outlier_marker_does_not_kill_board() {
    // Render a fisheye board, occlude one board marker (id 0) and stamp a stray
    // copy of that exact marker id in an unrelated corner of the image.
    let width = 1280usize;
    let height = 800usize;
    let cal = wide_fisheye_camera(width, height);
    let board = CharucoBoard::new(8, 6, 0.04, 0.03, Kind::Aruco4x4_50).expect("board");
    let shade = charuco_shade(&board);
    let mut detector = CharucoDetector::new(board.clone());

    let p = pose([0.28, -0.22, 0.05], [-0.10, -0.07, 0.34]);
    let mut luma = render_fisheye(&cal, width, height, &p, &shade, 2.0, 901);

    // Erase marker 0 on the board by covering its projected bounding box,
    // then stamp marker 0 as a false/outlier marker far away in the top-left corner.
    let m0_obj = board.marker_corners(0).expect("m0");
    let mut min_u = f64::MAX;
    let mut max_u = f64::MIN;
    let mut min_v = f64::MAX;
    let mut max_v = f64::MIN;
    for o in &m0_obj {
        let (u, v) = project_fisheye(&cal, &p, o.x, o.y).expect("in front");
        min_u = min_u.min(u);
        max_u = max_u.max(u);
        min_v = min_v.min(v);
        max_v = max_v.max(v);
    }
    for y in
        (min_v.floor() as usize).saturating_sub(4)..=(max_v.ceil() as usize + 4).min(height - 1)
    {
        for x in
            (min_u.floor() as usize).saturating_sub(4)..=(max_u.ceil() as usize + 4).min(width - 1)
        {
            luma[y * width + x] = 180;
        }
    }
    let m0_id = board.marker_id(0).expect("id 0");
    stamp_marker(
        &mut luma,
        width,
        height,
        Kind::Aruco4x4_50,
        m0_id,
        40,
        40,
        64,
    );

    let frame = frame_of_size(&luma, width, height);
    let det = detector
        .detect(&frame)
        .expect("detect")
        .expect("single outlier marker must not kill board detection");

    assert!(
        det.markers.iter().all(|m| m.id != m0_id),
        "outlier marker id {m0_id} should be filtered out"
    );
    assert!(
        det.markers.len() >= 15,
        "expected most valid markers kept, got {}",
        det.markers.len()
    );
    assert!(
        det.corners.len() >= 25,
        "expected most chessboard corners kept, got {}",
        det.corners.len()
    );
    for c in &det.corners {
        let (u, v) = project_fisheye(&cal, &p, c.object.x, c.object.y).expect("in front");
        let err = ((c.position.u - u).powi(2) + (c.position.v - v).powi(2)).sqrt();
        assert!(err < 1.0, "corner {} error {err:.3} px", c.id);
    }
}

#[test]
fn charuco_duplicate_id_stray_marker_keeps_board_marker() {
    // Stamp a duplicate copy of visible board marker 0 in the top-left corner
    // (where raster-order decoding encounters it BEFORE the real board marker).
    // Consensus must keep the real board marker and reject the stray copy.
    let width = 1280usize;
    let height = 800usize;
    let cal = wide_fisheye_camera(width, height);
    let board = CharucoBoard::new(8, 6, 0.04, 0.03, Kind::Aruco4x4_50).expect("board");
    let shade = charuco_shade(&board);
    let mut detector = CharucoDetector::new(board.clone());

    let p = pose([0.22, -0.18, 0.04], [-0.10, -0.07, 0.34]);
    let mut luma = render_fisheye(&cal, width, height, &p, &shade, 2.0, 902);
    let m0_id = board.marker_id(0).expect("id 0");
    stamp_marker(
        &mut luma,
        width,
        height,
        Kind::Aruco4x4_50,
        m0_id,
        32,
        32,
        64,
    );

    let frame = frame_of_size(&luma, width, height);
    let det = detector
        .detect(&frame)
        .expect("detect")
        .expect("duplicate stray marker must not kill board detection");

    // Marker 0 should still be present, at its true board position (not at (32, 32)).
    let kept_m0 = det
        .markers
        .iter()
        .find(|m| m.id == m0_id)
        .expect("real marker 0 kept");
    let mean_u: f64 = kept_m0.corners.iter().map(|c| c.u).sum::<f64>() * 0.25;
    assert!(
        mean_u > 200.0,
        "kept marker 0 should be on the board, not the stray at u={mean_u:.1}"
    );
    assert!(
        det.corners.len() >= 30,
        "expected nearly all corners kept, got {}",
        det.corners.len()
    );
}

#[test]
fn charuco_closeup_highres_4x4_1000_decodes_thick_borders() {
    // Matches the real Raze #1 8x8 Aruco4x4_1000 close-up board at 1280x800
    // (square ~95-120 px, marker borders ~14-18 px thick) where a narrow
    // full-res radius=3 adaptive threshold hollows out marker borders.
    let width = 1280usize;
    let height = 800usize;
    let cal = wide_fisheye_camera(width, height);
    let board = CharucoBoard::new(8, 8, 0.025, 0.018, Kind::Aruco4x4_1000).expect("board");
    let shade = charuco_shade(&board);
    let mut detector = CharucoDetector::new(board.clone());

    let p = pose([0.32, -0.22, 0.06], [-0.075, -0.075, 0.16]);
    let luma = render_fisheye(&cal, width, height, &p, &shade, 2.5, 1101);
    let frame = frame_of_size(&luma, width, height);
    let det = detector
        .detect(&frame)
        .expect("detect")
        .expect("close-up 1280x800 4x4_1000 board detected");

    assert!(
        det.markers.len() >= 20,
        "expected thick-border markers to decode, got {}",
        det.markers.len()
    );
    assert!(
        det.corners.len() >= 30,
        "expected high corner recall, got {}",
        det.corners.len()
    );
    for c in &det.corners {
        let (u, v) = project_fisheye(&cal, &p, c.object.x, c.object.y).expect("in front");
        let err = ((c.position.u - u).powi(2) + (c.position.v - v).powi(2)).sqrt();
        assert!(err < 1.0, "corner {} error {err:.3} px", c.id);
    }
}

#[test]
fn charuco_half_occluded_fisheye_board_never_extrapolates_outliers() {
    // Simulates a tilted close-up wide-angle fisheye 8x8 board where only the
    // top ~3 rows of markers decode while the lower half remains high-contrast
    // checkerboard clutter (the exact failure mode that previously caused
    // 100-230 px extrapolated outlier corners on 1280x800 / 1280x720).
    let width = 1280usize;
    let height = 800usize;
    let cal = wide_fisheye_camera(width, height);
    let board = CharucoBoard::new(8, 8, 0.025, 0.018, Kind::Aruco4x4_1000).expect("board");
    let shade = charuco_shade(&board);
    let mut detector = CharucoDetector::new(board.clone());

    let p = pose([0.45, -0.25, 0.05], [-0.075, -0.075, 0.18]);
    let mut luma = render_fisheye(&cal, width, height, &p, &shade, 2.5, 1102);

    // Erase only the interior payloads of markers in rows >= 3 so those markers
    // cannot decode while keeping all chessboard edges and surrounding clutter.
    for index in 0..board.marker_count() {
        let Some((row, _)) = board.marker_square(index) else {
            continue;
        };
        if row < 3 {
            continue;
        }
        let obj = board.marker_corners(index).expect("marker corners");
        let cx = 0.25 * (obj[0].x + obj[1].x + obj[2].x + obj[3].x);
        let cy = 0.25 * (obj[0].y + obj[1].y + obj[2].y + obj[3].y);
        if let Some((u, v)) = project_fisheye(&cal, &p, cx, cy) {
            let cu = u.round() as i64;
            let cv = v.round() as i64;
            for dy in -14..=14 {
                let py = cv + dy;
                if py < 0 || py >= height as i64 {
                    continue;
                }
                for dx in -14..=14 {
                    let px = cu + dx;
                    if px >= 0 && px < width as i64 {
                        luma[py as usize * width + px as usize] = 180;
                    }
                }
            }
        }
    }

    let frame = frame_of_size(&luma, width, height);
    let det = detector
        .detect(&frame)
        .expect("detect")
        .expect("top-half board detected");

    assert!(
        det.corners.len() >= 12,
        "expected supported top-half corners, got {}",
        det.corners.len()
    );
    for c in &det.corners {
        let (u, v) = project_fisheye(&cal, &p, c.object.x, c.object.y).expect("in front");
        let err = ((c.position.u - u).powi(2) + (c.position.v - v).powi(2)).sqrt();
        assert!(
            err < 1.5,
            "corner {} extrapolated outlier error {err:.3} px (markers={})",
            c.id,
            det.markers.len()
        );
    }
}

#[test]
#[ignore = "latency benchmark helper; run with --release -- --ignored --nocapture"]
fn charuco_bench_latency() {
    use std::time::Instant;

    let board = CharucoBoard::new(8, 6, 0.04, 0.03, Kind::Aruco4x4_50).expect("board");
    let shade = charuco_shade(&board);
    for (width, height) in [(640usize, 400usize), (1280usize, 800usize)] {
        let cal = wide_fisheye_camera(width, height);
        let p = pose([0.25, -0.20, 0.05], [-0.12, -0.08, 0.30]);
        let luma = render_fisheye(&cal, width, height, &p, &shade, 2.0, 777);
        let frame = frame_of_size(&luma, width, height);
        let empty = vec![128u8; width * height];
        let empty_frame = frame_of_size(&empty, width, height);
        let mut detector = CharucoDetector::new(board.clone());

        // Warmup
        let mut found_corners = 0usize;
        let mut found_markers = 0usize;
        for _ in 0..3 {
            if let Some(d) = detector.detect(&frame).expect("detect") {
                found_corners = d.corners.len();
                found_markers = d.markers.len();
            }
            let _ = detector.detect(&empty_frame).expect("detect");
        }

        let iters = 20usize;
        let mut times_ms = Vec::with_capacity(iters);
        for _ in 0..iters {
            let t0 = Instant::now();
            let _ = detector.detect(&frame).expect("detect");
            times_ms.push(t0.elapsed().as_secs_f64() * 1000.0);
        }
        times_ms.sort_by(|a, b| a.total_cmp(b));
        let med = times_ms[iters / 2];
        let p95 = times_ms[(iters * 95) / 100];

        let mut empty_ms = Vec::with_capacity(iters);
        for _ in 0..iters {
            let t0 = Instant::now();
            let _ = detector.detect(&empty_frame).expect("detect");
            empty_ms.push(t0.elapsed().as_secs_f64() * 1000.0);
        }
        empty_ms.sort_by(|a, b| a.total_cmp(b));
        let empty_med = empty_ms[iters / 2];

        // Report via assert failure? No, eprintln is allowed in tests.
        let _ = (
            width,
            height,
            med,
            p95,
            empty_med,
            found_markers,
            found_corners,
        );
        #[allow(clippy::print_stderr)]
        {
            eprintln!(
                "charuco {width}x{height}: board med={med:.3} ms p95={p95:.3} ms (markers={found_markers}, corners={found_corners}) | empty med={empty_med:.3} ms"
            );
        }
    }
}
