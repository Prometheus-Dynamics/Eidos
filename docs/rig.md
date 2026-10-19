# Camera rigs

`eidos-calibration` models several calibrated cameras fixed to one body (a
rig), calibrates their extrinsics, and estimates the rig's pose from tags
with known poses. The types are plain data the caller owns; with the
`serde` feature they serialise (`Rig::to_json_string`, `from_json_str`).

## Frames and conventions

- A camera frame is optical: `x` right, `y` down, `z` forward.
- `RigCamera::camera_from_rig` maps rig-frame points into the camera frame
  (`rig_from_camera()` is its inverse; `extrinsics()` gives the
  `CameraExtrinsics` the single-camera `MultiTagPoseSolver` takes).
- The rig's pose in the caller's reference frame is `reference_from_rig`.
- Tag frames are those of `square_object_corners`: origin at the marker
  centre, `x` right and `y` down its face, `z` into the marker.
- Covariances are 6x6 over a right (body-frame) perturbation, rotation
  first: the true pose is `pose * (R(w), v)` for the error `[w, v]`.

## Rig pose from known tags

`RigPoseSolver::solve_into(observations, rig, map, timestamp_ns, out)`
takes every tag every camera sees (`RigTagObservation`: camera index and
`TagCorners` in pixels of the distorted image) and a `KnownTagPoses` map
(tag id, side, `reference_from_tag`):

1. each seen known tag is solved alone in its camera (IPPE, both poses,
   refined through the lens model);
2. each tag pose becomes a rig hypothesis, scored on every corner in every
   camera with a truncated error. A single tag is a minimal sample, so all
   hypotheses of the largest tags are tried (up to `max_hypothesis_tags`)
   rather than drawn at random; the best few distinct ones are refined on
   all corners with a Cauchy loss narrowed in three stages, then scored
   again. This rejects wrong detections, and lets a second tag or a second
   camera settle a small tag's flip;
3. the winner is refined jointly over all cameras and inlier corners
   (Levenberg-Marquardt, Huber by default), outlier tags are dropped and the
   pose refined again;
4. the result (`RigPoseEstimate`) holds `pose: RigPose` (`timestamp_ns`,
   `reference_from_rig`, `covariance`), the RMS error, the inlier count,
   the cameras used, an ambiguity ratio, and each tag's corner residuals and
   inlier flag.

The covariance is `pixel_sigma^2 (J^T W J)^-1` at the solution; with the
noise right it matches the spread of repeated solves (tested over 150 noisy
frames). `RigPose::position_covariance` rotates the position block into the
reference frame. One camera with one tag works (the tag's own IPPE choice,
with its ambiguity); cameras that see nothing add nothing. A caller's filter
takes `RigPose` as a pose prior at its timestamp.

Scratch is kept between calls: after `reserve` and `out.tags.reserve`, a
frame allocates nothing.

### Timing

`rig_pose_timing` (in `eidos-benches`) solves synthetic frames from a
4-camera rig in a room with 8 known 16 cm tags about 3 m away (about 8 tag
observations per frame, 0.5 px corner noise, one outlier every 10th frame):

```bash
cargo run --release -p eidos-benches --bin rig_pose_timing -- --frames 5000
```

On an AMD Ryzen 9 5900X, one pinned core: p50 116 us, p90 230-270 us, p99
about 360 us, mean 136 us. The per-tag IPPE refinement
(`tag_refine.max_iterations`, default 20) is about half of the median: at 0
iterations the median is 65 us with the same accuracy on this scene. Frames
with an outlier are the slow tail, since they screen every hypothesis.

## Rig extrinsic calibration

`calibrate_rig(cameras, targets, views, config)` solves every camera's
`camera_from_rig` from synchronised views (`RigTargetView`: frame, camera,
target, object points and pixels). Views come from the board detectors'
`CalibrationView` (`RigTargetView::from_calibration_view`) or from tags of a
`KnownTagPoses` map (`RigTargetView::from_tags`). Each target is:

- `RigTarget::Moving` (the default): a board carried around, one pose
  relative to the rig per frame;
- `RigTarget::Static`: fixed in the scene at an unknown pose, with a rig pose
  per frame;
- `RigTarget::Known(reference_from_target)`: fixed at a given pose (a
  surveyed tag map, at the identity for `from_tags` views).

The reference camera (`config.reference_camera`, held at
`reference_camera_from_rig`) fixes the rig frame; the known targets, or the
lowest static target, fix the reference frame. Cameras need not overlap: a
static or known target seen by different cameras in different frames ties
them through the rig's motion. Initialisation walks the views from the fixed
poses (homography or DLT per view, refined), and places a camera that only
shares static targets across time by a hand-eye solve (`A X = X B`), which
needs the rig to rotate about more than one axis. Levenberg-Marquardt then
refines every pose, and with `refine_intrinsics` each camera's `fx`, `fy`,
`cx`, `cy` and lens coefficients, with a robust loss; points left more than
`outlier_threshold_px` off are dropped and the problem solved again.

`RigCalibrationFit` reports the rig, the moving targets' poses, the rig's
pose per frame and the static targets' poses, the RMS error per camera and
per view, the dropped points, and each camera's extrinsic covariance (the
reference camera's is zero). The problem is solved from per-point residual
blocks with analytic pose Jacobians. Each view's chain holds at most one
per-frame pose (a frame's or a moving target's), so those poses are
eliminated block by block (Schur complement) and only the cameras, the
static targets and the intrinsics are factored densely: a 717-keyframe
tag-map bundle adjustment solves in about 0.2 s on an x86 core and 0.5 s
on a Cortex-A76 (the dense solve took over ten minutes on the same x86
host).

## Validation

`crates/calibration/src/tests/rig.rs` builds synthetic rigs of 2 to 4
cameras with known extrinsics and checks against the truth: the rig pose
with 0.5 px noise (under 1 cm and 0.15 degrees with 8 tags around the rig,
the error within the covariance), shifted and misidentified detections,
an ambiguous single tag settled by a second camera, one camera and one
tag, cameras that see nothing, unknown ids and cameras outside the rig; and
calibration from a known tag map (with wild points), from two static boards
seen by three cameras that never see one board at the same time, and from a
moving board with intrinsics refined, each camera's error checked against
its covariance.
