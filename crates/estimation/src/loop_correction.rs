//! Loop correction of a keyframe chain: the common use of
//! [`Sim3PoseGraph`], as one call.
//!
//! The mapper hands over the keyframe poses as they are (SE(3), with the
//! scale drift folded into their translations), the relative similarity of
//! each consecutive pair as it measured it (`chain`; [`chain_from_keyframes`]
//! gives the rigid version, scale 1), a noise model for the chain, and the
//! loop closures it found. Each loop is a [`LoopConstraint`], a measured
//! similarity or a rigid one (scale known). The first keyframe is held
//! fixed, scale included. The result is each keyframe's corrected pose and
//! scale.
//!
//! The chain's scale noise is what lets a loop spread its scale error back
//! along the chain: a loop whose scale says the far keyframe is off by a
//! factor is absorbed by small per-step scale changes, each within the
//! chain's `scale_sigma`. ORB-SLAM's essential graph works this way, with
//! Sim(3) chain edges.
//!
//! Corrected keyframe `k` is the pose `poses[k]` with scale `scales[k]`: a
//! point `p` given in keyframe `k`'s frame moves to
//! `poses[k] (scales[k] p)`, [`LoopCorrection::moved_point`]. A rigid loop
//! (scale known) with a consistent chain gives unit scales and reduces to
//! the SE(3) pose graph's answer on exact data.

use crate::constraints::{Sim3Constraint, sim3_information};
use crate::sim3_graph::{Sim3Config, Sim3Error, Sim3NodeId, Sim3PoseGraph, Sim3Report};
use eidos_calibration::{
    Matrix7, RobustLoss, Se3Transform, Sim3Transform, Vector3, se3_act, se3_compose, se3_inverse,
    sim3_from_se3,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

/// Noise on each consecutive keyframe pair's relative similarity: metres
/// and radians for translation and rotation, and a dimensionless log-scale.
/// A scale sigma of a few percent lets a loop move the scale along the chain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChainNoise {
    pub translation_sigma: f64,
    pub rotation_sigma: f64,
    pub scale_sigma: f64,
}

/// A loop closure between keyframes `from` and `to` (indices into the
/// keyframe slice): `measurement` is `to` in `from`'s frame as a similarity,
/// with its information over `[rho, phi, sigma]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LoopConstraint {
    pub from: usize,
    pub to: usize,
    pub measurement: Sim3Transform,
    pub information: Matrix7,
    pub loss: RobustLoss,
}

impl LoopConstraint {
    /// A loop with a measured scale (monocular: the scale is free).
    pub fn sim3(
        from: usize,
        to: usize,
        measurement: Sim3Transform,
        translation_sigma: f64,
        rotation_sigma: f64,
        scale_sigma: f64,
        loss: RobustLoss,
    ) -> Self {
        Self {
            from,
            to,
            measurement,
            information: sim3_information(translation_sigma, rotation_sigma, scale_sigma),
            loss,
        }
    }

    /// A rigid loop: `to` in `from`'s frame at scale 1 (scale known in the
    /// keyframes' units). A small `scale_sigma` holds the scale there.
    pub fn se3(
        from: usize,
        to: usize,
        measurement: Se3Transform,
        translation_sigma: f64,
        rotation_sigma: f64,
        scale_sigma: f64,
        loss: RobustLoss,
    ) -> Self {
        Self::sim3(
            from,
            to,
            sim3_from_se3(measurement),
            translation_sigma,
            rotation_sigma,
            scale_sigma,
            loss,
        )
    }
}

/// The corrected keyframes.
#[derive(Clone, Debug, PartialEq)]
pub struct LoopCorrection {
    /// Each keyframe's corrected rotation and translation (SE(3)).
    pub poses: Vec<Se3Transform>,
    /// Each keyframe's corrected scale, applied to its frame's points.
    pub scales: Vec<f64>,
    pub report: Sim3Report,
}

impl LoopCorrection {
    /// Where a point given in keyframe `keyframe`'s frame, before the
    /// correction, is after it: `poses[k] (scales[k] p)`. `None` when the
    /// keyframe is out of range.
    pub fn moved_point(&self, keyframe: usize, point: Vector3) -> Option<Vector3> {
        let pose = *self.poses.get(keyframe)?;
        let scale = self.scales[keyframe];
        Some(se3_act(
            &pose,
            [scale * point[0], scale * point[1], scale * point[2]],
        ))
    }
}

/// The relative similarities between consecutive keyframes, from their SE(3)
/// poses: each with scale 1. The rigid chain, for [`correct_loops`] when the
/// mapper has no scale of its own for the steps.
pub fn chain_from_keyframes(keyframes: &[Se3Transform]) -> Vec<Sim3Transform> {
    keyframes
        .windows(2)
        .map(|pair| sim3_from_se3(se3_compose(se3_inverse(pair[0]), pair[1])))
        .collect()
}

/// Corrects a keyframe chain at once (see the module docs).
///
/// `keyframes` are the poses to correct, as the mapper has them. `chain` is
/// the relative similarity of each consecutive pair (`keyframes.len() - 1`
/// steps, `chain[k]` takes keyframe `k` to `k + 1`) with the scale the
/// mapper measured; [`chain_from_keyframes`] gives the rigid chain. An empty
/// `keyframes` gives an empty correction; a loop index out of range or a
/// chain of the wrong length is an error.
pub fn correct_loops(
    keyframes: &[Se3Transform],
    chain: &[Sim3Transform],
    chain_noise: ChainNoise,
    loops: &[LoopConstraint],
    config: &Sim3Config,
) -> Result<LoopCorrection, Sim3Error> {
    let expected = keyframes.len().saturating_sub(1);
    if chain.len() != expected {
        return Err(Sim3Error::ChainLength {
            expected,
            found: chain.len(),
        });
    }
    let mut graph = Sim3PoseGraph::new();
    for pose in keyframes {
        graph.add_node(sim3_from_se3(*pose));
    }
    if keyframes.is_empty() {
        return Ok(LoopCorrection {
            poses: Vec::new(),
            scales: Vec::new(),
            report: graph.optimize(config),
        });
    }
    graph.set_fixed(Sim3NodeId(0), true)?;
    for (k, step) in chain.iter().enumerate() {
        let constraint = Sim3Constraint::isotropic(
            *step,
            chain_noise.translation_sigma,
            chain_noise.rotation_sigma,
            chain_noise.scale_sigma,
        );
        graph.add_constraint(Sim3NodeId(k), Sim3NodeId(k + 1), constraint, RobustLoss::L2)?;
    }
    for constraint in loops {
        graph.add_constraint(
            Sim3NodeId(constraint.from),
            Sim3NodeId(constraint.to),
            Sim3Constraint::new(constraint.measurement, constraint.information),
            constraint.loss,
        )?;
    }
    let report = graph.optimize(config);
    let mut poses = Vec::with_capacity(keyframes.len());
    let mut scales = Vec::with_capacity(keyframes.len());
    for node in graph.nodes() {
        poses.push(Se3Transform {
            rotation: node.rotation,
            translation: node.translation,
        });
        scales.push(node.scale);
    }
    Ok(LoopCorrection {
        poses,
        scales,
        report,
    })
}
