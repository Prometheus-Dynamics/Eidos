//! The observations and constraints a [`crate::FactorGraph`] is built from.
//!
//! These are the handoff of `docs/scope.md`: whatever produced them (another
//! camera, an odometry source in the caller, a survey, a person), Eidos only
//! sees geometry with an uncertainty and the time it applies to.
//!
//! - [`RelativePoseConstraint`]: the rig's motion between two times.
//! - [`PosePrior`]: the rig's pose in the reference frame at one time.
//! - [`LandmarkPrior`]: a landmark's position in the reference frame.
//! - [`PixelObservation`]: where one camera of the rig saw a landmark.
//!
//! Each carries an *information matrix*, the inverse of its covariance
//! ([`information_from_covariance`] converts). Pose uncertainties are over
//! the SE(3) tangent `[rho, phi]` (translation, then rotation) of a right
//! perturbation: the measured pose `Z` is uncertain as `Z exp(d)` with
//! `d ~ N(0, covariance)`, so the translation part is in the measured
//! pose's own frame.

use crate::linalg::small::{cholesky_lower, inverse_from_cholesky};
use eidos_calibration::{PixelCoordinate, Point3, Se3Transform, Sim3Transform};
#[allow(unused_imports)]
use eidos_core::prelude::*;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A time on the caller's clock, in nanoseconds. Eidos only stores and
/// returns stamps; the capture layer decides what clock they come from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Timestamp(pub i64);

impl Timestamp {
    pub const fn from_nanos(nanos: i64) -> Self {
        Self(nanos)
    }

    pub const fn nanos(self) -> i64 {
        self.0
    }

    /// Seconds as a float (for logging and plots; stamps stay integers).
    pub fn seconds(self) -> f64 {
        self.0 as f64 * 1e-9
    }
}

/// The motion of the rig between two times: its pose at `to_time` in its
/// own frame at `from_time` (`from_T_to`), with the information of that
/// measurement over `[rho, phi]` (see the module docs).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RelativePoseConstraint {
    pub from_time: Timestamp,
    pub to_time: Timestamp,
    pub measurement: Se3Transform,
    pub information: [[f64; 6]; 6],
}

impl RelativePoseConstraint {
    pub fn new(
        from_time: Timestamp,
        to_time: Timestamp,
        measurement: Se3Transform,
        information: [[f64; 6]; 6],
    ) -> Self {
        Self {
            from_time,
            to_time,
            measurement,
            information,
        }
    }

    /// With independent translation and rotation standard deviations (metres
    /// and radians, per axis).
    pub fn isotropic(
        from_time: Timestamp,
        to_time: Timestamp,
        measurement: Se3Transform,
        translation_sigma: f64,
        rotation_sigma: f64,
    ) -> Self {
        Self::new(
            from_time,
            to_time,
            measurement,
            pose_information(translation_sigma, rotation_sigma),
        )
    }

    /// With a covariance in place of the information; `None` when the
    /// covariance is not symmetric positive definite.
    pub fn from_covariance(
        from_time: Timestamp,
        to_time: Timestamp,
        measurement: Se3Transform,
        covariance: [[f64; 6]; 6],
    ) -> Option<Self> {
        Some(Self::new(
            from_time,
            to_time,
            measurement,
            information_from_covariance(covariance)?,
        ))
    }
}

/// The rig's pose in the reference frame at one time (`reference_T_body`),
/// with the information of that measurement over `[rho, phi]`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PosePrior {
    pub time: Timestamp,
    pub pose: Se3Transform,
    pub information: [[f64; 6]; 6],
}

impl PosePrior {
    pub fn new(time: Timestamp, pose: Se3Transform, information: [[f64; 6]; 6]) -> Self {
        Self {
            time,
            pose,
            information,
        }
    }

    /// With independent translation and rotation standard deviations.
    pub fn isotropic(
        time: Timestamp,
        pose: Se3Transform,
        translation_sigma: f64,
        rotation_sigma: f64,
    ) -> Self {
        Self::new(
            time,
            pose,
            pose_information(translation_sigma, rotation_sigma),
        )
    }

    /// With a covariance; `None` when it is not positive definite.
    pub fn from_covariance(
        time: Timestamp,
        pose: Se3Transform,
        covariance: [[f64; 6]; 6],
    ) -> Option<Self> {
        Some(Self::new(
            time,
            pose,
            information_from_covariance(covariance)?,
        ))
    }
}

/// A landmark's position in the reference frame (a surveyed point, a tag
/// corner from a map), with its information.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct LandmarkPrior {
    pub time: Timestamp,
    pub position: Point3,
    pub information: [[f64; 3]; 3],
}

impl LandmarkPrior {
    pub fn new(time: Timestamp, position: Point3, information: [[f64; 3]; 3]) -> Self {
        Self {
            time,
            position,
            information,
        }
    }

    /// With one standard deviation per axis.
    pub fn isotropic(time: Timestamp, position: Point3, sigma: f64) -> Self {
        Self::new(time, position, diagonal_information([sigma; 3]))
    }

    /// With a covariance; `None` when it is not positive definite.
    pub fn from_covariance(
        time: Timestamp,
        position: Point3,
        covariance: [[f64; 3]; 3],
    ) -> Option<Self> {
        Some(Self::new(
            time,
            position,
            information_from_covariance(covariance)?,
        ))
    }
}

/// Where one camera of the rig saw a landmark, in distorted pixels, at the
/// image's timestamp, with the pixel information (`1 / sigma^2` on the
/// diagonal for isotropic pixel noise).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PixelObservation {
    pub time: Timestamp,
    pub pixel: PixelCoordinate,
    pub information: [[f64; 2]; 2],
}

impl PixelObservation {
    pub fn new(time: Timestamp, pixel: PixelCoordinate, information: [[f64; 2]; 2]) -> Self {
        Self {
            time,
            pixel,
            information,
        }
    }

    /// With a pixel standard deviation `sigma` on both axes.
    pub fn isotropic(time: Timestamp, pixel: PixelCoordinate, sigma: f64) -> Self {
        Self::new(time, pixel, diagonal_information([sigma; 2]))
    }
}

/// The information matrix (inverse) of a covariance, or `None` when the
/// covariance is not symmetric positive definite.
pub fn information_from_covariance<const N: usize>(
    covariance: [[f64; N]; N],
) -> Option<[[f64; N]; N]> {
    for i in 0..N {
        for j in 0..i {
            let scale = covariance[i][j]
                .abs()
                .max(covariance[j][i].abs())
                .max(1e-300);
            if (covariance[i][j] - covariance[j][i]).abs() > 1e-9 * scale {
                return None;
            }
        }
    }
    let lower = cholesky_lower(covariance)?;
    Some(inverse_from_cholesky(&lower))
}

/// A diagonal information matrix from per-axis standard deviations.
pub fn diagonal_information<const N: usize>(sigmas: [f64; N]) -> [[f64; N]; N] {
    let mut out = [[0.0; N]; N];
    for (i, sigma) in sigmas.iter().enumerate() {
        out[i][i] = 1.0 / (sigma * sigma);
    }
    out
}

/// The information of a pose with independent translation and rotation
/// standard deviations, over `[rho, phi]`.
pub fn pose_information(translation_sigma: f64, rotation_sigma: f64) -> [[f64; 6]; 6] {
    let t = translation_sigma;
    let r = rotation_sigma;
    diagonal_information([t, t, t, r, r, r])
}

/// A similarity between two nodes of a [`crate::Sim3PoseGraph`]: the
/// second node's similarity in the first node's frame, with the information
/// of that measurement over `[rho, phi, sigma]` (translation, rotation, and
/// the log-scale, see `eidos_calibration::sim3_log`). The residual is the
/// relative similarity's own `(t, phi, ln s)`, so a rigid measurement is
/// one with scale 1 and `sigma` the scale's information.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Sim3Constraint {
    pub measurement: Sim3Transform,
    pub information: [[f64; 7]; 7],
}

impl Sim3Constraint {
    pub fn new(measurement: Sim3Transform, information: [[f64; 7]; 7]) -> Self {
        Self {
            measurement,
            information,
        }
    }

    /// With independent translation, rotation and log-scale standard
    /// deviations (metres and radians, and a dimensionless log-scale).
    pub fn isotropic(
        measurement: Sim3Transform,
        translation_sigma: f64,
        rotation_sigma: f64,
        scale_sigma: f64,
    ) -> Self {
        Self::new(
            measurement,
            sim3_information(translation_sigma, rotation_sigma, scale_sigma),
        )
    }
}

/// A node's similarity in the reference frame, with its information over
/// `[rho, phi, sigma]`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Sim3Prior {
    pub pose: Sim3Transform,
    pub information: [[f64; 7]; 7],
}

impl Sim3Prior {
    pub fn new(pose: Sim3Transform, information: [[f64; 7]; 7]) -> Self {
        Self { pose, information }
    }

    pub fn isotropic(
        pose: Sim3Transform,
        translation_sigma: f64,
        rotation_sigma: f64,
        scale_sigma: f64,
    ) -> Self {
        Self::new(
            pose,
            sim3_information(translation_sigma, rotation_sigma, scale_sigma),
        )
    }
}

/// A diagonal Sim(3) information from translation, rotation and log-scale
/// standard deviations.
pub fn sim3_information(
    translation_sigma: f64,
    rotation_sigma: f64,
    scale_sigma: f64,
) -> [[f64; 7]; 7] {
    let t = translation_sigma;
    let r = rotation_sigma;
    diagonal_information([t, t, t, r, r, r, scale_sigma])
}
