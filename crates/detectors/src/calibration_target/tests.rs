//! Calibration target tests on synthetic renders (see `tests/render.rs`).

mod fisheye;
mod render;

use super::view::{charuco_view, chessboard_view};
use super::{
    BoardError, CharucoBoard, CharucoCorner, CharucoDetector, CharucoLayout, ChessboardBoard,
    ChessboardDetector,
};
use eidos_aruco::ArucoDictionaryKind as Kind;
use eidos_calibration::{
    CalibrationPointPair, CalibrationView, CameraCalibration, CameraCalibrationConfig,
    CameraCalibrationFit, CameraIntrinsics, LensModel, PixelCoordinate, Point2, calibrate_camera,
};
use eidos_core::prelude::*;
use eidos_frame::BorrowedLuma;
use eidos_test_fixtures::{FixtureSize, FrameFixture};
use render::{
    Pose, Sim, camera, charuco_shade, charuco_shade_with_rotation, chessboard_shade,
    chessboard_squares, pose, render,
};

const W: usize = 640;
const H: usize = 480;

/// Every dictionary Eidos has.
const ALL_KINDS: [Kind; 22] = [
    Kind::Aruco4x4_50,
    Kind::Aruco4x4_100,
    Kind::Aruco4x4_250,
    Kind::Aruco4x4_1000,
    Kind::Aruco5x5_50,
    Kind::Aruco5x5_100,
    Kind::Aruco5x5_250,
    Kind::Aruco5x5_1000,
    Kind::Aruco6x6_50,
    Kind::Aruco6x6_100,
    Kind::Aruco6x6_250,
    Kind::Aruco6x6_1000,
    Kind::Aruco7x7_50,
    Kind::Aruco7x7_100,
    Kind::Aruco7x7_250,
    Kind::Aruco7x7_1000,
    Kind::ArucoOriginal,
    Kind::ArucoMip36h12,
    Kind::AprilTag16h5,
    Kind::AprilTag25h9,
    Kind::AprilTag36h10,
    Kind::AprilTag36h11,
];

fn chess_board() -> ChessboardBoard {
    ChessboardBoard::new(6, 9, 0.03).expect("board")
}

fn charuco_board() -> CharucoBoard {
    CharucoBoard::new(6, 5, 0.04, 0.03, Kind::Aruco4x4_50).expect("board")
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

fn luma_of(luma: &[u8]) -> BorrowedLuma<'_> {
    BorrowedLuma::grey(luma, W, H, W).expect("luma")
}

fn chess_render(sim: &Sim, pose: &Pose, board: ChessboardBoard, seed: u64) -> Vec<u8> {
    let (sx, sy) = chessboard_squares(board);
    let shade = chessboard_shade(sx, sy, board.square_size());
    render(sim, pose, &shade, true, 3.0, seed)
}

fn charuco_render(sim: &Sim, pose: &Pose, board: &CharucoBoard, seed: u64) -> Vec<u8> {
    let shade = charuco_shade(board);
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

/// Largest pixel error of the ChArUco corners against the truth projection of
/// their own board point. Also checks that each corner's object point is the
/// board's point for its id.
fn charuco_error(sim: &Sim, pose: &Pose, board: &CharucoBoard, corners: &[CharucoCorner]) -> f64 {
    let mut worst: f64 = 0.0;
    for corner in corners {
        let object = board.object_point(corner.id).expect("id");
        assert!(
            (corner.object.x - object.x).abs() < 1e-12
                && (corner.object.y - object.y).abs() < 1e-12,
            "id {}: object point {:?} is not the board's {:?}",
            corner.id,
            corner.object,
            object
        );
        let (u, v) = sim.project(pose, object.x, object.y).expect("in front");
        worst =
            worst.max(((corner.position.u - u).powi(2) + (corner.position.v - v).powi(2)).sqrt());
    }
    worst
}

/// Centre (of the inner-corner grid) and extent of a board's squares, in the
/// board frame: the squares span `squares_x * s` by `squares_y * s`.
fn squares_frame(squares_x: u32, squares_y: u32, s: f64) -> ((f64, f64), (f64, f64)) {
    let centre = (
        (f64::from(squares_x) - 2.0) * 0.5 * s,
        (f64::from(squares_y) - 2.0) * 0.5 * s,
    );
    let extent = (f64::from(squares_x) * s, f64::from(squares_y) * s);
    (centre, extent)
}

/// The pose of a board whose `centre` (board metres, `z = 0`) projects to
/// pixel `(u, v)` at depth `z` under rotation `rvec`.
fn place(
    rvec: [f64; 3],
    centre: (f64, f64),
    (u, v): (f64, f64),
    z: f64,
    k: CameraIntrinsics,
) -> ([f64; 3], [f64; 3]) {
    let r = eidos_calibration::rodrigues_to_matrix(eidos_calibration::RodriguesVector {
        x: rvec[0],
        y: rvec[1],
        z: rvec[2],
    })
    .m;
    let rc = [
        r[0][0] * centre.0 + r[0][1] * centre.1,
        r[1][0] * centre.0 + r[1][1] * centre.1,
        r[2][0] * centre.0 + r[2][1] * centre.1,
    ];
    let xn = (u - k.cx) / k.fx;
    let yn = (v - k.cy) / k.fy;
    (rvec, [z * xn - rc[0], z * yn - rc[1], z - rc[2]])
}

/// Ten poses that keep a board (of `extent` metres, centred on `centre`) in
/// the frame, spread over the image. The depth puts the board's larger side
/// at 80 % of the frame, and each pose keeps the whole board inside the
/// frame. Rotations are small, so every corner stays readable.
fn spread_poses(
    lens: LensModel,
    centre: (f64, f64),
    extent: (f64, f64),
) -> Vec<([f64; 3], [f64; 3])> {
    const FRACTIONS: [(f64, f64); 10] = [
        (0.5, 0.5),
        (0.1, 0.2),
        (0.9, 0.8),
        (0.2, 0.85),
        (0.8, 0.15),
        (0.5, 0.1),
        (0.5, 0.9),
        (0.15, 0.5),
        (0.85, 0.5),
        (0.35, 0.3),
    ];
    const RVECS: [[f64; 3]; 10] = [
        [0.10, -0.12, 0.03],
        [0.20, 0.10, -0.05],
        [-0.15, 0.22, 0.10],
        [0.25, -0.20, 0.20],
        [0.05, 0.05, 0.30],
        [-0.10, 0.18, 0.25],
        [0.12, -0.02, -0.20],
        [-0.22, -0.05, 0.05],
        [0.18, 0.25, -0.12],
        [-0.05, -0.20, 0.15],
    ];
    let k = camera(lens).intrinsics;
    let (w, h) = (W as f64, H as f64);
    let z = (extent.0 * k.fx / (0.8 * w)).max(extent.1 * k.fy / (0.8 * h));
    let half_u = 0.5 * extent.0 * k.fx / z;
    let half_v = 0.5 * extent.1 * k.fy / z;
    // Corners stay this far from the frame edge (the refinement windows need
    // the room).
    const MARGIN: f64 = 24.0;
    FRACTIONS
        .iter()
        .zip(RVECS.iter())
        .map(|(&(fu, fv), &rvec)| {
            let u = half_u + MARGIN + fu * (w - 2.0 * half_u - 2.0 * MARGIN);
            let v = half_v + MARGIN + fv * (h - 2.0 * half_v - 2.0 * MARGIN);
            place(rvec, centre, (u, v), z, k)
        })
        .collect()
}

/// Poses that spread the chessboard over the image, so an equidistant lens
/// has observable distortion out to the corners.
fn wide_poses() -> Vec<([f64; 3], [f64; 3])> {
    let board = chess_board();
    let k = camera(LensModel::Fisheye).intrinsics;
    let centre = (
        (f64::from(board.inner_cols()) - 1.0) * 0.5 * board.square_size(),
        (f64::from(board.inner_rows()) - 1.0) * 0.5 * board.square_size(),
    );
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
            let (rvec, t) = place(rvec, centre, (u, v), z, k);
            (rvec, t)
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

/// Detects a ChArUco board in `count` spread poses and checks every corner's
/// id, object point and sub-pixel position, and that the decoded markers are
/// the board's own.
fn assert_charuco_detects(label: &str, board: &CharucoBoard, lens: LensModel, count: usize) {
    let mut detector = CharucoDetector::new(board.clone());
    let sim = Sim::shared(camera(lens), W, H);
    let (centre, extent) = squares_frame(board.squares_x(), board.squares_y(), board.square_size());
    for (index, (rvec, t)) in spread_poses(lens, centre, extent)
        .into_iter()
        .take(count)
        .enumerate()
    {
        let p = pose(rvec, t);
        let luma = charuco_render(&sim, &p, board, 500 + index as u64);
        let detection = detector
            .detect(&frame_of(&luma))
            .expect("detect")
            .unwrap_or_else(|| panic!("{label} pose {index}: no board"));
        assert_eq!(
            detection.corners.len(),
            board.corner_count(),
            "{label} pose {index}: corners"
        );
        assert!(
            detection.markers.len() * 10 >= board.marker_count() * 9,
            "{label} pose {index}: markers {} of {}",
            detection.markers.len(),
            board.marker_count()
        );
        for marker in &detection.markers {
            assert!(
                board.marker_index(marker.id).is_some(),
                "{label} pose {index}: marker {} is not on the board",
                marker.id
            );
        }
        let worst = charuco_error(&sim, &p, board, &detection.corners);
        assert!(
            worst < 0.2,
            "{label} pose {index}: worst corner {worst:.3} px"
        );
    }
}

/// Detects a chessboard in `count` spread poses, with ids and sub-pixel
/// positions checked against the truth.
fn assert_chessboard_detects(label: &str, board: ChessboardBoard, lens: LensModel, count: usize) {
    let detector = ChessboardDetector::new(board);
    let sim = Sim::shared(camera(lens), W, H);
    let squares = (board.inner_cols() + 1, board.inner_rows() + 1);
    let (centre, extent) = squares_frame(squares.0, squares.1, board.square_size());
    for (index, (rvec, t)) in spread_poses(lens, centre, extent)
        .into_iter()
        .take(count)
        .enumerate()
    {
        let p = pose(rvec, t);
        let luma = chess_render(&sim, &p, board, 700 + index as u64);
        let detection = detector
            .detect_luma(luma_of(&luma))
            .unwrap_or_else(|| panic!("{label} pose {index}: board not found"));
        assert_eq!(
            detection.corners.len(),
            board.corner_count(),
            "{label} pose {index}: corners"
        );
        assert!(
            detection.orientation_resolved,
            "{label} pose {index}: orientation"
        );
        let error = chess_error(&sim, &p, board, &detection.corners, false);
        assert!(
            error < 0.2,
            "{label} pose {index}: worst corner {error:.3} px"
        );
    }
}

/// A ChArUco detector described with `described` finds nothing in the renders
/// of `truth`, in any spread pose.
fn assert_charuco_refused(
    label: &str,
    truth: &CharucoBoard,
    described: &CharucoBoard,
    lens: LensModel,
) {
    let mut detector = CharucoDetector::new(described.clone());
    let sim = Sim::shared(camera(lens), W, H);
    let (centre, extent) = squares_frame(truth.squares_x(), truth.squares_y(), truth.square_size());
    for (index, (rvec, t)) in spread_poses(lens, centre, extent)
        .into_iter()
        .take(4)
        .enumerate()
    {
        let luma = charuco_render(&sim, &pose(rvec, t), truth, 800 + index as u64);
        let found = detector.detect(&frame_of(&luma)).expect("detect");
        assert!(
            found.is_none(),
            "{label} pose {index}: a wrong description gave a detection"
        );
    }
}

/// A chessboard detector described with `described` finds nothing in the
/// renders of `truth`.
fn assert_chessboard_refused(
    label: &str,
    truth: ChessboardBoard,
    described: ChessboardBoard,
    lens: LensModel,
) {
    let detector = ChessboardDetector::new(described);
    let sim = Sim::shared(camera(lens), W, H);
    let squares = (truth.inner_cols() + 1, truth.inner_rows() + 1);
    let (centre, extent) = squares_frame(squares.0, squares.1, truth.square_size());
    for (index, (rvec, t)) in spread_poses(lens, centre, extent)
        .into_iter()
        .take(4)
        .enumerate()
    {
        let luma = chess_render(&sim, &pose(rvec, t), truth, 900 + index as u64);
        assert!(
            detector.detect_luma(luma_of(&luma)).is_none(),
            "{label} pose {index}: a wrong description gave a detection"
        );
    }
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
}

#[test]
fn chessboard_accepts_any_inner_grid_and_square_size_and_refuses_the_rest() {
    // Any rectangle of at least 2 x 2, rows and columns in either order.
    for (rows, cols) in [(2, 2), (2, 9), (9, 2), (3, 4), (4, 11), (11, 4)] {
        let board = ChessboardBoard::new(rows, cols, 0.02).expect("board");
        assert_eq!(board.corner_count(), (rows * cols) as usize);
        let last = board
            .object_point(board.corner_count() as u32 - 1)
            .expect("last");
        assert!((last.x - f64::from(cols - 1) * 0.02).abs() < 1e-12);
        assert!((last.y - f64::from(rows - 1) * 0.02).abs() < 1e-12);
    }
    // Any positive square size, in any unit: 25 mm and 0.025 m are the same board.
    let metres = ChessboardBoard::new(4, 11, 0.025).expect("m");
    let millimetres = ChessboardBoard::new(4, 11, 25.0).expect("mm");
    let (a, b) = (
        metres.object_point(7).expect("a"),
        millimetres.object_point(7).expect("b"),
    );
    assert!((a.x * 1000.0 - b.x).abs() < 1e-9);
    assert_eq!(
        ChessboardBoard::new(1, 4, 0.05),
        Err(BoardError::TooFewInnerCorners {
            inner_rows: 1,
            inner_cols: 4
        })
    );
    assert!(matches!(
        ChessboardBoard::new(3, 4, 0.0),
        Err(BoardError::NonPositiveSize {
            name: "square size",
            ..
        })
    ));
    assert!(ChessboardBoard::new(3, 4, f64::NAN).is_err());
    assert!(ChessboardBoard::new(3, 4, -0.02).is_err());
}

#[test]
fn charuco_layout_puts_markers_in_white_squares_numbered_row_major() {
    let board = CharucoBoard::new(5, 4, 0.04, 0.03, Kind::Aruco4x4_50).expect("board");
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
    // Too many marker squares for the dictionary is refused, with the counts.
    assert_eq!(
        CharucoBoard::new(11, 10, 0.04, 0.03, Kind::Aruco4x4_50),
        Err(BoardError::DictionaryTooSmall {
            dictionary: Kind::Aruco4x4_50,
            needed: 55,
            available: 50,
        })
    );
}

#[test]
fn charuco_layouts_match_opencv_marker_squares() {
    // OpenCV 4.13 `CharucoBoard.getObjPoints()`: the (row, col) of the first
    // markers, in marker order.
    let squares = |board: &CharucoBoard, count: usize| -> Vec<(u32, u32)> {
        (0..count)
            .map(|i| board.marker_square(i).expect("marker"))
            .collect()
    };
    let standard_6x5 = CharucoBoard::new(6, 5, 0.04, 0.03, Kind::Aruco4x4_50).expect("board");
    assert_eq!(
        squares(&standard_6x5, 6),
        vec![(0, 1), (0, 3), (0, 5), (1, 0), (1, 2), (1, 4)]
    );
    let standard_5x6 = CharucoBoard::new(5, 6, 0.04, 0.03, Kind::Aruco4x4_50).expect("board");
    assert_eq!(
        squares(&standard_5x6, 6),
        vec![(0, 1), (0, 3), (1, 0), (1, 2), (1, 4), (2, 1)]
    );
    // Legacy on an even number of rows starts with a marker square.
    let legacy_5x6 = standard_5x6.clone().with_layout(CharucoLayout::Legacy);
    assert_eq!(
        squares(&legacy_5x6, 6),
        vec![(0, 0), (0, 2), (0, 4), (1, 1), (1, 3), (2, 0)]
    );
    let legacy_4x4 = CharucoBoard::new(4, 4, 0.04, 0.03, Kind::Aruco4x4_50)
        .expect("board")
        .with_layout(CharucoLayout::Legacy);
    assert_eq!(
        squares(&legacy_4x4, 6),
        vec![(0, 0), (0, 2), (1, 1), (1, 3), (2, 0), (2, 2)]
    );
    // Legacy with an odd number of rows is the standard layout.
    let legacy_6x5 = standard_6x5.clone().with_layout(CharucoLayout::Legacy);
    assert_eq!(squares(&legacy_6x5, 15), squares(&standard_6x5, 15));
    // The marker ids follow the marker order from 0.
    assert_eq!(standard_6x5.marker_id(0), Some(0));
    assert_eq!(standard_6x5.marker_id(14), Some(14));
}

#[test]
fn charuco_board_validation_gives_clear_errors() {
    let kind = Kind::Aruco4x4_50;
    assert_eq!(
        CharucoBoard::new(1, 5, 0.04, 0.03, kind),
        Err(BoardError::TooFewSquares {
            squares_x: 1,
            squares_y: 5
        })
    );
    assert_eq!(
        CharucoBoard::new(5, 4, 0.04, 0.04, kind),
        Err(BoardError::MarkerNotSmallerThanSquare {
            marker_size: 0.04,
            square_size: 0.04
        })
    );
    assert!(matches!(
        CharucoBoard::new(5, 4, 0.04, 0.0, kind),
        Err(BoardError::NonPositiveSize {
            name: "marker size",
            ..
        })
    ));
    assert!(matches!(
        CharucoBoard::new(5, 4, f64::INFINITY, 0.03, kind),
        Err(BoardError::NonPositiveSize {
            name: "square size",
            ..
        })
    ));
    // Ids: a first id that runs past the dictionary, a wrong count, a duplicate.
    let board = CharucoBoard::new(5, 4, 0.04, 0.03, kind).expect("board");
    assert_eq!(
        board.clone().with_first_marker_id(45).map(|_| ()),
        Err(BoardError::MarkerIdNotInDictionary {
            id: 50,
            dictionary: kind
        })
    );
    assert_eq!(
        board.clone().with_marker_ids(vec![1, 2, 3]).map(|_| ()),
        Err(BoardError::MarkerIdCount {
            expected: 10,
            given: 3
        })
    );
    let mut ids: Vec<u32> = (0..10).collect();
    ids[9] = 4;
    assert_eq!(
        board.clone().with_marker_ids(ids).map(|_| ()),
        Err(BoardError::DuplicateMarkerId(4))
    );
    // Every dictionary Eidos has takes a small board with ids from 0.
    for kind in ALL_KINDS {
        assert!(
            CharucoBoard::new(2, 2, 0.04, 0.03, kind).is_ok(),
            "{kind:?} refused a 2 x 2 board"
        );
    }
    // The error text names the problem.
    let message = CharucoBoard::new(11, 10, 0.04, 0.03, kind)
        .expect_err("too big")
        .to_string();
    assert!(
        message.contains("55") && message.contains("50"),
        "{message}"
    );
}

#[test]
fn charuco_ids_and_explicit_lists_map_to_marker_squares() {
    let first = CharucoBoard::new(5, 4, 0.04, 0.03, Kind::Aruco4x4_50)
        .expect("board")
        .with_first_marker_id(20)
        .expect("ids 20..30");
    assert_eq!(first.marker_id(0), Some(20));
    assert_eq!(first.marker_index(25), Some(5));
    assert_eq!(first.marker_index(5), None);
    let explicit = CharucoBoard::new(4, 3, 0.04, 0.03, Kind::Aruco4x4_50)
        .expect("board")
        .with_marker_ids(vec![7, 41, 3, 18, 33, 0])
        .expect("ids");
    assert_eq!(explicit.marker_ids(), &[7, 41, 3, 18, 33, 0]);
    assert_eq!(explicit.marker_index(33), Some(4));
    assert_eq!(explicit.marker_id(5), Some(0));
    assert_eq!(explicit.marker_id(6), None);
}

#[test]
fn board_length_unit_is_not_part_of_the_description() {
    // The same description in millimetres: the object points are 1000 times
    // the metres, the marker corners too, and the ids and layout are the same.
    let metres = CharucoBoard::new(6, 5, 0.04, 0.03, Kind::Aruco4x4_50).expect("m");
    let millimetres = CharucoBoard::new(6, 5, 40.0, 30.0, Kind::Aruco4x4_50).expect("mm");
    for id in 0..metres.corner_count() as u32 {
        let a = metres.object_point(id).expect("a");
        let b = millimetres.object_point(id).expect("b");
        assert!((a.x * 1000.0 - b.x).abs() < 1e-9 && (a.y * 1000.0 - b.y).abs() < 1e-9);
    }
    assert_eq!(
        metres.marker_square(3),
        millimetres.marker_square(3),
        "same layout"
    );
}

#[test]
fn intrinsics_do_not_depend_on_the_length_unit() {
    // The same exact projections, with the board in metres and in millimetres
    // (object points times 1000): the intrinsics and distortion agree, and
    // the translations come out 1000 times larger.
    let sim = Sim::shared(camera(LensModel::Pinhole), W, H);
    let board = chess_board();
    let (centre, extent) = squares_frame(
        board.inner_cols() + 1,
        board.inner_rows() + 1,
        board.square_size(),
    );
    let mut metres = Vec::new();
    let mut millimetres = Vec::new();
    for (rvec, t) in spread_poses(LensModel::Pinhole, centre, extent) {
        let p = pose(rvec, t);
        let mut m = Vec::new();
        let mut mm = Vec::new();
        for id in 0..board.corner_count() as u32 {
            let o = board.object_point(id).expect("id");
            let (u, v) = sim.project(&p, o.x, o.y).expect("in front");
            let image = Point2 { x: u, y: v };
            m.push(CalibrationPointPair {
                object: Point2 { x: o.x, y: o.y },
                image,
            });
            mm.push(CalibrationPointPair {
                object: Point2 {
                    x: o.x * 1000.0,
                    y: o.y * 1000.0,
                },
                image,
            });
        }
        metres.push(CalibrationView::new(m));
        millimetres.push(CalibrationView::new(mm));
    }
    let config = || CameraCalibrationConfig {
        lens_model: LensModel::Pinhole,
        ..CameraCalibrationConfig::default()
    };
    let a = calibrate_camera(&metres, config()).expect("metres");
    let b = calibrate_camera(&millimetres, config()).expect("millimetres");
    let (ka, kb) = (a.calibration.intrinsics, b.calibration.intrinsics);
    assert!(
        (ka.fx - kb.fx).abs() < 1e-3 * ka.fx,
        "fx {} vs {}",
        ka.fx,
        kb.fx
    );
    assert!(
        (ka.fy - kb.fy).abs() < 1e-3 * ka.fy,
        "fy {} vs {}",
        ka.fy,
        kb.fy
    );
    assert!((ka.cx - kb.cx).abs() < 1e-3, "cx {} vs {}", ka.cx, kb.cx);
    assert!((ka.cy - kb.cy).abs() < 1e-3, "cy {} vs {}", ka.cy, kb.cy);
    assert!((a.calibration.distortion.k1 - b.calibration.distortion.k1).abs() < 1e-3);
    // The translations scale with the unit: millimetres are 1000 times metres.
    let (ta, tb) = (a.poses[0].translation, b.poses[0].translation);
    for (metres_value, mm_value) in [(ta.x, tb.x), (ta.y, tb.y), (ta.z, tb.z)] {
        assert!(
            (mm_value - metres_value * 1000.0).abs() < 1e-3 * (metres_value * 1000.0).abs() + 1e-6,
            "translation {mm_value} vs {metres_value} x 1000"
        );
    }
}

#[test]
fn pinhole_chessboard_corners_are_sub_pixel_and_ordered() {
    let board = chess_board();
    let detector = ChessboardDetector::new(board);
    let sim = Sim::shared(camera(LensModel::Pinhole), W, H);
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
    let sim = Sim::shared(camera(LensModel::Fisheye), W, H);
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
fn chessboard_configurations_detect_with_ids_and_sub_pixel_corners() {
    // Small, the standard 6 x 9, and a non-square 4 x 11, both lens models.
    let small = ChessboardBoard::new(3, 4, 0.04).expect("board");
    let wide = ChessboardBoard::new(4, 11, 0.025).expect("board");
    for lens in [LensModel::Pinhole, LensModel::Fisheye] {
        assert_chessboard_detects("3 x 4", small, lens, 3);
        assert_chessboard_detects("6 x 9", chess_board(), lens, 3);
        assert_chessboard_detects("4 x 11", wide, lens, 3);
    }
}

#[test]
fn chessboard_wrong_descriptions_give_no_detection() {
    let truth = chess_board();
    assert_chessboard_refused(
        "6 x 9 described as 5 x 8",
        truth,
        ChessboardBoard::new(5, 8, 0.03).expect("board"),
        LensModel::Pinhole,
    );
    assert_chessboard_refused(
        "6 x 9 described as 6 x 8",
        truth,
        ChessboardBoard::new(6, 8, 0.03).expect("board"),
        LensModel::Pinhole,
    );
    let wide = ChessboardBoard::new(4, 11, 0.025).expect("board");
    assert_chessboard_refused(
        "4 x 11 described as 4 x 12",
        wide,
        ChessboardBoard::new(4, 12, 0.025).expect("board"),
        LensModel::Pinhole,
    );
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
    let sim = Sim::shared(camera(LensModel::Pinhole), W, H);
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
    let mut detector = CharucoDetector::new(board.clone());
    let sim = Sim::shared(camera(LensModel::Pinhole), W, H);
    let shade = charuco_shade(&board);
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
        let worst = charuco_error(&sim, &p, &board, &detection.corners);
        assert!(worst < 0.3, "pose {index}: worst corner {worst:.3} px");
    }
}

#[test]
fn charuco_configurations_detect_with_ids_and_sub_pixel_corners() {
    let configs: [(&str, CharucoBoard); 7] = [
        (
            "3 x 4, 4x4_50",
            CharucoBoard::new(3, 4, 0.04, 0.03, Kind::Aruco4x4_50).expect("board"),
        ),
        (
            "12 x 9, 5x5_100",
            CharucoBoard::new(12, 9, 0.03, 0.0225, Kind::Aruco5x5_100).expect("board"),
        ),
        (
            "6 x 5, 6x6_250",
            CharucoBoard::new(6, 5, 0.04, 0.03, Kind::Aruco6x6_250).expect("board"),
        ),
        (
            "5 x 6, 4x4_50, legacy",
            CharucoBoard::new(5, 6, 0.04, 0.03, Kind::Aruco4x4_50)
                .expect("board")
                .with_layout(CharucoLayout::Legacy),
        ),
        (
            "7 x 6, AprilTag 36h11",
            CharucoBoard::new(7, 6, 0.04, 0.03, Kind::AprilTag36h11).expect("board"),
        ),
        (
            "5 x 4, 4x4_50, first id 20",
            CharucoBoard::new(5, 4, 0.04, 0.03, Kind::Aruco4x4_50)
                .expect("board")
                .with_first_marker_id(20)
                .expect("ids"),
        ),
        (
            "4 x 3, 4x4_50, explicit ids",
            CharucoBoard::new(4, 3, 0.04, 0.03, Kind::Aruco4x4_50)
                .expect("board")
                .with_marker_ids(vec![7, 41, 3, 18, 33, 0])
                .expect("ids"),
        ),
    ];
    for (label, board) in &configs {
        assert_charuco_detects(label, board, LensModel::Pinhole, 3);
    }
}

#[test]
fn charuco_apriltag_opencv_rotated_markers_detect_subpixel_and_refuse_wrong_board() {
    // OpenCV (`cv2.aruco.CharucoBoard`) and common ChArUco board generators print
    // AprilTag36h11 ChArUco boards with every marker rotated 180° (`rotation = 2`).
    let board = CharucoBoard::new(9, 6, 0.03, 0.0225, Kind::AprilTag36h11).expect("board");
    let sim = Sim::shared(camera(LensModel::Pinhole), W, H);
    let shade = charuco_shade_with_rotation(&board, 2);
    let (centre, extent) = squares_frame(board.squares_x(), board.squares_y(), board.square_size());
    let (rvec, t) = spread_poses(LensModel::Pinhole, centre, extent)[0];
    let p = pose(rvec, t);
    let luma = render(&sim, &p, &shade, true, 3.0, 9101);
    let mut detector = CharucoDetector::new(board.clone());
    let detection = detector
        .detect(&frame_of(&luma))
        .expect("detect")
        .expect("OpenCV 180°-rotated AprilTag36h11 ChArUco board should detect");
    assert_eq!(
        detection.corners.len(),
        board.corner_count(),
        "expected all {} inner corners",
        board.corner_count()
    );
    let worst = charuco_error(&sim, &p, &board, &detection.corners);
    assert!(
        worst < 0.3,
        "expected sub-pixel accuracy (< 0.3 px), got {worst:.4} px"
    );

    // Wrong board description (wrong dimensions) must still be refused.
    let wrong = CharucoBoard::new(8, 6, 0.03, 0.0225, Kind::AprilTag36h11).expect("wrong");
    let mut wrong_det = CharucoDetector::new(wrong);
    assert!(
        wrong_det
            .detect(&frame_of(&luma))
            .expect("detect")
            .is_none(),
        "wrong dimensions must still be refused for rotated AprilTag board"
    );
}

#[test]
fn charuco_wrong_descriptions_give_no_detection() {
    let truth = charuco_board();
    let kind_wrong = CharucoBoard::new(6, 5, 0.04, 0.03, Kind::Aruco5x5_100).expect("board");
    assert_charuco_refused(
        "dictionary 4x4_50 described as 5x5_100",
        &truth,
        &kind_wrong,
        LensModel::Pinhole,
    );
    let first_wrong = charuco_board().with_first_marker_id(20).expect("ids");
    assert_charuco_refused(
        "first id 0 described as 20",
        &truth,
        &first_wrong,
        LensModel::Pinhole,
    );
    let squares_wrong = CharucoBoard::new(7, 5, 0.04, 0.03, Kind::Aruco4x4_50).expect("board");
    assert_charuco_refused(
        "6 x 5 described as 7 x 5",
        &truth,
        &squares_wrong,
        LensModel::Pinhole,
    );
    let legacy = CharucoBoard::new(5, 6, 0.04, 0.03, Kind::Aruco4x4_50)
        .expect("board")
        .with_layout(CharucoLayout::Legacy);
    let standard_described = CharucoBoard::new(5, 6, 0.04, 0.03, Kind::Aruco4x4_50).expect("board");
    assert_charuco_refused(
        "legacy 5 x 6 described as standard",
        &legacy,
        &standard_described,
        LensModel::Pinhole,
    );
}

#[test]
fn charuco_gives_no_detection_without_board() {
    let mut detector = CharucoDetector::new(charuco_board());
    let flat = vec![128u8; W * H];
    assert!(detector.detect(&frame_of(&flat)).expect("detect").is_none());
}

#[test]
fn charuco_partial_and_occluded_boards_keep_the_visible_corners() {
    let board = charuco_board();
    let mut detector = CharucoDetector::new(board.clone());
    let sim = Sim::shared(camera(LensModel::Pinhole), W, H);
    let shade = charuco_shade(&board);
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

/// Largest pixel discrepancy between the fitted and the true lens mapping
/// over `region` (`(x0, y0, x1, y1)` in pixels): each true pixel is
/// undistorted with the truth, distorted with the fit and projected back.
/// This is the distortion error the user sees, and it is well posed where
/// the boards were; coefficients beyond the views are not constrained.
fn max_mapping_error(
    truth: CameraCalibration,
    fit: CameraCalibration,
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

/// Checks a fit against the truth: RMS, intrinsics, the radial term and the
/// mapping over the views' coverage.
fn assert_recovers(
    label: &str,
    fit: &CameraCalibrationFit,
    truth: CameraCalibration,
    region: (f64, f64, f64, f64),
) {
    let got = fit.calibration;
    assert!(fit.rms < 0.3, "{label}: rms {}", fit.rms);
    assert!(
        (got.intrinsics.fx - truth.intrinsics.fx).abs() < 0.01 * truth.intrinsics.fx,
        "{label}: fx {}",
        got.intrinsics.fx
    );
    assert!(
        (got.intrinsics.fy - truth.intrinsics.fy).abs() < 0.01 * truth.intrinsics.fy,
        "{label}: fy {}",
        got.intrinsics.fy
    );
    assert!(
        (got.intrinsics.cx - truth.intrinsics.cx).abs() < 3.0,
        "{label}: cx {}",
        got.intrinsics.cx
    );
    assert!(
        (got.intrinsics.cy - truth.intrinsics.cy).abs() < 3.0,
        "{label}: cy {}",
        got.intrinsics.cy
    );
    assert!(
        (got.distortion.k1 - truth.distortion.k1).abs() < 0.03,
        "{label}: k1 {}",
        got.distortion.k1
    );
    let mapping = max_mapping_error(truth, got, region);
    assert!(mapping < 1.0, "{label}: mapping error {mapping:.3} px");
}

/// Calibrates from ten chessboard views (spread poses) and returns the fit,
/// the truth and the coverage.
fn calibrate_chessboard(
    board: ChessboardBoard,
    lens: LensModel,
) -> (
    CameraCalibrationFit,
    CameraCalibration,
    (f64, f64, f64, f64),
) {
    let detector = ChessboardDetector::new(board);
    let truth = camera(lens);
    let sim = Sim::shared(truth, W, H);
    let squares = (board.inner_cols() + 1, board.inner_rows() + 1);
    let (centre, extent) = squares_frame(squares.0, squares.1, board.square_size());
    let mut views = Vec::new();
    for (index, (rvec, t)) in spread_poses(lens, centre, extent).into_iter().enumerate() {
        let luma = chess_render(&sim, &pose(rvec, t), board, 1100 + index as u64);
        let detection = detector
            .detect_luma(luma_of(&luma))
            .unwrap_or_else(|| panic!("view {index} not found"));
        views.push(chessboard_view(board, &detection).expect("full view"));
    }
    let fit = calibrate_camera(&views, config(lens)).expect("calibrates");
    let region = coverage(&views);
    (fit, truth, region)
}

/// Calibrates from ten ChArUco views (spread poses, whole boards) and returns
/// the fit, the truth and the coverage.
fn calibrate_charuco(
    board: &CharucoBoard,
    lens: LensModel,
) -> (
    CameraCalibrationFit,
    CameraCalibration,
    (f64, f64, f64, f64),
) {
    let mut detector = CharucoDetector::new(board.clone());
    let truth = camera(lens);
    let sim = Sim::shared(truth, W, H);
    let (centre, extent) = squares_frame(board.squares_x(), board.squares_y(), board.square_size());
    let mut views = Vec::new();
    for (index, (rvec, t)) in spread_poses(lens, centre, extent).into_iter().enumerate() {
        let luma = charuco_render(&sim, &pose(rvec, t), board, 1300 + index as u64);
        let detection = detector
            .detect(&frame_of(&luma))
            .expect("detect")
            .unwrap_or_else(|| panic!("view {index}: no board"));
        views.push(charuco_view(board, &detection));
    }
    let fit = calibrate_camera(&views, config(lens)).expect("calibrates");
    let region = coverage(&views);
    (fit, truth, region)
}

fn config(lens: LensModel) -> CameraCalibrationConfig {
    CameraCalibrationConfig {
        lens_model: lens,
        ..CameraCalibrationConfig::default()
    }
}

#[test]
fn chessboard_views_calibrate_pinhole_intrinsics_and_distortion() {
    let board = chess_board();
    let detector = ChessboardDetector::new(board);
    let truth = camera(LensModel::Pinhole);
    let sim = Sim::shared(truth, W, H);
    let mut views = Vec::new();
    for (index, (rvec, t)) in chess_poses().into_iter().enumerate() {
        let luma = chess_render(&sim, &pose(rvec, t), board, 100 + index as u64);
        let detection = detector
            .detect_luma(luma_of(&luma))
            .unwrap_or_else(|| panic!("view {index} not found"));
        views.push(chessboard_view(board, &detection).expect("full view"));
    }
    let fit = calibrate_camera(&views, config(LensModel::Pinhole)).expect("calibrates");
    let region = coverage(&views);
    assert_recovers("6 x 9 pinhole", &fit, truth, region);
}

#[test]
fn chessboard_views_calibrate_fisheye_intrinsics_and_distortion() {
    let board = chess_board();
    let detector = ChessboardDetector::new(board);
    let truth = camera(LensModel::Fisheye);
    let sim = Sim::shared(truth, W, H);
    let mut views = Vec::new();
    for (index, (rvec, t)) in wide_poses().into_iter().enumerate() {
        let luma = chess_render(&sim, &pose(rvec, t), board, 100 + index as u64);
        let detection = detector
            .detect_luma(luma_of(&luma))
            .unwrap_or_else(|| panic!("view {index} not found"));
        views.push(chessboard_view(board, &detection).expect("full view"));
    }
    let fit = calibrate_camera(&views, config(LensModel::Fisheye)).expect("calibrates");
    let region = coverage(&views);
    assert_recovers("6 x 9 fisheye", &fit, truth, region);
}

#[test]
fn chessboard_4x11_calibrates_pinhole_and_fisheye() {
    let board = ChessboardBoard::new(4, 11, 0.025).expect("board");
    let (fit, truth, region) = calibrate_chessboard(board, LensModel::Pinhole);
    assert_recovers("4 x 11 pinhole", &fit, truth, region);
    let (fit, truth, region) = calibrate_chessboard(board, LensModel::Fisheye);
    assert_recovers("4 x 11 fisheye", &fit, truth, region);
}

#[test]
fn charuco_views_calibrate_with_partial_boards() {
    let board = charuco_board();
    let mut detector = CharucoDetector::new(board.clone());
    let truth = camera(LensModel::Pinhole);
    let sim = Sim::shared(truth, W, H);
    let shade = charuco_shade(&board);
    let mut views = Vec::new();
    for (index, (rvec, t)) in chess_poses().into_iter().enumerate() {
        let p = pose(rvec, t);
        let luma = render(&sim, &p, &shade, true, 3.0, 300 + index as u64);
        let detection = detector
            .detect(&frame_of(&luma))
            .expect("detect")
            .unwrap_or_else(|| panic!("view {index}: no board"));
        views.push(charuco_view(&board, &detection));
    }
    let fit = calibrate_camera(&views, CameraCalibrationConfig::default()).expect("calibrates");
    let got = fit.calibration;
    assert!(fit.rms < 0.3, "rms {}", fit.rms);
    assert!((got.intrinsics.fx - truth.intrinsics.fx).abs() < 0.01 * truth.intrinsics.fx);
    assert!((got.distortion.k1 - truth.distortion.k1).abs() < 0.03);
}

#[test]
fn charuco_configurations_calibrate_pinhole_and_fisheye() {
    // The large 12 x 9 board (5x5_100) and the legacy-layout 5 x 6 board
    // (4x4_50), each with both lens models.
    let large = CharucoBoard::new(12, 9, 0.03, 0.0225, Kind::Aruco5x5_100).expect("board");
    let legacy = CharucoBoard::new(5, 6, 0.04, 0.03, Kind::Aruco4x4_50)
        .expect("board")
        .with_layout(CharucoLayout::Legacy);
    for lens in [LensModel::Pinhole, LensModel::Fisheye] {
        let (fit, truth, region) = calibrate_charuco(&large, lens);
        assert_recovers(&format!("12 x 9 5x5_100 {lens:?}"), &fit, truth, region);
        let (fit, truth, region) = calibrate_charuco(&legacy, lens);
        assert_recovers(&format!("5 x 6 legacy {lens:?}"), &fit, truth, region);
    }
}

#[test]
fn even_sum_chessboard_is_found_with_unresolved_orientation() {
    // 7 x 7 inner corners: a half turn keeps every square colour, so the
    // orientation is reported unresolved; the corners are a rigid placement.
    let board = ChessboardBoard::new(7, 7, 0.03).expect("board");
    let detector = ChessboardDetector::new(board);
    let sim = Sim::shared(camera(LensModel::Pinhole), W, H);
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
    let sim = Sim::shared(camera(LensModel::Pinhole), W, H);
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
    let sim = Sim::shared(camera(LensModel::Pinhole), W, H);
    let (rvec, t) = chess_poses()[0];
    let luma = chess_render(&sim, &pose(rvec, t), board, 8);
    let detection = detector.detect_luma(luma_of(&luma)).expect("found");
    let observation = super::view::chessboard_observation(board, &detection).expect("full board");
    let view = observation.calibration_view().expect("complete");
    assert_eq!(view.len(), board.corner_count());
}

#[test]
fn charuco_640x400_closeup_low_contrast_uses_wide_fallback_cleanly() {
    // Close-up 640x400 AprilTag36h11 ChArUco board with thick marker borders
    // and reduced contrast (simulating dim indoor exposure).
    let board = CharucoBoard::new(
        7,
        5,
        0.04,
        0.03,
        eidos_aruco::ArucoDictionaryKind::AprilTag36h11,
    )
    .expect("board");
    let mut detector = CharucoDetector::new(board.clone());
    let truth = CameraCalibration {
        intrinsics: CameraIntrinsics {
            fx: 520.0,
            fy: 520.0,
            cx: 320.0,
            cy: 200.0,
            skew: 0.0,
        },
        distortion: eidos_calibration::DistortionCoefficients::default(),
        undistort_iters: 5,
        lens_model: LensModel::Pinhole,
    };
    let sim = Sim::shared(truth, 640, 400);
    // Close enough that marker squares are ~75 px wide (border ~9-10 px > radius 3).
    let p = pose([0.12, -0.18, 0.05], [-0.12, -0.09, 0.28]);
    let mut luma = charuco_render(&sim, &p, &board, 77);
    // Compress contrast into [70..165] (dim / low-contrast lighting).
    for px in &mut luma {
        *px = (70.0 + f64::from(*px) * (95.0 / 255.0)).round() as u8;
    }
    let format = eidos_core::MediaFormat::new(
        eidos_core::FourCc::GREY,
        eidos_core::Resolution::new(640, 400).expect("res"),
        eidos_core::ColorSpace::Unknown,
        eidos_core::ColorRange::Full,
    );
    let frame = eidos_core::frame_from_visible_bytes(format, 0, &luma).expect("frame");
    let detection = detector
        .detect(&frame)
        .expect("detect")
        .expect("close-up low-contrast 640x400 ChArUco must be detected");
    assert!(
        detection.corners.len() >= 10,
        "expected >= 10 corners, got {}",
        detection.corners.len()
    );
    let max_err = charuco_error(&sim, &p, &board, &detection.corners);
    assert!(max_err < 0.4, "subpixel error too large: {max_err:.3} px");
}
