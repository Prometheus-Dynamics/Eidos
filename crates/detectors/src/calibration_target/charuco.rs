//! ChArUco detector.
//!
//! 1. The ArUco detector decodes the board's dictionary in the frame. Every
//!    decode whose id belongs to the board is refined to sub-pixel on a small
//!    local Gaussian-blurred patch around each corner (no full-frame float copy
//!    or full-frame blur), falling back to the integer corner when refinement
//!    fails.
//! 2. Decoded markers are checked for geometric consistency via pairwise
//!    midpoint-Jacobian (trapezoidal) prediction between neighbouring markers.
//!    Trapezoidal integration cancels second-order perspective and fisheye
//!    curvature, so tilted wide-angle fisheye boards agree tightly. Isolated
//!    outlier or false-decode markers are filtered out while keeping the
//!    consensus board; a wrong board description (wrong layout, dimensions, or
//!    marker numbering) fails the majority consensus check and returns `None`.
//! 3. Chessboard corners are grown in passes using a local weighted 2D
//!    quadratic model over the nearest known correspondences (falling back to a
//!    local homography when fewer or poorly conditioned points are available),
//!    so radial barrel curvature is tracked smoothly out to the board edges.
//! 4. A leave-one-out check against the same local quadratic model (scaled to
//!    local square size) drops corners pulled by occluders while preserving
//!    true outer-edge corners on wide-angle fisheye lenses.
//!
//! Marker decode, orientation and id checks belong to the ArUco detector;
//! this module owns the board geometry and the corner refinement.

use super::board::CharucoBoard;
use super::charuco_geometry::{
    MarkerCandidate, PreparedQuad, distance, filter_consistent_markers, mean_side,
    near_any_prepared, predict_local,
};
use super::image::{LocalBlurScratch, median, refine_corner_luma};
use crate::EidosResult;
use crate::aruco::{ArucoDetector, ArucoDetectorConfig};
use eidos_aruco::{ArucoDetections, dictionary};
use eidos_calibration::{CalibrationPointPair, PixelCoordinate, Point2};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{EidosError, FrameLease, FrameRef};
use eidos_frame::BorrowedLuma;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CharucoDetectorConfig {
    /// Gaussian sigma applied to local luma patches before refinement.
    pub pre_blur_sigma: f64,
    /// Largest refinement distance from the prediction, in square sizes.
    pub agreement: f64,
    /// Smallest refined eigenvalue ratio (two-edge structure).
    pub min_eigen_ratio: f64,
    /// Correspondences used for each local prediction.
    pub local_neighbours: usize,
    /// Growth passes over the unresolved corners.
    pub max_passes: usize,
    /// Largest distance between a corner and its local leave-one-out
    /// prediction, in local square sizes. Corners beside an occluder pass the
    /// refinement but fail this check.
    pub consistency: f64,
    /// Largest pairwise trapezoidal-prediction error between neighbouring
    /// decoded markers, in local square sizes. Outlier markers outside the
    /// consensus cluster are dropped; if no majority cluster agrees or a
    /// conflicting multi-marker cluster disagrees, the detection returns `None`.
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
            consistency: 0.08,
            marker_consistency: 0.35,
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

/// Reusable working memory across calls to [`CharucoDetector::detect_ref`].
#[derive(Default)]
struct CharucoScratch {
    blur: LocalBlurScratch,
    order: Vec<(f64, usize)>,
    pairs: Vec<CalibrationPointPair>,
    local_quads: Vec<PreparedQuad>,
}

pub struct CharucoDetector {
    board: CharucoBoard,
    config: CharucoDetectorConfig,
    aruco: ArucoDetector,
    scratch: CharucoScratch,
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
            scratch: CharucoScratch::default(),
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
        Ok(self.detect_markers(&luma, &decoded))
    }

    fn detect_markers(
        &mut self,
        luma: &BorrowedLuma<'_>,
        decoded: &ArucoDetections,
    ) -> Option<CharucoDetection> {
        let board = &self.board;
        let sigma = self.config.pre_blur_sigma;
        let min_eigen_ratio = self.config.min_eigen_ratio;
        let square_size = board.square_size();
        let marker_size = board.marker_size();

        // Collect every decoded ArUco marker whose id belongs to the board.
        // Keeping duplicates lets the geometric consensus pick the true board
        // marker if a stray false decode shares the same id.
        let mut raw_candidates: Vec<(usize, u32, [PixelCoordinate; 4])> = Vec::new();
        for item in &decoded.items {
            let Some(index) = board.marker_index(item.id) else {
                continue;
            };
            let corners = item.quad.corners.map(|p| PixelCoordinate {
                u: f64::from(p.x),
                v: f64::from(p.y),
            });
            raw_candidates.push((index, item.id, corners));
        }
        if raw_candidates.is_empty() {
            return None;
        }

        // Refine each candidate marker's four corners on a local blurred patch.
        let mut candidates: Vec<MarkerCandidate> = Vec::with_capacity(raw_candidates.len());
        for (index, id, integer) in raw_candidates {
            let Some(object) = board.marker_corners(index) else {
                continue;
            };
            let side = mean_side(&integer);
            let window = ((0.12 * side).round() as i64).clamp(2, 6);
            let corners = integer.map(|c| {
                refine_corner_luma(
                    luma,
                    sigma,
                    &mut self.scratch.blur,
                    c.u,
                    c.v,
                    window,
                    0.25 * side,
                    &|_, _| true,
                )
                .filter(|r| r.eigen_ratio >= min_eigen_ratio)
                .map_or(c, |r| PixelCoordinate { u: r.x, v: r.y })
            });
            let refined_side = mean_side(&corners);
            candidates.push(MarkerCandidate::new(
                index,
                id,
                object,
                corners,
                refined_side,
                square_size,
                marker_size,
            ));
        }

        let decoded_markers =
            filter_consistent_markers(candidates, square_size, self.config.marker_consistency)?;

        let mut sides: Vec<f64> = decoded_markers
            .iter()
            .map(|(_, m)| mean_side(&m.corners))
            .collect();
        let side_px = median(&mut sides)?;
        let square_px = side_px * square_size / marker_size;

        // Known correspondences: object point (board units) and image pixel.
        // The last element is the chessboard corner id (`None` for markers).
        let mut known: Vec<(Point2, PixelCoordinate, Option<usize>)> =
            Vec::with_capacity(decoded_markers.len() * 4 + board.corner_count());
        for (index, marker) in &decoded_markers {
            let object = board.marker_corners(*index)?;
            for (o, p) in object.iter().zip(marker.corners.iter()) {
                known.push((*o, *p, None));
            }
        }

        let total = board.corner_count();
        let mut resolved: Vec<Option<PixelCoordinate>> = vec![None; total];
        let local_neighbours = self.config.local_neighbours;

        // Marker edges are masked from the windows: the consensus markers, plus
        // predicted quads of undetected markers (occluded or clipped by edge).
        let mut marker_quads: Vec<PreparedQuad> = Vec::with_capacity(board.marker_count());
        let mut has_marker = vec![false; board.marker_count()];
        for (index, m) in &decoded_markers {
            has_marker[*index] = true;
            marker_quads.push(PreparedQuad::new(&m.corners, 2.5));
        }
        for index in 0..board.marker_count() {
            if has_marker[index] {
                continue;
            }
            let Some(object) = board.marker_corners(index) else {
                continue;
            };
            let mut quad = [PixelCoordinate { u: 0.0, v: 0.0 }; 4];
            let mut ok = true;
            for (slot, &o) in quad.iter_mut().zip(object.iter()) {
                if let Some((pred, _)) = predict_local(
                    &known,
                    None,
                    o,
                    local_neighbours,
                    square_size,
                    &mut self.scratch.order,
                    &mut self.scratch.pairs,
                ) {
                    *slot = pred;
                } else {
                    ok = false;
                    break;
                }
            }
            if ok {
                marker_quads.push(PreparedQuad::new(&quad, 2.5));
            }
        }

        let img_w = luma.width() as f64;
        let img_h = luma.height() as f64;

        for _ in 0..self.config.max_passes {
            let mut added = 0;
            for id in 0..total {
                if resolved[id].is_some() {
                    continue;
                }
                let Some(object) = board.object_point(id as u32) else {
                    continue;
                };
                let Some((predicted, local_sq)) = predict_local(
                    &known,
                    None,
                    object,
                    local_neighbours,
                    square_size,
                    &mut self.scratch.order,
                    &mut self.scratch.pairs,
                ) else {
                    continue;
                };
                let corner_sq = local_sq
                    .map(|s| s.clamp(0.4 * square_px, 2.0 * square_px))
                    .unwrap_or(square_px);
                let corner_half = ((0.3 * corner_sq).round() as i64).clamp(3, 12);
                let corner_max_shift = self.config.agreement * corner_sq;
                let corner_margin = f64::from(corner_half as i32 + 1);
                // The whole refinement window must see image pixels.
                if !inside(img_w, img_h, predicted, corner_margin) {
                    continue;
                }
                // Narrow marker mask to only the quads overlapping this window.
                let search_r = corner_half as f64 + corner_max_shift + 2.0;
                let local_quads = &mut self.scratch.local_quads;
                local_quads.clear();
                for q in &marker_quads {
                    if q.overlaps_box(
                        predicted.u - search_r,
                        predicted.u + search_r,
                        predicted.v - search_r,
                        predicted.v + search_r,
                    ) {
                        local_quads.push(*q);
                    }
                }
                let allowed = |x: i64, y: i64| !near_any_prepared(local_quads, x as f64, y as f64);
                let Some(corner) = refine_corner_luma(
                    luma,
                    sigma,
                    &mut self.scratch.blur,
                    predicted.u,
                    predicted.v,
                    corner_half,
                    corner_max_shift,
                    &allowed,
                ) else {
                    continue;
                };
                if corner.eigen_ratio < min_eigen_ratio {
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

        // Leave-one-out check against the local quadratic surface (scaled to
        // local square size) so curved wide-angle fisheye outer corners are
        // preserved while corners pulled by occluders are dropped.
        let min_local_sq = 0.5 * square_px;
        for id in 0..total {
            let Some(position) = resolved[id] else {
                continue;
            };
            let Some(object) = board.object_point(id as u32) else {
                continue;
            };
            let agrees = match predict_local(
                &known,
                Some(id),
                object,
                local_neighbours,
                square_size,
                &mut self.scratch.order,
                &mut self.scratch.pairs,
            ) {
                Some((predicted, local_sq)) => {
                    let scale = local_sq.unwrap_or(square_px).max(min_local_sq);
                    distance(predicted, position) <= self.config.consistency * scale
                }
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

fn inside(width: f64, height: f64, point: PixelCoordinate, margin: f64) -> bool {
    point.u >= margin && point.v >= margin && point.u < width - margin && point.v < height - margin
}
