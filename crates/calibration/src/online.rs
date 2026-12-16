//! Online refinement of a camera's intrinsics and lens from tag observations
//! the caller has accumulated while it runs.
//!
//! [`refine_online`] takes keyframes (each with its camera pose in a
//! reference frame and the tag corners seen from it) and the tag size, picks
//! a bounded set of them with [`select_views`] (spread by viewing direction,
//! image position and tag size), and solves the joint problem with
//! [`calibrate_rig`]: the intrinsics, the lens coefficients, every chosen
//! keyframe's pose and every other tag's pose, with the reference tag fixed
//! at the identity (the gauge). The result carries the parameters' 1-sigma
//! uncertainty from the Gauss-Newton covariance at the solution, so a caller
//! can tell a settled calibration from a drifting one.
//!
//! The cost is bounded by the chosen views, not by the frames seen: the
//! rig solve grows linearly with them and the covariance is one dense
//! factorisation of the chosen keyframes' and tags' pose block.

use crate::pnp::square_object_corners;
use crate::rig::{cholesky_factor_dense, cholesky_substitute_dense};
use crate::{
    CalibrationSolveError, CameraCalibration, IntrinsicsSigma, LensModel, PixelCoordinate, Point3,
    Rig, RigCalibrationConfig, RigCalibrationFit, RigCamera, RigFramePose, RigStaticTargetPose,
    RigTarget, RigTargetView, RobustLoss, Se3Transform, TagCorners, calibrate_rig,
    calibrate_rig_warm, project_camera_point_checked, robust_loss_weight, se3_compose,
    se3_identity, se3_inverse, se3_retract, transform_point,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

use alloc::vec;
use alloc::vec::Vec;

/// One keyframe for [`refine_online`]: the frame's number, the camera's pose
/// in the reference frame and the tags it saw.
#[derive(Clone, Debug, PartialEq)]
pub struct OnlineFrame {
    pub frame: usize,
    /// The camera's optical frame in the reference frame.
    pub reference_from_camera: Se3Transform,
    pub tags: Vec<TagCorners>,
}

/// Settings of [`refine_online`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OnlineRefineConfig {
    /// Image size in pixels, for the spread of the chosen keyframes.
    pub image_width: f64,
    pub image_height: f64,
    /// Keyframes the solve uses at most.
    pub max_views: usize,
    /// Loss on each corner's pixel residual.
    pub loss: RobustLoss,
    /// Upper bound on Levenberg-Marquardt iterations.
    pub max_iterations: u32,
    /// Corners still off by more than this after a solve are dropped (and
    /// the solve repeated); 0 keeps every corner.
    pub outlier_threshold_px: f64,
    /// Whether to compute the intrinsics' covariance (a dense factorisation
    /// of the keyframe and tag block; most of the cost of a call).
    pub covariance: bool,
}

impl OnlineRefineConfig {
    /// The defaults for an image of `width` x `height`: 60 keyframes, a Huber
    /// loss of 1.5 px, 50 iterations, outliers beyond 3 px.
    pub fn new(width: f64, height: f64) -> Self {
        Self {
            image_width: width,
            image_height: height,
            max_views: 60,
            loss: RobustLoss::Huber { delta: 1.5 },
            max_iterations: 50,
            outlier_threshold_px: 3.0,
            covariance: false,
        }
    }
}

/// The result of [`refine_online`].
#[derive(Clone, Debug, PartialEq)]
pub struct OnlineRefinement {
    /// The refined calibration (intrinsics and lens; the lens model is the
    /// input's).
    pub calibration: CameraCalibration,
    /// 1-sigma of `fx`, `fy`, `cx`, `cy` (pixels) and of the first four lens
    /// coefficients in the order [`CameraCalibration`] uses them: `k1`, `k2`,
    /// then `p1`, `p2` (pinhole) or `k3`, `k4` (fisheye).
    pub sigma: Option<IntrinsicsSigma>,
    /// The keyframes the solve used, as `(frame, reference_from_camera)`.
    pub poses: Vec<(usize, Se3Transform)>,
    /// Every tag the solve used, as `(id, reference_from_tag)`; the reference
    /// tag is at the identity.
    pub tags: Vec<(u32, Se3Transform)>,
    /// RMS corner error over the kept corners, in pixels.
    pub rms_px: f64,
    /// Tag views in the solve, and the corners dropped as outliers.
    pub views: usize,
    pub rejected: usize,
    pub iterations: u32,
    pub converged: bool,
}

/// What a keyframe looks like for the spread: the viewing direction (the
/// camera's optical axis in the reference frame), the centre of its tags in
/// the image and their mean size, the last two in image fractions.
#[derive(Clone, Copy)]
struct Look {
    dir: [f64; 3],
    centre: [f64; 2],
    size: f64,
}

fn look_of(frame: &OnlineFrame, width: f64, height: f64) -> Option<Look> {
    if frame.tags.is_empty() {
        return None;
    }
    let m = frame.reference_from_camera.rotation.m;
    let dir = [m[0][2], m[1][2], m[2][2]];
    let (mut u, mut v, mut size, mut n) = (0.0, 0.0, 0.0, 0.0);
    for tag in &frame.tags {
        for c in &tag.corners {
            u += c.u;
            v += c.v;
            n += 1.0;
        }
        let d0 = tag.corners[0];
        let d2 = tag.corners[2];
        size += (d0.u - d2.u).hypot(d0.v - d2.v);
    }
    let tags = frame.tags.len() as f64;
    Some(Look {
        dir,
        centre: [u / n / width, v / n / height],
        size: size / tags / width.hypot(height),
    })
}

fn look_distance(a: &Look, b: &Look) -> f64 {
    let d = [
        a.dir[0] - b.dir[0],
        a.dir[1] - b.dir[1],
        a.dir[2] - b.dir[2],
    ];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
        + (a.centre[0] - b.centre[0]).hypot(a.centre[1] - b.centre[1])
        + 2.0 * (a.size - b.size).abs()
}

/// Up to `count` keyframes of `frames` (indices, in frame order), chosen
/// greedily so that each new one is as far as possible from those chosen:
/// the spread of viewing directions, of where the tags sit in the image and
/// of how large they are. Frames without tags are never chosen.
pub fn select_views(frames: &[OnlineFrame], count: usize, width: f64, height: f64) -> Vec<usize> {
    let looks: Vec<Option<Look>> = frames.iter().map(|f| look_of(f, width, height)).collect();
    let Some(first) = (0..frames.len())
        .filter(|&i| looks[i].is_some())
        .max_by_key(|&i| (frames[i].tags.len(), usize::MAX - i))
    else {
        return Vec::new();
    };
    let mut chosen = vec![first];
    let mut nearest = vec![f64::INFINITY; frames.len()];
    let mut taken = vec![false; frames.len()];
    taken[first] = true;
    while chosen.len() < count.min(frames.len()) {
        let last = *chosen.last().expect("one chosen");
        let last_look = looks[last].expect("chosen frames have tags");
        let mut best: Option<(f64, usize)> = None;
        for i in 0..frames.len() {
            let Some(look) = looks[i] else { continue };
            if taken[i] {
                continue;
            }
            nearest[i] = nearest[i].min(look_distance(&look, &last_look));
            if best.is_none_or(|(d, _)| nearest[i] > d) {
                best = Some((nearest[i], i));
            }
        }
        let Some((_, next)) = best else { break };
        taken[next] = true;
        chosen.push(next);
    }
    chosen.sort_unstable();
    chosen
}

/// Layout of the solve's parameters: the four intrinsics, the lens
/// coefficients (five pinhole, four fisheye), then six per keyframe and six
/// per free tag.
struct Layout {
    lens: usize,
    frames: usize,
    tags: usize,
}

impl Layout {
    fn intrinsics(&self) -> usize {
        4 + self.lens
    }

    fn total(&self) -> usize {
        self.intrinsics() + 6 * (self.frames + self.tags)
    }

    fn frame_col(&self, slot: usize) -> usize {
        self.intrinsics() + 6 * slot
    }

    fn tag_col(&self, slot: usize) -> usize {
        self.intrinsics() + 6 * (self.frames + slot)
    }
}

fn lens_count(model: LensModel) -> usize {
    match model {
        LensModel::Pinhole => 5,
        LensModel::Fisheye => 4,
    }
}

/// The calibration with the intrinsics and lens of `p` (the layout of
/// [`Layout`]), the rest taken from `base`.
fn calibration_from(base: &CameraCalibration, p: &[f64]) -> CameraCalibration {
    let mut out = *base;
    out.intrinsics.fx = p[0];
    out.intrinsics.fy = p[1];
    out.intrinsics.cx = p[2];
    out.intrinsics.cy = p[3];
    let d = &mut out.distortion;
    d.k1 = p[4];
    d.k2 = p[5];
    match base.lens_model {
        LensModel::Pinhole => {
            d.p1 = p[6];
            d.p2 = p[7];
            d.k3 = p[8];
        }
        LensModel::Fisheye => {
            d.k3 = p[6];
            d.k4 = p[7];
        }
    }
    out
}

/// The lens coefficients in the order of [`calibration_from`].
fn lens_values(calibration: &CameraCalibration) -> [f64; 5] {
    let d = calibration.distortion;
    match calibration.lens_model {
        LensModel::Pinhole => [d.k1, d.k2, d.p1, d.p2, d.k3],
        LensModel::Fisheye => [d.k1, d.k2, d.k3, d.k4, 0.0],
    }
}

/// One tag view of the solve: the slot of its keyframe, the slot of its tag
/// (`None` for the reference tag, whose pose is `fixed`) and the observed
/// corners.
struct ViewRows {
    frame: usize,
    tag: Option<usize>,
    fixed: Se3Transform,
    corners: [PixelCoordinate; 4],
}

/// The residuals (u, v of each corner, minus the observation) of one view at
/// the given keyframe and tag poses; `None` when a corner is behind the
/// camera.
fn residuals(
    calibration: &CameraCalibration,
    reference_from_camera: &Se3Transform,
    reference_from_tag: &Se3Transform,
    object: &[Point3; 4],
    observed: &[PixelCoordinate; 4],
) -> Option<[f64; 8]> {
    let camera_from_tag = se3_compose(se3_inverse(*reference_from_camera), *reference_from_tag);
    let mut out = [0.0; 8];
    for (j, point) in object.iter().enumerate() {
        let p =
            project_camera_point_checked(transform_point(&camera_from_tag, *point), calibration)?;
        out[2 * j] = p.u - observed[j].u;
        out[2 * j + 1] = p.v - observed[j].v;
    }
    Some(out)
}

/// The previous refinement as the start of a solve over the `chosen` frames
/// and the tags `ids`: keyframes by frame number, tags by id; the rest is
/// initialised by the solve.
fn warm_start(
    previous: &OnlineRefinement,
    chosen: &[usize],
    frames: &[OnlineFrame],
    ids: &[u32],
) -> RigCalibrationFit {
    RigCalibrationFit {
        rig: Rig::new(vec![RigCamera::new(previous.calibration, se3_identity())]),
        target_poses: Vec::new(),
        frame_poses: chosen
            .iter()
            .enumerate()
            .filter_map(|(k, &i)| {
                let frame = frames[i].frame;
                previous
                    .poses
                    .iter()
                    .find(|(f, _)| *f == frame)
                    .map(|(_, pose)| RigFramePose {
                        frame: k,
                        reference_from_rig: *pose,
                    })
            })
            .collect(),
        static_targets: ids
            .iter()
            .enumerate()
            .filter_map(|(t, &id)| {
                previous
                    .tags
                    .iter()
                    .find(|(tag, _)| *tag == id)
                    .map(|(_, pose)| RigStaticTargetPose {
                        target: t,
                        reference_from_target: *pose,
                    })
            })
            .collect(),
        camera_rms: Vec::new(),
        camera_covariance: Vec::new(),
        view_rms: Vec::new(),
        rms: previous.rms_px,
        used_views: previous.views,
        rejected_points: previous.rejected,
        iterations: previous.iterations,
        converged: previous.converged,
    }
}

/// Refines the camera from the tag observations of `frames`. See the module
/// docs.
///
/// `calibration` is the starting point (its intrinsics and lens model);
/// `reference_tag` is fixed at the identity and every other tag is solved
/// for. Fails when the views do not connect to the reference or the
/// covariance is singular.
pub fn refine_online(
    calibration: &CameraCalibration,
    tag_size_m: f64,
    reference_tag: u32,
    frames: &[OnlineFrame],
    config: OnlineRefineConfig,
) -> Result<OnlineRefinement, CalibrationSolveError> {
    solve_online(calibration, tag_size_m, reference_tag, frames, config, None)
}

/// [`refine_online`] started from `previous`, an earlier refinement of the
/// same camera: its intrinsics and lens, its keyframe poses (matched by frame
/// number) and its tag poses (by id) are the starting point, so a few
/// iterations a call keep refining while the keyframes grow. Set
/// `config.max_iterations` to the iterations this call should run.
pub fn refine_online_from(
    calibration: &CameraCalibration,
    tag_size_m: f64,
    reference_tag: u32,
    frames: &[OnlineFrame],
    config: OnlineRefineConfig,
    previous: &OnlineRefinement,
) -> Result<OnlineRefinement, CalibrationSolveError> {
    solve_online(
        calibration,
        tag_size_m,
        reference_tag,
        frames,
        config,
        Some(previous),
    )
}

fn solve_online(
    calibration: &CameraCalibration,
    tag_size_m: f64,
    reference_tag: u32,
    frames: &[OnlineFrame],
    config: OnlineRefineConfig,
    previous: Option<&OnlineRefinement>,
) -> Result<OnlineRefinement, CalibrationSolveError> {
    let chosen = select_views(
        frames,
        config.max_views,
        config.image_width,
        config.image_height,
    );
    let mut ids: Vec<u32> = chosen
        .iter()
        .flat_map(|&i| frames[i].tags.iter().map(|t| t.id))
        .collect();
    ids.sort_unstable();
    ids.dedup();
    let targets: Vec<RigTarget> = ids
        .iter()
        .map(|&id| {
            if id == reference_tag {
                RigTarget::Known(se3_identity())
            } else {
                RigTarget::Static
            }
        })
        .collect();
    let object: [Point3; 4] = square_object_corners(tag_size_m);
    let mut views = Vec::new();
    for (k, &i) in chosen.iter().enumerate() {
        for tag in &frames[i].tags {
            if let Ok(target) = ids.binary_search(&tag.id) {
                views.push(RigTargetView {
                    frame: k,
                    camera: 0,
                    target,
                    object: object.to_vec(),
                    image: tag.corners.to_vec(),
                });
            }
        }
    }
    let rig_config = RigCalibrationConfig {
        reference_camera: 0,
        reference_camera_from_rig: se3_identity(),
        refine_intrinsics: true,
        loss: config.loss,
        max_iterations: config.max_iterations,
        min_points_per_view: 4,
        outlier_threshold_px: config.outlier_threshold_px,
        ..RigCalibrationConfig::default()
    };
    let fit = match previous {
        Some(previous) => {
            let start = warm_start(previous, &chosen, frames, &ids);
            calibrate_rig_warm(&[*calibration], &targets, &views, rig_config, &start)?
        }
        None => calibrate_rig(&[*calibration], &targets, &views, rig_config)?,
    };
    let fitted = fit.rig.cameras[0].calibration;

    // The solved keyframe poses by chosen index, and the tags' by id index.
    let mut frame_pose: Vec<Option<Se3Transform>> = vec![None; chosen.len()];
    for pose in &fit.frame_poses {
        frame_pose[pose.frame] = Some(pose.reference_from_rig);
    }
    let mut tag_pose: Vec<Option<Se3Transform>> = vec![None; ids.len()];
    for target in &fit.static_targets {
        tag_pose[target.target] = Some(target.reference_from_target);
    }
    // Parameter slots: keyframes and tags that the solve placed, in order.
    let mut frame_slot: Vec<Option<usize>> = vec![None; chosen.len()];
    let mut frame_base: Vec<Se3Transform> = Vec::new();
    for (k, pose) in frame_pose.iter().enumerate() {
        if let Some(pose) = pose {
            frame_slot[k] = Some(frame_base.len());
            frame_base.push(*pose);
        }
    }
    let mut tag_slot: Vec<Option<usize>> = vec![None; ids.len()];
    let mut tag_base: Vec<Se3Transform> = Vec::new();
    for (t, &id) in ids.iter().enumerate() {
        if id != reference_tag
            && let Some(pose) = tag_pose[t]
        {
            tag_slot[t] = Some(tag_base.len());
            tag_base.push(pose);
        }
    }
    let layout = Layout {
        lens: lens_count(calibration.lens_model),
        frames: frame_base.len(),
        tags: tag_base.len(),
    };

    // The rows of the covariance: every view whose keyframe and tag the
    // solve placed (the reference tag is fixed).
    let mut rows: Vec<ViewRows> = Vec::new();
    for view in &views {
        let Some(frame) = frame_slot[view.frame] else {
            continue;
        };
        let (tag, fixed) = if ids[view.target] == reference_tag {
            (None, se3_identity())
        } else if let Some(slot) = tag_slot[view.target] {
            (Some(slot), se3_identity())
        } else {
            continue;
        };
        let mut corners = [PixelCoordinate { u: 0.0, v: 0.0 }; 4];
        corners.copy_from_slice(&view.image[..4]);
        rows.push(ViewRows {
            frame,
            tag,
            fixed,
            corners,
        });
    }
    let frame_rows: Vec<Vec<usize>> = (0..layout.frames)
        .map(|slot| (0..rows.len()).filter(|&n| rows[n].frame == slot).collect())
        .collect();
    let tag_rows: Vec<Vec<usize>> = (0..layout.tags)
        .map(|slot| {
            (0..rows.len())
                .filter(|&n| rows[n].tag == Some(slot))
                .collect()
        })
        .collect();

    // The intrinsics' 1-sigma from the Gauss-Newton covariance (optional: a
    // dense factorisation of the keyframe and tag block).
    let sigma = if !config.covariance {
        None
    } else {
        // The parameters at the solution.
        let total = layout.total();
        let mut params = vec![0.0; total];
        let fitted_i = fitted.intrinsics;
        params[0] = fitted_i.fx;
        params[1] = fitted_i.fy;
        params[2] = fitted_i.cx;
        params[3] = fitted_i.cy;
        params[4..4 + layout.lens].copy_from_slice(&lens_values(&fitted)[..layout.lens]);
        let cal = calibration_from(&fitted, &params);

        // Residual of row n at the given keyframe and tag poses.
        let residual_of =
            |n: usize, cal: &CameraCalibration, frame: &Se3Transform, tag: &Se3Transform| {
                residuals(cal, frame, tag, &object, &rows[n].corners)
            };
        let tag_of = |n: usize| match rows[n].tag {
            Some(slot) => tag_base[slot],
            None => rows[n].fixed,
        };
        let mut base_residual: Vec<[f64; 8]> = Vec::with_capacity(rows.len());
        for n in 0..rows.len() {
            let r =
                residual_of(n, &cal, &frame_base[rows[n].frame], &tag_of(n)).unwrap_or([0.0; 8]);
            base_residual.push(r);
        }

        // Jacobian rows: eight per view, one column per parameter.
        let mut jac = vec![0.0; rows.len() * 8 * total];
        let mut central =
            |n: usize, col: usize, plus: Option<[f64; 8]>, minus: Option<[f64; 8]>, h: f64| {
                if let (Some(p), Some(m)) = (plus, minus) {
                    for q in 0..8 {
                        jac[(8 * n + q) * total + col] = (p[q] - m[q]) / (2.0 * h);
                    }
                }
            };
        let pixel_step = 1e-3;
        let pose_step = 1e-6;
        for j in 0..layout.intrinsics() {
            let step = if j < 4 { pixel_step } else { 1e-6 };
            let mut plus = params.clone();
            let mut minus = params.clone();
            plus[j] += step;
            minus[j] -= step;
            let (cp, cm) = (
                calibration_from(&fitted, &plus),
                calibration_from(&fitted, &minus),
            );
            for n in 0..rows.len() {
                let tag = tag_of(n);
                let frame = frame_base[rows[n].frame];
                central(
                    n,
                    j,
                    residual_of(n, &cp, &frame, &tag),
                    residual_of(n, &cm, &frame, &tag),
                    step,
                );
            }
        }
        for (slot, rows_k) in frame_rows.iter().enumerate() {
            for c in 0..6 {
                let mut d = [0.0; 6];
                d[c] = pose_step;
                let plus = se3_retract(frame_base[slot], d);
                d[c] = -pose_step;
                let minus = se3_retract(frame_base[slot], d);
                for &n in rows_k {
                    let tag = tag_of(n);
                    let col = layout.frame_col(slot) + c;
                    central(
                        n,
                        col,
                        residual_of(n, &cal, &plus, &tag),
                        residual_of(n, &cal, &minus, &tag),
                        pose_step,
                    );
                }
            }
        }
        for (slot, rows_t) in tag_rows.iter().enumerate() {
            for c in 0..6 {
                let mut d = [0.0; 6];
                d[c] = pose_step;
                let plus = se3_retract(tag_base[slot], d);
                d[c] = -pose_step;
                let minus = se3_retract(tag_base[slot], d);
                for &n in rows_t {
                    let frame = frame_base[rows[n].frame];
                    let col = layout.tag_col(slot) + c;
                    central(
                        n,
                        col,
                        residual_of(n, &cal, &frame, &plus),
                        residual_of(n, &cal, &frame, &minus),
                        pose_step,
                    );
                }
            }
        }

        // Normal matrix with the robust weight of each corner, the residual
        // variance and the factorisation.
        let mut normal = vec![0.0; total * total];
        let mut sum_sq = 0.0;
        let mut count = 0usize;
        for n in 0..rows.len() {
            for c in 0..4 {
                let (eu, ev) = (base_residual[n][2 * c], base_residual[n][2 * c + 1]);
                let w = robust_loss_weight(eu.hypot(ev), config.loss);
                sum_sq += w * (eu * eu + ev * ev);
                count += 2;
                for q in [2 * c, 2 * c + 1] {
                    let line = &jac[(8 * n + q) * total..(8 * n + q + 1) * total];
                    for a in 0..total {
                        if line[a] == 0.0 {
                            continue;
                        }
                        let wa = w * line[a];
                        for b in 0..total {
                            normal[a * total + b] += wa * line[b];
                        }
                    }
                }
            }
        }
        let dof = count.saturating_sub(total).max(1) as f64;
        let s2 = sum_sq / dof;
        let mut factor = normal.clone();
        if !cholesky_factor_dense(&mut factor, total) {
            // A lens term the views barely pin: a small ridge on the diagonal.
            let scale = (0..total).map(|i| normal[i * total + i]).sum::<f64>() / total as f64;
            factor = normal;
            for i in 0..total {
                factor[i * total + i] += 1e-9 * scale;
            }
            if !cholesky_factor_dense(&mut factor, total) {
                return Err(CalibrationSolveError::DegenerateGeometry);
            }
        }
        // Only the intrinsics' variances: the first rows of the inverse.
        let mut var = vec![0.0; layout.intrinsics()];
        for (i, slot) in var.iter_mut().enumerate() {
            let mut e = vec![0.0; total];
            e[i] = 1.0;
            if !cholesky_substitute_dense(&factor, total, &mut e) {
                return Err(CalibrationSolveError::DegenerateGeometry);
            }
            *slot = (s2 * e[i]).max(0.0).sqrt();
        }
        Some(IntrinsicsSigma {
            fx: var[0],
            fy: var[1],
            cx: var[2],
            cy: var[3],
            // k1 to k4 (the fisheye model's coefficients); k5, k6, p1, p2 are
            // not solved here, so they carry no uncertainty.
            distortion: [var[4], var[5], var[6], var[7], 0.0, 0.0, 0.0, 0.0],
            covariance: None,
        })
    };

    let poses = chosen
        .iter()
        .zip(&frame_pose)
        .filter_map(|(&i, pose)| pose.map(|p| (frames[i].frame, p)))
        .collect();
    let mut tags: Vec<(u32, Se3Transform)> = ids
        .iter()
        .zip(&tag_pose)
        .filter_map(|(&id, pose)| {
            if id == reference_tag {
                Some((id, se3_identity()))
            } else {
                pose.map(|p| (id, p))
            }
        })
        .collect();
    tags.sort_by_key(|t| t.0);
    Ok(OnlineRefinement {
        calibration: fitted,
        sigma,
        poses,
        tags,
        rms_px: fit.rms,
        views: fit.used_views,
        rejected: fit.rejected_points,
        iterations: fit.iterations,
        converged: fit.converged,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CameraIntrinsics, DistortionCoefficients, RotationMatrix3, Translation3};

    const W: f64 = 1280.0;
    const H: f64 = 800.0;
    const SIDE: f64 = 0.1651;

    fn truth() -> CameraCalibration {
        CameraCalibration {
            intrinsics: CameraIntrinsics::new(570.0, 567.0, 617.0, 356.0),
            distortion: DistortionCoefficients {
                k1: -0.1,
                k2: 0.02,
                p1: 0.001,
                p2: -0.001,
                ..DistortionCoefficients::default()
            },
            undistort_iters: 0,
            lens_model: LensModel::Pinhole,
        }
    }

    /// Start point: focal lengths 2% high, principal point 36 px and 20 px
    /// off, no lens model.
    fn start() -> CameraCalibration {
        let mut c = truth();
        c.intrinsics =
            CameraIntrinsics::new(570.0 * 1.02, 567.0 * 1.02, 617.0 + 36.0, 356.0 - 20.0);
        c.distortion = DistortionCoefficients::default();
        c
    }

    fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    }

    fn unit(a: [f64; 3]) -> [f64; 3] {
        let n = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
        [a[0] / n, a[1] / n, a[2] / n]
    }

    /// The reference-from-camera pose looking from `eye` at `target`.
    fn look_at(eye: [f64; 3], target: [f64; 3]) -> Se3Transform {
        let f = unit([target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]]);
        let r = unit(cross(f, [0.0, 1.0, 0.0]));
        let d = cross(f, r);
        Se3Transform {
            rotation: RotationMatrix3 {
                m: [[r[0], d[0], f[0]], [r[1], d[1], f[1]], [r[2], d[2], f[2]]],
            },
            translation: Translation3 {
                x: eye[0],
                y: eye[1],
                z: eye[2],
            },
        }
    }

    struct Lcg(u64);

    impl Lcg {
        fn uniform(&mut self) -> f64 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }
    }

    /// A tag grid on the floor plane (ids 0..16, tag 0 at the origin) seen
    /// from `views` cameras on a ring, with `noise` px of corner noise.
    fn scene(views: usize, noise: f64) -> Vec<OnlineFrame> {
        let cal = truth();
        let object = square_object_corners(SIDE);
        let tags: Vec<(u32, Se3Transform)> = (0..16u32)
            .map(|id| {
                let (gx, gy) = ((id % 4) as f64 * 0.6 - 0.9, (id / 4) as f64 * 0.6 - 0.9);
                let t = Se3Transform {
                    rotation: se3_identity().rotation,
                    translation: Translation3 {
                        x: gx,
                        y: gy,
                        z: 0.0,
                    },
                };
                (id, t)
            })
            .collect();
        let mut rng = Lcg(7);
        let mut frames = Vec::new();
        for k in 0..views {
            let theta = k as f64 * 2.399;
            let radius = 1.8 + 0.8 * rng.uniform();
            let eye = [
                radius * theta.cos(),
                radius * theta.sin(),
                1.4 + 1.2 * rng.uniform(),
            ];
            let target = [
                0.6 * (rng.uniform() - 0.5),
                0.6 * (rng.uniform() - 0.5),
                0.0,
            ];
            let pose = look_at(eye, target);
            let cam_from_ref = se3_inverse(pose);
            let mut seen = Vec::new();
            for (id, tag_pose) in &tags {
                let mut corners = [PixelCoordinate { u: 0.0, v: 0.0 }; 4];
                let mut inside = true;
                for (c, p) in object.iter().enumerate() {
                    let world = transform_point(tag_pose, *p);
                    let Some(mut px) =
                        project_camera_point_checked(transform_point(&cam_from_ref, world), &cal)
                    else {
                        inside = false;
                        break;
                    };
                    px.u += noise * (2.0 * rng.uniform() - 1.0);
                    px.v += noise * (2.0 * rng.uniform() - 1.0);
                    if px.u < 0.0 || px.v < 0.0 || px.u >= W || px.v >= H {
                        inside = false;
                    }
                    corners[c] = px;
                }
                if inside {
                    seen.push(TagCorners { id: *id, corners });
                }
            }
            frames.push(OnlineFrame {
                frame: k,
                reference_from_camera: pose,
                tags: seen,
            });
        }
        frames
    }

    #[test]
    fn selection_spreads_views() {
        let frames = scene(120, 0.0);
        let chosen = select_views(&frames, 30, W, H);
        assert_eq!(chosen.len(), 30);
        assert!(chosen.windows(2).all(|w| w[0] < w[1]));
        assert!(chosen.iter().all(|&i| !frames[i].tags.is_empty()));
    }

    #[test]
    #[allow(clippy::print_stderr)]
    fn converges_from_a_self_calibration_error() {
        let frames = scene(120, 0.2);
        let truth = truth();
        let mut config = OnlineRefineConfig::new(W, H);
        config.covariance = true;
        let mut last = None;
        for n in [10usize, 30, 60, 120] {
            config.max_views = n;
            let tick = std::time::Instant::now();
            let fit = refine_online(&start(), SIDE, 0, &frames, config).expect("refines");
            let ms = tick.elapsed().as_secs_f64() * 1e3;
            let k = fit.calibration.intrinsics;
            let cx_err = (k.cx - truth.intrinsics.cx).abs();
            let fx_err = (k.fx - truth.intrinsics.fx).abs() / truth.intrinsics.fx;
            eprintln!(
                "views {n:3}: cx {:.2} px off, fx {:.2}% off, cy {:.2} px off, rms {:.3} px, sigma cx {:.2} px, iterations {}, {ms:.1} ms",
                cx_err,
                100.0 * fx_err,
                (k.cy - truth.intrinsics.cy).abs(),
                fit.rms_px,
                fit.sigma.map_or(f64::NAN, |g| g.cx),
                fit.iterations
            );
            last = Some(fit);
        }
        let fit = last.expect("ran");
        let k = fit.calibration.intrinsics;
        assert!((k.cx - truth.intrinsics.cx).abs() < 1.0, "cx {}", k.cx);
        assert!((k.cy - truth.intrinsics.cy).abs() < 1.0, "cy {}", k.cy);
        assert!((k.fx - truth.intrinsics.fx).abs() < 2.0, "fx {}", k.fx);
        let sigma = fit.sigma.expect("covariance requested");
        assert!(sigma.cx.is_finite() && sigma.cx > 0.0);
        assert!(fit.tags.iter().any(|t| t.0 == 0));
    }

    #[test]
    #[allow(clippy::print_stderr)]
    fn a_warm_refinement_keeps_refining_a_few_iterations_a_call() {
        let frames = scene(120, 0.2);
        let truth = truth();
        let mut config = OnlineRefineConfig::new(W, H);
        config.max_views = 60;
        config.max_iterations = 50;
        let tick = std::time::Instant::now();
        let cold = refine_online(&start(), SIDE, 0, &frames, config).expect("cold");
        let cold_ms = tick.elapsed().as_secs_f64() * 1e3;
        // Two iterations a call, each warm from the last.
        config.max_iterations = 2;
        let mut fit = refine_online(&start(), SIDE, 0, &frames, config).expect("first");
        let tick = std::time::Instant::now();
        let mut warm_ms = 0.0;
        for call in 0..8 {
            fit = refine_online_from(&start(), SIDE, 0, &frames, config, &fit).expect("warm");
            let k = fit.calibration.intrinsics;
            eprintln!(
                "warm call {call}: cx {:.3} px off, fx {:.4} px off, rms {:.4} px",
                (k.cx - truth.intrinsics.cx).abs(),
                (k.fx - truth.intrinsics.fx).abs(),
                fit.rms_px
            );
        }
        warm_ms += tick.elapsed().as_secs_f64() * 1e3;
        let k = fit.calibration.intrinsics;
        let c = cold.calibration.intrinsics;
        eprintln!(
            "cold 50 iterations {cold_ms:.1} ms; warm 8 calls of 2 iterations {:.1} ms ({:.1} ms a call)",
            warm_ms,
            warm_ms / 8.0
        );
        assert!((k.cx - c.cx).abs() < 0.5, "cx {} vs cold {}", k.cx, c.cx);
        assert!((k.fx - c.fx).abs() < 1.0, "fx {} vs cold {}", k.fx, c.fx);
        assert!((k.cx - truth.intrinsics.cx).abs() < 1.0);
    }
}
