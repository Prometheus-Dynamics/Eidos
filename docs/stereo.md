# Stereo and two-view geometry

How Eidos estimates the geometry of two views from point matches, calibrates
a stereo pair from paired board views, and rectifies it, with OpenCV's
conventions throughout. The code is in `crates/calibration/src/stereo`
(`epipolar.rs`, `calibrate.rs`, `rectify.rs`) and the tests, with the OpenCV
reference numbers, in `crates/calibration/src/tests/stereo.rs`.

## Conventions (OpenCV's)

| Item | Meaning |
| --- | --- |
| `left`, `right` | OpenCV's first and second camera (`points1`, `points2`; `cameraMatrix1`, `cameraMatrix2`). |
| `StereoCameraModel::right_from_left` | OpenCV's `(R, T)` from `stereoCalibrate`: `X_right = R X_left + T`. `T` is in the board's length unit; for a right camera beside the left one, `T.x < 0`. |
| `EssentialMatrix3` | `E = [T]x R`, so `y_right^T E y_left = 0` for normalised rays `y = (x/z, y/z, 1)`. |
| `FundamentalMatrix3` | `F = K_right^-T E K_left^-1`, so `x_right^T F x_left = 0` for *undistorted* pixels. Scaled so `F[2][2] = 1` when that entry is not negligible (OpenCV's scaling), otherwise to unit norm. |
| `epipolar_line(F, x_left)` | The line `F x_left` in the right image, `(a, b, c)` with `a u + b v + c = 0` (`computeCorrespondEpilines` with `whichImage = 1`, which also scales `a^2 + b^2 = 1`; Eidos does not). |
| `epipolar_distance` | The larger of the two point-to-epipolar-line distances, in pixels: the square root of the error `findFundamentalMat` thresholds. |
| `RecoveredPose` | `recoverPose`'s `R`, `t`: `X_right = R X_left + t`, `|t| = 1`. |
| `StereoRectification::r1`, `r2` | Rotate left (right) camera points into the rectified left (right) camera. |
| `p1`, `p2` | `[K' | 0]` and `[K'' | K'' t]` with `t = r2 T`: `p2[0][3] = f t_x` (side by side) or `p2[1][3] = f t_y` (stacked). Both map points of the rectified *left* camera. |
| `q` | `[X Y Z W]^T = Q [x y d 1]^T`, `d = x_left - x_right` (or the row difference for stacked cameras): OpenCV's layout, `Q[3][2] = -1/t_x`, `Q[3][3] = (c_x - c'_x)/t_x`. `StereoRectification::reproject` applies it to one pixel (`reprojectImageTo3D`). |
| `left_valid`, `right_valid` | `validPixROI1`, `validPixROI2`. |
| RMS | `stereo_calibrate`'s `rms` is the value `stereoCalibrate` returns: the RMS of the Euclidean pixel error over every point of both cameras (about `sqrt(2) sigma` for per-coordinate noise `sigma`). `view_rms` is `perViewErrors` (`[left, right]` per view). |

Pixel coordinates are pixel-centre based (integer `(0, 0)` is the centre of
the top-left pixel), as in OpenCV and the rest of `eidos-calibration`.

## Epipolar matrices from matches

- `estimate_fundamental_matrix(left, right)`: the normalised 8-point algorithm
  (Hartley normalisation, the null vector of the 9 x 9 normal matrix, rank 2
  enforced in the normalised frame, then mapped back). This is
  `findFundamentalMat(FM_8POINT)`; on the same twelve noisy matches the
  entries agree with OpenCV 4.13 to about 1e-5 relative (OpenCV solves on
  `f32` copies of the points).
- `estimate_fundamental_ransac(left, right, EpipolarRansacConfig)`:
  `findFundamentalMat(FM_RANSAC)` scoring (the larger squared point-to-line
  distance against `threshold^2`) and OpenCV's adaptive iteration count, plus
  local optimisation: each sample model with more inliers than any sample
  before it is refitted on its inliers and recounted while the set grows,
  and the winner gets a last fit over all its inliers.
- `estimate_essential_matrix(left_rays, right_rays)`: the 8-point algorithm on
  normalised rays, projected to singular values `(1, 1, 0)`, then
  Levenberg-Marquardt over the rotation and the translation direction
  minimising the Sampson error.
- `estimate_essential_ransac(left_px, right_px, left_cam, right_cam, config)`:
  `findEssentialMat` with two cameras. Pixels are undistorted through each
  camera's lens (pinhole or fisheye); the threshold is in pixels and is
  divided by the mean focal length; matches are scored by the Sampson
  distance. Samples, local optimisation and the refit are as above.
- `decompose_essential(E)`: `decomposeEssentialMat`, `r1 = U W V^T`,
  `r2 = U W^T V^T`, `t = U[:, 2]` with `U`, `V` made proper rotations.
- `recover_pose(E, left_rays, right_rays, distance_limit)`: `recoverPose`.
  Each match is triangulated under the four poses; a pose scores the matches
  with positive depth in both cameras below `distance_limit` (in baselines;
  OpenCV's default is `RECOVER_POSE_DISTANCE`, 50). Pass the RANSAC inliers.
- `estimate_relative_pose`: `estimate_essential_ransac`, then `recover_pose`
  on its inliers; inlier indices refer to the input.
- `essential_from_pose`, `fundamental_from_essential`,
  `fundamental_from_stereo`: the matrices of a known pose. On the cameras and
  pose of the tests they equal the `E` and `F` that `cv2.stereoCalibrate`
  returns.

`EpipolarRansacConfig` has `threshold` (pixels), `confidence`,
`max_iterations` and `seed`. The sample generator is xorshift64* seeded
through SplitMix64, so the same seed and input give the same result on every
platform.

### Differences from OpenCV

- The essential solver is the 8-point algorithm, not Nister's 5-point one. A
  sample is eight matches, so at the same outlier ratio RANSAC needs more
  iterations than `findEssentialMat` before it is confident (the adaptive
  count uses the sample size 8). The Levenberg-Marquardt refinement and the
  local optimisation more than make up for the larger sample in accuracy
  (table below).
- OpenCV's `FM_RANSAC` and `findEssentialMat(RANSAC)` keep the best sample
  model; Eidos refits it (local optimisation, as LO-RANSAC does).
- Planar scenes and pure rotations leave `F` undetermined (as for OpenCV's
  8-point); there is no degeneracy test.

### Accuracy (synthetic, `cargo test -p eidos-calibration stereo`)

Two 640 x 480 cameras with Brown-Conrady distortion, 12 cm apart with a
2 degree relative turn, points 2 to 6 m deep, 0.3 px Gaussian noise per
coordinate and 30 % of the right points replaced by random pixels; 60 random
scenes. OpenCV 4.13's `findEssentialMat` (5-point, RANSAC, threshold 1 px) +
`recoverPose` and `findFundamentalMat(FM_RANSAC, 1.5 px)` on 30 scenes drawn
the same way:

| Measure | Eidos median / p90 / worst | OpenCV median / p90 / worst |
| --- | --- | --- |
| Rotation error, degrees | 0.09 / 0.21 / 1.09 | 0.51 / 1.21 / 1.50 |
| Translation direction error, degrees | 0.67 / 2.21 / 18.8 | 4.76 / 8.98 / 13.4 |
| `F`: mean distance of the noise-free matches to the estimated lines, px | 0.09 / 0.23 / 0.80 | 0.43 / 0.57 / 0.81 |

The worst translation case is one scene where RANSAC settles on a wrong
solution with fewer inliers than the true one. The baseline
is short against the depths (the far points are 50 baselines away), so the
translation direction is weakly fixed by the matches; a wider baseline
removes such cases. Each scene (one essential and two fundamental RANSAC
runs) takes about 5 ms in release on x86.

With the 12 cm pair the fundamental matrix fixes the epipolar lines'
direction only weakly away from the matches: a replaced match that slides
along its line can be kept. The outlier test uses a 35 cm pair.

## Stereo calibration

`stereo_calibrate(&StereoCalibrationProblem, StereoCalibrationConfig)` is
`stereoCalibrate`. The problem holds both cameras' calibrations (from
`calibrate_camera` on each camera's views) and the paired views; each pair
has the same object points in both images in the same order, at least four
per view (`validate_stereo_calibration_problem` checks).

1. Each view's board pose in each camera: the DLT homography from the board
   plane to the undistorted rays, decomposed.
2. The starting `R`, `T`: the per-component median of the per-view relative
   rotation vectors and translations (as OpenCV starts).
3. Levenberg-Marquardt over `R`, `T` and every view's board pose in the left
   camera, minimising the reprojection error of every point in both images.
   With `fix_intrinsics = false` (OpenCV's `CALIB_USE_INTRINSIC_GUESS`) the
   intrinsics `fx`, `fy`, `cx`, `cy` and the lens coefficients
   `calibrate_camera` fits (pinhole `k1`, `k2`, `p1`, `p2`, `k3`; fisheye `k1`
   to `k4`) of both cameras are refined too; skew and the rational terms stay
   as given. The default, `fix_intrinsics = true`, is OpenCV's
   `CALIB_FIX_INTRINSIC`.

The cameras may use different lens models (a pinhole and a fisheye camera
calibrate together). The fit returns the model (`R`, `T` as
`right_from_left`), `E`, `F`, the board poses, per-view and overall RMS, the
iteration count and convergence.

Measured: noise-free views recover `R` and `T` to 1e-8 with RMS below 1e-6
px. With 0.2 px noise on six views of an 8 x 6 board the RMS is 0.28 px
(OpenCV returns 0.273 on the same layout), `R` within 0.05 degrees and `T`
within 1 mm. Refining intrinsics from a guess 2 % off in focal length and
5 px off in principal point recovers them to 0.5 % and 2 px over ten views
of a larger board. Intrinsics need views that cover the frame; on a small
board both this solver and `calibrate_camera` alone leave `cx` a few pixels
off.

## Rectification

`stereo_rectify(&StereoCameraModel, image_size, StereoRectifyConfig)` is
`stereoRectify` (Bouguet), step by step as OpenCV 4's `cvStereoRectify`:

1. Each camera turns by half the relative rotation, in opposite directions;
   both then turn together so the baseline lies on the x axis (or y when
   `|t_y| >= |t_x|`: `vertical` is set and disparity is a row difference).
2. One focal length for both: the mean of the two cameras' `fy` (`fx` for
   stacked cameras), scaled by the output size.
3. Principal points: each camera's four undistorted image corners are
   centred, then the coordinate across the baseline is shared, and with
   `zero_disparity` (OpenCV's `CALIB_ZERO_DISPARITY`, set by default) both.
4. `alpha`: `None` (OpenCV's -1) keeps that focal length; `Some(0.0)` zooms
   until every output pixel is valid, `Some(1.0)` until every source pixel is
   in the output, from a 9 x 9 grid over the pixel centres
   (`getRectangles`).

On the test cameras (with and without distortion, alpha -1, 0 and 1, a new
output size with `zero_disparity` off, and stacked cameras) `r1` and `r2`
equal OpenCV 4.13's to 1e-12 and `p1`, `p2` and `q` to 1e-4 px (OpenCV rounds
the corner points to `f32`); the valid rectangles agree within one pixel.

`stereo_rectify_maps(&model, &rectification)` builds both
`initUndistortRectifyMap` maps as `UndistortRemap`s
(`UndistortRemap::build_rectified`: the rectified camera, the inverse
rotation, then the source lens), ready for `eidos_geometry`'s remap. The
fisheye lens model uses the same construction (not `cv::fisheye::stereoRectify`
with its `balance` and `fov_scale`). `rectify_points` is `undistortPoints`
with `R` and `P`: detections to rectified pixels. Tests check that rectified
matches share a row to 1e-8 px, that `q` reprojects them to the rectified
left camera's point, and that the maps invert `rectify_points` to 2e-3 px.

## Removed placeholders

`estimate_fundamental_translation_only` (`[t]x` alone) is now
`fundamental_from_stereo`; `generate_stereo_rectify_maps` (undistortion only)
is `stereo_rectify` + `stereo_rectify_maps`; `rectify_identity_points` is
`rectify_points`. `stereo_solve_plan`, `multi_camera_calibration_plan`,
`camera_calibration_solve_plan`, `charuco_handoff_boundaries`,
`default_stereo_camera_model`, `camera_to_camera_extrinsics` and the types
`StereoSolvePlan`, `MultiCameraCalibrationPlan`, `CameraCalibrationSolvePlan`,
`CharucoHandoffBoundary`, `StereoCalibrationPlan` and `StereoCalibrationStep`
returned fixed values and are gone.
