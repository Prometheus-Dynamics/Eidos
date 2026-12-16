//! The per-frame estimator behind [`crate::LiveMapper`].

/// One tag's sighting in a frame: its id and its four refined corners.
#[derive(Clone, Copy)]
pub(crate) struct Sighting {
    pub(crate) id: u32,
    pub(crate) corners: [PixelCoordinate; 4],
}
use crate::api::{
    AlignmentState, CalibrationInfo, CameraSetup, FrameInput, FrameOutput, FrameSource, HalfLevel,
    Hypothesis, KeyframeMove, LoopCorrection, MapDelta, MapError, MapSizes, MapSnapshot,
    MapperConfig, ObservedTag, PointRecord, PoseEstimate, PoseFrom, PosePrior, PosedFrame,
    PredictedPose, RigPose, Status, TagRecord, TrackedFeature, TrackingState, TrajectoryCorrection,
    TrajectoryDelta, TrajectoryPose, WeakPose,
};
use crate::calibrate::{MIN_VIEW_SIDE_PX, VIEW_GAP_S, tag_geometry};
use crate::guided;
use crate::held::{MapFrame, MapFrameRead};
use crate::mapfile::{FileKeyframe, FilePoint, FileTag, MapFile};
use eidos_frame::BorrowedLuma;
use eidos_frame::pyramid::{
    FrameLevels, box_downscale_luma_into, box_downscale_luma_into_ref, box_downscale_luma_ref,
};
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::fmt::Write as _;
use std::ops::{Index, RangeInclusive};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use eidos_calibration::{
    CalibrationPointPair, CalibrationView, CameraCalibration, CameraIntrinsics, IntrinsicsSigma,
    KnownTag, KnownTagPoses, OnlineFrame, OnlineRefineConfig, OnlineRefinement, PixelCoordinate,
    PnpRansacConfig, PnpRefineConfig, Point2, Point3, PoseCovarianceOptions, PoseCovarianceScratch,
    ProjectionMatrix3x4, Rig, RigCalibrationConfig, RigCalibrationFit, RigCamera, RigPoseConfig,
    RigPoseEstimate, RigPoseSolver, RigTagObservation, RigTarget, RigTargetView, RigViewCache,
    RobustLoss, RotationMatrix3, Se3Transform, TagCorners, Translation3, calibrate_rig_warm,
    project_camera_point, project_camera_point_checked, refine_online, refine_online_from,
    refine_pose_covariance_into, refine_pose_covariance_with, refine_pose_lm,
    refine_pose_lm_weighted, reprojection_rms, se3_adjoint_covariance, se3_compose, se3_identity,
    se3_inverse, so3_orthonormalize, solve_pnp_ransac, solve_square_pnp, square_object_corners,
    triangulate_point, unproject_pixel,
};
use eidos_core::catalog::OpParams;
use eidos_core::{
    BufferSize, ColorRange, ColorSpace, FourCc, FrameEntry, FrameLease, FramePool, FrameRef,
    MediaFormat, Resolution, packed_layouts,
};
use eidos_detectors::aruco::{TrackedTagArgs, TrackedTagOutput};
use eidos_detectors::catalog::TrackedDetectorParams;
use eidos_estimation::{
    FactorGraph, LandmarkId, LandmarkPrior, PixelObservation, PoseId, PoseSigma,
    RigCamera as GraphCamera, Sim3Config, Sim3Constraint, Sim3NodeId, Sim3PoseGraph, Solver,
    SolverConfig, Timestamp, pose_sigma, reference_pose_covariance, sim3_from_se3,
};

use eidos_features::{
    BinaryDescriptors, Brief, BriefConfig, BruteForceMatcher, DMatch, GoodFeatures,
    GoodFeaturesConfig, KeyPoint, KnnMatches, ratio_test,
};
use eidos_motion::{
    FrameGeneration, MotionPoint, SparseFlowObservation, SparseFlowStatus, SparseLucasKanade,
    SparseLucasKanadeArgs, SparseLucasKanadeConfig,
};

type BoxError = Box<dyn std::error::Error>;

const KEYFRAME_EVERY: usize = 5;
/// Bundle-adjustment iterations of a feature-only keyframe window.
const BA_ITERATIONS: u32 = 8;
/// Bundle-adjustment iterations of a tag-anchored keyframe window (fixed tag
/// corners already anchor scale and frame, so 6 LM iterations converge).
const TAG_WINDOW_BA_ITERATIONS: u32 = 6;
/// Levenberg-Marquardt iterations of the tag map's calibration, which starts
/// from the previous one.
const TAG_MAP_ITERATIONS: u32 = 50;
/// The same per frame when a map budget is set: the calibration then runs
/// a few iterations of each call instead of all of them at once.
const TAG_MAP_BUDGET_ITERATIONS: u32 = 4;
/// Commits queued beyond which the map work runs regardless of the budget.
const MAX_QUEUED_COMMITS: usize = 3;
const WINDOW_KEYFRAMES: usize = 8;
/// The window of a feature-only stretch (no tag view for `FEATURE_ONLY_FRAMES`
/// frames): longer, so the points' poses are adjusted over more keyframes
/// while nothing else anchors them.
const FEATURE_WINDOW_KEYFRAMES: usize = 16;
const FEATURE_ONLY_FRAMES: usize = 30;
/// The fewest points a window keyframe must share with the keyframes before
/// it to be adjusted against them (see `window_build`).
const WINDOW_LINK_POINTS: usize = 6;
/// The window BA keeps a sighting's Jacobian until the steps since its
/// linearization have changed it by about this fraction (its point's move in
/// the camera over its depth, plus the rotation): the iterations after the
/// first move few points far, so most sightings keep theirs.
const WINDOW_RELINEARIZE: f64 = 3e-3;
/// Feature relocalization while lost backs off: the wait doubles after each
/// failed attempt, from one frame at 120 fps up to a tenth of a second.
const RELOC_GAP_MIN_NS: i64 = 8_333_333;
const RELOC_GAP_MAX_NS: i64 = 100_000_000;
/// Corners a relocalization attempt matches against a loaded map (the
/// strongest ones): the attempt's cost is its corners times the map's points.
const RELOC_LOADED_QUERIES: usize = 150;
/// Inliers a feature relocalization needs, and the features a map must have
/// for one to be tried (the same gate as the search itself).
const RELOC_MIN_INLIERS: usize = 12;
const RELOC_MIN_MAP_POINTS: usize = 50;
/// A tag candidate is confirmed by at least this many guided matches. The
/// count is the discriminator: on the test recording a true candidate gives a
/// median of 17 matches (29 at the tag return after the off-window), a wrong
/// room map at most 5. The guided RMS is a sanity bound only (its reprojection
/// error is near 7 px at this search radius, for true and wrong alike).
const GUIDED_MIN_INLIERS: usize = 12;
const GUIDED_MAX_RMS_PX: f64 = 8.0;
/// A relocalized pose is confirmed by independent evidence that agrees with it
/// within this distance (see `confirmation`). Frames that pass no check wait up
/// to `COAST` frames, then the candidate is dropped.
const RELOC_AGREE_M: f64 = 0.3;
/// A tag corner's pixel noise in the window adjustment: the corner
/// detector's floor, measured at about 0.3 px. Features keep 1 px.
const TAG_CORNER_SIGMA_PX: f64 = 0.3;
/// Weight of a new sample in a tag's placement excess (a running mean).
const TAG_EXCESS_WEIGHT: f64 = 0.1;
/// Cap on a tag's placement excess, px^2 (sigma of about 2 px). Uncapped, a
/// tag down-weighted by the window's poses drifting from it keeps its
/// residuals growing, and its weight falls further (feedback).
const TAG_EXCESS_MAX_PX2: f64 = 4.0;
const MIN_TRACK_SPACING: f32 = 14.0;
/// Frames without an unambiguous tag view after which seeing tags again
/// closes a loop.
const LOOP_GAP: usize = 60;
/// A frame's fit that misses a tag corner by more than this, px, gives way to
/// the tags' own pose (see the solve's tags-led fit).
const TAG_MISFIT_PX: f64 = 4.0;
/// A mapped tag whose placement is known to this position sigma, m, or
/// better can overrule the points and judge the map's scale; one placed from a
/// short or distant look (its sigma can reach metres) cannot.
const TRUSTED_TAG_SIGMA_M: f64 = 0.1;

/// Whether the mapped tag `id` is placed precisely enough to overrule the
/// points ([`TRUSTED_TAG_SIGMA_M`]).
fn tag_trusted(tag_cov: &BTreeMap<u32, [[f64; 6]; 6]>, id: u32) -> bool {
    tag_cov.get(&id).is_some_and(|c| {
        (0..3).all(|i| c[3 + i][3 + i] <= TRUSTED_TAG_SIGMA_M * TRUSTED_TAG_SIGMA_M)
    })
}
/// Frames a pose prediction outlives the last posed frame.
const COAST: usize = 10;
/// Coasting while no mapped tag is in view: relocalizing on features alone
/// rarely succeeds, so the prediction carries the camera through longer gaps.
const COAST_FEATURES: usize = 50;
const INLIER_PX: f64 = 4.0;
/// The pose refinement's weight of a map point that is not confident (short
/// baseline, far, or off its sightings after a window adjustment): it still
/// counts, but a floor below the tag corners and confident points.
const WEAK_POINT_WEIGHT: f64 = 0.25;
/// Shadow alternates kept at once, and the frames an alternate must lead over
/// the committed pose before it takes over.
/// The best alternate takes over at `COMMIT_RATIO` (likelihood ratio); one
/// `PRUNE_RATIO` behind is dropped.
const COMMIT_RATIO: f64 = 20.0;
const PRUNE_RATIO: f64 = 50.0;
const MAX_ALTERNATES: usize = 8;
/// Whether an alternate may take over from the committed pose. Off: the
/// committed pose is main's, and the alternates are only scored and reported.
/// On, it regresses the tags-off 400-1100 run and the all-tags jumps (see the
/// CHANGELOG).
const ALTERNATE_TAKEOVER: bool = true;
/// A takeover needs this many frames without a mapped tag in view (the
/// feature-only stretches, where it helps); with tags in view main decides.
const TAKEOVER_TAG_GAP: usize = 5;
const SWITCH_FRAMES: usize = 3;
/// Poses closer than this (metres, pose distance) are the same hypothesis.
const MERGE_DISTANCE: f64 = 0.01;
/// The motion prior: a pose `d` metres from the prediction has log-likelihood
/// `-(d / MOTION_SIGMA_M)^2 / 2`.
const MOTION_SIGMA_M: f64 = 0.05;
/// Pixel noise of a correspondence, and the share of correspondences that
/// are outliers (a uniform density over the image).
/// Most evidence per frame an alternate can gain or lose, in nats: a frame
/// is one observation of the scene, not one per point.
const LEAD_CAP: f64 = 3.0;
/// A single tag whose IPPE pair fits about equally (its own ambiguity, see
/// `SquarePoseSolution::ambiguity`, above this) is weak evidence on its own.
const LONE_AMBIGUITY: f64 = 0.5;
/// Tags this small (side, pixels) seen without a motion prediction are held
/// unless features back them. Far tags seen nearly head-on have a rotation
/// error of several degrees, which at 3-4 m is 30-50 cm of camera position.
const SMALL_TAG_PX: f64 = 30.0;
/// A lone ambiguous tag this small is not kept as a keyframe sighting, so the
/// window bundle adjustment and the tag map cannot move poses or tags to it.
const LONE_KEYFRAME_TAG_PX: f64 = 32.0;
/// Bootstrap by window, for tags too far for the precise start: the smallest
/// side (px) that may start the map, the largest implied camera sigma (m) a
/// sample may carry, and the window's length (ns) over which the tags' poses
/// must hold still. Each sample must follow the last within `BOOT_GAP_NS`,
/// by at most `BOOT_STEP_M` and `BOOT_STEP_RAD` for each tag in view (a
/// branch flip of an ambiguous tag is a jump of about that size, and the
/// corner noise of a 30 px tag is about the same).
const BOOT_MIN_PX: f64 = 20.0;
const BOOT_SIGMA_M: f64 = 1.0;
const BOOT_WINDOW_NS: i64 = 300_000_000;
const BOOT_GAP_NS: i64 = 100_000_000;
const BOOT_STEP_M: f64 = 0.10;
const BOOT_STEP_RAD: f64 = 10.0 * std::f64::consts::PI / 180.0;
/// Two branches that both hold still and differ by more than this (radians)
/// are an unresolved tilt: the map does not start.
const BOOT_BRANCH_RAD: f64 = 8.0 * std::f64::consts::PI / 180.0;
/// Features that back a frame's tags against a held pose.
const WEAK_FEATURES: usize = 15;
/// A held pose's rotation sd (degrees) is this over the tag's side in pixels,
/// clamped to 4 to 20 degrees: a far small tag's IPPE pair and its corner
/// noise leave several degrees of rotation, which the solver's covariance
/// does not carry (it reads the corners as exact).
const HELD_ROT_DEG_PX: f64 = 250.0;
/// EM rounds for a frame's inlier share and scale.
const EM_ROUNDS: usize = 5;
/// Forward-backward LK check: a track whose backward flow misses its start by
/// more than this (pixels) is dropped.
const FB_PX: f32 = 0.5;

/// The sightings of a frame from the internal detector, given its half-size level.
pub(crate) fn detect_tags(
    detector: &mut eidos_detectors::aruco::TrackedTagDetector,
    out: &mut TrackedTagOutput,
    frame: FrameRef<'_>,
    level: FrameRef<'_>,
) -> Result<Vec<Sighting>, BoxError> {
    detector.apply_into(TrackedTagArgs { frame, level }, out)?;
    Ok(sightings_of(out))
}

/// The sightings of a detector output: its kept detections with their
/// refined corners, in the detector's marker order.
pub(crate) fn sightings_of(out: &TrackedTagOutput) -> Vec<Sighting> {
    let mut sightings = Vec::new();
    sightings_into(out, &mut sightings);
    sightings
}

/// [`sightings_of`] into `sightings` (cleared first).
fn sightings_into(out: &TrackedTagOutput, sightings: &mut Vec<Sighting>) {
    sightings.clear();
    sightings.extend(
        out.validated
            .kept
            .items
            .iter()
            .zip(&out.refined.items)
            .map(|(d, r)| Sighting {
                id: d.id,
                corners: r.corners.map(|p| PixelCoordinate {
                    u: f64::from(p.x),
                    v: f64::from(p.y),
                }),
            }),
    );
}

/// Coarser levels the caller provided for a frame (see
/// [`FrameInput::pyramid`]).
#[derive(Clone, Copy)]
pub(crate) struct Provided<'a> {
    pub views: &'a [BorrowedLuma<'a>],
    pub trusted: bool,
}

/// Frame buffers, one pool per pyramid level (level 0 the frame). A pool
/// holds buffers of one size, so a buffer is never regrown, and zero-filled,
/// from one level's size to another's on every frame.
pub(crate) struct LevelPools {
    sizes: [usize; POOLED_LEVELS],
    frames: usize,
    pools: [OnceLock<FramePool<()>>; POOLED_LEVELS],
}

/// The levels [`LevelPools`] keeps apart; deeper ones share the last pool.
const POOLED_LEVELS: usize = 4;

impl LevelPools {
    /// Pools for `width` x `height` frames, each keeping up to `frames`
    /// buffers. Nothing is made up front: a caller that never needs a level
    /// (or never copies a frame) holds none of its buffers.
    pub(crate) fn lazy(width: usize, height: usize, frames: usize) -> Self {
        let mut sizes = [0usize; POOLED_LEVELS];
        for (k, slot) in sizes.iter_mut().enumerate() {
            *slot = ((width >> k) * (height >> k)).max(1);
        }
        Self {
            sizes,
            frames: frames.max(1),
            pools: std::array::from_fn(|_| OnceLock::new()),
        }
    }

    fn level(&self, k: usize) -> Result<&FramePool<()>, BoxError> {
        let idx = k.min(POOLED_LEVELS - 1);
        if let Some(pool) = self.pools[idx].get() {
            return Ok(pool);
        }
        let pool = FramePool::host(self.frames, BufferSize::new(self.sizes[idx], 0))?;
        Ok(self.pools[idx].get_or_init(|| pool))
    }
}

/// Copies one strided grey view into a pooled frame (the one copy per frame)
/// and returns it beside its pyramid levels: the provided levels that are
/// exact (or trusted), then level 1 built from the frame if none was provided.
/// The view must be validated.
pub(crate) fn lease(
    view: BorrowedLuma<'_>,
    pools: &LevelPools,
    frame: usize,
    provided: Option<Provided<'_>>,
) -> Result<(FrameLease, FrameLevels), BoxError> {
    let base = copy_grey(view.as_borrowed(), pools.level(0)?, frame)?;
    let mut levels = FrameLevels::new();
    if let Some(provided) = provided {
        let mut parent = view.as_borrowed();
        for (k, level) in provided.views.iter().enumerate() {
            if level.width() != parent.width() / 2
                || level.height() != parent.height() / 2
                || (!provided.trusted
                    && !is_box_reduction(parent.as_borrowed(), level.as_borrowed()))
            {
                break;
            }
            levels.push(copy_grey(level.as_borrowed(), pools.level(k + 1)?, frame)?);
            parent = level.as_borrowed();
        }
    }
    if levels.is_empty() {
        levels.push(box_downscale_into_pool(&base, pools.level(1)?, frame)?);
    }
    Ok((base, levels))
}

/// Box-downscales `src` by 2x2 into a frame acquired from `pool`.
fn box_downscale_into_pool(
    src: &FrameLease,
    pool: &FramePool<()>,
    frame: usize,
) -> Result<FrameLease, BoxError> {
    let res = src.format().resolution;
    let (w, h) = (res.width.get() / 2, res.height.get() / 2);
    let resolution = Resolution::new(w, h).ok_or("size")?;
    let format = MediaFormat::new(
        FourCc::GREY,
        resolution,
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    let layouts = packed_layouts(FourCc::GREY, w, h, Some(1), None)?;
    let mut dst = pool.acquire(FrameEntry::new(0, frame as u64, format, layouts))?;
    box_downscale_luma_into(src, &mut dst)?;
    Ok(dst)
}

/// The offered half-size level of `current` when it can stand in for the box
/// reduction: the right size, and trusted or exact on sampled rows.
fn usable_half<'a>(
    current: FrameRef<'a>,
    given: Option<HalfLevel<'a>>,
) -> Result<Option<FrameRef<'a>>, BoxError> {
    let Some(HalfLevel { level, trusted }) = given else {
        return Ok(None);
    };
    let (parent, child) = (
        BorrowedLuma::from_frame_ref(current)?,
        BorrowedLuma::from_frame_ref(level)?,
    );
    let usable = child.width() == parent.width() / 2
        && child.height() == parent.height() / 2
        && (trusted || is_box_reduction(parent, child));
    Ok(usable.then_some(level))
}

/// A copy of a strided grey view as a pooled frame, tight rows.
fn copy_grey(
    view: BorrowedLuma<'_>,
    pool: &FramePool<()>,
    frame: usize,
) -> Result<FrameLease, BoxError> {
    let (width, height) = (view.width(), view.height());
    let resolution = Resolution::new(width as u32, height as u32).ok_or("size")?;
    let format = MediaFormat::new(
        FourCc::GREY,
        resolution,
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    let layouts = packed_layouts(FourCc::GREY, width as u32, height as u32, Some(1), None)?;
    let mut lease = pool.acquire(FrameEntry::new(0, frame as u64, format, layouts))?;
    {
        let mut planes = lease.write().ok_or("writable")?;
        let dst = planes.plane(0).ok_or("plane")?.data;
        for y in 0..height {
            let src = &view.data()[y * view.stride()..y * view.stride() + width];
            dst[y * width..(y + 1) * width].copy_from_slice(src);
        }
    }
    Ok(lease)
}

/// Whether `child` is the 2x2 box reduction of `parent` (`(a + b + c + d +
/// 2) / 4` per output, odd remainders dropped), checked on every 32nd row and
/// the last one: a sampled test, about 1% of the reduction's work.
fn is_box_reduction(parent: BorrowedLuma<'_>, child: BorrowedLuma<'_>) -> bool {
    let rows = (0..child.height())
        .step_by(32)
        .chain(child.height().checked_sub(1));
    rows.into_iter().all(|y| {
        let top = &parent.data()[2 * y * parent.stride()..];
        let bottom = &parent.data()[(2 * y + 1) * parent.stride()..];
        (0..child.width()).all(|x| {
            let sum = u32::from(top[2 * x])
                + u32::from(top[2 * x + 1])
                + u32::from(bottom[2 * x])
                + u32::from(bottom[2 * x + 1]);
            u32::from(child.data()[y * child.stride() + x]) == (sum + 2) / 4
        })
    })
}

/// The standard deviations of a pose without a usable covariance (1 m and
/// 90 deg), as a covariance: the variances of those sigmas.
/// Nanoseconds since the Unix epoch now (0 when the clock is before it).
fn created_unix_ns() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64)
}

/// The prior covariance of a point triangulated from view `a` (camera centre
/// `centre`, depth `z` along its axis) and a view `baseline` metres away:
/// one pixel of noise per view, so the lateral sigma is `z / f` and the sigma
/// along the ray `z^2 / (f baseline)`, with `f` the focal length. The point
/// and centre are in the map frame; the ray is `point - centre`.
fn triangulation_covariance(
    point: Point3,
    centre: Translation3,
    z: f64,
    baseline: f64,
    focal: f64,
) -> [[f64; 3]; 3] {
    let d = [point.x - centre.x, point.y - centre.y, point.z - centre.z];
    let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-12);
    let u = [d[0] / n, d[1] / n, d[2] / n];
    let lateral = (z / focal).powi(2);
    let depth = (z * z / (focal * baseline.max(1e-6))).powi(2);
    let mut c = [[0.0; 3]; 3];
    for (i, row) in c.iter_mut().enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            let eye = if i == j { lateral } else { 0.0 };
            *v = eye + (depth - lateral) * u[i] * u[j];
        }
    }
    c
}

fn unknown_covariance() -> [[f64; 6]; 6] {
    let mut c = [[0.0; 6]; 6];
    for (i, row) in c.iter_mut().enumerate() {
        row[i] = if i < 3 {
            (std::f64::consts::FRAC_PI_2).powi(2)
        } else {
            1.0
        };
    }
    c
}

/// `t * p` in the reference frame: the pose `p` (`reference_from_camera` in
/// the map frame) moved by `t` (`reference_from_map`). The identity keeps `p`
/// bit for bit.
fn to_reference(t: &Se3Transform, p: &Se3Transform) -> Se3Transform {
    if *t == se3_identity() {
        *p
    } else {
        se3_compose(*t, *p)
    }
}

fn point_to_reference(t: &Se3Transform, p: Point3) -> Point3 {
    if *t == se3_identity() { p } else { apply(t, p) }
}

/// Streams a frame the map has just posed (see [`TrajectoryDelta`]): its
/// pose and sigma in the reference frame, with the corrections it includes.
#[allow(clippy::too_many_arguments)]
fn stream_pose(
    stream: &mut TrajectoryDelta,
    revision: u64,
    to_ref: &Se3Transform,
    align: &[[f64; 6]; 6],
    frame: usize,
    pose: &Se3Transform,
    cov: Option<&[[f64; 6]; 6]>,
    keyframe: bool,
) {
    stream.poses.push(TrajectoryPose {
        frame,
        pose: to_reference(to_ref, pose),
        sigma: posed_sigma(to_ref, align, pose, cov),
        keyframe,
        revision,
    });
}

/// Streams the move of the frames `from ..= to` by `moved`, a similarity of
/// the map frame (a point `p` goes to `s R p + t`): the stream's
/// correction is the same move in the reference frame.
fn stream_correction(
    stream: &mut TrajectoryDelta,
    revision: &mut u64,
    to_ref: &Se3Transform,
    (from, to): (usize, usize),
    moved: eidos_calibration::Sim3Transform,
) {
    let a = eidos_calibration::sim3_from_se3(*to_ref);
    let transform = eidos_calibration::sim3_compose(
        eidos_calibration::sim3_compose(a, moved),
        eidos_calibration::sim3_inverse(a),
    );
    *revision += 1;
    stream.corrections.push(TrajectoryCorrection {
        from_seq: from,
        to_seq: to,
        transform,
        revision: *revision,
    });
}

/// The similarity of the map frame a loop correction moves a keyframe span
/// by: a frame at `p` that hangs from the keyframe `old` (corrected to
/// `fixed`, scale `s`) goes to `fixed (s (old^-1 p))`, which is the point map
/// `x -> s R x + t` with `R = R_fixed R_old^T` and `t = t_fixed - s R t_old`,
/// the orientation turning by `R`.
fn loop_segment_move(
    old: &Se3Transform,
    fixed: &Se3Transform,
    s: f64,
) -> eidos_calibration::Sim3Transform {
    let rotation = se3_compose(*fixed, se3_inverse(*old)).rotation;
    let m = rotation.m;
    let o = old.translation;
    let r = |i: usize| m[i][0] * o.x + m[i][1] * o.y + m[i][2] * o.z;
    eidos_calibration::Sim3Transform {
        rotation,
        translation: Translation3 {
            x: fixed.translation.x - s * r(0),
            y: fixed.translation.y - s * r(1),
            z: fixed.translation.z - s * r(2),
        },
        scale: s,
    }
}

/// Streams one frame's pose moving from `old` to `new` (map frame), if it moved.
fn stream_move(
    stream: &mut TrajectoryDelta,
    revision: &mut u64,
    to_ref: &Se3Transform,
    frame: usize,
    old: &Se3Transform,
    new: &Se3Transform,
) {
    if old == new {
        return;
    }
    let moved = eidos_calibration::sim3_from_se3(se3_compose(*new, se3_inverse(*old)));
    stream_correction(stream, revision, to_ref, (frame, frame), moved);
}

/// The solver's pose covariance in the library's convention: the covariance
/// of the left perturbation `exp([w, v]^) pose` (rotation first, `w` and `v`
/// in the pose's target frame). The solver perturbs the rotation on the left
/// and adds the translation, `t' = t + u`; to first order the same motion is
/// `v = u + t x w`, so the covariance is `M C M^T` with `M` the identity plus
/// the cross-product block `[t]x` in the translation rows (as
/// `eidos_aruco::left_perturbation_covariance`). The loud default is kept.
fn left_perturbation_covariance(pose: &Se3Transform, c: &[[f64; 6]; 6]) -> [[f64; 6]; 6] {
    if *c == unknown_covariance() {
        return *c;
    }
    let t = pose.translation;
    let mut m = [[0.0; 6]; 6];
    for (i, row) in m.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    m[3][1] = -t.z;
    m[3][2] = t.y;
    m[4][0] = t.z;
    m[4][2] = -t.x;
    m[5][0] = -t.y;
    m[5][1] = t.x;
    let mut mc = [[0.0; 6]; 6];
    for a in 0..6 {
        for b in 0..6 {
            mc[a][b] = (0..6).map(|k| m[a][k] * c[k][b]).sum();
        }
    }
    let mut out = [[0.0; 6]; 6];
    for a in 0..6 {
        for b in 0..6 {
            out[a][b] = (0..6).map(|k| mc[a][k] * m[b][k]).sum();
        }
    }
    out
}

/// The rotation sd (rad) that every pose's stored covariance is at least:
/// the mapper's own unmodeled error, a rigid error of the map that the
/// per-frame normal matrix cannot see. Measured on the synthetic room's
/// ground truth (the live rotation error's rms, about 0.3 deg), and the
/// reference allowance the offline video needs for its 95% bound.
const MAP_ROT_FLOOR_RAD: f64 = 0.005;

/// The translation sd (m) of that floor: the synthetic room's live position
/// error rms (1 to 2 cm).
const MAP_TRN_FLOOR_M: f64 = 0.01;

/// `c` with the map's rigid-error floor added to its diagonal, in the map
/// frame's left-perturbation convention (see [`left_perturbation_covariance`]).
/// A pose's motion prior is the caller's, so this never moves a pose; the
/// unknown (loud) covariance is kept.
fn map_floor(c: [[f64; 6]; 6]) -> [[f64; 6]; 6] {
    if c == unknown_covariance() {
        return c;
    }
    let mut out = c;
    for (i, row) in out.iter_mut().enumerate() {
        let floor = if i < 3 {
            MAP_ROT_FLOOR_RAD
        } else {
            MAP_TRN_FLOOR_M
        };
        row[i] += floor * floor;
    }
    out
}

/// A map-frame covariance (a left perturbation, see
/// [`left_perturbation_covariance`]) in the reference frame: the full adjoint
/// of `to_ref`, since `to_ref exp(xi) = exp(Ad xi) to_ref` moves the
/// translation with the rotation too, plus the alignment's own covariance
/// `align` (see [`alignment_covariance`]). The identity alignment and the loud
/// default keep it bit for bit.
fn reference_covariance(
    to_ref: &Se3Transform,
    align: &[[f64; 6]; 6],
    c: &[[f64; 6]; 6],
) -> [[f64; 6]; 6] {
    if *c == unknown_covariance() {
        return *c;
    }
    let moved = if *to_ref == se3_identity() {
        *c
    } else {
        se3_adjoint_covariance(*to_ref, c)
    };
    if *align == [[0.0; 6]; 6] {
        moved
    } else {
        add_covariance(&moved, align)
    }
}

/// A pose's standard deviations from its covariance in the convention of
/// [`left_perturbation_covariance`], the pose's position `t`: the rotation's
/// are the diagonal's. The position's are the spread of the position itself.
/// A left perturbation moves the position by `v - t x w`, not by `v`, so the
/// translation block alone would overstate it by the lever arm of the
/// rotation. The loud default gives [`UNKNOWN_SIGMA`].
fn sigma_of_covariance(c: &[[f64; 6]; 6], t: &Translation3) -> PoseSigma {
    if *c == unknown_covariance() {
        return UNKNOWN_SIGMA;
    }
    let mut sigma = pose_sigma(c);
    let [x, y, z] = [t.x, t.y, t.z];
    // [t]x: the rows of `t x w` over the rotation increment.
    let cross = [[0.0, -z, y], [z, 0.0, -x], [-y, x, 0.0]];
    for (i, position) in sigma.position_m.iter_mut().enumerate() {
        // The displacement's row: `v_i - (t x w)_i`.
        let mut row = [0.0; 6];
        for k in 0..3 {
            row[k] = -cross[i][k];
        }
        row[3 + i] = 1.0;
        let variance: f64 = (0..6)
            .map(|a| (0..6).map(|b| row[a] * c[a][b] * row[b]).sum::<f64>())
            .sum();
        *position = variance.max(0.0).sqrt();
    }
    sigma
}

/// A pose's sigma in the reference frame: `pose` is the map-frame pose, and
/// `cov` its covariance in the map frame (see [`sigma_of_covariance`]).
fn posed_sigma(
    to_ref: &Se3Transform,
    align: &[[f64; 6]; 6],
    pose: &Se3Transform,
    cov: Option<&[[f64; 6]; 6]>,
) -> PoseSigma {
    let c = reference_covariance(
        to_ref,
        align,
        &cov.copied().unwrap_or_else(unknown_covariance),
    );
    sigma_of_covariance(&c, &to_reference(to_ref, pose).translation)
}

/// One frame's step of the chain's random walk in the camera frame: the
/// diagonal of the config's per-frame sigmas (rotation first), a right
/// perturbation of the camera pose.
fn placement_step_covariance(sigma_rad: f64, sigma_m: f64) -> [[f64; 6]; 6] {
    let mut step = [[0.0; 6]; 6];
    for (axis, row) in step.iter_mut().enumerate() {
        let sigma = if axis < 3 { sigma_rad } else { sigma_m };
        row[axis] = sigma * sigma;
    }
    step
}

/// A tag's placement covariance in the reference frame, from its map-frame
/// covariance. The map-frame covariance is a left perturbation `exp(xi)` of
/// the tag's pose, so the change of frame is the full adjoint of `to_ref`
/// (`to_ref exp(xi) = exp(Ad xi) to_ref`): the translation moves with the
/// rotation about `to_ref`'s origin too. A tag without one has the loud
/// default.
fn tag_covariance_reference(
    to_ref: &Se3Transform,
    align: &[[f64; 6]; 6],
    covariance: Option<&[[f64; 6]; 6]>,
) -> [[f64; 6]; 6] {
    let c = covariance.copied().unwrap_or_else(unknown_covariance);
    reference_covariance(to_ref, align, &c)
}

/// `a + b`, element-wise (covariances add along a random walk).
fn add_covariance(a: &[[f64; 6]; 6], b: &[[f64; 6]; 6]) -> [[f64; 6]; 6] {
    let mut out = *a;
    for (row, other) in out.iter_mut().zip(b) {
        for (value, term) in row.iter_mut().zip(other) {
            *value += term;
        }
    }
    out
}

/// The reference_from_map that puts the placed tags on the layout, how it was
/// found, and the tag it was anchored on. One placed tag in the layout fixes
/// the whole frame: its candidate is the layout pose times the inverse of the
/// tag's map pose, which is exact for the tag and carries its pose error. Two
/// or more: the candidate that the most tags agree with (tag centres within
/// 5 cm), refined to the mean translation of those tags. No placed tag in the
/// layout: the identity, not aligned.
fn align_to_layout(
    reference: Option<&KnownTagPoses>,
    tags: &BTreeMap<u32, (Se3Transform, usize)>,
) -> (Se3Transform, AlignmentState, Option<u32>) {
    let unaligned = |matched_tags: usize| {
        (
            se3_identity(),
            AlignmentState {
                aligned: false,
                matched_tags,
                residual_m: 0.0,
            },
            None,
        )
    };
    let Some(layout) = reference else {
        return unaligned(0);
    };
    let mut ids: Vec<u32> = Vec::new();
    let pairs: Vec<(Se3Transform, Se3Transform)> = tags
        .iter()
        .filter_map(|(id, (map_pose, _))| {
            layout.tags.iter().find(|k| k.id == *id).map(|k| {
                ids.push(*id);
                (*map_pose, k.reference_from_tag)
            })
        })
        .collect();
    let matched = pairs.len();
    if matched == 0 {
        return unaligned(0);
    }
    let centre = |t: &Se3Transform| Point3 {
        x: t.translation.x,
        y: t.translation.y,
        z: t.translation.z,
    };
    let dist = |a: Point3, b: Point3| {
        ((a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)).sqrt()
    };
    let candidates: Vec<Se3Transform> = pairs
        .iter()
        .map(|(map, lay)| se3_compose(*lay, se3_inverse(*map)))
        .collect();
    let agree = |i: usize, j: usize| {
        dist(
            apply(&candidates[i], centre(&pairs[j].0)),
            centre(&pairs[j].1),
        ) < 0.05
    };
    let mut transform = candidates[0];
    let mut anchor = 0;
    if matched >= 3 {
        let (mut best, mut best_count) = (0, 0);
        for i in 0..matched {
            let count = (0..matched).filter(|&j| agree(i, j)).count();
            if count > best_count {
                best = i;
                best_count = count;
            }
        }
        if best_count < 2 {
            let residual = (0..matched)
                .map(|j| dist(centre(&pairs[j].0), centre(&pairs[j].1)))
                .fold(0.0, f64::max);
            return (
                se3_identity(),
                AlignmentState {
                    aligned: false,
                    matched_tags: matched,
                    residual_m: residual,
                },
                None,
            );
        }
        anchor = best;
        // The mean translation of the agreeing tags, under the chosen rotation.
        let mut rotation_only = candidates[best];
        rotation_only.translation = Translation3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        let (mut sum, mut n) = ([0.0f64; 3], 0usize);
        for j in (0..matched).filter(|&j| agree(best, j)) {
            let rotated = apply(&rotation_only, centre(&pairs[j].0));
            let lay = centre(&pairs[j].1);
            sum[0] += lay.x - rotated.x;
            sum[1] += lay.y - rotated.y;
            sum[2] += lay.z - rotated.z;
            n += 1;
        }
        let n = n as f64;
        transform = rotation_only;
        transform.translation = Translation3 {
            x: sum[0] / n,
            y: sum[1] / n,
            z: sum[2] / n,
        };
    }
    let residual = (0..matched)
        .map(|j| dist(apply(&transform, centre(&pairs[j].0)), centre(&pairs[j].1)))
        .fold(0.0, f64::max);
    (
        transform,
        AlignmentState {
            aligned: true,
            matched_tags: matched,
            residual_m: residual,
        },
        Some(ids[anchor]),
    )
}

/// The alignment's covariance in the reference frame, from the anchor tag. The
/// map-frame tag pose `M` with covariance `C_m` (a left perturbation) gives
/// `T = L M^-1` the left perturbation `-Ad_T xi`, so `Ad_T C_m Ad_T^T`; the
/// layout's placement error `C_l` adds as it is. The two are independent.
fn alignment_covariance(
    transform: &Se3Transform,
    tag_map: Option<&[[f64; 6]; 6]>,
    placement: Option<[[f64; 6]; 6]>,
) -> [[f64; 6]; 6] {
    let mapped = tag_map.map_or([[0.0; 6]; 6], |c| se3_adjoint_covariance(*transform, c));
    add_covariance(&mapped, &placement.unwrap_or([[0.0; 6]; 6]))
}

fn side_px(corners: &[PixelCoordinate; 4]) -> f64 {
    (0..4)
        .map(|i| {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            ((a.u - b.u).powi(2) + (a.v - b.v).powi(2)).sqrt()
        })
        .sum::<f64>()
        / 4.0
}

fn apply(t: &Se3Transform, p: Point3) -> Point3 {
    let m = t.rotation.m;
    Point3 {
        x: m[0][0] * p.x + m[0][1] * p.y + m[0][2] * p.z + t.translation.x,
        y: m[1][0] * p.x + m[1][1] * p.y + m[1][2] * p.z + t.translation.y,
        z: m[2][0] * p.x + m[2][1] * p.y + m[2][2] * p.z + t.translation.z,
    }
}

/// The constant-velocity prediction of `frame`'s pose from the last two
/// live outputs (`previous`, newest first), or the last output within
/// `coast_limit` frames. Its rotation is on SO(3).
fn constant_velocity(
    previous: &[(usize, Se3Transform)],
    frame: usize,
    coast_limit: usize,
) -> Option<Se3Transform> {
    match previous {
        [(f1, p1), (f0, p0)] if frame - f1 <= coast_limit && f1 - f0 <= 3 => {
            // The last motion per frame, carried over the frames since.
            let step = se3_compose(se3_inverse(*p0), *p1);
            let mut pose = *p1;
            for _ in 0..((frame - f1) / (f1 - f0).max(1)).clamp(1, coast_limit) {
                pose = se3_compose(pose, step);
            }
            // `se3_inverse` transposes, so the step squares any scale
            // error in the last poses and the prediction compounds it
            // frame to frame; projecting keeps the rotation on SO(3).
            pose.rotation = so3_orthonormalize(pose.rotation);
            Some(pose)
        }
        [(f1, p1), ..] if frame - f1 <= coast_limit => Some(*p1),
        _ => None,
    }
}

/// The rotation that takes the previous camera's bearings into the current
/// camera's, from the two camera rotations (`current^T * previous`).
fn relative_rotation(current: &RotationMatrix3, previous: &RotationMatrix3) -> RotationMatrix3 {
    let (c, p) = (current.m, previous.m);
    let mut m = [[0.0; 3]; 3];
    for (i, row) in m.iter_mut().enumerate() {
        for (j, value) in row.iter_mut().enumerate() {
            *value = (0..3).map(|k| c[k][i] * p[k][j]).sum();
        }
    }
    RotationMatrix3 { m }
}

fn transposed(rotation: &RotationMatrix3) -> RotationMatrix3 {
    let r = rotation.m;
    let mut m = [[0.0; 3]; 3];
    for (i, row) in m.iter_mut().enumerate() {
        for (j, value) in row.iter_mut().enumerate() {
            *value = r[j][i];
        }
    }
    RotationMatrix3 { m }
}

/// Where a pixel of one frame lands in the other when the camera rotates by
/// `rotation` (bearings only, through the lens model): unprojected, rotated
/// and projected. The pixel itself when that has no answer, which is zero
/// motion.
fn rotated_guess(
    calibration: &CameraCalibration,
    rotation: &RotationMatrix3,
    pixel: MotionPoint,
) -> MotionPoint {
    let warped = unproject_pixel(
        PixelCoordinate {
            u: f64::from(pixel.x),
            v: f64::from(pixel.y),
        },
        calibration,
    )
    .and_then(|n| {
        let r = rotation.m;
        let b = [n.x, n.y, 1.0];
        let row = |i: usize| r[i][0] * b[0] + r[i][1] * b[1] + r[i][2] * b[2];
        project_camera_point_checked(
            Point3 {
                x: row(0),
                y: row(1),
                z: row(2),
            },
            calibration,
        )
    });
    match warped {
        Some(q) if q.u.is_finite() && q.v.is_finite() => MotionPoint {
            x: q.u as f32,
            y: q.v as f32,
        },
        _ => pixel,
    }
}

/// Fewest mature tracks for map-guided tracking: below it every track is
/// tracked by Lucas-Kanade.
const GUIDED_MIN_TRACKS: usize = 20;
/// Fewest scouts that must fit the scouts' pose.
const GUIDED_MIN_SCOUTS: usize = 8;
/// Scouts' median motion (pixels) above which a frame is tracked by
/// Lucas-Kanade alone, as without a map.
const FAST_MOTION_PX: f64 = 20.0;
/// The Lucas-Kanade levels of a candidate started from the scouts' pose.
const CANDIDATE_LEVELS: u8 = 3;
/// Scouts per cell of a 4x3 grid.
const SCOUTS_PER_CELL: usize = 3;
/// A map-guided match: the least correlation with its reference, and the
/// farthest it may end from the projection (pixels).
const GUIDED_MIN_ZNCC: f32 = 0.7;
const GUIDED_MOVE_PX: f32 = 6.0;

/// The Lucas-Kanade passes' buffers.
#[derive(Default)]
struct LkScratch {
    starts: Vec<MotionPoint>,
    guesses: Vec<MotionPoint>,
    flow_out: Vec<SparseFlowObservation>,
    back_pts: Vec<MotionPoint>,
    back_out: Vec<SparseFlowObservation>,
}

/// The scouts among `mature` (which this sorts), into `scouts`: in each cell
/// of a 4x3 grid, the `SCOUTS_PER_CELL` tracks with the most sightings.
fn pick_scouts(
    tracks: &[Track],
    mature: &mut [usize],
    width: usize,
    height: usize,
    scouts: &mut Vec<usize>,
) {
    const COLS: usize = 4;
    const ROWS: usize = 3;
    let cell = |i: usize| {
        let p = tracks[i].obs.last().expect("observed");
        let cx = ((p.u.max(0.0) as usize * COLS) / width.max(1)).min(COLS - 1);
        let cy = ((p.v.max(0.0) as usize * ROWS) / height.max(1)).min(ROWS - 1);
        cy * COLS + cx
    };
    mature.sort_by_key(|&i| (cell(i), std::cmp::Reverse(tracks[i].seen), i));
    let mut taken = [0usize; COLS * ROWS];
    for &i in mature.iter() {
        let c = cell(i);
        if taken[c] < SCOUTS_PER_CELL {
            taken[c] += 1;
            scouts.push(i);
        }
    }
}

/// Tracks `tracks[idx]` from `prev` into `current` by pyramidal
/// Lucas-Kanade, from the rotation-warped start when `rotation` is known,
/// on its finest `levels` levels (0: all), and from zero motion on every
/// level when that tracks less than half. A track whose
/// `checked` entry is set must also return to its start when tracked back
/// (within `FB_PX`); the others only need a good forward result. Each kept
/// track gets this frame's sighting and the rest end; with `probe`, the
/// tracks are left as they are and `probe` gets each one's pixel instead.
#[allow(clippy::too_many_arguments)]
fn lk_pass(
    flow: &mut SparseLucasKanade,
    prev: FrameRef<'_>,
    current: FrameRef<'_>,
    current_level1: Option<FrameRef<'_>>,
    frame: usize,
    rotation: Option<RotationMatrix3>,
    levels: u8,
    calibration: &CameraCalibration,
    (width, height): (usize, usize),
    tracks: &mut [Track],
    idx: &[usize],
    checked: &[bool],
    lk: &mut LkScratch,
    spares: &mut TrackSpares,
    stages: &mut StageLog,
    t_track: Instant,
    labels: [&'static str; 2],
    mut probe: Option<&mut Vec<Option<PixelCoordinate>>>,
) -> Result<(), BoxError> {
    let LkScratch {
        starts,
        guesses,
        flow_out,
        back_pts,
        back_out,
    } = lk;
    starts.clear();
    starts.extend(idx.iter().map(|&i| {
        let p = tracks[i].obs.last().expect("observed").px();
        MotionPoint {
            x: p.u as f32,
            y: p.v as f32,
        }
    }));
    if starts.is_empty() {
        return Ok(());
    }
    eidos_core::stage_probe::enter(labels[0]);
    #[cfg(feature = "stage-trace")]
    let mut lk_counters = flow.stage_stats();
    flow.set_guess_levels(levels);
    // The previous frame's pyramid is reused when it was this tracker's last
    // current frame.
    let mut guessed = rotation.is_some();
    let args = SparseLucasKanadeArgs {
        prev,
        current,
        points: &*starts,
    };
    let (g0, g1) = (
        FrameGeneration(frame as u64 - 1),
        FrameGeneration(frame as u64),
    );
    match rotation {
        Some(rotation) => {
            guesses.clear();
            guesses.extend(
                starts
                    .iter()
                    .map(|&s| rotated_guess(calibration, &rotation, s)),
            );
            flow.track_chained_with_level1_from_guesses_into(
                args,
                current_level1,
                g0,
                g1,
                guesses,
                &mut *flow_out,
            )?;
        }
        None => {
            flow.track_chained_with_level1_into(args, current_level1, g0, g1, &mut *flow_out)?
        }
    }
    // Most tracks failing from the predicted start (a turn the prediction
    // missed) retries from zero motion; the start that tracks more is kept.
    if guessed && 2 * tracked_count(flow_out) < starts.len() {
        std::mem::swap(flow_out, back_out);
        flow.track_chained_with_level1_into(
            SparseLucasKanadeArgs {
                prev,
                current,
                points: &*starts,
            },
            current_level1,
            g0,
            g1,
            &mut *flow_out,
        )?;
        if tracked_count(flow_out) <= tracked_count(back_out) {
            std::mem::swap(flow_out, back_out);
        } else {
            guessed = false;
        }
    }
    let t_back = Instant::now();
    stages.add_ms(frame, labels[0], (t_back - t_track).as_secs_f64() * 1e3);
    eidos_core::stage_probe::enter(labels[1]);
    #[cfg(feature = "stage-trace")]
    let traced = trace_lk(
        stages,
        frame,
        labels[0],
        &mut lk_counters,
        flow.stage_stats(),
    );
    let inside =
        |x: f32, y: f32| x >= 4.0 && y >= 4.0 && x < width as f32 - 4.0 && y < height as f32 - 4.0;
    let eligible = |o: &SparseFlowObservation| {
        o.status == SparseFlowStatus::Tracked
            && o.error < 25.0
            && inside(o.flow.end.x, o.flow.end.y)
    };
    // Forward-backward check: the checked forward ends that could survive it
    // are tracked back to the previous frame, on the forward tracker's
    // pyramids (swapped in rather than built), from the forward end warped
    // back by the same rotation when the forward pass used it.
    back_pts.clear();
    back_pts.extend(
        flow_out
            .iter()
            .zip(checked)
            .filter(|(o, c)| **c && eligible(o))
            .map(|(o, _)| MotionPoint {
                x: o.flow.end.x,
                y: o.flow.end.y,
            }),
    );
    if !back_pts.is_empty() {
        let args = SparseLucasKanadeArgs {
            prev: current,
            current: prev,
            points: &*back_pts,
        };
        match rotation.filter(|_| guessed) {
            Some(rotation) => {
                let back_rotation = transposed(&rotation);
                guesses.clear();
                guesses.extend(
                    back_pts
                        .iter()
                        .map(|&e| rotated_guess(calibration, &back_rotation, e)),
                );
                flow.track_reversed_chained_from_guesses_into(args, g1, guesses, &mut *back_out)?;
            }
            None => flow.track_reversed_chained_into(args, g1, &mut *back_out)?,
        }
    } else {
        back_out.clear();
    }
    // The backward results are in the order of the checked eligible tracks.
    let mut back = back_out.iter();
    if let Some(found) = probe.as_mut() {
        found.clear();
    }
    for (k, (&i, o)) in idx.iter().zip(&*flow_out).enumerate() {
        let kept = eligible(o)
            && (!checked[k]
                || back.next().is_some_and(|b| {
                    b.status == SparseFlowStatus::Tracked
                        && (b.flow.end.x - starts[k].x).hypot(b.flow.end.y - starts[k].y) <= FB_PX
                }));
        let end = kept.then_some(PixelCoordinate {
            u: f64::from(o.flow.end.x),
            v: f64::from(o.flow.end.y),
        });
        match (probe.as_mut(), end) {
            (Some(found), _) => found.push(end),
            (None, Some(p)) => spares.push_obs(&mut tracks[i], Obs::new(frame, p)),
            (None, None) => {
                tracks[i].alive = false;
                spares.drop_patch(&mut tracks[i].patch);
            }
        }
    }
    if !checked.iter().any(|&c| c) {
        eidos_core::stage_probe::leave(labels[1]);
    } else {
        stages.add(frame, labels[1], t_back);
        #[cfg(feature = "stage-trace")]
        trace_lk(
            stages,
            frame,
            labels[1],
            &mut { traced },
            flow.stage_stats(),
        );
    }
    flow.set_guess_levels(0);
    Ok(())
}

/// The Lucas-Kanade counters (`stage-timing` in eidos-motion) since `last`,
/// as the finer stages of `pass`: pyramid build, window preparation,
/// iterations and the error. Moves `last` to `now` and returns it.
#[cfg(feature = "stage-trace")]
fn trace_lk(
    stages: &mut StageLog,
    frame: usize,
    pass: &'static str,
    last: &mut eidos_motion::SparseLucasKanadeStages,
    now: eidos_motion::SparseLucasKanadeStages,
) -> eidos_motion::SparseLucasKanadeStages {
    let names = match pass {
        "LK scouts" => [
            "LK scouts build",
            "LK scouts prep",
            "LK scouts iterate",
            "LK scouts error",
        ],
        "LK forward" => [
            "LK fwd build",
            "LK fwd prep",
            "LK fwd iterate",
            "LK fwd error",
        ],
        _ => [
            "LK bwd build",
            "LK bwd prep",
            "LK bwd iterate",
            "LK bwd error",
        ],
    };
    let ns = [
        now.build_ns - last.build_ns,
        now.prep_ns - last.prep_ns,
        now.iterate_ns - last.iterate_ns,
        now.error_ns - last.error_ns,
    ];
    for (name, ns) in names.into_iter().zip(ns) {
        stages.trace(frame, name, ns as f64 * 1e-6);
    }
    *last = now;
    now
}

/// The replenish grid's cell side (pixels), and the frames a searched cell
/// that gave no corner is skipped.
const REPLENISH_CELL: usize = 32;
const QUIET_FRAMES: usize = 8;
/// Interleaved strip geometry for paced cell replenishment: 1-row (`32 px`)
/// horizontal strips spaced every 6 grid rows cover top, middle, and bottom of
/// the image on every tick (~1/6 of the grid per tick, 6 phases per full sweep).
const REPLENISH_STRIP_ROWS: usize = 1;
const REPLENISH_PHASES: usize = 6;
/// BA iterations per frame when slicing a keyframe's window adjustment
/// deterministically across the `KEYFRAME_EVERY` frames between keyframes.
const BA_SLICE_ITERS: u32 = 2;
/// Minimum window keyframes before slicing BA across frames (smaller bootstrap
/// windows solve in < 0.2 ms and need immediate pose correction).
const BA_SLICE_MIN_KEYFRAMES: usize = 6;
/// LM iterations per frame when stepping `tag_map` (`map optimize`) across
/// ticks via `RigViewCache::{begin_solve, step_solve, finish_solve}`.
const TAG_MAP_SLICE_ITERS: u32 = 1;
/// Tracks that fill a replenish cell (a 32 px cell holds about four at the
/// 14 px spacing): a cell with fewer is searched.
const CELL_FULL: u8 = 3;
/// The cell search tops up from at least this share of the target tracks
/// (percent); below it, or after a cell search that left fewer, the whole
/// frame is detected (a loss, or a floor the frame no longer reaches).
const CELL_PERCENT: usize = 80;

/// How many of `out`'s observations tracked.
fn tracked_count(out: &[SparseFlowObservation]) -> usize {
    out.iter()
        .filter(|o| o.status == SparseFlowStatus::Tracked)
        .count()
}

fn distance(a: Translation3, b: Translation3) -> f64 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)).sqrt()
}

fn projection(reference_from_camera: &Se3Transform) -> ProjectionMatrix3x4 {
    let t = se3_inverse(*reference_from_camera);
    let r = t.rotation.m;
    ProjectionMatrix3x4::new([
        [r[0][0], r[0][1], r[0][2], t.translation.x],
        [r[1][0], r[1][1], r[1][2], t.translation.y],
        [r[2][0], r[2][1], r[2][2], t.translation.z],
    ])
}

/// The stages of the frame being processed, and the frame each one is
/// labelled with (a map step can run for an earlier frame). Nothing is kept
/// across frames: the caller keeps what it needs from [`FrameOutput`].
#[derive(Default)]
pub(crate) struct StageLog {
    pub current: Vec<(&'static str, f64)>,
    pub frames: Vec<usize>,
}

impl StageLog {
    fn new() -> Self {
        Self::default()
    }

    fn add(&mut self, frame: usize, name: &'static str, since: Instant) {
        self.add_ms(frame, name, since.elapsed().as_secs_f64() * 1e3);
    }

    fn add_ms(&mut self, frame: usize, name: &'static str, ms: f64) {
        eidos_core::stage_probe::leave(name);
        self.push(frame, name, ms);
    }

    fn push(&mut self, frame: usize, name: &'static str, ms: f64) {
        self.current.push((name, ms));
        self.frames.push(frame);
    }

    /// The start of stage `name`, ended by [`Self::add`] or [`Self::add_ms`]
    /// under the same name: the clock now, and the stage's begin edge for a
    /// bench's probe (`eidos_core::stage_probe`, nothing without it).
    fn start(name: &'static str) -> Instant {
        eidos_core::stage_probe::enter(name);
        Instant::now()
    }

    /// A finer stage inside a timed one (see [`TraceClock`]): logged under
    /// the `stage-trace` feature, dropped otherwise.
    #[inline(always)]
    fn trace(&mut self, frame: usize, name: &'static str, ms: f64) {
        #[cfg(feature = "stage-trace")]
        self.push(frame, name, ms);
        #[cfg(not(feature = "stage-trace"))]
        let _ = (frame, name, ms);
    }
}

/// The clock of the finer stages inside `pose solve`, `window BA` and `new
/// corners`. Under the `stage-trace` feature it reads the time; without it,
/// it is empty and reads zero, so the finer stages cost nothing and change
/// nothing.
#[derive(Clone, Copy)]
struct TraceClock(#[cfg(feature = "stage-trace")] Instant);

impl TraceClock {
    #[inline(always)]
    fn start() -> Self {
        #[cfg(feature = "stage-trace")]
        {
            Self(Instant::now())
        }
        #[cfg(not(feature = "stage-trace"))]
        {
            Self()
        }
    }

    /// Milliseconds since `start` (zero without `stage-trace`).
    #[inline(always)]
    fn ms(self) -> f64 {
        #[cfg(feature = "stage-trace")]
        {
            self.0.elapsed().as_secs_f64() * 1e3
        }
        #[cfg(not(feature = "stage-trace"))]
        {
            0.0
        }
    }
}

/// Keyframe poses and scales after a loop correction.
struct LoopFix {
    poses: Vec<Se3Transform>,
    scales: Vec<f64>,
}

/// One frame's bootstrap sample: a branch of the largest tag's square-PnP
/// pair (`best` is the solver's own choice), the tag, and the other tags in
/// view as poses in the reference tag's frame under this branch.
struct BootSample {
    t_ns: i64,
    id: u32,
    best: bool,
    camera_from_ref: Se3Transform,
    others: Vec<(u32, Se3Transform)>,
}

/// The rotation angle (radians) between two poses.
fn rotation_angle(a: &Se3Transform, b: &Se3Transform) -> f64 {
    let (ra, rb) = (a.rotation.m, b.rotation.m);
    let trace: f64 = (0..3)
        .map(|i| (0..3).map(|k| ra[k][i] * rb[k][i]).sum::<f64>())
        .sum();
    ((trace - 1.0) / 2.0).clamp(-1.0, 1.0).acos()
}

/// Whether `cur` holds still against `prev`: the reference tag and every
/// tag seen in both move by at most `BOOT_STEP_M` and `BOOT_STEP_RAD`.
fn boot_step_holds(prev: &BootSample, cur: &BootSample) -> bool {
    let holds = |a: &Se3Transform, b: &Se3Transform| {
        let (p, q) = (a.translation, b.translation);
        let t = ((p.x - q.x).powi(2) + (p.y - q.y).powi(2) + (p.z - q.z).powi(2)).sqrt();
        t <= BOOT_STEP_M && rotation_angle(a, b) <= BOOT_STEP_RAD
    };
    holds(&prev.camera_from_ref, &cur.camera_from_ref)
        && cur.others.iter().all(|(id, rel)| {
            prev.others
                .iter()
                .find(|(p, _)| p == id)
                .is_none_or(|(_, before)| holds(before, rel))
        })
}

/// A relocalization candidate's confirmed pose (see [`confirmation`]): the
/// pose, its rms, the map points it rests on, whether it rests on tags, and
/// what confirmed it.
struct Confirmed {
    pose: Se3Transform,
    rms_px: f64,
    points: usize,
    tags: bool,
    reason: &'static str,
}

/// The independent pose that confirms a relocalization candidate, with its rms
/// and the features it rests on, or none. `fix` is a fresh feature match of
/// this frame against the map (not the candidate's tracks), `tag` the frame's
/// tag pose. A tag candidate needs the feature match; on a map with no feature
/// points it needs two tags in view whose pose agrees instead. A feature
/// candidate is confirmed by a tag in view that agrees, else by the match.
fn confirmation(
    candidate: &RelocCandidate,
    fix: Option<(Se3Transform, f64, usize)>,
    guided: Option<GuidedCheck>,
    tag: Option<Se3Transform>,
    tags_in_view: usize,
    map_points: usize,
) -> Option<Confirmed> {
    let agrees = |p: &Se3Transform| pose_distance(p, &candidate.pose) <= RELOC_AGREE_M;
    // The feature match's pose rests on map points alone.
    let by_fix = fix
        .filter(|(p, _, _)| agrees(p))
        .map(|(p, rms, n)| Confirmed {
            pose: p,
            rms_px: rms,
            points: n,
            tags: false,
            reason: "relocalization confirmed by feature match",
        });
    // The tags' own pose: their corners, no point.
    let by_tags = tag
        .filter(|p| agrees(p))
        .filter(|_| tags_in_view >= 2 || !candidate.tag_based)
        .map(|p| Confirmed {
            pose: p,
            rms_px: candidate.rms_px,
            points: 0,
            tags: true,
            reason: if candidate.tag_based {
                "relocalization confirmed by two tags"
            } else {
                "relocalization confirmed by tags"
            },
        });
    if candidate.tag_based {
        // The decision reads the guided RMS and count; the reported pose and RMS
        // are the refinement's when it was kept.
        let by_guided = guided
            .filter(|&(n, rms, _)| n >= GUIDED_MIN_INLIERS && rms <= GUIDED_MAX_RMS_PX)
            .map(|(n, rms, refined)| {
                let (pose, reported) = refined.unwrap_or((candidate.pose, rms));
                // The tag candidate's pose, checked (and refined) on the
                // guided feature matches.
                Confirmed {
                    pose,
                    rms_px: reported,
                    points: n,
                    tags: true,
                    reason: "relocalization confirmed by guided features",
                }
            });
        // A map with no feature points has nothing to match: two agreeing tags confirm.
        by_guided.or_else(|| {
            (map_points < RELOC_MIN_MAP_POINTS)
                .then_some(by_tags)
                .flatten()
        })
    } else {
        by_tags.or(by_fix)
    }
}

/// Search radius of a guided match, in pixels on pyramid level 0 (a corner on
/// level `o` allows `2^o` times as much).
const GUIDED_RADIUS_PX: f64 = 10.0;
/// The most Hamming bits (of 256) a guided match may differ by.
const GUIDED_HAMMING: u32 = 64;
/// Ratio of the best to the second-best corner in the radius, as in the global match.
const GUIDED_RATIO: f32 = 0.8;

/// A guided check's result: its match count, RMS, and the refined pose with its
/// RMS when the refinement is kept.
type GuidedCheck = (usize, f64, Option<(Se3Transform, f64)>);

/// Hamming distance of two descriptor rows.
fn hamming_row(a: &[u64], b: &[u64]) -> u32 {
    a.iter().zip(b).map(|(x, y)| (x ^ y).count_ones()).sum()
}

/// Guided matching at a candidate pose: every map point in view is paired with
/// the detected corner that best matches its descriptor within a radius of its
/// projection (the radius grows with the corner's pyramid level), with a ratio
/// test among the corners in that radius. A corner keeps its best match. Returns
/// the matched corners and the RMS of their reprojection errors (px). A pose
/// that is right on the map gives many matches; a wrong one gives almost none,
/// since a random corner rarely lies near a projection and matches its bits.
fn guided_fix(
    pose: Se3Transform,
    corners: &[KeyPoint],
    corner_desc: &BinaryDescriptors,
    map_desc: &BinaryDescriptors,
    desc_point: &[usize],
    points: &[MapPoint],
    calibration: CameraCalibration,
    (width, height): (usize, usize),
) -> (usize, f64, Vec<(Point3, PixelCoordinate)>) {
    let inv = se3_inverse(pose);
    let top_octave = corners.iter().map(|k| k.octave.max(0)).max().unwrap_or(0);
    let cell = GUIDED_RADIUS_PX * f64::from(1u32 << top_octave.min(8));
    let cols = (width as f64 / cell).ceil() as usize + 1;
    let rows = (height as f64 / cell).ceil() as usize + 1;
    let mut grid = vec![Vec::new(); cols * rows];
    let cell_of = |u: f64, v: f64| {
        let cx = ((u / cell).max(0.0) as usize).min(cols - 1);
        let cy = ((v / cell).max(0.0) as usize).min(rows - 1);
        (cx, cy)
    };
    for (i, k) in corners.iter().enumerate() {
        let (cx, cy) = cell_of(f64::from(k.x), f64::from(k.y));
        grid[cy * cols + cx].push(i);
    }
    // Per corner: its best Hamming distance and squared reprojection error.
    let mut best: Vec<Option<(u32, f64, usize)>> = vec![None; corners.len()];
    for (j, &point) in desc_point.iter().enumerate().take(map_desc.len()) {
        let pt = &points[point];
        if !pt.valid {
            continue;
        }
        let q = apply(&inv, pt.p);
        if q.z <= 0.0 {
            continue;
        }
        let Some(px) = project_camera_point(q, calibration) else {
            continue;
        };
        if !(px.u >= 0.0 && px.u < width as f64 && px.v >= 0.0 && px.v < height as f64) {
            continue;
        }
        let (cx, cy) = cell_of(px.u, px.v);
        let row = map_desc.row(j);
        let (mut top, mut second) = ((u32::MAX, usize::MAX, 0.0f64), u32::MAX);
        for gy in cy.saturating_sub(1)..=(cy + 1).min(rows - 1) {
            for gx in cx.saturating_sub(1)..=(cx + 1).min(cols - 1) {
                for &i in &grid[gy * cols + gx] {
                    let k = corners[i];
                    let (du, dv) = (f64::from(k.x) - px.u, f64::from(k.y) - px.v);
                    let d2 = du * du + dv * dv;
                    let r = GUIDED_RADIUS_PX * f64::from(1u32 << k.octave.clamp(0, 8));
                    if d2 > r * r {
                        continue;
                    }
                    let h = hamming_row(row, corner_desc.row(i));
                    if h < top.0 {
                        second = top.0;
                        top = (h, i, d2);
                    } else if h < second {
                        second = h;
                    }
                }
            }
        }
        if top.1 == usize::MAX || top.0 > GUIDED_HAMMING {
            continue;
        }
        if second != u32::MAX && top.0 as f32 >= GUIDED_RATIO * second as f32 {
            continue;
        }
        if best[top.1].is_none_or(|(h, _, _)| top.0 < h) {
            best[top.1] = Some((top.0, top.2, point));
        }
    }
    let (n, sum) = best
        .iter()
        .flatten()
        .fold((0usize, 0.0f64), |(n, s), &(_, d2, _)| (n + 1, s + d2));
    let rms = if n > 0 {
        (sum / n as f64).sqrt()
    } else {
        f64::INFINITY
    };
    let pairs = best
        .iter()
        .enumerate()
        .filter_map(|(i, b)| {
            let &(_, _, point) = b.as_ref()?;
            Some((
                points[point].p,
                PixelCoordinate {
                    u: f64::from(corners[i].x),
                    v: f64::from(corners[i].y),
                },
            ))
        })
        .collect();
    (n, rms, pairs)
}

/// How far apart two camera poses are: metres of translation plus half a
/// metre per radian of rotation.
fn pose_distance(a: &Se3Transform, b: &Se3Transform) -> f64 {
    let (p, q) = (a.translation, b.translation);
    let t = ((p.x - q.x).powi(2) + (p.y - q.y).powi(2) + (p.z - q.z).powi(2)).sqrt();
    let (ra, rb) = (a.rotation.m, b.rotation.m);
    let trace: f64 = (0..3)
        .map(|i| (0..3).map(|k| ra[k][i] * rb[k][i]).sum::<f64>())
        .sum();
    t + 0.5 * ((trace - 1.0) / 2.0).clamp(-1.0, 1.0).acos()
}

/// A window's keyframes in slot order, to find a sighting's slot. They
/// are pushed in frame order, so a track's sightings in the window (its
/// observations are in frame order too) are the tail of its list from the
/// oldest window keyframe on, and a slot is a binary search away.
#[derive(Default)]
struct WindowSlots {
    frames: Vec<usize>,
    sorted: bool,
}

impl WindowSlots {
    /// Takes `frames` as the window, in this storage.
    fn fill(&mut self, frames: impl IntoIterator<Item = usize>) {
        self.frames.clear();
        self.frames.extend(frames);
        self.sorted = self.frames.windows(2).all(|w| w[0] < w[1]);
    }

    /// The slot of the window keyframe `frame`, if it is one.
    fn slot(&self, frame: usize) -> Option<usize> {
        if self.sorted {
            self.frames.binary_search(&frame).ok()
        } else {
            self.frames.iter().position(|&f| f == frame)
        }
    }

    /// The observations of `obs` that can be window sightings.
    fn candidates<'a>(&self, obs: &'a [Obs]) -> &'a [Obs] {
        match self.frames.first() {
            Some(&first) if self.sorted => {
                &obs[obs.partition_point(|o| (o.frame as usize) < first)..]
            }
            _ => obs,
        }
    }
}

/// Working storage of [`refine_start`]: one refinement's correspondences and
/// which of all the correspondences are still kept.
#[derive(Default)]
struct GateScratch {
    object: Vec<Point3>,
    image: Vec<PixelCoordinate>,
    weight: Vec<f64>,
    keep: Vec<bool>,
}

impl GateScratch {
    fn subset(&mut self, problem: &PoseProblem) {
        let (object, image, weight) = (problem.object, problem.image, problem.weight);
        self.object.clear();
        self.image.clear();
        self.weight.clear();
        for n in 0..object.len() {
            if self.keep[n] {
                self.object.push(object[n]);
                self.image.push(image[n]);
                self.weight.push(weight[n]);
            }
        }
    }
}

/// Working storage of a frame's pose solve, kept across frames: the
/// correspondences, the starts and their refinements, the alternates and
/// the viewer's hypotheses.
#[derive(Default)]
struct SolveScratch {
    object: Vec<Point3>,
    image: Vec<PixelCoordinate>,
    weight: Vec<f64>,
    owners: Vec<Option<usize>>,
    moved: Vec<f64>,
    mapped: KnownTagPoses,
    starts: Vec<(&'static str, Se3Transform)>,
    tried: Vec<Se3Transform>,
    cands: Vec<FrameCand>,
    /// Keep flags of refinements no longer held.
    keeps: Vec<Vec<bool>>,
    carried: Vec<Alternate>,
    leads: Vec<f64>,
    hyps: Vec<Hypothesis>,
    why: String,
    tag_ids: Vec<u32>,
    tags_in_view: Vec<u32>,
    /// `frame_model`'s residuals and `solution_of`'s kept correspondences.
    r2s: Vec<f64>,
    radii: Vec<f64>,
    kept_object: Vec<Point3>,
    kept_image: Vec<PixelCoordinate>,
    covariance_scratch: PoseCovarianceScratch,
    /// The tag corners of a frame's tags-only fit, and the tags it left out.
    tag_object: Vec<Point3>,
    tag_image: Vec<PixelCoordinate>,
    tag_weight: Vec<f64>,
    tag_dropped: Vec<bool>,
}

/// One sighting of a tracked corner. Every pixel is an `f32` detection or
/// flow result widened to `f64`, so storing the `f32` is exact and halves
/// the memory of a long track.
#[derive(Clone, Copy)]
struct Obs {
    frame: u32,
    u: f32,
    v: f32,
}

impl Obs {
    fn new(frame: usize, p: PixelCoordinate) -> Self {
        Self {
            frame: frame as u32,
            u: p.u as f32,
            v: p.v as f32,
        }
    }

    fn px(self) -> PixelCoordinate {
        PixelCoordinate {
            u: f64::from(self.u),
            v: f64::from(self.v),
        }
    }
}

/// One tracked image corner.
struct Track {
    /// The track's id in the output ([`TrackedFeature::id`]): stable for its
    /// life, unlike its index in the track list, which pruning reorders.
    id: u32,
    /// The sightings that can still be read: every one at a posed frame or
    /// in the last `prune_tracks` horizon, frame and pixel, in frame order.
    obs: Vec<Obs>,
    /// Sightings ever made, kept or not.
    seen: u32,
    point: Option<usize>,
    alive: bool,
    /// The track of a relocalization candidate: it keeps its point so the
    /// next frames can check the candidate, and is dropped if it is rejected.
    candidate: bool,
    /// A mature track's reference (see `guided`): with it the track is
    /// tracked against the map.
    patch: Option<Box<guided::RefPatch>>,
}

/// The storage of pruned tracks, which new tracks take: their sighting lists
/// (with the capacity they grew to) and reference patches. A steady run of
/// tracks dying and starting then allocates nothing.
#[derive(Default)]
struct TrackSpares {
    obs: Vec<Vec<Obs>>,
    // Boxes, so a spare moves into a track's `Option<Box<_>>` as it is.
    #[allow(clippy::vec_box)]
    patches: Vec<Box<guided::RefPatch>>,
    /// The id the next new track takes (wrapping).
    next_id: u32,
}

/// A track's sightings are thinned (see `prune_tracks`) once it holds this
/// many.
const PRUNE_SIGHTINGS_FROM: usize = 32;

/// Sighting lists made at setup per track the tracker keeps at once, and
/// the sightings each holds: tracks that start and grow then take these.
const SPARE_LISTS_PER_TRACK: usize = 2;
const SPARE_LIST_SIGHTINGS: usize = 64;
/// Long sighting lists made at setup, one per this many tracks: a track that
/// lives long holds its sightings of the pruning horizon (`prune_tracks`,
/// 80 frames) and of the posed keyframes in the pose reach (about 32 more),
/// and moves into one of these when its list fills.
const LONG_LIST_TRACKS: usize = 2;
const LONG_LIST_SIGHTINGS: usize = 160;

impl TrackSpares {
    /// Spares for a tracker of `target_tracks` (it tops up to 100 more): the
    /// sighting lists, and a reference patch per track.
    fn sized(target_tracks: usize) -> Self {
        let lists = SPARE_LISTS_PER_TRACK * (target_tracks + 100);
        let long = (target_tracks + 100) / LONG_LIST_TRACKS;
        Self {
            obs: (0..long)
                .map(|_| Vec::with_capacity(LONG_LIST_SIGHTINGS))
                .chain((0..lists).map(|_| Vec::with_capacity(SPARE_LIST_SIGHTINGS)))
                .collect(),
            patches: (0..target_tracks + 100)
                .map(|_| Box::new(guided::RefPatch::blank()))
                .collect(),
            next_id: 0,
        }
    }

    /// A new track at `p` in `frame`, with the next track id.
    fn track(&mut self, frame: usize, p: PixelCoordinate, point: Option<usize>) -> Track {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        // Eight sightings fit the first frames of a track without regrowing
        // its list.
        let mut obs = self.obs.pop().unwrap_or_else(|| Vec::with_capacity(8));
        obs.clear();
        obs.push(Obs::new(frame, p));
        Track {
            id,
            obs,
            seen: 1,
            point,
            alive: true,
            candidate: false,
            patch: None,
        }
    }

    /// Drops a track's reference patch, keeping its storage.
    fn drop_patch(&mut self, patch: &mut Option<Box<guided::RefPatch>>) {
        if let Some(patch) = patch.take() {
            self.patches.push(patch);
        }
    }

    /// Sets a track's reference patch (`None` drops it), in the storage it
    /// has or a spare one.
    fn set_patch(
        &mut self,
        slot: &mut Option<Box<guided::RefPatch>>,
        patch: Option<guided::RefPatch>,
    ) {
        match (slot.as_mut(), patch) {
            (Some(held), Some(patch)) => **held = patch,
            (None, Some(patch)) => {
                *slot = Some(match self.patches.pop() {
                    Some(mut spare) => {
                        *spare = patch;
                        spare
                    }
                    None => Box::new(patch),
                });
            }
            (_, None) => self.drop_patch(slot),
        }
    }

    /// Appends `o` to a track's sightings. A full list moves into the
    /// largest spare list that holds more (the full one becomes a spare),
    /// so long tracks take the storage of retired ones and regrow only when
    /// no spare is larger.
    fn push_obs(&mut self, track: &mut Track, o: Obs) {
        track.seen = track.seen.saturating_add(1);
        let obs = &mut track.obs;
        if obs.len() == obs.capacity()
            && let Some((k, _)) = self
                .obs
                .iter()
                .enumerate()
                .map(|(k, spare)| (k, spare.capacity()))
                .filter(|&(_, capacity)| capacity > obs.len())
                .max_by_key(|&(k, capacity)| (capacity, std::cmp::Reverse(k)))
        {
            let mut larger = self.obs.swap_remove(k);
            larger.clear();
            larger.extend_from_slice(obs);
            std::mem::swap(obs, &mut larger);
            self.obs.push(larger);
        }
        obs.push(o);
    }

    /// Keeps a pruned track's storage.
    fn retire(&mut self, mut track: Track) {
        self.drop_patch(&mut track.patch);
        self.obs.push(track.obs);
    }
}

/// A relocalized pose that the frames after it must confirm before the
/// mapper commits it (see `confirmation`).
#[derive(Clone, Copy)]
struct RelocCandidate {
    pose: Se3Transform,
    /// The pose's source label, committed with it.
    source: &'static str,
    /// Its rms and whether it came from tags (its check differs).
    rms_px: f64,
    tag_based: bool,
    /// Frames since it was found that did not confirm it.
    waited: usize,
}

/// Drops the tracks that are dead and whose last sighting has left the
/// window bundle adjustment looks at: they can no longer change anything,
/// and the rest keep their order, so the adjustment is unchanged.
fn prune_tracks(
    tracks: &mut Vec<Track>,
    spares: &mut TrackSpares,
    poses: &FrameVec<Se3Transform>,
    frame: usize,
) {
    let horizon = 2 * KEYFRAME_EVERY * WINDOW_KEYFRAMES;
    // Sightings at frames that were never posed and have left the horizon
    // are dropped: every reader of a track's sightings takes posed frames
    // (keyframes) or window slots only, besides the last sighting and the
    // count (`Track::seen`), and a frame older than the horizon is no
    // longer posed later (frames are posed when committed, a few frames
    // behind). The rest keep their order.
    for t in tracks.iter_mut() {
        if t.obs.len() >= PRUNE_SIGHTINGS_FROM {
            // Keep all sightings inside `horizon`, plus the earliest posed
            // sighting (for triangulation / `wide_view`) and the most recent
            // `FEATURE_WINDOW_KEYFRAMES` older posed sightings so a track
            // sweeping a small room never grows its sighting list past
            // `LONG_LIST_SIGHTINGS`.
            let mut old_posed = 0usize;
            let mut first_posed = None;
            for o in &t.obs {
                let f = o.frame as usize;
                if f + horizon <= frame && poses.contains_key(&f) {
                    if first_posed.is_none() {
                        first_posed = Some(f);
                    }
                    old_posed += 1;
                }
            }
            let drop_before = old_posed.saturating_sub(FEATURE_WINDOW_KEYFRAMES);
            let mut seen_old = 0usize;
            t.obs.retain(|o| {
                let f = o.frame as usize;
                if f + horizon > frame {
                    return true;
                }
                if !poses.contains_key(&f) {
                    return false;
                }
                let idx = seen_old;
                seen_old += 1;
                Some(f) == first_posed || idx >= drop_before
            });
        }
    }
    let mut kept = 0;
    for i in 0..tracks.len() {
        let t = &tracks[i];
        if t.alive
            || t.obs
                .last()
                .is_some_and(|o| o.frame as usize + horizon > frame)
        {
            tracks.swap(kept, i);
            kept += 1;
        }
    }
    for t in tracks.drain(kept..) {
        spares.retire(t);
    }
}

/// One triangulated map point.
struct MapPoint {
    /// The point's id in the map's output: stable, unlike its slot in
    /// `MapState::points`, which a later point may take once it is freed
    /// (see `free_dead_points`).
    id: u32,
    /// The point's budget cell once it has left the tracks and the window
    /// (see `budget_points`); `NO_CELL` until then.
    cell: u64,
    /// Window observations counted at the last bundle adjustment.
    observations: u16,
    p: Point3,
    created: usize,
    grey: u8,
    /// False once culled (behind a camera or far off its sightings).
    valid: bool,
    /// Well enough constrained to show: wide parallax, near, and within
    /// 2 px of its sightings after each window adjustment. Tracking uses
    /// every valid point.
    confident: bool,
    /// The position's covariance in the map frame, metres squared: the
    /// triangulation's (see `triangulation_covariance`), or the saved prior of
    /// a loaded point.
    covariance: [[f64; 3]; 3],
    /// A point of a loaded map: the window adjustment holds it to its saved
    /// covariance as a prior, while it refines from new sightings.
    prior: bool,
    /// Shown although it was triangulated on a narrow baseline: its track's
    /// sightings have since spanned a wide one (see `wide_view`). The pose
    /// still weighs it as a weak point.
    promoted: bool,
    /// A window adjustment found it 2 px or more off a sighting: it is not
    /// shown again.
    doubted: bool,
}

impl MapPoint {
    /// Whether the map output shows the point.
    fn shown(&self) -> bool {
        self.valid && (self.confident || self.promoted)
    }
}

/// A pose's solution at one frame: fit, tracked points kept, and its
/// standard deviations (`None` where they were not needed this frame).
#[derive(Clone, Copy)]
struct Solution {
    rms_px: f64,
    kept: usize,
    sigma: Option<PoseSigma>,
    /// The pose's covariance in the reference frame, when it was computed.
    covariance: Option<[[f64; 6]; 6]>,
}

/// The stages that are map work (run inside `process`).
const MAP_STAGES: [&str; 9] = [
    "map update",
    "point budget",
    "point free",
    "BA graph",
    "BA solve",
    "window BA",
    "map views",
    "map optimize",
    "loop correction",
];

/// A random id for a mapper instance (process-random hashing state, mixed
/// with the time): deltas from different runs are told apart by it.
fn run_id() -> u64 {
    use std::hash::{BuildHasher, Hasher};
    let mut h = std::collections::hash_map::RandomState::new().build_hasher();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    h.write_u128(nanos);
    h.finish()
}

/// The standard deviations of a pose without a usable covariance: a loud
/// 1 m and 90 deg.
const UNKNOWN_SIGMA: PoseSigma = PoseSigma {
    position_m: [1.0; 3],
    rotation_deg: [90.0; 3],
};

/// A start the committed pose did not take, carried and re-scored each
/// frame with the frame's full evidence. `lead` is its accumulated
/// log-likelihood over the committed pose's.
#[derive(Clone)]
struct Alternate {
    pose: Se3Transform,
    source: &'static str,
    lead: f64,
    frames: usize,
    solution: Solution,
}

/// One start's refinement this frame.
struct FrameCand {
    label: &'static str,
    pose: Se3Transform,
    rms_px: f64,
    keep: Vec<bool>,
    loglik: f64,
    /// Tags, tracks and motion parts of `loglik`.
    parts: [f64; 3],
}

/// The correspondences of one frame's pose problem and how to score a pose.
struct PoseProblem<'a> {
    object: &'a [Point3],
    image: &'a [PixelCoordinate],
    /// Each correspondence's weight in the refinement (see `WEAK_POINT_WEIGHT`).
    weight: &'a [f64],
    tag_points: usize,
    camera: RigCamera,
    calibration: &'a CameraCalibration,
    refine: PnpRefineConfig,
    area_px: f64,
    intrinsics: IntrinsicsSigma,
}

/// Frames the last output may be from for a lone tag's pose to be tied to it.
const LONE_ANCHOR_FRAMES: usize = 30;
/// The translation sd (m) a pose carried by features alone is at least: the
/// map points' error, measured as the position error of such poses (about
/// 20 cm) on the lone-tag synthetic scene, where the points come from far or
/// flip-prone poses.
const FEATURE_MAP_FLOOR_M: f64 = 0.2;

/// The motion term of a lone tag's candidate poses: pixels of reprojection
/// error per metre from the anchor.
const ANCHOR_PX_PER_M: f64 = 3.0;

/// A lone tag's pose from its own corners. The square-PnP solutions of the
/// tag (both of an ambiguous one) are refined on the four corners alone, and
/// so is the anchor (the last output); the anchor itself is a candidate too.
/// Each candidate scores its reprojection error plus `ANCHOR_PX_PER_M` per
/// metre from the anchor, and the lowest wins. A small tag's corners fit a
/// lateral shift and a yaw about equally, so the motion term is what keeps
/// the output from flipping between the two. Features are left out: a small
/// tag's few features are not enough to pull the pose, and their map points
/// carry their own error. Returns the pose (reference_from_camera), its rms,
/// and its covariance (the corners' pixel noise and the corner floor, in the
/// pose's own frame).
/// The camera-position sigma (metres) a pose covariance implies at `dist`
/// from the tag: the largest rotation sigma times the distance, plus the
/// largest translation sigma. Rotation first in the covariance.
fn implied_position_sigma(cov: &[[f64; 6]; 6], dist: f64) -> f64 {
    let rot = (0..3)
        .map(|i| cov[i][i])
        .fold(0.0, f64::max)
        .max(0.0)
        .sqrt();
    let trn = (3..6)
        .map(|i| cov[i][i])
        .fold(0.0, f64::max)
        .max(0.0)
        .sqrt();
    rot * dist + trn
}

fn translation_norm(t: Translation3) -> f64 {
    (t.x * t.x + t.y * t.y + t.z * t.z).sqrt()
}

/// The principal point's sigma floor (px) for an estimated calibration. A
/// self-calibration's fitted sigma is optimistic: about 9 px against a 28 px
/// error on the synthetic room.
const PRINCIPAL_FLOOR_PX: f64 = 10.0;

/// The intrinsics' 1-sigma that a pose covariance carries. A known
/// calibration contributes nothing. An estimated one contributes its fitted
/// sigma with the principal point floored at [`PRINCIPAL_FLOOR_PX`]; before
/// any fit, the generic estimated sigma stands in.
fn pose_intrinsics_sigma(
    estimated: bool,
    fitted: Option<IntrinsicsSigma>,
    calibration: &CameraCalibration,
) -> IntrinsicsSigma {
    if !estimated {
        return IntrinsicsSigma::known();
    }
    match fitted {
        Some(mut sigma) => {
            sigma.cx = sigma.cx.max(PRINCIPAL_FLOOR_PX);
            sigma.cy = sigma.cy.max(PRINCIPAL_FLOOR_PX);
            sigma.covariance = None;
            sigma
        }
        None => IntrinsicsSigma::estimated(calibration),
    }
}

/// A lone tag's pose is precise enough to start, to be the tag-only pose, or
/// to be a bootstrap when its implied camera sigma is at most this (metres).
const PRECISE_SIGMA_M: f64 = 0.30;
/// A mapped tag in view measures its own distance from the camera (from its
/// size, whichever way an ambiguous tag tilts). A committed pose whose
/// distance to the tag differs from that by more than `SCALE_CONTRADICTS`
/// (relative) rests on a map whose scale has drifted; within `SCALE_AGREES`
/// the map agrees with the tag.
const SCALE_CONTRADICTS: f64 = 0.06;
const SCALE_AGREES: f64 = 0.02;

/// The map's drift along the path, 1 sigma per committed frame (metres,
/// radians): a random walk, as the placement walk is for a tag. Measured on
/// the 120 fps back-off scene (error 28 cm after 360 frames, 0.28 / sqrt(360)).
const MAP_DRIFT_STEP_M: f64 = 0.015;
const MAP_DRIFT_STEP_RAD: f64 = 0.003;
/// The main track's precision gate: a frame whose drift-inclusive implied
/// camera sigma exceeds this (metres) goes to the weak output, not the track.
const MAIN_SIGMA_M: f64 = 0.6;
/// The Mahalanobis distance (position, drift and tag covariances summed)
/// beyond which the joint and the tag-only poses disagree.
const DRIFT_MAHALANOBIS: f64 = 3.0;

/// The squared Mahalanobis distance of two poses' positions under the sum of
/// their covariances (translation blocks). `None` when the sum is not
/// positive definite.
fn position_mahalanobis_sq(
    a: &Se3Transform,
    b: &Se3Transform,
    cov_a: &[[f64; 6]; 6],
    cov_b: &[[f64; 6]; 6],
) -> Option<f64> {
    let d = [
        a.translation.x - b.translation.x,
        a.translation.y - b.translation.y,
        a.translation.z - b.translation.z,
    ];
    let m = |i: usize, j: usize| cov_a[3 + i][3 + j] + cov_b[3 + i][3 + j];
    let det = m(0, 0) * (m(1, 1) * m(2, 2) - m(1, 2) * m(2, 1))
        - m(0, 1) * (m(1, 0) * m(2, 2) - m(1, 2) * m(2, 0))
        + m(0, 2) * (m(1, 0) * m(2, 1) - m(1, 1) * m(2, 0));
    if det.is_nan() || det <= 0.0 || m(0, 0) <= 0.0 || m(1, 1) <= 0.0 || m(2, 2) <= 0.0 {
        return None;
    }
    let inv = [
        [
            (m(1, 1) * m(2, 2) - m(1, 2) * m(2, 1)) / det,
            (m(0, 2) * m(2, 1) - m(0, 1) * m(2, 2)) / det,
            (m(0, 1) * m(1, 2) - m(0, 2) * m(1, 1)) / det,
        ],
        [
            (m(1, 2) * m(2, 0) - m(1, 0) * m(2, 2)) / det,
            (m(0, 0) * m(2, 2) - m(0, 2) * m(2, 0)) / det,
            (m(0, 2) * m(1, 0) - m(0, 0) * m(1, 2)) / det,
        ],
        [
            (m(1, 0) * m(2, 1) - m(1, 1) * m(2, 0)) / det,
            (m(0, 1) * m(2, 0) - m(0, 0) * m(2, 1)) / det,
            (m(0, 0) * m(1, 1) - m(0, 1) * m(1, 0)) / det,
        ],
    ];
    let mut d2 = 0.0;
    for i in 0..3 {
        for j in 0..3 {
            d2 += d[i] * inv[i][j] * d[j];
        }
    }
    Some(d2)
}

/// The map's accumulated drift as variances per axis (rotation first) plus
/// the walk, added to a pose covariance.
fn with_drift(cov: &[[f64; 6]; 6], drift: &[f64; 6]) -> [[f64; 6]; 6] {
    let mut out = *cov;
    for i in 0..6 {
        out[i][i] += drift[i];
    }
    out
}

/// The motion allowed since the last live pose, 1 sigma per frame (radians,
/// metres), when a lone tag's pose is fused with it (see [`fuse_prediction`]).
/// Measured on the turnaway scene over 6 noise seeds: a 2 cm translation sigma
/// lagged the camera's approach and lost about 35 frames after the
/// relocalization to the scale check; 5 cm keeps them.
const FUSE_ROT_RAD: f64 = 1.0 * std::f64::consts::PI / 180.0;
const FUSE_TRN_M: f64 = 0.05;
/// The map points a lone small tag's frame must rest on to be committed (see
/// `weak_lone` in the frame path).
const LONE_HOLD_POINTS: usize = 4;
/// A lone tag of any size resting on fewer than `LONE_HOLD_POINTS` map points
/// is held when the frame's pose fits worse than this (px rms): the point or
/// two that pulled it off the tag's corners decided the branch.
const LONE_HOLD_RMS_PX: f64 = 1.5;

#[cfg(test)]
thread_local! {
    /// Tests only: whether the `LONE_HOLD_RMS_PX` hold is on (it always is
    /// outside tests).
    static LONE_RMS_HOLD: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// Whether a lone tag fitting worse than `LONE_HOLD_RMS_PX` is held.
fn lone_rms_hold() -> bool {
    #[cfg(test)]
    return LONE_RMS_HOLD.with(std::cell::Cell::get);
    #[cfg(not(test))]
    true
}
/// A frame with one mapped tag in view and fewer kept map points than this
/// has its pose fused with the last live pose.
const FUSE_POINTS: usize = 15;
/// The squared Mahalanobis distance (6 degrees of freedom, 99%) beyond which
/// the measured pose and the last one disagree and are not fused.
const FUSE_GATE: f64 = 16.81;

/// `a x = b` for a 6x6 `a` by Gaussian elimination with partial pivoting;
/// `None` when `a` is singular.
fn solve6(mut a: [[f64; 6]; 6], mut b: [f64; 6]) -> Option<[f64; 6]> {
    for c in 0..6 {
        let p = (c..6).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[p][c].abs() <= 1e-300 || a[p][c].is_nan() {
            return None;
        }
        a.swap(c, p);
        b.swap(c, p);
        for r in c + 1..6 {
            let f = a[r][c] / a[c][c];
            for k in c..6 {
                a[r][k] -= f * a[c][k];
            }
            b[r] -= f * b[c];
        }
    }
    let mut x = [0.0; 6];
    for r in (0..6).rev() {
        let s: f64 = (r + 1..6).map(|k| a[r][k] * x[k]).sum();
        x[r] = (b[r] - s) / a[r][r];
    }
    x.iter().all(|v| v.is_finite()).then_some(x)
}

/// A pose fused with the last live pose `predicted`, `gap` frames before: the
/// linearised update `pose + C (C + P)^-1 (predicted - pose)`, with `C` the
/// pose's covariance (reference frame, rotation first, left rotation and
/// additive translation increments) and `P` the motion since, diagonal at
/// `FUSE_ROT_RAD` and `FUSE_TRN_M` per frame of `gap`; `None` when the two
/// disagree beyond `FUSE_GATE`. A lone small tag's corners pin its bearing and
/// distance, not its tilt: a lateral shift with a yaw toward the tag (the
/// planar ambiguity's valley, between the two square-PnP branches) moves its
/// corners by a fraction of a pixel. Along that valley the last pose decides,
/// so the pose does not flip between the branches or jitter with the corners'
/// rounding; across it the corners do. The prior is the last pose, not the
/// constant-velocity prediction: along the valley the corners hardly correct
/// the fused pose, so a velocity carried there never dies out (measured: the
/// track left the tag within 40 frames, and still with the velocity damped to
/// 0.7).
fn fuse_prediction(
    pose: &Se3Transform,
    covariance: &[[f64; 6]; 6],
    predicted: &Se3Transform,
    gap: usize,
) -> Option<Se3Transform> {
    // `a b^T` and `a b` of row-major rotations.
    let mul_t = |a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]| {
        let mut m = [[0.0; 3]; 3];
        for (i, row) in m.iter_mut().enumerate() {
            for (j, v) in row.iter_mut().enumerate() {
                *v = (0..3).map(|k| a[i][k] * b[j][k]).sum();
            }
        }
        m
    };
    let mul = |a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]| {
        let mut m = [[0.0; 3]; 3];
        for (i, row) in m.iter_mut().enumerate() {
            for (j, v) in row.iter_mut().enumerate() {
                *v = (0..3).map(|k| a[i][k] * b[k][j]).sum();
            }
        }
        m
    };
    let w = eidos_calibration::so3_log(RotationMatrix3 {
        m: mul_t(&predicted.rotation.m, &pose.rotation.m),
    });
    let (p, q) = (predicted.translation, pose.translation);
    let e = [w[0], w[1], w[2], p.x - q.x, p.y - q.y, p.z - q.z];
    let g = gap.max(1) as f64;
    let mut sum = *covariance;
    for (i, row) in sum.iter_mut().enumerate() {
        let sd = g * if i < 3 { FUSE_ROT_RAD } else { FUSE_TRN_M };
        row[i] += sd * sd;
    }
    let k = solve6(sum, e)?;
    // The last pose and the measured one disagree beyond both covariances
    // (the camera moved faster than the allowance): the measurement stands.
    let d2: f64 = e.iter().zip(&k).map(|(a, b)| a * b).sum();
    if d2 > FUSE_GATE {
        return None;
    }
    let mut d = [0.0; 6];
    for (i, out) in d.iter_mut().enumerate() {
        *out = (0..6).map(|j| covariance[i][j] * k[j]).sum();
    }
    let rotation = so3_orthonormalize(RotationMatrix3 {
        m: mul(
            &eidos_calibration::so3_exp([d[0], d[1], d[2]]).m,
            &pose.rotation.m,
        ),
    });
    Some(Se3Transform {
        rotation,
        translation: Translation3 {
            x: q.x + d[3],
            y: q.y + d[4],
            z: q.z + d[5],
        },
    })
}

fn refine_tag_pose(
    corners: &[PixelCoordinate; 4],
    reference_from_tag: &Se3Transform,
    side: f64,
    calibration: &CameraCalibration,
    refine: PnpRefineConfig,
    anchor: Option<Se3Transform>,
    intrinsics: IntrinsicsSigma,
) -> Option<(Se3Transform, f64, [[f64; 6]; 6])> {
    let sol = solve_square_pnp(corners, side, calibration, refine)?;
    let object: Vec<Point3> = square_object_corners(side)
        .iter()
        .map(|c| apply(reference_from_tag, *c))
        .collect();
    let starts: Vec<Se3Transform> = std::iter::once(sol.best)
        .chain(sol.alternative)
        .map(|c| se3_compose(*reference_from_tag, se3_inverse(c.camera_from_object)))
        .chain(anchor)
        .collect();
    let mut found: Vec<(Se3Transform, f64)> = Vec::new();
    for start in starts {
        if let Some(result) =
            refine_pose_lm(&object, corners, calibration, se3_inverse(start), refine)
        {
            found.push((se3_inverse(result.camera_from_object), result.rms_px));
        }
    }
    if let Some(a) = anchor
        && let Some(rms) = reprojection_rms(&object, corners, calibration, &se3_inverse(a))
    {
        found.push((a, rms));
    }
    let key = |f: &(Se3Transform, f64)| {
        f.1 + anchor.map_or(0.0, |a| ANCHOR_PX_PER_M * pose_distance(&f.0, &a))
    };
    let (pose, rms) = found
        .iter()
        .min_by(|x, y| key(x).total_cmp(&key(y)))
        .copied()?;
    let options = PoseCovarianceOptions {
        point_sigma_m: 0.0,
        intrinsics: Some(intrinsics),
        ..PoseCovarianceOptions::default()
    };
    let covariance = refine_pose_covariance_with(
        &object,
        corners,
        calibration,
        se3_inverse(pose),
        refine.loss,
        &options,
    )?;
    Some((
        pose,
        rms,
        reference_pose_covariance(&covariance.covariance, &pose),
    ))
}

/// Refines `start` the way the mapper always has: refine on everything, keep
/// what lies within 12 px, refine, keep what lies within 4 px, refine. Tag
/// corners are always kept. When a pass already converged and the next gate
/// keeps the exact same correspondence set, the redundant re-solve is skipped.
fn refine_start(
    problem: &PoseProblem,
    start: Se3Transform,
    gate: &mut GateScratch,
    keep: &mut Vec<bool>,
) -> Option<(Se3Transform, f64)> {
    let (object, image, tag_points) = (problem.object, problem.image, problem.tag_points);
    let enough = |n: usize| n >= 6 || (tag_points >= 4 && n >= 4);
    let mut camera_from_reference = se3_inverse(start);
    gate.keep.clear();
    gate.keep.resize(object.len(), true);
    let mut need_solve = true;
    let mut last_result = None;
    for radius in [12.0, INLIER_PX] {
        if need_solve {
            gate.subset(problem);
            if !enough(gate.object.len()) {
                return None;
            }
            let result = refine_pose_lm_weighted(
                &gate.object,
                &gate.image,
                problem.calibration,
                camera_from_reference,
                problem.refine,
                &gate.weight,
            )?;
            camera_from_reference = result.camera_from_object;
            last_result = Some(result);
        }
        let converged = last_result
            .as_ref()
            .is_some_and(|r| r.iterations < problem.refine.max_iterations);
        let mut changed = false;
        let radius_sq = radius * radius;
        for n in 0..object.len() {
            let next = n < tag_points
                || problem
                    .camera
                    .project(apply(&camera_from_reference, object[n]))
                    .is_some_and(|px| {
                        let du = px.u - image[n].u;
                        let dv = px.v - image[n].v;
                        du * du + dv * dv < radius_sq
                    });
            if gate.keep[n] != next {
                gate.keep[n] = next;
                changed = true;
            }
        }
        need_solve = changed || !converged || object.len() == tag_points;
    }
    let result = if need_solve {
        gate.subset(problem);
        if !enough(gate.object.len()) {
            return None;
        }
        refine_pose_lm_weighted(
            &gate.object,
            &gate.image,
            problem.calibration,
            camera_from_reference,
            problem.refine,
            &gate.weight,
        )?
    } else {
        last_result?
    };
    keep.clone_from(&gate.keep);
    Some((se3_inverse(result.camera_from_object), result.rms_px))
}

/// A frame's residual model: the inlier share of its correspondences and
/// the scale of the inlier residuals (pixels), fitted by EM with a uniform
/// outlier density over the image.
#[derive(Clone, Copy)]
struct FrameModel {
    inlier: f64,
    scale_px: f64,
}

impl Default for FrameModel {
    fn default() -> Self {
        Self {
            inlier: 0.9,
            scale_px: 1.0,
        }
    }
}

/// Student-t density (3 degrees of freedom, two dimensions) of a squared
/// pixel residual, per square pixel.
fn student_density(r2: f64, scale_px: f64) -> f64 {
    let s2 = scale_px * scale_px;
    (0.5 / (std::f64::consts::PI * s2)) * (1.0 + r2 / (3.0 * s2)).powf(-2.5)
}

/// The frame's model, from the residuals of `pose` over every
/// correspondence: the scale starts from the median residual (a 2-D Gaussian's
/// median radius is 1.177 sigma) and both are refined by EM.
fn frame_model(
    problem: &PoseProblem,
    pose: &Se3Transform,
    (r2s, radii): (&mut Vec<f64>, &mut Vec<f64>),
) -> FrameModel {
    let camera_from_reference = se3_inverse(*pose);
    r2s.clear();
    r2s.extend((0..problem.object.len()).filter_map(|n| {
        problem
            .camera
            .project(apply(&camera_from_reference, problem.object[n]))
            .map(|px| (px.u - problem.image[n].u).powi(2) + (px.v - problem.image[n].v).powi(2))
    }));
    if r2s.len() < 4 {
        return FrameModel::default();
    }
    radii.clear();
    radii.extend(r2s.iter().map(|r2| r2.sqrt()));
    // The median: the same value a full sort puts there.
    let middle = radii.len() / 2;
    let (_, &mut median, _) = radii.select_nth_unstable_by(middle, f64::total_cmp);
    let mut scale = (median / 1.177).clamp(0.5, 1.5);
    let mut inlier = 0.8;
    let outlier = 1.0 / problem.area_px;
    for _ in 0..EM_ROUNDS {
        let (mut share, mut weighted) = (0.0, 0.0);
        for &r2 in &*r2s {
            let a = inlier * student_density(r2, scale);
            let g = a / (a + (1.0 - inlier) * outlier);
            share += g;
            weighted += g * r2;
        }
        // At most 95 %: the outlier share never falls below 5 %.
        inlier = (share / r2s.len() as f64).clamp(0.05, 0.95);
        scale = (weighted / (2.0 * share.max(1e-9))).sqrt().clamp(0.5, 1.5);
    }
    FrameModel {
        inlier,
        scale_px: scale,
    }
}

/// The log-likelihood of a pose's correspondences under the frame's model,
/// split into the tags' and the tracks' parts. Each tag's four corners are one
/// observation of one tag (their mean), and each track is one point.
fn point_loglik(problem: &PoseProblem, model: &FrameModel, pose: &Se3Transform) -> (f64, f64) {
    let camera_from_reference = se3_inverse(*pose);
    let outlier = 1.0 / problem.area_px;
    let point = |n: usize| -> f64 {
        match problem
            .camera
            .project(apply(&camera_from_reference, problem.object[n]))
        {
            Some(px) => {
                let r2 = (px.u - problem.image[n].u).powi(2) + (px.v - problem.image[n].v).powi(2);
                (model.inlier * student_density(r2, model.scale_px)
                    + (1.0 - model.inlier) * outlier)
                    .ln()
            }
            None => ((1.0 - model.inlier) * outlier).ln(),
        }
    };
    let tags: f64 = (0..problem.tag_points)
        .step_by(4)
        .map(|g| (g..(g + 4).min(problem.tag_points)).map(point).sum::<f64>() / 4.0)
        .sum();
    let tracks: f64 = (problem.tag_points..problem.object.len()).map(point).sum();
    (tags, tracks)
}

/// A short reading of a log-likelihood ratio: the odds, never inf.
fn write_odds(out: &mut String, lead: f64) {
    let odds = lead.exp();
    if odds.is_finite() && odds < 1000.0 {
        let _ = write!(out, "{odds:.0}x");
    } else {
        out.push_str(">999x");
    }
}

/// Whether two poses are the same to within 1 cm and half a degree: an
/// alternate that close to the committed pose is not evidence against it.
fn same_pose(a: &Se3Transform, b: &Se3Transform) -> bool {
    let (p, q) = (a.translation, b.translation);
    let d = ((p.x - q.x).powi(2) + (p.y - q.y).powi(2) + (p.z - q.z).powi(2)).sqrt();
    d < 0.01
        && eidos_calibration::rotation_angle_between(&a.rotation, &b.rotation) < 0.5f64.to_radians()
}

/// Whether a pose agrees with the motion prediction, for the viewer.
fn motion_text(pose: &Se3Transform, predicted: Option<Se3Transform>) -> &'static str {
    match predicted {
        Some(p) if pose_distance(pose, &p) < 0.05 => "motion agrees",
        Some(_) => "motion disagrees",
        None => "no motion prediction",
    }
}

/// Log-likelihood of a pose under the motion prior (nothing without a
/// prediction).
fn motion_loglik(predicted: Option<Se3Transform>, pose: &Se3Transform, sigma_m: f64) -> f64 {
    predicted.map_or(0.0, |p| {
        let d = pose_distance(pose, &p) / sigma_m;
        -0.5 * d * d
    })
}

/// A pose's total log-likelihood this frame: the evidence under the frame's
/// model, and the motion prior.
fn candidate_loglik(
    problem: &PoseProblem,
    model: &FrameModel,
    predicted: Option<Se3Transform>,
    pose: &Se3Transform,
    motion_sigma_m: f64,
) -> (f64, [f64; 3]) {
    let (tags, tracks) = point_loglik(problem, model, pose);
    let motion = motion_loglik(predicted, pose, motion_sigma_m);
    (tags + tracks + motion, [tags, tracks, motion])
}

/// A pose's solution: its standard deviations from the normal matrix of the
/// kept correspondences (a loud 1 m and 90 deg without one).
fn solution_of(
    problem: &PoseProblem,
    pose: Se3Transform,
    rms_px: f64,
    keep: &[bool],
    (o, i, scratch): (
        &mut Vec<Point3>,
        &mut Vec<PixelCoordinate>,
        &mut PoseCovarianceScratch,
    ),
) -> Solution {
    let mut solution = kept_solution(problem, rms_px, keep);
    o.clear();
    i.clear();
    for n in (0..problem.object.len()).filter(|&n| keep[n]) {
        o.push(problem.object[n]);
        i.push(problem.image[n]);
    }
    // A frame of tag corners alone has the tags' placement as its only 3D
    // error (none for a tag the map placed at its origin); the library's
    // default 3 cm per point is for triangulated points, and would put a
    // tag's rotation at tens of degrees.
    let point_sigma_m = if problem.tag_points == problem.object.len() {
        0.0
    } else {
        PoseCovarianceOptions::default().point_sigma_m
    };
    let options = PoseCovarianceOptions {
        point_sigma_m,
        intrinsics: Some(problem.intrinsics),
        ..PoseCovarianceOptions::default()
    };
    let covariance = refine_pose_covariance_into(
        o,
        i,
        problem.calibration,
        se3_inverse(pose),
        problem.refine.loss,
        &options,
        scratch,
    )
    .map(|cov| reference_pose_covariance(&cov.covariance, &pose));
    solution.sigma = Some(covariance.map_or(UNKNOWN_SIGMA, |c| pose_sigma(&c)));
    solution.covariance = covariance;
    solution
}

/// A pose's fit and kept count, without its standard deviations (`None`).
fn kept_solution(problem: &PoseProblem, rms_px: f64, keep: &[bool]) -> Solution {
    Solution {
        rms_px,
        kept: (problem.tag_points..keep.len())
            .filter(|&n| keep[n])
            .count(),
        sigma: None,
        covariance: None,
    }
}

/// One frame's record in the live trajectory, in the map's own frame (as
/// the run record writes it; [`PoseEstimate`] is the reference-frame output).
#[derive(Clone, Debug)]
pub struct TrajectoryRecord {
    pub frame: usize,
    pub pose: Se3Transform,
    pub tags: Vec<u32>,
    pub points: usize,
    pub rms_px: f64,
    pub source: &'static str,
    /// What the pose rests on: from whether the committed solve used mapped
    /// tags' corners and tracked map points (not from `source`).
    pub pose_from: PoseFrom,
    /// Its standard deviations in the map frame, from the covariance in the
    /// library's convention (see `left_perturbation_covariance`).
    pub sigma: PoseSigma,
    /// The committed pose and the alternates, when there were two or more
    /// hypotheses; `chosen` indexes them and `why` says what decided.
    pub hyps: Vec<Hypothesis>,
    pub chosen: usize,
    pub why: String,
}

/// A lone small or ambiguous tag's pose, output beside the main track (see
/// [`WeakPose`]). Map frame, with its covariance in the library's convention.
#[derive(Clone, Copy)]
struct WeakRecord {
    frame: usize,
    pose: Se3Transform,
    covariance: [[f64; 6]; 6],
    source: &'static str,
    tag: u32,
    side_px: f64,
    view_deg: f64,
    rms_px: f64,
}

/// The front end: tracks, the live trajectory and the frame path's state.
struct FrontEnd {
    /// This frame's weak candidate (a lone small or ambiguous tag), if any.
    weak: Option<WeakRecord>,
    /// The last weak candidate, which the next one is tied to.
    weak_last: Option<WeakRecord>,
    /// The map's drift since its last anchor: variances per axis (rotation
    /// first), grown by each committed frame, zeroed by an anchored frame.
    map_drift: [f64; 6],
    /// This frame's kept tags, for the output.
    observed: Vec<ObservedTag>,
    /// This frame's sighted tracks, for the output (see
    /// [`FrameOutput::tracked`]).
    tracked: Vec<TrackedFeature>,
    pools: LevelPools,
    detector: eidos_detectors::aruco::TrackedTagDetector,
    out: TrackedTagOutput,
    tag_solver: RigPoseSolver,
    estimate: RigPoseEstimate,
    good: GoodFeatures,
    flow: SparseLucasKanade,
    lk: LkScratch,
    /// This frame's mature tracks, and the Lucas-Kanade tracks' check flags.
    guided_idx: Vec<usize>,
    /// This frame's scouts and the pixels Lucas-Kanade found for them.
    scouts: Vec<usize>,
    scout_px: Vec<Option<PixelCoordinate>>,
    lk_checked: Vec<bool>,
    tracks: Vec<Track>,
    spares: TrackSpares,
    /// The trajectory records a window step may still edit: the last two, and
    /// those of frames with a pending window apply (see `process`).
    live: VecDeque<TrajectoryRecord>,
    /// Records that left `live`, whose lists the next records reuse.
    spare_records: Vec<TrajectoryRecord>,
    keyframe_sightings: SortedFrames<Vec<Sighting>>,
    /// Sighting lists of frames that are not, or no longer, keyframes: the
    /// next frames' lists.
    spare_sightings: Vec<Vec<Sighting>>,
    /// The tag sightings the tag map's refit samples (see `TagViews`).
    tag_views: TagViews,
    /// The frame the mapper kept of the last tick: a [`FrameInput::held`]
    /// frame, or the copy of a [`FrameInput::copied`] one. The tracker reads
    /// it as the next frame's previous frame.
    prev: Option<MapFrame>,
    /// Reusable half-size level scratch for borrowed frames without a caller-provided level.
    half_scratch: Option<FrameLease>,
    corners_buf: Vec<KeyPoint>,
    /// The cell search's sort: an index list and the sorted corners.
    corner_order: Vec<u32>,
    /// The taken points by cell, for the new corners' spacing test.
    spacing_grid: SpacingGrid,
    alive_idx: Vec<usize>,
    gate: GateScratch,
    solve: SolveScratch,
    taken: Vec<PixelCoordinate>,
    observations: Vec<RigTagObservation>,
    alternates: Vec<(&'static str, Se3Transform)>,
    /// This frame's total time in `process`, milliseconds.
    frame_ms: f64,
    stages: StageLog,
    /// Records of earlier frames that a window step edited this call.
    revised: Vec<(usize, Se3Transform)>,
    brief: Brief,
    pending_desc: Vec<KeyPoint>,
    /// Per newly born track in `pending_desc`: `(best_hamming, second_hamming,
    /// map_point_slot)` for zero-alloc descriptor linking at track birth.
    birth_best: Vec<(u32, u32, usize)>,
    /// Projected un-tracked confident map points falling inside the new corners'
    /// bounding box: `(desc_row, map_point_slot, u, v)`.
    birth_cand: Vec<(usize, usize, f64, f64)>,
    /// Whether each newly born track has at least one candidate map point within
    /// the birth-link radius (so `brief.compute` skips corners with no candidate).
    birth_near: Vec<bool>,
    /// Stamp table marking map-point slots already owned by an alive track so
    /// descriptor linking at track birth never duplicates an active point.
    point_active: Vec<u32>,
    point_active_stamp: u32,
    reloc_corners: Vec<KeyPoint>,
    reloc_desc: BinaryDescriptors,
    described: BinaryDescriptors,
    matcher: BruteForceMatcher,
    knn: KnnMatches,
    good_matches: Vec<DMatch>,
    row: [u8; 32],
    relocalized: usize,
    /// A relocalized pose awaiting confirmation by the frames after it.
    reloc_candidate: Option<RelocCandidate>,
    /// Feature relocalization backoff: the next attempt's time and the wait (ns).
    reloc_due_ns: i64,
    reloc_gap_ns: i64,
    doubted: usize,
    /// Since the last relocalization, every pose rested on one tag and few
    /// points: such a pose is fused with the last one (see `fuse_prediction`).
    reloc_tag_only: bool,
    alternates_carried: Vec<Alternate>,
    loop_edges: Vec<(usize, usize, bool, f64)>,
    evidence: Vec<serde_json::Value>,
    last_mapped_view: Option<usize>,
    /// The last frame whose committed pose agreed with a tag's own distance
    /// (see `SCALE_AGREES`).
    scale_ok_frame: usize,
    /// A tag contradicted the map's scale and none has agreed since: a pose
    /// resting on features is committed only while a tag in view agrees.
    scale_doubt: bool,
    last_tag_frame: Option<usize>,
    loop_closures: Vec<(usize, usize, f64)>,
    failures: BTreeMap<&'static str, usize>,
    frame: usize,
    detected: Vec<KeyPoint>,
    detected_frame: Option<usize>,
    /// The response a cell search keeps a corner above: from the last
    /// full-frame detection (0 before the first).
    corner_floor: f32,
    /// The last cell search fell well short (see `CELL_PERCENT`).
    floor_stale: bool,
    /// Per replenish cell: the frame its search is skipped until (it gave no
    /// corner); and this frame's tracks in it.
    quiet: Vec<u32>,
    occupied: Vec<u8>,
    /// Next cell-grid row to start paced cell replenishment from, and how many
    /// rows have been visited since the last full sweep / full detection.
    replenish_row: usize,
    replenish_sweep_rows: usize,
    last_reason: &'static str,
    /// The coast limit of the last frame (`COAST`, or `COAST_FEATURES`
    /// while no mapped tag is in view): how long its state reads coasting.
    coast_limit: usize,
    /// The last frame's motion prediction (map frame) with its frame index,
    /// for a coasting frame's output (see [`FrameOutput::predicted`]).
    prediction: Option<(usize, Se3Transform)>,
    prior_used_until: i64,
    /// The bootstrap chains that have held still so far (see `BOOT_WINDOW_NS`).
    boot_chains: Vec<Vec<BootSample>>,
}

impl FrontEnd {
    /// Fills `tracked` with the tracks alive and sighted in `frame`, leaving
    /// out a pending relocalization's tracks (see [`FrameOutput::tracked`]).
    /// The list keeps its storage from frame to frame.
    fn collect_tracked(&mut self, frame: usize) {
        self.tracked.clear();
        self.tracked.extend(self.tracks.iter().filter_map(|t| {
            let o = t.obs.last()?;
            (t.alive && !t.candidate && o.frame as usize == frame).then_some(TrackedFeature {
                id: t.id,
                u: o.u,
                v: o.v,
            })
        }));
    }
}

/// Values by frame, sorted by frame in one vector: the frames a `FrameVec`
/// keeps past its window (the keyframes'), which arrive in frame order. A
/// `BTreeMap` here held its nodes about half full, so it cost about twice the
/// values (measured on the long input).
#[derive(Clone)]
struct SortedFrames<T> {
    items: Vec<(usize, T)>,
}

impl<T> Default for SortedFrames<T> {
    fn default() -> Self {
        Self { items: Vec::new() }
    }
}

impl<T> SortedFrames<T> {
    fn get(&self, f: &usize) -> Option<&T> {
        self.items
            .binary_search_by_key(f, |(k, _)| *k)
            .ok()
            .map(|i| &self.items[i].1)
    }

    fn insert(&mut self, f: usize, value: T) {
        match self.items.binary_search_by_key(&f, |(k, _)| *k) {
            Ok(i) => self.items[i].1 = value,
            Err(i) => self.items.insert(i, (f, value)),
        }
    }

    fn len(&self) -> usize {
        self.items.len()
    }

    fn remove(&mut self, f: &usize) -> Option<T> {
        self.items
            .binary_search_by_key(f, |(k, _)| *k)
            .ok()
            .map(|i| self.items.remove(i).1)
    }

    fn keys(&self) -> impl Iterator<Item = usize> + '_ {
        self.items.iter().map(|(k, _)| *k)
    }

    /// The values of frames `lo..=hi`, ascending.
    fn range_mut(&mut self, lo: usize, hi: usize) -> impl Iterator<Item = (&usize, &mut T)> {
        let a = self.items.partition_point(|(k, _)| *k < lo);
        let b = self.items.partition_point(|(k, _)| *k <= hi);
        self.items[a..b.max(a)].iter_mut().map(|(k, v)| (&*k, v))
    }

    fn retain(&mut self, mut keep: impl FnMut(usize) -> bool) {
        self.items.retain(|(k, _)| keep(*k));
    }
}

impl<T> IntoIterator for SortedFrames<T> {
    type Item = (usize, T);
    type IntoIter = std::vec::IntoIter<(usize, T)>;

    fn into_iter(self) -> Self::IntoIter {
        self.items.into_iter()
    }
}

/// Values by frame: the recent frames in a dense vector (frame `f` is slot
/// `f - base`), so a map keeps one entry per frame without a `BTreeMap`'s
/// node overhead, and the older frames that were kept (`retire`) in a sorted
/// vector ([`SortedFrames`]), so the store stays as long as the window plus what is kept.
#[derive(Clone)]
struct FrameVec<T> {
    base: usize,
    slots: VecDeque<Option<T>>,
    old: SortedFrames<T>,
}

impl<T> Default for FrameVec<T> {
    fn default() -> Self {
        Self {
            base: 0,
            slots: VecDeque::new(),
            old: SortedFrames::default(),
        }
    }
}

impl<T> FrameVec<T> {
    fn get(&self, f: &usize) -> Option<&T> {
        if *f < self.base {
            self.old.get(f)
        } else {
            self.slots.get(*f - self.base).and_then(Option::as_ref)
        }
    }

    fn contains_key(&self, f: &usize) -> bool {
        self.get(f).is_some()
    }

    fn insert(&mut self, f: usize, value: T) {
        if f < self.base {
            self.old.insert(f, value);
            return;
        }
        let i = f - self.base;
        if self.slots.len() <= i {
            self.slots.resize_with(i + 1, || None);
        }
        self.slots[i] = Some(value);
    }

    /// The number of frames that hold a value.
    fn len(&self) -> usize {
        self.old.len() + self.slots.iter().filter(|s| s.is_some()).count()
    }

    /// The frames that hold a value, ascending.
    fn keys(&self) -> impl Iterator<Item = usize> + '_ {
        let base = self.base;
        self.old.keys().chain(
            self.slots
                .iter()
                .enumerate()
                .filter(|(_, slot)| slot.is_some())
                .map(move |(i, _)| base + i),
        )
    }

    /// The values of the frames in `range`, ascending.
    fn range_mut(&mut self, range: RangeInclusive<usize>) -> impl Iterator<Item = (usize, &mut T)> {
        let base = self.base;
        let (lo, hi) = (*range.start(), *range.end());
        let old = (lo < base && lo <= hi)
            .then(|| self.old.range_mut(lo, hi.min(base - 1)))
            .into_iter()
            .flatten()
            .map(|(&f, v)| (f, v));
        let end = (hi + 1).saturating_sub(base).min(self.slots.len());
        let start = lo.saturating_sub(base).min(end);
        let recent = self
            .slots
            .range_mut(start..end)
            .enumerate()
            .filter_map(move |(i, slot)| slot.as_mut().map(|v| (base + start + i, v)));
        old.chain(recent)
    }

    /// Moves the frames before `before` out of the dense part: those `keep`
    /// accepts go to the sorted vector, the rest are dropped.
    fn retire(&mut self, before: usize, mut keep: impl FnMut(usize) -> bool) {
        while self.base < before {
            let Some(slot) = self.slots.pop_front() else {
                self.base = before;
                break;
            };
            if let Some(v) = slot
                && keep(self.base)
            {
                self.old.insert(self.base, v);
            }
            self.base += 1;
        }
    }

    /// Drops the kept older frames that `keep` no longer accepts.
    fn retain_old(&mut self, keep: impl FnMut(usize) -> bool) {
        self.old.retain(keep);
    }
}

impl<T> Index<&usize> for FrameVec<T> {
    type Output = T;

    fn index(&self, f: &usize) -> &T {
        self.get(f).expect("the frame has a value")
    }
}

/// Pose covariances by frame: the recent frames' in full (a `FrameVec`), and
/// those kept past it (the keyframes') packed as the upper triangle in `f32`,
/// 84 bytes instead of 288. Only the sigmas output for old keyframes and the
/// saved map read those, and `f32` keeps about seven digits of each entry.
#[derive(Clone, Default)]
struct CovStore {
    recent: FrameVec<[[f64; 6]; 6]>,
    old: SortedFrames<[f32; 21]>,
}

impl CovStore {
    fn pack(c: &[[f64; 6]; 6]) -> [f32; 21] {
        let mut out = [0.0f32; 21];
        let mut k = 0;
        for i in 0..6 {
            for j in i..6 {
                out[k] = c[i][j] as f32;
                k += 1;
            }
        }
        out
    }

    fn unpack(p: &[f32; 21]) -> [[f64; 6]; 6] {
        let mut c = [[0.0; 6]; 6];
        let mut k = 0;
        for i in 0..6 {
            for j in i..6 {
                c[i][j] = f64::from(p[k]);
                c[j][i] = c[i][j];
                k += 1;
            }
        }
        c
    }

    fn get(&self, f: &usize) -> Option<[[f64; 6]; 6]> {
        if *f < self.recent.base {
            self.old.get(f).map(Self::unpack)
        } else {
            self.recent.get(f).copied()
        }
    }

    fn insert(&mut self, f: usize, value: [[f64; 6]; 6]) {
        if f < self.recent.base {
            self.old.insert(f, Self::pack(&value));
        } else {
            self.recent.insert(f, value);
        }
    }

    fn len(&self) -> usize {
        self.old.len() + self.recent.len()
    }

    /// As [`FrameVec::retire`]; the kept frames are packed.
    fn retire(&mut self, before: usize, keep: impl FnMut(usize) -> bool) {
        self.recent.retire(before, keep);
        for (f, c) in std::mem::take(&mut self.recent.old) {
            self.old.insert(f, Self::pack(&c));
        }
    }
}

/// The map: poses, points, tags, keyframes, bundle adjustment and delta bookkeeping.
struct MapState {
    tags: BTreeMap<u32, (Se3Transform, usize)>,
    reference_tag: u32,
    pending: HashMap<u32, Vec<(Se3Transform, [PixelCoordinate; 4])>>,
    points: Vec<MapPoint>,
    /// The id the next triangulated point takes (see `MapPoint::id`).
    next_point_id: u32,
    /// The budget cells (see `budget_points`), and the run's points that have
    /// not settled into one yet, by slot.
    cells: HashMap<u64, BudgetCell>,
    /// Member lists made at setup for the cells opened later (`cell_pool`
    /// of them, the cells' table reserved as many), and the cells opened
    /// after they ran out, each an allocation (`MapSizes::cells_beyond_pool`).
    cell_members: Vec<Vec<u32>>,
    cells_beyond_pool: usize,
    unsettled: Vec<u32>,
    /// Slots of evicted or culled points no track holds, since the dead
    /// slots were last freed (see `free_dead_points`).
    dead: usize,
    /// The dead slots are due to be freed: `budget_points` found them a
    /// share of the table, and the next frame's map work frees them first
    /// (see `free_dead_points`), off the keyframe's tick.
    free_due: bool,
    /// Freed slots, which new points take before the table grows (a freed
    /// slot holds an invalid point with id `FREE_ID`).
    free: Vec<u32>,
    /// Slots whose point has turned invalid and is not freed yet: what
    /// `free_dead_points` looks at, so it does not walk the table.
    dying: Vec<u32>,
    /// Scratch of `free_dead_points`: the dying slots still held, and a flag
    /// per slot for the rows freed (kept so the frees allocate nothing).
    dying_spare: Vec<u32>,
    gone: Vec<bool>,
    /// Each region's cell level, set by the first point that settles in it
    /// (see `budget_points`).
    regions: HashMap<u64, u8>,
    /// Per point slot: whether a track or the window uses it (scratch of
    /// `budget_points`).
    in_use: Vec<bool>,
    poses: FrameVec<Se3Transform>,
    /// The keyframes: those the map keeps, and the window's temporary ones
    /// (`keyframe_temp`) until they leave it (see `admit_keyframe`).
    keyframes: Vec<usize>,
    /// The temporary keyframes, ascending: window keyframes that add nothing
    /// to the map. They are never announced and are dropped once out of reach.
    keyframe_temp: Vec<usize>,
    /// The kept keyframes' bins of place and view direction (see
    /// `keyframe_bin`), each with the smallest position sigma among them (m).
    keyframe_bins: HashMap<u64, f64>,
    map_desc: BinaryDescriptors,
    desc_point: Vec<usize>,
    ba_graph: FactorGraph,
    ba_poses: Vec<(usize, PoseId)>,
    ba_points: Vec<Option<LandmarkId>>,
    window_scratch: WindowScratch,
    /// Boxes of commits already run, for the next commits.
    // Boxes, so a spare moves into a commit job as it is.
    #[allow(clippy::vec_box)]
    spare_committed: Vec<Box<Committed>>,
    /// `bound_history`'s first posed sightings of the tracks.
    first_seen: Vec<usize>,
    /// `snapshot_into`'s point slots in id order.
    snapshot_order: Vec<usize>,
    solver: Solver,
    cov_of: CovStore,
    /// Each placed tag's placement covariance, in the map frame (see
    /// [`TagRecord::covariance`]).
    tag_cov: BTreeMap<u32, [[f64; 6]; 6]>,
    /// Each tag's placement excess in the window adjustment, in px^2: a
    /// running mean of its corners' residual variance beyond the corner
    /// noise, measured against the adjusted poses (see `update_tag_excess`).
    tag_excess: BTreeMap<u32, f64>,
    /// Tags jointly locked into the map by `tag_map` (the reference tag, loaded
    /// tags, and placed tags once co-visible with another mapped tag and refined).
    tag_refined: BTreeSet<u32>,
    /// The chain's random walk, in the map frame (a left perturbation): the
    /// sum of each committed frame's step, moved to the map frame by that
    /// frame's pose (see [`MapperConfig::placement_step_m`]). A tag placed now
    /// carries it, as its sightings' camera poses do.
    walk: [[f64; 6]; 6],
    /// One frame's step covariance in the camera frame, from the config.
    step_cov: [[f64; 6]; 6],
    ba_ms: Vec<f64>,
    map_runs: Vec<(usize, f64, f64)>,
    /// The tag map's last calibration with the tag ids its targets were.
    rig_fit: Option<(Vec<u32>, RigCalibrationFit)>,
    /// The tag map's per-view starting poses and working storage, kept
    /// across solves.
    rig_views: RigViewCache,
    /// The tag map's inputs and result, in storage kept across solves.
    rig_work: TagMapWork,
    online_calibration: bool,
    online_runs: Vec<OnlineRun>,
    /// 1-sigma of the intrinsics the map last moved to (`None` before the
    /// first move): the prior of the next inverse-variance fusion.
    online_sigma: Option<IntrinsicsSigma>,
    /// The 1-sigma of the first refinement's covariance, held for the later
    /// runs (the covariance is most of a call's cost).
    online_fit_sigma: Option<IntrinsicsSigma>,
    /// The last online refinement whose poses and tags were applied.
    online_last: Option<OnlineRefinement>,
    delta: MapDelta,
    /// This call's trajectory changes (see [`TrajectoryDelta`]) and the
    /// corrections issued so far.
    stream: TrajectoryDelta,
    revision: u64,
    dirty_poses: Vec<usize>,
    dirty_points: Vec<usize>,
    dirty_tags: Vec<u32>,
    reported: Vec<bool>,
    reference: Option<KnownTagPoses>,
    reference_from_map: Se3Transform,
    alignment: AlignmentState,
    /// The alignment's covariance (zero unless aligned), see `alignment_covariance`.
    alignment_cov: [[f64; 6]; 6],
    seq: u64,
    run_id: u64,
    jobs: VecDeque<MapJob>,
    ba_left: u32,
    ba_max_iters: u32,
    ba_built: bool,
    ba_begun: bool,
    ba_ms_run: f64,
    pending_calibration: Option<CameraCalibration>,
    /// Frames a loaded map covers (0 for a fresh run). Its keyframes are held
    /// fixed by the window adjustment; the frames after it are the run's own.
    loaded_frames: usize,
    /// When the map was created, nanoseconds since the Unix epoch, and by what
    /// (a loaded map keeps its own).
    created_unix_ns: u64,
    creator: String,
}

/// The mapper: its configuration, the front end and the map.
pub struct LiveMapper {
    calibration: CameraCalibration,
    calibration_info: CalibrationInfo,
    camera: RigCamera,
    rig: Rig,
    k: CameraIntrinsics,
    side: f64,
    width: usize,
    height: usize,
    target_tracks: usize,
    refine: PnpRefineConfig,
    evidence_ranges: Vec<(usize, usize)>,
    camera_from_rig: Option<Se3Transform>,
    map_budget: Option<Duration>,
    front: FrontEnd,
    map: MapState,
    /// The last posed frame's output pose (see `pose_estimate`).
    pose_out: Option<PoseEstimate>,
}

/// What the frame path hands the map work.
struct MapInputs<'a> {
    frame: usize,
    current: FrameRef<'a>,
    /// The frame's holder when the caller gave one ([`FrameInput::held`]): a
    /// commit the budget leaves queued holds a share of it instead of a copy.
    held: Option<&'a MapFrame>,
    sightings: Vec<Sighting>,
    committed: Option<Committed>,
    ctx: MapCtx,
}

/// The camera and sizes the map work needs, and the solver's slice per step.
#[derive(Clone, Copy)]
struct MapCtx {
    calibration: CameraCalibration,
    camera: RigCamera,
    k: CameraIntrinsics,
    side: f64,
    width: usize,
    height: usize,
    ba_slice: u32,
    tag_iterations: u32,
    /// Whether the tag map's calibration starts from its last solution.
    warm: bool,
}

/// A frame's committed pose with its covariance.
#[derive(Clone, Copy)]
struct Committed {
    pose: Se3Transform,
    cov: [[f64; 6]; 6],
}

/// What the frame path leaves for the map work and the frame's tail.
struct FrameSolve {
    sightings: Vec<Sighting>,
    tick: Instant,
    committed: Option<Committed>,
}

impl LiveMapper {
    /// A mapper for `config` and `camera`. Nothing is read or allocated per
    /// frame beyond the map's growth.
    pub fn new(config: MapperConfig, camera_setup: CameraSetup) -> Self {
        let (step_rad, step_m) = config.placement_step();
        let calibration = camera_setup.calibration();
        let rig = Rig::new(vec![RigCamera::new(calibration, se3_identity())]);
        let camera = rig.camera(0).copied().expect("the rig has one camera");
        let mut params = TrackedDetectorParams::from_params(&[]);
        params.dictionary = config.tracker.dictionary;
        Self {
            calibration,
            calibration_info: camera_setup.info(),
            camera,
            rig,
            k: calibration.intrinsics,
            side: config.tag_size_m,
            width: config.width,
            height: config.height,
            target_tracks: config.tracker.target_tracks,
            refine: PnpRefineConfig {
                max_iterations: 15,
                loss: RobustLoss::Huber { delta: 2.0 },
            },
            evidence_ranges: config.evidence_ranges,
            camera_from_rig: config.rig_from_camera.map(se3_inverse),
            map_budget: config.map_budget_us.map(Duration::from_micros),
            front: FrontEnd {
                pools: LevelPools::lazy(config.width, config.height, 6),
                detector: params.detector(),
                out: TrackedTagOutput::default(),
                tag_solver: RigPoseSolver::new(RigPoseConfig::default()),
                estimate: RigPoseEstimate::default(),
                good: GoodFeatures::new(GoodFeaturesConfig {
                    max_corners: config.tracker.max_corners,
                    quality_level: 0.01,
                    min_distance: f64::from(MIN_TRACK_SPACING),
                    ..GoodFeaturesConfig::default()
                }),
                flow: SparseLucasKanade::new(SparseLucasKanadeConfig {
                    window_radius: config.tracker.lk_window / 2,
                    pyramid_levels: config.tracker.lk_levels,
                    ..SparseLucasKanadeConfig::default()
                }),
                tracks: Vec::new(),
                spares: TrackSpares::sized(config.tracker.target_tracks),
                live: VecDeque::new(),
                spare_records: Vec::new(),
                weak: None,
                weak_last: None,
                map_drift: [0.0; 6],
                observed: Vec::new(),
                tracked: Vec::with_capacity(config.tracker.target_tracks + 100),
                keyframe_sightings: SortedFrames::default(),
                spare_sightings: Vec::new(),
                tag_views: TagViews::default(),
                prev: None,
                half_scratch: None,
                corners_buf: Vec::with_capacity(4096),
                corner_order: Vec::with_capacity(4096),
                spacing_grid: SpacingGrid::default(),
                alive_idx: Vec::new(),
                gate: GateScratch::default(),
                solve: SolveScratch::default(),
                taken: Vec::new(),
                observations: Vec::new(),
                alternates: Vec::new(),
                lk: LkScratch::default(),
                guided_idx: Vec::new(),
                scouts: Vec::new(),
                scout_px: Vec::new(),
                lk_checked: Vec::new(),
                frame_ms: 0.0,
                stages: StageLog::new(),
                revised: Vec::new(),
                brief: Brief::new(BriefConfig::default()),
                pending_desc: Vec::with_capacity(config.tracker.target_tracks + 100),
                birth_best: Vec::with_capacity(config.tracker.target_tracks + 100),
                birth_cand: Vec::with_capacity(4096),
                birth_near: Vec::with_capacity(config.tracker.target_tracks + 100),
                point_active: Vec::with_capacity(8192),
                point_active_stamp: 0,
                reloc_corners: Vec::new(),
                reloc_desc: BinaryDescriptors::new(32),
                described: BinaryDescriptors::new(32),
                matcher: BruteForceMatcher::new(false),
                knn: KnnMatches::default(),
                good_matches: Vec::new(),
                row: [0u8; 32],
                relocalized: 0,
                reloc_candidate: None,
                reloc_due_ns: 0,
                reloc_gap_ns: 0,
                doubted: 0,
                reloc_tag_only: false,
                alternates_carried: Vec::new(),
                loop_edges: Vec::new(),
                evidence: Vec::new(),
                last_mapped_view: None,
                scale_ok_frame: 0,
                scale_doubt: false,
                last_tag_frame: None,
                loop_closures: Vec::new(),
                failures: BTreeMap::new(),
                frame: 0,
                detected: Vec::new(),
                detected_frame: None,
                corner_floor: 0.0,
                floor_stale: false,
                quiet: Vec::new(),
                occupied: Vec::new(),
                replenish_row: 0,
                replenish_sweep_rows: 0,
                last_reason: "no starting pose",
                coast_limit: COAST,
                prediction: None,
                prior_used_until: i64::MIN,
                boot_chains: Vec::new(),
            },
            map: MapState {
                tags: BTreeMap::new(),
                reference_tag: u32::MAX,
                pending: HashMap::new(),
                points: Vec::with_capacity(2048),
                next_point_id: 0,
                cells: HashMap::with_capacity(cell_pool(config.tracker.target_tracks)),
                cell_members: (0..cell_pool(config.tracker.target_tracks))
                    .map(|_| Vec::with_capacity(CELL_MAX + 1))
                    .collect(),
                cells_beyond_pool: 0,
                unsettled: Vec::with_capacity(2048),
                dead: 0,
                free_due: false,
                free: Vec::with_capacity(2048),
                dying: Vec::with_capacity(2048),
                dying_spare: Vec::with_capacity(256),
                gone: Vec::with_capacity(2048),
                regions: HashMap::new(),
                in_use: Vec::with_capacity(2048),
                poses: FrameVec::default(),
                keyframes: Vec::new(),
                keyframe_temp: Vec::new(),
                keyframe_bins: HashMap::new(),
                map_desc: BinaryDescriptors::with_capacity(32, 2048),
                desc_point: Vec::with_capacity(2048),
                ba_graph: FactorGraph::new(),
                ba_poses: Vec::new(),
                ba_points: Vec::with_capacity(2048),
                window_scratch: WindowScratch {
                    seen_by: Vec::with_capacity(2048),
                    seen_points: Vec::with_capacity(2048),
                    ..WindowScratch::default()
                },
                spare_committed: Vec::new(),
                first_seen: Vec::with_capacity(2048),
                snapshot_order: Vec::with_capacity(2048),
                solver: Solver::new(),
                cov_of: CovStore::default(),
                tag_cov: BTreeMap::new(),
                tag_excess: BTreeMap::new(),
                tag_refined: BTreeSet::new(),
                walk: [[0.0; 6]; 6],
                step_cov: placement_step_covariance(step_rad, step_m),
                ba_ms: Vec::new(),
                map_runs: Vec::new(),
                rig_fit: None,
                rig_views: RigViewCache::default(),
                rig_work: TagMapWork::sized(),
                online_calibration: config.online_calibration,
                online_runs: Vec::new(),
                online_sigma: None,
                online_fit_sigma: None,
                online_last: None,
                delta: MapDelta::default(),
                stream: TrajectoryDelta::default(),
                revision: 0,
                dirty_poses: Vec::new(),
                dirty_points: Vec::with_capacity(2048),
                dirty_tags: Vec::new(),
                reported: Vec::with_capacity(2048),
                reference: config.reference.clone(),
                reference_from_map: se3_identity(),
                alignment: AlignmentState {
                    aligned: false,
                    matched_tags: 0,
                    residual_m: 0.0,
                },
                alignment_cov: [[0.0; 6]; 6],
                seq: 0,
                run_id: run_id(),
                jobs: VecDeque::new(),
                ba_left: 0,
                ba_max_iters: BA_ITERATIONS,
                ba_built: false,
                ba_begun: false,
                ba_ms_run: 0.0,
                pending_calibration: None,
                loaded_frames: 0,
                created_unix_ns: created_unix_ns(),
                creator: format!("eidos-mapping {}", env!("CARGO_PKG_VERSION")),
            },
            pose_out: None,
        }
    }

    /// Processes one frame: tracks, poses, maps, and reports what changed.
    ///
    /// Errors from the image or detector primitives are returned with the
    /// mapper left usable for the next frame; the frame is skipped (no pose,
    /// no map change). A frame of the wrong size is a caller error and fails
    /// the same way.
    pub fn process(&mut self, input: FrameInput<'_>) -> Result<FrameOutput<'_>, MapError> {
        let (input_width, input_height) = match &input.frame {
            FrameSource::Frame(frame) => {
                let grey = BorrowedLuma::from_frame_ref(*frame).map_err(MapError::internal)?;
                (grey.width(), grey.height())
            }
            FrameSource::Held(held) => {
                let read = held.read().map_err(MapError::internal)?;
                let grey =
                    BorrowedLuma::from_frame_ref(read.frame_ref()).map_err(MapError::internal)?;
                (grey.width(), grey.height())
            }
            FrameSource::CopyOf(grey) => (grey.width(), grey.height()),
        };
        if input_width != self.width || input_height != self.height {
            return Err(MapError::InvalidInput(format!(
                "frame is {}x{}, the mapper runs at {}x{}",
                input_width, input_height, self.width, self.height
            )));
        }
        let frame = self.front.frame;
        self.front.stages.current.clear();
        self.front.stages.frames.clear();
        self.front.revised.clear();
        self.map.delta.clear();
        self.map.stream.clear();
        let provided = input.pyramid.map(|views| Provided {
            views,
            trusted: input.pyramid_trusted,
        });
        self.advance(
            frame,
            input.t_ns,
            input.frame,
            input.previous,
            input.half,
            input.tags,
            input.pose_priors,
            provided,
        )
        .map_err(MapError::internal)?;
        self.front.frame = frame + 1;
        self.map.seq += 1;
        self.map.delta.seq = self.map.seq;
        self.map.delta.run_id = self.map.run_id;
        // A record stays while a pending window apply may still edit it; the
        // last two always stay (the constant velocity and the anchor read them).
        let oldest_edit = self
            .map
            .jobs
            .iter()
            .filter_map(|job| match job {
                MapJob::WindowApply { frame } => Some(*frame),
                _ => None,
            })
            .min();
        while self.front.live.len() > 2
            && self
                .front
                .live
                .front()
                .is_some_and(|l| oldest_edit.is_none_or(|edit| l.frame < edit))
        {
            if let Some(record) = self.front.live.pop_front() {
                self.front.spare_records.push(record);
            }
        }
        if let Some(l) = self.front.live.back().filter(|l| l.frame == frame) {
            Self::pose_estimate(&self.map, self.camera_from_rig, l, &mut self.pose_out);
        }
        self.front.collect_tracked(frame);
        Ok(self.output(frame, input.t_ns))
    }

    /// Resolves the frame, its half-size level and the previous frame, then
    /// runs the tick on them. A borrowed frame is read in place; a held one
    /// ([`FrameInput::held`]) is read in place and kept for the next tick; only
    /// a [`FrameInput::copied`] one is copied, and its copy kept for the next
    /// tick. A failed tick leaves the kept frame as it was.
    #[allow(clippy::too_many_arguments)]
    fn advance(
        &mut self,
        frame: usize,
        t_ns: i64,
        source: FrameSource<'_>,
        previous: Option<FrameRef<'_>>,
        half: Option<HalfLevel<'_>>,
        external: Option<&TrackedTagOutput>,
        priors: &[PosePrior],
        provided: Option<Provided<'_>>,
    ) -> Result<(), BoxError> {
        let tick = Instant::now();
        let stage = StageLog::start("frame+level");
        // The frame this tick keeps as the next one's previous frame, when the
        // mapper holds it (a held or a copied frame); a borrowed frame's
        // previous frame is the caller's.
        let (borrowed, kept, copied_levels) = match source {
            FrameSource::Frame(frame) => (Some(frame), None, None),
            FrameSource::Held(held) => (None, Some(held), None),
            FrameSource::CopyOf(grey) => {
                let (frame, levels) = lease(grey, &self.front.pools, frame, provided)?;
                (None, Some(MapFrame::Lease(frame)), Some(levels))
            }
        };
        let kept_read = kept.as_ref().map(MapFrame::read).transpose()?;
        let current = match (borrowed, kept_read.as_ref()) {
            (Some(frame), _) => frame,
            (None, Some(read)) => read.frame_ref(),
            (None, None) => return Err("no frame".into()),
        };
        let offered = match copied_levels.as_ref() {
            Some(levels) => levels.level(1).map(FrameRef::from),
            None => usable_half(current, half)?,
        };
        let built = match offered {
            Some(_) => None,
            None => {
                let res = current.format().resolution;
                let want = (res.width.get() / 2, res.height.get() / 2);
                let mut scratch = self.front.half_scratch.take();
                let reuse = scratch.as_ref().is_some_and(|s| {
                    let r = s.format().resolution;
                    (r.width.get(), r.height.get()) == want
                });
                let level = if reuse {
                    let mut dst = scratch.take().ok_or("half scratch")?;
                    box_downscale_luma_into_ref(current, &mut dst)?;
                    dst
                } else {
                    box_downscale_luma_ref(current, 1)?
                };
                Some(level)
            }
        };
        let level = offered
            .or(built.as_ref().map(FrameRef::from))
            .ok_or("no half-size level")?;
        self.front.stages.add(frame, "frame+level", stage);
        let held = self.front.prev.take();
        let held_read = match (&kept, &held) {
            (Some(_), Some(prev)) => Some(prev.read()?),
            _ => None,
        };
        let previous = match kept {
            Some(_) => held_read.as_ref().map(MapFrameRead::frame_ref),
            None => previous,
        };
        let result = self.tick(
            frame,
            t_ns,
            current,
            level,
            previous,
            kept.as_ref(),
            external,
            priors,
            tick,
        );
        drop(held_read);
        drop(kept_read);
        if let Some(level) = built {
            self.front.half_scratch = Some(level);
        }
        match result {
            Ok(()) => {
                self.front.prev = kept;
                Ok(())
            }
            Err(error) => {
                self.front.prev = held;
                Err(error)
            }
        }
    }

    /// Tracks and maps one frame: the frame path, the map work, then the frame's
    /// tail. Errors here are internal (the mapper is then discarded).
    #[allow(clippy::too_many_arguments)]
    fn tick(
        &mut self,
        frame: usize,
        t_ns: i64,
        current: FrameRef<'_>,
        level: FrameRef<'_>,
        previous: Option<FrameRef<'_>>,
        held: Option<&MapFrame>,
        external: Option<&TrackedTagOutput>,
        priors: &[PosePrior],
        tick: Instant,
    ) -> Result<(), BoxError> {
        let FrameSolve {
            sightings,
            tick,
            committed,
        } = self.track_and_solve(
            frame, t_ns, current, level, previous, external, priors, tick,
        )?;
        self.front.observed.clear();
        self.front
            .observed
            .extend(sightings.iter().map(|s| ObservedTag {
                id: s.id,
                corners: s.corners,
            }));
        let ctx = MapCtx {
            calibration: self.calibration,
            camera: self.camera,
            k: self.k,
            side: self.side,
            width: self.width,
            height: self.height,
            ba_slice: if self.map_budget.is_some() {
                1
            } else {
                BA_SLICE_ITERS
            },
            tag_iterations: if self.map_budget.is_some() {
                TAG_MAP_BUDGET_ITERATIONS
            } else {
                TAG_MAP_ITERATIONS
            },
            warm: self.map_budget.is_some(),
        };
        let inputs = MapInputs {
            frame,
            current,
            held,
            sightings,
            committed,
            ctx,
        };
        if let Some(calibration) =
            map_work(&mut self.map, &mut self.front, inputs, self.map_budget)?
        {
            self.calibration = calibration;
            self.k = calibration.intrinsics;
            self.camera.calibration = calibration;
            self.rig.cameras[0].calibration = calibration;
        }
        self.finish_frame(frame, current, level, tick)
    }

    /// Tracks and solves one frame: detection, tracking, the pose and its loop
    /// correction, and the frame's committed pose. The map work follows.
    #[allow(clippy::too_many_arguments)]
    fn track_and_solve(
        &mut self,
        frame: usize,
        t_ns: i64,
        current: FrameRef<'_>,
        level: FrameRef<'_>,
        prev: Option<FrameRef<'_>>,
        external: Option<&TrackedTagOutput>,
        priors: &[PosePrior],
        tick: Instant,
    ) -> Result<FrameSolve, BoxError> {
        let intrinsics = self.pose_intrinsics();
        let reloc_queries = if self.map.loaded_frames > 0 {
            RELOC_LOADED_QUERIES
        } else {
            usize::MAX
        };
        let Self {
            ref rig,
            ref evidence_ranges,
            ref mut front,
            ref mut map,
            calibration,
            camera,
            side,
            width,
            height,
            refine,
            camera_from_rig,
            ..
        } = *self;
        let FrontEnd {
            ref mut detector,
            ref mut out,
            ref mut tag_solver,
            ref mut estimate,
            ref mut good,
            ref mut flow,
            ref mut lk,
            ref mut guided_idx,
            ref mut scouts,
            ref mut scout_px,
            ref mut lk_checked,
            ref mut tracks,
            ref mut spares,
            ref mut live,
            ref mut spare_records,
            ref mut spare_sightings,
            ref mut weak,
            ref mut weak_last,
            ref mut map_drift,
            ref mut alive_idx,
            ref mut gate,
            ref mut solve,
            ref mut observations,
            ref mut alternates,
            ref mut stages,
            ref mut brief,
            ref mut reloc_corners,
            ref mut reloc_desc,
            ref mut reloc_due_ns,
            ref mut reloc_gap_ns,
            ref mut matcher,
            ref mut knn,
            ref mut good_matches,
            ref mut relocalized,
            ref mut reloc_candidate,
            ref mut doubted,
            ref mut reloc_tag_only,
            ref mut alternates_carried,
            ref mut loop_edges,
            ref mut evidence,
            ref mut last_mapped_view,
            ref mut scale_ok_frame,
            ref mut scale_doubt,
            ref mut last_tag_frame,
            ref mut loop_closures,
            ref mut failures,
            ref mut detected,
            ref mut detected_frame,
            ref mut last_reason,
            ref mut coast_limit,
            ref mut prediction,
            ref mut prior_used_until,
            ref mut boot_chains,
            ..
        } = *front;
        let MapState {
            ref mut jobs,
            ref mut ba_left,
            ref mut ba_built,
            ref mut ba_begun,
            ref mut ba_ms_run,
            rig_views: ref mut map_rig_views,
            ref mut tags,
            ref mut tag_cov,
            ref tag_excess,
            ref mut tag_refined,
            ref mut reference_tag,
            ref mut points,
            ref mut poses,
            ref mut keyframes,
            ref keyframe_temp,
            ref mut map_desc,
            ref mut desc_point,
            ref mut delta,
            ref mut stream,
            ref mut revision,
            ref reference_from_map,
            ref mut dirty_poses,
            ref mut dirty_points,
            ref mut dirty_tags,
            ..
        } = *map;
        let t = StageLog::start("tag detect");
        // The list of a frame that is no keyframe's comes back (see
        // `spare_sightings`).
        let mut sightings = spare_sightings.pop().unwrap_or_default();
        match external {
            Some(found) => sightings_into(found, &mut sightings),
            None => {
                detector.apply_into(
                    TrackedTagArgs {
                        frame: current,
                        level,
                    },
                    out,
                )?;
                sightings_into(out, &mut sightings);
            }
        }
        stages.add(frame, "tag detect", t);
        // Constant velocity from the last two live outputs (the poses the
        // front end published, which map optimization does not rewrite).
        let mut previous = [(0usize, se3_identity()); 2];
        let mut previous_len = 0;
        for l in live.iter().rev().take(2) {
            previous[previous_len] = (l.frame, l.pose);
            previous_len += 1;
        }
        let previous = &previous[..previous_len];
        // Coasting: a prediction survives up to `COAST` frames without a
        // pose, so a few blurred frames do not lose the camera. Only a mapped
        // tag the mapper can pose from on its own (`SMALL_TAG_PX` or larger)
        // shortens the coast: small tags without a prediction are held, so
        // a prediction cut off as they come into view (a fast turn back to
        // far tags after the features were lost) left the camera unposed
        // until a relocalization confirmed.
        *coast_limit = if sightings
            .iter()
            .any(|s| tags.contains_key(&s.id) && side_px(&s.corners) >= SMALL_TAG_PX)
        {
            COAST
        } else {
            COAST_FEATURES
        };
        let coast_limit = *coast_limit;
        let predicted_cv = constant_velocity(previous, frame, coast_limit);
        let t_track = Instant::now();

        // Track corners from the previous frame. Mature tracks (a map point
        // and a reference patch) are aligned against the map at the pose the
        // scouts give: a few of them, tracked by Lucas-Kanade only to refine
        // the predicted pose. The candidates (the other tracks) are then
        // tracked by Lucas-Kanade from where that pose's rotation moves them.
        if let Some(prev) = prev {
            // The rotation from the previous frame to a pose of this one,
            // when the previous frame's pose is the last output.
            let rotation_to = |pose: Option<Se3Transform>| match (pose, previous.first()) {
                (Some(pose), Some((f1, p1))) if *f1 + 1 == frame => {
                    Some(relative_rotation(&pose.rotation, &p1.rotation))
                }
                _ => None,
            };
            let rotation = rotation_to(predicted_cv);
            alive_idx.clear();
            guided_idx.clear();
            for (i, t) in tracks.iter_mut().enumerate() {
                if !t.alive {
                    continue;
                }
                if t.point.is_none_or(|p| !points[p].valid) {
                    spares.drop_patch(&mut t.patch);
                }
                if t.patch.is_some() && predicted_cv.is_some() {
                    guided_idx.push(i);
                } else {
                    alive_idx.push(i);
                }
            }
            if guided_idx.len() < GUIDED_MIN_TRACKS {
                alive_idx.append(&mut *guided_idx);
            }
            let mut scouted = None;
            if !guided_idx.is_empty() {
                scouts.clear();
                pick_scouts(&*tracks, &mut *guided_idx, width, height, &mut *scouts);
                lk_checked.clear();
                lk_checked.resize(scouts.len(), false);
                lk_pass(
                    flow,
                    prev,
                    current,
                    Some(level),
                    frame,
                    rotation,
                    0,
                    &calibration,
                    (width, height),
                    &mut *tracks,
                    &*scouts,
                    &*lk_checked,
                    lk,
                    spares,
                    stages,
                    t_track,
                    ["LK scouts", "LK backward"],
                    Some(&mut *scout_px),
                )?;
                let t_scout = StageLog::start("scout pose");
                // The scouts' pose: the prediction refined on the scouts that
                // tracked, gated as the frame's pose solve gates.
                let SolveScratch {
                    object,
                    image,
                    weight,
                    moved,
                    keeps,
                    ..
                } = &mut *solve;
                object.clear();
                image.clear();
                weight.clear();
                for (&i, px) in scouts.iter().zip(&*scout_px) {
                    if let Some(px) = px {
                        object.push(points[tracks[i].point.expect("mature")].p);
                        image.push(*px);
                        weight.push(1.0);
                    }
                }
                let problem = PoseProblem {
                    object,
                    image,
                    weight,
                    tag_points: 0,
                    camera,
                    calibration: &calibration,
                    refine,
                    area_px: (width * height) as f64,
                    intrinsics,
                };
                let mut keep = keeps.pop().unwrap_or_default();
                scouted = predicted_cv
                    .filter(|_| problem.object.len() >= GUIDED_MIN_SCOUTS)
                    .and_then(|start| refine_start(&problem, start, &mut *gate, &mut keep))
                    .filter(|(_, rms)| {
                        *rms < 3.0 && keep.iter().filter(|&&k| k).count() >= GUIDED_MIN_SCOUTS
                    })
                    .map(|(pose, _)| pose);
                keeps.push(keep);
                stages.add(frame, "scout pose", t_scout);
                // Fast motion: the scouts moved farther (median) than the
                // map-guided search and the candidates' shorter pyramid are
                // made for; the frame is tracked as when there is no map.
                moved.clear();
                moved.extend(scouts.iter().zip(&*scout_px).filter_map(|(&i, px)| {
                    let start = tracks[i].obs.last().expect("observed").px();
                    px.map(|p| (p.u - start.u).hypot(p.v - start.v))
                }));
                moved.sort_by(f64::total_cmp);
                if moved
                    .get(moved.len() / 2)
                    .is_some_and(|&m| m > FAST_MOTION_PX)
                {
                    scouted = None;
                    stages.add_ms(frame, "fast frame", 0.0);
                }
                if scouted.is_none() {
                    // No pose to project at: the mature tracks are tracked
                    // like the candidates.
                    alive_idx.append(&mut *guided_idx);
                }
            }
            if let Some(pose) = scouted {
                let t_align = StageLog::start("map track");
                let camera_from_map = se3_compose(camera.camera_from_rig, se3_inverse(pose));
                let l0 = BorrowedLuma::from_frame_ref(current)?;
                let l1 = BorrowedLuma::from_frame_ref(level)?;
                for &i in &*guided_idx {
                    let t = &mut tracks[i];
                    let point = points[t.point.expect("mature")].p;
                    let patch = t.patch.as_mut().expect("mature");
                    let found = guided::project(patch, point, &camera_from_map, &calibration)
                        .and_then(|seed| {
                            guided::align(patch, seed, l0.as_borrowed(), l1.as_borrowed()).filter(
                                |a| {
                                    a.zncc >= GUIDED_MIN_ZNCC
                                        && (a.x - seed.x).hypot(a.y - seed.y) <= GUIDED_MOVE_PX
                                },
                            )
                        });
                    match found {
                        Some(a) => spares.push_obs(
                            t,
                            Obs::new(
                                frame,
                                PixelCoordinate {
                                    u: f64::from(a.x),
                                    v: f64::from(a.y),
                                },
                            ),
                        ),
                        None => {
                            t.alive = false;
                            spares.drop_patch(&mut t.patch);
                        }
                    }
                }
                stages.add(frame, "map track", t_align);
            }
            // The candidates: from the scouts' rotation over the finer levels
            // when the scouts found the pose, else from the prediction's.
            let (candidate_rotation, levels) = match rotation_to(scouted) {
                Some(r) => (Some(r), CANDIDATE_LEVELS),
                None => (rotation, 0),
            };
            lk_checked.clear();
            lk_checked.resize(alive_idx.len(), true);
            lk_pass(
                flow,
                prev,
                current,
                Some(level),
                frame,
                candidate_rotation,
                levels,
                &calibration,
                (width, height),
                &mut *tracks,
                &*alive_idx,
                &*lk_checked,
                lk,
                spares,
                stages,
                Instant::now(),
                ["LK forward", "LK backward"],
                None,
            )?;
        } else {
            // Prime the Lucas-Kanade pyramid workspace on frame 0 so frame 1
            // reuses frame 0's pyramid instead of allocating and building both.
            flow.track_chained_with_level1_into(
                SparseLucasKanadeArgs {
                    prev: current,
                    current,
                    points: &[],
                },
                Some(level),
                FrameGeneration(frame as u64),
                FrameGeneration(frame as u64),
                &mut lk.flow_out,
            )?;
        }

        let t_pose = StageLog::start("pose solve");
        // The finer stages of the pose solve (`stage-trace` only): the tag
        // solve, the pose refinements and their covariances.
        let (mut refine_ms, mut covariance_ms) = (0.0, 0.0);
        // The pose: predicted at constant velocity, or from the tags when
        // there is no prediction; then refined on everything mapped in view.
        let last_pose = previous
            .first()
            .filter(|(f, _)| frame - f <= COAST)
            .map(|(_, p)| *p);
        let mut predicted = predicted_cv;
        // A pending relocalization candidate is the prediction the next
        // frames are checked against.
        if let Some(c) = reloc_candidate.as_ref() {
            predicted = Some(c.pose);
        }
        let mapped = &mut solve.mapped;
        mapped.tags.clear();
        mapped
            .tags
            .extend(tags.iter().map(|(&id, &(reference_from_tag, _))| KnownTag {
                id,
                side,
                reference_from_tag,
                placement: None,
            }));
        let visible_count = sightings
            .iter()
            .filter(|s| tags.contains_key(&s.id))
            .count();
        // A pose prior from outside the images at or before this frame, not yet
        // used, replaces the constant-velocity prediction; its translation
        // covariance is the motion term's sigma for this frame.
        let mut motion_sigma_m = MOTION_SIGMA_M;
        if let Some(prior) = priors
            .iter()
            .filter(|p| p.t_ns > *prior_used_until && p.t_ns <= t_ns)
            .max_by_key(|p| p.t_ns)
        {
            *prior_used_until = prior.t_ns;
            predicted = Some(match camera_from_rig {
                Some(c) => se3_compose(prior.reference_from_rig, se3_inverse(c)),
                None => prior.reference_from_rig,
            });
            let variance =
                (prior.covariance[3][3] + prior.covariance[4][4] + prior.covariance[5][5]) / 3.0;
            motion_sigma_m = variance.max(0.0).sqrt().max(1e-3);
        }
        let mut source = "predicted";
        let mut initial = predicted;
        alternates.clear();
        // The multi-tag joint solve, the square-PnP solutions of ambiguous
        // tags, and the bootstrap or relocalized pose: the starts of this
        // frame's pose hypotheses, labelled by where they came from.
        let mut joint: Option<Se3Transform> = None;
        let mut bootstrap_pose: Option<Se3Transform> = None;
        let mut reloc_pose: Option<Se3Transform> = None;
        // The tags' own pose this frame when they leave no doubt: two tags
        // or more, or one that is not ambiguous.
        let mut tag_pose: Option<Se3Transform> = None;
        // A pending candidate's independent check: this frame's feature match
        // against the map (see `confirmation`).
        let mut fix: Option<(Se3Transform, f64, usize)> = None;
        // A pending tag candidate's guided match at its pose: (matches, rms px).
        let mut guided: Option<GuidedCheck> = None;
        let mut lone_ambiguity: Option<f64> = None;
        // The lone tag's weak candidate of this frame, output beside the track.
        let mut held: Option<WeakRecord> = None;
        // A frame whose tag-only pose is precise anchors the map: its drift is cleared.
        let mut anchored = false;
        // The precise tag-only pose and its covariance, when the frame is anchored.
        let mut anchor: Option<(Se3Transform, [[f64; 6]; 6])> = None;
        let t_tags = TraceClock::start();
        if visible_count > 0 {
            observations.clear();
            observations.extend(
                sightings
                    .iter()
                    .filter(|s| tags.contains_key(&s.id))
                    .map(|s| RigTagObservation {
                        camera: 0,
                        tag: TagCorners {
                            id: s.id,
                            corners: s.corners,
                        },
                    }),
            );
            if tag_solver.solve_into(
                observations,
                rig,
                &solve.mapped,
                frame as u64,
                &mut *estimate,
            ) {
                initial = Some(estimate.pose.reference_from_rig);
                joint = initial;
                // Precision, not the ambiguity label, decides a lone tag's
                // start: an imprecise converged pose reads as ambiguous.
                let dist = translation_norm(estimate.pose.reference_from_rig.translation);
                let precise =
                    implied_position_sigma(&estimate.pose.covariance, dist) <= PRECISE_SIGMA_M;
                anchored |= precise;
                if precise {
                    anchor = Some((estimate.pose.reference_from_rig, estimate.pose.covariance));
                }
                if visible_count == 1 {
                    lone_ambiguity = Some(if precise { estimate.ambiguity } else { 1.0 });
                }
                if estimate.inlier_tags >= 2 || (estimate.ambiguity < 0.25 && precise) {
                    tag_pose = Some(estimate.pose.reference_from_rig);
                }
                // One tag seen nearly head-on fits two poses about equally:
                // both become starting guesses, and the motion so far
                // breaks the tie (below).
                if visible_count == 1
                    && (estimate.ambiguity > 0.25 || !precise)
                    && let Some(s) = sightings.iter().find(|s| tags.contains_key(&s.id))
                    && let Some(&(reference_from_tag, _)) = tags.get(&s.id)
                    && let Some(sol) = solve_square_pnp(&s.corners, side, &calibration, refine)
                {
                    let to_reference = |c: eidos_calibration::PoseCandidate| {
                        se3_compose(reference_from_tag, se3_inverse(c.camera_from_object))
                    };
                    alternates.push(("tag_a", to_reference(sol.best)));
                    if let Some(alt) = sol.alternative {
                        alternates.push(("tag_b", to_reference(alt)));
                    }
                }
                if predicted.is_none() {
                    source = "tags (relocalized)";
                }
            }
        }
        if tags.is_empty() {
            // Bootstrap: the first clear tag is the reference frame.
            if let Some(s) = sightings
                .iter()
                .filter(|s| side_px(&s.corners) >= 30.0)
                .max_by(|a, b| side_px(&a.corners).total_cmp(&side_px(&b.corners)))
                && let Some(sol) = solve_square_pnp(&s.corners, side, &calibration, refine)
                && sol.ambiguity < 0.5
                && {
                    let options = PoseCovarianceOptions {
                        point_sigma_m: 0.0,
                        // The start's check is the tag's own geometry: before a
                        // self-calibration fit its generic 40 px sigma would reject
                        // every start (measured: zero posed frames on all runs).
                        intrinsics: Some(IntrinsicsSigma::known()),
                        ..PoseCovarianceOptions::default()
                    };
                    let object = square_object_corners(side);
                    let dist = translation_norm(sol.best.camera_from_object.translation);
                    refine_pose_covariance_with(
                        &object,
                        &s.corners,
                        &calibration,
                        sol.best.camera_from_object,
                        refine.loss,
                        &options,
                    )
                    .is_some_and(|c| implied_position_sigma(&c.covariance, dist) <= PRECISE_SIGMA_M)
                }
            {
                tags.insert(s.id, (se3_identity(), frame));
                tag_cov.insert(s.id, [[0.0; 6]; 6]);
                tag_refined.insert(s.id);
                dirty_tags.push(s.id);
                *reference_tag = s.id;
                initial = Some(se3_inverse(sol.best.camera_from_object));
                bootstrap_pose = initial;
                source = "bootstrap";
                boot_chains.clear();
            } else {
                // Too far for the precise start: a tag starts the map once one
                // of its square-PnP branches has held still for `BOOT_WINDOW_NS`,
                // with the other tags in view holding still relative to it. Every
                // tag in view is a candidate reference, and both branches of each
                // are followed, since an ambiguous tag's branch flips between
                // frames. A chain that breaks is dropped, so a pose that flips is
                // never the start.
                let mut candidates: Vec<&Sighting> = sightings
                    .iter()
                    .filter(|s| side_px(&s.corners) >= BOOT_MIN_PX)
                    .collect();
                candidates.sort_by(|a, b| side_px(&b.corners).total_cmp(&side_px(&a.corners)));
                let options = PoseCovarianceOptions {
                    point_sigma_m: 0.0,
                    intrinsics: Some(IntrinsicsSigma::known()),
                    ..PoseCovarianceOptions::default()
                };
                let others_camera: Vec<(u32, Se3Transform)> = candidates
                    .iter()
                    .filter_map(|o| {
                        let sj = solve_square_pnp(&o.corners, side, &calibration, refine)?;
                        Some((o.id, sj.best.camera_from_object))
                    })
                    .collect();
                let mut branch_samples: Vec<BootSample> = Vec::new();
                for s in &candidates {
                    let Some(sol) = solve_square_pnp(&s.corners, side, &calibration, refine) else {
                        continue;
                    };
                    let object = square_object_corners(side);
                    let branches = std::iter::once((true, Some(sol.best)))
                        .chain(std::iter::once((false, sol.alternative)));
                    for (best, candidate) in branches {
                        let Some(candidate) = candidate else { continue };
                        let camera_from_ref = candidate.camera_from_object;
                        let dist = translation_norm(camera_from_ref.translation);
                        let sigma = refine_pose_covariance_with(
                            &object,
                            &s.corners,
                            &calibration,
                            camera_from_ref,
                            refine.loss,
                            &options,
                        )
                        .map(|c| implied_position_sigma(&c.covariance, dist));
                        if sigma.is_none_or(|sg| sg > BOOT_SIGMA_M) {
                            continue;
                        }
                        let others = others_camera
                            .iter()
                            .filter(|(id, _)| *id != s.id)
                            .map(|(id, cam_from_j)| {
                                (*id, se3_compose(se3_inverse(camera_from_ref), *cam_from_j))
                            })
                            .collect();
                        branch_samples.push(BootSample {
                            t_ns,
                            id: s.id,
                            best,
                            camera_from_ref,
                            others,
                        });
                    }
                }
                // Chains: each sample extends a chain of its tag that it
                // continues, else starts one. A chain that no sample continues
                // breaks.
                let mut pending: Vec<Option<BootSample>> =
                    branch_samples.into_iter().map(Some).collect();
                let mut next: Vec<Vec<BootSample>> = Vec::new();
                for mut chain in std::mem::take(boot_chains) {
                    let Some(last) = chain.last() else { continue };
                    let k = pending.iter().position(|c| {
                        c.as_ref().is_some_and(|c| {
                            c.id == last.id
                                && c.t_ns > last.t_ns
                                && c.t_ns - last.t_ns <= BOOT_GAP_NS
                                && boot_step_holds(last, c)
                        })
                    });
                    if let Some(k) = k
                        && let Some(sample) = pending[k].take()
                    {
                        chain.push(sample);
                        next.push(chain);
                    }
                }
                next.extend(pending.into_iter().flatten().map(|c| vec![c]));
                // A chain that spans the window starts the map, unless another
                // chain of the same tag still holds with its tag at a different
                // tilt: a tag too small to tell its branches apart is not a start
                // (a 30 degree tilt error moves a camera 3.5 m away by about a
                // metre). The solver's own branch wins a tie.
                let spanning: Vec<&Vec<BootSample>> = next
                    .iter()
                    .filter(|c| {
                        c.last()
                            .is_some_and(|l| l.t_ns - c[0].t_ns >= BOOT_WINDOW_NS)
                    })
                    .collect();
                let split = |chain: &Vec<BootSample>| {
                    let last = chain.last().expect("a spanning chain has a sample");
                    spanning.iter().any(|other| {
                        let b = other.last().expect("a spanning chain has a sample");
                        b.id == last.id
                            && rotation_angle(&last.camera_from_ref, &b.camera_from_ref)
                                > BOOT_BRANCH_RAD
                    })
                };
                let started = spanning
                    .iter()
                    .filter(|c| !split(c))
                    .max_by_key(|c| c.last().is_some_and(|l| l.best))
                    .copied();
                if let Some(chain) = started {
                    let last = chain.last().expect("a started chain has a sample");
                    let (id, camera_from_ref) = (last.id, last.camera_from_ref);
                    tags.insert(id, (se3_identity(), frame));
                    tag_cov.insert(id, [[0.0; 6]; 6]);
                    tag_refined.insert(id);
                    dirty_tags.push(id);
                    *reference_tag = id;
                    initial = Some(se3_inverse(camera_from_ref));
                    bootstrap_pose = initial;
                    source = "bootstrap (window)";
                    next.clear();
                }
                *boot_chains = next;
            }
        }
        stages.trace(frame, "pose tags", t_tags.ms());
        let pending = reloc_candidate.is_some();
        // A pending tag candidate is checked by guided matching at its pose; the
        // global match is for the other candidates and for the search itself.
        let tag_pending = reloc_candidate.as_ref().is_some_and(|c| c.tag_based);
        if tag_pending && map_desc.len() >= RELOC_MIN_MAP_POINTS {
            let t_guided = StageLog::start("relocalize");
            good.detect_frame(current, &mut *detected)?;
            *detected_frame = Some(frame);
            reloc_corners.clone_from(&*detected);
            brief.compute(
                BorrowedLuma::from_frame_ref(current)?,
                &mut *reloc_corners,
                &mut *reloc_desc,
            )?;
            if let Some(c) = reloc_candidate.as_ref() {
                let (n, rms, pairs) = guided_fix(
                    c.pose,
                    reloc_corners,
                    reloc_desc,
                    map_desc,
                    desc_point,
                    points,
                    calibration,
                    (width, height),
                );
                // One refinement on the matches: a PnP over them, kept if it agrees
                // with the candidate.
                let refined = (n >= GUIDED_MIN_INLIERS && pairs.len() >= 6)
                    .then(|| {
                        let (object, image): (Vec<_>, Vec<_>) = pairs.into_iter().unzip();
                        solve_pnp_ransac(
                            &object,
                            &image,
                            &calibration,
                            PnpRansacConfig {
                                threshold_px: 6.0,
                                max_iterations: 400,
                                ..PnpRansacConfig::default()
                            },
                        )
                        .ok()
                    })
                    .flatten()
                    .map(|f| (se3_inverse(f.camera_from_object), f.rms_px))
                    .filter(|(p, _)| pose_distance(p, &c.pose) <= RELOC_AGREE_M);
                guided = Some((n, rms, refined));
            }
            stages.add(frame, "relocalize", t_guided);
        }
        if (initial.is_none() || pending)
            && !tag_pending
            && map_desc.len() >= RELOC_MIN_MAP_POINTS
            && (pending || t_ns >= *reloc_due_ns)
        {
            let t_reloc = StageLog::start("relocalize");
            good.detect_frame(current, &mut *detected)?;
            *detected_frame = Some(frame);
            reloc_corners.clone_from(&*detected);
            reloc_corners.truncate(reloc_queries);
            brief.compute(
                BorrowedLuma::from_frame_ref(current)?,
                &mut *reloc_corners,
                &mut *reloc_desc,
            )?;
            if !reloc_desc.is_empty() {
                matcher.knn_match_hamming(&*reloc_desc, &*map_desc, 2, &mut *knn)?;
                ratio_test(&*knn, 0.8, &mut *good_matches);
                let (mut object, mut image, mut owner) = (Vec::new(), Vec::new(), Vec::new());
                for m in &*good_matches {
                    let point = desc_point[m.train_index as usize];
                    if !points[point].valid {
                        continue;
                    }
                    let kp = reloc_corners[m.query_index as usize];
                    object.push(points[point].p);
                    image.push(PixelCoordinate {
                        u: f64::from(kp.x),
                        v: f64::from(kp.y),
                    });
                    owner.push(point);
                }
                if object.len() >= 10
                    && let Ok(found) = solve_pnp_ransac(
                        &object,
                        &image,
                        &calibration,
                        PnpRansacConfig {
                            threshold_px: 6.0,
                            max_iterations: 400,
                            ..PnpRansacConfig::default()
                        },
                    )
                    && found.inliers.len() >= RELOC_MIN_INLIERS
                    && found.rms_px < 3.5
                {
                    if pending {
                        // A pending candidate is checked against a fresh match
                        // of this frame, not against its own tracks.
                        fix = Some((
                            se3_inverse(found.camera_from_object),
                            found.rms_px,
                            found.inliers.len(),
                        ));
                    } else {
                        initial = Some(se3_inverse(found.camera_from_object));
                        reloc_pose = initial;
                        source = "features (relocalized)";
                        *relocalized += 1;
                        // The inliers become tracks of their points again.
                        for &i in &found.inliers {
                            tracks.push(Track {
                                candidate: true,
                                ..spares.track(frame, image[i], Some(owner[i]))
                            });
                        }
                    }
                }
            }
            stages.add(frame, "relocalize", t_reloc);
            if initial.is_none() && !pending {
                // A failed attempt waits twice as long as the one before it.
                *reloc_gap_ns = (*reloc_gap_ns * 2).clamp(RELOC_GAP_MIN_NS, RELOC_GAP_MAX_NS);
                *reloc_due_ns = t_ns + *reloc_gap_ns;
            }
        }
        if initial.is_some() {
            *reloc_gap_ns = 0;
            *reloc_due_ns = 0;
        }
        // Tags back after a stretch without them close a loop, before this
        // frame's pose is solved: the
        // keyframes since the last tag view are corrected (Sim(3), scale
        // free) so the chain ends at the tags' pose, and the poses, points
        // and tags made on the way move with their keyframes.
        // The tags' pose for the loop: an unambiguous one, else the
        // candidate of an ambiguous single tag nearest the prediction.
        let t_loop = StageLog::start("loop correction");
        let closing = tag_pose.or_else(|| {
            let prediction = predicted?;
            alternates.iter().map(|a| a.1).min_by(|a, b| {
                pose_distance(a, &prediction).total_cmp(&pose_distance(b, &prediction))
            })
        });
        if let (Some(tag_pose), Some(last), Some(reached)) = (closing, *last_tag_frame, predicted)
            && visible_count > 0
            && frame - last > LOOP_GAP
            && let Some(&anchor) = poses.get(&last)
        {
            let mut nodes = vec![last];
            nodes.extend(
                keyframes
                    .iter()
                    .copied()
                    .filter(|&k| k > last && k < frame && poses.contains_key(&k)),
            );
            nodes.push(frame);
            // The closing frame enters the chain where the motion put it,
            // before the tags pull it anywhere.
            let mut old: Vec<Se3Transform> =
                nodes[..nodes.len() - 1].iter().map(|f| poses[f]).collect();
            old.push(reached);
            let miss = pose_distance(&reached, &tag_pose);
            if nodes.len() >= 3 && miss > 0.03 {
                // Each step of the chain is held by its measured motion,
                // looser over longer gaps. Where the pose snapped (a
                // re-acquisition, not motion), the step is the motion the
                // camera was making: the snap is the drift showing, and it
                // is spread back over the stretch it built up in.
                let mut graph = Sim3PoseGraph::new();
                let mut choice = None;
                for p in &old {
                    graph.add_node(sim3_from_se3(*p));
                }
                let mut ok = graph.set_fixed(Sim3NodeId(0), true).is_ok();
                let mut previous_step: Option<Se3Transform> = None;
                for k in 0..old.len() - 1 {
                    let measured = se3_compose(se3_inverse(old[k]), old[k + 1]);
                    let gap = (nodes[k + 1] - nodes[k]).max(1) as f64;
                    let t = measured.translation;
                    let moved = (t.x * t.x + t.y * t.y + t.z * t.z).sqrt();
                    let snap = moved > 0.1 + 0.05 * gap;
                    let step = if snap {
                        previous_step.unwrap_or_else(se3_identity)
                    } else {
                        measured
                    };
                    if !snap {
                        previous_step = Some(measured);
                    }
                    let f = if snap { 3.0 } else { 1.0 } * (gap / 5.0).max(1.0).sqrt();
                    ok &= graph
                        .add_constraint(
                            Sim3NodeId(k),
                            Sim3NodeId(k + 1),
                            Sim3Constraint::isotropic(
                                sim3_from_se3(step),
                                0.01 * f,
                                0.005 * f,
                                0.01 * f,
                            ),
                            RobustLoss::L2,
                        )
                        .is_ok();
                }
                // The closing edge may be wrong (an ambiguous tag view): a
                // mixture of its own Gaussian and a broad null, chosen by
                // max-mixture so a wrong edge stops pulling the chain.
                ok &= graph
                    .add_mixture_constraint(
                        Sim3NodeId(0),
                        Sim3NodeId(old.len() - 1),
                        Sim3Constraint::isotropic(
                            sim3_from_se3(se3_compose(se3_inverse(anchor), tag_pose)),
                            0.02,
                            0.01,
                            0.05,
                        ),
                        RobustLoss::L2,
                        1e-4,
                        0.5,
                    )
                    .is_ok();
                if ok {
                    choice = graph
                        .optimize_max_mixture(&Sim3Config::default(), 10)
                        .first()
                        .copied();
                }
                let fix = ok.then(|| LoopFix {
                    poses: graph
                        .nodes()
                        .iter()
                        .map(|n| Se3Transform {
                            rotation: n.rotation,
                            translation: n.translation,
                        })
                        .collect(),
                    scales: graph.nodes().iter().map(|n| n.scale).collect(),
                });
                // A correction that did not converge to finite poses is dropped.
                let finite = |p: &Se3Transform| {
                    let t = p.translation;
                    t.x.is_finite() && t.y.is_finite() && t.z.is_finite()
                };
                let fix = fix.filter(|f| {
                    f.poses.iter().all(finite) && f.scales.iter().all(|s| s.is_finite() && *s > 0.0)
                });
                // The loop is closed once, whether or not this frame then solves.
                *last_tag_frame = Some(frame);
                if let Some(c) = choice {
                    loop_edges.push((last, frame, c.accepted, c.probability));
                }
                if let Some(fix) = fix {
                    // The loop correction moves the window's poses: a window
                    // adjustment in flight is dropped (the next keyframe starts one).
                    jobs.retain(|j| {
                        !matches!(
                            j,
                            MapJob::WindowBuild { .. }
                                | MapJob::WindowSolve { .. }
                                | MapJob::WindowApply { .. }
                                | MapJob::TagMapStep { .. }
                        )
                    });
                    map_rig_views.abort_solve();
                    *ba_left = 0;
                    *ba_built = false;
                    *ba_begun = false;
                    *ba_ms_run = 0.0;
                    // The keyframe each frame hangs from.
                    let node_of = |f: usize| nodes.iter().rposition(|&n| n <= f).unwrap_or(0);
                    let moved = |k: usize, world: Point3| -> Point3 {
                        let local = apply(&se3_inverse(old[k]), world);
                        let s = fix.scales[k];
                        apply(
                            &fix.poses[k],
                            Point3 {
                                x: s * local.x,
                                y: s * local.y,
                                z: s * local.z,
                            },
                        )
                    };
                    delta.loop_corrections.push(LoopCorrection {
                        from: last,
                        to: frame,
                        miss_m: miss,
                        // The chain's ends and its map keyframes: the
                        // window's temporary keyframes are never announced
                        // (the stream below still corrects every frame).
                        moved: announced_chain(&nodes, keyframe_temp)
                            .map(|k| KeyframeMove {
                                frame: nodes[k],
                                from: old[k],
                                to: fix.poses[k],
                                scale: fix.scales[k],
                            })
                            .collect(),
                    });
                    dirty_poses.extend(last..=frame);
                    // The stream's corrections: one similarity per keyframe
                    // span, the move the poses below make (a pose at `p`
                    // goes to `fix_k (s_k (old_k^-1 p))`).
                    for k in 0..nodes.len() {
                        let to = nodes.get(k + 1).map_or(frame, |&n| n - 1);
                        let moved = loop_segment_move(&old[k], &fix.poses[k], fix.scales[k]);
                        stream_correction(
                            stream,
                            revision,
                            reference_from_map,
                            (nodes[k], to),
                            moved,
                        );
                    }
                    for (f, p) in poses.range_mut(last..=frame) {
                        let k = node_of(f);
                        let relative = se3_compose(se3_inverse(old[k]), *p);
                        let s = fix.scales[k];
                        let t = relative.translation;
                        *p = se3_compose(
                            fix.poses[k],
                            Se3Transform {
                                rotation: relative.rotation,
                                translation: Translation3 {
                                    x: s * t.x,
                                    y: s * t.y,
                                    z: s * t.z,
                                },
                            },
                        );
                    }
                    for (idx, point) in points
                        .iter_mut()
                        .enumerate()
                        .filter(|(_, p)| p.created > last && p.created <= frame)
                    {
                        point.p = moved(node_of(point.created), point.p);
                        dirty_points.push(idx);
                    }
                    for (&tid, (tag, placed)) in tags.iter_mut() {
                        if *placed > last && *placed <= frame {
                            dirty_tags.push(tid);
                            let k = node_of(*placed);
                            let relative = se3_compose(se3_inverse(old[k]), *tag);
                            let s = fix.scales[k];
                            let t = relative.translation;
                            *tag = se3_compose(
                                fix.poses[k],
                                Se3Transform {
                                    rotation: relative.rotation,
                                    translation: Translation3 {
                                        x: s * t.x,
                                        y: s * t.y,
                                        z: s * t.z,
                                    },
                                },
                            );
                        }
                    }
                    loop_closures.push((last, frame, miss));
                    // The motion's guess for this frame moves with the loop.
                    predicted = fix.poses.last().copied();
                }
            }
        }
        stages.add(frame, "loop correction", t_loop);
        // The motion prediction of this frame, for a coasting output: the
        // constant-velocity (or prior) start, moved with a loop correction.
        // A pending relocalization candidate's pose is a check, not a
        // prediction, and is not kept.
        *prediction = (!pending)
            .then_some(predicted)
            .flatten()
            .map(|p| (frame, p));
        let mut solved = None;
        // Whether the solved pose rests on mapped tags' corners (`solved`'s
        // point count says whether it rests on map points).
        let mut solved_tags = false;
        let mut why: (&'static str, f64, usize) = ("no starting pose", 0.0, 0);
        let mut frame_cov: Option<[[f64; 6]; 6]> = None;
        // The committed pose's hypotheses for the viewer, and the alternate
        // that took over this frame, if any.
        let SolveScratch {
            object,
            image,
            weight,
            owners,
            starts,
            tried,
            cands,
            keeps,
            carried,
            leads,
            hyps: frame_hyps,
            why: frame_why,
            tag_ids,
            tags_in_view,
            r2s,
            radii,
            kept_object,
            kept_image,
            covariance_scratch,
            tag_object,
            tag_image,
            tag_weight,
            tag_dropped,
            ..
        } = &mut *solve;
        frame_hyps.clear();
        frame_why.clear();
        let mut frame_chosen = 0usize;
        if let Some(initial) = initial {
            // Correspondences: mapped tag corners and tracked points.
            object.clear();
            image.clear();
            owners.clear();
            weight.clear();
            let mapped_in_view = sightings
                .iter()
                .filter(|s| tags.contains_key(&s.id))
                .count();
            let has_feature_points = tracks.iter().any(|t| {
                t.alive
                    && t.point.is_some()
                    && t.obs.last().map(|o| o.frame as usize) == Some(frame)
            });
            for s in &sightings {
                if let Some((reference_from_tag, _)) = tags.get(&s.id) {
                    let w = if !tag_refined.contains(&s.id) {
                        WEAK_POINT_WEIGHT
                    } else if mapped_in_view >= 2 && has_feature_points {
                        let sigma = tag_corner_sigma(tag_excess, s.id);
                        (1.0 / (sigma * sigma)).clamp(WEAK_POINT_WEIGHT, 4.0)
                    } else {
                        // A lone tag has planar tilt ambiguity (never upweight above
                        // features), and tag-only frames keep unit LM conditioning.
                        1.0
                    };
                    for (corner, pixel) in square_object_corners(side).iter().zip(&s.corners) {
                        object.push(apply(reference_from_tag, *corner));
                        image.push(*pixel);
                        owners.push(None);
                        weight.push(w);
                    }
                }
            }
            let tag_points = object.len();
            for (i, t) in tracks.iter().enumerate() {
                if !t.alive || t.obs.last().map(|o| o.frame as usize) != Some(frame) {
                    continue;
                }
                if let Some(p) = t.point {
                    object.push(points[p].p);
                    image.push(t.obs.last().expect("observed").px());
                    owners.push(Some(i));
                    weight.push(if points[p].confident {
                        1.0
                    } else {
                        WEAK_POINT_WEIGHT
                    });
                }
            }
            why = ("too few correspondences", 0.0, object.len());
            // Enough to solve: one tag's four corners, or six points.
            let enough = |n: usize, tag_points: usize| n >= 6 || (tag_points >= 4 && n >= 4);
            if enough(object.len(), tag_points) {
                // From each starting guess (the tags' or the predicted pose,
                // and the last pose), refine on everything, keep what lies
                // within 12 px, refine, keep what lies within 4 px, refine.
                // Tag corners are always kept. The guess that keeps the most
                // points (then the smaller error) wins; only its rejects lose
                // their 3D point. The other guesses are kept as alternates.
                let problem = PoseProblem {
                    object,
                    image,
                    weight,
                    tag_points,
                    camera,
                    calibration: &calibration,
                    refine,
                    area_px: (width * height) as f64,
                    intrinsics,
                };
                // The most points kept wins; then the error plus 5 px per
                // metre away from the prediction, which decides between the
                // near-equal fits of an ambiguous view.
                let score = |pose: &Se3Transform, rms_px: f64, keep: &[bool]| {
                    let motion = predicted.map_or(0.0, |p| 5.0 * pose_distance(pose, &p));
                    (keep.iter().filter(|&&x| x).count(), -(rms_px + motion))
                };
                let initial_label = if reloc_pose.is_some() {
                    "reloc"
                } else if bootstrap_pose.is_some() {
                    "tag_a"
                } else if joint.is_some() {
                    "joint"
                } else {
                    "prediction"
                };
                starts.clear();
                starts.extend(
                    [
                        Some((initial_label, initial)),
                        last_pose.map(|p| ("last", p)),
                        predicted.map(|p| ("prediction", p)),
                    ]
                    .into_iter()
                    .flatten()
                    .chain(alternates.iter().copied()),
                );
                for c in cands.drain(..) {
                    keeps.push(c.keep);
                }
                let mut best_index: Option<usize> = None;
                tried.clear();
                for &(label, start) in &*starts {
                    // A start equal to an earlier one refines to the same
                    // pose, which the earlier one already offers.
                    if tried.contains(&start) {
                        continue;
                    }
                    // When an earlier start already converged cleanly on a strong
                    // correspondence set inside the same local LM basin, re-refining
                    // another nearby seed (`last` / `prediction`) reaches the same
                    // minimum.
                    if let Some(bi) = best_index {
                        let best = &cands[bi];
                        let best_kept = best.keep.iter().filter(|&&k| k).count();
                        if best.rms_px < 2.0
                            && best_kept >= 20
                            && best_kept * 4 >= object.len() * 3
                            && (pose_distance(&start, &best.pose) < 0.05
                                || (matches!(label, "last" | "prediction")
                                    && best.rms_px < 1.5
                                    && best_kept >= 25
                                    && pose_distance(&start, &best.pose) < 0.15
                                    && rotation_angle(&start, &best.pose) < 0.2))
                        {
                            continue;
                        }
                    }
                    tried.push(start);
                    let mut keep = keeps.pop().unwrap_or_default();
                    let t_refine = TraceClock::start();
                    let refined = refine_start(&problem, start, &mut *gate, &mut keep);
                    refine_ms += t_refine.ms();
                    let Some((pose, rms_px)) = refined else {
                        keeps.push(keep);
                        continue;
                    };
                    // Only acceptable fits compete: a closer pose that fits
                    // badly must not beat a good fit.
                    if rms_px < 4.0
                        && best_index.is_none_or(|b: usize| {
                            score(&pose, rms_px, &keep)
                                > score(&cands[b].pose, cands[b].rms_px, &cands[b].keep)
                        })
                    {
                        best_index = Some(cands.len());
                    }
                    // The log-likelihood is scored below, once the frame's
                    // model is known.
                    cands.push(FrameCand {
                        label,
                        pose,
                        rms_px,
                        keep,
                        loglik: 0.0,
                        parts: [0.0; 3],
                    });
                }
                // Tags in view and no acceptable fit, or a fit that misses the
                // tags' corners by over [`TAG_MISFIT_PX`]: the points mapped
                // since the tags were last seen have drifted off them (a
                // feature-only stretch), and the fit follows those points (or
                // no start fits both). The tags win: the pose is refined on the
                // tag corners alone, from the tags' own pose, and only the
                // points that agree with it are kept; the rest lose their 3D
                // point below and are mapped again from tag-held poses. A tag
                // that disagrees with the others (placed from one short look,
                // not yet refined by the tag map) is left out, worst first,
                // while more than one remains. An acceptable fit is replaced
                // only by two or more tags that agree within the misfit bound.
                // Only trusted tags ([`TRUSTED_TAG_SIGMA_M`]) take part: the
                // others start out left out, and an acceptable fit is only
                // checked against two or more trusted tags.
                tag_dropped.clear();
                tag_dropped.extend(
                    sightings
                        .iter()
                        .filter(|s| tags.contains_key(&s.id))
                        .map(|s| !tag_trusted(tag_cov, s.id)),
                );
                let trusted_tags = tag_dropped.iter().filter(|d| !**d).count();
                let tag_misfit = match best_index {
                    Some(b) if trusted_tags >= 2 => {
                        let camera_from_reference = se3_inverse(cands[b].pose);
                        (0..tag_points)
                            .filter(|n| !tag_dropped[n / 4])
                            .map(|n| {
                                problem
                                    .camera
                                    .project(apply(&camera_from_reference, problem.object[n]))
                                    .map_or(f64::INFINITY, |px| {
                                        (px.u - problem.image[n].u).hypot(px.v - problem.image[n].v)
                                    })
                            })
                            .fold(0.0, f64::max)
                    }
                    _ => 0.0,
                };
                if (best_index.is_none() || tag_misfit > TAG_MISFIT_PX)
                    && tag_points >= 4
                    && let Some(start) = tag_pose
                {
                    let replacing = best_index.is_some();
                    let n_tags = tag_points / 4;
                    debug_assert_eq!(tag_dropped.len(), n_tags);
                    let mut keep = keeps.pop().unwrap_or_default();
                    let mut accepted = None;
                    let any_trusted = tag_dropped.iter().any(|d| !d);
                    for _ in 0..n_tags * usize::from(any_trusted) {
                        tag_object.clear();
                        tag_image.clear();
                        tag_weight.clear();
                        for n in (0..tag_points).filter(|n| !tag_dropped[n / 4]) {
                            tag_object.push(problem.object[n]);
                            tag_image.push(problem.image[n]);
                            tag_weight.push(problem.weight[n]);
                        }
                        let tags_only = PoseProblem {
                            object: tag_object,
                            image: tag_image,
                            weight: tag_weight,
                            tag_points: tag_object.len(),
                            camera: problem.camera,
                            calibration: problem.calibration,
                            refine: problem.refine,
                            area_px: problem.area_px,
                            intrinsics: problem.intrinsics,
                        };
                        let Some((pose, rms_px)) =
                            refine_start(&tags_only, start, &mut *gate, &mut keep)
                        else {
                            break;
                        };
                        let camera_from_reference = se3_inverse(pose);
                        let misses = |k: usize| {
                            (4 * k..4 * k + 4)
                                .map(|n| {
                                    problem
                                        .camera
                                        .project(apply(&camera_from_reference, problem.object[n]))
                                        .map_or(f64::INFINITY, |px| {
                                            (px.u - problem.image[n].u)
                                                .hypot(px.v - problem.image[n].v)
                                        })
                                })
                                .fold(0.0, f64::max)
                        };
                        let kept_tags = tag_dropped.iter().filter(|d| !**d).count();
                        let agree = (0..n_tags)
                            .filter(|&k| !tag_dropped[k])
                            .all(|k| misses(k) <= TAG_MISFIT_PX);
                        if rms_px < 4.0 && (!replacing || (kept_tags >= 2 && agree)) {
                            accepted = Some((pose, rms_px));
                            break;
                        }
                        let worst = (0..n_tags)
                            .filter(|&k| !tag_dropped[k])
                            .map(|k| (k, misses(k)))
                            .max_by(|a, b| a.1.total_cmp(&b.1));
                        match worst {
                            Some((k, _)) if kept_tags > 1 => {
                                tag_dropped[k] = true;
                            }
                            _ => break,
                        }
                    }
                    if let Some((tags_pose, tags_rms)) = accepted {
                        // The points that agree with the tags' pose join them:
                        // refined on the agreeing tags and those points, twice,
                        // while the fit stays acceptable and on the tags.
                        let inlier_sq = INLIER_PX * INLIER_PX;
                        let agreeing = |pose: &Se3Transform, keep: &mut Vec<bool>| {
                            let camera_from_reference = se3_inverse(*pose);
                            keep.clear();
                            keep.resize(problem.object.len(), false);
                            for n in 0..problem.object.len() {
                                keep[n] = if n < tag_points {
                                    !tag_dropped[n / 4]
                                } else {
                                    problem
                                        .camera
                                        .project(apply(&camera_from_reference, problem.object[n]))
                                        .is_some_and(|px| {
                                            let (du, dv) = (
                                                px.u - problem.image[n].u,
                                                px.v - problem.image[n].v,
                                            );
                                            du * du + dv * dv < inlier_sq
                                        })
                                };
                            }
                        };
                        let on_tags = |pose: &Se3Transform| {
                            let camera_from_reference = se3_inverse(*pose);
                            (0..tag_points).filter(|n| !tag_dropped[n / 4]).all(|n| {
                                problem
                                    .camera
                                    .project(apply(&camera_from_reference, problem.object[n]))
                                    .is_some_and(|px| {
                                        (px.u - problem.image[n].u).hypot(px.v - problem.image[n].v)
                                            <= TAG_MISFIT_PX
                                    })
                            })
                        };
                        let (mut pose, mut rms_px) = (tags_pose, tags_rms);
                        for _ in 0..2 {
                            agreeing(&pose, &mut gate.keep);
                            if gate.keep[tag_points..].iter().all(|k| !k) {
                                break;
                            }
                            gate.subset(&problem);
                            match refine_pose_lm_weighted(
                                &gate.object,
                                &gate.image,
                                problem.calibration,
                                se3_inverse(pose),
                                problem.refine,
                                &gate.weight,
                            ) {
                                Some(r) if r.rms_px < 4.0 => {
                                    let joint = se3_inverse(r.camera_from_object);
                                    if !on_tags(&joint) {
                                        break;
                                    }
                                    (pose, rms_px) = (joint, r.rms_px);
                                }
                                _ => break,
                            }
                        }
                        agreeing(&pose, &mut keep);
                        best_index = Some(cands.len());
                        cands.push(FrameCand {
                            label: "tags",
                            pose,
                            rms_px,
                            keep,
                            loglik: 0.0,
                            parts: [0.0; 3],
                        });
                    } else {
                        keeps.push(keep);
                    }
                }
                // The frame's model comes from the committed pose's residuals.
                let model = best_index.map_or(FrameModel::default(), |b| {
                    frame_model(&problem, &cands[b].pose, (&mut *r2s, &mut *radii))
                });
                for c in cands.iter_mut() {
                    (c.loglik, c.parts) =
                        candidate_loglik(&problem, &model, predicted, &c.pose, motion_sigma_m);
                }
                why = (
                    "error too large",
                    best_index.map_or(f64::INFINITY, |b| cands[b].rms_px),
                    object.len(),
                );
                if let Some(bi) = best_index {
                    let (mut pose, rms, keep) = (cands[bi].pose, cands[bi].rms_px, &cands[bi].keep);
                    for (n, owner) in owners.iter().enumerate() {
                        if !keep[n]
                            && let Some(track) = owner
                        {
                            tracks[*track].point = None;
                        }
                    }
                    let used_points = owners
                        .iter()
                        .zip(keep)
                        .filter(|(o, k)| o.is_some() && **k)
                        .count();
                    let t_cov = TraceClock::start();
                    let solution = solution_of(
                        &problem,
                        pose,
                        rms,
                        keep,
                        (
                            &mut *kept_object,
                            &mut *kept_image,
                            &mut *covariance_scratch,
                        ),
                    );
                    covariance_ms += t_cov.ms();
                    // One mapped tag and few points since a relocalization: the
                    // pose is fused with the last live pose (see `fuse_prediction`).
                    let kept_points = (tag_points..keep.len()).filter(|&n| keep[n]).count();
                    if tag_points != 4 || kept_points >= FUSE_POINTS {
                        *reloc_tag_only = false;
                    }
                    if *reloc_tag_only
                        && tag_points == 4
                        && kept_points < FUSE_POINTS
                        && predicted.is_some()
                        && reloc_candidate.is_none()
                        && reloc_pose.is_none()
                        && bootstrap_pose.is_none()
                        && let (Some(cov), Some(&(last, last_live))) =
                            (solution.covariance, previous.first())
                        && frame - last <= 3
                        && let Some(fused) = fuse_prediction(&pose, &cov, &last_live, frame - last)
                    {
                        pose = fused;
                    }
                    // The map's drift is part of the pose's covariance. With
                    // tags in view, a pose whose drift-inclusive camera sigma
                    // exceeds MAIN_SIGMA_M is not the track: it goes to weak.
                    let drifted = solution.covariance.map(|c| with_drift(&c, map_drift));
                    // On an anchored frame the joint pose must agree with the
                    // precise tag-only pose; a gap beyond both covariances is
                    // added to the joint covariance, so the frame reports it.
                    let drifted = drifted.map(|mut c| {
                        if let Some((tag_pose, tag_cov)) = anchor {
                            // The tag-only pose is independent evidence: the gap is
                            // tested against the joint covariance alone.
                            let zero = [[0.0; 6]; 6];
                            let gap = [
                                pose.translation.x - tag_pose.translation.x,
                                pose.translation.y - tag_pose.translation.y,
                                pose.translation.z - tag_pose.translation.z,
                            ];
                            if let Some(d2) = position_mahalanobis_sq(&pose, &tag_pose, &c, &zero)
                                && d2 > DRIFT_MAHALANOBIS * DRIFT_MAHALANOBIS
                            {
                                // The gap squared, less what the tag-only covariance
                                // already explains per axis, clamped at zero.
                                for i in 0..3 {
                                    c[3 + i][3 + i] +=
                                        (gap[i] * gap[i] - tag_cov[3 + i][3 + i]).max(0.0);
                                }
                            }
                        }
                        c
                    });
                    tag_ids.clear();
                    tag_ids.extend(
                        sightings
                            .iter()
                            .filter(|s| tags.contains_key(&s.id))
                            .map(|s| s.id),
                    );
                    frame_cov = drifted;
                    let imprecise = match (drifted, tag_ids.first()) {
                        (Some(c), Some(id)) if tag_points >= 4 => {
                            tags.get(id).is_some_and(|(reference_from_tag, _)| {
                                let dist =
                                    distance(pose.translation, reference_from_tag.translation);
                                implied_position_sigma(&c, dist) > MAIN_SIGMA_M
                            })
                        }
                        _ => false,
                    };
                    // Evidence, not the walk alone: an imprecise frame leaves the
                    // track only when the tag-only pose disagrees with the joint one.
                    let tag_only = match (tag_ids.as_slice(), imprecise) {
                        ([id], true) => sightings
                            .iter()
                            .find(|s| s.id == *id)
                            .zip(tags.get(id))
                            .and_then(|(s, (reference_from_tag, _))| {
                                refine_tag_pose(
                                    &s.corners,
                                    reference_from_tag,
                                    side,
                                    &calibration,
                                    refine,
                                    None,
                                    intrinsics,
                                )
                                .map(|t| (*id, side_px(&s.corners), t))
                            }),
                        _ => None,
                    };
                    let disagree = match (drifted, tag_only) {
                        (Some(c), Some((_, _, (tag_pose, _, tag_cov)))) => {
                            let raw = map_floor(left_perturbation_covariance(&tag_pose, &tag_cov));
                            position_mahalanobis_sq(&pose, &tag_pose, &c, &raw)
                                .is_some_and(|d2| d2 > DRIFT_MAHALANOBIS * DRIFT_MAHALANOBIS)
                        }
                        _ => false,
                    };
                    if rms < 4.0 && !(imprecise && disagree) {
                        solved = Some((pose, rms, used_points));
                        solved_tags = tag_points > 0;
                    } else if let (true, Some((id, side_px_v, (tag_pose, tag_rms, tag_cov)))) =
                        (rms < 4.0, tag_only)
                    {
                        // The weak pose is the tag's own (not the drifted joint
                        // solve), with the map's drift since the last anchor added.
                        let rot_sd = (HELD_ROT_DEG_PX / side_px_v).clamp(4.0, 20.0).to_radians();
                        let mut covariance = with_drift(
                            &map_floor(left_perturbation_covariance(&tag_pose, &tag_cov)),
                            map_drift,
                        );
                        // The tag's rotation ambiguity, as the lone hold adds it.
                        for (i, row) in covariance.iter_mut().enumerate().take(3) {
                            row[i] += rot_sd * rot_sd;
                        }
                        held = Some(WeakRecord {
                            frame,
                            pose: tag_pose,
                            covariance,
                            source: "tag-only pose, drift added",
                            tag: id,
                            side_px: side_px_v,
                            view_deg: 0.0,
                            rms_px: tag_rms,
                        });
                    }
                }
                // Shadow alternates: the committed pose's rivals, carried and
                // re-scored with this frame's evidence. Each accumulates its
                // log-likelihood lead over the committed pose.
                let main_ll = best_index.map(|bi| cands[bi].loglik);
                // The frame's evidence record (`evidence_ranges` only).
                let recorded = evidence_ranges
                    .iter()
                    .any(|&(a, b)| (a..=b).contains(&frame));
                let mut frame_inc: Vec<serde_json::Value> = Vec::new();
                // Carried alternates are re-scored every frame; their lead only
                // grows on frames with a committed pose to compare against.
                carried.clear();
                let mut keep = keeps.pop().unwrap_or_default();
                for mut a in alternates_carried.drain(..) {
                    let t_refine = TraceClock::start();
                    let refined = refine_start(&problem, a.pose, &mut *gate, &mut keep);
                    refine_ms += t_refine.ms();
                    let Some((p, rms)) = refined else {
                        continue;
                    };
                    if rms >= 4.0 {
                        continue;
                    }
                    if let Some(main_ll) = main_ll {
                        let (ll, _) =
                            candidate_loglik(&problem, &model, predicted, &p, motion_sigma_m);
                        let increment = (ll - main_ll).clamp(-LEAD_CAP, LEAD_CAP);
                        if recorded {
                            frame_inc.push(
                                serde_json::json!({"source": a.source, "increment": increment}),
                            );
                        }
                        a.lead += increment;
                        a.frames += 1;
                    }
                    a.pose = p;
                    // The covariance is read only by a takeover this frame,
                    // and a takeover needs the lead and frames checked here.
                    a.solution = if a.lead >= COMMIT_RATIO.ln() && a.frames >= SWITCH_FRAMES {
                        let t_cov = TraceClock::start();
                        let solution = solution_of(
                            &problem,
                            p,
                            rms,
                            &keep,
                            (
                                &mut *kept_object,
                                &mut *kept_image,
                                &mut *covariance_scratch,
                            ),
                        );
                        covariance_ms += t_cov.ms();
                        solution
                    } else {
                        kept_solution(&problem, rms, &keep)
                    };
                    if a.lead >= -PRUNE_RATIO.ln() {
                        carried.push(a);
                    }
                }
                keeps.push(keep);
                if let Some(bi) = best_index {
                    let main = &cands[bi];
                    let (main_pose, main_ll) = (main.pose, main.loglik);
                    for (i, c) in cands.iter().enumerate() {
                        if i == bi
                            || c.rms_px >= 4.0
                            || pose_distance(&c.pose, &main_pose) < MERGE_DISTANCE
                            || carried
                                .iter()
                                .any(|a| pose_distance(&a.pose, &c.pose) < MERGE_DISTANCE)
                        {
                            continue;
                        }
                        let sol = kept_solution(&problem, c.rms_px, &c.keep);
                        carried.push(Alternate {
                            pose: c.pose,
                            source: c.label,
                            lead: (c.loglik - main_ll).clamp(-LEAD_CAP, LEAD_CAP),
                            frames: 1,
                            solution: sol,
                        });
                    }
                    carried.sort_by(|a, b| b.lead.total_cmp(&a.lead));
                    carried.truncate(MAX_ALTERNATES);
                    // The committed pose first, then the alternates.
                    let main_kept = (tag_points..cands[bi].keep.len())
                        .filter(|&n| cands[bi].keep[n])
                        .count();
                    leads.clear();
                    leads.push(0.0);
                    let records = &mut *frame_hyps;
                    records.push(Hypothesis {
                        pose: main_pose,
                        weight: 0.0,
                        rms_px: cands[bi].rms_px,
                        kept: main_kept,
                        source: cands[bi].label,
                    });
                    for a in &*carried {
                        leads.push(a.lead);
                        records.push(Hypothesis {
                            pose: a.pose,
                            weight: 0.0,
                            rms_px: a.solution.rms_px,
                            kept: a.solution.kept,
                            source: a.source,
                        });
                    }
                    let top = leads.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                    let total: f64 = leads.iter().map(|l| (l - top).exp()).sum();
                    for (r, l) in records.iter_mut().zip(&*leads) {
                        r.weight = (l - top).exp() / total;
                    }
                    if records.len() >= 2 {
                        let mapped_in_view = sightings.iter().any(|s| tags.contains_key(&s.id));
                        if mapped_in_view {
                            frame_why.push_str("tags in view: committed pose kept");
                        } else if let Some(a) =
                            carried.iter().max_by(|x, y| x.lead.total_cmp(&y.lead))
                        {
                            if same_pose(&a.pose, &cands[bi].pose) {
                                frame_why.push_str("agrees with committed pose");
                            } else if a.lead > 0.0 {
                                let _ = write!(frame_why, "{} ", a.source);
                                write_odds(frame_why, a.lead);
                                let _ = write!(
                                    frame_why,
                                    " likelier over {} frames; {}",
                                    a.frames,
                                    motion_text(&a.pose, predicted)
                                );
                            } else {
                                let _ = write!(
                                    frame_why,
                                    "{} rejected: {:.1} px vs {:.1} px",
                                    a.source, a.solution.rms_px, cands[bi].rms_px
                                );
                            }
                        }
                    } else {
                        // One hypothesis is no choice: none are recorded.
                        records.clear();
                    }
                }
                if recorded {
                    evidence.push(serde_json::json!({
                        "frame": frame,
                        "model": {"inlier": model.inlier, "scale_px": model.scale_px},
                        "committed": best_index,
                        "candidates": cands.iter().map(|c| serde_json::json!({
                            "source": c.label,
                            "rms_px": c.rms_px,
                            "kept": c.keep[tag_points..].iter().filter(|&&k| k).count(),
                            "tags_loglik": c.parts[0],
                            "tracks_loglik": c.parts[1],
                            "motion_loglik": c.parts[2],
                            "loglik": c.loglik,
                            "position": [c.pose.translation.x, c.pose.translation.y, c.pose.translation.z],
                        })).collect::<Vec<_>>(),
                        "increments": frame_inc,
                        "alternates": carried.iter().map(|a| serde_json::json!({
                            "source": a.source,
                            "lead": a.lead,
                            "frames": a.frames,
                            "rms_px": a.solution.rms_px,
                        })).collect::<Vec<_>>(),
                    }));
                }
                std::mem::swap(alternates_carried, carried);
            }
        }
        stages.trace(frame, "pose refine", refine_ms);
        stages.trace(frame, "pose covariance", covariance_ms);
        stages.add(frame, "pose solve", t_pose);
        tags_in_view.clear();
        tags_in_view.extend(
            sightings
                .iter()
                .filter(|s| tags.contains_key(&s.id))
                .map(|s| s.id),
        );
        // A pose far from the prediction on weak evidence (at most one tag
        // and few points) is held back, and the camera coasts, unless the
        // next frames confirm it.
        if let (Some(prediction), Some((pose, _, used_points))) = (predicted, solved)
            && tags_in_view.len() <= 1
            && used_points < 15
        {
            let jump = pose_distance(&pose, &prediction);
            if jump > 0.3 && *doubted < 2 {
                *doubted += 1;
                solved = None;
                why = ("jump not confirmed", jump, used_points);
            } else if jump <= 0.3 {
                *doubted = 0;
            }
        } else if solved.is_some() {
            *doubted = 0;
        }
        // Without a motion prediction, a pose from weak tag evidence alone is
        // held (not committed, not a re-anchor) unless features back it: a lone
        // tag that its own IPPE pair cannot tell apart, or only small tags.
        // With a prediction too, a lone small tag resting on fewer than
        // `LONE_HOLD_POINTS` map points is held: its corners fix the bearing and
        // distance, not the tilt, so a point or two would decide the planar
        // branch alone. The frames right after a relocalization are fused with
        // the last pose instead (see `fuse_prediction`). A larger lone tag on
        // so few points is held when the pose fits its observations worse than
        // `LONE_HOLD_RMS_PX`: the points pulled it off the tag's corners.
        let weak_lone = predicted.is_some()
            && !*reloc_tag_only
            && reloc_candidate.is_none()
            && tags_in_view.len() == 1
            && solved.is_some_and(|(_, rms, used)| {
                used < LONE_HOLD_POINTS
                    && ((rms > LONE_HOLD_RMS_PX && lone_rms_hold())
                        || sightings
                            .iter()
                            .filter(|s| tags.contains_key(&s.id))
                            .all(|s| side_px(&s.corners) < SMALL_TAG_PX))
            });
        let weak_tags = if weak_lone {
            true
        } else if predicted.is_none() && !tags_in_view.is_empty() {
            let lone_weak =
                tags_in_view.len() == 1 && lone_ambiguity.is_some_and(|a| a > LONE_AMBIGUITY);
            let small = sightings
                .iter()
                .filter(|s| tags.contains_key(&s.id))
                .all(|s| side_px(&s.corners) < SMALL_TAG_PX);
            lone_weak || small
        } else {
            false
        };
        if weak_tags
            && let Some((_, rms, used_points)) = solved
            && used_points < WEAK_FEATURES
        {
            // Not committed (no keyframe, no map work), but output: the
            // camera is posed from the tag, with the tag's rotation ambiguity
            // in its covariance.
            let side_min_px = tags_in_view
                .iter()
                .filter_map(|id| sightings.iter().find(|s| s.id == *id))
                .map(|s| side_px(&s.corners))
                .fold(f64::INFINITY, f64::min);
            let label = match tags_in_view.len() {
                1 if side_min_px < SMALL_TAG_PX => "lone small tag, not mapped",
                1 => "lone ambiguous tag, not mapped",
                _ => "small tags, not mapped",
            };
            let rot_sd = (HELD_ROT_DEG_PX / side_min_px)
                .clamp(4.0, 20.0)
                .to_radians();
            let anchor = weak_last
                .filter(|w| frame - w.frame <= LONE_ANCHOR_FRAMES)
                .map(|w| w.pose)
                .or_else(|| {
                    live.back()
                        .filter(|l| frame - l.frame <= LONE_ANCHOR_FRAMES)
                        .map(|l| l.pose)
                });
            // A lone tag is posed from its corners; a group keeps the solve.
            let lone = match tags_in_view.as_slice() {
                [id] => sightings
                    .iter()
                    .find(|s| s.id == *id)
                    .zip(tags.get(id))
                    .and_then(|(s, (reference_from_tag, _))| {
                        refine_tag_pose(
                            &s.corners,
                            reference_from_tag,
                            side,
                            &calibration,
                            refine,
                            anchor,
                            intrinsics,
                        )
                    }),
                _ => None,
            };
            // Only a lone tag's own pose is output: a group's pose comes from
            // the joint solve with features, which the map's points can pull
            // far off (the synthetic room's frames 417 to 423 jump by 0.5 to
            // 1 m), and an output anchored on it would carry the error on.
            if let Some((pose, rms, cov)) = lone {
                let mut covariance = map_floor(left_perturbation_covariance(&pose, &cov));
                if covariance != unknown_covariance() {
                    for (i, row) in covariance.iter_mut().enumerate().take(3) {
                        row[i] += rot_sd * rot_sd;
                    }
                }
                // The tag's angle to the camera axis: the tag's normal against
                // the camera's optical axis, both in the map frame.
                let tag = tags_in_view[0];
                let view_deg = tags.get(&tag).map_or(0.0, |(t, _)| {
                    let (tr, cr) = (t.rotation.m, pose.rotation.m);
                    let dot: f64 = (0..3).map(|k| tr[k][2] * cr[k][2]).sum();
                    dot.abs().clamp(0.0, 1.0).acos().to_degrees()
                });
                held = Some(WeakRecord {
                    frame,
                    pose,
                    covariance,
                    source: label,
                    tag,
                    side_px: side_min_px,
                    view_deg,
                    rms_px: rms,
                });
            }
            solved = None;
            why = ("weak tags without a prediction held", rms, used_points);
        }
        // An alternate that has led by COMMIT_RATIO for SWITCH_FRAMES frames
        // takes over: its own trail re-anchors the frames it was carried
        // through, and the switch is logged in `why`.
        if let Some(w) = alternates_carried
            .iter()
            .enumerate()
            .filter(|(_, a)| {
                ALTERNATE_TAKEOVER
                    && (*last_mapped_view).is_none_or(|f| frame - f > TAKEOVER_TAG_GAP)
                    && solved.is_none()
                    && a.lead >= COMMIT_RATIO.ln()
                    && a.frames >= SWITCH_FRAMES
                    && a.solution.sigma.is_some()
            })
            .max_by(|x, y| x.1.lead.total_cmp(&y.1.lead))
            .map(|(i, _)| i)
        {
            let a = alternates_carried[w].clone();
            held = None;
            solved = Some((a.pose, a.solution.rms_px, a.solution.kept));
            // The alternates were refined on this frame's problem, tag
            // corners included.
            solved_tags = !tags_in_view.is_empty();
            frame_cov = a.solution.covariance;
            frame_chosen = 1 + w;
            frame_why.clear();
            let _ = write!(frame_why, "switch to {}: ", a.source);
            write_odds(frame_why, a.lead);
            let _ = write!(
                frame_why,
                " likelier over {} frames; {}",
                a.frames,
                motion_text(&a.pose, predicted)
            );
            alternates_carried.clear();
        }
        // A relocalized pose commits only once independent evidence confirms it
        // (see `confirmation`). Until then the frame is neither output nor
        // mapped. A candidate no check confirms within `COAST` frames is
        // dropped with its tracks, and the search waits out a backoff.
        if let Some(c) = reloc_candidate.take() {
            let confirmed = confirmation(
                &c,
                fix,
                guided,
                tag_pose,
                tags_in_view.len(),
                map_desc.len(),
            );
            if let Some(confirmed) = confirmed {
                for t in tracks.iter_mut() {
                    t.candidate = false;
                }
                *reloc_tag_only = true;
                solved = Some((confirmed.pose, confirmed.rms_px, confirmed.points));
                solved_tags = confirmed.tags;
                source = c.source;
                why = (confirmed.reason, 0.0, confirmed.points);
            } else if c.waited + 1 < COAST {
                *reloc_candidate = Some(RelocCandidate {
                    waited: c.waited + 1,
                    ..c
                });
                solved = None;
                why = ("relocalization candidate, not verified yet", 0.0, 0);
            } else {
                for t in tracks.iter_mut().filter(|t| t.candidate) {
                    t.alive = false;
                    t.point = None;
                    t.candidate = false;
                }
                solved = None;
                why = ("relocalization candidate rejected", 0.0, 0);
                *reloc_gap_ns = (*reloc_gap_ns * 2).clamp(RELOC_GAP_MIN_NS, RELOC_GAP_MAX_NS);
                *reloc_due_ns = t_ns + *reloc_gap_ns;
            }
        } else if let Some((pose, rms, _)) = solved
            && source.contains("relocalized")
        {
            *reloc_candidate = Some(RelocCandidate {
                pose,
                source,
                rms_px: rms,
                tag_based: source.starts_with("tags"),
                waited: 0,
            });
            solved = None;
            why = ("relocalization candidate, not verified yet", 0.0, 0);
        }
        // The map's scale against the tags in view: images alone cannot see a
        // monocular map's scale drift (its points and poses drift together and
        // still fit every sighting), but a tag's size gives its distance. A
        // pose resting on features that disagrees with a tag's distance is not
        // committed, the points made since the map last agreed with a tag are
        // dropped, and until a tag agrees again a pose on features commits only
        // while a tag in view agrees with it, so the track does not carry on in
        // the drifted map.
        if let Some((pose, _, used_points)) = solved
            && used_points > 0
        {
            let mut worst: Option<f64> = None;
            for s in sightings.iter() {
                let Some(&(reference_from_tag, _)) = tags.get(&s.id) else {
                    continue;
                };
                if !tag_trusted(tag_cov, s.id) {
                    continue;
                }
                let Some(sol) = solve_square_pnp(&s.corners, side, &calibration, refine) else {
                    continue;
                };
                let own = translation_norm(sol.best.camera_from_object.translation);
                let mapped = distance(pose.translation, reference_from_tag.translation);
                if own > 1e-6 {
                    let off = (mapped / own - 1.0).abs();
                    worst = Some(worst.map_or(off, |w: f64| w.max(off)));
                }
            }
            match worst {
                Some(off) if off > SCALE_CONTRADICTS => {
                    let since = *scale_ok_frame;
                    for (id, point) in points.iter_mut().enumerate() {
                        if point.valid && !point.prior && point.created > since {
                            point.valid = false;
                            dirty_points.push(id);
                        }
                    }
                    for t in tracks.iter_mut() {
                        if t.point.is_some_and(|p| !points[p].valid) {
                            t.point = None;
                            spares.drop_patch(&mut t.patch);
                        }
                    }
                    // The tags in view hold the frame: a precise tag-only pose
                    // is committed in place of the drifted one, so a return to
                    // the tags is never a stretch of unposed frames.
                    let all_trusted = sightings
                        .iter()
                        .filter(|s| tags.contains_key(&s.id))
                        .all(|s| tag_trusted(tag_cov, s.id));
                    let anchor = anchor.filter(|_| all_trusted);
                    solved = anchor.map(|(tag_pose, _)| (tag_pose, estimate.rms_px, 0));
                    if let Some((_, tag_cov)) = anchor {
                        frame_cov = Some(tag_cov);
                        source = "tags";
                        solved_tags = true;
                    }
                    *scale_doubt = true;
                    why = ("map scale contradicts a tag", off, used_points);
                }
                Some(off) if off <= SCALE_AGREES => {
                    *scale_ok_frame = frame;
                    *scale_doubt = false;
                }
                None if *scale_doubt => {
                    solved = None;
                    why = ("map scale in doubt", 0.0, used_points);
                }
                _ => {}
            }
        } else if solved.is_some() {
            // A pose from the tags alone sets the scale again.
            *scale_doubt = false;
        }
        if !tags_in_view.is_empty() {
            *last_mapped_view = Some(frame);
        }
        *last_reason = why.0;
        if solved.is_none() {
            *failures.entry(why.0).or_default() += 1;
        }
        // The drift: cleared by an anchored frame, else one step per frame (the
        // map drifts whether or not the track commits the frame).
        if anchored {
            *map_drift = [0.0; 6];
        } else {
            for (i, d) in map_drift.iter_mut().enumerate() {
                let step = if i < 3 {
                    MAP_DRIFT_STEP_RAD
                } else {
                    MAP_DRIFT_STEP_M
                };
                *d += step * step;
            }
        }
        if let Some((pose, rms, used_points)) = solved {
            if !tags_in_view.is_empty() {
                *last_tag_frame = Some(frame);
            }
            if source == "predicted" {
                source = match (tags_in_view.is_empty(), used_points) {
                    (false, 0) => "tags",
                    (false, _) => "tags and features",
                    (true, _) => "features only",
                };
            }
            // From what the committed solve used, whatever its label: a pose
            // with no tag corners rests on points alone.
            let pose_from = match (solved_tags, used_points) {
                (true, 0) => PoseFrom::Tags,
                (true, _) => PoseFrom::TagsAndFeatures,
                (false, _) => PoseFrom::Features,
            };
            // A record that left the live window lends its lists.
            let (mut record_tags, mut hyps, mut why) = spare_records
                .pop()
                .map(|r| (r.tags, r.hyps, r.why))
                .unwrap_or_default();
            record_tags.clone_from(tags_in_view);
            hyps.clone_from(frame_hyps);
            why.clone_from(frame_why);
            live.push_back(TrajectoryRecord {
                frame,
                pose,
                tags: record_tags,
                points: used_points,
                rms_px: rms,
                source,
                pose_from,
                sigma: sigma_of_covariance(
                    &map_floor(left_perturbation_covariance(
                        &pose,
                        &frame_cov.unwrap_or_else(unknown_covariance),
                    )),
                    &pose.translation,
                ),
                hyps,
                chosen: frame_chosen,
                why,
            });
        }
        *weak = held;
        if let Some(w) = held {
            *weak_last = Some(w);
        }
        let committed = solved.map(|(pose, _, _)| Committed {
            pose,
            cov: frame_cov.unwrap_or_else(unknown_covariance),
        });
        // A lone ambiguous tag this small is not kept as a keyframe sighting: its
        // corners would pull the window's poses and the tag map to one frame's
        // flip-prone pose.
        let lone_weak = sightings
            .iter()
            .filter(|s| tags.contains_key(&s.id))
            .count()
            == 1
            && lone_ambiguity.is_some_and(|a| a > LONE_AMBIGUITY)
            && sightings
                .iter()
                .filter(|s| tags.contains_key(&s.id))
                .all(|s| side_px(&s.corners) < LONE_KEYFRAME_TAG_PX);
        if lone_weak {
            sightings.retain(|s| !tags.contains_key(&s.id));
        }
        Ok(FrameSolve {
            sightings,
            tick,
            committed,
        })
    }

    /// The frame's tail: the track top-up and the previous frame for tracking, and
    /// the map's changes for the delta.
    fn finish_frame(
        &mut self,
        frame: usize,
        current: FrameRef<'_>,
        level: FrameRef<'_>,
        tick: Instant,
    ) -> Result<(), BoxError> {
        let Self {
            ref mut front,
            ref mut map,
            target_tracks,
            calibration,
            camera,
            width,
            height,
            ..
        } = *self;
        let FrontEnd {
            ref mut good,
            ref mut tracks,
            ref mut spares,
            ref live,
            ref mut corners_buf,
            ref mut corner_order,
            ref mut spacing_grid,
            ref mut taken,
            ref mut stages,
            ref mut frame_ms,
            ref mut detected,
            ref mut detected_frame,
            ref mut corner_floor,
            ref mut floor_stale,
            ref mut quiet,
            ref mut occupied,
            ref mut replenish_row,
            ref mut replenish_sweep_rows,
            ref mut brief,
            ref mut pending_desc,
            ref mut described,
            ref mut birth_best,
            ref mut birth_cand,
            ref mut birth_near,
            ref mut point_active,
            ref mut point_active_stamp,
            ..
        } = *front;
        let MapState {
            ref mut tags,
            ref mut tag_cov,
            ref mut points,
            ref map_desc,
            ref desc_point,
            ref mut poses,
            ref mut keyframes,
            ref keyframe_temp,
            ref mut cov_of,
            ref mut delta,
            ref mut dirty_poses,
            ref mut dirty_points,
            ref mut dirty_tags,
            ref mut reported,
            ref mut dying,
            ref mut reference,
            ref mut reference_from_map,
            ref mut alignment,
            ref mut alignment_cov,
            ref mut stream,
            ref mut revision,
            ..
        } = *map;
        if frame.is_multiple_of(10) {
            prune_tracks(&mut *tracks, &mut *spares, poses, frame);
        }
        // Mature tracks seen this frame take their reference here, at the
        // frame's pose: new ones, and those whose warp has left the old one.
        if let Some(record) = live.back().filter(|l| l.frame == frame) {
            let t_ref = StageLog::start("reference");
            let camera_from_map = se3_compose(camera.camera_from_rig, se3_inverse(record.pose));
            let l0 = BorrowedLuma::from_frame_ref(current)?;
            let l1 = BorrowedLuma::from_frame_ref(level)?;
            for t in tracks.iter_mut() {
                let Some(p) = t.point.filter(|&p| points[p].valid) else {
                    continue;
                };
                let Some(o) = t
                    .obs
                    .last()
                    .filter(|o| t.alive && o.frame as usize == frame)
                else {
                    continue;
                };
                if t.patch.as_ref().is_none_or(|r| r.stale) {
                    let patch = guided::RefPatch::sample(
                        l0.as_borrowed(),
                        l1.as_borrowed(),
                        o.px(),
                        points[p].p,
                        &camera_from_map,
                        &calibration,
                    );
                    spares.set_patch(&mut t.patch, patch);
                }
            }
            stages.add(frame, "reference", t_ref);
        }
        // Top up the tracks where the image has few.
        taken.clear();
        taken.extend(
            tracks
                .iter()
                .filter(|t| t.alive)
                .map(|t| t.obs.last().expect("observed").px()),
        );
        let t_new = StageLog::start("new corners");
        let t_detect = TraceClock::start();
        // The tracks' cells: a cell with `CELL_FULL` tracks needs no new
        // corner.
        let (cols, rows) = (
            width.div_ceil(REPLENISH_CELL),
            height.div_ceil(REPLENISH_CELL),
        );
        let cell_of = |p: PixelCoordinate| {
            let cx = (p.u.max(0.0) as usize / REPLENISH_CELL).min(cols - 1);
            let cy = (p.v.max(0.0) as usize / REPLENISH_CELL).min(rows - 1);
            cy * cols + cx
        };
        let need_corners = taken.len() < target_tracks;
        let cell_replenish = need_corners
            && *corner_floor > 0.0
            && !*floor_stale
            && taken.len() >= target_tracks * CELL_PERCENT / 100
            && *detected_frame != Some(frame);
        let mut cell_sorted_prefix = 0usize;
        if cell_replenish {
            // Only the cells with room are searched, against the threshold of the
            // last full-frame detection; a cell that gave nothing is skipped
            // for `QUIET_FRAMES`. Cells next to each other in a row are one
            // rectangle.
            quiet.resize(cols * rows, 0);
            occupied.clear();
            occupied.resize(cols * rows, 0);
            for &q in &*taken {
                let c = &mut occupied[cell_of(q)];
                *c = c.saturating_add(1);
            }
            corners_buf.clear();
            let image = BorrowedLuma::from_frame_ref(current)?;
            let single_span = |r: usize,
                               occupied: &[u8],
                               quiet: &[u32]|
             -> Option<(usize, usize)> {
                let mut c = 0;
                while c < cols
                    && !(occupied[r * cols + c] < CELL_FULL
                        && quiet[r * cols + c] as usize <= frame)
                {
                    c += 1;
                }
                if c == cols {
                    return None;
                }
                let start = c;
                while c < cols
                    && occupied[r * cols + c] < CELL_FULL
                    && quiet[r * cols + c] as usize <= frame
                {
                    c += 1;
                }
                let end = c;
                while c < cols {
                    if occupied[r * cols + c] < CELL_FULL && quiet[r * cols + c] as usize <= frame {
                        return None;
                    }
                    c += 1;
                }
                Some((start, end))
            };
            // Scan 1-row strips interleaved across the full frame height (6
            // phases per full sweep) so every replenish tick covers top, middle,
            // and bottom evenly at ~1/6 the peak cost. Under rapid track loss
            // (< 85% of target) scan 2 phases on non-BA ticks (or on any tick
            // below 75%) so fast turns never starve while avoiding stacking
            // 2-phase corner detection onto BA solve spikes.
            let phases_this_tick = if taken.len() * 100 < target_tracks * 85 {
                2
            } else {
                1
            };
            let stride_rows = REPLENISH_STRIP_ROWS * REPLENISH_PHASES;
            for _ in 0..phases_this_tick {
                let phase = *replenish_row % REPLENISH_PHASES;
                let mut strip_start = phase * REPLENISH_STRIP_ROWS;
                while strip_start < rows {
                    let strip_end = (strip_start + REPLENISH_STRIP_ROWS).min(rows);
                    let mut cy = strip_start;
                    while cy < strip_end {
                        if let Some((run, end)) = single_span(cy, occupied, quiet) {
                            let y_start = cy;
                            cy += 1;
                            while cy < strip_end
                                && single_span(cy, occupied, quiet) == Some((run, end))
                            {
                                cy += 1;
                            }
                            good.detect_region(
                                image.as_borrowed(),
                                (
                                    run * REPLENISH_CELL,
                                    y_start * REPLENISH_CELL,
                                    end * REPLENISH_CELL,
                                    cy * REPLENISH_CELL,
                                ),
                                *corner_floor,
                                &mut *corners_buf,
                            )?;
                            for r in y_start..cy {
                                for c in run..end {
                                    let cell = r * cols + c;
                                    quiet[cell] =
                                        (frame + QUIET_FRAMES + cell % QUIET_FRAMES) as u32;
                                }
                            }
                            continue;
                        }
                        let mut cx = 0;
                        while cx < cols {
                            if !(occupied[cy * cols + cx] < CELL_FULL
                                && quiet[cy * cols + cx] as usize <= frame)
                            {
                                cx += 1;
                                continue;
                            }
                            let run = cx;
                            while cx < cols
                                && occupied[cy * cols + cx] < CELL_FULL
                                && quiet[cy * cols + cx] as usize <= frame
                            {
                                cx += 1;
                            }
                            good.detect_region(
                                image.as_borrowed(),
                                (
                                    run * REPLENISH_CELL,
                                    cy * REPLENISH_CELL,
                                    cx * REPLENISH_CELL,
                                    (cy + 1) * REPLENISH_CELL,
                                ),
                                *corner_floor,
                                &mut *corners_buf,
                            )?;
                            for c in run..cx {
                                let cell = cy * cols + c;
                                quiet[cell] = (frame + QUIET_FRAMES + cell % QUIET_FRAMES) as u32;
                            }
                        }
                        cy += 1;
                    }
                    strip_start += stride_rows;
                }
                *replenish_row = (*replenish_row + 1) % REPLENISH_PHASES;
                *replenish_sweep_rows = replenish_sweep_rows.saturating_add(1);
            }
            // Strongest first, ties in detection order (a stable sort,
            // through an index list so that it needs no buffer of its own).
            // Only the top prefix is needed to hit `cap_tracks`; the tail is
            // sorted lazily below only if spacing collisions exhaust it.
            const PARTIAL_TOP_K: usize = 256;
            corner_order.clear();
            corner_order.extend(0..corners_buf.len() as u32);
            let cmp = |&a: &u32, &b: &u32| {
                let (ka, kb) = (&corners_buf[a as usize], &corners_buf[b as usize]);
                kb.response.total_cmp(&ka.response).then(a.cmp(&b))
            };
            if corner_order.len() > PARTIAL_TOP_K {
                corner_order.select_nth_unstable_by(PARTIAL_TOP_K, cmp);
                corner_order[..PARTIAL_TOP_K].sort_unstable_by(cmp);
                cell_sorted_prefix = PARTIAL_TOP_K;
            } else {
                corner_order.sort_unstable_by(cmp);
                cell_sorted_prefix = corner_order.len();
            }
            // If the scene has grown higher-contrast than the startup
            // full-frame floor, raise `corner_floor` smoothly toward the same
            // `quality_level` fraction `detect_frame` uses so `detect_region`
            // does not extract thousands of weak peaks per strip.
            if corners_buf.len() >= 128 {
                let strongest = corners_buf[corner_order[0] as usize].response;
                let quality_floor = strongest * good.config().quality_level as f32;
                if quality_floor > *corner_floor {
                    *corner_floor = (*corner_floor + quality_floor) * 0.5;
                }
            }
        } else if need_corners {
            if *detected_frame == Some(frame) {
                corners_buf.clone_from(&*detected);
            } else {
                good.detect_frame(current, &mut *corners_buf)?;
            }
            // The scale cell searches are judged by: the weakest corner the
            // detection kept when it hit its cap, else its quality threshold.
            let cap = good.config().max_corners as usize;
            *corner_floor = match (corners_buf.first(), corners_buf.last()) {
                (Some(_), Some(last)) if cap > 0 && corners_buf.len() >= cap => last.response,
                (Some(first), _) => first.response * good.config().quality_level as f32,
                _ => 0.0,
            };
            quiet.clear();
            *replenish_row = 0;
            *replenish_sweep_rows = 0;
        }
        stages.trace(frame, "corners detect", t_detect.ms());
        let t_select = TraceClock::start();
        let first_new = tracks.len();
        if need_corners {
            let spacing = f64::from(MIN_TRACK_SPACING);
            spacing_grid.reset(width, height, taken);
            // A paced partial-grid replenish only sees 1/8 (or 1/4) of the
            // frame: cap its additions so one phase does not fill the entire
            // +100 headroom with weaker corners and leave the other phases
            // unsearched for `QUIET_FRAMES` ticks.
            let cap_tracks = if cell_replenish {
                if taken.len() * 100 < target_tracks * 85 {
                    (taken.len() + 70).min(target_tracks + 50)
                } else {
                    (taken.len() + 35).min(target_tracks + 25)
                }
            } else {
                target_tracks + 100
            };
            let mut try_add = |kp: &KeyPoint| -> bool {
                if taken.len() >= cap_tracks {
                    return true;
                }
                let p = PixelCoordinate {
                    u: f64::from(kp.x),
                    v: f64::from(kp.y),
                };
                if !spacing_grid.near(p, taken, spacing) {
                    spacing_grid.insert(taken.len(), p);
                    taken.push(p);
                    if let Some(q) = quiet.get_mut(cell_of(p)) {
                        *q = 0;
                    }
                    tracks.push(spares.track(frame, p, None));
                }
                taken.len() >= cap_tracks
            };
            if cell_replenish {
                let mut full = false;
                for &idx in &corner_order[..cell_sorted_prefix] {
                    if try_add(&corners_buf[idx as usize]) {
                        full = true;
                        break;
                    }
                }
                if !full && cell_sorted_prefix < corner_order.len() {
                    corner_order[cell_sorted_prefix..].sort_unstable_by(|&a, &b| {
                        let (ka, kb) = (&corners_buf[a as usize], &corners_buf[b as usize]);
                        kb.response.total_cmp(&ka.response).then(a.cmp(&b))
                    });
                    for &idx in &corner_order[cell_sorted_prefix..] {
                        if try_add(&corners_buf[idx as usize]) {
                            break;
                        }
                    }
                }
            } else {
                for kp in &*corners_buf {
                    if try_add(kp) {
                        break;
                    }
                }
            }
        }
        // Descriptor linking at track birth: link newly detected corners to
        // existing un-tracked confident map points that project within 8 px
        // and pass a tight Hamming + ratio test. Pre-filter corners against
        // projected map points before calling BRIEF so frames with no nearby
        // candidates skip descriptor extraction entirely.
        if tracks.len() > first_new
            && !map_desc.is_empty()
            && let Some(record) = live.back().filter(|l| l.frame == frame)
        {
            const BIRTH_LINK_RADIUS_PX: f64 = 8.0;
            const BIRTH_LINK_RADIUS_SQ: f64 = BIRTH_LINK_RADIUS_PX * BIRTH_LINK_RADIUS_PX;
            const BIRTH_LINK_MAX_HAMMING: u32 = 48;
            let new_count = tracks.len() - first_new;
            let (mut min_u, mut max_u) = (f64::INFINITY, f64::NEG_INFINITY);
            let (mut min_v, mut max_v) = (f64::INFINITY, f64::NEG_INFINITY);
            for t in &tracks[first_new..] {
                let p = t.obs[0].px();
                min_u = min_u.min(p.u);
                max_u = max_u.max(p.u);
                min_v = min_v.min(p.v);
                max_v = max_v.max(p.v);
            }
            min_u -= BIRTH_LINK_RADIUS_PX;
            max_u += BIRTH_LINK_RADIUS_PX;
            min_v -= BIRTH_LINK_RADIUS_PX;
            max_v += BIRTH_LINK_RADIUS_PX;

            if point_active.len() < points.len() {
                point_active.resize(points.len(), 0);
            }
            *point_active_stamp = point_active_stamp.wrapping_add(1);
            if *point_active_stamp == 0 {
                point_active.fill(0);
                *point_active_stamp = 1;
            }
            let stamp = *point_active_stamp;
            for t in &tracks[..first_new] {
                if t.alive
                    && let Some(pt) = t.point
                {
                    point_active[pt] = stamp;
                }
            }

            birth_near.clear();
            birth_near.resize(new_count, false);
            birth_cand.clear();
            let inv = se3_inverse(record.pose);
            for (j, &pt) in desc_point.iter().enumerate().take(map_desc.len()) {
                if point_active[pt] == stamp {
                    continue;
                }
                let mp = &points[pt];
                if !mp.valid || !mp.confident {
                    continue;
                }
                let q = apply(&inv, mp.p);
                if q.z <= 0.15 || q.z > 10.0 {
                    continue;
                }
                let Some(px) = project_camera_point(q, calibration) else {
                    continue;
                };
                if px.u < min_u || px.u > max_u || px.v < min_v || px.v > max_v {
                    continue;
                }
                let mut hit = false;
                for (local, t) in tracks[first_new..].iter().enumerate() {
                    let p = t.obs[0].px();
                    let (du, dv) = (p.u - px.u, p.v - px.v);
                    if du * du + dv * dv <= BIRTH_LINK_RADIUS_SQ {
                        birth_near[local] = true;
                        hit = true;
                    }
                }
                if hit {
                    birth_cand.push((j, pt, px.u, px.v));
                }
            }
            if !birth_cand.is_empty() {
                pending_desc.clear();
                for (local, t) in tracks[first_new..].iter().enumerate() {
                    if !birth_near[local] {
                        continue;
                    }
                    let p = t.obs[0].px();
                    pending_desc.push(KeyPoint {
                        x: p.u as f32,
                        y: p.v as f32,
                        size: 31.0,
                        angle: -1.0,
                        response: 0.0,
                        octave: 0,
                        class_id: (first_new + local) as i32,
                    });
                }
                brief.compute(
                    BorrowedLuma::from_frame_ref(current)?,
                    &mut *pending_desc,
                    &mut *described,
                )?;
                if !pending_desc.is_empty() {
                    birth_best.clear();
                    birth_best.resize(pending_desc.len(), (u32::MAX, u32::MAX, usize::MAX));
                    for &(j, pt, px_u, px_v) in &*birth_cand {
                        let map_row = map_desc.row(j);
                        for (k, kp) in pending_desc.iter().enumerate() {
                            let (du, dv) = (f64::from(kp.x) - px_u, f64::from(kp.y) - px_v);
                            if du * du + dv * dv > BIRTH_LINK_RADIUS_SQ {
                                continue;
                            }
                            let h = hamming_row(map_row, described.row(k));
                            let slot = &mut birth_best[k];
                            if h < slot.0 {
                                slot.1 = slot.0;
                                slot.0 = h;
                                slot.2 = pt;
                            } else if h < slot.1 {
                                slot.1 = h;
                            }
                        }
                    }
                    for (k, kp) in pending_desc.iter().enumerate() {
                        let (best_h, second_h, best_pt) = birth_best[k];
                        if best_h <= BIRTH_LINK_MAX_HAMMING
                            && best_pt != usize::MAX
                            && (second_h == u32::MAX || best_h * 10 <= second_h * 8)
                            && point_active[best_pt] != stamp
                        {
                            tracks[kp.class_id as usize].point = Some(best_pt);
                            point_active[best_pt] = stamp;
                        }
                    }
                    pending_desc.clear();
                }
            }
        }
        // A full cell-grid sweep that leaves the tracks well short of the
        // target has a floor the frame no longer reaches (blur, a darker
        // scene): the next top-up detects the whole frame and takes a new floor.
        if taken.len() >= target_tracks {
            *replenish_sweep_rows = 0;
            *floor_stale = false;
        } else if cell_replenish && *replenish_sweep_rows >= REPLENISH_PHASES {
            *floor_stale = taken.len() < target_tracks * CELL_PERCENT / 100;
            *replenish_sweep_rows = 0;
        } else if !cell_replenish {
            *floor_stale = false;
        }
        stages.trace(frame, "corners select", t_select.ms());
        stages.add(frame, "new corners", t_new);
        *frame_ms = tick.elapsed().as_secs_f64() * 1e3;

        let (next, state, anchor) = align_to_layout(reference.as_ref(), tags);
        let placement = anchor.and_then(|id| {
            reference
                .as_ref()
                .and_then(|l| l.tags.iter().find(|k| k.id == id))
                .and_then(|k| k.placement)
        });
        let align = anchor.map_or([[0.0; 6]; 6], |id| {
            alignment_covariance(&next, tag_cov.get(&id), placement)
        });
        if next != *reference_from_map {
            // The streamed poses move with the reference frame: every frame
            // so far by `next old^-1`, a rigid move of the reference frame
            // (given as the map-frame move `old^-1 next` it conjugates to).
            let moved = se3_compose(se3_inverse(*reference_from_map), next);
            stream_correction(
                stream,
                revision,
                reference_from_map,
                (0, frame),
                eidos_calibration::sim3_from_se3(moved),
            );
        }
        if next != *reference_from_map || align != *alignment_cov {
            *reference_from_map = next;
            dirty_poses.extend(poses.keys());
            dirty_points.extend(0..points.len());
            dirty_tags.extend(tags.keys().copied());
        }
        *alignment = state;
        *alignment_cov = align;
        let to_ref = *reference_from_map;
        let align = *alignment_cov;
        dirty_poses.sort_unstable();
        dirty_poses.dedup();
        for &f in dirty_poses.iter() {
            if let Some(&pose) = poses.get(&f) {
                let sigma = posed_sigma(&to_ref, &align, &pose, cov_of.get(&f).as_ref());
                let keyframe =
                    keyframes.binary_search(&f).is_ok() && keyframe_temp.binary_search(&f).is_err();
                delta.poses.push(PosedFrame {
                    frame: f,
                    pose: to_reference(&to_ref, &pose),
                    sigma,
                    keyframe,
                });
            }
        }
        dirty_poses.clear();
        reported.resize(points.len(), false);
        dirty_points.sort_unstable();
        dirty_points.dedup();
        for &id in dirty_points.iter() {
            let point = &points[id];
            if !point.valid && point.id != FREE_ID {
                dying.push(id as u32);
            }
            if point.shown() {
                let xyz = point_to_reference(&to_ref, point.p);
                let xyz = [xyz.x as f32, xyz.y as f32, xyz.z as f32];
                delta
                    .points
                    .upsert(point.id, xyz, point.observations, point.grey);
                reported[id] = true;
            } else if reported[id] {
                delta.removed_point_ids.push(point.id);
                reported[id] = false;
            }
        }
        dirty_points.clear();
        dirty_tags.sort_unstable();
        dirty_tags.dedup();
        for &id in dirty_tags.iter() {
            if let Some(&(pose, placed)) = tags.get(&id) {
                delta.tags.push(TagRecord {
                    id,
                    pose: to_reference(&to_ref, &pose),
                    placed,
                    covariance: tag_covariance_reference(&to_ref, &align, tag_cov.get(&id)),
                });
            }
        }
        dirty_tags.clear();

        Ok(())
    }

    /// The frame's output: its status, its pose in the reference frame, the
    /// map's alignment, the timings and the delta.
    fn output(&self, frame: usize, t_ns: i64) -> FrameOutput<'_> {
        let live = self.front.live.back().filter(|l| l.frame == frame);
        let has_established_map = self.map.loaded_frames > 0 || !self.map.keyframes.is_empty();
        let status = match live {
            Some(l) => Status {
                state: if l.source.contains("relocalized") {
                    TrackingState::Relocalized
                } else {
                    TrackingState::Tracking
                },
                // A relocalized frame reads why it was confirmed (the last reason
                // is set by this frame's candidate check); other frames read how
                // their pose was found.
                reason: if l.source.contains("relocalized") {
                    self.front.last_reason
                } else {
                    l.source
                },
            },
            None => {
                let state = match self.front.live.back() {
                    // Before a new map has ever established its first tracked pose
                    // or initialized keyframes, stay steadily in Bootstrapping so
                    // startup never flickers to Lost.
                    None if !has_established_map => TrackingState::Bootstrapping,
                    // A pending candidate against an established or loaded map is
                    // a relocalization in progress: lost until confirmed.
                    _ if self.front.reloc_candidate.is_some() => TrackingState::Lost,
                    None => TrackingState::Bootstrapping,
                    Some(l) if frame.saturating_sub(l.frame) <= self.front.coast_limit => {
                        TrackingState::Coasting
                    }
                    Some(_) => TrackingState::Lost,
                };
                let reason = match state {
                    TrackingState::Bootstrapping
                        if self.front.last_reason == "no starting pose" =>
                    {
                        if !self.front.tracked.is_empty() || !self.front.boot_chains.is_empty() {
                            "initializing: move camera slowly for parallax"
                        } else {
                            "waiting for features or tags"
                        }
                    }
                    TrackingState::Coasting if self.front.last_reason == "no starting pose" => {
                        "coasting on motion prediction"
                    }
                    _ => self.front.last_reason,
                };
                Status { state, reason }
            }
        };
        let map_ms = self
            .front
            .stages
            .current
            .iter()
            .filter(|(name, _)| MAP_STAGES.contains(name))
            .map(|(_, ms)| *ms)
            .sum();
        // A coasting frame carries the motion prediction it started from.
        let predicted = match (status.state, self.front.live.back()) {
            (TrackingState::Coasting, Some(last)) => self
                .front
                .prediction
                .filter(|&(f, _)| f == frame)
                .map(|(_, pose)| {
                    let reference_from_camera = to_reference(&self.map.reference_from_map, &pose);
                    PredictedPose {
                        reference_from_camera,
                        rig: self
                            .camera_from_rig
                            .map(|c| se3_compose(reference_from_camera, c)),
                        frames_since_pose: frame - last.frame,
                    }
                }),
            _ => None,
        };
        let weak = self.front.weak;
        let status = match weak {
            Some(w) if live.is_none() => Status {
                state: status.state,
                reason: w.source,
            },
            _ => status,
        };
        FrameOutput {
            frame,
            t_ns,
            status,
            pose: live.and(self.pose_out.as_ref()),
            weak: weak
                .filter(|w| w.frame == frame)
                .map(|w| self.weak_estimate(&w)),
            calibration: self.calibration_info,
            alignment: self.map.alignment,
            stage_ms: &self.front.stages.current,
            stage_frames: &self.front.stages.frames,
            record: live,
            revised: &self.front.revised,
            total_ms: self.front.frame_ms,
            map_ms,
            pending_map: self.map.jobs.len(),
            delta: &self.map.delta,
            trajectory: &self.map.stream,
            observed: &self.front.observed,
            tracked: &self.front.tracked,
            predicted,
        }
    }

    /// A weak candidate as the reference-frame output (see [`WeakPose`]).
    fn weak_estimate(&self, w: &WeakRecord) -> WeakPose {
        let to_ref = self.map.reference_from_map;
        let reference_from_camera = to_reference(&to_ref, &w.pose);
        let covariance = reference_covariance(&to_ref, &self.map.alignment_cov, &w.covariance);
        let rig = self.camera_from_rig.map(|camera_from_rig| RigPose {
            reference_from_rig: se3_compose(reference_from_camera, camera_from_rig),
            covariance,
        });
        WeakPose {
            reference_from_camera,
            covariance,
            sigma: sigma_of_covariance(&covariance, &reference_from_camera.translation),
            source: w.source,
            tag: w.tag,
            side_px: w.side_px,
            view_deg: w.view_deg,
            rms_px: w.rms_px,
            rig,
        }
    }

    /// A trajectory record as the reference-frame pose output, written into
    /// `out` (its lists keep their storage from frame to frame).
    fn pose_estimate(
        map: &MapState,
        camera_from_rig: Option<Se3Transform>,
        l: &TrajectoryRecord,
        out: &mut Option<PoseEstimate>,
    ) {
        let to_ref = map.reference_from_map;
        let reference_from_camera = to_reference(&to_ref, &l.pose);
        let stored = map.cov_of.get(&l.frame).unwrap_or_else(unknown_covariance);
        let covariance = reference_covariance(&to_ref, &map.alignment_cov, &stored);
        let sigma = sigma_of_covariance(&covariance, &reference_from_camera.translation);
        let rig = camera_from_rig.map(|camera_from_rig| RigPose {
            reference_from_rig: se3_compose(reference_from_camera, camera_from_rig),
            covariance,
        });
        let estimate = out.get_or_insert_with(|| PoseEstimate {
            reference_from_camera,
            covariance,
            sigma,
            pose_from: l.pose_from,
            source: l.source,
            rms_px: l.rms_px,
            points: l.points,
            hypotheses: Vec::new(),
            chosen: l.chosen,
            why: String::new(),
            rig: None,
        });
        estimate.reference_from_camera = reference_from_camera;
        estimate.covariance = covariance;
        estimate.sigma = sigma;
        estimate.pose_from = l.pose_from;
        estimate.source = l.source;
        estimate.rms_px = l.rms_px;
        estimate.points = l.points;
        estimate.hypotheses.clear();
        estimate
            .hypotheses
            .extend(l.hyps.iter().map(|h| Hypothesis {
                pose: to_reference(&to_ref, &h.pose),
                weight: h.weight,
                rms_px: h.rms_px,
                kept: h.kept,
                source: h.source,
            }));
        estimate.chosen = l.chosen;
        estimate.why.clone_from(&l.why);
        estimate.rig = rig;
    }

    /// The whole map now, in the reference frame: plain data, cheap to
    /// produce (a copy of the map, so its cost is the map's size, not the
    /// run's length). Applying every delta up to `seq` gives the same map.
    /// Map work still queued (see [`FrameOutput::pending_map`]) is not in it.
    /// The camera the mapper runs with: the calibration it was built with,
    /// or the one it estimated (online calibration may refine it per frame).
    pub fn camera(&self) -> CameraCalibration {
        self.calibration
    }

    /// What the mapper holds now (see [`MapSizes`]). It walks the per-frame
    /// stores, so it costs about as much as their length.
    pub fn sizes(&self) -> MapSizes {
        MapSizes {
            points: self.map.points.len() - self.map.free.len(),
            points_valid: self.map.points.iter().filter(|p| p.valid).count(),
            poses: self.map.poses.len(),
            covariances: self.map.cov_of.len(),
            keyframes: self.map.keyframes.len(),
            descriptors: self.map.map_desc.len(),
            tracks: self.front.tracks.len(),
            cells: self.map.cells.len(),
            cells_beyond_pool: self.map.cells_beyond_pool,
        }
    }

    /// Whether the mapper is lost with a map it cannot find its way back to:
    /// it posed frames once (so it does not bootstrap again), its last pose
    /// is past the coast limit or a relocalization is pending, and the map
    /// holds no valid point, at most one keyframe and at most one tag.
    /// Relocalization against such a map never verifies (one tag seen at the
    /// start of a run and gone from view), so the caller should start a new
    /// mapper, which bootstraps again in a new epoch. A map with points, two
    /// keyframes or two tags is never given up here.
    pub fn lost_with_empty_map(&self) -> bool {
        let Some(last) = self.front.live.back() else {
            return false;
        };
        let lost = self.front.reloc_candidate.is_some()
            || self.front.frame.saturating_sub(last.frame + 1) > self.front.coast_limit;
        lost && self.map.keyframes.len() <= 1
            && self.map.tags.len() <= 1
            && !self.map.points.iter().any(|p| p.valid)
    }

    /// Replaces the camera's calibration with a refit of the same camera (see
    /// [`TagCalibrator::refit`](crate::TagCalibrator::refit)). The next frame
    /// tracks and maps with it, and the window adjustments then solve the
    /// keyframes' poses and points under it, so the poses move smoothly rather
    /// than jump. Returns the calibration it replaced.
    pub fn update_calibration(&mut self, calibration: CameraCalibration) -> CameraCalibration {
        let previous = self.calibration;
        self.calibration = calibration;
        self.k = calibration.intrinsics;
        self.camera.calibration = calibration;
        self.rig.cameras[0].calibration = calibration;
        previous
    }

    /// Writes the whole map to `out` in the map file format (`docs/map-format.md`):
    /// the camera, the tags with their covariances, the keyframes with their
    /// poses, and the points that have a descriptor. Map work still queued (see
    /// [`FrameOutput::pending_map`]) is not in it. Reading the bytes back with
    /// [`LiveMapper::with_map`] gives a mapper with this map, and saving that
    /// mapper again gives the same bytes.
    pub fn save_map(&self, out: &mut impl std::io::Write) -> std::io::Result<()> {
        out.write_all(&self.map_file().encode())
    }

    /// A mapper that starts from a map read from `reader` (written by
    /// [`LiveMapper::save_map`]). The map's frame is the frame the mapper reports
    /// in. Its tags and keyframes are fixed and its points refine from new
    /// sightings, each held to its saved covariance as a prior. Frame numbers
    /// continue from the map's frame count, and the mapper relocalizes against
    /// the map's tags and descriptors before it bootstraps anything. The camera
    /// is the map's; `config` must have the map's image size and tag size.
    pub fn with_map(
        config: MapperConfig,
        reader: &mut impl std::io::Read,
    ) -> Result<Self, MapError> {
        let mut bytes = Vec::new();
        reader
            .read_to_end(&mut bytes)
            .map_err(|e| MapError::InvalidInput(format!("map file: read failed: {e}")))?;
        let file = MapFile::decode(&bytes)
            .map_err(|e| MapError::InvalidInput(format!("map file: {e}")))?;
        if (file.width as usize, file.height as usize) != (config.width, config.height) {
            return Err(MapError::InvalidInput(format!(
                "map file: built for {}x{} frames, the mapper runs at {}x{}",
                file.width, file.height, config.width, config.height
            )));
        }
        if file.tag_size_m != config.tag_size_m {
            return Err(MapError::InvalidInput(format!(
                "map file: tags of {} m, the mapper's are {} m",
                file.tag_size_m, config.tag_size_m
            )));
        }
        let mut this = Self::new(config, CameraSetup::Known(file.camera));
        this.calibration_info = file.calibration;
        let map = &mut this.map;
        map.created_unix_ns = file.created_unix_ns;
        map.creator = file.creator;
        map.loaded_frames = file.frame_count as usize;
        map.reference_from_map = file.reference_from_map;
        map.alignment = file.alignment;
        map.alignment_cov = file.alignment_covariance;
        map.reference_tag = file.reference_tag;
        map.walk = file.walk;
        for t in file.tags {
            map.tags.insert(t.id, (t.pose, t.placed as usize));
            map.tag_cov.insert(t.id, t.covariance);
            map.tag_refined.insert(t.id);
        }
        for k in file.keyframes {
            let frame = k.frame as usize;
            map.keyframes.push(frame);
            map.poses.insert(frame, k.pose);
            map.cov_of.insert(frame, k.covariance);
            keep_keyframe_bin(&mut map.keyframe_bins, &k.pose, &k.covariance);
        }
        for p in file.points {
            let id = map.points.len();
            map.points.push(MapPoint {
                id: id as u32,
                cell: NO_CELL,
                observations: p.observations,
                p: Point3 {
                    x: p.position[0],
                    y: p.position[1],
                    z: p.position[2],
                },
                created: p.created as usize,
                grey: p.grey,
                valid: true,
                confident: p.confident,
                covariance: p.covariance,
                prior: true,
                promoted: false,
                doubted: false,
            });
            map.map_desc
                .push_bytes(&p.descriptor)
                .map_err(MapError::internal)?;
            map.desc_point.push(id);
        }
        map.next_point_id = map.points.len() as u32;
        this.front.frame = file.frame_count as usize;
        Ok(this)
    }

    /// The map as file data: the state's map frame, with the points that have
    /// a descriptor renumbered in creation order.
    fn map_file(&self) -> MapFile {
        let map = &self.map;
        let mut row_of = vec![None; map.points.len()];
        for (row, &point) in map.desc_point.iter().enumerate() {
            if let Some(slot) = row_of.get_mut(point) {
                *slot = Some(row);
            }
        }
        let mut points = Vec::new();
        for id in by_id(&map.points) {
            let p = &map.points[id];
            let Some(row) = row_of[id] else { continue };
            if !p.valid {
                continue;
            }
            let mut descriptor = [0u8; 32];
            map.map_desc.row_bytes(row, &mut descriptor);
            points.push(FilePoint {
                position: [p.p.x, p.p.y, p.p.z],
                observations: p.observations,
                grey: p.grey,
                confident: p.confident,
                created: p.created as u64,
                covariance: p.covariance,
                descriptor,
            });
        }
        let keyframes = map
            .keyframes
            .iter()
            .filter(|f| map.keyframe_temp.binary_search(f).is_err())
            .filter_map(|&frame| {
                Some(FileKeyframe {
                    frame: frame as u64,
                    pose: *map.poses.get(&frame)?,
                    covariance: map.cov_of.get(&frame).unwrap_or_else(unknown_covariance),
                })
            })
            .collect();
        let tags = map
            .tags
            .iter()
            .map(|(&id, &(pose, placed))| FileTag {
                id,
                placed: placed as u64,
                pose,
                covariance: map.tag_cov.get(&id).copied().unwrap_or([[0.0; 6]; 6]),
            })
            .collect();
        MapFile {
            created_unix_ns: map.created_unix_ns,
            creator: map.creator.clone(),
            width: self.width as u32,
            height: self.height as u32,
            tag_size_m: self.side,
            camera: self.calibration,
            calibration: self.calibration_info,
            reference_from_map: map.reference_from_map,
            alignment: map.alignment,
            alignment_covariance: map.alignment_cov,
            reference_tag: map.reference_tag,
            walk: map.walk,
            frame_count: self.front.frame as u64,
            tags,
            keyframes,
            points,
        }
    }

    /// The frames this mapper holds past their tick, for tests: the tracker's
    /// previous frame first (when it holds one), then the frame of each
    /// commit the map budget left queued.
    #[doc(hidden)]
    pub fn held_frames(&self) -> Vec<&MapFrame> {
        let deferred = self.map.jobs.iter().filter_map(|job| match job {
            MapJob::Commit { deferred, .. } => deferred.as_ref(),
            _ => None,
        });
        self.front.prev.iter().chain(deferred).collect()
    }

    pub fn snapshot(&self) -> MapSnapshot {
        let mut out = MapSnapshot::empty(self.calibration_info, self.calibration, self.side);
        self.snapshot_fill(&mut out, &mut Vec::new());
        out
    }

    /// [`Self::snapshot`] into `out`, in the storage it has: a consumer that
    /// keeps its snapshot from one call to the next allocates nothing once
    /// the map stops growing.
    pub fn snapshot_into(&mut self, out: &mut MapSnapshot) {
        let mut order = std::mem::take(&mut self.map.snapshot_order);
        self.snapshot_fill(out, &mut order);
        self.map.snapshot_order = order;
    }

    fn snapshot_fill(&self, out: &mut MapSnapshot, order: &mut Vec<usize>) {
        let to_ref = self.map.reference_from_map;
        out.seq = self.map.seq;
        out.run_id = self.map.run_id;
        out.calibration = self.calibration_info;
        out.camera = self.calibration;
        out.tag_size_m = self.side;
        out.alignment = self.map.alignment;
        out.keyframes.clear();
        out.keyframes.extend(
            self.map
                .keyframes
                .iter()
                .copied()
                .filter(|f| self.map.keyframe_temp.binary_search(f).is_err()),
        );
        out.keyframe_poses.clear();
        out.keyframe_poses.extend(
            out.keyframes
                .iter()
                .filter_map(|&frame| Some((frame, *self.map.poses.get(&frame)?)))
                .map(|(frame, pose)| PosedFrame {
                    frame,
                    pose: to_reference(&to_ref, &pose),
                    sigma: posed_sigma(
                        &to_ref,
                        &self.map.alignment_cov,
                        &pose,
                        self.map.cov_of.get(&frame).as_ref(),
                    ),
                    keyframe: true,
                }),
        );
        let points = &mut out.points;
        points.clear();
        by_id_into(&self.map.points, order);
        for p in order.iter().map(|&i| &self.map.points[i]) {
            if p.shown() {
                let xyz = point_to_reference(&to_ref, p.p);
                points.ids.push(p.id);
                points
                    .xyz
                    .extend([xyz.x as f32, xyz.y as f32, xyz.z as f32]);
                points.observations.push(p.observations);
                points.grey.push(p.grey);
            }
        }
        out.tags.clear();
        out.tags.extend(
            self.map
                .tags
                .iter()
                .map(|(&id, &(pose, placed))| TagRecord {
                    id,
                    pose: to_reference(&to_ref, &pose),
                    placed,
                    covariance: tag_covariance_reference(
                        &to_ref,
                        &self.map.alignment_cov,
                        self.map.tag_cov.get(&id),
                    ),
                }),
        );
    }

    /// The intrinsics' sigma that pose covariances carry: see `pose_intrinsics_sigma`.
    fn pose_intrinsics(&self) -> IntrinsicsSigma {
        pose_intrinsics_sigma(
            self.calibration_info.estimated,
            self.map.online_sigma.or(self.map.online_fit_sigma),
            &self.calibration,
        )
    }

    /// Ends the run and returns the whole record, with the offline outputs
    /// (the refined trajectory, the map, the timings) that a replay writes.
    pub fn finish(mut self) -> MapRun {
        let ctx = MapCtx {
            calibration: self.calibration,
            camera: self.camera,
            k: self.k,
            side: self.side,
            width: self.width,
            height: self.height,
            ba_slice: BA_ITERATIONS,
            tag_iterations: TAG_MAP_ITERATIONS,
            warm: false,
        };
        self.front.revised.clear();
        self.map.stream.clear();
        if self.map.free_due {
            free_dead_points(&mut self.map);
        }
        run_map_jobs(&mut self.map, &mut self.front, &ctx, None, None).expect("map work finishes");
        let snap = self.snapshot();
        let points = by_id(&self.map.points)
            .map(|i| &self.map.points[i])
            .filter(|p| p.shown())
            .map(|p| PointRecord {
                id: p.id as usize,
                p: p.p,
                grey: p.grey,
                created: p.created,
            })
            .collect();
        MapRun {
            frames: self.front.frame,
            ba_ms: self.map.ba_ms,
            revised: self.front.revised,
            loop_closures: self.front.loop_closures,
            loop_edges: self.front.loop_edges,
            map_runs: self.map.map_runs,
            online_runs: self.map.online_runs,
            points_tracked: self.map.points.iter().filter(|p| p.valid).count(),
            points_culled: self
                .map
                .points
                .iter()
                .filter(|p| !p.valid && p.id != FREE_ID)
                .count(),
            points,
            trajectory: std::mem::take(&mut self.map.stream),
            tags: snap.tags,
            evidence: self.front.evidence,
            failures: self.front.failures,
            relocalized: self.front.relocalized,
            calibration: self.calibration_info,
            camera: self.calibration,
            tag_size_m: self.side,
            width: self.width,
            height: self.height,
        }
    }
}
/// One online calibration refinement, for the run record.
#[derive(Clone, Debug)]
pub struct OnlineRun {
    pub frame: usize,
    /// Milliseconds of the refinement.
    pub ms: f64,
    pub calibration: CameraCalibration,
    /// RMS corner error of the refinement, pixels.
    pub rms_px: f64,
    /// Tag views and keyframes the refinement used.
    pub views: usize,
    pub keyframes: usize,
}

/// Fuses the refinement `fit` with the calibration the map has, by inverse
/// variance: each intrinsic moves by its share of the precision of the two
/// estimates (`prior` is the 1-sigma of the current intrinsics, or the fit's
/// own sigma before the first move). The lens follows the refinement. Returns
/// the calibration to apply and the posterior 1-sigma, which is the next prior.
fn fuse_calibration(
    current: &CameraCalibration,
    fit: &OnlineRefinement,
    sigma: &IntrinsicsSigma,
    prior: Option<&IntrinsicsSigma>,
) -> (CameraCalibration, IntrinsicsSigma) {
    let prior = prior.copied().unwrap_or(*sigma);
    let share = |p: f64, f: f64| (p * p) / (p * p + f * f);
    let posterior = |p: f64, f: f64| (1.0 / (1.0 / (p * p) + 1.0 / (f * f))).sqrt();
    let (a, b) = (current.intrinsics, fit.calibration.intrinsics);
    let (wx, wy) = (share(prior.fx, sigma.fx), share(prior.fy, sigma.fy));
    let (wu, wv) = (share(prior.cx, sigma.cx), share(prior.cy, sigma.cy));
    let mut out = fit.calibration;
    out.intrinsics = CameraIntrinsics {
        fx: a.fx + wx * (b.fx - a.fx),
        fy: a.fy + wy * (b.fy - a.fy),
        cx: a.cx + wu * (b.cx - a.cx),
        cy: a.cy + wv * (b.cy - a.cy),
        skew: a.skew,
    };
    let posterior_sigma = IntrinsicsSigma {
        fx: posterior(prior.fx, sigma.fx),
        fy: posterior(prior.fy, sigma.fy),
        cx: posterior(prior.cx, sigma.cx),
        cy: posterior(prior.cy, sigma.cy),
        // The distortion sigmas carry over; the posterior is diagonal, so
        // an input's correlations are not propagated here.
        distortion: sigma.distortion,
        covariance: None,
    };
    (out, posterior_sigma)
}

/// Solves a 3x3 linear system by Cramer's rule.
fn solve3(a: [[f64; 3]; 3], b: [f64; 3]) -> Option<[f64; 3]> {
    let det = |m: [[f64; 3]; 3]| {
        m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
    };
    let d = det(a);
    if d.abs() < 1e-18 {
        return None;
    }
    let mut out = [0.0; 3];
    for (col, value) in out.iter_mut().enumerate() {
        let mut m = a;
        for r in 0..3 {
            m[r][col] = b[r];
        }
        *value = det(m) / d;
    }
    Some(out)
}

/// Re-triangulates every tracked point under `calibration`, from its
/// sightings and the poses they were seen at: the point nearest the sight
/// rays in the least-squares sense. A point more than 8 px off one of its
/// sightings is no longer shown; one more than 2 px off loses its confidence.
/// (After the intrinsics move, the old positions no longer fit the sightings.)
fn reanchor_points(
    points: &mut [MapPoint],
    tracks: &mut [Track],
    poses: &FrameVec<Se3Transform>,
    calibration: &CameraCalibration,
    dirty: &mut Vec<usize>,
) {
    for t in tracks.iter_mut() {
        let Some(p) = t.point else { continue };
        let mut normal = [[0.0f64; 3]; 3];
        let mut rhs = [0.0f64; 3];
        let mut n = 0usize;
        for o in &t.obs {
            let Some(pose) = poses.get(&(o.frame as usize)) else {
                continue;
            };
            let Some(q) = unproject_pixel(o.px(), calibration) else {
                continue;
            };
            let w = apply(
                pose,
                Point3 {
                    x: q.x,
                    y: q.y,
                    z: 1.0,
                },
            );
            let c = [pose.translation.x, pose.translation.y, pose.translation.z];
            let dir = [w.x - c[0], w.y - c[1], w.z - c[2]];
            let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
            if len < 1e-12 {
                continue;
            }
            let d = [dir[0] / len, dir[1] / len, dir[2] / len];
            // The projector off the ray: (I - d d^T)(X - c) = 0 for the point.
            for r in 0..3 {
                for k in 0..3 {
                    let m = f64::from(u8::from(r == k)) - d[r] * d[k];
                    normal[r][k] += m;
                    rhs[r] += m * c[k];
                }
            }
            n += 1;
        }
        let Some([x, y, z]) = (if n >= 2 { solve3(normal, rhs) } else { None }) else {
            points[p].valid = false;
            dirty.push(p);
            t.point = None;
            continue;
        };
        let point = Point3 { x, y, z };
        let mut worst = 0.0f64;
        for o in &t.obs {
            let Some(pose) = poses.get(&(o.frame as usize)) else {
                continue;
            };
            let in_camera = apply(&se3_inverse(*pose), point);
            let e = if in_camera.z <= 0.15 {
                f64::INFINITY
            } else {
                project_camera_point(in_camera, *calibration).map_or(f64::INFINITY, |q| {
                    let px = o.px();
                    ((q.u - px.u).powi(2) + (q.v - px.v).powi(2)).sqrt()
                })
            };
            worst = worst.max(e);
        }
        points[p].p = point;
        dirty.push(p);
        if worst >= 8.0 {
            points[p].valid = false;
            t.point = None;
        } else if worst >= 2.0 {
            points[p].confident = false;
            points[p].promoted = false;
            points[p].doubted = true;
        }
    }
}

/// The keyframes of the map as the online refinement takes them (those with
/// a pose and sightings), refined from `calibration`; with `covariance`, the
/// intrinsics' 1-sigma comes with it.
#[allow(clippy::too_many_arguments)]
fn online_fit(
    calibration: &CameraCalibration,
    side: f64,
    reference_tag: u32,
    keyframes: &[usize],
    sightings: &SortedFrames<Vec<Sighting>>,
    poses: &FrameVec<Se3Transform>,
    width: usize,
    height: usize,
    covariance: bool,
    previous: Option<&OnlineRefinement>,
    iterations: u32,
) -> Option<OnlineRefinement> {
    let frames: Vec<OnlineFrame> = keyframes
        .iter()
        .filter_map(|&f| {
            let reference_from_camera = *poses.get(&f)?;
            let seen = sightings.get(&f)?;
            Some(OnlineFrame {
                frame: f,
                reference_from_camera,
                tags: seen
                    .iter()
                    .map(|s| TagCorners {
                        id: s.id,
                        corners: s.corners,
                    })
                    .collect(),
            })
        })
        .collect();
    let mut config = OnlineRefineConfig::new(width as f64, height as f64);
    config.covariance = covariance;
    config.max_iterations = iterations;
    match previous {
        Some(previous) => {
            refine_online_from(calibration, side, reference_tag, &frames, config, previous).ok()
        }
        None => refine_online(calibration, side, reference_tag, &frames, config).ok(),
    }
}

/// Whether a refinement's calibration is plausible next to the one it started
/// from: principal point within 30 px, focal lengths within 3 %, each
/// distortion coefficient within 0.5. A refinement outside these bounds (a
/// keyframe set too small to pin the lens) is dropped with its poses and tags.
fn calibration_plausible(new: &CameraCalibration, old: &CameraCalibration) -> bool {
    let (a, b) = (new.intrinsics, old.intrinsics);
    let d = new.distortion;
    (a.cx - b.cx).abs() < 30.0
        && (a.cy - b.cy).abs() < 30.0
        && (a.fx / b.fx - 1.0).abs() < 0.03
        && (a.fy / b.fy - 1.0).abs() < 0.03
        && [d.k1, d.k2, d.k3, d.k4].iter().all(|k| k.abs() < 0.5)
}

/// Whether a plausible refinement moved the calibration by more than a
/// pixel-level step.
fn calibration_moved(new: &CameraCalibration, old: &CameraCalibration) -> bool {
    let (a, b) = (new.intrinsics, old.intrinsics);
    (a.cx - b.cx).hypot(a.cy - b.cy) > 0.1
        || (a.fx - b.fx).abs() > 5e-4 * b.fx
        || (a.fy - b.fy).abs() > 5e-4 * b.fy
        || (new.distortion.k1 - old.distortion.k1).abs() > 5e-4
}

/// One step of the map work, run in order by [`run_map_jobs`].
enum MapJob {
    /// The solved pose's commit: poses, new tags and points, descriptors, and
    /// the keyframe entry when the frame is one.
    Commit {
        frame: usize,
        committed: Box<Committed>,
        sightings: Vec<Sighting>,
        /// The frame when the job outlived its tick (a map budget): a share
        /// of a held frame ([`FrameInput::held`]), else a copy of the frame's
        /// luma; `None` while the job is on its own tick, which reads the
        /// caller's frame in place.
        deferred: Option<MapFrame>,
    },
    /// The keyframe window's graph.
    WindowBuild { frame: usize },
    /// One slice of the window's solve.
    WindowSolve { frame: usize },
    /// The window's results: poses, points and the cull.
    WindowApply { frame: usize },
    /// The tag map's optimization, when due.
    TagMap { frame: usize },
    /// One incremental LM slice of an active tag-map optimization.
    TagMapStep { frame: usize },
}

/// The map work of one frame: queues its steps, then runs the queue within the
/// budget (all of it when there is none).
fn map_work(
    map: &mut MapState,
    front: &mut FrontEnd,
    inputs: MapInputs<'_>,
    budget: Option<Duration>,
) -> Result<Option<CameraCalibration>, BoxError> {
    let MapInputs {
        frame,
        current,
        held,
        sightings,
        committed,
        ctx,
    } = inputs;
    // Dead slots found on the last keyframe's tick are freed here, before
    // this frame's commit can take a slot: nothing in between reads them
    // (every reader skips invalid points), so the slots and outputs are the
    // same as freeing them there.
    if map.free_due {
        let t_free = StageLog::start("point free");
        free_dead_points(map);
        front.stages.add(frame, "point free", t_free);
    }
    if budget.is_some() {
        if let Some(committed) = committed {
            let committed = match map.spare_committed.pop() {
                Some(mut spare) => {
                    *spare = committed;
                    spare
                }
                None => Box::new(committed),
            };
            map.jobs.push_back(MapJob::Commit {
                frame,
                committed,
                sightings,
                deferred: None,
            });
            if frame.is_multiple_of(KEYFRAME_EVERY) {
                map.jobs.push_back(MapJob::WindowBuild { frame });
                for _ in 0..BA_ITERATIONS {
                    map.jobs.push_back(MapJob::WindowSolve { frame });
                }
                map.jobs.push_back(MapJob::WindowApply { frame });
            }
        } else {
            front.spare_sightings.push(sightings);
        }
        map.jobs.push_back(MapJob::TagMap { frame });
        run_map_jobs(map, front, &ctx, budget, Some(current))?;
        // A commit the budget left queued reads this frame on a later tick: it
        // holds another share of a held frame, and only a borrowed frame is
        // copied (its luma, the only level a commit reads).
        for job in &mut map.jobs {
            if let MapJob::Commit { deferred, .. } = job
                && deferred.is_none()
            {
                *deferred = Some(match held {
                    Some(held) => held.share(),
                    None => {
                        let view = BorrowedLuma::from_frame_ref(current)?;
                        MapFrame::Lease(copy_grey(view, front.pools.level(0)?, frame)?)
                    }
                });
            }
        }
        return Ok(map.pending_calibration.take());
    }

    // Unbudgeted live path: run `Commit` on its own frame (zero deferred frame
    // holds/copies) and deterministically spread steady-state `window BA`
    // across the `KEYFRAME_EVERY` ticks between keyframes, keeping `TagMap`
    // off `WindowBuild` ticks.
    let committed_now = committed.is_some();
    if let Some(committed) = committed {
        commit_job(map, front, &ctx, frame, committed, sightings, current)?;
    } else {
        front.spare_sightings.push(sightings);
    }
    let tag_queued = map.rig_views.solve_active()
        || map
            .jobs
            .iter()
            .any(|j| matches!(j, MapJob::TagMap { .. } | MapJob::TagMapStep { .. }));
    let tag_due = !tag_queued
        && tag_map_due(
            &map.tags,
            &map.tag_refined,
            &map.keyframes,
            &front.keyframe_sightings,
            frame,
        );
    if committed_now && frame.is_multiple_of(KEYFRAME_EVERY) {
        // Finish any previous window adjustment still in flight before building
        // the next window's graph (preserving any queued `TagMap` / `TagMapStep`).
        let mut deferred_tag: Option<MapJob> = None;
        while let Some(job) = map.jobs.pop_front() {
            match job {
                MapJob::WindowSolve { frame: ba_frame } => {
                    window_solve(map, front, &ctx, ba_frame)?;
                }
                MapJob::WindowApply { frame: ba_frame } => {
                    window_apply(map, front, &ctx, ba_frame)?;
                    budget_points(map, front, ba_frame)?;
                    drop_temporary_keyframes(map, front, ba_frame);
                    bound_history(map, front, ba_frame);
                }
                job @ (MapJob::TagMap { .. } | MapJob::TagMapStep { .. }) => {
                    deferred_tag = Some(job);
                }
                other => {
                    map.jobs.push_front(other);
                    break;
                }
            }
        }
        if let Some(job) = deferred_tag {
            // An active/pending `TagMap` gets priority over starting a fresh
            // window BA on this keyframe so it finishes in 3-4 ticks without
            // queuing a BA backlog onto the next keyframe.
            let (done, cal) = match job {
                MapJob::TagMap { frame: tf } | MapJob::TagMapStep { frame: tf } => {
                    tag_map_slice(map, front, &ctx, tf, TAG_MAP_SLICE_ITERS)?
                }
                _ => (true, None),
            };
            if let Some(c) = cal {
                map.pending_calibration = Some(c);
            }
            if !done && let MapJob::TagMap { frame: tf } | MapJob::TagMapStep { frame: tf } = job {
                map.jobs.push_front(MapJob::TagMapStep { frame: tf });
            }
        } else {
            window_build(map, front, &ctx, frame)?;
            if map.ba_left > 0 && map.ba_poses.len() >= BA_SLICE_MIN_KEYFRAMES {
                let slices = (KEYFRAME_EVERY - 1).max(1) as u32;
                for _ in 0..slices {
                    map.jobs.push_back(MapJob::WindowSolve { frame });
                }
                map.jobs.push_back(MapJob::WindowApply { frame });
            } else {
                while map.ba_left > 0 {
                    window_solve(map, front, &ctx, frame)?;
                }
                window_apply(map, front, &ctx, frame)?;
                budget_points(map, front, frame)?;
                drop_temporary_keyframes(map, front, frame);
                bound_history(map, front, frame);
            }
            if tag_due {
                map.jobs.push_back(MapJob::TagMap { frame });
            }
        }
    } else {
        if tag_due {
            map.jobs.push_back(MapJob::TagMap { frame });
        }
        if let Some(job) = map.jobs.pop_front() {
            match job {
                MapJob::WindowSolve { frame: ba_frame } => {
                    window_solve(map, front, &ctx, ba_frame)?;
                    if map.ba_left == 0 {
                        while matches!(
                            map.jobs.front(),
                            Some(MapJob::WindowSolve { frame: f }) if *f == ba_frame
                        ) {
                            map.jobs.pop_front();
                        }
                        if matches!(
                            map.jobs.front(),
                            Some(MapJob::WindowApply { frame: f }) if *f == ba_frame
                        ) {
                            map.jobs.pop_front();
                            window_apply(map, front, &ctx, ba_frame)?;
                            budget_points(map, front, ba_frame)?;
                            drop_temporary_keyframes(map, front, ba_frame);
                            bound_history(map, front, ba_frame);
                        }
                    }
                }
                MapJob::WindowApply { frame: ba_frame } => {
                    window_apply(map, front, &ctx, ba_frame)?;
                    budget_points(map, front, ba_frame)?;
                    drop_temporary_keyframes(map, front, ba_frame);
                    bound_history(map, front, ba_frame);
                }
                MapJob::TagMap { frame: tf } | MapJob::TagMapStep { frame: tf } => {
                    let (done, cal) = tag_map_slice(map, front, &ctx, tf, TAG_MAP_SLICE_ITERS)?;
                    if let Some(c) = cal {
                        map.pending_calibration = Some(c);
                    }
                    if !done {
                        map.jobs.push_front(MapJob::TagMapStep { frame: tf });
                    }
                }
                other => {
                    map.jobs.push_front(other);
                }
            }
        }
    }
    Ok(map.pending_calibration.take())
}

/// Runs queued map steps in order. With a budget, steps run until it is spent
/// (at least one always runs); the queue is drained further than that when too
/// many frames' commits wait, since each holds its frame.
fn run_map_jobs(
    map: &mut MapState,
    front: &mut FrontEnd,
    ctx: &MapCtx,
    budget: Option<Duration>,
    tick_frame: Option<FrameRef<'_>>,
) -> Result<(), BoxError> {
    let start = Instant::now();
    let mut first = true;
    while let Some(job) = map.jobs.front() {
        let _ = job;
        let commits = map
            .jobs
            .iter()
            .filter(|j| matches!(j, MapJob::Commit { .. }))
            .count();
        let spent = budget.is_some_and(|b| start.elapsed() >= b);
        if !first && spent && commits <= MAX_QUEUED_COMMITS {
            break;
        }
        first = false;
        let Some(job) = map.jobs.pop_front() else {
            break;
        };
        match job {
            MapJob::Commit {
                frame,
                committed,
                sightings,
                deferred,
            } => {
                let deferred_read = deferred.as_ref().map(MapFrame::read).transpose()?;
                let current = deferred_read
                    .as_ref()
                    .map(MapFrameRead::frame_ref)
                    .or(tick_frame)
                    .ok_or("a queued commit without its frame")?;
                let value = *committed;
                map.spare_committed.push(committed);
                commit_job(map, front, ctx, frame, value, sightings, current)?;
            }
            MapJob::WindowBuild { frame } => window_build(map, front, ctx, frame)?,
            MapJob::WindowSolve { frame } => window_solve(map, front, ctx, frame)?,
            MapJob::WindowApply { frame } => {
                window_apply(map, front, ctx, frame)?;
                budget_points(map, front, frame)?;
                drop_temporary_keyframes(map, front, frame);
                bound_history(map, front, frame);
            }
            MapJob::TagMap { frame } | MapJob::TagMapStep { frame } => {
                let (_, cal) = tag_map_slice(map, front, ctx, frame, u32::MAX)?;
                if let Some(c) = cal {
                    map.pending_calibration = Some(c);
                }
            }
        }
    }
    Ok(())
}

/// The cosine of the angle at `point` between the centres of cameras `a`
/// and `b` (map-from-camera poses).
fn cos_parallax(point: Point3, a: &Se3Transform, b: &Se3Transform) -> f64 {
    let dir = |c: &Se3Transform| {
        let (x, y, z) = (
            point.x - c.translation.x,
            point.y - c.translation.y,
            point.z - c.translation.z,
        );
        let n = (x * x + y * y + z * z).sqrt();
        [x / n, y / n, z / n]
    };
    let (da, db) = (dir(a), dir(b));
    da[0] * db[0] + da[1] * db[1] + da[2] * db[2]
}

/// Whether `point` is seen from `a` and `b` well enough to show: at least
/// 5 degrees of parallax, and within 6 m of both.
fn wide_view(point: Point3, a: &Se3Transform, b: &Se3Transform) -> bool {
    let near = |c: &Se3Transform| {
        let z = apply(&se3_inverse(*c), point).z;
        z > 0.0 && z <= 6.0
    };
    cos_parallax(point, a, b) <= (5.0f64).to_radians().cos() && near(a) && near(b)
}

fn commit_job(
    map: &mut MapState,
    front: &mut FrontEnd,
    ctx: &MapCtx,
    frame: usize,
    committed: Committed,
    sightings: Vec<Sighting>,
    current: FrameRef<'_>,
) -> Result<(), BoxError> {
    let FrontEnd {
        ref mut tracks,
        ref mut keyframe_sightings,
        ref mut tag_views,
        ref mut stages,
        ref mut brief,
        ref mut pending_desc,
        ref mut described,
        ref mut row,
        ..
    } = *front;
    let MapState {
        ref mut tags,
        ref mut tag_cov,
        ref mut tag_refined,
        ref mut pending,
        ref mut points,
        ref mut next_point_id,
        ref mut unsettled,
        ref mut free,
        ref mut poses,
        ref mut keyframes,
        ref mut keyframe_temp,
        ref mut keyframe_bins,
        ref mut map_desc,
        ref mut desc_point,
        ref mut cov_of,
        ref mut walk,
        ref step_cov,
        ref mut delta,
        ref mut stream,
        revision,
        ref reference_from_map,
        ref alignment_cov,
        ref mut dirty_poses,
        ref mut dirty_points,
        ref mut dirty_tags,
        ..
    } = *map;
    let MapCtx {
        calibration,
        k,
        side,
        width,
        height,
        ..
    } = *ctx;
    let t_map = StageLog::start("map update");
    let image = BorrowedLuma::from_frame_ref(current)?;
    let pose = committed.pose;
    poses.insert(frame, pose);
    dirty_poses.push(frame);
    // The pose's covariance is stored in the library's convention (see
    // `left_perturbation_covariance`); the export only moves it to the reference.
    // The step is a right perturbation of the committed camera pose: in the
    // map frame it is the left perturbation `Ad(pose) step`.
    let step = se3_adjoint_covariance(pose, step_cov);
    *walk = add_covariance(walk, &step);
    // A frame that sees no mapped tag is posed by features alone, against
    // map points that carry their own error (triangulated from far or flip-
    // prone poses): a translation floor of `FEATURE_MAP_FLOOR_M` for those.
    let anchored = sightings.iter().any(|s| tags.contains_key(&s.id));
    let mut local = map_floor(left_perturbation_covariance(&pose, &committed.cov));
    if !anchored && local != unknown_covariance() {
        for (i, row) in local.iter_mut().enumerate().skip(3) {
            row[i] += FEATURE_MAP_FLOOR_M * FEATURE_MAP_FLOOR_M;
        }
    }
    cov_of.insert(frame, local);
    let keyframe = frame.is_multiple_of(KEYFRAME_EVERY);
    let kept = keyframe
        && admit_keyframe(
            keyframe_bins,
            &pose,
            &local,
            sightings
                .iter()
                .any(|s| !tags.contains_key(&s.id) && side_px(&s.corners) >= TAG_PLACE_MIN_SIDE_PX),
        );
    stream_pose(
        stream,
        revision,
        reference_from_map,
        alignment_cov,
        frame,
        &pose,
        cov_of.get(&frame).as_ref(),
        kept,
    );
    // New tags: placed from six posed sightings at once. Each
    // sighting's camera is one camera of a "rig" whose frame is the
    // reference frame, and the tag is the one known tag at the
    // identity: the solved rig pose is the tag's pose seen from the
    // reference frame (`tag_from_reference`), fitted to every
    // sighting together with RANSAC over them.
    for s in &sightings {
        if tags.contains_key(&s.id) || side_px(&s.corners) < TAG_PLACE_MIN_SIDE_PX {
            continue;
        }
        let seen = pending.entry(s.id).or_default();
        if seen
            .last()
            .is_some_and(|(p, _)| distance(p.translation, pose.translation) < 0.02)
        {
            continue;
        }
        seen.push((pose, s.corners));
        if seen.len() < 6 {
            continue;
        }
        let cameras: Vec<RigCamera> = seen
            .iter()
            .map(|(reference_from_camera, _)| {
                RigCamera::new(calibration, se3_inverse(*reference_from_camera))
            })
            .collect();
        let sighting_rig = Rig::new(cameras);
        let observations: Vec<RigTagObservation> = seen
            .iter()
            .enumerate()
            .map(|(camera, (_, corners))| RigTagObservation {
                camera,
                tag: TagCorners {
                    id: s.id,
                    corners: *corners,
                },
            })
            .collect();
        let single = KnownTagPoses::new(vec![KnownTag {
            id: s.id,
            side,
            reference_from_tag: se3_identity(),
            placement: None,
        }]);
        let mut fit = RigPoseEstimate::default();
        let mut placer = RigPoseSolver::new(RigPoseConfig {
            min_inlier_tags: 4,
            ..RigPoseConfig::default()
        });
        if placer.solve_into(
            &observations,
            &sighting_rig,
            &single,
            frame as u64,
            &mut fit,
        ) && fit.rms_px < 2.0
        {
            tags.insert(s.id, (se3_inverse(fit.pose.reference_from_rig), frame));
            tag_cov.insert(s.id, add_covariance(&fit.pose.covariance, walk));
            let pos_var = fit.pose.covariance[3][3]
                .max(fit.pose.covariance[4][4])
                .max(fit.pose.covariance[5][5]);
            if pos_var <= TAG_REFINED_POS_STD_M * TAG_REFINED_POS_STD_M {
                tag_refined.insert(s.id);
            }
            dirty_tags.push(s.id);
            pending.remove(&s.id);
        } else if seen.len() > 12 {
            thin_pending_sightings(seen);
        }
    }

    // A point triangulated on a narrow baseline is shown once its track's
    // sightings span the wide one (as a new triangulation would be), unless
    // a window adjustment found it off its sightings.
    for t in tracks.iter() {
        let Some(p) = t.point else { continue };
        let point = &points[p];
        if point.confident || point.promoted || point.doubted || !point.valid || !t.alive {
            continue;
        }
        if t.obs.last().map(|o| o.frame as usize) != Some(frame) {
            continue;
        }
        let Some(f0) = t
            .obs
            .iter()
            .map(|o| o.frame as usize)
            .find(|f| poses.contains_key(f))
        else {
            continue;
        };
        if wide_view(point.p, &poses[&f0], &pose) {
            points[p].promoted = true;
            dirty_points.push(p);
        }
    }
    // New points: tracks seen from two posed frames far enough apart.
    for t in tracks.iter_mut() {
        if !t.alive || t.point.is_some() || t.seen < 6 {
            continue;
        }
        let last = *t.obs.last().expect("observed");
        let (f1, p1) = (last.frame as usize, last.px());
        if f1 != frame {
            continue;
        }
        let Some((f0, p0)) = t
            .obs
            .iter()
            .map(|o| (o.frame as usize, o.px()))
            .find(|o| poses.contains_key(&o.0))
        else {
            continue;
        };
        let (a, b) = (poses[&f0], pose);
        if distance(a.translation, b.translation) < 0.04 {
            continue;
        }
        let (Some(r0), Some(r1)) = (
            unproject_pixel(p0, &calibration),
            unproject_pixel(p1, &calibration),
        ) else {
            continue;
        };
        let Ok(tri) = triangulate_point(projection(&a), projection(&b), r0, r1) else {
            continue;
        };
        if tri.mean_reprojection_error > 1.5 / k.fx {
            continue;
        }
        let point = tri.point;
        let (in_a, in_b) = (apply(&se3_inverse(a), point), apply(&se3_inverse(b), point));
        let range_ok =
            |p: Point3| p.z >= 0.15 && p.z <= 10.0 && (p.x * p.x + p.y * p.y + p.z * p.z) <= 100.0;
        if !range_ok(in_a) || !range_ok(in_b) {
            continue;
        }
        // Verify distorted-pixel reprojection on both triangulation endpoints
        // (normalized-ray `1.5 / fx` is ~4x looser near fisheye corners).
        let ep_ok = |in_cam: Point3, obs: PixelCoordinate| {
            project_camera_point(in_cam, calibration).is_some_and(|proj| {
                let (du, dv) = (proj.u - obs.u, proj.v - obs.v);
                du * du + dv * dv <= 2.25
            })
        };
        if !ep_ok(in_a, p0) || !ep_ok(in_b, p1) {
            continue;
        }
        if cos_parallax(point, &a, &b) > (3.0f64).to_radians().cos() {
            continue;
        }
        let confident = wide_view(point, &a, &b);
        let (x, y) = (p1.u as usize, p1.v as usize);
        let focal = 0.5 * (calibration.intrinsics.fx + calibration.intrinsics.fy);
        let point = MapPoint {
            id: *next_point_id,
            cell: NO_CELL,
            observations: 0,
            p: point,
            created: frame,
            grey: image.data()[y.min(height - 1) * image.stride() + x.min(width - 1)],
            valid: true,
            confident,
            covariance: triangulation_covariance(
                point,
                a.translation,
                in_a.z,
                distance(a.translation, b.translation),
                focal,
            ),
            prior: false,
            promoted: false,
            doubted: false,
        };
        // A freed slot first (see `free_dead_points`), else a new one.
        let slot = match free.pop() {
            Some(slot) => {
                points[slot as usize] = point;
                slot as usize
            }
            None => {
                points.push(point);
                points.len() - 1
            }
        };
        *next_point_id += 1;
        unsettled.push(slot as u32);
        t.point = Some(slot);
        dirty_points.push(slot);
        pending_desc.push(KeyPoint {
            x: p1.u as f32,
            y: p1.v as f32,
            size: 31.0,
            angle: -1.0,
            response: 0.0,
            octave: 0,
            class_id: slot as i32,
        });
    }
    if !pending_desc.is_empty() {
        brief.compute(
            BorrowedLuma::from_frame_ref(current)?,
            &mut *pending_desc,
            &mut *described,
        )?;
        for (k, kp) in pending_desc.iter().enumerate() {
            described.row_bytes(k, &mut *row);
            map_desc.push_bytes(&*row)?;
            desc_point.push(kp.class_id as usize);
        }
        pending_desc.clear();
    }

    stages.add(frame, "map update", t_map);
    if keyframe {
        keyframes.push(frame);
        if kept {
            delta.new_keyframes.push(frame);
        } else {
            keyframe_temp.push(frame);
        }
        tag_views.add(frame, &sightings);
        keyframe_sightings.insert(frame, sightings);
    } else {
        front.spare_sightings.push(sightings);
    }
    Ok(())
}

fn window_build(
    map: &mut MapState,
    front: &mut FrontEnd,
    ctx: &MapCtx,
    frame: usize,
) -> Result<(), BoxError> {
    let loaded_frames = map.loaded_frames;
    let FrontEnd {
        ref mut tracks,
        ref mut keyframe_sightings,
        ref mut stages,
        last_tag_frame,
        ..
    } = *front;
    let MapState {
        ref mut tags,
        ref mut points,
        ref mut poses,
        ref mut keyframes,
        ref mut ba_graph,
        ref mut solver,
        ref mut ba_poses,
        ref mut ba_points,
        ref mut dirty_points,
        ref mut ba_left,
        ref mut ba_max_iters,
        ref mut ba_built,
        ref mut ba_begun,
        ref mut ba_ms_run,
        ref tag_excess,
        ref tag_refined,
        ref mut window_scratch,
        ..
    } = *map;
    let MapCtx {
        calibration, side, ..
    } = *ctx;
    let WindowScratch {
        window,
        slots,
        seen_by,
        seen_points,
        tag_corners: tag_corner_ids,
        ..
    } = window_scratch;
    let ba_start = StageLog::start("BA graph");
    let feature_only = last_tag_frame.is_none_or(|t| frame.saturating_sub(t) > FEATURE_ONLY_FRAMES);
    let window_keyframes = if feature_only {
        FEATURE_WINDOW_KEYFRAMES
    } else {
        WINDOW_KEYFRAMES
    };
    window.clear();
    window.extend(keyframes.iter().rev().take(window_keyframes).rev().copied());
    *ba_built = window.len() >= 3;
    *ba_max_iters = if feature_only {
        BA_ITERATIONS
    } else {
        TAG_WINDOW_BA_ITERATIONS
    };
    *ba_left = if *ba_built { *ba_max_iters } else { 0 };
    if *ba_built {
        // Which window keyframes see each adjusted point (a bit per keyframe).
        slots.fill(window.iter().copied());
        let slots = &*slots;
        if seen_by.len() < points.len() {
            seen_by.resize(points.len(), 0);
        }
        for p in seen_points.drain(..) {
            seen_by[p] = 0;
        }
        for t in tracks.iter() {
            let Some(p) = t.point else { continue };
            let mask = slots
                .candidates(&t.obs)
                .iter()
                .filter_map(|o| slots.slot(o.frame as usize))
                .fold(0u32, |m, k| m | (1 << k));
            if mask.count_ones() >= 2 {
                if seen_by[p] == 0 {
                    seen_points.push(p);
                }
                seen_by[p] |= mask;
            }
        }
        // A keyframe tied to the anchored ones by fewer than
        // `WINDOW_LINK_POINTS` points (the first after a loss, posed by
        // relocalization) would float with its points: it anchors what
        // follows it instead.
        let tag_seen = |f: usize| {
            keyframe_sightings
                .get(&f)
                .is_some_and(|seen| seen.iter().any(|s| tags.contains_key(&s.id)))
        };
        let mut anchored = 0u32;
        let mut fixed = 0u32;
        for (n, &f) in window.iter().enumerate() {
            let bit = 1u32 << n;
            let linked = seen_points
                .iter()
                .filter(|&&p| {
                    let m = seen_by[p];
                    m & bit != 0 && m & anchored != 0
                })
                .count();
            // The oldest keyframe anchors the window, and a loaded map's
            // keyframes are its fixed frame: their poses are known.
            if n == 0 || f < loaded_frames || (linked < WINDOW_LINK_POINTS && !tag_seen(f)) {
                fixed |= bit;
            }
            anchored |= bit;
        }
        ba_graph.clear();
        let graph = &mut *ba_graph;
        let cam = graph.add_camera(GraphCamera::at_body_origin(calibration));
        ba_poses.clear();
        for (n, &f) in window.iter().enumerate() {
            let id = graph.add_pose(poses[&f]);
            if fixed & (1 << n) != 0 {
                graph.set_pose_fixed(id, true)?;
            }
            ba_poses.push((f, id));
        }
        ba_points.clear();
        ba_points.resize(points.len(), None);
        let ba_pose = |f: usize| slots.slot(f).map(|k| ba_poses[k].1);
        for t in tracks.iter() {
            let Some(p) = t.point else { continue };
            let sightings = slots.candidates(&t.obs);
            let seen = sightings
                .iter()
                .filter(|o| slots.slot(o.frame as usize).is_some())
                .count();
            if seen < 2 {
                continue;
            }
            points[p].observations = seen.min(usize::from(u16::MAX)) as u16;
            dirty_points.push(p);
            let id = match ba_points[p] {
                Some(id) => id,
                None => {
                    let id = graph.add_landmark(points[p].p);
                    // A loaded point refines from new sightings, held to its
                    // saved covariance (a run's own points carry none).
                    if points[p].prior
                        && let Some(prior) = LandmarkPrior::from_covariance(
                            Timestamp::from_nanos(0),
                            points[p].p,
                            points[p].covariance,
                        )
                    {
                        graph.add_landmark_prior(id, prior, RobustLoss::Huber { delta: 2.0 })?;
                    }
                    ba_points[p] = Some(id);
                    id
                }
            };
            for o in sightings {
                let f = o.frame as usize;
                let Some(pose) = ba_pose(f) else {
                    continue;
                };
                graph.add_reprojection(
                    pose,
                    cam,
                    id,
                    PixelObservation::isotropic(Timestamp::from_nanos(f as i64), o.px(), 1.0),
                    RobustLoss::Huber { delta: 2.0 },
                )?;
            }
        }
        // The tags' corners, seen from every keyframe of the window,
        // all fixed: they hold the window's frame and scale, and the
        // map optimization below refines them.
        tag_corner_ids.clear();
        for (&id, (reference_from_tag, _)) in &*tags {
            let corners = square_object_corners(side);
            let mut ids = [LandmarkId(0); 4];
            for (c, l) in corners.into_iter().zip(&mut ids) {
                let at = apply(reference_from_tag, c);
                *l = graph.add_landmark(at);
                // Fixed: the multi-view placement and the map
                // optimization are the tag's best estimate, and
                // fixed tags hold the window's scale and frame.
                graph.set_landmark_fixed(*l, true)?;
            }
            tag_corner_ids.insert(id, ids);
        }
        for &f in &*window {
            let Some(seen) = keyframe_sightings.get(&f) else {
                continue;
            };
            for s in seen {
                if let Some(ids) = tag_corner_ids.get(&s.id) {
                    let sigma = if tag_refined.contains(&s.id) {
                        tag_corner_sigma(tag_excess, s.id)
                    } else {
                        UNREFINED_TAG_SIGMA_PX
                    };
                    for (px, &l) in s.corners.iter().zip(ids) {
                        graph.add_reprojection(
                            ba_pose(f).expect("window pose"),
                            cam,
                            l,
                            PixelObservation::isotropic(
                                Timestamp::from_nanos(f as i64),
                                *px,
                                sigma,
                            ),
                            RobustLoss::Huber { delta: 2.0 },
                        )?;
                    }
                }
            }
        }
        // Defer `solver.begin` onto the first `WindowSolve` slice for every
        // sliced window so graph construction and initial Jacobian linearization
        // never stack into a single keyframe-tick spike.
        if ctx.ba_slice == BA_SLICE_ITERS && ba_poses.len() >= BA_SLICE_MIN_KEYFRAMES {
            *ba_begun = false;
        } else {
            solver.begin(&*ba_graph, &window_config(*ba_max_iters));
            *ba_begun = true;
        }
        stages.add(frame, "BA graph", ba_start);
    } else {
        *ba_begun = false;
    }
    *ba_ms_run = ba_start.elapsed().as_secs_f64() * 1e3;
    Ok(())
}

/// Working storage of the window steps, kept across windows.
#[derive(Default)]
struct WindowScratch {
    window: Vec<usize>,
    slots: WindowSlots,
    /// Which window keyframes see each adjusted point (a bit per keyframe),
    /// indexed by point id; `seen_points` lists the nonzero entries to clear.
    seen_by: Vec<u32>,
    seen_points: Vec<usize>,
    /// Each tag's corner landmarks in the window graph.
    tag_corners: HashMap<u32, [LandmarkId; 4]>,
    inverses: Vec<Se3Transform>,
}

/// The window BA's solver settings: its iterations are the ones it runs
/// across the window's slices.
fn window_config(max_iterations: u32) -> SolverConfig {
    SolverConfig {
        max_iterations,
        relinearize_above: WINDOW_RELINEARIZE,
        ..SolverConfig::default()
    }
}

fn window_solve(
    map: &mut MapState,
    front: &mut FrontEnd,
    ctx: &MapCtx,
    frame: usize,
) -> Result<(), BoxError> {
    let FrontEnd { ref mut stages, .. } = *front;
    let MapState {
        ref mut ba_graph,
        ref mut solver,
        ref mut ba_left,
        ba_max_iters,
        ref mut ba_begun,
        ref mut ba_ms_run,
        ref jobs,
        ..
    } = *map;
    if *ba_left == 0 {
        return Ok(());
    }
    let cfg = window_config(ba_max_iters);
    let more_slices = jobs
        .iter()
        .filter(|j| matches!(j, MapJob::WindowSolve { frame: f } if *f == frame))
        .count();
    let solve_tick = StageLog::start("BA solve");
    if !*ba_begun {
        solver.begin(&*ba_graph, &cfg);
        *ba_begun = true;
        if ctx.ba_slice == BA_SLICE_ITERS && more_slices > 0 {
            *ba_ms_run += solve_tick.elapsed().as_secs_f64() * 1e3;
            stages.add(frame, "BA solve", solve_tick);
            return Ok(());
        }
    }
    // In sliced mode, balance peak per-tick cost across all 4 inter-keyframe
    // ticks: `kf+1` runs `solver.begin` (initial linearization), `kf+2` runs 1
    // full step (or 2 if partial), `kf+3` runs 1 full step (or up to 2..3 while
    // partial), and `kf+4` drains any remaining steps + apply.
    if ctx.ba_slice != BA_SLICE_ITERS {
        let n = (*ba_left).min(ctx.ba_slice);
        solver.resume(&mut *ba_graph, &cfg, n);
        *ba_left = if solver.finished() { 0 } else { *ba_left - n };
    } else if more_slices == 0 {
        let n = *ba_left;
        solver.resume(&mut *ba_graph, &cfg, n);
        *ba_left = 0;
    } else {
        // Balance per-tick BA cost across `kf+2`, `kf+3`, `kf+4`: early
        // iterations relinearize the full graph (~0.8-1.0 ms each) while later
        // kept-Jacobian steps are ~0.25-0.35 ms each. Run 1 step on `kf+2`,
        // 2 on `kf+3`, and drain the last <=3 cheap steps + apply on `kf+4`
        // for 6-iter tag windows (and 2+3+3 for 8-iter feature-only windows).
        let max_iters = match more_slices {
            2 => {
                if *ba_left <= 6 {
                    1
                } else {
                    2
                }
            }
            1 => {
                if *ba_left <= 6 {
                    2
                } else {
                    3
                }
            }
            _ => 2,
        };
        let mut done = 0u32;
        while done < max_iters && *ba_left > 0 {
            solver.resume(&mut *ba_graph, &cfg, 1);
            done += 1;
            *ba_left = if solver.finished() { 0 } else { *ba_left - 1 };
            if *ba_left == 0 || (more_slices == 1 && !solver.last_step_partial() && *ba_left <= 4) {
                break;
            }
        }
    }
    *ba_ms_run += solve_tick.elapsed().as_secs_f64() * 1e3;
    stages.add(frame, "BA solve", solve_tick);
    Ok(())
}

/// A tag corner's pixel sigma in the window adjustment: the corner noise and
/// the tag's placement excess, in quadrature.
fn tag_corner_sigma(excess: &BTreeMap<u32, f64>, id: u32) -> f64 {
    let extra = excess.get(&id).copied().unwrap_or(0.0);
    (TAG_CORNER_SIGMA_PX * TAG_CORNER_SIGMA_PX + extra).sqrt()
}

/// Updates each tag's placement excess from the window's sightings: the
/// corners' residual variance against the adjusted poses, beyond the corner
/// noise, as a running mean. A tag whose layout placement disagrees with the
/// images keeps its residuals, so its excess grows and its corners weigh less.
fn update_tag_excess(
    excess: &mut BTreeMap<u32, f64>,
    tags: &BTreeMap<u32, (Se3Transform, usize)>,
    poses: &FrameVec<Se3Transform>,
    window: &[(usize, PoseId)],
    sightings: &SortedFrames<Vec<Sighting>>,
    camera: &RigCamera,
    side: f64,
) {
    let corners = square_object_corners(side);
    for &(f, _) in window {
        let (Some(pose), Some(seen)) = (poses.get(&f), sightings.get(&f)) else {
            continue;
        };
        let inverse = se3_inverse(*pose);
        for s in seen {
            let Some((reference_from_tag, _)) = tags.get(&s.id) else {
                continue;
            };
            let mut squared = 0.0;
            let mut n = 0;
            for (c, px) in corners.iter().zip(&s.corners) {
                let in_camera = apply(&inverse, apply(reference_from_tag, *c));
                let Some(q) = camera.project(in_camera) else {
                    continue;
                };
                squared += (q.u - px.u).powi(2) + (q.v - px.v).powi(2);
                n += 1;
            }
            if n < corners.len() {
                continue;
            }
            // Per axis: the corner noise's expectation is TAG_CORNER_SIGMA_PX squared.
            let variance = squared / (2.0 * n as f64);
            let sample = (variance - TAG_CORNER_SIGMA_PX * TAG_CORNER_SIGMA_PX).max(0.0);
            let running = excess.entry(s.id).or_insert(0.0);
            *running += TAG_EXCESS_WEIGHT * (sample - *running);
            *running = running.min(TAG_EXCESS_MAX_PX2);
        }
    }
}

fn window_apply(
    map: &mut MapState,
    front: &mut FrontEnd,
    ctx: &MapCtx,
    frame: usize,
) -> Result<(), BoxError> {
    let FrontEnd {
        ref mut tracks,
        ref mut live,
        ref mut stages,
        ref mut revised,
        ref keyframe_sightings,
        ..
    } = *front;
    let MapState {
        ref tags,
        ref mut tag_excess,
        ref mut points,
        ref mut poses,
        ref mut ba_graph,
        ref mut ba_poses,
        ref mut ba_points,
        ref mut ba_ms,
        ref mut stream,
        ref mut revision,
        ref reference_from_map,
        ref mut dirty_poses,
        ref mut dirty_points,
        ref mut ba_left,
        ref mut ba_built,
        ref mut ba_begun,
        ref mut ba_ms_run,
        ref mut window_scratch,
        ..
    } = *map;
    let MapCtx { camera, side, .. } = *ctx;
    let WindowScratch {
        slots, inverses, ..
    } = window_scratch;
    let apply_tick = Instant::now();
    if *ba_built {
        let before_kf = poses.get(&frame).copied();
        let graph = &*ba_graph;
        for &(f, id) in &*ba_poses {
            if let Some(p) = graph.pose(id) {
                if let Some(old) = poses.get(&f) {
                    stream_move(stream, revision, reference_from_map, f, old, &p);
                }
                poses.insert(f, p);
                dirty_poses.push(f);
            }
        }
        // When BA finished across ticks after `frame`, propagate the rigid
        // keyframe correction to any subsequent frames and newly triangulated
        // points already committed so velocity prediction and 3D points stay
        // consistent in the adjusted frame.
        if let (Some(before), Some(after)) = (before_kf, poses.get(&frame).copied())
            && before != after
        {
            let corr = se3_compose(after, se3_inverse(before));
            let mut post_range: Option<(usize, usize)> = None;
            for l in live.iter_mut().rev() {
                if l.frame <= frame {
                    break;
                }
                let updated = se3_compose(corr, l.pose);
                if poses.contains_key(&l.frame) {
                    poses.insert(l.frame, updated);
                    dirty_poses.push(l.frame);
                    post_range = Some(match post_range {
                        Some((lo, hi)) => (lo.min(l.frame), hi.max(l.frame)),
                        None => (l.frame, l.frame),
                    });
                }
                l.pose = updated;
            }
            if let Some(range) = post_range {
                stream_correction(
                    stream,
                    revision,
                    reference_from_map,
                    range,
                    eidos_calibration::sim3_from_se3(corr),
                );
                for (i, pt) in points.iter_mut().enumerate() {
                    if pt.valid && pt.created > frame {
                        pt.p = apply(&corr, pt.p);
                        dirty_points.push(i);
                    }
                }
            }
        }
        for (p, id) in ba_points.iter().enumerate() {
            if let Some(v) = id.and_then(|id| graph.landmark(id)) {
                points[p].p = v;
                dirty_points.push(p);
            }
        }
        update_tag_excess(
            tag_excess,
            tags,
            poses,
            &*ba_poses,
            keyframe_sightings,
            &camera,
            side,
        );
        // Cull what the adjustment left behind a camera of the
        // window or more than 8 px off one of its sightings there;
        // anything more than 2 px off is no longer shown.
        slots.fill(ba_poses.iter().map(|&(f, _)| f));
        inverses.clear();
        inverses.extend(slots.frames.iter().map(|f| se3_inverse(poses[f])));
        for t in tracks.iter_mut() {
            let Some(p) = t.point else { continue };
            if ba_points.get(p).copied().flatten().is_none() {
                continue;
            }
            let point = points[p].p;
            let worst = slots
                .candidates(&t.obs)
                .iter()
                .filter_map(|o| slots.slot(o.frame as usize).map(|k| (k, o)))
                .map(|(k, o)| {
                    let px = o.px();
                    let in_camera = apply(&inverses[k], point);
                    if in_camera.z <= 0.15
                        || in_camera.z > 10.0
                        || (in_camera.x * in_camera.x
                            + in_camera.y * in_camera.y
                            + in_camera.z * in_camera.z)
                            > 100.0
                    {
                        return f64::INFINITY;
                    }
                    camera.project(in_camera).map_or(f64::INFINITY, |q| {
                        ((q.u - px.u).powi(2) + (q.v - px.v).powi(2)).sqrt()
                    })
                })
                .fold(0.0, f64::max);
            if worst >= 2.0 {
                points[p].confident = false;
                points[p].promoted = false;
                points[p].doubted = true;
                dirty_points.push(p);
            }
            if worst >= 8.0 {
                points[p].valid = false;
                dirty_points.push(p);
                t.point = None;
            }
        }
        if let Some(l) = live.iter_mut().rev().find(|l| l.frame == frame) {
            l.pose = poses[&frame];
            revised.push((frame, l.pose));
        }
    }
    *ba_built = false;
    *ba_left = 0;
    *ba_begun = false;
    let apply_ms = apply_tick.elapsed().as_secs_f64() * 1e3;
    let total = *ba_ms_run + apply_ms;
    *ba_ms_run = 0.0;
    ba_ms.push(total);
    stages.trace(frame, "BA apply", apply_ms);
    stages.add_ms(frame, "window BA", total);
    Ok(())
}

/// `MapPoint::cell` of a point that has not settled.
const NO_CELL: u64 = u64::MAX;
/// A budget cell's side, as the angle it spans from the camera that saw the
/// region's first settled point (so far cells are larger): about this many
/// pixels at the focal length of 566 px. Sides are rounded to powers of two
/// of `CELL_BASE_M`, so the cells of one level tile space.
const CELL_PX: f64 = 64.0;
const CELL_FOCAL_PX: f64 = 566.0;
const CELL_BASE_M: f64 = 0.01;
/// Settled points a budget cell keeps: as many as settled in it within
/// `CELL_OPEN_FRAMES` of its first (the density of its first visit), at most
/// `CELL_MAX` and at least `CELL_POINTS`. A point settling into a full cell
/// evicts the cell's least-observed one.
const CELL_POINTS: usize = 2;
const CELL_MAX: usize = 16;
const CELL_OPEN_FRAMES: usize = 300;
/// Budget cells made at setup per track the tracker keeps (it tops up to
/// 100 more; see `cell_pool`).
const CELL_POOL_PER_TRACK: usize = 6;

/// The budget cells whose storage is made at setup for a tracker of
/// `target_tracks` (see `MapState::cell_members`): every settled point was a
/// track's, and the recording's runs open up to 2.8 cells per track (983 at
/// the default 250 tracks), so this is about twice that.
fn cell_pool(target_tracks: usize) -> usize {
    CELL_POOL_PER_TRACK * (target_tracks + 100)
}
/// How far past a cell's face, as a share of its side, a settling point
/// joins that open cell rather than opening its own (see `settled_cell`).
const CELL_JOIN: f64 = 0.5;
/// Dead slots (evicted or culled points no track holds) that make
/// `budget_points` free them: at least this many, and at least an eighth of
/// the table.
const COMPACT_MIN: usize = 512;

/// The farthest a point may settle from the camera (see `budget_points`).
const FAR_POINT_M: f64 = 8.0;

/// A region's side: its cells share one level (see `budget_points`).
const REGION_M: f64 = 0.64;

/// The budget cell of a point at `p`, `depth` metres from the camera.
/// One budget cell: the frame it opened, the points it keeps and its
/// settled points' slots.
#[derive(Default)]
struct BudgetCell {
    opened: usize,
    budget: usize,
    members: Vec<u32>,
}

/// The cell level (side `CELL_BASE_M * 2^level`) for a point seen from
/// `depth` metres.
fn budget_level(depth: f64) -> u8 {
    let side = (depth.max(0.05) * CELL_PX / CELL_FOCAL_PX).max(CELL_BASE_M);
    (side / CELL_BASE_M).log2().round().clamp(0.0, 15.0) as u8
}

/// The key of the region (a cube of `REGION_M`) holding `p`.
fn region_key(p: Point3) -> u64 {
    let q = |x: f64| ((x / REGION_M).floor() as i64 as u64) & 0xf_ffff;
    (q(p.x) << 40) | (q(p.y) << 20) | q(p.z)
}

/// The key of the cell of `level` holding `p`.
fn budget_cell(p: Point3, level: u8) -> u64 {
    let level = i32::from(level);
    let side = CELL_BASE_M * f64::from(1u32 << level);
    // 20 bits a coordinate, wrapped: cells 2^20 sides apart share a key,
    // which only merges two far-apart cells' budgets.
    let q = |x: f64| ((x / side).floor() as i64 as u64) & 0xf_ffff;
    (u64::from(level as u32) << 60) | (q(p.x) << 40) | (q(p.y) << 20) | q(p.z)
}

/// The cell a point settling at `p` joins: its own cell when that is open,
/// else the open neighbour (of the 26 at `level`) whose cube lies nearest
/// `p` when it lies within `CELL_JOIN` of a side, else its own (a new cell).
/// A point of a mapped surface seen again lands within its triangulation
/// error of where the first visit's points settled; where that error carries
/// it over a cell face it joins the cell beyond instead of opening a new one,
/// so revisits do not scatter points into new cells around the surface.
fn settled_cell(cells: &HashMap<u64, BudgetCell>, p: Point3, level: u8) -> u64 {
    let own = budget_cell(p, level);
    if cells.contains_key(&own) {
        return own;
    }
    let side = CELL_BASE_M * f64::from(1u32 << level);
    let reach = CELL_JOIN * side;
    // Per axis, the offset to the neighbouring cube and the distance to it.
    let axis = |x: f64| {
        let f = x / side - (x / side).floor();
        [(-1.0, f * side), (0.0, 0.0), (1.0, (1.0 - f) * side)]
    };
    let (ax, ay, az) = (axis(p.x), axis(p.y), axis(p.z));
    let mut best: Option<(f64, u64)> = None;
    for &(dx, ex) in &ax {
        for &(dy, ey) in &ay {
            for &(dz, ez) in &az {
                if dx == 0.0 && dy == 0.0 && dz == 0.0 {
                    continue;
                }
                let d2 = ex * ex + ey * ey + ez * ez;
                if d2 > reach * reach || best.is_some_and(|(b, _)| b <= d2) {
                    continue;
                }
                let q = Point3 {
                    x: p.x + dx * side,
                    y: p.y + dy * side,
                    z: p.z + dz * side,
                };
                let key = budget_cell(q, level);
                if cells.contains_key(&key) {
                    best = Some((d2, key));
                }
            }
        }
    }
    best.map_or(own, |(_, key)| key)
}

/// Bounds the map's points per region, at keyframe time. A point that no
/// track holds and that is not in the window adjustment has left the live
/// map: it settles into a cell of space. Cells are sized by depth: the
/// first point to settle in a region (`REGION_M`) sets the region's level from
/// its distance to the camera (`budget_level`), and the region's later points
/// share it, so a region seen again from elsewhere keeps its cells. A cell
/// keeps the points its first visit left (those settled within
/// `CELL_OPEN_FRAMES` of its first, at most `CELL_MAX`, at least
/// `CELL_POINTS`); a point settling into a full cell evicts its
/// least-observed point that nothing uses (an invalid one first; on ties the
/// one not shown, then the oldest). So the first visit keeps its density and a
/// region seen again and again keeps a fixed number of points. A loaded map's
/// points are never evicted, and a point settling farther than `FAR_POINT_M`
/// from the camera is dropped. A point just past the face of an open cell
/// joins it rather than opening its own (`settled_cell`). An evicted point that was shown is removed from
/// the consumer's map; once enough slots are dead they are freed
/// (`free_dead_points`).
fn budget_points(map: &mut MapState, front: &mut FrontEnd, frame: usize) -> Result<(), BoxError> {
    let Some(&pose) = map.poses.get(&frame) else {
        return Ok(());
    };
    let t_budget = StageLog::start("point budget");
    let MapState {
        ref mut points,
        ref mut cells,
        ref mut cell_members,
        ref mut cells_beyond_pool,
        ref mut regions,
        ref mut unsettled,
        ref mut dead,
        ref mut dying,
        ref mut in_use,
        ref ba_points,
        ref mut reported,
        ref mut delta,
        ..
    } = *map;
    let n = points.len();
    in_use.clear();
    in_use.resize(n, false);
    for t in &front.tracks {
        if let Some(p) = t.point {
            in_use[p] = true;
        }
    }
    for (p, id) in ba_points.iter().enumerate().take(n) {
        if id.is_some() {
            in_use[p] = true;
        }
    }
    reported.resize(n, false);
    let mut k = 0;
    while k < unsettled.len() {
        let i = unsettled[k] as usize;
        if in_use[i] {
            k += 1;
            continue;
        }
        unsettled.swap_remove(k);
        if !points[i].valid {
            *dead += 1;
            continue;
        }
        let q = points[i].p;
        let t = pose.translation;
        let depth = ((q.x - t.x).powi(2) + (q.y - t.y).powi(2) + (q.z - t.z).powi(2)).sqrt();
        // A point settling farther than `FAR_POINT_M` from the camera is
        // dropped: at that depth its triangulation is mostly the error of
        // the ray directions, and such points scatter into new cells on
        // every visit.
        if depth > FAR_POINT_M {
            let q = &mut points[i];
            *dead += 1;
            dying.push(i as u32);
            q.valid = false;
            q.confident = false;
            q.promoted = false;
            if reported[i] {
                delta.removed_point_ids.push(q.id);
                reported[i] = false;
            }
            continue;
        }
        let level = *regions
            .entry(region_key(q))
            .or_insert_with(|| budget_level(depth));
        let key = settled_cell(cells, q, level);
        points[i].cell = key;
        let cell = cells.entry(key).or_insert_with(|| {
            // A cell holds at most `CELL_MAX` points and the one it adds
            // before it drops one: the setup pool's lists hold as many.
            let members = cell_members.pop().unwrap_or_else(|| {
                *cells_beyond_pool += 1;
                Vec::with_capacity(CELL_MAX + 1)
            });
            BudgetCell {
                opened: frame,
                members,
                ..BudgetCell::default()
            }
        });
        cell.members.push(i as u32);
        if frame <= cell.opened + CELL_OPEN_FRAMES {
            cell.budget = cell.budget.max(cell.members.len().min(CELL_MAX));
        }
        if cell.members.len() <= cell.budget.max(CELL_POINTS) {
            continue;
        }
        let victim = cell
            .members
            .iter()
            .enumerate()
            .filter(|&(_, &m)| !in_use[m as usize])
            .min_by_key(|&(_, &m)| {
                let q = &points[m as usize];
                (q.valid, q.observations, q.shown(), q.created)
            })
            .map(|(k, _)| k);
        if let Some(v) = victim {
            let m = cell.members.swap_remove(v) as usize;
            let q = &mut points[m];
            if q.valid {
                *dead += 1;
            }
            dying.push(m as u32);
            q.valid = false;
            q.confident = false;
            q.promoted = false;
            q.cell = NO_CELL;
            if reported[m] {
                delta.removed_point_ids.push(q.id);
                reported[m] = false;
            }
        }
    }
    // The table's length without the slots freed before: the dead slots are
    // freed once they are a share of it.
    if *dead >= COMPACT_MIN.max((n - map.free.len()) / 8) {
        map.free_due = true;
    }
    front.stages.add(frame, "point budget", t_budget);
    Ok(())
}

/// How far back the mapper holds every frame's pose and covariance: the
/// feature window's reach, twice over.
const POSE_REACH: usize = 2 * KEYFRAME_EVERY * FEATURE_WINDOW_KEYFRAMES;

/// Bounds the per-frame history, at keyframe time. Past `POSE_REACH` a
/// frame's pose is kept only where the mapper still reads it: a keyframe, the
/// last tag view (a loop closure's anchor), a track's first posed sighting (a
/// new point's triangulation), or a loaded map's frame. Past it a
/// covariance is kept only for a keyframe (saved maps carry them). The
/// consumer holds the whole trajectory from the stream (see
/// [`TrajectoryDelta`]).
/// One stored tag sighting: its id and corners as the detector gave them
/// (f32, so widening them back is exact).
#[derive(Clone, Copy, Debug)]
struct StoredSighting {
    id: u32,
    corners: [f32; 8],
}

impl StoredSighting {
    fn of(s: &Sighting) -> Self {
        let mut corners = [0.0f32; 8];
        for (k, c) in s.corners.iter().enumerate() {
            corners[2 * k] = c.u as f32;
            corners[2 * k + 1] = c.v as f32;
        }
        Self { id: s.id, corners }
    }

    fn sighting(&self) -> Sighting {
        Sighting {
            id: self.id,
            corners: std::array::from_fn(|k| PixelCoordinate {
                u: f64::from(self.corners[2 * k]),
                v: f64::from(self.corners[2 * k + 1]),
            }),
        }
    }
}

/// The tag sightings of every keyframe ever made, the window's temporary ones
/// included, for the tag map's refit: one flat log, frames ascending,
/// `starts[n]` the first of frame `n`'s sightings in `log`. The refit samples
/// it by stride, as it sampled the keyframes before keyframe admission, so it
/// sees the same views; the keyframes themselves keep their sightings only
/// while they are kept (see `drop_temporary_keyframes`).
#[derive(Debug, Default)]
struct TagViews {
    frames: BlockLog<usize>,
    starts: BlockLog<u32>,
    log: BlockLog<StoredSighting>,
}

impl TagViews {
    /// Logs a keyframe's sightings (an empty list too: the refit's stride
    /// counts every keyframe).
    fn add(&mut self, frame: usize, sightings: &[Sighting]) {
        self.frames.push(frame);
        self.starts.push(self.log.len() as u32);
        for s in sightings {
            self.log.push(StoredSighting::of(s));
        }
    }

    /// Calls `view` for the sightings of every `len / target`-th logged
    /// keyframe (every one when fewer than `2 * target`).
    fn sample(&self, target: usize, view: &mut impl FnMut(usize, &Sighting)) {
        let stride = (self.frames.len() / target).max(1);
        for n in (0..self.frames.len()).step_by(stride) {
            let end = if n + 1 < self.starts.len() {
                self.starts.get(n + 1) as usize
            } else {
                self.log.len()
            };
            for k in self.starts.get(n) as usize..end {
                view(self.frames.get(n), &self.log.get(k).sighting());
            }
        }
    }
}

/// An append-only log in fixed blocks of about `BLOCK_LOG_BYTES`: it grows a
/// block at a time and never moves what it holds, so a long log has no 2x
/// capacity steps (and no copy of the whole log when one would come).
#[derive(Debug)]
struct BlockLog<T> {
    blocks: Vec<Vec<T>>,
    len: usize,
}

/// The block size of a `BlockLog`, bytes.
const BLOCK_LOG_BYTES: usize = 64 * 1024;

impl<T> Default for BlockLog<T> {
    fn default() -> Self {
        Self {
            blocks: Vec::new(),
            len: 0,
        }
    }
}

impl<T: Copy> BlockLog<T> {
    const PER_BLOCK: usize = {
        let n = BLOCK_LOG_BYTES / std::mem::size_of::<T>();
        if n == 0 { 1 } else { n }
    };

    fn len(&self) -> usize {
        self.len
    }

    fn push(&mut self, value: T) {
        if self.len.is_multiple_of(Self::PER_BLOCK) {
            self.blocks.push(Vec::with_capacity(Self::PER_BLOCK));
        }
        if let Some(block) = self.blocks.last_mut() {
            block.push(value);
        }
        self.len += 1;
    }

    fn get(&self, index: usize) -> T {
        self.blocks[index / Self::PER_BLOCK][index % Self::PER_BLOCK]
    }
}

/// The indices of a loop chain's nodes that a loop correction names: its
/// start and its closing frame, and the map keyframes between them (not the
/// window's temporary ones, which consumers never hear of).
fn announced_chain<'a>(nodes: &'a [usize], temp: &'a [usize]) -> impl Iterator<Item = usize> + 'a {
    (0..nodes.len())
        .filter(move |&k| k == 0 || k + 1 == nodes.len() || temp.binary_search(&nodes[k]).is_err())
}

/// The smallest side, px, of a sighting that places a new tag.
const TAG_PLACE_MIN_SIDE_PX: f64 = 20.0;
/// Corner sigma (px) in window BA for a newly placed tag before global `tag_map`
/// jointly locks it against at least one co-visible mapped tag.
const UNREFINED_TAG_SIGMA_PX: f64 = 1.5;
/// A newly placed tag whose 1-sigma placement uncertainty is already at or below
/// this threshold (metres) is immediately trusted without waiting for `tag_map`.
const TAG_REFINED_POS_STD_M: f64 = 0.005;

/// Drops one redundant interior sighting from `seen`, keeping the oldest and
/// newest views so the camera parallax baseline grows monotonically.
fn thin_pending_sightings(seen: &mut Vec<(Se3Transform, [PixelCoordinate; 4])>) {
    if seen.len() <= 2 {
        return;
    }
    let mut best = 1usize;
    let mut best_gap = f64::INFINITY;
    for i in 1..seen.len() - 1 {
        let gap = distance(seen[i - 1].0.translation, seen[i].0.translation)
            .min(distance(seen[i].0.translation, seen[i + 1].0.translation));
        if gap < best_gap {
            best_gap = gap;
            best = i;
        }
    }
    seen.remove(best);
}

/// Whether global tag-map optimization should start on `frame`: every 150 frames,
/// on a new tag placement, or on a keyframe where an unrefined mapped tag is seen
/// together with another mapped tag so it can lock cleanly into the global frame.
fn tag_map_due(
    tags: &BTreeMap<u32, (Se3Transform, usize)>,
    tag_refined: &BTreeSet<u32>,
    keyframes: &[usize],
    keyframe_sightings: &SortedFrames<Vec<Sighting>>,
    frame: usize,
) -> bool {
    if tags.len() < 2 || keyframes.len() < 10 {
        return false;
    }
    if frame.is_multiple_of(150) || tags.values().any(|&(_, placed)| placed == frame) {
        return true;
    }
    if frame.is_multiple_of(2 * KEYFRAME_EVERY)
        && let Some(seen) = keyframe_sightings.get(&frame)
    {
        let mapped = seen.iter().filter(|s| tags.contains_key(&s.id)).count();
        let has_unrefined = seen
            .iter()
            .any(|s| tags.contains_key(&s.id) && !tag_refined.contains(&s.id));
        return mapped >= 2 && has_unrefined;
    }
    false
}
/// The size of a keyframe bin of place, m (see `keyframe_bin`).
const KEYFRAME_BIN_M: f64 = 0.5;
/// A position this close below a bin's edge, m, counts in the bin above: a
/// pose solved on an edge (a path along an axis, z exactly -1) would
/// otherwise take its bin from the sign of the solver's rounding noise.
const KEYFRAME_BIN_SNAP_M: f64 = 1e-6;
/// A keyframe in a covered bin is kept when its position sigma is below this
/// share of the bin's best: it constrains a place the map holds loosely.
const KEYFRAME_SIGMA_GAIN: f64 = 0.5;

/// A keyframe's bin of place (`KEYFRAME_BIN_M` cubes in the map frame) and
/// view direction (the optical axis, its components rounded to halves).
fn keyframe_bin(pose: &Se3Transform) -> u64 {
    let t = pose.translation;
    let m = pose.rotation.m;
    let q = |x: f64| (((x + KEYFRAME_BIN_SNAP_M) / KEYFRAME_BIN_M).floor() as i64 as u64) & 0xffff;
    let d = |x: f64| ((x * 2.0).round() as i64 + 2) as u64 & 0x7;
    (q(t.x) << 48)
        | (q(t.y) << 32)
        | (q(t.z) << 16)
        | (d(m[0][2]) << 6)
        | (d(m[1][2]) << 3)
        | d(m[2][2])
}

/// The position sigma of a pose covariance in the library's convention
/// (translation in rows 3..6), m.
fn position_sigma(cov: &[[f64; 6]; 6]) -> f64 {
    (cov[3][3] + cov[4][4] + cov[5][5]).max(0.0).sqrt()
}

fn keep_keyframe_bin(bins: &mut HashMap<u64, f64>, pose: &Se3Transform, cov: &[[f64; 6]; 6]) {
    let sigma = position_sigma(cov);
    bins.entry(keyframe_bin(pose))
        .and_modify(|best| *best = best.min(sigma))
        .or_insert(sigma);
}

/// Whether a new keyframe enters the map, or stays a temporary one of the
/// window: it is kept when its view adds something, a tag the map has not
/// placed, a place and view direction no kept keyframe covers, or a pose
/// the map constrains only loosely there (`KEYFRAME_SIGMA_GAIN`). A tag
/// counts as new only in a sighting large enough to place it
/// (`TAG_PLACE_MIN_SIDE_PX`): one the map never places adds nothing. Revisits
/// of a mapped place add temporary keyframes only, so the map stops growing
/// with time spent.
fn admit_keyframe(
    bins: &mut HashMap<u64, f64>,
    pose: &Se3Transform,
    cov: &[[f64; 6]; 6],
    new_tag: bool,
) -> bool {
    let sigma = position_sigma(cov);
    let covered = bins
        .get(&keyframe_bin(pose))
        .is_some_and(|&best| sigma >= KEYFRAME_SIGMA_GAIN * best);
    if covered && !new_tag {
        return false;
    }
    keep_keyframe_bin(bins, pose, cov);
    true
}

/// Drops the temporary keyframes that left the pose history's reach
/// (`POSE_REACH`) and the longest window (its last `FEATURE_WINDOW_KEYFRAMES`
/// keyframes, which a gap in tracking spreads past the reach), and lie before
/// the last tag view:
/// a loop closure re-poses only the keyframes after it. Their poses and
/// covariances then go with the history (see `bound_history`).
fn drop_temporary_keyframes(map: &mut MapState, front: &mut FrontEnd, frame: usize) {
    let before = frame.saturating_sub(POSE_REACH);
    let last_tag = front.last_tag_frame;
    let MapState {
        ref mut keyframes,
        ref mut keyframe_temp,
        ..
    } = *map;
    // The window is the last keyframes whatever their age: after a gap in
    // tracking it reaches back past `POSE_REACH`, so its keyframes stay too.
    let window_start = keyframes
        .len()
        .checked_sub(FEATURE_WINDOW_KEYFRAMES)
        .map_or(0, |i| keyframes[i]);
    let n = keyframe_temp
        .iter()
        .take_while(|&&f| f < before && f < window_start && last_tag.is_none_or(|t| f < t))
        .count();
    for f in keyframe_temp.drain(..n) {
        if let Ok(i) = keyframes.binary_search(&f) {
            keyframes.remove(i);
        }
        if let Some(sightings) = front.keyframe_sightings.remove(&f) {
            front.spare_sightings.push(sightings);
        }
    }
}

fn bound_history(map: &mut MapState, front: &FrontEnd, frame: usize) {
    let before = frame.saturating_sub(POSE_REACH);
    let MapState {
        ref mut poses,
        ref mut cov_of,
        ref keyframes,
        loaded_frames,
        ref mut first_seen,
        ..
    } = *map;
    first_seen.clear();
    first_seen.extend(front.tracks.iter().filter_map(|t| {
        t.obs
            .iter()
            .map(|o| o.frame as usize)
            .take_while(|&f| f < before.max(1))
            .find(|f| poses.contains_key(f))
    }));
    first_seen.sort_unstable();
    first_seen.dedup();
    let last_tag = front.last_tag_frame;
    let keep = |f: usize| {
        f < loaded_frames
            || Some(f) == last_tag
            || keyframes.binary_search(&f).is_ok()
            || first_seen.binary_search(&f).is_ok()
    };
    poses.retire(before, keep);
    if frame.is_multiple_of(20 * KEYFRAME_EVERY) {
        poses.retain_old(keep);
    }
    cov_of.retire(before, |f| keyframes.binary_search(&f).is_ok());
}

/// The slots of the points that hold one, in id order (creation order: freed
/// slots are taken again, so slot order is not).
fn by_id(points: &[MapPoint]) -> impl Iterator<Item = usize> {
    let mut order = Vec::new();
    by_id_into(points, &mut order);
    order.into_iter()
}

/// [`by_id`] into `order`.
fn by_id_into(points: &[MapPoint], order: &mut Vec<usize>) {
    order.clear();
    order.extend((0..points.len()).filter(|&i| points[i].id != FREE_ID));
    order.sort_unstable_by_key(|&i| points[i].id);
}

/// `MapPoint::id` of a freed slot.
const FREE_ID: u32 = u32::MAX;

/// Frees the dead slots: the invalid points no track holds give up their
/// descriptor rows (the rows keep their order), and their slots go to the
/// free list for new points. Nothing moves, so no slot index changes and ids
/// stay; the work is the dying slots and a pass over the descriptor rows.
/// Runs after a window apply, when no adjustment is in flight.
fn free_dead_points(map: &mut MapState) {
    let MapState {
        ref mut points,
        ref mut free,
        ref mut dead,
        ref mut dying,
        ref mut dying_spare,
        ref mut gone,
        ref in_use,
        ref dirty_points,
        ref mut desc_point,
        ref mut map_desc,
        ref mut ba_points,
        ..
    } = *map;
    // Every point that turned invalid is in `dying` (or still in this
    // frame's `dirty_points`): those no track holds are freed.
    let freed_before = free.len();
    let mut waiting = std::mem::take(dying_spare);
    waiting.clear();
    for slot in dying
        .drain(..)
        .chain(dirty_points.iter().map(|&p| p as u32))
    {
        let p = &mut points[slot as usize];
        if p.valid || p.id == FREE_ID {
            continue;
        }
        if in_use[slot as usize] {
            waiting.push(slot);
            continue;
        }
        p.id = FREE_ID;
        p.cell = NO_CELL;
        free.push(slot);
    }
    waiting.sort_unstable();
    waiting.dedup();
    // Keep `dying`'s high-water capacity rather than swapping it out for the
    // smaller `waiting` buffer.
    dying.clear();
    dying.extend_from_slice(&waiting);
    *dying_spare = waiting;
    // The rows of the slots freed now, looked up in a flag per slot (the
    // table itself is too large to touch row by row).
    let freed_now = &free[freed_before..];
    if !freed_now.is_empty() {
        gone.clear();
        gone.resize(points.len(), false);
        for &slot in freed_now {
            gone[slot as usize] = true;
        }
        map_desc.retain_rows(|r| !gone[desc_point[r]]);
        desc_point.retain(|&p| !gone[p]);
    }
    // New points take the lowest freed slots first.
    free.sort_unstable_by(|a, b| b.cmp(a));
    ba_points.clear();
    *dead = 0;
    map.free_due = false;
}

/// `fit` with its targets' indices moved from the tag ids `from` to the ids
/// `to` (the targets that are gone are dropped): the warm start of a solve
/// whose tag ids changed.
fn remap_fit(fit: &RigCalibrationFit, from: &[u32], to: &[u32]) -> RigCalibrationFit {
    let index = |target: usize| from.get(target).and_then(|id| to.binary_search(id).ok());
    let mut start = fit.clone();
    start
        .static_targets
        .retain_mut(|pose| match index(pose.target) {
            Some(target) => {
                pose.target = target;
                true
            }
            None => false,
        });
    start
        .target_poses
        .retain_mut(|pose| match index(pose.target) {
            Some(target) => {
                pose.target = target;
                true
            }
            None => false,
        });
    start
}

/// Points by cell of `SPACING_CELL` pixels, for the test that no point
/// lies within the track spacing of a new one (each axis apart by at most
/// the spacing): only the 3x3 cells around it are read. The cells are wider
/// than the spacing, so a point within it is at most one cell away whatever
/// the rounding of the cell division; points off the image share the edge
/// cells (clamping keeps neighbours within a cell).
#[derive(Debug, Default)]
struct SpacingGrid {
    cols: usize,
    rows: usize,
    /// First point per cell, then a link per point (`u32::MAX` ends).
    heads: Vec<u32>,
    links: Vec<u32>,
    /// A NaN point: the plain test finds every new point near it.
    nan: bool,
}

/// The cell of [`SpacingGrid`], pixels; above `MIN_TRACK_SPACING`.
const SPACING_CELL: f64 = 16.0;

impl SpacingGrid {
    fn reset(&mut self, width: usize, height: usize, points: &[PixelCoordinate]) {
        self.cols = (width as f64 / SPACING_CELL).ceil().max(1.0) as usize;
        self.rows = (height as f64 / SPACING_CELL).ceil().max(1.0) as usize;
        self.heads.clear();
        self.heads.resize(self.cols * self.rows, u32::MAX);
        self.links.clear();
        self.nan = false;
        for (i, &p) in points.iter().enumerate() {
            self.insert(i, p);
        }
    }

    fn cell(&self, p: PixelCoordinate) -> (usize, usize) {
        let axis = |x: f64, n: usize| ((x / SPACING_CELL).floor().max(0.0) as usize).min(n - 1);
        (axis(p.u, self.cols), axis(p.v, self.rows))
    }

    /// Adds point `i` (the next index, in order).
    fn insert(&mut self, i: usize, p: PixelCoordinate) {
        debug_assert_eq!(i, self.links.len());
        if p.u.is_nan() || p.v.is_nan() {
            self.nan = true;
            self.links.push(u32::MAX);
            return;
        }
        let (cx, cy) = self.cell(p);
        let head = &mut self.heads[cy * self.cols + cx];
        self.links.push(*head);
        *head = i as u32;
    }

    /// Whether a point of `points` lies within `spacing` of `p` on both
    /// axes (`!(|du| > spacing || |dv| > spacing)`, as a scan of every
    /// point decides it).
    fn near(&self, p: PixelCoordinate, points: &[PixelCoordinate], spacing: f64) -> bool {
        if self.nan {
            return true;
        }
        let (cx, cy) = self.cell(p);
        for y in cy.saturating_sub(1)..=(cy + 1).min(self.rows - 1) {
            for x in cx.saturating_sub(1)..=(cx + 1).min(self.cols - 1) {
                let mut link = self.heads[y * self.cols + x];
                while link != u32::MAX {
                    let q = points[link as usize];
                    if !((q.u - p.u).abs() > spacing || (q.v - p.v).abs() > spacing) {
                        return true;
                    }
                    link = self.links[link as usize];
                }
            }
        }
        false
    }
}

/// The tag map's inputs and result, kept across solves (see `tag_map`).
#[derive(Debug, Default)]
struct TagMapWork {
    ids: Vec<u32>,
    targets: Vec<RigTarget>,
    /// The views in use are `views[..view_count]`; the rest keep their
    /// storage for the next solve.
    views: Vec<RigTargetView>,
    /// Number of active views in `views` for an in-flight stepped solve.
    view_count: usize,
    /// Accumulated wall time (ms) across slices of an in-flight stepped solve.
    elapsed_ms: f64,
    fit: RigCalibrationFit,
    /// The last accepted fit's storage while none is held.
    spare: Option<(Vec<u32>, RigCalibrationFit)>,
}

/// The keyframes the tag map's refit samples: every `len / REFIT_KEYFRAMES`-th
/// logged one, so at most `2 * REFIT_KEYFRAMES - 1` of them.
const REFIT_KEYFRAMES: usize = 150;
/// The refit's views made at setup: tag sightings per sampled keyframe they
/// cover (more take an allocation each when a refit first needs them).
const REFIT_TAGS_PER_KEYFRAME: usize = 4;

impl TagMapWork {
    /// The refit's views for the most keyframes it samples, with
    /// `REFIT_TAGS_PER_KEYFRAME` tags each, made at setup (four corners each).
    fn sized() -> Self {
        let views = 2 * REFIT_KEYFRAMES * REFIT_TAGS_PER_KEYFRAME;
        Self {
            views: (0..views)
                .map(|_| RigTargetView {
                    object: Vec::with_capacity(4),
                    image: Vec::with_capacity(4),
                    ..RigTargetView::default()
                })
                .collect(),
            ..Self::default()
        }
    }
}

fn tag_map_slice(
    map: &mut MapState,
    front: &mut FrontEnd,
    ctx: &MapCtx,
    frame: usize,
    max_iters: u32,
) -> Result<(bool, Option<CameraCalibration>), BoxError> {
    let FrontEnd {
        ref mut tracks,
        ref mut keyframe_sightings,
        ref tag_views,
        ref mut stages,
        ..
    } = *front;
    let MapState {
        ref mut tags,
        ref mut tag_excess,
        ref mut tag_refined,
        ref mut reference_tag,
        ref mut poses,
        ref mut keyframes,
        ref mut map_runs,
        ref mut points,
        ref mut rig_fit,
        ref mut rig_views,
        ref mut rig_work,
        ref mut dirty_poses,
        ref mut dirty_points,
        ref mut dirty_tags,
        online_calibration,
        ref mut online_runs,
        ref mut online_sigma,
        ref mut online_fit_sigma,
        ref mut online_last,
        ref mut stream,
        ref mut revision,
        ref reference_from_map,
        ..
    } = *map;
    let MapCtx {
        calibration,
        side,
        width,
        height,
        tag_iterations,
        warm,
        ..
    } = *ctx;
    // A single-tag map holds only the fixed reference tag (zero static targets
    // to optimize); running tag-only `calibrate_rig` on it solves each keyframe
    // from four corners alone and overwrites feature-backed poses with lone-tag
    // planar tilt flips.
    let resuming = rig_views.solve_active();
    let map_due = resuming || tag_map_due(tags, tag_refined, keyframes, keyframe_sightings, frame);
    if map_due {
        // "map optimize" holds "map views".
        eidos_core::stage_probe::enter("map optimize");
        let TagMapWork {
            ids,
            targets,
            views,
            view_count,
            elapsed_ms,
            fit: solved_fit,
            spare,
        } = rig_work;
        let config = RigCalibrationConfig {
            loss: RobustLoss::Huber { delta: 1.5 },
            max_iterations: tag_iterations,
            outlier_threshold_px: 3.0,
            tolerance: 1e-9,
            ..RigCalibrationConfig::default()
        };
        let mut solved_ok = false;
        if !resuming {
            let map_tick = StageLog::start("map views");
            ids.clear();
            ids.extend(tags.keys().copied());
            targets.clear();
            targets.extend(ids.iter().map(|&id| {
                if id == *reference_tag {
                    RigTarget::Known(se3_identity())
                } else {
                    RigTarget::Static
                }
            }));
            let object = square_object_corners(side);
            let mut count = 0;
            let mut view = |f: usize, s: &Sighting| {
                if let Ok(target) = ids.binary_search(&s.id) {
                    if count == views.len() {
                        views.push(RigTargetView::default());
                    }
                    let v = &mut views[count];
                    v.frame = f;
                    v.camera = 0;
                    v.target = target;
                    v.object.clear();
                    v.object.extend_from_slice(&object);
                    v.image.clear();
                    v.image.extend_from_slice(&s.corners);
                    count += 1;
                }
            };
            tag_views.sample(REFIT_KEYFRAMES, &mut view);
            *view_count = count;
            *elapsed_ms = 0.0;
            stages.add(frame, "map views", map_tick);
            let active_views = &views[..*view_count];
            // Warm starts only with a budget: by default each solve starts cold, as
            // before (a warm start moves the tracked trajectory; see the notes).
            let start = rig_fit
                .as_ref()
                .filter(|_| warm)
                .map(|(old, fit)| remap_fit(fit, old, ids));
            if let Some(start) = start {
                let tick = Instant::now();
                solved_ok =
                    calibrate_rig_warm(&[calibration], targets, active_views, config, &start)
                        .map(|fit| *solved_fit = fit)
                        .is_ok();
                *elapsed_ms = tick.elapsed().as_secs_f64() * 1e3;
            } else {
                let tick = Instant::now();
                if rig_views
                    .begin_solve(&[calibration], targets, active_views, config)
                    .is_ok()
                {
                    *elapsed_ms += tick.elapsed().as_secs_f64() * 1e3;
                    if max_iters < u32::MAX {
                        return Ok((false, None));
                    }
                    let step_tick = Instant::now();
                    while !rig_views.step_solve(active_views, u32::MAX) {}
                    rig_views.finish_solve(active_views, solved_fit);
                    *elapsed_ms += step_tick.elapsed().as_secs_f64() * 1e3;
                    solved_ok = true;
                }
            }
        } else {
            let active_views = &views[..*view_count];
            let step_tick = Instant::now();
            let done = rig_views.step_solve(active_views, max_iters);
            if !done {
                *elapsed_ms += step_tick.elapsed().as_secs_f64() * 1e3;
                return Ok((false, None));
            }
            rig_views.finish_solve(active_views, solved_fit);
            *elapsed_ms += step_tick.elapsed().as_secs_f64() * 1e3;
            solved_ok = true;
        }
        let views = &views[..*view_count];
        if solved_ok {
            let fit = &*solved_fit;
            // A tag the optimization moves far from its current pose had
            // too few sightings to pin it: it keeps its pose, and the
            // keyframe poses are left alone, until more sightings come.
            let consistent = fit.static_targets.iter().all(|target| {
                tags.get(&ids[target.target]).is_some_and(|(current, _)| {
                    distance(
                        current.translation,
                        target.reference_from_target.translation,
                    ) < 0.15
                })
            });
            // Only an accepted solution starts the next one; after a rejected
            // one the next solve starts cold.
            if consistent {
                let mut held = rig_fit.take().or_else(|| spare.take()).unwrap_or_default();
                held.0.clone_from(ids);
                held.1.clone_from(fit);
                *rig_fit = Some(held);
            } else if let Some(held) = rig_fit.take() {
                *spare = Some(held);
            }
            for target in &fit.static_targets {
                let tag_id = ids[target.target];
                if let Some(entry) = tags.get_mut(&tag_id)
                    && distance(
                        entry.0.translation,
                        target.reference_from_target.translation,
                    ) < 0.15
                {
                    entry.0 = target.reference_from_target;
                    dirty_tags.push(tag_id);
                    let co_visible_frames = views
                        .iter()
                        .filter(|v| {
                            v.target == target.target
                                && views
                                    .iter()
                                    .any(|o| o.frame == v.frame && o.target != target.target)
                        })
                        .count();
                    if consistent && co_visible_frames >= 5 {
                        tag_refined.insert(tag_id);
                        tag_excess.remove(&tag_id);
                    }
                }
            }
            if consistent {
                for frame_pose in &fit.frame_poses {
                    // Keyframes seeing only one mapped tag have no tag-to-tag
                    // constraint in the rig solve; keep their feature-backed pose
                    // rather than overwriting it with a planar-ambiguous 4-corner
                    // solve.
                    if views.iter().filter(|v| v.frame == frame_pose.frame).count() < 2 {
                        continue;
                    }
                    let Some(old) = poses.get(&frame_pose.frame) else {
                        continue;
                    };
                    stream_move(
                        stream,
                        revision,
                        reference_from_map,
                        frame_pose.frame,
                        old,
                        &frame_pose.reference_from_rig,
                    );
                    poses.insert(frame_pose.frame, frame_pose.reference_from_rig);
                    dirty_poses.push(frame_pose.frame);
                }
            }
            map_runs.push((frame, *elapsed_ms, fit.rms));
            stages.add_ms(frame, "map optimize", *elapsed_ms);
        }
    }

    // Online calibration (`MapperConfig::online_calibration`): the same
    // trigger, but the intrinsics and lens are refined over the keyframes
    // chosen by spread. The intrinsics move by inverse-variance fusion with
    // their current value, and the points are re-triangulated after a move.
    let mut new_calibration = None;
    if map_due && online_calibration {
        let map_tick = StageLog::start("online calibration");
        // With a budget the refinement starts from the last applied one (its
        // iterations stay uncapped: a cap of a few cost accuracy, and the warm
        // start alone saves little); by default each call starts cold.
        let previous = if warm { online_last.as_ref() } else { None };
        if let Some(fit) = online_fit(
            &calibration,
            side,
            *reference_tag,
            &keyframes[..],
            &*keyframe_sightings,
            &*poses,
            width,
            height,
            online_fit_sigma.is_none(),
            previous,
            TAG_MAP_ITERATIONS,
        )
        .filter(|fit| calibration_plausible(&fit.calibration, &calibration))
        .filter(|fit| fit.sigma.is_some() || online_fit_sigma.is_some())
        {
            if online_fit_sigma.is_none() {
                *online_fit_sigma = fit.sigma;
            }
            let consistent =
                fit.tags
                    .iter()
                    .filter(|(id, _)| *id != *reference_tag)
                    .all(|(id, pose)| {
                        tags.get(id).is_some_and(|(current, _)| {
                            distance(current.translation, pose.translation) < 0.15
                        })
                    });
            for (id, pose) in &fit.tags {
                if *id == *reference_tag {
                    continue;
                }
                if let Some(entry) = tags.get_mut(id)
                    && distance(entry.0.translation, pose.translation) < 0.15
                {
                    entry.0 = *pose;
                    dirty_tags.push(*id);
                }
            }
            *online_last = consistent.then(|| fit.clone());
            if consistent {
                for (f, pose) in &fit.poses {
                    if let Some(old) = poses.get(f) {
                        stream_move(stream, revision, reference_from_map, *f, old, pose);
                    }
                    poses.insert(*f, *pose);
                    dirty_poses.push(*f);
                }
            }
            let sigma = online_fit_sigma.expect("set from the first refinement");
            let (fused, posterior) =
                fuse_calibration(&calibration, &fit, &sigma, online_sigma.as_ref());
            *online_sigma = Some(posterior);
            if calibration_moved(&fused, &calibration) {
                new_calibration = Some(fused);
            }
            let ms = map_tick.elapsed().as_secs_f64() * 1e3;
            online_runs.push(OnlineRun {
                frame,
                ms,
                calibration: fit.calibration,
                rms_px: fit.rms_px,
                views: fit.views,
                keyframes: fit.poses.len(),
            });
            map_runs.push((frame, ms, fit.rms_px));
            stages.add(frame, "online calibration", map_tick);
        }
    }
    if let Some(calibration) = new_calibration.as_ref() {
        let t_re = StageLog::start("reanchor");
        reanchor_points(
            &mut *points,
            &mut *tracks,
            &*poses,
            calibration,
            &mut *dirty_points,
        );
        stages.add(frame, "reanchor", t_re);
    }
    Ok((true, new_calibration))
}

/// The whole run as a replay writes it (see [`LiveMapper::finish`]).
pub struct MapRun {
    /// Frames processed.
    pub frames: usize,
    /// Milliseconds of each window bundle adjustment.
    pub ba_ms: Vec<f64>,
    /// Edits to earlier frames' trajectory records made by the final map
    /// steps (see [`FrameOutput::revised`]).
    pub revised: Vec<(usize, Se3Transform)>,
    /// `(from, to, miss_m)` per loop closure, and the pose-graph edges.
    pub loop_closures: Vec<(usize, usize, f64)>,
    pub loop_edges: Vec<(usize, usize, bool, f64)>,
    /// `(frame, ms, rms)` per map optimization.
    pub map_runs: Vec<(usize, f64, f64)>,
    /// Each online calibration refinement (empty unless enabled).
    pub online_runs: Vec<OnlineRun>,
    /// Points that are valid, and those culled.
    pub points_tracked: usize,
    pub points_culled: usize,
    /// Shown points and tags.
    pub points: Vec<PointRecord>,
    /// The trajectory changes of the map work that `finish` ran after the
    /// last frame: a consumer that kept the frames' [`TrajectoryDelta`]s
    /// applies this last to hold the refined trajectory.
    pub trajectory: TrajectoryDelta,
    pub tags: Vec<TagRecord>,
    pub evidence: Vec<serde_json::Value>,
    pub failures: BTreeMap<&'static str, usize>,
    pub relocalized: usize,
    pub calibration: CalibrationInfo,
    pub camera: CameraCalibration,
    pub tag_size_m: f64,
    pub width: usize,
    pub height: usize,
}

/// The most views a self-calibration fits.
pub(crate) const MAX_CALIBRATION_VIEWS: usize = 1500;

/// The calibration views of the tag sightings of the opening frames, at most
/// [`MAX_CALIBRATION_VIEWS`]. Each sighting is `(seconds, sighting)`. A tag
/// counts once per [`VIEW_GAP_S`] seconds, and the views are chosen for their
/// spread rather than their size: greedily, each next view is the candidate
/// farthest from those chosen so far in image position (so the corners reach
/// the frame's edges, where the distortion shows), range, tilt and rotation.
/// The views are returned in time order.
pub(crate) fn calibration_views(
    tag_size: f64,
    width: usize,
    height: usize,
    sightings: &[(f64, Sighting)],
) -> Vec<CalibrationView> {
    let object = square_object_corners(tag_size);
    let mut last: BTreeMap<u32, f64> = BTreeMap::new();
    let mut candidates: Vec<(usize, [f64; 6])> = Vec::new();
    for (index, (seconds, s)) in sightings.iter().enumerate() {
        let side = side_px(&s.corners);
        if side < MIN_VIEW_SIDE_PX {
            continue;
        }
        if last.get(&s.id).is_some_and(|&t| seconds - t < VIEW_GAP_S) {
            continue;
        }
        let Some(geometry) = tag_geometry(&s.corners, tag_size) else {
            continue;
        };
        last.insert(s.id, *seconds);
        let (w, h) = (width as f64, height as f64);
        let tilt = geometry.tilt_rad.sin();
        let axis = 2.0 * geometry.compressed_rad;
        candidates.push((
            index,
            [
                geometry.centre.u / w,
                geometry.centre.v / h,
                side.ln() / 2f64.ln() * 0.5,
                tilt * axis.cos(),
                tilt * axis.sin(),
                0.5 * geometry.roll_rad.cos(),
            ],
        ));
    }
    let feature_distance = |a: &[f64; 6], b: &[f64; 6]| -> f64 {
        a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum::<f64>()
    };
    let mut chosen: Vec<usize> = Vec::new();
    let mut nearest: Vec<f64> = vec![f64::INFINITY; candidates.len()];
    let mut next = 0usize;
    while chosen.len() < MAX_CALIBRATION_VIEWS && chosen.len() < candidates.len() {
        chosen.push(next);
        let pick = candidates[next].1;
        let mut farthest = (0usize, -1.0f64);
        for (i, (_, feature)) in candidates.iter().enumerate() {
            nearest[i] = nearest[i].min(feature_distance(feature, &pick));
            if nearest[i] > farthest.1 {
                farthest = (i, nearest[i]);
            }
        }
        next = farthest.0;
    }
    chosen.sort_unstable();
    chosen
        .into_iter()
        .map(|c| {
            let (index, _) = candidates[c];
            let s = &sightings[index].1;
            CalibrationView {
                points: (0..4)
                    .map(|i| CalibrationPointPair {
                        object: Point2 {
                            x: object[i].x,
                            y: object[i].y,
                        },
                        image: Point2 {
                            x: s.corners[i].u,
                            y: s.corners[i].v,
                        },
                    })
                    .collect(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use eidos_calibration::{se3_exp, se3_log, so3_exp};

    /// Splitmix64 uniforms and Box-Muller normals: the test draws its samples
    /// without a random-number crate.
    struct Normals(u64);

    impl Normals {
        fn uniform(&mut self) -> f64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^= z >> 31;
            ((z >> 11) as f64 + 0.5) / (1u64 << 53) as f64
        }

        fn normal(&mut self) -> f64 {
            let (u, v) = (self.uniform(), self.uniform());
            (-2.0 * u.ln()).sqrt() * (2.0 * std::f64::consts::PI * v).cos()
        }
    }

    /// The lower Cholesky factor of a symmetric positive definite matrix.
    fn cholesky(c: &[[f64; 6]; 6]) -> [[f64; 6]; 6] {
        let mut l = [[0.0; 6]; 6];
        for i in 0..6 {
            for j in 0..=i {
                let sum: f64 = (0..j).map(|k| l[i][k] * l[j][k]).sum();
                l[i][j] = if i == j {
                    (c[i][i] - sum).sqrt()
                } else {
                    (c[i][j] - sum) / l[j][j]
                };
            }
        }
        l
    }

    /// A correlated SPD covariance of a few degrees and centimetres.
    fn internal_covariance() -> [[f64; 6]; 6] {
        let mut b = [[0.0; 6]; 6];
        for (i, row) in b.iter_mut().enumerate() {
            for (j, value) in row.iter_mut().enumerate() {
                *value = ((i * 7 + j * 3) % 5) as f64 - 2.0;
            }
        }
        let sigmas = [0.01, 0.012, 0.008, 0.02, 0.015, 0.03];
        let mut c = [[0.0; 6]; 6];
        for i in 0..6 {
            for j in 0..6 {
                c[i][j] = 2.5e-5 * (0..6).map(|k| b[i][k] * b[j][k]).sum::<f64>();
            }
            c[i][i] += sigmas[i] * sigmas[i];
        }
        c
    }

    /// The largest entry gap between two covariances, each in units of the
    /// geometric mean of the diagonal variances it touches.
    fn worst_gap(a: &[[f64; 6]; 6], b: &[[f64; 6]; 6]) -> f64 {
        let mut worst: f64 = 0.0;
        for i in 0..6 {
            for j in 0..6 {
                let scale = (a[i][i] * a[j][j]).sqrt();
                worst = worst.max((a[i][j] - b[i][j]).abs() / scale);
            }
        }
        worst
    }

    #[test]
    fn fused_pose_moves_only_along_its_weak_directions() {
        let pose = Se3Transform {
            rotation: so3_exp([0.1, -0.2, 0.05]),
            translation: Translation3 {
                x: 0.3,
                y: -0.1,
                z: -2.0,
            },
        };
        let predicted = Se3Transform {
            rotation: so3_exp([0.12, -0.17, 0.06]),
            translation: Translation3 {
                x: 0.35,
                y: -0.08,
                z: -1.96,
            },
        };
        // Certain in every direction: the pose stays.
        let mut tight = [[0.0; 6]; 6];
        for (i, row) in tight.iter_mut().enumerate() {
            row[i] = 1e-12;
        }
        let kept = fuse_prediction(&pose, &tight, &predicted, 1).expect("fused");
        assert!(pose_distance(&kept, &pose) < 1e-6);
        // Unknown in every direction: the prediction wins.
        let mut loose = [[0.0; 6]; 6];
        for (i, row) in loose.iter_mut().enumerate() {
            row[i] = 1e6;
        }
        let moved = fuse_prediction(&pose, &loose, &predicted, 1).expect("fused");
        assert!(pose_distance(&moved, &predicted) < 1e-5);
        // Weak only in the rotation about x: the translation and the other two
        // rotation axes keep the measurement.
        let mut weak = tight;
        weak[0][0] = 1.0;
        let tilted = fuse_prediction(&pose, &weak, &predicted, 1).expect("fused");
        let t = tilted.translation;
        assert!((t.x - 0.3).abs() < 1e-9 && (t.y + 0.1).abs() < 1e-9 && (t.z + 2.0).abs() < 1e-9);
        let step = eidos_calibration::so3_log(RotationMatrix3 {
            m: {
                let (a, b) = (tilted.rotation.m, pose.rotation.m);
                let mut m = [[0.0; 3]; 3];
                for (i, row) in m.iter_mut().enumerate() {
                    for (j, v) in row.iter_mut().enumerate() {
                        *v = (0..3).map(|k| a[i][k] * b[j][k]).sum();
                    }
                }
                m
            },
        });
        assert!(step[0].abs() > 1e-3 && step[1].abs() < 1e-9 && step[2].abs() < 1e-9);
    }

    #[test]
    fn exported_covariance_matches_the_sampled_reference_perturbation() {
        // The camera about 1.5 m from the map's origin; the reference frame 10 m
        // from the map frame and turned.
        let pose = se3_exp([0.9, -0.6, 0.7, 0.3, -0.25, 0.2]);
        let to_ref = Se3Transform {
            rotation: so3_exp([0.2, -0.1, 0.3]),
            translation: Translation3 {
                x: 10.0,
                y: -4.0,
                z: 2.5,
            },
        };
        let internal = internal_covariance();
        let exported = reference_covariance(
            &to_ref,
            &[[0.0; 6]; 6],
            &left_perturbation_covariance(&pose, &internal),
        );
        // What the export would be without the convention step: the solver's
        // increments moved to the reference frame as they are.
        let unconverted = se3_adjoint_covariance(to_ref, &internal);

        // Sample the solver's increments (rotation on the left, translation
        // added) from the internal covariance, move each sample to the
        // reference frame and take its left perturbation of the nominal pose.
        let l = cholesky(&internal);
        let nominal = to_reference(&to_ref, &pose);
        let mut rng = Normals(7);
        let n = 40_000;
        let mut samples = Vec::with_capacity(n);
        let mut positions = Vec::with_capacity(n);
        for _ in 0..n {
            let z: [f64; 6] = std::array::from_fn(|_| rng.normal());
            let d: [f64; 6] = std::array::from_fn(|i| (0..=i).map(|k| l[i][k] * z[k]).sum());
            let turned = se3_compose(
                Se3Transform {
                    rotation: so3_exp([d[0], d[1], d[2]]),
                    translation: Translation3 {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                    },
                },
                pose,
            );
            let moved = Se3Transform {
                rotation: turned.rotation,
                translation: Translation3 {
                    x: pose.translation.x + d[3],
                    y: pose.translation.y + d[4],
                    z: pose.translation.z + d[5],
                },
            };
            let reference = to_reference(&to_ref, &moved);
            let t = reference.translation;
            positions.push([
                t.x - nominal.translation.x,
                t.y - nominal.translation.y,
                t.z - nominal.translation.z,
            ]);
            let delta = se3_compose(reference, se3_inverse(nominal));
            // `se3_log` is `[rho, phi]`; the covariance is `[w, v]`.
            let log = se3_log(delta);
            samples.push([log[3], log[4], log[5], log[0], log[1], log[2]]);
        }
        let mut mean = [0.0; 6];
        for s in &samples {
            for i in 0..6 {
                mean[i] += s[i] / n as f64;
            }
        }
        let mut sampled = [[0.0; 6]; 6];
        for s in &samples {
            for i in 0..6 {
                for j in 0..6 {
                    sampled[i][j] += (s[i] - mean[i]) * (s[j] - mean[j]) / (n - 1) as f64;
                }
            }
        }

        let gap = worst_gap(&exported, &sampled);
        assert!(gap < 0.05, "exported vs sampled: worst gap {gap:.3}");
        // The check can tell the two conventions apart.
        assert!(worst_gap(&unconverted, &sampled) > 0.2);

        // The sigma is the spread of the position itself.
        let stored = left_perturbation_covariance(&pose, &internal);
        let sigma = posed_sigma(&to_ref, &[[0.0; 6]; 6], &pose, Some(&stored));
        for axis in 0..3 {
            let mean = positions.iter().map(|p| p[axis]).sum::<f64>() / n as f64;
            let var = positions
                .iter()
                .map(|p| (p[axis] - mean).powi(2))
                .sum::<f64>()
                / (n - 1) as f64;
            let spread = sigma.position_m[axis];
            assert!(
                (var.sqrt() - spread).abs() < 0.05 * spread,
                "position sigma on axis {axis}: sampled {} vs {spread}",
                var.sqrt()
            );
        }
    }

    #[test]
    fn an_identity_alignment_only_changes_the_convention() {
        let internal = internal_covariance();
        // At the origin the convention step is the identity.
        assert_eq!(
            left_perturbation_covariance(&se3_identity(), &internal),
            internal
        );
        // Away from it, the identity alignment keeps the converted covariance
        // bit for bit, and the sigma is its diagonal.
        let pose = se3_exp([0.9, -0.6, 0.7, 0.3, -0.25, 0.2]);
        let left = left_perturbation_covariance(&pose, &internal);
        assert_eq!(
            reference_covariance(&se3_identity(), &[[0.0; 6]; 6], &left),
            left
        );
        assert_eq!(
            posed_sigma(&se3_identity(), &[[0.0; 6]; 6], &pose, Some(&left)),
            sigma_of_covariance(&left, &pose.translation)
        );
        // The position's sigma is the solver's translation sigma, as before.
        let raw = pose_sigma(&internal);
        let sigma = sigma_of_covariance(&left, &pose.translation);
        for axis in 0..3 {
            assert!((sigma.position_m[axis] - raw.position_m[axis]).abs() < 1e-12);
            assert!((sigma.rotation_deg[axis] - raw.rotation_deg[axis]).abs() < 1e-12);
        }
        // The loud default stays loud in any frame.
        assert_eq!(
            reference_covariance(&pose, &[[0.0; 6]; 6], &unknown_covariance()),
            unknown_covariance()
        );
        assert_eq!(
            posed_sigma(&se3_identity(), &[[0.0; 6]; 6], &pose, None),
            UNKNOWN_SIGMA
        );
    }

    /// A bootstrap sample of tag 7 with camera_from_ref from its rotation
    /// vector `rot` (radians) and translation `t` (metres).
    fn boot_sample(
        t_ns: i64,
        rot: [f64; 3],
        t: [f64; 3],
        others: Vec<(u32, Se3Transform)>,
    ) -> BootSample {
        BootSample {
            t_ns,
            id: 7,
            best: true,
            camera_from_ref: se3_exp([t[0], t[1], t[2], rot[0], rot[1], rot[2]]),
            others,
        }
    }

    #[test]
    fn a_bootstrap_sample_holds_still_only_within_its_steps() {
        let base = boot_sample(0, [0.0; 3], [0.35, -0.01, 3.0], Vec::new());
        // A tilt of 2 degrees and a shift of 1 cm are the noise of a small
        // tag between frames: they hold.
        let steady = boot_sample(1, [0.035, 0.0, 0.0], [0.36, -0.01, 3.01], Vec::new());
        assert!(boot_step_holds(&base, &steady));
        // A 30 degree branch flip is not.
        let flip = boot_sample(1, [0.0, 0.52, 0.0], [0.35, -0.01, 3.0], Vec::new());
        assert!(!boot_step_holds(&base, &flip));
        // Nor is a 0.2 m jump of the tag.
        let jump = boot_sample(1, [0.0; 3], [0.55, -0.01, 3.0], Vec::new());
        assert!(!boot_step_holds(&base, &jump));
        // Another tag in view that flips breaks the window too.
        let other = se3_exp([0.0, 0.0, 0.5, 0.0, 0.0, 0.0]);
        let prev = boot_sample(0, [0.0; 3], [0.35, -0.01, 3.0], vec![(8, other)]);
        let cur_flip = boot_sample(
            1,
            [0.0; 3],
            [0.35, -0.01, 3.0],
            vec![(8, se3_exp([0.0, 0.0, 0.5, 0.0, 0.52, 0.0]))],
        );
        assert!(!boot_step_holds(&prev, &cur_flip));
        let cur_steady = boot_sample(1, [0.0; 3], [0.35, -0.01, 3.0], vec![(8, other)]);
        assert!(boot_step_holds(&prev, &cur_steady));
    }

    #[test]
    fn rotation_angle_is_the_tilt_between_two_poses() {
        let a = se3_exp([0.0; 6]);
        let b = se3_exp([0.0, 0.0, 0.0, 0.0, 0.3, 0.0]);
        assert!((rotation_angle(&a, &b) - 0.3).abs() < 1e-9);
        assert!(rotation_angle(&a, &a).abs() < 1e-9);
    }

    #[test]
    fn one_placed_tag_aligns_the_map_to_the_layout() {
        let layout_pose = se3_exp([0.1, -0.2, 0.3, 3.0, 0.2, 1.45]);
        let layout = KnownTagPoses::new(vec![KnownTag {
            id: 7,
            side: 0.1651,
            reference_from_tag: layout_pose,
            placement: None,
        }]);
        // The map's tag 7 sits at its own origin (the bootstrap tag).
        let mut tags = BTreeMap::new();
        tags.insert(7, (se3_identity(), 0));
        let (transform, state, anchor) = align_to_layout(Some(&layout), &tags);
        assert!(state.aligned);
        assert_eq!((state.matched_tags, anchor), (1, Some(7)));
        assert!(state.residual_m < 1e-12);
        assert_eq!(transform, layout_pose);
        // Without a layout, or without the layout's tag, the map is unaligned.
        assert!(!align_to_layout(None, &tags).1.aligned);
        let mut other = BTreeMap::new();
        other.insert(3, (se3_identity(), 0));
        let (_, state, anchor) = align_to_layout(Some(&layout), &other);
        assert!(!state.aligned);
        assert_eq!(anchor, None);
    }

    #[test]
    fn the_alignment_carries_the_anchor_and_placement_errors() {
        let transform = se3_exp([0.2, 0.1, -0.4, 1.0, -0.5, 0.3]);
        let internal = internal_covariance();
        // The anchor's pose error moves the alignment by its adjoint; the
        // layout's placement error adds as it is.
        let placement = internal_covariance();
        let mapped = alignment_covariance(&transform, Some(&internal), Some(placement));
        let adjoint = se3_adjoint_covariance(transform, &internal);
        for a in 0..6 {
            for b in 0..6 {
                assert!((mapped[a][b] - (adjoint[a][b] + placement[a][b])).abs() < 1e-12);
            }
        }
        // An exact anchor on an exact layout is an exact alignment.
        assert_eq!(
            alignment_covariance(&transform, Some(&[[0.0; 6]; 6]), None),
            [[0.0; 6]; 6]
        );
        // The alignment's covariance reaches the reference-frame output.
        let pose = se3_exp([0.3, 0.0, 0.1, 0.5, 0.2, -0.1]);
        let c = left_perturbation_covariance(&pose, &internal);
        let with = reference_covariance(&transform, &mapped, &c);
        let without = reference_covariance(&transform, &[[0.0; 6]; 6], &c);
        assert!(pose_sigma_position(&with) > pose_sigma_position(&without));
    }

    fn pose_sigma_position(c: &[[f64; 6]; 6]) -> f64 {
        (c[3][3] + c[4][4] + c[5][5]).sqrt()
    }
}

#[cfg(test)]
mod admission_tests {
    use super::*;

    /// The block log holds what a flat Vec would, across block boundaries,
    /// and never grows a block past its size.
    #[test]
    fn the_block_log_matches_a_flat_log() {
        let mut log = BlockLog::<StoredSighting>::default();
        let mut flat = Vec::new();
        let per = BlockLog::<StoredSighting>::PER_BLOCK;
        for i in 0..(3 * per + 7) {
            let s = StoredSighting {
                id: i as u32,
                corners: [i as f32; 8],
            };
            log.push(s);
            flat.push(s);
        }
        assert_eq!(log.len(), flat.len());
        assert_eq!(log.blocks.len(), 4);
        assert!(log.blocks.iter().all(|b| b.capacity() == per));
        for (i, s) in flat.iter().enumerate() {
            assert_eq!(log.get(i).id, s.id);
            assert_eq!(log.get(i).corners, s.corners);
        }
    }

    /// A loop correction names the chain's ends and its map keyframes only;
    /// the temporary ones between are left out.
    #[test]
    fn a_loop_correction_names_only_announced_keyframes() {
        let nodes = [100, 105, 110, 115, 120, 123];
        let temp = [105, 115, 123];
        let named: Vec<usize> = announced_chain(&nodes, &temp).map(|k| nodes[k]).collect();
        assert_eq!(named, [100, 110, 120, 123]);
    }

    /// A position within `KEYFRAME_BIN_SNAP_M` below a bin's edge counts in the
    /// bin above, so the sign of rounding noise at an edge picks no bin; a
    /// hair further below stays below; and away from the snap band every bin
    /// is the plain floor's.
    #[test]
    fn keyframe_bins_snap_at_edges_only() {
        let at = |x: f64, y: f64, z: f64| {
            let mut pose = se3_identity();
            pose.translation.x = x;
            pose.translation.y = y;
            pose.translation.z = z;
            keyframe_bin(&pose)
        };
        // Noise either side of the edges y 0 and z -1 m: one bin.
        let noise = 1e-15;
        let edge = at(0.1, 0.0, -1.0);
        for (y, z) in [
            (-noise, -1.0 - noise),
            (noise, -1.0 + noise),
            (-noise, -1.0 + noise),
        ] {
            assert_eq!(at(0.1, y, z), edge, "y {y} z {z}");
        }
        // Inside the band: the bin above; a hair below the band: the bin below.
        assert_eq!(at(0.5 - 0.5e-6, 0.0, -1.0), at(0.5, 0.0, -1.0));
        assert_ne!(at(0.5 - 1.5e-6, 0.0, -1.0), at(0.5, 0.0, -1.0));
        assert_eq!(at(0.5 - 1.5e-6, 0.0, -1.0), at(0.4, 0.0, -1.0));
        // Outside the band the snap moves no bin.
        let plain = |x: f64| ((x / KEYFRAME_BIN_M).floor() as i64 as u64) & 0xffff;
        let mut checked = 0;
        for i in -20_000i32..20_000 {
            let x = f64::from(i) * 0.000_731 + 0.000_013;
            let below_edge = (x / KEYFRAME_BIN_M).ceil() * KEYFRAME_BIN_M - x;
            if below_edge > 0.0 && below_edge <= KEYFRAME_BIN_SNAP_M {
                continue;
            }
            assert_eq!(at(x, x, x) >> 48, plain(x), "x {x}");
            assert_eq!((at(x, x, x) >> 16) & 0xffff, plain(x), "z {x}");
            checked += 1;
        }
        assert!(checked > 39_000);
    }

    /// A covered bin keeps a new keyframe out unless it sees a new tag or has
    /// a much tighter pose, however long the camera stays.
    #[test]
    fn admission_keeps_only_views_that_add_something() {
        let mut bins = HashMap::new();
        let pose = se3_identity();
        let mut cov = [[0.0; 6]; 6];
        for (i, row) in cov.iter_mut().enumerate() {
            row[i] = 0.01 * 0.01;
        }
        assert!(admit_keyframe(&mut bins, &pose, &cov, false), "a new bin");
        assert!(!admit_keyframe(&mut bins, &pose, &cov, false), "covered");
        assert!(admit_keyframe(&mut bins, &pose, &cov, true), "a new tag");
        let mut tight = cov;
        for (i, row) in tight.iter_mut().enumerate() {
            row[i] = 0.004 * 0.004;
        }
        assert!(admit_keyframe(&mut bins, &pose, &tight, false), "tighter");
        assert!(
            !admit_keyframe(&mut bins, &pose, &tight, false),
            "covered again"
        );
        assert!(
            (0..100).all(|_| !admit_keyframe(&mut bins, &pose, &tight, false)),
            "covered however long the camera stays"
        );
    }
}

#[cfg(test)]
mod map_floor_tests {
    use super::*;

    #[test]
    fn floor_adds_the_rigid_error_to_the_diagonal_only() {
        let mut c = [[0.0; 6]; 6];
        c[3][3] = 1.0;
        c[0][4] = 0.25;
        let f = map_floor(c);
        assert!((f[0][0] - MAP_ROT_FLOOR_RAD * MAP_ROT_FLOOR_RAD).abs() < 1e-18);
        assert!((f[3][3] - (1.0 + MAP_TRN_FLOOR_M * MAP_TRN_FLOOR_M)).abs() < 1e-15);
        assert_eq!(f[0][4], 0.25, "off-diagonal terms are kept");
    }

    #[test]
    fn the_loud_default_stays_loud() {
        assert_eq!(map_floor(unknown_covariance()), unknown_covariance());
    }
}

#[cfg(test)]
mod settled_cell_tests {
    use super::*;

    /// A point just past an open cell's face joins it; one past `CELL_JOIN`
    /// of a side, or in its own open cell, keeps its own.
    #[test]
    fn a_point_just_past_an_open_cell_joins_it() {
        let level = 3;
        let side = CELL_BASE_M * f64::from(1u32 << level);
        let mut cells = HashMap::new();
        let at = |x: f64, y: f64, z: f64| Point3 { x, y, z };
        let open = budget_cell(at(0.5 * side, 0.5 * side, 0.5 * side), level);
        cells.insert(open, BudgetCell::default());
        let near = at(1.2 * side, 0.5 * side, 0.5 * side);
        assert_eq!(settled_cell(&cells, near, level), open, "past the +x face");
        let corner = at(1.2 * side, 1.3 * side, -0.2 * side);
        assert_eq!(settled_cell(&cells, corner, level), open, "past a corner");
        let far = at(1.7 * side, 0.5 * side, 0.5 * side);
        assert_eq!(
            settled_cell(&cells, far, level),
            budget_cell(far, level),
            "too far: its own cell"
        );
        cells.insert(budget_cell(near, level), BudgetCell::default());
        assert_eq!(
            settled_cell(&cells, near, level),
            budget_cell(near, level),
            "its own cell is open"
        );
    }
}

#[cfg(test)]
mod pyramid_tests {
    use super::*;

    /// A `width` x `height` ramp with a stride wider than the rows.
    fn ramp(width: usize, height: usize) -> (Vec<u8>, usize) {
        let stride = width + 5;
        let mut data = vec![0u8; stride * height];
        for y in 0..height {
            for x in 0..width {
                data[y * stride + x] = ((x * 7 + y * 13 + (x * y) % 11) % 256) as u8;
            }
        }
        (data, stride)
    }

    /// The 2x2 box reduction of a strided view, tight rows (the reference).
    fn box_of(view: BorrowedLuma<'_>) -> Vec<u8> {
        let (w, h) = (view.width() / 2, view.height() / 2);
        let mut out = vec![0u8; w * h];
        for y in 0..h {
            for x in 0..w {
                let at = |dx: usize, dy: usize| {
                    u32::from(view.data()[(2 * y + dy) * view.stride() + 2 * x + dx])
                };
                out[y * w + x] = ((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1) + 2) / 4) as u8;
            }
        }
        out
    }

    fn level_data(levels: &FrameLevels, level: u8) -> Vec<u8> {
        use eidos_core::FrameLeaseCompat as _;
        levels.level(level).expect("level").planes()[0]
            .data()
            .to_vec()
    }

    #[test]
    fn exact_provided_levels_are_attached_and_the_rest_built() {
        let (data, stride) = ramp(64, 48);
        let view = BorrowedLuma::grey(&data, 64, 48, stride).expect("grey view");
        let half = box_of(view.as_borrowed());
        let quarter_src = BorrowedLuma::grey(&half, 32, 24, 32).expect("grey view");
        let quarter = box_of(quarter_src);
        let levels = [
            BorrowedLuma::grey(&half, 32, 24, 32).expect("grey view"),
            BorrowedLuma::grey(&quarter, 16, 12, 16).expect("grey view"),
        ];
        let pools = LevelPools::lazy(64, 48, 2);
        let (_frame, built) = lease(
            view,
            &pools,
            3,
            Some(Provided {
                views: &levels,
                trusted: false,
            }),
        )
        .expect("lease");
        assert_eq!(level_data(&built, 1), half);
        assert_eq!(level_data(&built, 2), quarter);
    }

    #[test]
    fn an_approximate_level_is_rejected_and_rebuilt_unless_trusted() {
        let (data, stride) = ramp(64, 48);
        let view = BorrowedLuma::grey(&data, 64, 48, stride).expect("grey view");
        let exact = box_of(view.as_borrowed());
        // One output off by one, on a sampled row: not the box reduction.
        let mut approx = exact.clone();
        approx[0] = approx[0].wrapping_add(1);
        let levels = [BorrowedLuma::grey(&approx, 32, 24, 32).expect("grey view")];
        let pools = LevelPools::lazy(64, 48, 2);
        let (_checked_frame, checked) = lease(
            view.as_borrowed(),
            &pools,
            0,
            Some(Provided {
                views: &levels,
                trusted: false,
            }),
        )
        .expect("lease");
        assert_eq!(level_data(&checked, 1), exact, "rebuilt by the mapper");
        let (_trusted_frame, trusted) = lease(
            view,
            &pools,
            0,
            Some(Provided {
                views: &levels,
                trusted: true,
            }),
        )
        .expect("lease");
        assert_eq!(level_data(&trusted, 1), approx, "used as provided");
    }

    #[test]
    fn a_level_after_a_rejected_one_is_not_used() {
        let (data, stride) = ramp(64, 48);
        let view = BorrowedLuma::grey(&data, 64, 48, stride).expect("grey view");
        let mut half = box_of(view.as_borrowed());
        half[5] = half[5].wrapping_add(2);
        let quarter = box_of(BorrowedLuma::grey(&half, 32, 24, 32).expect("grey view"));
        let levels = [
            BorrowedLuma::grey(&half, 32, 24, 32).expect("grey view"),
            BorrowedLuma::grey(&quarter, 16, 12, 16).expect("grey view"),
        ];
        let pools = LevelPools::lazy(64, 48, 2);
        let (_frame, built) = lease(
            view,
            &pools,
            0,
            Some(Provided {
                views: &levels,
                trusted: false,
            }),
        )
        .expect("lease");
        assert!(built.level(2).is_none(), "nothing after a rejected level");
        assert_ne!(level_data(&built, 1), half);
    }

    /// A mapper for the map-state tests: a pinhole camera, no frames.
    fn bare_mapper() -> LiveMapper {
        let camera = CameraCalibration {
            intrinsics: CameraIntrinsics {
                fx: 500.0,
                fy: 500.0,
                cx: 320.0,
                cy: 240.0,
                skew: 0.0,
            },
            distortion: eidos_calibration::DistortionCoefficients::default(),
            undistort_iters: 5,
            lens_model: eidos_calibration::LensModel::Pinhole,
        };
        LiveMapper::new(MapperConfig::new(0.2, 640, 480), CameraSetup::Known(camera))
    }

    fn settled_point(id: u32, at: Point3, observations: u16) -> MapPoint {
        MapPoint {
            id,
            cell: NO_CELL,
            observations,
            p: at,
            created: id as usize,
            grey: 0,
            valid: true,
            confident: true,
            covariance: [[0.0; 3]; 3],
            prior: false,
            promoted: false,
            doubted: false,
        }
    }

    #[test]
    fn a_full_cell_evicts_its_least_observed_point_and_ids_stay() {
        let mut m = bare_mapper();
        // Points in one cell 2 m ahead and one in a cell of its own, each with
        // a descriptor row. The first visit (frame 10) settles 101 and 102,
        // and the lone 200; the cell keeps two. A revisit (frame 500) adds
        // 103..=109: the cell keeps its two most observed. 100 has a track.
        let at = |k: u32| Point3 {
            x: 0.001 * f64::from(k),
            y: 0.0,
            z: 2.0,
        };
        let add = |m: &mut LiveMapper, id: u32, p: Point3, observations: u16| {
            let slot = m.map.points.len();
            m.map.points.push(settled_point(id, p, observations));
            m.map.map_desc.push_bytes(&[slot as u8; 32]).expect("row");
            m.map.desc_point.push(slot);
            m.map.unsettled.push(slot as u32);
        };
        for k in 0..3 {
            add(&mut m, 100 + k, at(k), 10 + k as u16);
        }
        add(
            &mut m,
            200,
            Point3 {
                x: 1.5,
                y: 0.0,
                z: 2.0,
            },
            0,
        );
        m.front.tracks.push(Track {
            id: 0,
            obs: vec![Obs::new(10, PixelCoordinate { u: 1.0, v: 1.0 })],
            seen: 1,
            point: Some(0),
            alive: true,
            candidate: false,
            patch: None,
        });
        m.map.poses.insert(10, se3_identity());
        m.map.reported = vec![true; 4];
        budget_points(&mut m.map, &mut m.front, 10).expect("budget");
        assert!(m.map.points.iter().all(|p| p.valid));
        for k in 3..10 {
            add(&mut m, 100 + k, at(k), 10 + k as u16);
        }
        m.map.poses.insert(500, se3_identity());
        m.map.reported.resize(11, true);
        budget_points(&mut m.map, &mut m.front, 500).expect("budget");
        let valid: Vec<u32> = m
            .map
            .points
            .iter()
            .filter(|p| p.valid)
            .map(|p| p.id)
            .collect();
        assert_eq!(valid, vec![100, 200, 108, 109]);
        let mut removed = m.map.delta.removed_point_ids.clone();
        removed.sort_unstable();
        assert_eq!(
            removed,
            (101..=107).filter(|&id| id != 100).collect::<Vec<u32>>()
        );
        assert_eq!(m.map.dead, 7);
        // Freeing the dead slots moves nothing: ids, the kept descriptor rows
        // and the track's slot stay, and the dead slots are free, lowest first.
        m.map.in_use = vec![false; m.map.points.len()];
        m.map.in_use[0] = true;
        free_dead_points(&mut m.map);
        let ids: Vec<u32> = m.map.points.iter().map(|p| p.id).collect();
        let f = FREE_ID;
        assert_eq!(ids, vec![100, f, f, 200, f, f, f, f, f, 108, 109]);
        assert_eq!(m.map.desc_point, vec![0, 3, 9, 10]);
        let mut row = [0u8; 32];
        m.map.map_desc.row_bytes(2, &mut row);
        assert_eq!(row, [9u8; 32]);
        assert_eq!(m.front.tracks[0].point, Some(0));
        assert_eq!(m.map.unsettled, vec![0]);
        assert_eq!(m.map.dead, 0);
        assert_eq!(m.map.free.last(), Some(&1));
        assert_eq!(by_id(&m.map.points).collect::<Vec<_>>(), [0, 9, 10, 3]);
        let in_cells: usize = m.map.cells.values().map(|c| c.members.len()).sum();
        assert_eq!(in_cells, 3);
    }
}

#[cfg(test)]
mod stream_tests {
    use super::*;
    use eidos_calibration::se3_exp;

    /// Splitmix64 uniforms in (-1, 1).
    struct Uniforms(u64);

    impl Uniforms {
        fn next(&mut self) -> f64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^= z >> 31;
            2.0 * ((z >> 11) as f64 / (1u64 << 53) as f64) - 1.0
        }
    }

    fn random_pose(n: &mut Uniforms) -> Se3Transform {
        se3_exp([
            n.next(),
            n.next(),
            n.next(),
            2.0 * n.next(),
            2.0 * n.next(),
            2.0 * n.next(),
        ])
    }

    /// A loop correction's stream record moves a consumer's pose (held in
    /// the reference frame) where the mapper's own per-frame correction moves
    /// the map's pose.
    #[test]
    fn a_loop_span_correction_matches_the_per_frame_move() {
        let mut n = Uniforms(7);
        for _ in 0..50 {
            let (old, fixed, p, to_ref) = (
                random_pose(&mut n),
                random_pose(&mut n),
                random_pose(&mut n),
                random_pose(&mut n),
            );
            let s = 1.0 + 0.3 * n.next();
            // The mapper's move of a frame hanging from `old`.
            let relative = se3_compose(se3_inverse(old), p);
            let t = relative.translation;
            let want = se3_compose(
                fixed,
                Se3Transform {
                    rotation: relative.rotation,
                    translation: Translation3 {
                        x: s * t.x,
                        y: s * t.y,
                        z: s * t.z,
                    },
                },
            );
            let mut stream = TrajectoryDelta::default();
            let mut revision = 0;
            stream_correction(
                &mut stream,
                &mut revision,
                &to_ref,
                (3, 9),
                loop_segment_move(&old, &fixed, s),
            );
            let got = stream.corrections[0].apply(&to_reference(&to_ref, &p));
            let want = to_reference(&to_ref, &want);
            assert!(distance(got.translation, want.translation) < 1e-9);
            for i in 0..3 {
                for j in 0..3 {
                    assert!((got.rotation.m[i][j] - want.rotation.m[i][j]).abs() < 1e-9);
                }
            }
        }
    }

    #[test]
    fn a_frame_store_keeps_what_it_is_told_past_the_window() {
        let mut v: FrameVec<usize> = FrameVec::default();
        for f in 0..20 {
            v.insert(f, f);
        }
        v.retire(10, |f| f % 5 == 0);
        assert_eq!(
            v.keys().collect::<Vec<_>>(),
            [0, 5, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19]
        );
        assert_eq!(v.len(), 12);
        assert_eq!(v.get(&5), Some(&5));
        assert_eq!(v.get(&6), None);
        // Ranges that start after, inside, before and past the kept part.
        let frames = |v: &mut FrameVec<usize>, r: RangeInclusive<usize>| {
            v.range_mut(r).map(|(f, _)| f).collect::<Vec<_>>()
        };
        assert_eq!(frames(&mut v, 12..=14), [12, 13, 14]);
        assert_eq!(frames(&mut v, 3..=11), [5, 10, 11]);
        assert_eq!(frames(&mut v, 0..=4), [0]);
        assert_eq!(frames(&mut v, 18..=40), [18, 19]);
        assert!(frames(&mut v, 30..=40).is_empty());
        v.insert(2, 2);
        v.retain_old(|f| f != 0);
        assert_eq!(v.keys().take(3).collect::<Vec<_>>(), [2, 5, 10]);
    }
}

#[cfg(test)]
mod lone_hold_tests {
    use super::*;
    use eidos_aruco::{
        ArucoDetection2d, ArucoDetections, ArucoQuad, PointF, PointI, RefinedCorners, RefinedQuad,
        ValidatedDetections,
    };
    use eidos_calibration::{
        CameraIntrinsics, DistortionCoefficients, LensModel, PnpRefineConfig, solve_square_pnp,
    };
    use eidos_detectors::aruco::TrackedTagOutput;

    const SIDE: f64 = 0.2;

    fn camera() -> CameraCalibration {
        CameraCalibration {
            intrinsics: CameraIntrinsics {
                fx: 500.0,
                fy: 500.0,
                cx: 320.0,
                cy: 240.0,
                skew: 0.0,
            },
            distortion: DistortionCoefficients::default(),
            undistort_iters: 20,
            lens_model: LensModel::Pinhole,
        }
    }

    /// The tag's corners seen through `camera_from_tag` (rotation rows, translation).
    fn project(r: &[[f64; 3]; 3], t: [f64; 3]) -> [PointF; 4] {
        let i = camera().intrinsics;
        square_object_corners(SIDE).map(|c| {
            let p = [0, 1, 2].map(|k| r[k][0] * c.x + r[k][1] * c.y + r[k][2] * c.z + t[k]);
            PointF {
                x: (i.fx * p[0] / p[2] + i.cx) as f32,
                y: (i.fy * p[1] / p[2] + i.cy) as f32,
            }
        })
    }

    /// The camera `d` metres from the tag, turned `phi` about the vertical so it
    /// looks at the tag's centre: (camera_from_tag rotation, translation, centre).
    fn truth(phi: f64, d: f64) -> ([[f64; 3]; 3], [f64; 3], [f64; 3]) {
        let (s, c) = phi.sin_cos();
        let r = [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]];
        let centre = [d * s, 0.0, -d * c];
        let t = [0, 1, 2].map(|k| -(0..3).map(|j| r[k][j] * centre[j]).sum::<f64>());
        (r, t, centre)
    }

    fn tag_output(corners: [PointF; 4]) -> TrackedTagOutput {
        let quad = corners.map(|p| PointI {
            x: p.x.round() as i32,
            y: p.y.round() as i32,
        });
        TrackedTagOutput {
            validated: ValidatedDetections {
                kept: ArucoDetections {
                    items: vec![ArucoDetection2d {
                        id: 7,
                        rotation: 0,
                        hamming_distance: 0,
                        quad: ArucoQuad { corners: quad },
                    }],
                },
                rejected: Vec::new(),
            },
            corners: RefinedCorners::default(),
            refined: RefinedCorners {
                items: vec![RefinedQuad {
                    corners,
                    refined: true,
                }],
            },
        }
    }

    /// The bad frames' corners: the other branch of the tag's planar pose pair,
    /// out of square by 3.5 px a corner so that no pose fits them within
    /// `LONE_HOLD_RMS_PX`.
    fn wrong_branch(r: &[[f64; 3]; 3], t: [f64; 3]) -> [PointF; 4] {
        let seen = project(r, t).map(|p| PixelCoordinate {
            u: f64::from(p.x),
            v: f64::from(p.y),
        });
        let sol = solve_square_pnp(&seen, SIDE, &camera(), PnpRefineConfig::default())
            .expect("the tag solves");
        let other = std::iter::once(sol.best)
            .chain(sol.alternative)
            .max_by(|a, b| {
                let tilt = |c: &eidos_calibration::PoseCandidate| {
                    (c.camera_from_object.rotation.m[0][2] - r[0][2]).abs()
                };
                tilt(a).total_cmp(&tilt(b))
            })
            .expect("a candidate");
        let tr = other.camera_from_object.translation;
        let mut corners = project(&other.camera_from_object.rotation.m, [tr.x, tr.y, tr.z]);
        for (n, (dx, dy)) in [(3.5, 3.5), (3.5, -3.5), (-3.5, -3.5), (-3.5, 3.5)]
            .into_iter()
            .enumerate()
        {
            corners[n].x += dx;
            corners[n].y += dy;
        }
        corners
    }

    /// One bad frame (60..64): the committed pose's error and the weak
    /// output's error, in cm, and the tracking state.
    #[derive(Debug)]
    struct BadFrame {
        posed_cm: Option<f64>,
        weak_cm: Option<f64>,
        state: TrackingState,
    }

    /// The run's bad frames, then the worst committed error after them (cm)
    /// and how many frames after them were committed.
    struct Run {
        bad: Vec<BadFrame>,
        after_worst_cm: f64,
        after_posed: usize,
    }

    fn run(hold: bool) -> Run {
        LONE_RMS_HOLD.with(|c| c.set(hold));
        let mut mapper = LiveMapper::new(
            MapperConfig::new(SIDE, 640, 480),
            CameraSetup::Known(camera()),
        );
        let pixels = vec![0u8; 640 * 480];
        let err = |t: &Translation3, c: &[f64; 3]| {
            ((t.x - c[0]).powi(2) + (t.y - c[1]).powi(2) + (t.z - c[2]).powi(2)).sqrt() * 100.0
        };
        let mut run = Run {
            bad: Vec::new(),
            after_worst_cm: 0.0,
            after_posed: 0,
        };
        for k in 0..120usize {
            let (r, t, centre) = truth((20.0 + 0.3 * k as f64).to_radians(), 2.0);
            let corners = if (60..64).contains(&k) {
                wrong_branch(&r, t)
            } else {
                project(&r, t)
            };
            let tags = tag_output(corners);
            let out = mapper
                .process(
                    FrameInput::copied(
                        k as i64 * 33_333_333,
                        BorrowedLuma::grey(&pixels, 640, 480, 640).expect("grey view"),
                    )
                    .with_tags(&tags),
                )
                .expect("a valid frame");
            let posed_cm = out
                .pose
                .as_ref()
                .map(|p| err(&p.reference_from_camera.translation, &centre));
            if (60..64).contains(&k) {
                run.bad.push(BadFrame {
                    posed_cm,
                    weak_cm: out
                        .weak
                        .as_ref()
                        .map(|w| err(&w.reference_from_camera.translation, &centre)),
                    state: out.status.state,
                });
            } else if k >= 64 {
                run.after_posed += usize::from(posed_cm.is_some());
                run.after_worst_cm = run.after_worst_cm.max(posed_cm.unwrap_or(0.0));
            }
        }
        LONE_RMS_HOLD.with(|c| c.set(true));
        run
    }

    /// A lone 40 px tag whose corners give the wrong branch of its pose pair
    /// and fit no pose within `LONE_HOLD_RMS_PX`, on no map points (the frames
    /// are blank): held, output as weak, and the track coasts; without the
    /// hold the same frames commit the wrong branch about 70 cm off.
    #[test]
    fn a_lone_tag_fitting_badly_on_few_points_is_held() {
        let held = run(true);
        let open = run(false);
        // The first two bad frames are a jump the mapper does not confirm
        // either way; the hold decides the rest.
        assert!(
            held.bad.iter().all(|f| f.posed_cm.is_none()),
            "{:?}",
            held.bad
        );
        assert!(
            held.bad[2..]
                .iter()
                .all(|f| f.weak_cm.is_some() && f.state == TrackingState::Coasting),
            "{:?}",
            held.bad
        );
        assert!(
            open.bad[2..]
                .iter()
                .all(|f| f.posed_cm.is_some_and(|e| e > 30.0)),
            "without the hold the wrong branch commits: {:?}",
            open.bad
        );
        // The track resumes on the clean frames either way.
        assert!(held.after_posed > 40, "{} frames after", held.after_posed);
        assert!(
            held.after_worst_cm < 1.0 && open.after_worst_cm < 1.0,
            "{} {}",
            held.after_worst_cm,
            open.after_worst_cm
        );
    }
}

#[cfg(test)]
mod tag_refinement_tests {
    use super::*;

    fn at_x(x: f64) -> (Se3Transform, [PixelCoordinate; 4]) {
        let mut p = se3_identity();
        p.translation = Translation3 { x, y: 0.0, z: 0.0 };
        (p, [PixelCoordinate { u: 0.0, v: 0.0 }; 4])
    }

    #[test]
    fn thinning_pending_sightings_preserves_baseline_endpoints() {
        let mut seen = vec![
            at_x(0.00),
            at_x(0.10),
            at_x(0.12),
            at_x(0.13),
            at_x(0.30),
            at_x(0.50),
        ];
        thin_pending_sightings(&mut seen);
        assert_eq!(seen.len(), 5);
        assert_eq!(seen.first().unwrap().0.translation.x, 0.00);
        assert_eq!(seen.last().unwrap().0.translation.x, 0.50);
        // The tightest interior sample (0.12 or 0.13, 0.01 m apart) was dropped.
        let xs: Vec<f64> = seen.iter().map(|(p, _)| p.translation.x).collect();
        assert!(xs.contains(&0.10) && xs.contains(&0.30), "{xs:?}");
    }

    #[test]
    fn tag_map_due_triggers_on_covisible_unrefined_tag_until_refined() {
        let mut tags = BTreeMap::new();
        tags.insert(10, (se3_identity(), 0));
        tags.insert(8, (se3_identity(), 245));
        let mut refined = BTreeSet::new();
        refined.insert(10);
        let keyframes: Vec<usize> = (0..12).map(|k| k * KEYFRAME_EVERY).collect();
        let mut kf_sightings: SortedFrames<Vec<Sighting>> = SortedFrames::default();
        let sighting = |id| Sighting {
            id,
            corners: [PixelCoordinate { u: 0.0, v: 0.0 }; 4],
        };
        kf_sightings.insert(260, vec![sighting(10), sighting(8)]);
        kf_sightings.insert(265, vec![sighting(8)]);
        // Frame 260 is a 2*KEYFRAME_EVERY tick seeing both mapped tags (8 unrefined).
        assert!(tag_map_due(&tags, &refined, &keyframes, &kf_sightings, 260));
        // A keyframe seeing only the lone unrefined tag does not trigger co-visible refit.
        assert!(!tag_map_due(
            &tags,
            &refined,
            &keyframes,
            &kf_sightings,
            265
        ));
        // Once tag 8 is refined, frame 260 no longer triggers an extra tag_map solve.
        refined.insert(8);
        assert!(!tag_map_due(
            &tags,
            &refined,
            &keyframes,
            &kf_sightings,
            260
        ));
    }
}
