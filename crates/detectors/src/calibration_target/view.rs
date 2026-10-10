//! Turns detections into the calibration solver's input.
//!
//! [`chessboard_view`] and [`charuco_view`] give one [`CalibrationView`] per
//! image, with the board's object `(x, y)` in metres and the detected pixel
//! of every corner that was found. The views feed
//! [`eidos_calibration::calibrate_camera`] for either lens model. A full
//! chessboard view also converts to the solver's [`CheckerboardObservation`]
//! for [`eidos_calibration::solve_camera_calibration`].

use super::{CharucoBoard, CharucoDetection, ChessboardBoard, ChessboardDetection};
use eidos_calibration::{
    CalibrationPointPair, CalibrationView, CheckerboardObservation, PixelCoordinate, Point2,
};

/// One view from a chessboard detection, in board id order.
pub fn chessboard_view(
    board: ChessboardBoard,
    detection: &ChessboardDetection,
) -> Option<CalibrationView> {
    if detection.corners.len() != board.corner_count() {
        return None;
    }
    let points = board
        .object_points()
        .into_iter()
        .zip(detection.corners.iter())
        .map(|(object, image)| {
            pair(
                Point2 {
                    x: object.x,
                    y: object.y,
                },
                *image,
            )
        })
        .collect();
    Some(CalibrationView::new(points))
}

/// One view from a ChArUco detection, with the corners it found (partial
/// boards give fewer points).
pub fn charuco_view(_board: CharucoBoard, detection: &CharucoDetection) -> CalibrationView {
    let points = detection
        .corners
        .iter()
        .map(|corner| pair(corner.object, corner.position))
        .collect();
    CalibrationView::new(points)
}

/// A full chessboard detection as the solver's [`CheckerboardObservation`]
/// (`None` when the detection is not the whole board).
pub fn chessboard_observation(
    board: ChessboardBoard,
    detection: &ChessboardDetection,
) -> Option<CheckerboardObservation> {
    if detection.corners.len() != board.corner_count() {
        return None;
    }
    Some(CheckerboardObservation::new(
        board.pattern(),
        detection.corners.clone(),
    ))
}

fn pair(object: Point2, image: PixelCoordinate) -> CalibrationPointPair {
    CalibrationPointPair {
        object,
        image: Point2 {
            x: image.u,
            y: image.v,
        },
    }
}
