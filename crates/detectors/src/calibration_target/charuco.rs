//! ChArUco detector.
//!
//! 1. The ArUco detector decodes the board's dictionary in the frame. Only
//!    decodes whose id is one of the board's markers are kept, one per id.
//!    Each marker's four corners are refined to sub-pixel with the same
//!    gradient rule as the chessboard detector, falling back to the integer
//!    corners when that fails.
//! 2. The known correspondences start as the marker corners (object point in
//!    board units, image point in pixels). The square size in pixels is the
//!    median marker side scaled by the board's marker-to-square ratio.
//! 3. The decoded markers must agree with one board geometry. Each marker's
//!    corners are predicted from the other markers by a local homography; a
//!    marker that misses by more than `marker_consistency` square sizes means
//!    the description does not match the board in view (wrong squares, first
//!    id, layout or dictionary, or a false decode), so the detection is
//!    refused rather than labelled wrongly.
//! 4. Chessboard corners are then added in passes. For each unresolved corner
//!    the 16 nearest known correspondences (by board position) give a local
//!    homography, which predicts the corner. The prediction is refined
//!    sub-pixel, and kept only when the refinement converges within
//!    `agreement` square sizes of the prediction and the window has two
//!    edges. A kept corner joins the correspondences, so distortion is
//!    followed locally from one pass to the next.
//! 5. Partial boards and occluded markers work: a corner needs only nearby
//!    correspondences, and corners that cannot be predicted or refined are
//!    left out of the output.
//!
//! Marker decode, orientation and id checks belong to the ArUco detector;
//! this module owns the board geometry and the corner refinement.

use super::board::CharucoBoard;
use super::image::{Gray, median, refine_corner};
use crate::EidosResult;
use crate::aruco::{ArucoDetector, ArucoDetectorConfig};
use eidos_aruco::{ArucoDetections, dictionary};
use eidos_calibration::{
    CalibrationPointPair, PixelCoordinate, Point2, apply_homography, estimate_homography_normalized,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{EidosError, FrameLease, FrameRef};
use eidos_frame::BorrowedLuma;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CharucoDetectorConfig {
    /// Gaussian sigma applied to the luma before refinement.
    pub pre_blur_sigma: f64,
    /// Largest refinement distance from the prediction, in square sizes.
    pub agreement: f64,
    /// Smallest refined eigenvalue ratio (two-edge structure).
    pub min_eigen_ratio: f64,
    /// Correspondences used for each local homography.
    pub local_neighbours: usize,
    /// Growth passes over the unresolved corners.
    pub max_passes: usize,
    /// Largest distance between a corner and the prediction from the other
    /// correspondences, in square sizes. Corners beside an occluder pass the
    /// refinement but fail this check.
    pub consistency: f64,
    /// Largest distance between a decoded marker corner and its prediction
    /// from the other decoded markers, in square sizes. A larger miss refuses
    /// the whole detection.
    pub marker_consistency: f64,
}

impl Default for CharucoDetectorConfig {
    fn default() -> Self {
        Self {
            pre_blur_sigma: 1.0,
            agreement: 0.25,
            min_eigen_ratio: 0.05,
            local_neighbours: 16,
            max_passes: 32,
            consistency: 0.04,
            marker_consistency: 0.3,
        }
    }
}

/// A chessboard corner: its id, sub-pixel position and board point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CharucoCorner {
    pub id: u32,
    pub position: PixelCoordinate,
    pub object: Point2,
}

/// A decoded board marker: its dictionary id and its four corners in marker
/// order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CharucoMarker {
    pub id: u32,
    pub corners: [PixelCoordinate; 4],
}

#[derive(Clone, Debug, PartialEq)]
pub struct CharucoDetection {
    /// Chessboard corners in id order; partial boards give fewer than the
    /// board has.
    pub corners: Vec<CharucoCorner>,
    /// Markers of the board that decoded, in layout order (marker square
    /// order, top row first).
    pub markers: Vec<CharucoMarker>,
    /// Square size in pixels, from the marker sizes.
    pub square_px: f64,
}

pub struct CharucoDetector {
    board: CharucoBoard,
    config: CharucoDetectorConfig,
    aruco: ArucoDetector,
}

impl CharucoDetector {
    pub fn new(board: CharucoBoard) -> Self {
        Self::with_config(board, CharucoDetectorConfig::default())
    }

    pub fn with_config(board: CharucoBoard, config: CharucoDetectorConfig) -> Self {
        let kind = board.dictionary();
        let aruco = ArucoDetector::new(ArucoDetectorConfig {
            dictionary: kind,
            max_correction_bits: dictionary(kind).max_correction_bits,
            ..ArucoDetectorConfig::default()
        });
        Self {
            board,
            config,
            aruco,
        }
    }

    pub fn board(&self) -> &CharucoBoard {
        &self.board
    }

    /// Detects the board in a one-byte luma frame. `Ok(None)` when no marker
    /// of the board decodes, or when the decoded markers do not agree with
    /// the board's geometry.
    ///
    /// `frame` is a lease from a pool with any metadata type
    /// (`FrameLease<()>` included): its CPU read window is open for the call
    /// and closed when it returns; nothing is copied.
    pub fn detect<M>(&mut self, frame: &FrameLease<M>) -> EidosResult<Option<CharucoDetection>> {
        let read = frame.read().ok_or(EidosError::FrameNotReadable {
            residency: frame.memory_kind(),
        })?;
        self.detect_ref(&FrameRef::new(
            frame.entry(),
            read.bytes(),
            frame.memory_kind(),
        ))
    }

    /// [`CharucoDetector::detect`] over a [`FrameRef`].
    pub fn detect_ref(&mut self, frame: &FrameRef<'_>) -> EidosResult<Option<CharucoDetection>> {
        let luma = BorrowedLuma::from_frame_ref(*frame)?;
        let decoded = self.aruco.apply_ref(frame)?;
        let gray = Gray::from_luma(luma).blur(self.config.pre_blur_sigma);
        Ok(self.detect_markers(&gray, &decoded))
    }

    fn detect_markers(&self, gray: &Gray, decoded: &ArucoDetections) -> Option<CharucoDetection> {
        let board = &self.board;
        // One decode per board marker, by layout index.
        let mut by_index: Vec<Option<[PixelCoordinate; 4]>> = vec![None; board.marker_count()];
        for item in &decoded.items {
            let Some(index) = board.marker_index(item.id) else {
                continue;
            };
            if by_index[index].is_some() {
                continue;
            }
            by_index[index] = Some(item.quad.corners.map(|p| PixelCoordinate {
                u: f64::from(p.x),
                v: f64::from(p.y),
            }));
        }

        // Decoded markers as (layout index, marker), in layout order.
        let mut decoded_markers: Vec<(usize, CharucoMarker)> = Vec::new();
        let mut sides = Vec::new();
        for (index, slot) in by_index.iter().enumerate() {
            let Some(integer) = slot else {
                continue;
            };
            let side = mean_side(integer);
            sides.push(side);
            let window = ((0.12 * side).round() as i64).clamp(2, 6);
            let corners = integer.map(|c| {
                refine_corner(gray, c.u, c.v, window, 0.25 * side, &|_, _| true)
                    .filter(|r| r.eigen_ratio >= self.config.min_eigen_ratio)
                    .map_or(c, |r| PixelCoordinate { u: r.x, v: r.y })
            });
            decoded_markers.push((
                index,
                CharucoMarker {
                    id: board.marker_id(index)?,
                    corners,
                },
            ));
        }
        if decoded_markers.is_empty() {
            return None;
        }
        let side_px = median(&mut sides)?;
        let square_px = side_px * board.square_size() / board.marker_size();

        // Known correspondences: object point (board units) and image pixel.
        // The last element is the chessboard corner id (`None` for markers).
        let mut known: Vec<(Point2, PixelCoordinate, Option<usize>)> = Vec::new();
        // Marker corners by marker layout index, for the consistency check.
        let mut marker_known: Vec<(usize, Point2, PixelCoordinate)> = Vec::new();
        for (index, marker) in &decoded_markers {
            let object = board.marker_corners(*index)?;
            for (o, p) in object.iter().zip(marker.corners.iter()) {
                known.push((*o, *p, None));
                marker_known.push((*index, *o, *p));
            }
        }

        // The decoded markers must agree with one geometry: each marker's
        // corners, predicted from the other markers, must land on it.
        let marker_tolerance = self.config.marker_consistency * square_px;
        for (index, marker) in &decoded_markers {
            let others: Vec<(Point2, PixelCoordinate, Option<usize>)> = marker_known
                .iter()
                .filter(|k| k.0 != *index)
                .map(|k| (k.1, k.2, None))
                .collect();
            if others.len() < 4 {
                continue;
            }
            let object = board.marker_corners(*index)?;
            for (o, p) in object.iter().zip(marker.corners.iter()) {
                // A degenerate neighbourhood cannot test the marker: skip it.
                let Some(predicted) = predict(&others, *o, self.config.local_neighbours) else {
                    continue;
                };
                if distance(predicted, *p) > marker_tolerance {
                    return None;
                }
            }
        }

        let total = board.corner_count();
        let mut resolved: Vec<Option<PixelCoordinate>> = vec![None; total];
        // Marker edges sit 0.125 square sizes from each chessboard corner; the
        // Gaussian weight of a window of 0.15 squares keeps them minor.
        // The board's own marker edges are masked out of the window, so the
        // window can span a square.
        let half = ((0.3 * square_px).round() as i64).clamp(3, 12);
        let max_shift = self.config.agreement * square_px;
        // Marker edges are masked from the windows: the decoded markers, and the
        // predicted quads of the markers that did not decode (cut by the frame
        // edge, or occluded), from the local homography of the decoded corners.
        let mut marker_quads: Vec<[PixelCoordinate; 4]> =
            decoded_markers.iter().map(|(_, m)| m.corners).collect();
        for index in 0..board.marker_count() {
            if decoded_markers.iter().any(|(i, _)| *i == index) {
                continue;
            }
            let Some(object) = board.marker_corners(index) else {
                continue;
            };
            let predicted: Option<Vec<PixelCoordinate>> = object
                .iter()
                .map(|&o| predict(&known, o, self.config.local_neighbours))
                .collect();
            if let Some(predicted) = predicted
                && let Ok(quad) = <[PixelCoordinate; 4]>::try_from(predicted)
            {
                marker_quads.push(quad);
            }
        }
        let allowed = |x: i64, y: i64| !near_any_quad(&marker_quads, x as f64, y as f64, 2.5);
        for _ in 0..self.config.max_passes {
            let mut added = 0;
            for id in 0..total {
                if resolved[id].is_some() {
                    continue;
                }
                let Some(object) = board.object_point(id as u32) else {
                    continue;
                };
                let Some(predicted) = predict(&known, object, self.config.local_neighbours) else {
                    continue;
                };
                // The whole refinement window must see image pixels.
                if !inside(gray, predicted, f64::from(half as i32 + 1)) {
                    continue;
                }
                let Some(corner) =
                    refine_corner(gray, predicted.u, predicted.v, half, max_shift, &allowed)
                else {
                    continue;
                };
                if corner.eigen_ratio < self.config.min_eigen_ratio {
                    continue;
                }
                let position = PixelCoordinate {
                    u: corner.x,
                    v: corner.y,
                };
                resolved[id] = Some(position);
                known.push((object, position, Some(id)));
                added += 1;
            }
            if added == 0 {
                break;
            }
        }

        // Leave-one-out check: a resolved corner must agree with the local
        // homography of the other correspondences.
        let tolerance = self.config.consistency * square_px;
        for id in 0..total {
            let Some(position) = resolved[id] else {
                continue;
            };
            let Some(object) = board.object_point(id as u32) else {
                continue;
            };
            let others: Vec<(Point2, PixelCoordinate, Option<usize>)> =
                known.iter().filter(|k| k.2 != Some(id)).copied().collect();
            let agrees = match predict(&others, object, self.config.local_neighbours) {
                Some(predicted) => distance(predicted, position) <= tolerance,
                None => true,
            };
            if !agrees {
                resolved[id] = None;
            }
        }

        let corners: Vec<CharucoCorner> = resolved
            .iter()
            .enumerate()
            .filter_map(|(id, position)| {
                let position = (*position)?;
                Some(CharucoCorner {
                    id: id as u32,
                    position,
                    object: board.object_point(id as u32)?,
                })
            })
            .collect();
        if corners.is_empty() {
            return None;
        }
        Some(CharucoDetection {
            corners,
            markers: decoded_markers.into_iter().map(|(_, m)| m).collect(),
            square_px,
        })
    }
}

fn distance(a: PixelCoordinate, b: PixelCoordinate) -> f64 {
    ((a.u - b.u).powi(2) + (a.v - b.v).powi(2)).sqrt()
}

/// Whether `(x, y)` lies inside `quad`, or within `margin` pixels of its
/// edges. The corners are in marker order (clockwise on screen).
fn near_quad(quad: &[PixelCoordinate; 4], x: f64, y: f64, margin: f64) -> bool {
    // Signed area sign gives the winding; each edge's signed distance,
    // flipped to the inside, must be above -margin.
    let mut area = 0.0;
    for i in 0..4 {
        let a = quad[i];
        let b = quad[(i + 1) % 4];
        area += a.u * b.v - b.u * a.v;
    }
    let sign = if area >= 0.0 { 1.0 } else { -1.0 };
    for i in 0..4 {
        let a = quad[i];
        let b = quad[(i + 1) % 4];
        let (ex, ey) = (b.u - a.u, b.v - a.v);
        let len = (ex * ex + ey * ey).sqrt().max(1e-9);
        let offset = sign * (ex * (y - a.v) - ey * (x - a.u)) / len;
        if offset < -margin {
            return false;
        }
    }
    true
}

fn near_any_quad(quads: &[[PixelCoordinate; 4]], x: f64, y: f64, margin: f64) -> bool {
    quads.iter().any(|q| near_quad(q, x, y, margin))
}

/// Mean of the four edge lengths of a quad, in pixels.
fn mean_side(corners: &[PixelCoordinate; 4]) -> f64 {
    let mut sum = 0.0;
    for i in 0..4 {
        let a = corners[i];
        let b = corners[(i + 1) % 4];
        sum += ((a.u - b.u).powi(2) + (a.v - b.v).powi(2)).sqrt();
    }
    sum / 4.0
}

/// Predicts the image of board point `object` from the nearest known
/// correspondences with a local homography.
fn predict(
    known: &[(Point2, PixelCoordinate, Option<usize>)],
    object: Point2,
    neighbours: usize,
) -> Option<PixelCoordinate> {
    let mut order: Vec<(f64, usize)> = known
        .iter()
        .enumerate()
        .map(|(i, (o, _, _))| ((o.x - object.x).powi(2) + (o.y - object.y).powi(2), i))
        .collect();
    order.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(core::cmp::Ordering::Equal));
    let pairs: Vec<CalibrationPointPair> = order
        .iter()
        .take(neighbours.max(4))
        .map(|&(_, i)| CalibrationPointPair {
            object: known[i].0,
            image: Point2 {
                x: known[i].1.u,
                y: known[i].1.v,
            },
        })
        .collect();
    let homography = estimate_homography_normalized(&pairs)?;
    let image = apply_homography(homography, object)?;
    (image.x.is_finite() && image.y.is_finite()).then_some(PixelCoordinate {
        u: image.x,
        v: image.y,
    })
}

fn inside(gray: &Gray, point: PixelCoordinate, margin: f64) -> bool {
    point.u >= margin
        && point.v >= margin
        && point.u < gray.width as f64 - margin
        && point.v < gray.height as f64 - margin
}
