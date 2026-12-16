# Tag and multi-tag camera pose

How Eidos turns marker corners into poses, through a pinhole or fisheye
lens, and how well it does against synthetic ground truth and OpenCV.

## Pipeline

1. **Unproject.** Each corner pixel goes through the inverse intrinsics and
   the inverse of the calibration's lens model to an undistorted normalized
   point (`x/z`, `y/z`): `eidos_calibration::unproject_pixel`.
   - `LensModel::Pinhole`: Brown-Conrady with OpenCV's 8 coefficients
     (`k1`, `k2`, `k3` over `k4`, `k5`, `k6`; tangential `p1`, `p2`),
     inverted by 2D Newton steps with the analytic Jacobian.
   - `LensModel::Fisheye`: the equidistant model of `cv::fisheye`,
     `theta_d = theta (1 + k1 theta^2 + k2 theta^4 + k3 theta^6 + k4 theta^8)`,
     inverted by Newton steps on `theta`. Rays at or past 90 degrees off axis
     have no unprojection and the tag is not solved.
   - Both iterate to convergence (`undistort_norm`), unlike
     `undistort_iter`'s fixed number of fixed-point steps, which on a
     fisheye lens is still more than 0.1 off (normalized) at 70 degrees.
2. **IPPE.** The homography of the square (tag frame below) to those
   points gives both planar poses in closed form (Collins and Bartoli,
   "Infinitesimal Plane-Based Pose Estimation", IJCV 2014):
   `eidos_calibration::ippe_square`.
3. **Refine in the distorted image.** Each pose is refined by
   Levenberg-Marquardt over a 6-parameter increment (left-multiplied
   axis-angle and translation), minimising the pixel residuals of the
   corners *projected through the same lens model*, with analytic
   Jacobians: `refine_pose_lm` (L2 for a tag; Huber or Cauchy for the
   multi-tag solve). Noise is isotropic in the distorted image, not in the
   undistorted one, so this is the maximum-likelihood pose for Gaussian
   corner noise.
4. **Report.** `solve_square_pnp` returns the better refined pose and the
   other closed-form IPPE branch, each with its own RMS reprojection error
   in pixels. Near head-on, both refinements can reach the same minimum.
   Keeping the original branch farther from the best rotation preserves
   the alternative in that case. The alternative is absent if the initial
   rotations differ by less than about 0.057° or it cannot be projected.

   The ambiguity score compares the **initial** pixel errors on the best
   branch and the other branch. For errors `a` and `b`, the ratio is
   `min(1, sqrt((a² + f²) / (b² + f²)))`. The RMS floor `f` is about
   0.21 px for 0.3 px of corner noise per coordinate. The ratio is weighted
   by `c² / (c² + c₀²)`, where `c = 2 sin(angle / 2)` for the angle between
   the starting rotations and `c₀` is the chord for 3°. A score near 1
   means two distinct branches fit about equally well. A missing alternative
   scores zero. Filters based on object-space error should continue to
   compute that error separately for each returned pose.

   When detector characterization supplies an independent standard
   deviation `σ` in pixels per corner coordinate, the native
   `solve_square_pnp_with_corner_sigma` and
   `MultiTagPoseSolver::solve_with_corner_sigma_into` use `f = σ / √2`.
   Both keep the same poses and reprojection errors. A one-inlier map
   forwards the adjusted single-tag score to fusion. Joint scores still
   compare camera hypotheses. Use the default solver when the noise is
   unknown. A square fit leaves only two residual degrees of freedom and
   even a mirrored pose can fit closely.

   After a relocalization the live mapper does not choose between them frame
   by frame for a lone tag with few points: it fuses the tag's pose with the
   last live pose along the poorly measured directions (see
   `docs/mapping.md`, Pose).

Nothing allocates: the square solver works on arrays and the refinement
streams its 6x6 normal equations over the caller's slices.

### Frames and naming

Transforms are named `a_from_b`: a point `p` of frame `b` is `R p + t` in
frame `a` (`Se3Transform`, rotation `R`, translation `t`). Composition
reads right to left: `a_from_c = a_from_b * b_from_c`.

- **Camera (optical) frame**: origin at the camera centre, `+X` right in
  the image, `+Y` down in the image, `+Z` forward, out of the lens along
  the optical axis. A camera-frame point `(x, y, z)` with `z > 0` projects
  to `u = fx x/z + skew y/z + cx`, `v = fy y/z + cy` before distortion
  (`project_camera_point_with_jacobian`).
- **Tag (object) frame and corner order.** This is the one statement of
  the convention; everything else in Eidos follows it.
  - **The print.** A tag "as printed" is OpenCV's marker image for the
    ArUco dictionaries and the AprilTag library's `apriltag_to_image` for
    the AprilTag families (16h5, 25h9, 36h10, 36h11): the official tag
    images, and WPILib's, which are the same bitmaps.
    `tools/apriltag_dictionaries.py` writes Eidos's AprilTag tables from
    the AprilTag library's code tables.
  - **Corner order.** Corner 0 is the black square's top-left corner as
    printed, then clockwise as seen from the front: 0 `(-s/2, -s/2, 0)`
    top-left, 1 `(+s/2, -s/2, 0)` top-right, 2 `(+s/2, +s/2, 0)`
    bottom-right, 3 `(-s/2, +s/2, 0)` bottom-left, with `s` the side of
    the black square (`square_object_corners(side)`). Detections report
    this order, whatever the tag's rotation in the image.
  - **Axes.** Origin at the centre of the black square; `+X` along the top
    edge, from corner 0 to corner 1 (right as printed); `+Y` down the left
    edge, from corner 0 to corner 3; `+Z = X x Y` into the tag, away from
    its printed face. A camera sees the face from the tag's `-Z` side.
  - **The AprilTag library.** Its `p[0..4]` are bottom-left, bottom-right,
    top-right, top-left as printed: `p[i]` is Eidos's corner
    `[3, 2, 1, 0][i]` (`apriltag_library_order`). Its tag frame
    (`estimate_tag_pose`) is Eidos's.
  - **OpenCV.** For the ArUco dictionaries OpenCV's corners and
    `SOLVEPNP_IPPE_SQUARE` square are Eidos's corners. For the AprilTag
    families OpenCV's dictionaries are a half turn from the print: its
    corner `i` is Eidos's corner `[2, 3, 0, 1][i]` (`opencv_order`), and
    its tag frame is turned half a turn about the face normal.
  - **A field layout with `+X` out of the face.** A layout that gives each
    tag a centre and a rotation of a frame with `+X` out of the printed
    face, `+Z` up the print and `+Y` to the right of a viewer facing it
    (WPILib's) is turned into Eidos's tag frame by one fixed rotation:
    `reference_from_tag = reference_from_layout_tag * R` with `R`'s columns
    `(+Y, -Z, -X)` of the layout tag frame (Eidos `+X` is layout `+Y`, `+Y`
    is `-Z`, `+Z` is `-X`).
  - **The check.** `crates/detectors/tests/tag_orientation_truth.rs`
    renders the AprilTag library's own images (and OpenCV's for one ArUco
    dictionary) at field-layout poses through a known pinhole and checks
    each detection's corners, each tag's pose and the multi-tag camera pose
    against the truth; a tag printed upside down fails it.
  - **Before 2026-12-10** (Eidos dev before the rev that adds the check),
    Eidos's AprilTag tables were OpenCV's, so for the AprilTag families
    corner 0 was the printed bottom-right and the tag frame was turned half
    a turn about the face normal.
- A tag pose is `camera_from_tag`. Seen head-on with the marker upright,
  its rotation is the identity: the tag's `+X`, `+Y`, `+Z` are the
  camera's.
- OpenCV's `SOLVEPNP_IPPE_SQUARE` object frame has `y` up and `z` out of
  the marker: `R_eidos = R_opencv * diag(1, -1, -1)`, same translation
  (for the AprilTag families, after `opencv_order` on its corners).

### Uncalibrated

Pose needs the intrinsics. `CameraCalibration::status()` is
`CalibrationStatus::Uncalibrated` when `fx` or `fy` is not positive and
finite, or any other camera value is not finite. Then nothing is solved
and nothing is assumed: `solve_square_pnp` returns `None`,
`TagPoseSolutions::status` and `MultiTagPose::status` say
`Uncalibrated` with no poses, and `TagPoseEstimator::apply` /
`apply_refined_into` (whose `TagPoses` carry no status) return an error.
The Daedalus pose nodes solve only with a `camera` input; without one they
report `uncalibrated`, and with a camera whose `width` / `height` differ
from the frame's they report `image_size_mismatch`
(`CalibrationStatus::ImageSizeMismatch`). There is no angle-only or
relative output while uncalibrated.

## Camera pose from known tag poses

`MultiTagPoseSolver` (and `eidos_aruco::MultiTagPoseEstimator` on
detections) solves one camera pose in a reference frame the caller
defines, from every seen tag whose pose in that frame is known.

**Input.** `KnownTagPoses { tags }`, each a `KnownTag { id, side,
reference_from_tag }`:

- `side`: the edge length of the marker's black square, in the reference
  frame's length unit. Translations come out in the same unit.
- `reference_from_tag`: the tag frame above in the reference frame. The
  tag's corner `i` is at `reference_from_tag * square_object_corners(side)[i]`
  (`KnownTag::reference_corners`). For a tag whose printed face looks
  along the reference direction `n`, the third column of the rotation (the
  tag's `+Z`) is `-n`; the first column is the direction of the marker's
  top edge, left to right as seen from the front, and the second points
  down the marker.

**Solve.**

1. every known tag is solved on its own (both poses);
2. each tag's two poses become camera hypotheses
   (`camera_from_reference = camera_from_tag * inverse(reference_from_tag)`),
   scored on the corners of all tags with a truncated squared error; the
   best few distinct ones are refined on all corners with a Cauchy loss
   (scale: the inlier threshold), stopping once one explains every tag;
3. the best is refined with a Huber loss on the tags it explains; a tag
   whose corners stay off by more than `inlier_threshold_px` (root mean
   square) is an outlier; repeated until the inlier set settles.

**Result.** `MultiTagPose`:

- `camera_from_reference` and its inverse `reference_from_camera` (the
  camera's optical frame in the reference frame: the camera's position is
  its translation, its optical axis the third column of its rotation);
- `reference_from_rig` when the solve had `CameraExtrinsics {
  rig_from_camera }`, the camera's known pose on the body it is fixed to
  (`reference_from_rig = reference_from_camera * inverse(rig_from_camera)`).
  `CameraExtrinsics::from_flu_pose` takes the camera's pose given in a
  forward-left-up convention (`+X` forward along the optical axis, `+Y`
  left, `+Z` up) and composes `flu_from_optical()`, the optical frame in
  that convention (optical `+X` is `-Y`, optical `+Y` is `-Z`, optical
  `+Z` is `+X`);
- the inlier error and count, the ambiguity (one tag: its own; more: the
  error ratio to the best hypothesis rotated more than 5 degrees away),
  the counts of unknown and unsolved tags, and per tag its own solution,
  its pose implied by the joint solve (`camera_from_reference *
  reference_from_tag`), its error under it and whether it was an inlier.

### Rotation given

`MultiTagPoseSolver::solve_with_rotation_into` takes the rotation from
outside the image (the rig's rotation in the reference frame, e.g. a
rig's inertial heading with its pitch and roll; the camera's own rotation
when there are no extrinsics) and solves only where the camera is: three
parameters instead of six.

1. every known tag is solved on its own, as above (per-tag results are
   still reported);
2. each tag gives the camera translation for the given rotation in closed
   form (`translation_for_rotation`: linear least squares on the
   undistorted normalized corners), scored on all tags; the best few
   distinct ones are refined on all corners (`refine_translation_lm`,
   Cauchy loss);
3. the best is refined on the tags it explains (Huber), until the inlier
   set settles, as above.

The pose's rotation is the given one exactly, and `ambiguity` is 0: with
the rotation fixed there is no planar flip to choose between. A heading
that disagrees with the corners shows as a higher `rms_px`, fewer inlier
tags, or no solution (`valid` false); the tags-only pose is the fallback.
`solve_into` is unchanged by the mode (bit-identical results).

**Accuracy** (`yaw_given_replay`, the default detector on rendered
`synth_scene` video against its true poses; the given rotation is the
true one turned about the vertical by N(0, sigma)). Camera position error,
median, in metres:

| Scene, distance | Tags | Tags only | Given, exact | Given, 0.5 deg | Given, 1 deg |
|---|---:|---:|---:|---:|---:|
| backoff, 1-2 m | 1 | 0.039 | 0.003 | 0.010 | 0.017 |
| backoff, 3-4 m | 1 | 0.47 | 0.024 | 0.042 | 0.066 |
| backoff, 5-6 m | 1 | 1.04 | 0.049 | 0.068 | 0.087 |
| backoff, 3 tags, 5-6 m | 2+ | 0.81 | 0.044 | 0.063 | 0.098 |
| room 3840x2160, 2-3 m | 2+ | 0.0008 | 0.0005 | 0.016 | 0.033 |

Far tags, whose corners barely fix the rotation, gain the most. Close,
sharp tags fix it better than a 0.5 degree heading does, and there the
tags-only pose is the better one. Given the tags-only pose's own rotation,
the solve returns that pose (to 2e-6 m).

```text
synth_scene --scene backoff --fps 120 --seed 11 --out DIR   # BACKOFF_START=1.5 BACKOFF_FAR=5.5 [BACKOFF_TAGS=3]
yaw_given_replay DIR --yaw-sigma-deg 0.5 [--csv OUT.csv]
```

## Pose from general correspondences

For arbitrary (non-planar) 3D-2D correspondences, as visual odometry and
relocalization have them, `eidos_calibration` has OpenCV's `solvePnP`
solvers and `solvePnPRansac`. The solvers take undistorted normalized
points, so pinhole and fisheye cameras share them; `PnpSolver` (or
`solve_pnp` / `solve_pnp_ransac`) unprojects pixels through the lens model
and refines with `refine_pose_lm` in the distorted image. Poses are
`camera_from_object`.

| Eidos | OpenCV | Points | Method |
| --- | --- | --- | --- |
| `p3p` | `SOLVEPNP_P3P` | 3 | Lambda Twist: up to four poses, every depth positive |
| `epnp` | `SOLVEPNP_EPNP` | 4+ | four control points (three when planar), weights fitted by Levenberg-Marquardt |
| `sqpnp` | `SOLVEPNP_SQPNP` | 3+ | global minimum of the object-space error |
| `solve_pnp_ransac` | `solvePnPRansac` | 3+ | P3P (or EPnP) samples, adaptive count, LM on the inliers |

- `PnpMethod::P3p` solves on the first three points and picks among the
  poses by reprojection error over the rest (OpenCV takes exactly four).
  There is no `SOLVEPNP_AP3P`: it is another solver for the same three
  points.
- `PnpRansacConfig` defaults are OpenCV's (8 px, confidence 0.99, 100
  iterations); it takes a seed, and the same seed and input give the same
  result. A P3P sample scores each of its up to four poses; ties in the
  inlier count go to the lower truncated squared error. The inliers of the
  best sample are refined and recounted until the set settles.
- `PnpSolver` keeps its buffers and `solve_ransac_into` reuses the result's
  inlier list, so repeated solves allocate nothing once warm.

**Accuracy** (`crates/calibration/src/tests/pnp_general.rs`). Noise-free
scenes through both cameras: P3P finds the true pose among its solutions in
all but at most 2 of 2,000 random triples; EPnP (5 or more points) and
SQPnP are exact to 1e-7, planar and near-planar point sets (off-plane
spread 0 to 1e-2 of the extent) and 1 m clouds 15 m away included. With
exactly four points EPnP's weight fit has local minima: it is exact on
about three quarters of such scenes (OpenCV's EPnP on 35 %), where P3P and
SQPnP are exact on all. With 0.5 px noise and 60 points the refined pose is
within 0.3 degrees and 1 % of the truth. RANSAC with 20 % to 50 % gross
outliers keeps no outlier and at least 97 % of the inliers on both lenses.
Against OpenCV 4.13 on the same correspondences: unprojection to 1e-10, P3P
to 1e-9, both solvers to 1e-7 noise-free; with noise SQPnP's error is at or
below OpenCV's (whose SQP stops short: 2.7 % higher on the fisheye scene),
EPnP is within 5e-3 (OpenCV takes five Gauss-Newton steps on the weights)
and on a plane nearer the truth (3.2e-3 against 9.6e-3 rad), and RANSAC
finds OpenCV's inliers with a lower pixel error.

**Timing** (x86-64 host, one core, release, minimum of five runs of 200):

| Points | P3P | EPnP | SQPnP | RANSAC, 30 % outliers |
| --- | --- | --- | --- | --- |
| 10 | 1.3 to 2.7 us | 26 to 29 us | 26 to 30 us | 22 to 32 us |
| 100 | | 36 to 40 us | 31 to 33 us | 86 to 141 us |
| 1,000 | | 154 us | 65 to 69 us | 0.8 to 1.0 ms |

OpenCV 4.13 from Python on the same host: EPnP 48 / 62 / 279 us, SQPnP 15
/ 17 / 45 us, four-point P3P 12 us (each including a few microseconds of
call overhead).

## Accuracy

`crates/calibration/src/tests/pnp_synthetic.rs` (unit tests) and
`crates/aruco/tests/pose_allocations.rs` check, on corners rendered
through a 1280x800 pinhole camera (`fx` 910, strong barrel `k1` -0.29) and
an equidistant fisheye (`fx` 430, about 85 degrees to the image edge):
noise-free poses recovered to 1e-6 degrees; noisy poses within the
expected error; refinement in the distorted image fitting the pixels
better than the undistorted IPPE pose and recovering the truth better on
average; the flip reported with a low ambiguity when the view is oblique
and a high one when it is not; the multi-tag pose at the joint optimum with
several tags, a misplaced known tag rejected as an outlier, unknown ids
ignored, the rig pose through the extrinsics; and the uncalibrated status.

`crates/calibration/examples/pnp_opencv_compare.rs` compares with OpenCV
5.0 (`tools/opencv_pose_reference.cpp`) on the same 6000 synthetic
single-tag cases: 0.165 m tags 0.4 to 4 m away, up to 31 degrees
(pinhole) or 74 degrees (fisheye) off axis, tilted up to 63 degrees,
corner noise sigma 0, 0.5 and 1 px, 1000 cases each. Median (p90) error
against the truth:

| Camera | Noise | Method | Rotation, deg | Translation, % of distance | Flips |
| --- | --- | --- | --- | --- | --- |
| pinhole | 0 | Eidos | 0.0000 (0.0000) | 0.0000 (0.0000) | 0 |
| pinhole | 0 | OpenCV IPPE_SQUARE | 0.0000 (0.0031) | 0.0000 (0.0011) | 0 |
| pinhole | 0 | pre-change Eidos | 0.0001 (0.0415) | 0.0000 (0.0104) | 0 |
| pinhole | 0.5 | Eidos | 1.29 (9.78) | 0.42 (1.43) | 98 |
| pinhole | 0.5 | OpenCV IPPE_SQUARE | 1.33 (10.58) | 0.41 (1.45) | 105 |
| pinhole | 0.5 | OpenCV IPPE_SQUARE + refineLM | 1.31 (10.07) | 0.42 (1.43) | 102 |
| pinhole | 0.5 | pre-change Eidos | 10.97 (38.10) | 2.66 (17.41) | 525 |
| fisheye | 0 | Eidos | 0.0000 (0.0000) | 0.0000 (0.0000) | 0 |
| fisheye | 0 | OpenCV fisheye undistort + IPPE_SQUARE | 0.0000 (0.0000) | 0.0000 (0.0000) | 0 |
| fisheye | 0 | pre-change Eidos | 0.77 (23.84) | 0.22 (11.98) | 230 |
| fisheye | 0.5 | Eidos | 2.95 (25.83) | 0.92 (2.85) | 231 |
| fisheye | 0.5 | OpenCV fisheye undistort + IPPE_SQUARE | 3.06 (33.33) | 0.94 (2.84) | 249 |
| fisheye | 0.5 | OpenCV fisheye undistort + IPPE_SQUARE + refineLM | 3.06 (32.75) | 0.94 (2.85) | 246 |
| fisheye | 0.5 | pre-change Eidos | 24.04 (62.68) | 8.48 (35.82) | 763 |
| fisheye | 1 | Eidos | 6.86 (66.66) | 1.87 (5.86) | 410 |
| fisheye | 1 | OpenCV fisheye undistort + IPPE_SQUARE + refineLM | 6.84 (63.51) | 1.85 (5.79) | 414 |

"Flips" counts poses more than 10 degrees off, nearly all the other
planar solution of a small, distant or head-on tag; without them the
median rotation error at 0.5 px is 1.13 degrees (pinhole) and 2.12
degrees (fisheye) for Eidos and OpenCV alike. Per case, where both pick
the same planar solution, Eidos agrees with OpenCV's
`solvePnP(SOLVEPNP_IPPE_SQUARE)` + `solvePnPRefineLM` to 1.2e-5 degrees and
5e-8 of the distance (median, pinhole, 0.5 px): the same optimum. On the
fisheye camera OpenCV can only refine in undistorted coordinates
(`solvePnPRefineLM` has no fisheye model), so the results differ by 0.11
degrees (median), and Eidos picks the wrong planar solution as often or
less often. `cv::fisheye::solvePnP` gives the same poses as undistort +
`solvePnP`. "Pre-change Eidos" is the path `TagPoseEstimator` had before:
five fixed-point undistortion steps (and the fisheye `theta^8` term read
from `p1`, here 0) and a homography decomposition without refinement.

## Timing

Host (x86-64, one loaded core, `taskset -c 4`), mean per call:

| Call | Eidos | OpenCV 5.0 |
| --- | --- | --- |
| pinhole tag, IPPE only | 1.4 to 1.9 us | 9.1 us (`solvePnP` IPPE_SQUARE) |
| pinhole tag, IPPE + refinement of both poses | 6.7 to 9.5 us | 42 to 80 us (+ `solvePnPRefineLM`, one pose) |
| fisheye tag, IPPE only | 1.6 to 1.9 us | 9.3 us (undistort + IPPE_SQUARE) |
| fisheye tag, IPPE + refinement of both poses | 9.4 to 10.8 us | 43 to 83 us (+ refineLM, one pose) |
| fisheye multi-tag pose, 1 / 2 / 4 / 8 tags | 28 to 31 / 66 to 75 / 106 to 158 / 214 to 298 us | |

The ranges span repeated runs on the loaded host.

## Real frames, uncalibrated

No calibration exists for the recorded frames, so these runs
(`crates/daedalus/examples/pose_real_frames.rs`, the detector template
with its pose tail) check robustness and plausibility only, with
**assumed** calibrations; they are not accuracy.

- A recorded video (2042 frames of 1280x800 grey, AprilTag 36h11), assumed
  equidistant fisheye `fx = fy = 560`, centred, no distortion, 0.165 m
  tags: 3531 detections, all solved, none non-finite; reprojection error
  p50 0.18 px, p99 0.98 px (the alternative pose: p50 1.27 px); ambiguity
  p50 0.17, p90 1.0 (small tags). Consecutive frames of a tag move 27 mm
  (p50) and 1.7 degrees, with a translation second difference of 21 mm
  (p50), consistent with depth noise on 25-pixel tags; 78 of 3260
  consecutive pairs jump more than 15 degrees, 64 of them with an
  ambiguity above 0.5 on either side (the planar flip). The same frames
  with an assumed pinhole (`fx = fy = 700`) fit worse (p50 0.28 px) and
  flip more (133).
- `testing/aruco16h5_webcam_cases` (78 stills, 640x480, AprilTag 16h5),
  assumed pinhole `fx = fy = 600`, 0.1 m tags: 968 detections, all solved,
  none non-finite, every ambiguity in [0, 1] and every tag with an
  alternative pose; reprojection error p50 0.32 px, p90 2.2 px, max 11 px
  on the blurred and shadowed stills.

## Validating on real fisheye frames

The minimal capture set that would turn the real-frame checks into
accuracy numbers:

1. **Intrinsics.** A ChArUco board (for example 9x6 squares of 40 mm,
   5x5 or 4x4 markers, printed flat on a rigid backing, the square size
   measured with calipers), 30 to 50 stills at the camera's working
   resolution and focus, covering the whole frame including the corners
   and edges of the fisheye circle, at 0.3 to 1.5 m, tilted up to 45
   degrees about both axes. Fit `cv::fisheye::calibrate` (equidistant,
   `k1` to `k4`) and keep the per-view residuals; RMS should be under
   0.5 px.
2. **Measured tag poses.** One or more tags of known printed size (the
   black square measured) on a flat wall, and the camera on a tripod or a
   rail at surveyed positions: 5 distances (0.5 to 4 m) times 5 angles off
   axis (0 to 70 degrees, including the edge of the fisheye) times 2 tag
   tilts (0 and 45 degrees), 10 frames each, with the camera-to-tag
   distance and angle measured by tape or laser (about 2 mm, 0.5 degrees).
3. **Known tag poses.** At least four tags at surveyed poses (a total
   station, or tape against two fixed walls) in one reference frame, and
   3 to 5 camera poses measured the same way, for the multi-tag pose and
   its outlier handling.
4. **Extrinsics.** For the rig pose, the camera's position and
   orientation on its rig, measured from a reference point on the rig,
   plus one capture of a tag at a measured rig pose.

## Similarity pose graph for loop correction

A monocular camera drifts in scale as well as in pose, so a loop closure
has to correct a similarity, not a rigid pose. `eidos-estimation` does this
with a graph of keyframe similarities (`Sim3PoseGraph`, `correct_loops`),
after the essential-graph correction of ORB-SLAM (a method, implemented
natively).

**Types and conventions.** `eidos_calibration::Sim3Transform` is
`{ rotation, translation, scale }`: `a_from_b` maps `p` to `scale R p + t`,
composing as the 4x4 matrices do. Its tangent is `[rho, phi, sigma]`
(translation, axis-angle, log-scale), with `sim3_exp` and `sim3_log` in
closed form (`W(phi, sigma) = alpha I + B hat(phi) + C hat(phi)^2`, from
`e^z` with `z = sigma + i|phi|`), and `sim3_adjoint` for right steps. The
right-perturbation rule is the SE(3) one: `S exp(d)`.

**Residual.** A relative similarity `Z` between nodes `i` and `j` has the
residual `(t, phi, ln s)` of `D = Z^-1 S_i^-1 S_j`: the translation, the
rotation's axis-angle and the log-scale of `D`. This is the Sim(3) logarithm
to first order, but not exactly: its translation is `t_D`, not
`J_l^-1(phi) ...`, so a noisy rigid measurement gives a slightly different
optimum than `PoseGraph`. The Jacobians are closed form: a right step of
`S_j` moves the residual by `blockdiag(s_D R_D, J_r^-1(phi_D), 1)`, and of
`S_i` by its negative times `Ad(S_j^-1 S_i)`. The tests check both against
central differences, and the prior's Jacobian likewise.

**Solver.** Levenberg-Marquardt (Nielsen's rule) on the block-sparse normal
equations with 7x7 blocks, the same `BlockCholesky` as the other solvers,
minimum-degree ordering. Robust losses are IRLS weights on the residual's
squared norm; a Cauchy loss at 3 sigma rejects a loop 3 m and 30 degrees
off. Nodes hold whole (`set_fixed`) or only their scale (`set_scale_fixed`);
with nothing fixed and no prior, the first node is held (the gauge). The
analysis is kept while the structure is unchanged, so a warm solve allocates
nothing (`tests/sim3_steady_state_allocations.rs`).

**Loop correction.** `correct_loops(keyframes, chain, chain_noise, loops,
config)` takes the keyframe SE(3) poses as the mapper has them, the
relative similarity of each consecutive pair with the scale the mapper
measured (`chain_from_keyframes` gives the rigid chain, scale 1), a noise
model for the chain, and the loops (`LoopConstraint::sim3` for a measured
scale, `LoopConstraint::se3` for a rigid loop with the scale held). The first
keyframe is held. It returns each keyframe's corrected SE(3) pose and
scale. A point `p` in keyframe `k`'s frame moves to
`poses[k] (scales[k] p)` (`LoopCorrection::moved_point`), which is the
mapper's point update for points tied to a keyframe.

The chain's scale noise is what lets a loop spread its scale error back
along the chain: a per-step scale change within `scale_sigma` absorbs the
loop's scale. A chain whose relative similarities carry no scale (rigid
keyframes) cannot represent a scale drift, so the loop's scale then pulls on
the translations only.

**Results** (synthetic, one x86 core, `crates/estimation/examples/sim3_timing.rs`).
A 120-keyframe loop with a 20 % scale drift and three exact loops returns to the
truth to 1e-10 m with the scale recovered to 1e-6. A 500-keyframe chain with
three loops takes about 11 ms per warm solve on a host loaded by other jobs
(factoring about 40 %, linearising about 35 %); a 2000-keyframe chain about
61 ms. The first solve adds the analysis of the structure.
