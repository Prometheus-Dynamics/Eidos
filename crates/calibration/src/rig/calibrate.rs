//! Rig extrinsic calibration from synchronised views of rigid targets.
//!
//! A *target* is any rigid set of known points: a chessboard or ChArUco
//! board ([`RigTargetView::from_calibration_view`], the detectors'
//! [`CalibrationView`] output), or the corners of tags with known poses in
//! a reference frame ([`RigTargetView::from_tags`], whose target frame is
//! that reference frame). A *frame* is one synchronised capture. Each target
//! is one of three kinds ([`RigTarget`]):
//!
//! - **moving** (a board carried around): an unknown pose relative to the
//!   rig in every frame it is seen;
//! - **static** (a board fixed in the scene): one unknown pose in the
//!   reference frame for all frames, and the rig has a pose per frame;
//! - **known** (a tag map with surveyed poses): a static target whose pose
//!   in the reference frame is given and stays fixed.
//!
//! [`calibrate_rig`] solves every camera's `camera_from_rig` together with
//! those poses, minimising the pixel residual of every point in every view
//! through each camera's lens model (robust loss per point), optionally
//! refining each camera's intrinsics and lens coefficients too. Cameras need
//! not overlap: a moving target ties cameras that see it in the same frame,
//! and a static or known target ties cameras that see it in different
//! frames through the rig's motion, as long as the views connect every
//! camera to the reference camera.
//!
//! Gauge: the reference camera's `camera_from_rig` stays at
//! [`RigCalibrationConfig::reference_camera_from_rig`] (the identity by
//! default, so the rig frame is that camera's optical frame). The reference
//! frame is the known targets' frame, or, without one, the frame of the
//! lowest-numbered static target seen.
//!
//! Initialisation: each view's target pose in its camera (homography for a
//! planar target, DLT otherwise, refined by Levenberg-Marquardt), then a
//! breadth-first walk from the fixed poses over the views, taking for each
//! unknown pose the candidate that best explains every view it can be
//! checked against. The joint problem is then solved by Levenberg-Marquardt
//! over a left-step increment of every pose (and the intrinsics), from
//! per-point residual blocks with analytic pose Jacobians. Each view's chain
//! holds at most one per-frame pose (a frame's or a moving target's), so
//! those are eliminated block by block (Schur complement) and only the
//! cameras, static targets and intrinsics are factored densely: the cost
//! grows linearly with the frames.

#[cfg(test)]
use super::cholesky_solve_dense;
use super::{Rig, RigCamera, left_step, orthonormalize, pose::rho, solve_hand_eye};
use super::{cholesky_factor_dense, cholesky_substitute_dense};
use crate::camera::bundle::{distortion_from, dlt_homography, initial_pose, smallest_eigenvector};
use crate::{
    CalibrationSolveError, CalibrationView, CameraCalibration, KnownTagPoses, LensModel,
    PixelCoordinate, PnpRefineConfig, Point3, RobustLoss, Se3Transform, TagCorners, Translation3,
    distort_norm, project_camera_point_checked, project_camera_point_with_jacobian, refine_pose_lm,
    robust_loss_weight, rodrigues_to_matrix, se3_compose, se3_identity, se3_inverse,
    transform_point, unproject_pixel,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;

use alloc::vec::Vec;

/// One camera's view of one target in one synchronised frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RigTargetView {
    /// Index of the synchronised capture (all cameras' images taken at one
    /// time share it).
    pub frame: usize,
    /// Index of the camera in the rig.
    pub camera: usize,
    /// Index of the target (into the `targets` of [`calibrate_rig`]).
    pub target: usize,
    /// The target's points, in the target frame.
    pub object: Vec<Point3>,
    /// The pixels they were seen at, in the distorted image, parallel to
    /// `object`.
    pub image: Vec<PixelCoordinate>,
}

impl RigTargetView {
    /// A planar board view (the chessboard and ChArUco detectors' output):
    /// the board's `(x, y)` with `z = 0`.
    pub fn from_calibration_view(
        frame: usize,
        camera: usize,
        target: usize,
        view: &CalibrationView,
    ) -> Self {
        Self {
            frame,
            camera,
            target,
            object: view
                .points
                .iter()
                .map(|pair| Point3 {
                    x: pair.object.x,
                    y: pair.object.y,
                    z: 0.0,
                })
                .collect(),
            image: view
                .points
                .iter()
                .map(|pair| PixelCoordinate {
                    u: pair.image.x,
                    v: pair.image.y,
                })
                .collect(),
        }
    }

    /// The corners of the tags of `map` a camera sees, in the map's
    /// reference frame (pair the target with [`RigTarget::Known`] at the
    /// identity). Tags not in the map are skipped.
    pub fn from_tags(
        frame: usize,
        camera: usize,
        target: usize,
        map: &KnownTagPoses,
        tags: &[TagCorners],
    ) -> Self {
        let mut view = Self {
            frame,
            camera,
            target,
            ..Self::default()
        };
        for seen in tags {
            if let Some(tag) = map.tag(seen.id) {
                view.object.extend_from_slice(&tag.reference_corners());
                view.image.extend_from_slice(&seen.corners);
            }
        }
        view
    }
}

/// How a target moves (see the module docs).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum RigTarget {
    /// An unknown pose relative to the rig in every frame.
    #[default]
    Moving,
    /// Fixed in the scene at an unknown pose.
    Static,
    /// Fixed in the scene at this `reference_from_target`.
    Known(Se3Transform),
}

/// Settings of [`calibrate_rig`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigCalibrationConfig {
    /// The camera that fixes the rig frame.
    pub reference_camera: usize,
    /// The reference camera's fixed `camera_from_rig`.
    pub reference_camera_from_rig: Se3Transform,
    /// Refine each camera's `fx`, `fy`, `cx`, `cy` and lens coefficients
    /// (pinhole `k1`, `k2`, `p1`, `p2`, `k3`; fisheye `k1` to `k4`) with the
    /// poses; otherwise they stay as given.
    pub refine_intrinsics: bool,
    /// Loss on each point's pixel residual.
    pub loss: RobustLoss,
    /// Upper bound on Levenberg-Marquardt iterations.
    pub max_iterations: u32,
    /// Views with fewer points are ignored.
    pub min_points_per_view: usize,
    /// After a solve, points still off by more than this, in pixels, are
    /// dropped and the problem solved again (until none is dropped, at most
    /// three times); 0 keeps every point.
    pub outlier_threshold_px: f64,
    /// Relative cost-improvement and step-norm stopping tolerance for LM.
    pub tolerance: f64,
}

impl Default for RigCalibrationConfig {
    fn default() -> Self {
        Self {
            reference_camera: 0,
            reference_camera_from_rig: se3_identity(),
            refine_intrinsics: false,
            loss: RobustLoss::Huber { delta: 2.0 },
            max_iterations: 100,
            min_points_per_view: 4,
            outlier_threshold_px: 5.0,
            tolerance: 1e-12,
        }
    }
}

/// A moving target's solved pose relative to the rig in one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigTargetPose {
    pub frame: usize,
    pub target: usize,
    /// A target-frame point is `rig_from_target * point` in the rig frame.
    pub rig_from_target: Se3Transform,
}

/// The rig's solved pose in the reference frame in one frame (frames with
/// views of static or known targets).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigFramePose {
    pub frame: usize,
    pub reference_from_rig: Se3Transform,
}

/// A static or known target's pose in the reference frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RigStaticTargetPose {
    pub target: usize,
    pub reference_from_target: Se3Transform,
}

/// The result of [`calibrate_rig`].
#[derive(Debug, Default, PartialEq)]
pub struct RigCalibrationFit {
    /// Every camera's calibration (the inputs unless refined) and solved
    /// extrinsics.
    pub rig: Rig,
    /// Moving targets' poses, ordered by frame then target.
    pub target_poses: Vec<RigTargetPose>,
    /// The rig's pose per frame with static or known targets, by frame.
    /// Only solved frames are listed: a frame whose views link it to no
    /// placed pose (no camera, frame or target the solve reached) is left
    /// out.
    pub frame_poses: Vec<RigFramePose>,
    /// Static and known targets' poses, by target. Only solved targets are
    /// listed, as for [`Self::frame_poses`]: a target seen only in frames
    /// no other placed target links to is left out.
    pub static_targets: Vec<RigStaticTargetPose>,
    /// Root mean square pixel error per camera over all its kept points
    /// (the Euclidean length of each residual); 0 for a camera with no
    /// views.
    pub camera_rms: Vec<f64>,
    /// Each camera's extrinsic covariance, row-major 6x6 over a
    /// perturbation `[w, v]` in the camera frame, rotation (radians) first:
    /// the true pose is `rig_from_camera * (R(w), v)`. The inverse of the
    /// normal matrix's block, scaled by the residual variance per axis;
    /// zero for the reference camera, which fixes the rig frame.
    pub camera_covariance: Vec<[[f64; 6]; 6]>,
    /// Root mean square pixel error per input view over its kept points;
    /// 0 for views that were not used.
    pub view_rms: Vec<f64>,
    /// Over every point of every used view.
    pub rms: f64,
    /// Views used: enough points, a solvable pose, and connected to the
    /// reference camera.
    pub used_views: usize,
    /// Points of the used views dropped as outliers (left off by more than
    /// [`RigCalibrationConfig::outlier_threshold_px`]); the error figures
    /// above leave them out.
    pub rejected_points: usize,
    pub iterations: u32,
    pub converged: bool,
}

impl Clone for RigCalibrationFit {
    fn clone(&self) -> Self {
        let mut fit = Self::default();
        fit.clone_from(self);
        fit
    }

    /// Copies `source` into this fit's storage.
    fn clone_from(&mut self, source: &Self) {
        self.rig.cameras.clone_from(&source.rig.cameras);
        self.target_poses.clone_from(&source.target_poses);
        self.frame_poses.clone_from(&source.frame_poses);
        self.static_targets.clone_from(&source.static_targets);
        self.camera_rms.clone_from(&source.camera_rms);
        self.camera_covariance.clone_from(&source.camera_covariance);
        self.view_rms.clone_from(&source.view_rms);
        self.rms = source.rms;
        self.used_views = source.used_views;
        self.rejected_points = source.rejected_points;
        self.iterations = source.iterations;
        self.converged = source.converged;
    }
}

/// What a pose variable of the joint problem is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Variable {
    /// `camera_from_rig`.
    Camera(usize),
    /// `reference_from_target` of a static or known target.
    Static(usize),
    /// `rig_from_reference` in a frame.
    Frame(usize),
    /// `rig_from_target` of a moving target in a frame.
    Moving(usize, usize),
}

/// Solves the rig's extrinsics from `views`, given each camera's starting
/// calibration and each target's kind (`targets[t]`; targets past its end
/// are [`RigTarget::Moving`]). See the module docs.
pub fn calibrate_rig(
    cameras: &[CameraCalibration],
    targets: &[RigTarget],
    views: &[RigTargetView],
    config: RigCalibrationConfig,
) -> Result<RigCalibrationFit, CalibrationSolveError> {
    solve_rig(cameras, targets, views, config, None, None)
}

/// [`calibrate_rig`] with the per-view starting poses kept in `cache`: a view
/// whose points and pixels were seen by an earlier solve with the same
/// cameras reuses that solve's starting pose instead of estimating it again.
/// The result is identical to [`calibrate_rig`]'s; only the time changes.
/// The cache keeps the views of the latest solve only.
pub fn calibrate_rig_cached(
    cameras: &[CameraCalibration],
    targets: &[RigTarget],
    views: &[RigTargetView],
    config: RigCalibrationConfig,
    cache: &mut RigViewCache,
) -> Result<RigCalibrationFit, CalibrationSolveError> {
    let mut fit = RigCalibrationFit::default();
    calibrate_rig_cached_into(cameras, targets, views, config, cache, &mut fit)?;
    Ok(fit)
}

/// [`calibrate_rig_cached`] into `fit`'s storage, with the solve's working
/// storage kept in `cache`: repeated solves of a steady problem allocate
/// nothing. On an error `fit` holds no meaningful result.
pub fn calibrate_rig_cached_into(
    cameras: &[CameraCalibration],
    targets: &[RigTarget],
    views: &[RigTargetView],
    config: RigCalibrationConfig,
    cache: &mut RigViewCache,
    fit: &mut RigCalibrationFit,
) -> Result<(), CalibrationSolveError> {
    let RigViewCache {
        cameras: cached_cameras,
        poses,
        previous,
        work,
    } = cache;
    solve_rig_into(
        cameras,
        targets,
        views,
        config,
        None,
        Some((cached_cameras, poses, previous)),
        work,
        fit,
    )
}

/// The per-view starting poses of the last cached solve, keyed by the bits of
/// each view's points and pixels (see [`calibrate_rig_cached`]), and the
/// solve's working storage.
#[derive(Clone, Debug, Default)]
pub struct RigViewCache {
    cameras: Vec<CameraCalibration>,
    poses: ViewPoses,
    /// The solve before: searched while `poses` is rebuilt.
    previous: ViewPoses,
    work: RigWork,
}

impl RigViewCache {
    /// Initialises a rig calibration solve on `views` (using cached per-view
    /// starting poses) so its Levenberg-Marquardt iterations can be stepped
    /// across ticks with [`Self::step_solve`] and finalised with
    /// [`Self::finish_solve`]. Stepping to completion yields the exact same
    /// [`RigCalibrationFit`] as [`calibrate_rig_cached_into`].
    pub fn begin_solve(
        &mut self,
        cameras: &[CameraCalibration],
        targets: &[RigTarget],
        views: &[RigTargetView],
        config: RigCalibrationConfig,
    ) -> Result<(), CalibrationSolveError> {
        let Self {
            cameras: cached_cameras,
            poses,
            previous,
            work,
        } = self;
        begin_rig_into(
            cameras,
            targets,
            views,
            config,
            None,
            Some((cached_cameras, poses, previous)),
            work,
        )
    }

    /// Runs up to `max_iterations` Levenberg-Marquardt steps of an active solve
    /// begun by [`Self::begin_solve`]. Returns `true` once the solve has
    /// finished (converged or exhausted all outer rounds) and is ready for
    /// [`Self::finish_solve`].
    pub fn step_solve(&mut self, views: &[RigTargetView], max_iterations: u32) -> bool {
        step_rig_into(views, &mut self.work, max_iterations)
    }

    /// Writes the completed solve's result into `fit` and marks the session
    /// idle.
    pub fn finish_solve(&mut self, views: &[RigTargetView], fit: &mut RigCalibrationFit) {
        finish_rig_into(views, &mut self.work, fit);
    }

    /// Whether a stepped solve begun by [`Self::begin_solve`] is still in
    /// progress.
    pub fn solve_active(&self) -> bool {
        self.work.progress.active
    }

    /// Discards any in-progress stepped solve while retaining cached view
    /// starting poses.
    pub fn abort_solve(&mut self) {
        self.work.progress.active = false;
    }
}

/// Starting poses by view key, the keys in one list: `entries` holds each
/// key's range of `keys` and its pose, sorted by key once complete.
#[derive(Clone, Debug, Default)]
struct ViewPoses {
    keys: Vec<u64>,
    entries: Vec<(usize, usize, Option<Se3Transform>)>,
}

impl ViewPoses {
    fn clear(&mut self) {
        self.keys.clear();
        self.entries.clear();
    }

    fn push(&mut self, key: &[u64], pose: Option<Se3Transform>) {
        self.entries.push((self.keys.len(), key.len(), pose));
        self.keys.extend_from_slice(key);
    }

    /// Sorts the entries by key, for [`Self::get`].
    fn sort(&mut self) {
        let keys = &self.keys;
        self.entries
            .sort_unstable_by(|a, b| keys[a.0..a.0 + a.1].cmp(&keys[b.0..b.0 + b.1]));
    }

    fn get(&self, key: &[u64]) -> Option<Option<Se3Transform>> {
        self.entries
            .binary_search_by(|e| self.keys[e.0..e.0 + e.1].cmp(key))
            .ok()
            .map(|i| self.entries[i].2)
    }
}

fn view_key(object: &[Point3], image: &[PixelCoordinate], key: &mut Vec<u64>) {
    key.clear();
    for p in object {
        key.extend([p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]);
    }
    for p in image {
        key.extend([p.u.to_bits(), p.v.to_bits()]);
    }
}

/// Incremental LM state for [`RigViewCache::begin_solve`] / `step_solve`.
#[derive(Clone, Debug, Default)]
struct RigSolveProgress {
    active: bool,
    camera_count: usize,
    columns: usize,
    config: RigCalibrationConfig,
    outer_round: u32,
    round_initialized: bool,
    round_iterations: u32,
    total_iterations: u32,
    converged: bool,
    cost: f64,
    lambda: f64,
}

/// A solve's working storage (see [`calibrate_rig_cached_into`]).
#[derive(Clone, Debug, Default)]
struct RigWork {
    key: Vec<u64>,
    used: Vec<UsedView>,
    variables: Vec<Variable>,
    poses: Vec<Option<Se3Transform>>,
    fixed: Vec<bool>,
    /// Per variable, the used views whose chain holds it:
    /// `related[related_ptr[v]..related_ptr[v + 1]]`.
    related_ptr: Vec<usize>,
    related: Vec<usize>,
    slots: Vec<usize>,
    intrinsic_columns: Vec<usize>,
    eliminate: Vec<bool>,
    rejected: Vec<bool>,
    state: RigState,
    solve: SolveWork,
    camera_sums: Vec<(f64, usize)>,
    column: Vec<f64>,
    /// A view's undistorted points and plane pairs (see
    /// `initial_view_poses`).
    normalized: Vec<[f64; 2]>,
    plane_pairs: Vec<PlanePair>,
    progress: RigSolveProgress,
}

/// [`calibrate_rig`] started from an earlier solution `start` instead of
/// the views' own initialisation: every pose `start` holds (the cameras'
/// extrinsics, the frames' and the targets' poses) is the starting point,
/// and a view whose poses are all in `start` needs no per-view pose
/// estimate. Poses `start` lacks (a new frame, a new target) are initialised
/// as [`calibrate_rig`] does. Identical to the cold solve when run to
/// convergence on the same views; with `config.max_iterations` capped it is
/// the next step of a solve that continues from `start`.
///
/// `start`'s targets are matched by index, so the targets must keep their
/// indices, and the reference frame (the known targets, or the lowest
/// static one) must be the same as when `start` was solved. With
/// `config.refine_intrinsics` the intrinsics also start from `start`.
pub fn calibrate_rig_warm(
    cameras: &[CameraCalibration],
    targets: &[RigTarget],
    views: &[RigTargetView],
    config: RigCalibrationConfig,
    start: &RigCalibrationFit,
) -> Result<RigCalibrationFit, CalibrationSolveError> {
    solve_rig(cameras, targets, views, config, Some(start), None)
}

fn solve_rig(
    cameras: &[CameraCalibration],
    targets: &[RigTarget],
    views: &[RigTargetView],
    config: RigCalibrationConfig,
    start: Option<&RigCalibrationFit>,
    cache: Option<&mut RigViewCache>,
) -> Result<RigCalibrationFit, CalibrationSolveError> {
    let mut fit = RigCalibrationFit::default();
    match cache {
        Some(cache) => calibrate_rig_cached_into(cameras, targets, views, config, cache, &mut fit)?,
        None => solve_rig_into(
            cameras,
            targets,
            views,
            config,
            start,
            None,
            &mut RigWork::default(),
            &mut fit,
        )?,
    }
    Ok(fit)
}

/// The cache's cameras, the poses it is building and the last solve's.
type CacheParts<'a> = (
    &'a mut Vec<CameraCalibration>,
    &'a mut ViewPoses,
    &'a mut ViewPoses,
);

#[allow(clippy::too_many_arguments)]
fn solve_rig_into(
    cameras: &[CameraCalibration],
    targets: &[RigTarget],
    views: &[RigTargetView],
    config: RigCalibrationConfig,
    start: Option<&RigCalibrationFit>,
    cache: Option<CacheParts<'_>>,
    work: &mut RigWork,
    out: &mut RigCalibrationFit,
) -> Result<(), CalibrationSolveError> {
    begin_rig_into(cameras, targets, views, config, start, cache, work)?;
    while !step_rig_into(views, work, u32::MAX) {}
    finish_rig_into(views, work, out);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn begin_rig_into(
    cameras: &[CameraCalibration],
    targets: &[RigTarget],
    views: &[RigTargetView],
    config: RigCalibrationConfig,
    start: Option<&RigCalibrationFit>,
    mut cache: Option<CacheParts<'_>>,
    work: &mut RigWork,
) -> Result<(), CalibrationSolveError> {
    work.progress.active = false;
    let RigWork {
        key,
        used,
        variables,
        poses,
        fixed,
        related_ptr,
        related,
        slots,
        intrinsic_columns,
        eliminate,
        rejected,
        state,
        normalized,
        plane_pairs,
        progress,
        ..
    } = work;
    let camera_count = cameras.len();
    if config.reference_camera >= camera_count {
        return Err(CalibrationSolveError::CameraOutOfRange {
            camera: config.reference_camera,
            cameras: camera_count,
        });
    }
    for view in views {
        if view.camera >= camera_count {
            return Err(CalibrationSolveError::CameraOutOfRange {
                camera: view.camera,
                cameras: camera_count,
            });
        }
        if view.object.len() != view.image.len() {
            return Err(CalibrationSolveError::MismatchedPointCounts {
                object_points: view.object.len(),
                image_points: view.image.len(),
            });
        }
    }
    let kind = |target: usize| targets.get(target).copied().unwrap_or_default();
    // The warm start's intrinsics replace the given ones when refined.
    let start = start.filter(|start| start.rig.len() == camera_count);
    let refined: Vec<CameraCalibration>;
    let cameras = match start {
        Some(start) if config.refine_intrinsics => {
            refined = (0..camera_count)
                .filter_map(|camera| Some(start.rig.camera(camera)?.calibration))
                .collect();
            refined.as_slice()
        }
        _ => cameras,
    };

    // Each usable view's target pose in its camera.
    let refine = PnpRefineConfig {
        max_iterations: 30,
        loss: RobustLoss::Huber { delta: 2.0 },
    };
    // The cache's previous solve is searched; this solve's views replace it.
    if let Some((cached_cameras, poses, previous)) = cache.as_mut() {
        if cached_cameras.as_slice() != cameras {
            cached_cameras.clone_from(&cameras.to_vec());
            poses.clear();
        }
        core::mem::swap(*poses, *previous);
        poses.clear();
    }
    used.clear();
    for (index, view) in views.iter().enumerate() {
        if view.object.len() < config.min_points_per_view.max(4) {
            continue;
        }
        if let Some(start) = start
            && let Some(camera_from_target) =
                warm_camera_from_target(start, view, kind(view.target))
        {
            used.push(UsedView {
                index,
                first_point: 0,
                chain: [0; 3],
                links: 0,
                camera_from_target,
            });
            continue;
        }
        let calibration = &cameras[view.camera];
        let mut estimate = || {
            let initial = initial_view_poses(
                &view.object,
                &view.image,
                calibration,
                (&mut *normalized, &mut *plane_pairs),
            )?;
            initial
                .into_iter()
                .flatten()
                .filter_map(|initial| {
                    refine_pose_lm(&view.object, &view.image, calibration, initial, refine)
                })
                .min_by(|a, b| a.rms_px.total_cmp(&b.rms_px))
                .map(|result| result.camera_from_object)
        };
        let camera_from_target = match cache.as_mut() {
            Some((_, poses, previous)) => {
                view_key(&view.object, &view.image, key);
                let pose = match previous.get(key) {
                    Some(pose) => pose,
                    None => estimate(),
                };
                poses.push(key, pose);
                pose
            }
            None => estimate(),
        };
        let Some(camera_from_target) = camera_from_target else {
            continue;
        };
        used.push(UsedView {
            index,
            first_point: 0,
            chain: [0; 3],
            links: 0,
            camera_from_target,
        });
    }
    if let Some((_, poses, _)) = cache.as_mut() {
        poses.sort();
    }
    if used.is_empty() {
        return Err(CalibrationSolveError::InsufficientViews {
            required: 1,
            provided: 0,
        });
    }

    // The pose variables, and each view's chain of them:
    // camera_from_target = camera_from_rig * rig_from_target (moving), or
    // camera_from_rig * rig_from_reference * reference_from_target.
    variables.clear();
    variables.extend((0..camera_count).map(Variable::Camera));
    for view in &*used {
        let v = &views[view.index];
        match kind(v.target) {
            RigTarget::Moving => variables.push(Variable::Moving(v.frame, v.target)),
            RigTarget::Static | RigTarget::Known(_) => {
                variables.push(Variable::Static(v.target));
                variables.push(Variable::Frame(v.frame));
            }
        }
    }
    variables.sort_unstable();
    variables.dedup();
    let find = |variable: Variable| variables.binary_search(&variable).unwrap_or(0);
    for view in used.iter_mut() {
        let v = &views[view.index];
        let camera = find(Variable::Camera(v.camera));
        match kind(v.target) {
            RigTarget::Moving => {
                view.chain = [camera, find(Variable::Moving(v.frame, v.target)), 0];
                view.links = 2;
            }
            RigTarget::Static | RigTarget::Known(_) => {
                view.chain = [
                    camera,
                    find(Variable::Frame(v.frame)),
                    find(Variable::Static(v.target)),
                ];
                view.links = 3;
            }
        }
    }

    // Fixed poses: the reference camera, the known targets, and without a
    // known target the lowest static one.
    refill(poses, variables.len(), None);
    refill(fixed, variables.len(), false);
    poses[find(Variable::Camera(config.reference_camera))] = Some(config.reference_camera_from_rig);
    fixed[find(Variable::Camera(config.reference_camera))] = true;
    let mut anchored = false;
    for (index, variable) in variables.iter().enumerate() {
        if let Variable::Static(target) = *variable
            && let RigTarget::Known(reference_from_target) = kind(target)
        {
            poses[index] = Some(reference_from_target);
            fixed[index] = true;
            anchored = true;
        }
    }
    if !anchored
        && let Some(index) = variables
            .iter()
            .position(|variable| matches!(variable, Variable::Static(_)))
    {
        poses[index] = Some(se3_identity());
        fixed[index] = true;
    }

    if let Some(start) = start {
        for (index, variable) in variables.iter().enumerate() {
            if poses[index].is_none()
                && let Some(pose) = warm_pose(start, *variable)
            {
                poses[index] = Some(pose);
            }
        }
    }

    // Breadth-first initialisation: each unknown pose from the views whose
    // other poses are known, choosing the candidate that explains them best.
    // When that stalls with a camera unknown, a hand-eye solve over the
    // rig's motion places it.
    // Only the views whose chain holds a variable give it a candidate or a
    // cost, so each variable walks its own views (in the views' order).
    // In compressed rows: count each variable's views, then fill them in
    // the views' order.
    refill(related_ptr, variables.len() + 1, 0);
    for view in used.iter() {
        for (k, &variable) in view.chain[..view.links].iter().enumerate() {
            if !view.chain[..k].contains(&variable) {
                related_ptr[variable + 1] += 1;
            }
        }
    }
    for v in 0..variables.len() {
        related_ptr[v + 1] += related_ptr[v];
    }
    refill(related, related_ptr[variables.len()], 0);
    {
        // The next free place in each variable's row.
        let mut fill = |variable: usize, u: usize, ptr: &mut [usize]| {
            related[ptr[variable]] = u;
            ptr[variable] += 1;
        };
        for (u, view) in used.iter().enumerate() {
            for (k, &variable) in view.chain[..view.links].iter().enumerate() {
                if !view.chain[..k].contains(&variable) {
                    fill(variable, u, &mut related_ptr[..]);
                }
            }
        }
        // The fill moved each row's start to the next row's: shift back.
        for v in (1..=variables.len()).rev() {
            related_ptr[v] = related_ptr[v - 1];
        }
        related_ptr[0] = 0;
    }
    #[cfg(test)]
    let all: Vec<usize> = (0..used.len()).collect();
    loop {
        let mut progressed = false;
        for variable in 0..variables.len() {
            if poses[variable].is_some() {
                continue;
            }
            #[cfg(test)]
            let walk = if PREVIOUS_PATHS.with(|previous| previous.get()) {
                &all
            } else {
                &related[related_ptr[variable]..related_ptr[variable + 1]]
            };
            #[cfg(not(test))]
            let walk = &related[related_ptr[variable]..related_ptr[variable + 1]];
            let views_of = || walk.iter().map(|&u| &used[u]);
            let candidates = views_of().filter_map(|view| candidate_pose(view, variable, poses));
            let best = best_candidate(candidates, |candidate| {
                views_of()
                    .filter_map(|view| {
                        let camera_from_target =
                            chain_pose(view, poses, Some((variable, candidate)))?;
                        let v = &views[view.index];
                        Some(view_cost(v, &cameras[v.camera], &camera_from_target))
                    })
                    .sum()
            });
            if let Some(best) = best {
                poses[variable] = Some(best);
                progressed = true;
            }
        }
        if !progressed && !hand_eye_step(used, variables, poses) {
            break;
        }
    }
    for camera in 0..camera_count {
        if poses[find(Variable::Camera(camera))].is_none() {
            return Err(CalibrationSolveError::UnconnectedCamera { camera });
        }
    }
    // Views of poses the walk never reached cannot be solved.
    used.retain(|view| chain_pose(view, poses, None).is_some());
    state.poses.clear();
    state
        .poses
        .extend(poses.iter().map(|pose| pose.unwrap_or_else(se3_identity)));
    state.calibrations.clear();
    state.calibrations.extend_from_slice(cameras);

    // The joint problem: a left step of every free pose (6 columns each),
    // then each camera's intrinsics and lens coefficients.
    refill(slots, variables.len(), usize::MAX);
    let mut columns = 0;
    for (variable, slot) in slots.iter_mut().enumerate() {
        if !fixed[variable] && poses[variable].is_some() {
            *slot = columns;
            columns += 6;
        }
    }
    refill(intrinsic_columns, camera_count, usize::MAX);
    if config.refine_intrinsics {
        for (camera, calibration) in cameras.iter().enumerate() {
            intrinsic_columns[camera] = columns;
            columns += 4 + lens_count(calibration.lens_model);
        }
    }
    let mut first_point = 0;
    for view in used.iter_mut() {
        view.first_point = first_point;
        first_point += views[view.index].object.len();
    }
    // Frame and moving-target poses each appear in one view's chain at
    // most, beside border variables only: they are eliminated.
    eliminate.clear();
    eliminate.extend(
        variables
            .iter()
            .map(|variable| matches!(variable, Variable::Frame(_) | Variable::Moving(..))),
    );
    refill(rejected, first_point, false);
    *progress = RigSolveProgress {
        active: true,
        camera_count,
        columns,
        config,
        outer_round: 0,
        round_initialized: false,
        round_iterations: 0,
        total_iterations: 0,
        converged: false,
        cost: 0.0,
        lambda: 1e-4,
    };
    Ok(())
}

/// Runs up to `max_steps` LM iterations of the solve started by
/// [`begin_rig_into`], advancing through outer outlier-rejection rounds as each
/// inner solve finishes. Returns `true` when done.
fn step_rig_into(views: &[RigTargetView], work: &mut RigWork, max_steps: u32) -> bool {
    let RigWork {
        used,
        slots,
        intrinsic_columns,
        eliminate,
        rejected,
        state,
        solve: solve_work,
        progress,
        ..
    } = work;
    if !progress.active {
        return true;
    }
    let config = progress.config;
    let tol = if config.tolerance.is_finite() && config.tolerance > 0.0 {
        config.tolerance
    } else {
        1e-12
    };
    let mut budget = max_steps;
    while progress.outer_round < 4 {
        let problem = RigProblem {
            views,
            used,
            rejected,
            slots,
            eliminate,
            intrinsic_columns,
            columns: progress.columns,
            loss: config.loss,
        };
        let round_finished = problem.step_round(state, solve_work, progress, tol, &mut budget);
        if !round_finished {
            return false;
        }
        progress.round_initialized = false;
        progress.round_iterations = 0;
        if config.outlier_threshold_px.is_nan() || config.outlier_threshold_px <= 0.0 {
            break;
        }
        let threshold = config.outlier_threshold_px * config.outlier_threshold_px;
        let mut dropped = false;
        for view in used.iter() {
            let v = &views[view.index];
            let camera_from_target = state.chain(view);
            let calibration = &state.calibrations[v.camera];
            for (k, (object, pixel)) in v.object.iter().zip(&v.image).enumerate() {
                let slot = &mut rejected[view.first_point + k];
                if *slot {
                    continue;
                }
                let far = project_camera_point_checked(
                    transform_point(&camera_from_target, *object),
                    calibration,
                )
                .is_none_or(|projected| {
                    let du = projected.u - pixel.u;
                    let dv = projected.v - pixel.v;
                    du * du + dv * dv > threshold
                });
                if far {
                    *slot = true;
                    dropped = true;
                }
            }
        }
        progress.outer_round += 1;
        if !dropped {
            break;
        }
    }
    true
}

fn finish_rig_into(views: &[RigTargetView], work: &mut RigWork, out: &mut RigCalibrationFit) {
    let RigWork {
        used,
        variables,
        poses,
        slots,
        intrinsic_columns,
        eliminate,
        rejected,
        state,
        solve: solve_work,
        camera_sums,
        column,
        progress,
        ..
    } = work;
    progress.active = false;
    let camera_count = progress.camera_count;
    let columns = progress.columns;
    let config = progress.config;
    let iterations = progress.total_iterations;
    let converged = progress.converged;
    let find = |variable: Variable| variables.binary_search(&variable).unwrap_or(0);

    // The solution.
    let rig_cameras = &mut out.rig.cameras;
    rig_cameras.clear();
    rig_cameras.extend((0..camera_count).map(|camera| {
        RigCamera::new(
            state.calibrations[camera],
            state.poses[find(Variable::Camera(camera))],
        )
    }));
    out.target_poses.clear();
    out.frame_poses.clear();
    out.static_targets.clear();
    for ((variable, pose), reached) in variables.iter().zip(&state.poses).zip(poses.iter()) {
        // A pose the initialisation never reached was not solved: its
        // views were left out, and it is not reported.
        if reached.is_none() {
            continue;
        }
        match *variable {
            Variable::Camera(_) => {}
            Variable::Moving(frame, target) => out.target_poses.push(RigTargetPose {
                frame,
                target,
                rig_from_target: *pose,
            }),
            Variable::Frame(frame) => out.frame_poses.push(RigFramePose {
                frame,
                reference_from_rig: se3_inverse(*pose),
            }),
            Variable::Static(target) => out.static_targets.push(RigStaticTargetPose {
                target,
                reference_from_target: *pose,
            }),
        }
    }
    refill(&mut out.view_rms, views.len(), 0.0);
    refill(camera_sums, camera_count, (0.0, 0usize));
    let mut total = (0.0, 0usize);
    for view in used.iter() {
        let v = &views[view.index];
        let camera_from_target = state.chain(view);
        let (sum, count) = squared_error_sum(
            v,
            &out.rig.cameras[v.camera].calibration,
            &camera_from_target,
            &rejected[view.first_point..view.first_point + v.object.len()],
        );
        out.view_rms[view.index] = (sum / count.max(1) as f64).sqrt();
        camera_sums[v.camera].0 += sum;
        camera_sums[v.camera].1 += count;
        total.0 += sum;
        total.1 += count;
    }
    // Each camera's extrinsic covariance: its block of the inverse normal
    // matrix, scaled by the residual variance per axis.
    let degrees_of_freedom = (2 * total.1).saturating_sub(columns).max(1);
    let variance = total.0 / degrees_of_freedom as f64;
    refill(&mut out.camera_covariance, camera_count, [[0.0; 6]; 6]);
    let problem = RigProblem {
        views,
        used,
        rejected,
        slots,
        eliminate,
        intrinsic_columns,
        columns,
        loss: config.loss,
    };
    #[cfg(test)]
    let dense = DENSE_REFERENCE.with(|dense| dense.get());
    #[cfg(not(test))]
    let dense = false;
    #[cfg(test)]
    if dense {
        camera_covariance_dense(
            &problem,
            state,
            slots,
            variables,
            variance,
            &mut out.camera_covariance,
        );
    }
    // The cameras are border variables: their block of the inverse normal
    // matrix is the block of the inverse of its Schur complement. Skip the
    // rebuild and factorization when every camera pose is held fixed.
    let any_camera_variable = (0..camera_count)
        .any(|camera| slots[find(Variable::Camera(camera))] != usize::MAX);
    let normal = &mut solve_work.normal;
    if !dense && any_camera_variable && columns > 0 {
        normal.rebuild(&problem, state);
        normal.accumulate(&problem, state);
    }
    if !dense
        && any_camera_variable
        && columns > 0
        && normal.reduce(0.0)
        && cholesky_factor_dense(&mut normal.s, normal.border)
    {
        let n = normal.border;
        refill(column, n, 0.0);
        for (camera, covariance) in out.camera_covariance.iter_mut().enumerate() {
            let first = slots[find(Variable::Camera(camera))];
            if first == usize::MAX {
                continue;
            }
            let first = normal.border_index(first);
            for k in 0..6 {
                column.fill(0.0);
                column[first + k] = 1.0;
                if !cholesky_substitute_dense(&normal.s, n, column) {
                    break;
                }
                for (row, value) in covariance.iter_mut().zip(&column[first..first + 6]) {
                    row[k] = variance * value;
                }
            }
        }
    }
    out.camera_rms.clear();
    out.camera_rms
        .extend(camera_sums.iter().map(|&(sum, count)| {
            if count == 0 {
                0.0
            } else {
                (sum / count as f64).sqrt()
            }
        }));
    out.rms = (total.0 / total.1.max(1) as f64).sqrt();
    out.used_views = used.len();
    out.rejected_points = rejected.iter().filter(|rejected| **rejected).count();
    out.iterations = iterations;
    out.converged = converged;
}

/// The cameras' covariance from the dense normal matrix: the reference of
/// the reduced computation in [`calibrate_rig`].
#[cfg(test)]
fn camera_covariance_dense(
    problem: &RigProblem<'_>,
    state: &RigState,
    slots: &[usize],
    variables: &[Variable],
    variance: f64,
    camera_covariance: &mut [[[f64; 6]; 6]],
) {
    let columns = problem.columns;
    let find = |variable: Variable| variables.binary_search(&variable).unwrap_or(0);
    let mut normal = vec![0.0; columns * columns];
    let mut gradient = vec![0.0; columns];
    problem.normal_equations_dense(state, &mut normal, &mut gradient);
    if columns > 0 && cholesky_factor_dense(&mut normal, columns) {
        let mut column = vec![0.0; columns];
        for (camera, covariance) in camera_covariance.iter_mut().enumerate() {
            let first = slots[find(Variable::Camera(camera))];
            if first == usize::MAX {
                continue;
            }
            for k in 0..6 {
                column.fill(0.0);
                column[first + k] = 1.0;
                if !cholesky_substitute_dense(&normal, columns, &mut column) {
                    break;
                }
                for (row, value) in covariance.iter_mut().zip(&column[first..first + 6]) {
                    row[k] = variance * value;
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct UsedView {
    /// Index into the input views.
    index: usize,
    /// Index of its first point among every used view's points.
    first_point: usize,
    /// The pose variables whose product is `camera_from_target`.
    chain: [usize; 3],
    links: usize,
    /// The view's own target pose in its camera, from its points alone.
    camera_from_target: Se3Transform,
}

/// Places one unknown camera by hand-eye calibration: the views in which it
/// sees one unknown static target in frames whose rig pose is known give
/// `A X = X B` with `X` its `camera_from_rig`, `A` the target's motion in
/// the camera and `B` the rig's motion. Returns whether a camera was
/// placed.
fn hand_eye_step(
    used: &[UsedView],
    variables: &[Variable],
    poses: &mut [Option<Se3Transform>],
) -> bool {
    for (camera, variable) in variables.iter().enumerate() {
        if !matches!(variable, Variable::Camera(_)) || poses[camera].is_some() {
            continue;
        }
        for (target, variable) in variables.iter().enumerate() {
            if !matches!(variable, Variable::Static(_)) || poses[target].is_some() {
                continue;
            }
            // (camera_from_target, rig_from_reference) per usable view.
            let motions: Vec<(Se3Transform, Se3Transform)> = used
                .iter()
                .filter(|view| {
                    view.links == 3 && view.chain[0] == camera && view.chain[2] == target
                })
                .filter_map(|view| Some((view.camera_from_target, poses[view.chain[1]]?)))
                .collect();
            if motions.len() < 3 {
                continue;
            }
            let mut pairs = Vec::with_capacity(motions.len() * (motions.len() - 1) / 2);
            for (i, first) in motions.iter().enumerate() {
                for second in &motions[i + 1..] {
                    pairs.push((
                        se3_compose(second.0, se3_inverse(first.0)),
                        se3_compose(second.1, se3_inverse(first.1)),
                    ));
                }
            }
            if let Some(camera_from_rig) = solve_hand_eye(&pairs) {
                poses[camera] = Some(camera_from_rig);
                return true;
            }
        }
    }
    false
}

/// A pose variable's pose in an earlier solution, in the solve's convention.
fn warm_pose(start: &RigCalibrationFit, variable: Variable) -> Option<Se3Transform> {
    match variable {
        Variable::Camera(camera) => Some(start.rig.camera(camera)?.camera_from_rig),
        Variable::Static(target) => start
            .static_targets
            .iter()
            .find(|pose| pose.target == target)
            .map(|pose| pose.reference_from_target),
        Variable::Frame(frame) => start
            .frame_poses
            .iter()
            .find(|pose| pose.frame == frame)
            .map(|pose| se3_inverse(pose.reference_from_rig)),
        Variable::Moving(frame, target) => start
            .target_poses
            .iter()
            .find(|pose| pose.frame == frame && pose.target == target)
            .map(|pose| pose.rig_from_target),
    }
}

/// A view's `camera_from_target` from an earlier solution, when every pose
/// of its chain is in it (a known target's pose is its own).
fn warm_camera_from_target(
    start: &RigCalibrationFit,
    view: &RigTargetView,
    kind: RigTarget,
) -> Option<Se3Transform> {
    let camera = warm_pose(start, Variable::Camera(view.camera))?;
    let motion = match kind {
        RigTarget::Moving => warm_pose(start, Variable::Moving(view.frame, view.target))?,
        RigTarget::Static => se3_compose(
            warm_pose(start, Variable::Frame(view.frame))?,
            warm_pose(start, Variable::Static(view.target))?,
        ),
        RigTarget::Known(reference_from_target) => se3_compose(
            warm_pose(start, Variable::Frame(view.frame))?,
            reference_from_target,
        ),
    };
    Some(se3_compose(camera, motion))
}

/// The product of a view's chain, with `replace` standing in for one
/// variable; `None` while a pose in it is unknown.
fn chain_pose(
    view: &UsedView,
    poses: &[Option<Se3Transform>],
    replace: Option<(usize, &Se3Transform)>,
) -> Option<Se3Transform> {
    let mut product = se3_identity();
    let mut replaced = replace.is_none();
    for &variable in &view.chain[..view.links] {
        let pose = match replace {
            Some((index, pose)) if index == variable => {
                replaced = true;
                *pose
            }
            _ => poses[variable]?,
        };
        product = se3_compose(product, pose);
    }
    replaced.then_some(product)
}

/// The pose of `variable` that makes the view's chain equal its own target
/// pose, when every other pose of the chain is known.
fn candidate_pose(
    view: &UsedView,
    variable: usize,
    poses: &[Option<Se3Transform>],
) -> Option<Se3Transform> {
    let chain = &view.chain[..view.links];
    let position = chain.iter().position(|&other| other == variable)?;
    let mut left = se3_identity();
    for &other in &chain[..position] {
        left = se3_compose(left, poses[other]?);
    }
    let mut right = se3_identity();
    for &other in &chain[position + 1..] {
        right = se3_compose(right, poses[other]?);
    }
    Some(se3_compose(
        se3_compose(se3_inverse(left), view.camera_from_target),
        se3_inverse(right),
    ))
}

/// The candidate with the lowest cost.
fn best_candidate(
    candidates: impl Iterator<Item = Se3Transform>,
    cost: impl Fn(&Se3Transform) -> f64,
) -> Option<Se3Transform> {
    let mut best: Option<(Se3Transform, f64)> = None;
    for candidate in candidates {
        let value = cost(&candidate);
        if best.is_none_or(|(_, best_value)| value < best_value) {
            best = Some((candidate, value));
        }
    }
    best.map(|(pose, _)| pose)
}

/// Mean truncated squared pixel error of a view under `camera_from_target`.
fn view_cost(
    view: &RigTargetView,
    calibration: &CameraCalibration,
    camera_from_target: &Se3Transform,
) -> f64 {
    const TRUNCATION: f64 = 100.0;
    let mut sum = 0.0;
    for (object, pixel) in view.object.iter().zip(&view.image) {
        sum +=
            project_camera_point_checked(transform_point(camera_from_target, *object), calibration)
                .map_or(TRUNCATION, |projected| {
                    let du = projected.u - pixel.u;
                    let dv = projected.v - pixel.v;
                    (du * du + dv * dv).min(TRUNCATION)
                });
    }
    sum / view.object.len().max(1) as f64
}

/// The summed squared pixel error and count of a view's kept points.
fn squared_error_sum(
    view: &RigTargetView,
    calibration: &CameraCalibration,
    camera_from_target: &Se3Transform,
    rejected: &[bool],
) -> (f64, usize) {
    let mut sum = 0.0;
    let mut count = 0;
    for ((object, pixel), rejected) in view.object.iter().zip(&view.image).zip(rejected) {
        if *rejected {
            continue;
        }
        if let Some(projected) =
            project_camera_point_checked(transform_point(camera_from_target, *object), calibration)
        {
            let du = projected.u - pixel.u;
            let dv = projected.v - pixel.v;
            sum += du * du + dv * dv;
            count += 1;
        }
    }
    (sum, count)
}

/// The lens coefficients [`distortion_from`] reads back, in its order.
fn distortion_values(calibration: &CameraCalibration) -> [f64; 5] {
    let d = calibration.distortion;
    match calibration.lens_model {
        LensModel::Pinhole => [d.k1, d.k2, d.p1, d.p2, d.k3],
        LensModel::Fisheye => [d.k1, d.k2, d.k3, d.k4, 0.0],
    }
}

/// [`RigProblem::solve`]'s working storage: the normal, the step and the
/// candidate state.
#[derive(Clone, Debug, Default)]
struct SolveWork {
    normal: ReducedNormal,
    step: Vec<f64>,
    next: RigState,
}

/// The poses and calibrations the joint problem moves.
#[derive(Clone, Debug, Default)]
struct RigState {
    /// Every pose variable's pose.
    poses: Vec<Se3Transform>,
    calibrations: Vec<CameraCalibration>,
}

impl RigState {
    /// `camera_from_target` of a view.
    fn chain(&self, view: &UsedView) -> Se3Transform {
        let mut product = se3_identity();
        for &variable in &view.chain[..view.links] {
            product = se3_compose(product, self.poses[variable]);
        }
        product
    }
}

/// The pixel error a point behind its camera counts as.
const BEHIND_CAMERA_PX: f64 = 1000.0;

/// Damping past which the solve stops.
const MAX_LAMBDA: f64 = 1e10;

/// Most columns one point's residual touches: three poses and a camera's
/// intrinsics.
const BLOCK_COLUMNS: usize = 3 * 6 + 9;

/// The joint problem as residual blocks: each point of each view is a
/// 2-vector residual that depends on the (up to three) poses of its view's
/// chain and on its camera's intrinsics. The normal equations are dense;
/// the blocks carry what a sparse solver needs.
struct RigProblem<'a> {
    views: &'a [RigTargetView],
    used: &'a [UsedView],
    /// Per point of the used views: dropped as an outlier.
    rejected: &'a [bool],
    /// Each pose variable's first column (`usize::MAX` when fixed).
    slots: &'a [usize],
    /// Per pose variable: eliminated before the factorization (it shares no
    /// view with another eliminated variable).
    eliminate: &'a [bool],
    /// Each camera's first intrinsic column (`usize::MAX` when fixed).
    intrinsic_columns: &'a [usize],
    columns: usize,
    loss: RobustLoss,
}

impl RigProblem<'_> {
    /// The robust cost of every point.
    fn cost(&self, state: &RigState) -> f64 {
        let behind = rho(BEHIND_CAMERA_PX * BEHIND_CAMERA_PX, self.loss);
        let mut sum = 0.0;
        for view in self.used {
            let v = &self.views[view.index];
            let calibration = &state.calibrations[v.camera];
            let camera_from_target = state.chain(view);
            let rejected = &self.rejected[view.first_point..view.first_point + v.object.len()];
            for ((object, pixel), rejected) in v.object.iter().zip(&v.image).zip(rejected) {
                if *rejected {
                    continue;
                }
                sum += project_camera_point_checked(
                    transform_point(&camera_from_target, *object),
                    calibration,
                )
                .map_or(behind, |projected| {
                    let du = projected.u - pixel.u;
                    let dv = projected.v - pixel.v;
                    rho(du * du + dv * dv, self.loss)
                });
            }
        }
        sum
    }

    /// One point's residual (observed minus projected pixel) and the
    /// projection's derivatives: `(columns, d_u, d_v)` over its first
    /// `count` entries. `None` behind the camera.
    fn block(
        &self,
        state: &RigState,
        view: &UsedView,
        object: Point3,
        pixel: PixelCoordinate,
        out: &mut ([usize; BLOCK_COLUMNS], [[f64; BLOCK_COLUMNS]; 2]),
    ) -> Option<([f64; 2], usize)> {
        let camera = self.views[view.index].camera;
        let calibration = &state.calibrations[camera];
        // x[k] = P_k ... P_last * object, x[0] the camera-frame point.
        let links = view.links;
        let mut x = [object; 4];
        for k in (0..links).rev() {
            x[k] = transform_point(&state.poses[view.chain[k]], x[k + 1]);
        }
        let (projected, jp) = project_camera_point_with_jacobian(x[0], calibration)?;
        let residual = [pixel.u - projected.u, pixel.v - projected.v];
        let mut count = 0;
        // A left step (w, v) of P_k moves x[k] by w x x[k] + v, and the
        // camera point by R_0 ... R_(k-1) of that.
        let mut prefix = se3_identity().rotation.m;
        for k in 0..links {
            let variable = view.chain[k];
            let column = self.slots[variable];
            if column != usize::MAX {
                let mut a = [[0.0; 3]; 2];
                for row in 0..2 {
                    for col in 0..3 {
                        a[row][col] = jp[row][0] * prefix[0][col]
                            + jp[row][1] * prefix[1][col]
                            + jp[row][2] * prefix[2][col];
                    }
                }
                let q = [x[k].x, x[k].y, x[k].z];
                let skew = [[0.0, q[2], -q[1]], [-q[2], 0.0, q[0]], [q[1], -q[0], 0.0]];
                for j in 0..3 {
                    out.0[count + j] = column + j;
                    out.0[count + 3 + j] = column + 3 + j;
                    for row in 0..2 {
                        out.1[row][count + j] = a[row][0] * skew[0][j]
                            + a[row][1] * skew[1][j]
                            + a[row][2] * skew[2][j];
                        out.1[row][count + 3 + j] = a[row][j];
                    }
                }
                count += 6;
            }
            prefix = crate::types::mat3_mul(prefix, state.poses[variable].rotation.m);
        }
        let column = self.intrinsic_columns[camera];
        if column != usize::MAX {
            let k = calibration.intrinsics;
            let normalized = crate::Point2 {
                x: x[0].x / x[0].z,
                y: x[0].y / x[0].z,
            };
            let distorted =
                distort_norm(normalized, calibration.distortion, calibration.lens_model);
            let entries = [
                (distorted.x, 0.0),
                (0.0, distorted.y),
                (1.0, 0.0),
                (0.0, 1.0),
            ];
            for (j, (du, dv)) in entries.into_iter().enumerate() {
                out.0[count + j] = column + j;
                out.1[0][count + j] = du;
                out.1[1][count + j] = dv;
            }
            count += 4;
            // The lens coefficients by forward differences.
            let lens = lens_count(calibration.lens_model);
            let mut values = distortion_values(calibration);
            for j in 0..lens {
                let step = 1e-7;
                let saved = values[j];
                values[j] = saved + step;
                let moved = distort_norm(
                    normalized,
                    distortion_from(&values[..lens], calibration.lens_model),
                    calibration.lens_model,
                );
                values[j] = saved;
                let dx = (moved.x - distorted.x) / step;
                let dy = (moved.y - distorted.y) / step;
                out.0[count + j] = column + 4 + j;
                out.1[0][count + j] = k.fx * dx + k.skew * dy;
                out.1[1][count + j] = k.fy * dy;
            }
            count += lens;
        }
        Some((residual, count))
    }

    /// `J^T W J` (row-major, `columns` square) and `J^T W r`: the dense
    /// reference of [`ReducedNormal`].
    #[cfg(test)]
    fn normal_equations_dense(&self, state: &RigState, normal: &mut [f64], gradient: &mut [f64]) {
        let n = self.columns;
        normal.fill(0.0);
        gradient.fill(0.0);
        let mut block = ([0usize; BLOCK_COLUMNS], [[0.0; BLOCK_COLUMNS]; 2]);
        for view in self.used {
            let v = &self.views[view.index];
            let rejected = &self.rejected[view.first_point..view.first_point + v.object.len()];
            for ((object, pixel), rejected) in v.object.iter().zip(&v.image).zip(rejected) {
                if *rejected {
                    continue;
                }
                let Some((r, count)) = self.block(state, view, *object, *pixel, &mut block) else {
                    continue;
                };
                let w = robust_loss_weight((r[0] * r[0] + r[1] * r[1]).sqrt(), self.loss);
                let (cols, j) = (&block.0, &block.1);
                for a in 0..count {
                    gradient[cols[a]] += w * (j[0][a] * r[0] + j[1][a] * r[1]);
                    for b in 0..count {
                        normal[cols[a] * n + cols[b]] +=
                            w * (j[0][a] * j[0][b] + j[1][a] * j[1][b]);
                    }
                }
            }
        }
    }

    /// `state` moved by `step`.
    #[cfg(test)]
    fn apply(&self, state: &RigState, step: &[f64]) -> RigState {
        let mut next = state.clone();
        self.apply_into(state, step, &mut next);
        next
    }

    /// `state` moved by `step`, into `next`'s storage.
    fn apply_into(&self, state: &RigState, step: &[f64], next: &mut RigState) {
        next.poses.clone_from(&state.poses);
        next.calibrations.clone_from(&state.calibrations);
        for (pose, &column) in next.poses.iter_mut().zip(self.slots) {
            if column != usize::MAX {
                *pose = left_step(pose, &step[column..column + 6]);
            }
        }
        for (calibration, &column) in next.calibrations.iter_mut().zip(self.intrinsic_columns) {
            if column == usize::MAX {
                continue;
            }
            let k = &mut calibration.intrinsics;
            k.fx += step[column];
            k.fy += step[column + 1];
            k.cx += step[column + 2];
            k.cy += step[column + 3];
            let lens = lens_count(calibration.lens_model);
            let mut values = distortion_values(calibration);
            for (j, value) in values.iter_mut().take(lens).enumerate() {
                *value += step[column + 4 + j];
            }
            calibration.distortion = distortion_from(&values[..lens], calibration.lens_model);
        }
    }

    /// Runs up to `*budget` Levenberg-Marquardt iterations of one outer round
    /// from `state`, storing progress in `progress`. Returns `true` when this
    /// round has converged or hit `progress.config.max_iterations`.
    fn step_round(
        &self,
        state: &mut RigState,
        work: &mut SolveWork,
        progress: &mut RigSolveProgress,
        tol: f64,
        budget: &mut u32,
    ) -> bool {
        #[cfg(test)]
        if DENSE_REFERENCE.with(|dense| dense.get()) {
            let (steps, done) = self.solve_dense(state, progress.config.max_iterations, tol);
            progress.total_iterations += steps;
            progress.converged = done;
            return true;
        }
        let n = self.columns;
        if n == 0 {
            progress.converged = true;
            return true;
        }
        let SolveWork {
            normal,
            step,
            next: candidate,
        } = work;
        if !progress.round_initialized {
            normal.rebuild(self, state);
            refill(step, n, 0.0);
            progress.cost = self.cost(state);
            progress.lambda = 1e-4;
            progress.round_iterations = 0;
            progress.round_initialized = true;
        }
        while progress.round_iterations < progress.config.max_iterations {
            if *budget == 0 {
                return false;
            }
            normal.accumulate(self, state);
            loop {
                if !normal.solve(progress.lambda, step) {
                    progress.lambda *= 10.0;
                    if progress.lambda > MAX_LAMBDA {
                        progress.converged = true;
                        return true;
                    }
                    continue;
                }
                self.apply_into(state, step, candidate);
                let candidate_cost = self.cost(candidate);
                if candidate_cost < progress.cost {
                    let improvement = progress.cost - candidate_cost;
                    core::mem::swap(state, candidate);
                    progress.cost = candidate_cost;
                    progress.round_iterations += 1;
                    progress.total_iterations += 1;
                    *budget -= 1;
                    progress.lambda = (progress.lambda * 0.2).max(1e-12);
                    let step_norm = step.iter().map(|value| value * value).sum::<f64>().sqrt();
                    if improvement <= tol * progress.cost
                        || step_norm <= tol
                        || progress.cost <= 1e-20
                    {
                        progress.converged = true;
                        return true;
                    }
                    break;
                }
                progress.lambda *= 10.0;
                // No step lowers the cost: a minimum to working precision.
                if progress.lambda > MAX_LAMBDA {
                    progress.converged = true;
                    return true;
                }
            }
        }
        progress.converged = false;
        true
    }

    /// [`Self::solve`] on the dense normal equations: the reference the
    /// eliminating solve is tested against.
    #[cfg(test)]
    fn solve_dense(&self, state: &mut RigState, max_iterations: u32, tol: f64) -> (u32, bool) {
        let n = self.columns;
        if n == 0 {
            return (0, true);
        }
        let mut normal = vec![0.0; n * n];
        let mut gradient = vec![0.0; n];
        let mut damped = vec![0.0; n * n];
        let mut step = vec![0.0; n];
        let mut cost = self.cost(state);
        let mut lambda = 1e-4;
        let mut iterations = 0;
        while iterations < max_iterations {
            self.normal_equations_dense(state, &mut normal, &mut gradient);
            loop {
                damped.copy_from_slice(&normal);
                for a in 0..n {
                    damped[a * n + a] += lambda * normal[a * n + a].max(1e-9);
                }
                step.copy_from_slice(&gradient);
                if !cholesky_solve_dense(&mut damped, n, &mut step) {
                    lambda *= 10.0;
                    if lambda > MAX_LAMBDA {
                        return (iterations, true);
                    }
                    continue;
                }
                let candidate = self.apply(state, &step);
                let candidate_cost = self.cost(&candidate);
                if candidate_cost < cost {
                    let improvement = cost - candidate_cost;
                    *state = candidate;
                    cost = candidate_cost;
                    iterations += 1;
                    lambda = (lambda * 0.2).max(1e-12);
                    let step_norm = step.iter().map(|value| value * value).sum::<f64>().sqrt();
                    if improvement <= tol * cost || step_norm <= tol || cost <= 1e-20 {
                        return (iterations, true);
                    }
                    break;
                }
                lambda *= 10.0;
                // No step lowers the cost: a minimum to working precision.
                if lambda > MAX_LAMBDA {
                    return (iterations, true);
                }
            }
        }
        (iterations, false)
    }
}

#[cfg(test)]
std::thread_local! {
    /// Makes this thread's [`calibrate_rig`] solve the dense normal
    /// equations, the reference the eliminating solve is tested against.
    pub(crate) static DENSE_REFERENCE: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
    /// Makes this thread's [`calibrate_rig`] take its previous paths (the
    /// initialisation walking every view per variable, the normal blocks
    /// summed point by point in place), which the current ones must match
    /// bit for bit.
    pub(crate) static PREVIOUS_PATHS: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

/// Where one entry of a residual block goes in [`ReducedNormal`].
#[derive(Clone, Copy, Debug)]
enum Entry {
    /// Column `k` of the view's eliminated pose.
    Local(usize),
    /// A border column, and its place among the eliminated pose's border
    /// columns (unused when the view has none).
    Border(usize, usize),
}

/// A cell of [`ReducedNormal`]'s blocks that a pair of a view's entries
/// sums into: its index, and the mirror cell's in the symmetric blocks.
#[derive(Clone, Copy, Debug)]
enum Cell {
    Local(usize, usize),
    Coupling(usize),
    Border(usize, usize),
}

/// The normal equations `J^T W J`, `J^T W r` of a [`RigProblem`], split for
/// eliminating the frame and moving-target poses.
///
/// No two eliminated poses share a view, so their part of the normal matrix
/// is block diagonal (6x6 blocks `H_ll`). Each couples only to the *border*
/// (the cameras, the static targets and the intrinsics) through a 6 x m
/// block `H_lb` over the m border columns its views touch. The step is the
/// border's from the Schur complement `S = H_bb - sum H_bl H_ll^-1 H_lb`
/// (dense, small) and each eliminated pose's by back substitution: the
/// dense system's solution up to rounding, at a cost linear in the frames.
///
/// Every entry sums the same products in the same order as the dense
/// matrix, so the stored values are the dense matrix's.
#[derive(Clone, Debug, Default)]
struct ReducedNormal {
    /// Border size.
    border: usize,
    /// Each problem column's border index (`usize::MAX` when eliminated).
    border_of: Vec<usize>,
    /// The problem column of each border column.
    border_columns: Vec<usize>,
    /// Each eliminated pose's first problem column.
    local_columns: Vec<usize>,
    /// Per eliminated pose, its border columns: `cols[ptr[l]..ptr[l + 1]]`.
    ptr: Vec<usize>,
    cols: Vec<usize>,
    /// Per used view: its eliminated pose (`usize::MAX` for none) and the
    /// places of its block's entries, `entries[entry_ptr[v]..]`.
    view_local: Vec<usize>,
    entry_ptr: Vec<usize>,
    entries: Vec<Entry>,
    h_bb: Vec<f64>,
    g_b: Vec<f64>,
    h_ll: Vec<[f64; 36]>,
    g_l: Vec<[f64; 6]>,
    /// `H_lb`, 6 x m row-major per eliminated pose from `6 * ptr[l]`.
    h_lb: Vec<f64>,
    /// The damped Schur complement (factored in place) and its right side.
    s: Vec<f64>,
    rhs: Vec<f64>,
    /// Per eliminated pose: the damped `H_ll`'s Cholesky factor, `H_ll^-1
    /// H_lb` and `H_ll^-1 g_l`.
    factors: Vec<[f64; 36]>,
    y: Vec<f64>,
    z: Vec<[f64; 6]>,
    /// The layout's working lists (see `rebuild`).
    local_of: Vec<usize>,
    view_columns: Vec<usize>,
    view_ptr: Vec<usize>,
    pairs: Vec<(usize, usize)>,
}

/// Clears `v` and fills it with `len` copies of `value`, in its storage.
fn refill<T: Clone>(v: &mut Vec<T>, len: usize, value: T) {
    v.clear();
    v.resize(len, value);
}

impl ReducedNormal {
    /// Lays the normal out for `problem`, in this storage.
    fn rebuild(&mut self, problem: &RigProblem<'_>, state: &RigState) {
        let n = problem.columns;
        // Problem columns of the eliminated poses.
        let local_of = &mut self.local_of;
        refill(local_of, n, usize::MAX);
        let local_columns = &mut self.local_columns;
        local_columns.clear();
        for (variable, &column) in problem.slots.iter().enumerate() {
            if column != usize::MAX && problem.eliminate[variable] {
                for k in 0..6 {
                    local_of[column + k] = local_columns.len();
                }
                local_columns.push(column);
            }
        }
        let border_of = &mut self.border_of;
        refill(border_of, n, usize::MAX);
        let border_columns = &mut self.border_columns;
        border_columns.clear();
        for column in 0..n {
            if local_of[column] == usize::MAX {
                border_of[column] = border_columns.len();
                border_columns.push(column);
            }
        }
        let border = border_columns.len();
        let locals = local_columns.len();

        // Each view's block columns, in the order `RigProblem::block` emits
        // them.
        let view_columns = &mut self.view_columns;
        view_columns.clear();
        let view_ptr = &mut self.view_ptr;
        view_ptr.clear();
        view_ptr.push(0);
        for view in problem.used {
            for &variable in &view.chain[..view.links] {
                let column = problem.slots[variable];
                if column != usize::MAX {
                    view_columns.extend(column..column + 6);
                }
            }
            let camera = problem.views[view.index].camera;
            let column = problem.intrinsic_columns[camera];
            if column != usize::MAX {
                let count = 4 + lens_count(state.calibrations[camera].lens_model);
                view_columns.extend(column..column + count);
            }
            view_ptr.push(view_columns.len());
        }
        // Each eliminated pose's border columns: those of its views.
        let pairs = &mut self.pairs;
        pairs.clear();
        let view_local = &mut self.view_local;
        view_local.clear();
        for v in 0..problem.used.len() {
            let columns = &view_columns[view_ptr[v]..view_ptr[v + 1]];
            let local = columns
                .iter()
                .map(|&column| local_of[column])
                .find(|&local| local != usize::MAX)
                .unwrap_or(usize::MAX);
            view_local.push(local);
            if local != usize::MAX {
                for &column in columns {
                    if border_of[column] != usize::MAX {
                        pairs.push((local, border_of[column]));
                    }
                }
            }
        }
        pairs.sort_unstable();
        pairs.dedup();
        let ptr = &mut self.ptr;
        ptr.clear();
        let cols = &mut self.cols;
        cols.clear();
        let mut cursor = 0;
        for l in 0..locals {
            ptr.push(cols.len());
            while cursor < pairs.len() && pairs[cursor].0 == l {
                cols.push(pairs[cursor].1);
                cursor += 1;
            }
        }
        ptr.push(cols.len());
        let entries = &mut self.entries;
        entries.clear();
        let entry_ptr = &mut self.entry_ptr;
        entry_ptr.clear();
        entry_ptr.push(0);
        for v in 0..problem.used.len() {
            let local = view_local[v];
            for &column in &view_columns[view_ptr[v]..view_ptr[v + 1]] {
                let b = border_of[column];
                entries.push(if b == usize::MAX {
                    Entry::Local(column - local_columns[local])
                } else if local == usize::MAX {
                    Entry::Border(b, 0)
                } else {
                    let own = &cols[ptr[local]..ptr[local + 1]];
                    Entry::Border(b, own.binary_search(&b).unwrap_or(0))
                });
            }
            entry_ptr.push(entries.len());
        }
        let coupled = cols.len();
        self.border = border;
        refill(&mut self.h_bb, border * border, 0.0);
        refill(&mut self.g_b, border, 0.0);
        refill(&mut self.h_ll, locals, [0.0; 36]);
        refill(&mut self.g_l, locals, [0.0; 6]);
        refill(&mut self.h_lb, 6 * coupled, 0.0);
        refill(&mut self.s, border * border, 0.0);
        refill(&mut self.rhs, border, 0.0);
        refill(&mut self.factors, locals, [0.0; 36]);
        refill(&mut self.y, 6 * coupled, 0.0);
        refill(&mut self.z, locals, [0.0; 6]);
    }

    /// The border index of a border problem column.
    fn border_index(&self, column: usize) -> usize {
        self.border_of[column]
    }

    /// Builds the blocks at `state` (the dense `normal_equations`, split).
    fn accumulate(&mut self, problem: &RigProblem<'_>, state: &RigState) {
        #[cfg(test)]
        if PREVIOUS_PATHS.with(|previous| previous.get()) {
            return self.accumulate_pointwise(problem, state);
        }
        let n = self.border;
        self.h_bb.fill(0.0);
        self.g_b.fill(0.0);
        self.h_ll.fill([0.0; 36]);
        self.g_l.fill([0.0; 6]);
        self.h_lb.fill(0.0);
        let mut block = ([0usize; BLOCK_COLUMNS], [[0.0; BLOCK_COLUMNS]; 2]);
        for (v, view) in problem.used.iter().enumerate() {
            let pv = &problem.views[view.index];
            let rejected = &problem.rejected[view.first_point..view.first_point + pv.object.len()];
            let local = self.view_local[v];
            let entries = &self.entries[self.entry_ptr[v]..self.entry_ptr[v + 1]];
            let (m, base) = if local == usize::MAX {
                (0, 0)
            } else {
                let start = self.ptr[local];
                (self.ptr[local + 1] - start, 6 * start)
            };
            // The view's cells, gathered into a dense block: each cell takes
            // this view's points in order, exactly as if summed in place
            // (a view's entries are distinct columns, so no two of its pairs
            // share a cell), and goes back with its mirror after them.
            let count = entries.len();
            let place = |a: usize, b: usize| -> Cell {
                match (entries[a], entries[b]) {
                    (Entry::Local(ka), Entry::Local(kb)) => Cell::Local(ka * 6 + kb, kb * 6 + ka),
                    (Entry::Local(ka), Entry::Border(_, place))
                    | (Entry::Border(_, place), Entry::Local(ka)) => {
                        Cell::Coupling(base + ka * m + place)
                    }
                    (Entry::Border(ia, _), Entry::Border(ib, _)) => {
                        Cell::Border(ia * n + ib, ib * n + ia)
                    }
                }
            };
            let mut h = [[0.0; BLOCK_COLUMNS]; BLOCK_COLUMNS];
            let mut g = [0.0; BLOCK_COLUMNS];
            for a in 0..count {
                g[a] = match entries[a] {
                    Entry::Local(ka) => self.g_l[local][ka],
                    Entry::Border(ia, _) => self.g_b[ia],
                };
                for b in a..count {
                    h[a][b] = match place(a, b) {
                        Cell::Local(i, _) => self.h_ll[local][i],
                        Cell::Coupling(i) => self.h_lb[i],
                        Cell::Border(i, _) => self.h_bb[i],
                    };
                }
            }
            for ((object, pixel), rejected) in pv.object.iter().zip(&pv.image).zip(rejected) {
                if *rejected {
                    continue;
                }
                let Some((r, points)) = problem.block(state, view, *object, *pixel, &mut block)
                else {
                    continue;
                };
                debug_assert_eq!(points, count);
                let w = robust_loss_weight((r[0] * r[0] + r[1] * r[1]).sqrt(), problem.loss);
                let j = &block.1;
                for a in 0..count {
                    g[a] += w * (j[0][a] * r[0] + j[1][a] * r[1]);
                }
                // Each pair's product is symmetric (`j_a j_b` and `j_b j_a`
                // are the same two products in the same sum), and each cell
                // of the blocks takes one term per point, so the upper
                // triangle's products fill both mirror cells unchanged.
                for a in 0..count {
                    let row = &mut h[a];
                    for b in a..count {
                        row[b] += w * (j[0][a] * j[0][b] + j[1][a] * j[1][b]);
                    }
                }
            }
            for a in 0..count {
                match entries[a] {
                    Entry::Local(ka) => self.g_l[local][ka] = g[a],
                    Entry::Border(ia, _) => self.g_b[ia] = g[a],
                }
                for b in a..count {
                    let value = h[a][b];
                    match place(a, b) {
                        Cell::Local(i, mirror) => {
                            self.h_ll[local][i] = value;
                            self.h_ll[local][mirror] = value;
                        }
                        Cell::Coupling(i) => self.h_lb[i] = value,
                        Cell::Border(i, mirror) => {
                            self.h_bb[i] = value;
                            self.h_bb[mirror] = value;
                        }
                    }
                }
            }
        }
    }

    /// [`Self::accumulate`] point by point into the blocks: the previous
    /// form, which the gathered one must match bit for bit.
    #[cfg(test)]
    fn accumulate_pointwise(&mut self, problem: &RigProblem<'_>, state: &RigState) {
        let n = self.border;
        self.h_bb.fill(0.0);
        self.g_b.fill(0.0);
        self.h_ll.fill([0.0; 36]);
        self.g_l.fill([0.0; 6]);
        self.h_lb.fill(0.0);
        let mut block = ([0usize; BLOCK_COLUMNS], [[0.0; BLOCK_COLUMNS]; 2]);
        for (v, view) in problem.used.iter().enumerate() {
            let pv = &problem.views[view.index];
            let rejected = &problem.rejected[view.first_point..view.first_point + pv.object.len()];
            let local = self.view_local[v];
            let entries = &self.entries[self.entry_ptr[v]..self.entry_ptr[v + 1]];
            let (m, base) = if local == usize::MAX {
                (0, 0)
            } else {
                let start = self.ptr[local];
                (self.ptr[local + 1] - start, 6 * start)
            };
            for ((object, pixel), rejected) in pv.object.iter().zip(&pv.image).zip(rejected) {
                if *rejected {
                    continue;
                }
                let Some((r, count)) = problem.block(state, view, *object, *pixel, &mut block)
                else {
                    continue;
                };
                debug_assert_eq!(count, entries.len());
                let w = robust_loss_weight((r[0] * r[0] + r[1] * r[1]).sqrt(), problem.loss);
                let j = &block.1;
                for a in 0..count {
                    let gradient = w * (j[0][a] * r[0] + j[1][a] * r[1]);
                    match entries[a] {
                        Entry::Local(ka) => self.g_l[local][ka] += gradient,
                        Entry::Border(ia, _) => self.g_b[ia] += gradient,
                    }
                }
                // Each pair's product is symmetric (`j_a j_b` and `j_b j_a`
                // are the same two products in the same sum), and each cell
                // of the blocks takes one term per point, so the upper
                // triangle's products fill both mirror cells unchanged.
                for a in 0..count {
                    for b in a..count {
                        let value = w * (j[0][a] * j[0][b] + j[1][a] * j[1][b]);
                        let mirror = a != b;
                        match (entries[a], entries[b]) {
                            (Entry::Local(ka), Entry::Local(kb)) => {
                                self.h_ll[local][ka * 6 + kb] += value;
                                if mirror {
                                    self.h_ll[local][kb * 6 + ka] += value;
                                }
                            }
                            (Entry::Local(ka), Entry::Border(_, place)) => {
                                self.h_lb[base + ka * m + place] += value;
                            }
                            (Entry::Border(_, place), Entry::Local(kb)) => {
                                self.h_lb[base + kb * m + place] += value;
                            }
                            (Entry::Border(ia, _), Entry::Border(ib, _)) => {
                                self.h_bb[ia * n + ib] += value;
                                if mirror {
                                    self.h_bb[ib * n + ia] += value;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// The Schur complement of the damped system (`lambda` times each
    /// diagonal, floored at 1e-9, added as in the dense solve) into `s` and
    /// `rhs`; `false` when an eliminated block is not positive definite.
    fn reduce(&mut self, lambda: f64) -> bool {
        let n = self.border;
        self.s.copy_from_slice(&self.h_bb);
        for a in 0..n {
            self.s[a * n + a] += lambda * self.h_bb[a * n + a].max(1e-9);
        }
        self.rhs.copy_from_slice(&self.g_b);
        for l in 0..self.local_columns.len() {
            let mut d = self.h_ll[l];
            for k in 0..6 {
                d[k * 7] += lambda * self.h_ll[l][k * 7].max(1e-9);
            }
            if !cholesky_factor_6(&mut d) {
                return false;
            }
            self.factors[l] = d;
            let (start, end) = (self.ptr[l], self.ptr[l + 1]);
            let m = end - start;
            let coupling = &self.h_lb[6 * start..6 * end];
            let y = &mut self.y[6 * start..6 * end];
            // Y = H_ll^-1 H_lb, column by column.
            for c in 0..m {
                let mut column = [0.0; 6];
                for k in 0..6 {
                    column[k] = coupling[k * m + c];
                }
                cholesky_substitute_6(&d, &mut column);
                for k in 0..6 {
                    y[k * m + c] = column[k];
                }
            }
            let mut z = self.g_l[l];
            cholesky_substitute_6(&d, &mut z);
            self.z[l] = z;
            let cols = &self.cols[start..end];
            for (i, &bi) in cols.iter().enumerate() {
                let mut sum = 0.0;
                for k in 0..6 {
                    sum += coupling[k * m + i] * z[k];
                }
                self.rhs[bi] -= sum;
                let row = &mut self.s[bi * n..bi * n + n];
                for (c, &bc) in cols.iter().enumerate() {
                    let mut sum = 0.0;
                    for k in 0..6 {
                        sum += coupling[k * m + i] * y[k * m + c];
                    }
                    row[bc] -= sum;
                }
            }
        }
        true
    }

    /// The damped step in problem columns; `false` when the damped system
    /// is not positive definite or the step is not finite.
    fn solve(&mut self, lambda: f64, step: &mut [f64]) -> bool {
        let n = self.border;
        if !self.reduce(lambda) || !cholesky_factor_dense(&mut self.s, n) {
            return false;
        }
        if !cholesky_substitute_dense(&self.s, n, &mut self.rhs) {
            return false;
        }
        for (b, &column) in self.border_columns.iter().enumerate() {
            step[column] = self.rhs[b];
        }
        for (l, &column) in self.local_columns.iter().enumerate() {
            let (start, end) = (self.ptr[l], self.ptr[l + 1]);
            let m = end - start;
            let y = &self.y[6 * start..6 * end];
            let cols = &self.cols[start..end];
            for k in 0..6 {
                let mut value = self.z[l][k];
                for (c, &b) in cols.iter().enumerate() {
                    value -= y[k * m + c] * self.rhs[b];
                }
                if !value.is_finite() {
                    return false;
                }
                step[column + k] = value;
            }
        }
        true
    }
}

/// Cholesky factor of a symmetric positive definite 6x6 (row-major) in its
/// lower triangle.
fn cholesky_factor_6(a: &mut [f64; 36]) -> bool {
    for i in 0..6 {
        for j in 0..=i {
            let mut sum = a[i * 6 + j];
            for k in 0..j {
                sum -= a[i * 6 + k] * a[j * 6 + k];
            }
            if i == j {
                if sum.is_nan() || sum <= 0.0 || !sum.is_finite() {
                    return false;
                }
                a[i * 6 + i] = sum.sqrt();
            } else {
                a[i * 6 + j] = sum / a[j * 6 + j];
            }
        }
    }
    true
}

/// Solves `L L^T x = b` in place with [`cholesky_factor_6`]'s factor.
fn cholesky_substitute_6(l: &[f64; 36], b: &mut [f64; 6]) {
    for i in 0..6 {
        let mut sum = b[i];
        for k in 0..i {
            sum -= l[i * 6 + k] * b[k];
        }
        b[i] = sum / l[i * 6 + i];
    }
    for i in (0..6).rev() {
        let mut sum = b[i];
        for k in i + 1..6 {
            sum -= l[k * 6 + i] * b[k];
        }
        b[i] = sum / l[i * 6 + i];
    }
}

fn lens_count(lens_model: LensModel) -> usize {
    match lens_model {
        LensModel::Pinhole => 5,
        LensModel::Fisheye => 4,
    }
}

/// Starting target poses in the camera from one view: a homography of the
/// points' best plane, and the DLT for a non-planar target, on the
/// undistorted normalised points.
/// An object point in its plane's frame and its undistorted image point.
type PlanePair = ([f64; 2], [f64; 2]);

fn initial_view_poses(
    object: &[Point3],
    image: &[PixelCoordinate],
    calibration: &CameraCalibration,
    (normalized, pairs): (&mut Vec<[f64; 2]>, &mut Vec<PlanePair>),
) -> Option<[Option<Se3Transform>; 2]> {
    normalized.clear();
    for pixel in image {
        let point = unproject_pixel(*pixel, calibration)?;
        normalized.push([point.x, point.y]);
    }
    // Centroid and scatter of the object points.
    let n = object.len() as f64;
    let mut centroid = [0.0; 3];
    for point in object {
        centroid[0] += point.x / n;
        centroid[1] += point.y / n;
        centroid[2] += point.z / n;
    }
    let mut scatter = [[0.0; 3]; 3];
    for point in object {
        let d = [
            point.x - centroid[0],
            point.y - centroid[1],
            point.z - centroid[2],
        ];
        for a in 0..3 {
            for b in 0..3 {
                scatter[a][b] += d[a] * d[b];
            }
        }
    }
    let spread = scatter[0][0] + scatter[1][1] + scatter[2][2];
    if spread.is_nan() || spread <= 0.0 {
        return None;
    }
    let normal = smallest_eigenvector(scatter);
    let mut flatness = 0.0;
    for a in 0..3 {
        for b in 0..3 {
            flatness += normal[a] * scatter[a][b] * normal[b];
        }
    }
    // A plane through the points always; the DLT too when they are not
    // coplanar (near-planar sets, such as tags on one wall, can fit either
    // better).
    let dlt = (flatness > 1e-8 * spread && object.len() >= 6)
        .then(|| dlt_pose(object, normalized, centroid, spread / n))
        .flatten();
    Some([
        planar_pose(object, normalized, centroid, normal, pairs),
        dlt,
    ])
}

/// The pose of a planar target: a homography from the plane's own 2D frame.
fn planar_pose(
    object: &[Point3],
    normalized: &[[f64; 2]],
    centroid: [f64; 3],
    normal: [f64; 3],
    pairs: &mut Vec<PlanePair>,
) -> Option<Se3Transform> {
    // Plane frame: z along the normal, x along the axis least aligned with it.
    let mut axis = [0.0; 3];
    let least = (0..3)
        .min_by(|&a, &b| normal[a].abs().total_cmp(&normal[b].abs()))
        .unwrap_or(0);
    axis[least] = 1.0;
    let dot = axis[0] * normal[0] + axis[1] * normal[1] + axis[2] * normal[2];
    let mut ex = [
        axis[0] - dot * normal[0],
        axis[1] - dot * normal[1],
        axis[2] - dot * normal[2],
    ];
    let length = (ex[0] * ex[0] + ex[1] * ex[1] + ex[2] * ex[2]).sqrt();
    for value in &mut ex {
        *value /= length;
    }
    let ey = [
        normal[1] * ex[2] - normal[2] * ex[1],
        normal[2] * ex[0] - normal[0] * ex[2],
        normal[0] * ex[1] - normal[1] * ex[0],
    ];
    // target_from_plane: columns ex, ey, normal, origin at the centroid.
    let target_from_plane = Se3Transform {
        rotation: crate::RotationMatrix3 {
            m: [
                [ex[0], ey[0], normal[0]],
                [ex[1], ey[1], normal[1]],
                [ex[2], ey[2], normal[2]],
            ],
        },
        translation: Translation3 {
            x: centroid[0],
            y: centroid[1],
            z: centroid[2],
        },
    };
    pairs.clear();
    pairs.extend(object.iter().zip(normalized).map(|(point, image)| {
        let d = [
            point.x - centroid[0],
            point.y - centroid[1],
            point.z - centroid[2],
        ];
        (
            [
                d[0] * ex[0] + d[1] * ex[1] + d[2] * ex[2],
                d[0] * ey[0] + d[1] * ey[1] + d[2] * ey[2],
            ],
            *image,
        )
    }));
    let h = dlt_homography(pairs)?;
    let pose = initial_pose(&h, &[1.0, 1.0, 0.0, 0.0]).ok()?;
    let camera_from_plane = Se3Transform {
        rotation: rodrigues_to_matrix(pose.rotation),
        translation: pose.translation,
    };
    Some(se3_compose(
        camera_from_plane,
        se3_inverse(target_from_plane),
    ))
}

/// The pose of a non-planar target: the direct linear transform of the
/// projection matrix, with Hartley normalisation of the object points.
fn dlt_pose(
    object: &[Point3],
    normalized: &[[f64; 2]],
    centroid: [f64; 3],
    mean_square: f64,
) -> Option<Se3Transform> {
    let scale = (3.0 / mean_square).sqrt();
    let mut normal = [[0.0; 12]; 12];
    for (point, image) in object.iter().zip(normalized) {
        let x = [
            (point.x - centroid[0]) * scale,
            (point.y - centroid[1]) * scale,
            (point.z - centroid[2]) * scale,
            1.0,
        ];
        let (u, v) = (image[0], image[1]);
        let mut rows = [[0.0; 12]; 2];
        for k in 0..4 {
            rows[0][k] = x[k];
            rows[0][8 + k] = -u * x[k];
            rows[1][4 + k] = x[k];
            rows[1][8 + k] = -v * x[k];
        }
        for row in rows {
            for a in 0..12 {
                for b in 0..12 {
                    normal[a][b] += row[a] * row[b];
                }
            }
        }
    }
    let p = smallest_eigenvector(normal);
    // P = [M | p4] maps normalised object points; M = s R.
    let m = [[p[0], p[1], p[2]], [p[4], p[5], p[6]], [p[8], p[9], p[10]]];
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    if !det.is_finite() || det.abs() < 1e-300 {
        return None;
    }
    let s = det.cbrt();
    let mut r = m;
    for row in &mut r {
        for value in row.iter_mut() {
            *value /= s;
        }
    }
    let rotation = orthonormalize(r);
    // The object-normalised frame: X_n = scale (X - centroid), so
    // camera = R X_n + t_n with t_n = p4 / s; in object units
    // camera = scale (R (X - centroid)) + t_n, then divide by scale.
    let t_n = [p[3] / s, p[7] / s, p[11] / s];
    let rc = transform_point(
        &Se3Transform {
            rotation,
            translation: Translation3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        },
        Point3 {
            x: centroid[0],
            y: centroid[1],
            z: centroid[2],
        },
    );
    let pose = Se3Transform {
        rotation,
        translation: Translation3 {
            x: t_n[0] / scale - rc.x,
            y: t_n[1] / scale - rc.y,
            z: t_n[2] / scale - rc.z,
        },
    };
    // The DLT's sign is free: a target behind the camera is the other one.
    let in_front = object
        .iter()
        .filter(|point| transform_point(&pose, **point).z > 0.0)
        .count();
    (2 * in_front >= object.len()).then_some(pose)
}
