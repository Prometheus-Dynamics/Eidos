//! A linear Kalman filter and the constant-velocity models of a 2D point
//! and an axis-aligned box.
//!
//! [`KalmanFilter`] is the textbook filter over an `N`-element state and an
//! `M`-element measurement, in `f64`: [`predict`](KalmanFilter::predict)
//! applies the transition and adds the process noise, and
//! [`update`](KalmanFilter::update) folds in a measurement with the Joseph
//! form of the covariance update, which keeps the covariance symmetric and
//! positive semi-definite under rounding.
//!
//! [`ConstantVelocityPoint`] tracks `[x, y, vx, vy]` from measured `[x, y]`;
//! [`ConstantVelocityBox`] tracks a box's centre and size with a velocity
//! each (`[cx, cy, w, h, vcx, vcy, vw, vh]`) from measured boxes, as SORT
//! does. Both use the discrete white-noise-acceleration process noise of
//! [`ConstantVelocityConfig`].

use crate::association::{TrackBox, TrackPoint};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// Why a Kalman update could not run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KalmanError {
    /// The innovation covariance `H P Hᵀ + R` has no inverse (a zero
    /// measurement noise on a state the filter is certain of).
    SingularInnovation,
    /// The measurement holds a NaN or an infinity.
    NonFiniteMeasurement,
}

type Matrix<const R: usize, const C: usize> = [[f64; C]; R];

/// A linear Kalman filter over an `N`-element state and `M`-element
/// measurements.
#[derive(Clone, Debug, PartialEq)]
pub struct KalmanFilter<const N: usize, const M: usize> {
    /// State estimate `x`.
    pub state: [f64; N],
    /// State covariance `P`.
    pub covariance: Matrix<N, N>,
    /// State transition `F`: `x' = F x` per step.
    pub transition: Matrix<N, N>,
    /// Process noise covariance `Q`, added every step.
    pub process_noise: Matrix<N, N>,
    /// Measurement matrix `H`: a measurement is `z = H x` plus noise.
    pub observation: Matrix<M, N>,
    /// Measurement noise covariance `R`.
    pub measurement_noise: Matrix<M, M>,
}

impl<const N: usize, const M: usize> KalmanFilter<N, M> {
    /// Advances the state one step: `x = F x`, `P = F P Fᵀ + Q`.
    pub fn predict(&mut self) {
        self.state = mul_vector(&self.transition, &self.state);
        let fp = mul(&self.transition, &self.covariance);
        self.covariance = add(&mul(&fp, &transpose(&self.transition)), &self.process_noise);
        symmetrize(&mut self.covariance);
    }

    /// The measurement the state predicts, `H x`.
    pub fn predicted_measurement(&self) -> [f64; M] {
        mul_vector(&self.observation, &self.state)
    }

    /// The innovation covariance `S = H P Hᵀ + R`.
    pub fn innovation_covariance(&self) -> Matrix<M, M> {
        let hp = mul(&self.observation, &self.covariance);
        add(
            &mul(&hp, &transpose(&self.observation)),
            &self.measurement_noise,
        )
    }

    /// The squared Mahalanobis distance of `measurement` from the predicted
    /// measurement under the innovation covariance: chi-square distributed
    /// with `M` degrees of freedom for a measurement the model explains, so
    /// a gate is a chi-square quantile (5.99 for 95 % with two, 9.49 with
    /// four).
    pub fn mahalanobis_squared(&self, measurement: &[f64; M]) -> Result<f64, KalmanError> {
        check_finite(measurement)?;
        let residual = sub_vector(measurement, &self.predicted_measurement());
        let inverse = invert(&self.innovation_covariance())?;
        let weighted = mul_vector(&inverse, &residual);
        Ok(dot(&residual, &weighted))
    }

    /// Folds in `measurement`: `K = P Hᵀ S⁻¹`, `x += K (z - H x)`, and
    /// `P = (I - K H) P (I - K H)ᵀ + K R Kᵀ`.
    pub fn update(&mut self, measurement: &[f64; M]) -> Result<(), KalmanError> {
        check_finite(measurement)?;
        let inverse = invert(&self.innovation_covariance())?;
        let residual = sub_vector(measurement, &self.predicted_measurement());
        let gain = mul(
            &mul(&self.covariance, &transpose(&self.observation)),
            &inverse,
        );
        let correction = mul_vector(&gain, &residual);
        for (state, correction) in self.state.iter_mut().zip(correction) {
            *state += correction;
        }
        let mut i_kh = mul(&gain, &self.observation);
        for (row, values) in i_kh.iter_mut().enumerate() {
            for (column, value) in values.iter_mut().enumerate() {
                *value = if row == column { 1.0 } else { 0.0 } - *value;
            }
        }
        let joseph = mul(&mul(&i_kh, &self.covariance), &transpose(&i_kh));
        let noise = mul(&mul(&gain, &self.measurement_noise), &transpose(&gain));
        self.covariance = add(&joseph, &noise);
        symmetrize(&mut self.covariance);
        Ok(())
    }
}

/// Noise and step of the constant-velocity models.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConstantVelocityConfig {
    /// Time between steps, in the unit the velocities use (1 for "per
    /// frame").
    pub dt: f32,
    /// Standard deviation of the white-noise acceleration, in units per
    /// step squared: how hard the target may turn or brake.
    pub acceleration_noise: f32,
    /// Standard deviation of a measured coordinate (and box side).
    pub measurement_noise: f32,
    /// Standard deviation of the velocity a new track starts with (at
    /// zero).
    pub initial_velocity_noise: f32,
}

impl Default for ConstantVelocityConfig {
    fn default() -> Self {
        Self {
            dt: 1.0,
            acceleration_noise: 1.0,
            measurement_noise: 1.0,
            initial_velocity_noise: 10.0,
        }
    }
}

/// A constant-velocity filter of `AXES` independent axes: the state is the
/// axes' positions then their velocities, and the measurement the
/// positions.
fn constant_velocity<const N: usize, const AXES: usize>(
    config: ConstantVelocityConfig,
    position: [f64; AXES],
) -> KalmanFilter<N, AXES> {
    debug_assert_eq!(N, 2 * AXES);
    let dt = f64::from(config.dt);
    let acceleration = f64::from(config.acceleration_noise).powi(2);
    let measurement = f64::from(config.measurement_noise).powi(2);
    let velocity = f64::from(config.initial_velocity_noise).powi(2);
    let mut filter = KalmanFilter {
        state: [0.0; N],
        covariance: [[0.0; N]; N],
        transition: identity(),
        process_noise: [[0.0; N]; N],
        observation: [[0.0; N]; AXES],
        measurement_noise: [[0.0; AXES]; AXES],
    };
    for axis in 0..AXES {
        let v = axis + AXES;
        filter.state[axis] = position[axis];
        filter.covariance[axis][axis] = measurement;
        filter.covariance[v][v] = velocity;
        filter.transition[axis][v] = dt;
        filter.process_noise[axis][axis] = acceleration * dt.powi(4) / 4.0;
        filter.process_noise[axis][v] = acceleration * dt.powi(3) / 2.0;
        filter.process_noise[v][axis] = acceleration * dt.powi(3) / 2.0;
        filter.process_noise[v][v] = acceleration * dt.powi(2);
        filter.observation[axis][axis] = 1.0;
        filter.measurement_noise[axis][axis] = measurement;
    }
    filter
}

/// A 2D point moving at constant velocity: state `[x, y, vx, vy]`.
#[derive(Clone, Debug, PartialEq)]
pub struct ConstantVelocityPoint {
    pub filter: KalmanFilter<4, 2>,
}

impl ConstantVelocityPoint {
    /// A track at `point`, at rest with the configured uncertainty.
    pub fn new(config: ConstantVelocityConfig, point: TrackPoint) -> Self {
        Self {
            filter: constant_velocity(config, point_measurement(point)),
        }
    }

    pub fn predict(&mut self) {
        self.filter.predict();
    }

    pub fn update(&mut self, point: TrackPoint) -> Result<(), KalmanError> {
        self.filter.update(&point_measurement(point))
    }

    pub fn position(&self) -> TrackPoint {
        TrackPoint {
            x: self.filter.state[0] as f32,
            y: self.filter.state[1] as f32,
        }
    }

    /// Velocity in units per `dt`.
    pub fn velocity(&self) -> TrackPoint {
        TrackPoint {
            x: self.filter.state[2] as f32,
            y: self.filter.state[3] as f32,
        }
    }

    pub fn mahalanobis_squared(&self, point: TrackPoint) -> Result<f64, KalmanError> {
        self.filter.mahalanobis_squared(&point_measurement(point))
    }
}

/// An axis-aligned box moving at constant velocity: state `[cx, cy, w, h,
/// vcx, vcy, vw, vh]`.
#[derive(Clone, Debug, PartialEq)]
pub struct ConstantVelocityBox {
    pub filter: KalmanFilter<8, 4>,
}

impl ConstantVelocityBox {
    /// A track at `bounds`, at rest with the configured uncertainty.
    pub fn new(config: ConstantVelocityConfig, bounds: TrackBox) -> Self {
        Self {
            filter: constant_velocity(config, box_measurement(bounds)),
        }
    }

    pub fn predict(&mut self) {
        self.filter.predict();
    }

    pub fn update(&mut self, bounds: TrackBox) -> Result<(), KalmanError> {
        self.filter.update(&box_measurement(bounds))
    }

    /// The estimated box; a side the velocity shrank past zero is zero.
    pub fn bounds(&self) -> TrackBox {
        let state = &self.filter.state;
        let (width, height) = (state[2].max(0.0), state[3].max(0.0));
        TrackBox {
            x: (state[0] - width / 2.0) as f32,
            y: (state[1] - height / 2.0) as f32,
            width: width as f32,
            height: height as f32,
        }
    }

    /// Velocity of the centre, in units per `dt`.
    pub fn velocity(&self) -> TrackPoint {
        TrackPoint {
            x: self.filter.state[4] as f32,
            y: self.filter.state[5] as f32,
        }
    }

    pub fn mahalanobis_squared(&self, bounds: TrackBox) -> Result<f64, KalmanError> {
        self.filter.mahalanobis_squared(&box_measurement(bounds))
    }
}

fn point_measurement(point: TrackPoint) -> [f64; 2] {
    [f64::from(point.x), f64::from(point.y)]
}

fn box_measurement(bounds: TrackBox) -> [f64; 4] {
    let center = bounds.center();
    [
        f64::from(center.x),
        f64::from(center.y),
        f64::from(bounds.width),
        f64::from(bounds.height),
    ]
}

fn check_finite<const M: usize>(values: &[f64; M]) -> Result<(), KalmanError> {
    if values.iter().all(|value| value.is_finite()) {
        Ok(())
    } else {
        Err(KalmanError::NonFiniteMeasurement)
    }
}

fn identity<const N: usize>() -> Matrix<N, N> {
    let mut matrix = [[0.0; N]; N];
    for (index, row) in matrix.iter_mut().enumerate() {
        row[index] = 1.0;
    }
    matrix
}

fn mul<const R: usize, const K: usize, const C: usize>(
    a: &Matrix<R, K>,
    b: &Matrix<K, C>,
) -> Matrix<R, C> {
    let mut out = [[0.0; C]; R];
    for (out_row, a_row) in out.iter_mut().zip(a) {
        for (k, &a) in a_row.iter().enumerate() {
            for (out, &b) in out_row.iter_mut().zip(&b[k]) {
                *out += a * b;
            }
        }
    }
    out
}

fn mul_vector<const R: usize, const C: usize>(a: &Matrix<R, C>, x: &[f64; C]) -> [f64; R] {
    let mut out = [0.0; R];
    for (out, row) in out.iter_mut().zip(a) {
        *out = dot(row, x);
    }
    out
}

fn transpose<const R: usize, const C: usize>(a: &Matrix<R, C>) -> Matrix<C, R> {
    let mut out = [[0.0; R]; C];
    for (row, values) in a.iter().enumerate() {
        for (column, &value) in values.iter().enumerate() {
            out[column][row] = value;
        }
    }
    out
}

fn add<const R: usize, const C: usize>(a: &Matrix<R, C>, b: &Matrix<R, C>) -> Matrix<R, C> {
    let mut out = *a;
    for (out_row, b_row) in out.iter_mut().zip(b) {
        for (out, &b) in out_row.iter_mut().zip(b_row) {
            *out += b;
        }
    }
    out
}

fn sub_vector<const N: usize>(a: &[f64; N], b: &[f64; N]) -> [f64; N] {
    let mut out = *a;
    for (out, &b) in out.iter_mut().zip(b) {
        *out -= b;
    }
    out
}

fn dot<const N: usize>(a: &[f64; N], b: &[f64; N]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

fn symmetrize<const N: usize>(matrix: &mut Matrix<N, N>) {
    for row in 0..N {
        for column in row + 1..N {
            let mean = (matrix[row][column] + matrix[column][row]) / 2.0;
            matrix[row][column] = mean;
            matrix[column][row] = mean;
        }
    }
}

/// Gauss-Jordan inverse with partial pivoting.
fn invert<const N: usize>(matrix: &Matrix<N, N>) -> Result<Matrix<N, N>, KalmanError> {
    let scale = matrix
        .iter()
        .flatten()
        .fold(0.0f64, |scale, value| scale.max(value.abs()));
    if !scale.is_finite() || scale == 0.0 {
        return Err(KalmanError::SingularInnovation);
    }
    let mut a = *matrix;
    let mut inverse = identity::<N>();
    for column in 0..N {
        let pivot = (column..N)
            .max_by(|&i, &j| a[i][column].abs().total_cmp(&a[j][column].abs()))
            .unwrap_or(column);
        if a[pivot][column].abs() <= scale * 1e-12 {
            return Err(KalmanError::SingularInnovation);
        }
        a.swap(column, pivot);
        inverse.swap(column, pivot);
        let divisor = a[column][column];
        for k in 0..N {
            a[column][k] /= divisor;
            inverse[column][k] /= divisor;
        }
        for row in 0..N {
            if row == column {
                continue;
            }
            let factor = a[row][column];
            if factor == 0.0 {
                continue;
            }
            for k in 0..N {
                a[row][k] -= factor * a[column][k];
                inverse[row][k] -= factor * inverse[column][k];
            }
        }
    }
    Ok(inverse)
}
