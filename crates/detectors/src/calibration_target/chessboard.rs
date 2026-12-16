//! Chessboard inner-corner detector.
//!
//! Method (documented here, not left to the code):
//!
//! 1. Blur the luma lightly and take the scale-normalised saddle response
//!    `-det(Hessian)` over three scales. Chessboard corners are saddles;
//!    square centres (blobs) and edges are not. Local maxima above a fraction
//!    of the 99th-percentile response are candidates.
//! 2. Refine every candidate to sub-pixel with a gradient window (the
//!    `cornerSubPix` rule) and drop those that move too far or have no two
//!    edges. The median nearest-neighbour distance is the square size.
//! 3. Give each candidate its grid direction: the mod-90 direction of the
//!    gradients around it (doubled-angle averaging). Its lattice axes are that
//!    direction `u` and its quarter turn `v`.
//! 4. Link candidates into a lattice: the nearest candidate in each of the
//!    four axis directions, at 0.45 to 2 square sizes and within a 35 degree
//!    cone, kept only when the link is mutual.
//! 5. Seed from a unit cell (four candidates linked around one square) and
//!    grow the lattice by breadth-first search over those links. Every
//!    candidate receives one integer `(row, col)`; a grid cell taken twice is
//!    a conflict and is skipped.
//! 6. Accept only a complete rectangle of lattice cells whose size matches
//!    the board (rows and cols, or cols and rows after a quarter turn).
//!    Anything else (a missing corner, a stray candidate that stretches the
//!    rectangle) fails the detection.
//! 7. Fix the board orientation from square colours: the square up-left of
//!    each inner corner is dark or light, and the board's black square at
//!    `(0, 0)` is dark. The rotation that agrees with the colours of the
//!    interior corners wins. A 180 degree turn of a board with an even
//!    `inner_rows + inner_cols` keeps every colour, so the orientation is then
//!    reported as unresolved (the id order follows the image's top-left, a
//!    rigid placement of the board). Calibration is unaffected: the pose has
//!    a different in-plane rotation, and the intrinsics and distortion do not
//!    change.
//!
//! The detector takes a one-byte luma plane (a frame or a borrowed buffer).
//! It returns `None` when the board is not found, rather than a wrong order.

use super::board::ChessboardBoard;
use super::image::{
    ChessboardScratch, Gray, grid_direction_gray, local_maxima, median, positive_percentile_into,
    refine_corner, saddle_response_into,
};
use crate::EidosResult;
use eidos_calibration::PixelCoordinate;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{FrameLease, FrameRef};
use eidos_frame::BorrowedLuma;

const SADDLE_SCALES: [f64; 3] = [2.0, 3.0, 4.5];
/// Outward ring neighbours a whole board may lack inside the image (ring
/// vertices that did not respond). A clipped board, or a window shifted by a
/// ring row, lacks a whole side of at least six nodes.
const MAX_MISSING_RING: usize = 4;
/// Half-angle of the cone in which a lattice neighbour must lie.
const CONE_DEGREES: f64 = 35.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChessboardDetectorConfig {
    /// Gaussian sigma applied to the luma before the saddle response.
    pub pre_blur_sigma: f64,
    /// Candidates need this fraction of the 99th-percentile response.
    pub response_fraction: f32,
    /// Strongest candidates kept before refinement.
    pub max_candidates: usize,
    /// Largest refinement shift, in square sizes.
    pub max_refine_shift: f64,
    /// Smallest refined eigenvalue ratio (two-edge structure).
    pub min_eigen_ratio: f64,
    /// Fraction of interior corners whose colours must agree with the
    /// chosen orientation.
    pub colour_agreement: f64,
}

impl Default for ChessboardDetectorConfig {
    fn default() -> Self {
        Self {
            pre_blur_sigma: 1.0,
            response_fraction: 0.05,
            max_candidates: 4000,
            max_refine_shift: 0.3,
            min_eigen_ratio: 0.05,
            colour_agreement: 0.85,
        }
    }
}

/// A detected board: corners in board id order (row-major over the inner
/// corners), with the square size in pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct ChessboardDetection {
    pub corners: Vec<PixelCoordinate>,
    pub square_px: f64,
    /// `false` when the colours do not fix the orientation (see the module
    /// docs); the corners are then a rigid placement of the board.
    pub orientation_resolved: bool,
}

pub struct ChessboardDetector {
    board: ChessboardBoard,
    config: ChessboardDetectorConfig,
}

#[derive(Clone, Copy, Debug)]
struct Candidate {
    x: f64,
    y: f64,
    response: f32,
    theta: f64,
}

/// Lattice step per direction index: `+u`, `+v`, `-u`, `-v` as `(row, col)`.
const STEP: [(i32, i32); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

/// Proper rotations (determinant +1) of the lattice index plane.
const ROTATIONS: [[[i64; 2]; 2]; 4] = [
    [[1, 0], [0, 1]],
    [[0, -1], [1, 0]],
    [[-1, 0], [0, -1]],
    [[0, 1], [-1, 0]],
];

impl ChessboardDetector {
    pub fn new(board: ChessboardBoard) -> Self {
        Self::with_config(board, ChessboardDetectorConfig::default())
    }

    pub fn with_config(board: ChessboardBoard, config: ChessboardDetectorConfig) -> Self {
        Self { board, config }
    }

    pub fn board(&self) -> ChessboardBoard {
        self.board
    }

    /// Detects the board in a one-byte luma frame: a lease from a pool with
    /// any metadata type, read in place for the call.
    pub fn detect_frame<M>(
        &self,
        frame: &FrameLease<M>,
    ) -> EidosResult<Option<ChessboardDetection>> {
        BorrowedLuma::with_frame(frame, |luma| self.detect_luma(luma.as_borrowed()))
    }

    /// [`ChessboardDetector::detect_frame`] over a [`FrameRef`].
    pub fn detect_frame_ref(
        &self,
        frame: &FrameRef<'_>,
    ) -> EidosResult<Option<ChessboardDetection>> {
        let luma = BorrowedLuma::from_frame_ref(*frame)?;
        Ok(self.detect_luma(luma))
    }

    pub(crate) fn detect_frame_ref_with_scratch(
        &self,
        frame: &FrameRef<'_>,
        scratch: &mut ChessboardScratch,
    ) -> EidosResult<Option<ChessboardDetection>> {
        let luma = BorrowedLuma::from_frame_ref(*frame)?;
        Ok(self.detect_luma_with_scratch(luma, scratch))
    }

    /// Detects the board in a borrowed one-byte luma plane.
    pub fn detect_luma(&self, luma: BorrowedLuma<'_>) -> Option<ChessboardDetection> {
        let mut scratch = ChessboardScratch::default();
        self.detect_luma_with_scratch(luma, &mut scratch)
    }

    pub(crate) fn detect_luma_with_scratch(
        &self,
        luma: BorrowedLuma<'_>,
        scratch: &mut ChessboardScratch,
    ) -> Option<ChessboardDetection> {
        scratch.raw.fill_from_luma(luma);
        scratch.blurred.width = scratch.raw.width;
        scratch.blurred.height = scratch.raw.height;
        scratch.raw.blur_into(
            self.config.pre_blur_sigma,
            &mut scratch.horiz,
            &mut scratch.blurred.pixels,
        );
        let candidates = self.candidates_with_scratch(
            &scratch.blurred,
            &mut scratch.horiz,
            &mut scratch.smooth,
            &mut scratch.response,
            &mut scratch.positive,
        )?;
        let square = self.strongest_spacing(
            &candidates
                .iter()
                .map(|c| (c.x, c.y, c.response))
                .collect::<Vec<_>>(),
        )?;
        if square < 4.0 {
            return None;
        }
        let gray = &scratch.blurred;
        let mut cands: Vec<Candidate> = Vec::with_capacity(candidates.len());
        for c in candidates {
            if let Some(theta) = grid_direction_gray(gray, c.x, c.y, 0.3 * square) {
                cands.push(Candidate { theta, ..c });
            }
        }
        if cands.len() < self.board.corner_count() {
            return None;
        }
        let links = lattice_links(&cands, square);
        let seed = best_seed(&cands, &links)?;
        let placed = grow(&links, seed, self.board.corner_count() * 2 + 16)?;
        let (height, width, grid) =
            self.inner_window(&placed, &cands, (gray.width, gray.height))?;
        self.orient(&cands, gray, (height, width), &grid, square)
    }

    /// Median nearest-neighbour distance of the strongest candidates (`(x, y,
    /// response)`), about the board's nodes: corners and square ring. Weaker
    /// saddles from noise would otherwise halve the spacing on a small board,
    /// and the refinement windows and lattice tolerances follow the spacing.
    fn strongest_spacing(&self, points: &[(f64, f64, f32)]) -> Option<f64> {
        let rows = self.board.inner_rows() as usize;
        let cols = self.board.inner_cols() as usize;
        let nodes = rows * cols + 2 * (rows + cols) + 8;
        let mut by_response = points.to_vec();
        by_response.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(core::cmp::Ordering::Equal));
        by_response.truncate(nodes);
        let xy: Vec<(f64, f64)> = by_response.iter().map(|&(x, y, _)| (x, y)).collect();
        nearest_median(&xy)
    }

    /// Saddle candidates, refined to sub-pixel, without duplicates, as
    /// `Candidate`s (orientation filled in later).
    fn candidates_with_scratch(
        &self,
        gray: &Gray,
        horiz: &mut Vec<f32>,
        smooth: &mut Vec<f32>,
        response: &mut Vec<f32>,
        positive: &mut Vec<f32>,
    ) -> Option<Vec<Candidate>> {
        saddle_response_into(gray, &SADDLE_SCALES, horiz, smooth, response);
        let threshold =
            self.config.response_fraction * positive_percentile_into(response, 0.99, positive);
        if threshold <= 0.0 {
            return None;
        }
        let mut raw = local_maxima(response, gray.width, gray.height, threshold);
        raw.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(core::cmp::Ordering::Equal));
        raw.truncate(self.config.max_candidates);
        if raw.len() < 4 {
            return None;
        }
        let spacing = self.strongest_spacing(
            &raw.iter()
                .map(|&(x, y, v)| (x as f64, y as f64, v))
                .collect::<Vec<_>>(),
        )?;
        if spacing < 4.0 {
            return None;
        }
        // Wide enough to average the noise, narrow enough that the window
        // stays inside one square (the neighbours are a square away).
        let half = ((0.3 * spacing).round() as i64).clamp(3, 12);
        let max_shift = self.config.max_refine_shift * spacing;
        let mut refined: Vec<Candidate> = Vec::with_capacity(raw.len());
        for (x, y, value) in raw {
            // A window that leaves the image sees clamped pixels, which make
            // false saddles along the frame edge: such corners are dropped.
            let inside = x as i64 > half
                && y as i64 > half
                && (x as i64) + half < gray.width as i64 - 1
                && (y as i64) + half < gray.height as i64 - 1;
            if !inside {
                continue;
            }
            let Some(corner) =
                refine_corner(gray, x as f64, y as f64, half, max_shift, &|_, _| true)
            else {
                continue;
            };
            if corner.eigen_ratio < self.config.min_eigen_ratio {
                continue;
            }
            refined.push(Candidate {
                x: corner.x,
                y: corner.y,
                response: value,
                theta: 0.0,
            });
        }
        // Refinement can pull two candidates onto one corner: keep the
        // stronger of any pair closer than half a square.
        refined.sort_by(|a, b| {
            b.response
                .partial_cmp(&a.response)
                .unwrap_or(core::cmp::Ordering::Equal)
        });
        let mut kept: Vec<Candidate> = Vec::with_capacity(refined.len());
        for c in refined {
            let close = kept
                .iter()
                .any(|k| ((k.x - c.x).powi(2) + (k.y - c.y).powi(2)).sqrt() < 0.5 * spacing);
            if !close {
                kept.push(c);
            }
        }
        Some(kept)
    }

    /// Orientation from square colours and the board size; `None` when no
    /// rotation matches the board or the colours disagree with all of them.
    fn orient(
        &self,
        cands: &[Candidate],
        gray: &Gray,
        (height, width): (usize, usize),
        grid: &[Option<usize>],
        square: f64,
    ) -> Option<ChessboardDetection> {
        let rows = self.board.inner_rows() as i64;
        let cols = self.board.inner_cols() as i64;
        let at = |r: usize, c: usize| grid[r * width + c].map(|i| (cands[i].x, cands[i].y));
        // Interior node colours: the lattice square up-left of the node is
        // dark when the diagonal squares are darker than the other two.
        let square_centre = |r: usize, c: usize| -> Option<(f64, f64)> {
            let pts = [at(r, c)?, at(r, c + 1)?, at(r + 1, c)?, at(r + 1, c + 1)?];
            let x = pts.iter().map(|p| p.0).sum::<f64>() / 4.0;
            let y = pts.iter().map(|p| p.1).sum::<f64>() / 4.0;
            Some((x, y))
        };
        let mut interior: Vec<(usize, usize, bool)> = Vec::new();
        for r in 1..height.saturating_sub(1) {
            for c in 1..width.saturating_sub(1) {
                let nw = square_centre(r - 1, c - 1);
                let ne = square_centre(r - 1, c);
                let sw = square_centre(r, c - 1);
                let se = square_centre(r, c);
                let (Some(nw), Some(ne), Some(sw), Some(se)) = (nw, ne, sw, se) else {
                    continue;
                };
                let i_nw = f64::from(gray.sample(nw.0, nw.1));
                let i_ne = f64::from(gray.sample(ne.0, ne.1));
                let i_sw = f64::from(gray.sample(sw.0, sw.1));
                let i_se = f64::from(gray.sample(se.0, se.1));
                let nw_dark = i_nw + i_se < i_ne + i_sw;
                interior.push((r, c, nw_dark));
            }
        }
        // Candidate orientations: proper rotations whose output size is the board.
        let mut options: Vec<(i64, Vec<usize>)> = Vec::new();
        for m in ROTATIONS.iter() {
            let map = |r: i64, c: i64| (m[0][0] * r + m[0][1] * c, m[1][0] * r + m[1][1] * c);
            let corners = [
                map(0, 0),
                map(0, width as i64 - 1),
                map(height as i64 - 1, 0),
                map(height as i64 - 1, width as i64 - 1),
            ];
            let min_r = corners.iter().map(|p| p.0).min()?;
            let max_r = corners.iter().map(|p| p.0).max()?;
            let min_c = corners.iter().map(|p| p.1).min()?;
            let max_c = corners.iter().map(|p| p.1).max()?;
            if max_r - min_r + 1 != rows || max_c - min_c + 1 != cols {
                continue;
            }
            // Board index of every grid node under this rotation.
            let mut board_of = vec![0usize; height * width];
            let mut agree = 0usize;
            for r in 0..height {
                for c in 0..width {
                    let (br, bc) = map(r as i64, c as i64);
                    let (br, bc) = (br - min_r, bc - min_c);
                    board_of[r * width + c] = (br * cols + bc) as usize;
                }
            }
            // Parity of the board square that the lattice NW square maps to.
            let o_r = -(m[0][0] + m[0][1]);
            let o_c = -(m[1][0] + m[1][1]);
            for &(r, c, nw_dark) in &interior {
                let (br, bc) = map(r as i64, c as i64);
                let (br, bc) = (br - min_r, bc - min_c);
                let row = if o_r < 0 { br } else { br + 1 };
                let col = if o_c < 0 { bc } else { bc + 1 };
                let black = (row + col).rem_euclid(2) == 0;
                if black == nw_dark {
                    agree += 1;
                }
            }
            options.push((agree as i64, board_of));
        }
        if options.is_empty() {
            return None;
        }
        let best_agree = options.iter().map(|o| o.0).max()?;
        let total = interior.len() as i64;
        if total > 0 && (best_agree as f64) < self.config.colour_agreement * total as f64 {
            return None;
        }
        let tied: Vec<usize> = options
            .iter()
            .enumerate()
            .filter(|(_, o)| o.0 == best_agree)
            .map(|(i, _)| i)
            .collect();
        let resolved = total > 0 && tied.len() == 1;
        // Ties (and boards without interior corners) fall back to the image's
        // top-left: the candidate that lands on board corner 0 has the least
        // x + y.
        let pick = if tied.len() == 1 {
            tied[0]
        } else {
            *tied.iter().min_by(|&&a, &&b| {
                let key = |opt: usize| {
                    let board_of = &options[opt].1;
                    let zero = board_of.iter().position(|&b| b == 0).unwrap_or(0);
                    grid[zero].map_or(f64::MAX, |i| cands[i].x + cands[i].y)
                };
                key(a)
                    .partial_cmp(&key(b))
                    .unwrap_or(core::cmp::Ordering::Equal)
            })?
        };
        let board_of = &options[pick].1;
        let mut corners = vec![PixelCoordinate { u: 0.0, v: 0.0 }; (rows * cols) as usize];
        for (node, slot) in grid.iter().enumerate() {
            let i = (*slot)?;
            let target = board_of[node];
            corners[target] = PixelCoordinate {
                u: cands[i].x,
                v: cands[i].y,
            };
        }
        Some(ChessboardDetection {
            corners,
            square_px: square,
            orientation_resolved: resolved,
        })
    }
}

/// Per candidate, the mutual nearest neighbour in each lattice direction
/// (`+u`, `+v`, `-u`, `-v`).
fn lattice_links(cands: &[Candidate], square: f64) -> Vec<[Option<usize>; 4]> {
    let cone = CONE_DEGREES.to_radians().cos();
    let (lo, hi) = (0.45 * square, 2.0 * square);
    let mut raw = vec![[None; 4]; cands.len()];
    for (i, a) in cands.iter().enumerate() {
        let (s, c) = a.theta.sin_cos();
        let dirs = [(c, s), (-s, c), (-c, -s), (s, -c)];
        for (k, dir) in dirs.iter().enumerate() {
            let mut best: Option<(usize, f64)> = None;
            for (j, b) in cands.iter().enumerate() {
                if i == j {
                    continue;
                }
                let (dx, dy) = (b.x - a.x, b.y - a.y);
                let dist = (dx * dx + dy * dy).sqrt();
                if dist < lo || dist > hi {
                    continue;
                }
                let along = (dx * dir.0 + dy * dir.1) / dist;
                if along < cone {
                    continue;
                }
                if best.is_none_or(|(_, d)| dist < d) {
                    best = Some((j, dist));
                }
            }
            raw[i][k] = best.map(|(j, _)| j);
        }
    }
    let mut mutual = vec![[None; 4]; cands.len()];
    for i in 0..cands.len() {
        for k in 0..4 {
            if let Some(j) = raw[i][k]
                && raw[j][(k + 2) % 4] == Some(i)
            {
                mutual[i][k] = Some(j);
            }
        }
    }
    mutual
}

/// Median of the nearest-neighbour distance of each point.
fn nearest_median(points: &[(f64, f64)]) -> Option<f64> {
    if points.len() < 2 {
        return None;
    }
    let mut nearest = Vec::with_capacity(points.len());
    for (i, a) in points.iter().enumerate() {
        let mut best = f64::MAX;
        for (j, b) in points.iter().enumerate() {
            if i == j {
                continue;
            }
            let d = ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
            if d < best {
                best = d;
            }
        }
        nearest.push(best);
    }
    median(&mut nearest)
}

/// The mutual unit cell with the largest response sum, as `(i, j, k, l)` with
/// `j` at `+u` from `i`, `k` at `+v`, and `l` the far corner.
fn best_seed(cands: &[Candidate], links: &[[Option<usize>; 4]]) -> Option<[usize; 4]> {
    let mut best: Option<([usize; 4], f32)> = None;
    for i in 0..cands.len() {
        let (Some(j), Some(k)) = (links[i][0], links[i][1]) else {
            continue;
        };
        let (Some(l1), Some(l2)) = (links[j][1], links[k][0]) else {
            continue;
        };
        if l1 != l2 {
            continue;
        }
        let score = cands[i].response + cands[j].response + cands[k].response + cands[l1].response;
        if best.is_none_or(|(_, s)| score > s) {
            best = Some(([i, j, k, l1], score));
        }
    }
    best.map(|(cell, _)| cell)
}

/// Breadth-first lattice placement from a seed cell. Returns each placed
/// candidate with its `(row, col)`.
fn grow(
    links: &[[Option<usize>; 4]],
    seed: [usize; 4],
    cap: usize,
) -> Option<Vec<(usize, (i32, i32))>> {
    use alloc::collections::{BTreeMap, VecDeque};
    let mut at: BTreeMap<usize, (i32, i32)> = BTreeMap::new();
    let mut owner: BTreeMap<(i32, i32), usize> = BTreeMap::new();
    let mut queue = VecDeque::new();
    let placements = [
        (seed[0], (0, 0)),
        (seed[1], (0, 1)),
        (seed[2], (1, 0)),
        (seed[3], (1, 1)),
    ];
    for (index, coord) in placements {
        at.insert(index, coord);
        owner.insert(coord, index);
        queue.push_back(index);
    }
    while let Some(index) = queue.pop_front() {
        let (r, c) = at[&index];
        for (k, step) in STEP.iter().enumerate() {
            let Some(next) = links[index][k] else {
                continue;
            };
            let target = (r + step.0, c + step.1);
            if at.contains_key(&next) || owner.contains_key(&target) {
                continue;
            }
            at.insert(next, target);
            owner.insert(target, next);
            queue.push_back(next);
            if at.len() > cap {
                return None;
            }
        }
    }
    Some(at.into_iter().collect())
}

impl ChessboardDetector {
    /// The board-sized window of the placed lattice that holds the inner
    /// corners.
    ///
    /// Square-corner candidates on the board's outer edge (where the board
    /// meets the paper) can also link into the lattice: the lattice then has
    /// one extra ring of nodes around the inner corners. An inner corner has
    /// its four lattice neighbours in the lattice, a ring node does not, so
    /// the window of `inner_rows x inner_cols` (or the quarter turn) that is
    /// completely occupied and has the most nodes with four neighbours wins.
    /// Returns the window as `(height, width, grid)`, `None` if no window of
    /// either size is fully occupied.
    fn inner_window(
        &self,
        placed: &[(usize, (i32, i32))],
        cands: &[Candidate],
        (image_w, image_h): (usize, usize),
    ) -> Option<(usize, usize, Vec<Option<usize>>)> {
        use alloc::collections::BTreeMap;
        let min_r = placed.iter().map(|p| p.1.0).min()?;
        let max_r = placed.iter().map(|p| p.1.0).max()?;
        let min_c = placed.iter().map(|p| p.1.1).min()?;
        let max_c = placed.iter().map(|p| p.1.1).max()?;
        let height = (max_r - min_r + 1) as usize;
        let width = (max_c - min_c + 1) as usize;
        let mut occupied: BTreeMap<(i32, i32), usize> = BTreeMap::new();
        for &(index, (r, c)) in placed {
            occupied.insert((r - min_r, c - min_c), index);
        }
        let rows = self.board.inner_rows() as usize;
        let cols = self.board.inner_cols() as usize;
        let mut best: Option<(usize, usize, usize, usize, usize)> = None;
        let shapes = if rows == cols {
            vec![(rows, cols)]
        } else {
            vec![(rows, cols), (cols, rows)]
        };
        for (wh, ww) in shapes {
            if height < wh || width < ww {
                continue;
            }
            for r0 in 0..=height - wh {
                for c0 in 0..=width - ww {
                    let mut full = true;
                    let mut support = 0usize;
                    for i in 0..wh {
                        for j in 0..ww {
                            let (r, c) = ((r0 + i) as i32, (c0 + j) as i32);
                            if !occupied.contains_key(&(r, c)) {
                                full = false;
                                continue;
                            }
                            let neighbours_present = STEP
                                .iter()
                                .all(|&(dr, dc)| occupied.contains_key(&(r + dr, c + dc)));
                            if neighbours_present {
                                support += 1;
                            }
                        }
                    }
                    if !full {
                        continue;
                    }
                    if best.is_none_or(|b| support > b.0) {
                        best = Some((support, wh, ww, r0, c0));
                    }
                }
            }
        }
        let (_, wh, ww, r0, c0) = best?;
        // A window inside a larger board is not the board: the lattice goes on
        // past it with interior corners (four neighbours each). A whole board
        // is bordered only by its square ring, which has no outward neighbours.
        let four_neighbours = |r: i32, c: i32| {
            STEP.iter()
                .all(|&(dr, dc)| occupied.contains_key(&(r + dr, c + dc)))
        };
        let (top, left) = (r0 as i32, c0 as i32);
        let (bottom, right) = ((r0 + wh) as i32, (c0 + ww) as i32);
        for r in top..bottom {
            for c in left..right {
                for &(dr, dc) in &STEP {
                    let (nr, nc) = (r + dr, c + dc);
                    if (top..bottom).contains(&nr) && (left..right).contains(&nc) {
                        continue;
                    }
                    if occupied.contains_key(&(nr, nc)) && four_neighbours(nr, nc) {
                        return None;
                    }
                }
            }
        }
        let mut grid = vec![None; wh * ww];
        for i in 0..wh {
            for j in 0..ww {
                let key = ((r0 + i) as i32, (c0 + j) as i32);
                grid[i * ww + j] = occupied.get(&key).copied();
            }
        }
        // A window at the edge of a clipped board has missing outward
        // neighbours, and those would lie inside the image: the board is not
        // whole, so the window is refused. The predicted outward position
        // extrapolates the window's own spacing.
        let at = |r: i32, c: i32| occupied.get(&(r, c)).map(|&i| (cands[i].x, cands[i].y));
        let inside_image = |x: f64, y: f64| {
            x >= 2.0 && y >= 2.0 && x < image_w as f64 - 2.0 && y < image_h as f64 - 2.0
        };
        let mut missing = 0usize;
        for i in 0..wh as i32 {
            for j in 0..ww as i32 {
                let (r, c) = (r0 as i32 + i, c0 as i32 + j);
                let Some(p) = at(r, c) else { continue };
                for &(dr, dc) in &STEP {
                    let (nr, nc) = (r + dr, c + dc);
                    if at(nr, nc).is_some() {
                        continue;
                    }
                    // Only window-border nodes have an outward side here.
                    let Some(inner) = at(r - dr, c - dc) else {
                        continue;
                    };
                    let predicted = (2.0 * p.0 - inner.0, 2.0 * p.1 - inner.1);
                    if inside_image(predicted.0, predicted.1) {
                        missing += 1;
                    }
                }
            }
        }
        if missing > MAX_MISSING_RING {
            return None;
        }
        Some((wh, ww, grid))
    }
}
