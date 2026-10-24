//! Calibration boards: chessboard and ChArUco layouts, their corner
//! detectors, and the glue that turns detections into calibration views.
//!
//! - [`ChessboardBoard`] and [`CharucoBoard`] give the object point of every
//!   corner id (metres, `z = 0`).
//! - [`ChessboardDetector`] finds the inner corners of a plain chessboard
//!   from a one-byte luma plane (method in the `chessboard` module docs).
//! - [`CharucoDetector`] decodes the board's markers with the ArUco detector
//!   for its dictionary, predicts the chessboard corners from them and keeps
//!   the refined ones.
//! - [`view`] turns either detection into a [`eidos_calibration::CalibrationView`]
//!   for [`eidos_calibration::calibrate_camera`].

mod board;
mod charuco;
mod chessboard;
mod image;
pub mod targets;
pub mod view;

pub use board::{BoardError, CharucoBoard, CharucoLayout, ChessboardBoard};
pub use charuco::{
    CharucoCorner, CharucoDetection, CharucoDetector, CharucoDetectorConfig, CharucoMarker,
};
pub use chessboard::{ChessboardDetection, ChessboardDetector, ChessboardDetectorConfig};
pub use image::LumaRef;
pub use targets::{LayoutTag, TargetDetector, TargetSpec, sharpness};

#[cfg(test)]
mod tests;
