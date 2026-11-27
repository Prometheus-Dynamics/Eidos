//! Detection-to-track association and a multi-object Kalman tracker.
//!
//! - [`TrackPoint`] and [`TrackBox`] are plain 2D measurements, with
//!   [`TrackBox::iou`] the intersection over union of two boxes;
//! - [`HungarianSolver`] finds the minimum-cost assignment of a rectangular
//!   cost matrix (Kuhn-Munkres with potentials, `O(n² m)`), and
//!   [`associate`] runs it with a gate: pairs above the gate's cost are never
//!   matched, and among the rest the assignment matches as many pairs as it
//!   can at the least total cost;
//! - [`KalmanTracker`] keeps one constant-velocity Kalman filter per track
//!   ([`TrackedMeasurement`] picks the model: [`ConstantVelocityPoint`] for
//!   points, [`ConstantVelocityBox`] for boxes). Each step predicts every
//!   track, associates the detections with the predictions (distance for
//!   points, `1 - IoU` for boxes, optionally also gated on the Mahalanobis
//!   distance), corrects the matched tracks, coasts the others and starts a
//!   track per unmatched detection.
//!
//! Nothing here knows about markers: any detector's points or boxes can be
//! tracked.

use crate::TrackLifecycle;
use crate::kalman::{ConstantVelocityBox, ConstantVelocityConfig, ConstantVelocityPoint};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// A 2D point measurement.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TrackPoint {
    pub x: f32,
    pub y: f32,
}

impl TrackPoint {
    pub fn distance(self, other: TrackPoint) -> f32 {
        ((self.x - other.x).powi(2) + (self.y - other.y).powi(2)).sqrt()
    }
}

/// An axis-aligned box: top-left corner and size.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TrackBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl TrackBox {
    pub fn center(self) -> TrackPoint {
        TrackPoint {
            x: self.x + self.width / 2.0,
            y: self.y + self.height / 2.0,
        }
    }

    pub fn area(self) -> f32 {
        self.width.max(0.0) * self.height.max(0.0)
    }

    /// Intersection over union, in `0..=1`; 0 for disjoint or empty boxes.
    pub fn iou(self, other: TrackBox) -> f32 {
        let width = (self.x + self.width).min(other.x + other.width) - self.x.max(other.x);
        let height = (self.y + self.height).min(other.y + other.height) - self.y.max(other.y);
        if width <= 0.0 || height <= 0.0 {
            return 0.0;
        }
        let intersection = width * height;
        let union = self.area() + other.area() - intersection;
        if union > 0.0 {
            (intersection / union).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }
}

/// Minimum-cost assignment of a rectangular cost matrix, with its buffers
/// kept between calls.
#[derive(Clone, Debug, Default)]
pub struct HungarianSolver {
    transposed: Vec<f64>,
    gated: Vec<f64>,
    column_used: Vec<bool>,
    u: Vec<f64>,
    v: Vec<f64>,
    matched_row: Vec<usize>,
    way: Vec<usize>,
    min_slack: Vec<f64>,
    used: Vec<bool>,
    columns_of: Vec<Option<usize>>,
}

impl HungarianSolver {
    /// Assigns rows to columns of the row-major `rows x cols` matrix `costs`
    /// at the least total cost, matching `min(rows, cols)` pairs. `out`
    /// gets each row's column, `None` for a row left over. Costs must be
    /// finite.
    pub fn solve(&mut self, costs: &[f64], rows: usize, cols: usize, out: &mut Vec<Option<usize>>) {
        assert_eq!(costs.len(), rows * cols, "cost matrix is rows x cols");
        out.clear();
        out.resize(rows, None);
        if rows == 0 || cols == 0 {
            return;
        }
        if rows <= cols {
            self.solve_wide(costs, rows, cols);
            for (column, &row) in self.matched_row.iter().enumerate().skip(1) {
                if row != 0 {
                    out[row - 1] = Some(column - 1);
                }
            }
        } else {
            // More rows than columns: assign the columns to rows instead.
            let mut transposed = core::mem::take(&mut self.transposed);
            transposed.clear();
            transposed.resize(rows * cols, 0.0);
            for row in 0..rows {
                for column in 0..cols {
                    transposed[column * rows + row] = costs[row * cols + column];
                }
            }
            self.solve_wide(&transposed, cols, rows);
            self.transposed = transposed;
            for (row, &column) in self.matched_row.iter().enumerate().skip(1) {
                if column != 0 {
                    out[row - 1] = Some(column - 1);
                }
            }
        }
    }

    /// The potentials method for `n <= m`, one-based: `matched_row[j]` is
    /// the row of column `j`, 0 for none.
    fn solve_wide(&mut self, costs: &[f64], n: usize, m: usize) {
        let cost = |row: usize, column: usize| costs[(row - 1) * m + column - 1];
        reset(&mut self.u, n + 1, 0.0);
        reset(&mut self.v, m + 1, 0.0);
        reset(&mut self.matched_row, m + 1, 0);
        reset(&mut self.way, m + 1, 0);
        for row in 1..=n {
            self.matched_row[0] = row;
            let mut column = 0;
            reset(&mut self.min_slack, m + 1, f64::INFINITY);
            reset(&mut self.used, m + 1, false);
            loop {
                self.used[column] = true;
                let current_row = self.matched_row[column];
                let mut delta = f64::INFINITY;
                let mut next = 0;
                for j in 1..=m {
                    if self.used[j] {
                        continue;
                    }
                    let slack = cost(current_row, j) - self.u[current_row] - self.v[j];
                    if slack < self.min_slack[j] {
                        self.min_slack[j] = slack;
                        self.way[j] = column;
                    }
                    if self.min_slack[j] < delta {
                        delta = self.min_slack[j];
                        next = j;
                    }
                }
                for j in 0..=m {
                    if self.used[j] {
                        self.u[self.matched_row[j]] += delta;
                        self.v[j] -= delta;
                    } else {
                        self.min_slack[j] -= delta;
                    }
                }
                column = next;
                if self.matched_row[column] == 0 {
                    break;
                }
            }
            loop {
                let previous = self.way[column];
                self.matched_row[column] = self.matched_row[previous];
                column = previous;
                if column == 0 {
                    break;
                }
            }
        }
    }
}

fn reset<T: Copy>(values: &mut Vec<T>, len: usize, value: T) {
    values.clear();
    values.resize(len, value);
}

/// Matched pairs and what was left over.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Association {
    /// `(row, column)` pairs, by row.
    pub matches: Vec<(usize, usize)>,
    pub unmatched_rows: Vec<usize>,
    pub unmatched_columns: Vec<usize>,
}

/// Assigns rows (tracks) to columns (detections) of `costs` at the least
/// total cost, never matching a pair whose cost is above `max_cost` or not
/// finite. Among the pairs the gate allows it matches as many as it can,
/// then at the least total cost.
pub fn associate(
    solver: &mut HungarianSolver,
    costs: &[f64],
    rows: usize,
    cols: usize,
    max_cost: f64,
    out: &mut Association,
) {
    let mut gated = core::mem::take(&mut solver.gated);
    gated.clear();
    // A forbidden pair costs more than any set of allowed pairs together,
    // so the assignment takes the most allowed pairs first.
    let allowed = |cost: f64| cost.is_finite() && cost <= max_cost;
    let largest = costs
        .iter()
        .copied()
        .filter(|&cost| allowed(cost))
        .fold(0.0f64, |largest, cost| largest.max(cost.abs()));
    let forbidden = (largest + 1.0) * (rows.min(cols) as f64 + 1.0) * 2.0;
    gated.extend(
        costs
            .iter()
            .map(|&cost| if allowed(cost) { cost } else { forbidden }),
    );
    let mut columns = core::mem::take(&mut solver.columns_of);
    solver.solve(&gated, rows, cols, &mut columns);
    solver.gated = gated;
    out.matches.clear();
    out.unmatched_rows.clear();
    out.unmatched_columns.clear();
    let column_used = &mut solver.column_used;
    reset(column_used, cols, false);
    for (row, column) in columns.iter().enumerate() {
        match column {
            Some(column) if allowed(costs[row * cols + column]) => {
                out.matches.push((row, *column));
                column_used[*column] = true;
            }
            _ => out.unmatched_rows.push(row),
        }
    }
    out.unmatched_columns
        .extend((0..cols).filter(|&column| !column_used[column]));
    solver.columns_of = columns;
}

/// A measurement a [`KalmanTracker`] can track: it names its motion model
/// and how two measurements compare.
pub trait TrackedMeasurement: Copy + core::fmt::Debug {
    type Model: Clone + core::fmt::Debug;

    /// A model starting at `measurement`.
    fn start(config: ConstantVelocityConfig, measurement: Self) -> Self::Model;
    fn predict(model: &mut Self::Model);
    fn correct(model: &mut Self::Model, measurement: Self) -> Result<(), crate::KalmanError>;
    /// The model's current estimate.
    fn estimate(model: &Self::Model) -> Self;
    /// The squared Mahalanobis distance of `measurement` from the model's
    /// predicted measurement.
    fn mahalanobis_squared(
        model: &Self::Model,
        measurement: Self,
    ) -> Result<f64, crate::KalmanError>;
    /// The association cost of a detection against a prediction: smaller
    /// is closer.
    fn cost(predicted: Self, detection: Self) -> f32;
}

impl TrackedMeasurement for TrackPoint {
    type Model = ConstantVelocityPoint;

    fn start(config: ConstantVelocityConfig, measurement: Self) -> Self::Model {
        ConstantVelocityPoint::new(config, measurement)
    }

    fn predict(model: &mut Self::Model) {
        model.predict();
    }

    fn correct(model: &mut Self::Model, measurement: Self) -> Result<(), crate::KalmanError> {
        model.update(measurement)
    }

    fn estimate(model: &Self::Model) -> Self {
        model.position()
    }

    fn mahalanobis_squared(
        model: &Self::Model,
        measurement: Self,
    ) -> Result<f64, crate::KalmanError> {
        model.mahalanobis_squared(measurement)
    }

    /// Euclidean distance.
    fn cost(predicted: Self, detection: Self) -> f32 {
        predicted.distance(detection)
    }
}

impl TrackedMeasurement for TrackBox {
    type Model = ConstantVelocityBox;

    fn start(config: ConstantVelocityConfig, measurement: Self) -> Self::Model {
        ConstantVelocityBox::new(config, measurement)
    }

    fn predict(model: &mut Self::Model) {
        model.predict();
    }

    fn correct(model: &mut Self::Model, measurement: Self) -> Result<(), crate::KalmanError> {
        model.update(measurement)
    }

    fn estimate(model: &Self::Model) -> Self {
        model.bounds()
    }

    fn mahalanobis_squared(
        model: &Self::Model,
        measurement: Self,
    ) -> Result<f64, crate::KalmanError> {
        model.mahalanobis_squared(measurement)
    }

    /// `1 - IoU`.
    fn cost(predicted: Self, detection: Self) -> f32 {
        1.0 - predicted.iou(detection)
    }
}

/// Settings of a [`KalmanTracker`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KalmanTrackerConfig {
    pub motion: ConstantVelocityConfig,
    /// Largest association cost a match may have: a distance for points,
    /// `1 - IoU` for boxes.
    pub max_cost: f32,
    /// Also refuse a match whose squared Mahalanobis distance from the
    /// prediction is above this chi-square value.
    pub max_mahalanobis_squared: Option<f32>,
    /// Matched frames, counting the first, before a track is confirmed. A
    /// tentative track that misses a frame is dropped.
    pub confirm_hits: u32,
    /// Frames a confirmed track coasts on its prediction without a match
    /// before it is dropped.
    pub max_missing_frames: u32,
}

impl KalmanTrackerConfig {
    /// Points matched within `max_distance` of their prediction.
    pub fn points(max_distance: f32) -> Self {
        Self {
            motion: ConstantVelocityConfig::default(),
            max_cost: max_distance,
            max_mahalanobis_squared: None,
            confirm_hits: 3,
            max_missing_frames: 5,
        }
    }

    /// Boxes matched at an IoU of at least `min_iou` with their prediction.
    pub fn boxes(min_iou: f32) -> Self {
        Self {
            max_cost: 1.0 - min_iou,
            ..Self::points(0.0)
        }
    }
}

/// One track of a [`KalmanTracker`].
#[derive(Clone, Debug)]
pub struct KalmanTrack<T: TrackedMeasurement> {
    id: u64,
    model: T::Model,
    lifecycle: TrackLifecycle,
    hits: u32,
    missing: u32,
    age: u32,
    detection: Option<usize>,
}

impl<T: TrackedMeasurement> KalmanTrack<T> {
    /// The track's id, unique within its tracker.
    pub fn id(&self) -> u64 {
        self.id
    }

    /// The current estimate: corrected on a matched frame, predicted on a
    /// missed one.
    pub fn estimate(&self) -> T {
        T::estimate(&self.model)
    }

    pub fn model(&self) -> &T::Model {
        &self.model
    }

    /// `Tentative` until `confirm_hits` matches, then `Confirmed`, and
    /// `Lost` while a confirmed track coasts.
    pub fn lifecycle(&self) -> TrackLifecycle {
        self.lifecycle
    }

    /// Matched frames.
    pub fn hits(&self) -> u32 {
        self.hits
    }

    /// Frames since the last match.
    pub fn missing_frames(&self) -> u32 {
        self.missing
    }

    /// Frames since the track started, counting its first.
    pub fn age(&self) -> u32 {
        self.age
    }

    /// The index of the detection matched (or started from) on the last
    /// step, `None` when it coasted.
    pub fn detection(&self) -> Option<usize> {
        self.detection
    }
}

/// Multi-object tracking by constant-velocity Kalman filters and gated
/// Hungarian association.
#[derive(Clone, Debug)]
pub struct KalmanTracker<T: TrackedMeasurement> {
    config: KalmanTrackerConfig,
    tracks: Vec<KalmanTrack<T>>,
    removed: Vec<u64>,
    next_id: u64,
    costs: Vec<f64>,
    solver: HungarianSolver,
    association: Association,
}

impl<T: TrackedMeasurement> KalmanTracker<T> {
    pub fn new(config: KalmanTrackerConfig) -> Self {
        Self {
            config,
            tracks: Vec::new(),
            removed: Vec::new(),
            next_id: 1,
            costs: Vec::new(),
            solver: HungarianSolver::default(),
            association: Association::default(),
        }
    }

    pub fn config(&self) -> KalmanTrackerConfig {
        self.config
    }

    /// The live tracks, oldest first.
    pub fn tracks(&self) -> &[KalmanTrack<T>] {
        &self.tracks
    }

    /// The ids the last step dropped.
    pub fn removed(&self) -> &[u64] {
        &self.removed
    }

    /// Drops every track; ids keep counting.
    pub fn clear(&mut self) {
        self.tracks.clear();
        self.removed.clear();
    }

    /// Advances one frame with this frame's `detections`, and returns the
    /// live tracks.
    pub fn step(&mut self, detections: &[T]) -> &[KalmanTrack<T>] {
        let config = self.config;
        for track in &mut self.tracks {
            T::predict(&mut track.model);
            track.age += 1;
            track.detection = None;
        }
        let (rows, cols) = (self.tracks.len(), detections.len());
        self.costs.clear();
        for track in &self.tracks {
            let predicted = T::estimate(&track.model);
            for &detection in detections {
                let mut cost = f64::from(T::cost(predicted, detection));
                if let Some(gate) = config.max_mahalanobis_squared {
                    match T::mahalanobis_squared(&track.model, detection) {
                        Ok(distance) if distance <= f64::from(gate) => {}
                        _ => cost = f64::INFINITY,
                    }
                }
                self.costs.push(cost);
            }
        }
        associate(
            &mut self.solver,
            &self.costs,
            rows,
            cols,
            f64::from(config.max_cost),
            &mut self.association,
        );
        for &(row, column) in &self.association.matches {
            let track = &mut self.tracks[row];
            if T::correct(&mut track.model, detections[column]).is_err() {
                continue;
            }
            track.detection = Some(column);
            track.hits += 1;
            track.missing = 0;
            if track.lifecycle != TrackLifecycle::Tentative || track.hits >= config.confirm_hits {
                track.lifecycle = TrackLifecycle::Confirmed;
            }
        }
        self.removed.clear();
        let removed = &mut self.removed;
        self.tracks.retain_mut(|track| {
            if track.detection.is_some() {
                return true;
            }
            track.missing += 1;
            let keep = track.lifecycle != TrackLifecycle::Tentative
                && track.missing <= config.max_missing_frames;
            if keep {
                track.lifecycle = TrackLifecycle::Lost;
            } else {
                removed.push(track.id);
            }
            keep
        });
        for &column in &self.association.unmatched_columns {
            let detection = detections[column];
            let id = self.next_id;
            self.next_id += 1;
            self.tracks.push(KalmanTrack {
                id,
                model: T::start(config.motion, detection),
                lifecycle: if config.confirm_hits <= 1 {
                    TrackLifecycle::Confirmed
                } else {
                    TrackLifecycle::Tentative
                },
                hits: 1,
                missing: 0,
                age: 1,
                detection: Some(column),
            });
        }
        &self.tracks
    }
}
