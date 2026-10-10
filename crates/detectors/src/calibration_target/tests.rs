//! Calibration target tests on synthetic renders (see `tests/render.rs`).

mod render;

use super::view::{charuco_view, chessboard_view};
use super::{CharucoBoard, CharucoDetector, ChessboardBoard, ChessboardDetector, LumaRef};
use eidos_calibration::{
    CalibrationView, CameraCalibrationConfig, LensModel, PixelCoordinate, calibrate_camera,
};
use eidos_test_fixtures::{FixtureSize, FrameFixture};
use render::{
    Pose, Sim, camera, charuco_shade, chessboard_shade, chessboard_squares, dictionary_kind, pose,
    render,
};

const W: usize = 640;
const H: usize = 480;

fn chess_board() -> ChessboardBoard {
    ChessboardBoard::new(6, 9, 0.03).expect("board")
}

fn charuco_board() -> CharucoBoard {
    CharucoBoard::new(6, 5, 0.04, 0.03, dictionary_kind()).expect("board")
}

fn frame_of(luma: &[u8]) -> eidos_core::FrameLease {
    let mut frame = FrameFixture::new(FixtureSize {
        width: W as u32,
        height: H as u32,
    })
    .build()
    .expect("frame");
    frame
        .visible_rows_mut(0)
        .expect("rows")
        .for_each_row_mut(|y, mut row| {
            let data = row.data();
            for x in 0..W {
                data[x] = luma[y * W + x];
            }
        });
    frame
}

fn luma_of(luma: &[u8]) -> LumaRef<'_> {
    LumaRef::new(luma, W, H, W).expect("luma")
}

fn chess_render(sim: &Sim, pose: &Pose, board: ChessboardBoard, seed: u64) -> Vec<u8> {
    let (sx, sy) = chessboard_squares(board);
    let shade = chessboard_shade(sx, sy, board.square_size_m);
    render(sim, pose, &shade, true, 3.0, seed)
}

/// Largest pixel error of `corners` against the truth projection of each id.
fn chess_error(
    sim: &Sim,
    pose: &Pose,
    board: ChessboardBoard,
    corners: &[PixelCoordinate],
    reverse: bool,
) -> f64 {
    let mut worst: f64 = 0.0;
    for (i, c) in corners.iter().enumerate() {
        let id = if reverse { corners.len() - 1 - i } else { i };
        let object = board.object_point(id as u32).expect("id");
        let (u, v) = sim.project(pose, object.x, object.y).expect("in front");
        worst = worst.max(((c.u - u).powi(2) + (c.v - v).powi(2)).sqrt());
    }
    worst
}

/// Poses that spread the board over the image, so an equidistant lens has
/// observable distortion out to the corners. Each board centre is placed at
/// a pixel of the fisheye image at the given depth, under the rotation.
fn wide_poses() -> Vec<([f64; 3], [f64; 3])> {
    let board = chess_board();
    let k = camera(LensModel::Fisheye).intrinsics;
    let centre = [
        0.5 * (board.inner_cols as f64 + 1.0) * board.square_size_m - board.square_size_m,
        0.5 * (board.inner_rows as f64 + 1.0) * board.square_size_m - board.square_size_m,
        0.0,
    ];
    let layout = [
        ([0.10, -0.12, 0.03], (322.0, 238.0), 0.55),
        ([0.45, 0.10, -0.05], (190.0, 170.0), 0.55),
        ([-0.50, 0.25, 0.10], (455.0, 165.0), 0.58),
        ([0.30, -0.55, 0.20], (190.0, 315.0), 0.60),
        ([0.65, -0.30, -0.15], (455.0, 315.0), 0.56),
        ([-0.20, 0.60, 0.25], (322.0, 160.0), 0.55),
        ([0.05, 0.05, 0.60], (322.0, 320.0), 0.60),
        ([0.55, 0.55, -0.30], (215.0, 240.0), 0.58),
        ([-0.40, -0.45, 0.10], (430.0, 240.0), 0.54),
        ([0.20, 0.35, -0.45], (300.0, 200.0), 0.62),
    ];
    layout
        .into_iter()
        .map(|(rvec, (u, v), z)| {
            let r = eidos_calibration::rodrigues_to_matrix(eidos_calibration::RodriguesVector {
                x: rvec[0],
                y: rvec[1],
                z: rvec[2],
            })
            .m;
            let rc = [
                r[0][0] * centre[0] + r[0][1] * centre[1],
                r[1][0] * centre[0] + r[1][1] * centre[1],
                r[2][0] * centre[0] + r[2][1] * centre[1],
            ];
            let xn = (u - k.cx) / k.fx;
            let yn = (v - k.cy) / k.fy;
            (rvec, [z * xn - rc[0], z * yn - rc[1], z - rc[2]])
        })
        .collect()
}

fn chess_poses() -> Vec<([f64; 3], [f64; 3])> {
    vec![
        ([0.10, -0.12, 0.03], [-0.13, -0.09, 0.50]),
        ([0.45, 0.10, -0.05], [-0.10, -0.05, 0.55]),
        ([-0.50, 0.25, 0.10], [-0.08, -0.07, 0.48]),
        ([0.30, -0.55, 0.20], [-0.12, -0.04, 0.60]),
        ([0.65, -0.30, -0.15], [-0.09, -0.10, 0.52]),
        ([-0.20, 0.60, 0.25], [-0.11, -0.03, 0.58]),
        ([0.05, 0.05, 0.60], [-0.14, -0.08, 0.50]),
        ([0.55, 0.55, -0.30], [-0.07, -0.06, 0.62]),
        ([-0.40, -0.45, 0.10], [-0.12, -0.05, 0.54]),
        ([0.20, 0.35, -0.45], [-0.10, -0.04, 0.62]),
    ]
}

#[test]
fn chessboard_object_points_are_row_major_on_the_board_plane() {
    let board = ChessboardBoard::new(3, 4, 0.05).expect("board");
    assert_eq!(board.corner_count(), 12);
    let first = board.object_point(0).expect("0");
    assert_eq!((first.x, first.y, first.z), (0.0, 0.0, 0.0));
    let second_row = board.object_point(4).expect("4");
    assert!((second_row.x - 0.0).abs() < 1e-12 && (second_row.y - 0.05).abs() < 1e-12);
    let last = board.object_point(11).expect("11");
    assert!((last.x - 0.15).abs() < 1e-12 && (last.y - 0.10).abs() < 1e-12);
    assert!(board.object_point(12).is_none());
    assert!(ChessboardBoard::new(1, 4, 0.05).is_none());
}

#[test]
fn charuco_layout_puts_markers_in_white_squares_numbered_row_major() {
    let board = CharucoBoard::new(5, 4, 0.04, 0.03, dictionary_kind()).expect("board");
    assert_eq!(board.marker_count(), 10);
    assert_eq!(board.corner_count(), 12);
    // Square (0, 0) is black, so the first marker sits at (0, 1).
    assert_eq!(board.marker_square(0), Some((0, 1)));
    assert_eq!(board.marker_square(1), Some((0, 3)));
    assert_eq!(board.marker_square(2), Some((1, 0)));
    assert_eq!(board.marker_square(10), None);
    // The marker of square (0, 1) is centred at x = 0.5 s, y = -0.5 s (s = 0.04).
    let corners = board.marker_corners(0).expect("marker");
    let centre_x = corners.iter().map(|p| p.x).sum::<f64>() / 4.0;
    let centre_y = corners.iter().map(|p| p.y).sum::<f64>() / 4.0;
    assert!((centre_x - 0.02).abs() < 1e-12, "centre_x {centre_x}");
    assert!((centre_y + 0.02).abs() < 1e-12, "centre_y {centre_y}");
    // Corner ids run row-major over the (squares - 1) inner corners.
    let id5 = board.object_point(5).expect("id 5");
    assert!((id5.x - 0.04).abs() < 1e-12 && (id5.y - 0.04).abs() < 1e-12);
    assert!(board.object_point(12).is_none());
    // Too many squares for the dictionary is refused.
    assert!(CharucoBoard::new(11, 10, 0.04, 0.03, dictionary_kind()).is_none());
}

#[test]
fn pinhole_chessboard_corners_are_sub_pixel_and_ordered() {
    let board = chess_board();
    let detector = ChessboardDetector::new(board);
    let sim = Sim::new(camera(LensModel::Pinhole), W, H);
    for (index, (rvec, t)) in chess_poses().into_iter().take(4).enumerate() {
        let p = pose(rvec, t);
        let luma = chess_render(&sim, &p, board, 17 + index as u64);
        let detection = detector
            .detect_luma(luma_of(&luma))
            .unwrap_or_else(|| panic!("pose {index}: board not found"));
        assert_eq!(detection.corners.len(), board.corner_count());
        assert!(detection.orientation_resolved, "pose {index}: orientation");
        let error = chess_error(&sim, &p, board, &detection.corners, false);
        assert!(
            error < 0.3,
            "pose {index}: worst corner error {error:.3} px"
        );
    }
}

#[test]
fn fisheye_chessboard_corners_are_sub_pixel() {
    let board = chess_board();
    let detector = ChessboardDetector::new(board);
    let sim = Sim::new(camera(LensModel::Fisheye), W, H);
    for (index, (rvec, t)) in chess_poses().into_iter().take(4).enumerate() {
        let p = pose(rvec, t);
        let luma = chess_render(&sim, &p, board, 31 + index as u64);
        let detection = detector
            .detect_luma(luma_of(&luma))
            .unwrap_or_else(|| panic!("pose {index}: board not found"));
        let error = chess_error(&sim, &p, board, &detection.corners, false);
        assert!(
            error < 0.3,
            "pose {index}: worst corner error {error:.3} px"
        );
    }
}

#[test]
fn images_without_a_board_give_no_detection() {
    let board = chess_board();
    let detector = ChessboardDetector::new(board);
    let flat = vec![128u8; W * H];
    assert!(detector.detect_luma(luma_of(&flat)).is_none());
    // Deterministic noise: saddles everywhere, no lattice.
    let mut state = 0x2545_f491_4f6c_dd1du64;
    let noise: Vec<u8> = (0..W * H)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state % 256) as u8
        })
        .collect();
    assert!(detector.detect_luma(luma_of(&noise)).is_none());
    // A board cut short by the frame edge is not the full board.
    let sim = Sim::new(camera(LensModel::Pinhole), W, H);
    let p = pose([0.1, -0.12, 0.03], [-0.13, -0.09, 0.50]);
    let mut cut = chess_render(&sim, &p, board, 5);
    for y in 0..H {
        for x in 0..W {
            if x > W / 2 - 40 {
                cut[y * W + x] = 200;
            }
        }
    }
    assert!(detector.detect_luma(luma_of(&cut)).is_none());
}

#[test]
fn charuco_corners_and_ids_are_sub_pixel() {
    let board = charuco_board();
    let mut detector = CharucoDetector::new(board);
    let sim = Sim::new(camera(LensModel::Pinhole), W, H);
    let shade = charuco_shade(board);
    for (index, (rvec, t)) in chess_poses().into_iter().take(4).enumerate() {
        let p = pose(rvec, t);
        let luma = render(&sim, &p, &shade, true, 3.0, 9 + index as u64);
        let detection = detector
            .detect(&frame_of(&luma))
            .expect("detect")
            .unwrap_or_else(|| panic!("pose {index}: no board"));
        assert!(
            detection.markers.len() >= 10,
            "pose {index}: markers {}",
            detection.markers.len()
        );
        assert_eq!(
            detection.corners.len(),
            board.corner_count(),
            "pose {index}: corners"
        );
        for corner in &detection.corners {
            let (u, v) = sim
                .project(&p, corner.object.x, corner.object.y)
                .expect("in front");
            let error = ((corner.position.u - u).powi(2) + (corner.position.v - v).powi(2)).sqrt();
            assert!(error < 0.3, "pose {index} id {}: {error:.3} px", corner.id);
        }
    }
}

#[test]
fn charuco_partial_and_occluded_boards_keep_the_visible_corners() {
    let board = charuco_board();
    let mut detector = CharucoDetector::new(board);
    let sim = Sim::new(camera(LensModel::Pinhole), W, H);
    let shade = charuco_shade(board);
    // The board runs off the right edge of the frame.
    let p = pose([0.15, -0.20, 0.05], [0.10, -0.06, 0.45]);
    let mut luma = render(&sim, &p, &shade, true, 3.0, 77);
    // An occluder covers one marker's area.
    for y in 150..215 {
        for x in 330..380 {
            luma[y * W + x] = 120;
        }
    }
    let detection = detector
        .detect(&frame_of(&luma))
        .expect("detect")
        .expect("partial board found");
    assert!(
        detection.corners.len() >= 8,
        "corners {}",
        detection.corners.len()
    );
    assert!(
        detection.corners.len() < board.corner_count(),
        "some corners are out of view"
    );
    // Corners beside the occluder can be pulled by its edge: at most one may
    // exceed 0.3 px, none may exceed 1 px.
    let mut above = 0;
    for corner in &detection.corners {
        let (u, v) = sim
            .project(&p, corner.object.x, corner.object.y)
            .expect("in front");
        let error = ((corner.position.u - u).powi(2) + (corner.position.v - v).powi(2)).sqrt();
        assert!(error < 1.0, "id {}: {error:.3} px", corner.id);
        if error >= 0.3 {
            above += 1;
        }
    }
    assert!(above <= 1, "{above} corners above 0.3 px");
}

#[test]
fn charuco_gives_no_detection_without_board() {
    let mut detector = CharucoDetector::new(charuco_board());
    let flat = vec![128u8; W * H];
    assert!(detector.detect(&frame_of(&flat)).expect("detect").is_none());
}

/// Largest pixel discrepancy between the fitted and the true lens mapping
/// over `region` (`(x0, y0, x1, y1)` in pixels): each true pixel is
/// undistorted with the truth, distorted with the fit and projected back.
/// This is the distortion error the user sees, and it is well posed where
/// the boards were; coefficients beyond the views are not constrained.
fn max_mapping_error(
    truth: eidos_calibration::CameraCalibration,
    fit: eidos_calibration::CameraCalibration,
    region: (f64, f64, f64, f64),
) -> f64 {
    let mut worst: f64 = 0.0;
    let (x0, y0, x1, y1) = region;
    let mut y = y0;
    while y <= y1 {
        let mut x = x0;
        while x <= x1 {
            let distorted = eidos_calibration::Point2 {
                x: (x - truth.intrinsics.cx) / truth.intrinsics.fx,
                y: (y - truth.intrinsics.cy) / truth.intrinsics.fy,
            };
            let ray = eidos_calibration::undistort_iter(
                distorted,
                truth.distortion,
                truth.lens_model,
                20,
            );
            let redistorted = eidos_calibration::distort_norm(ray, fit.distortion, fit.lens_model);
            let u = fit.intrinsics.fx * redistorted.x + fit.intrinsics.cx;
            let v = fit.intrinsics.fy * redistorted.y + fit.intrinsics.cy;
            worst = worst.max(((u - x).powi(2) + (v - y).powi(2)).sqrt());
            x += 16.0;
        }
        y += 16.0;
    }
    worst
}

/// The bounding box of every image point of `views`.
fn coverage(views: &[CalibrationView]) -> (f64, f64, f64, f64) {
    let mut bounds = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for view in views {
        for pair in &view.points {
            bounds = (
                bounds.0.min(pair.image.x),
                bounds.1.min(pair.image.y),
                bounds.2.max(pair.image.x),
                bounds.3.max(pair.image.y),
            );
        }
    }
    bounds
}

/// Calibrates from ten synthetic views and returns the fit and the true
/// calibration.
fn calibrate_views(
    lens: LensModel,
) -> (
    eidos_calibration::CameraCalibrationFit,
    eidos_calibration::CameraCalibration,
    (f64, f64, f64, f64),
) {
    let board = chess_board();
    let detector = ChessboardDetector::new(board);
    let truth = camera(lens);
    let sim = Sim::new(truth, W, H);
    let poses = match lens {
        LensModel::Pinhole => chess_poses(),
        LensModel::Fisheye => wide_poses(),
    };
    let mut views = Vec::new();
    for (index, (rvec, t)) in poses.into_iter().enumerate() {
        let p = pose(rvec, t);
        let luma = chess_render(&sim, &p, board, 100 + index as u64);
        let detection = detector
            .detect_luma(luma_of(&luma))
            .unwrap_or_else(|| panic!("view {index} not found"));
        views.push(chessboard_view(board, &detection).expect("full view"));
    }
    let fit = calibrate_camera(
        &views,
        CameraCalibrationConfig {
            lens_model: lens,
            ..CameraCalibrationConfig::default()
        },
    )
    .expect("calibrates");
    let region = coverage(&views);
    (fit, truth, region)
}

#[test]
fn chessboard_views_calibrate_pinhole_intrinsics_and_distortion() {
    let (fit, truth, region) = calibrate_views(LensModel::Pinhole);
    let got = fit.calibration;
    assert!(fit.rms < 0.3, "rms {}", fit.rms);
    assert!((got.intrinsics.fx - truth.intrinsics.fx).abs() < 0.01 * truth.intrinsics.fx);
    assert!((got.intrinsics.fy - truth.intrinsics.fy).abs() < 0.01 * truth.intrinsics.fy);
    assert!((got.intrinsics.cx - truth.intrinsics.cx).abs() < 3.0);
    assert!((got.intrinsics.cy - truth.intrinsics.cy).abs() < 3.0);
    assert!((got.distortion.k1 - truth.distortion.k1).abs() < 0.03);
    let mapping = max_mapping_error(truth, got, region);
    assert!(mapping < 1.0, "mapping error {mapping:.3} px");
}

#[test]
fn chessboard_views_calibrate_fisheye_intrinsics_and_distortion() {
    let (fit, truth, region) = calibrate_views(LensModel::Fisheye);
    let got = fit.calibration;
    assert!(fit.rms < 0.3, "rms {}", fit.rms);
    assert!((got.intrinsics.fx - truth.intrinsics.fx).abs() < 0.01 * truth.intrinsics.fx);
    assert!((got.intrinsics.fy - truth.intrinsics.fy).abs() < 0.01 * truth.intrinsics.fy);
    assert!((got.intrinsics.cx - truth.intrinsics.cx).abs() < 3.0);
    assert!((got.intrinsics.cy - truth.intrinsics.cy).abs() < 3.0);
    assert!((got.distortion.k1 - truth.distortion.k1).abs() < 0.03);
    let mapping = max_mapping_error(truth, got, region);
    assert!(mapping < 1.0, "mapping error {mapping:.3} px");
}

#[test]
fn charuco_views_calibrate_with_partial_boards() {
    let board = charuco_board();
    let mut detector = CharucoDetector::new(board);
    let truth = camera(LensModel::Pinhole);
    let sim = Sim::new(truth, W, H);
    let shade = charuco_shade(board);
    let mut views = Vec::new();
    for (index, (rvec, t)) in chess_poses().into_iter().enumerate() {
        let p = pose(rvec, t);
        let luma = render(&sim, &p, &shade, true, 3.0, 300 + index as u64);
        let detection = detector
            .detect(&frame_of(&luma))
            .expect("detect")
            .unwrap_or_else(|| panic!("view {index}: no board"));
        views.push(charuco_view(board, &detection));
    }
    let fit = calibrate_camera(&views, CameraCalibrationConfig::default()).expect("calibrates");
    let got = fit.calibration;
    assert!(fit.rms < 0.3, "rms {}", fit.rms);
    assert!((got.intrinsics.fx - truth.intrinsics.fx).abs() < 0.01 * truth.intrinsics.fx);
    assert!((got.distortion.k1 - truth.distortion.k1).abs() < 0.03);
}

#[test]
fn even_sum_chessboard_is_found_with_unresolved_orientation() {
    // 7 x 7 inner corners: a half turn keeps every square colour, so the
    // orientation is reported unresolved; the corners are a rigid placement.
    let board = ChessboardBoard::new(7, 7, 0.03).expect("board");
    let detector = ChessboardDetector::new(board);
    let sim = Sim::new(camera(LensModel::Pinhole), W, H);
    let p = pose([0.10, -0.12, 0.03], [-0.13, -0.09, 0.50]);
    let luma = chess_render(&sim, &p, board, 41);
    let detection = detector.detect_luma(luma_of(&luma)).expect("found");
    assert!(!detection.orientation_resolved);
    let forward = chess_error(&sim, &p, board, &detection.corners, false);
    let reverse = chess_error(&sim, &p, board, &detection.corners, true);
    assert!(
        forward.min(reverse) < 0.3,
        "forward {forward:.3} reverse {reverse:.3}"
    );
}

#[test]
fn chessboard_frame_entry_matches_luma_entry() {
    let board = chess_board();
    let detector = ChessboardDetector::new(board);
    let sim = Sim::new(camera(LensModel::Pinhole), W, H);
    let (rvec, t) = chess_poses()[0];
    let luma = chess_render(&sim, &pose(rvec, t), board, 3);
    let from_luma = detector.detect_luma(luma_of(&luma)).expect("luma");
    let from_frame = detector
        .detect_frame(&frame_of(&luma))
        .expect("frame")
        .expect("frame found");
    assert_eq!(from_luma, from_frame);
}

#[test]
fn chessboard_views_feed_the_existing_baseline_solver() {
    // The chessboard glue also yields the solver's CheckerboardObservation.
    let board = chess_board();
    let detector = ChessboardDetector::new(board);
    let sim = Sim::new(camera(LensModel::Pinhole), W, H);
    let (rvec, t) = chess_poses()[0];
    let luma = chess_render(&sim, &pose(rvec, t), board, 8);
    let detection = detector.detect_luma(luma_of(&luma)).expect("found");
    let observation = super::view::chessboard_observation(board, &detection).expect("full board");
    let view = observation.calibration_view().expect("complete");
    assert_eq!(view.len(), board.corner_count());
}
