# Calibration boards: detection and camera calibration

How Eidos finds chessboard and ChArUco boards in an image and calibrates a
camera from the detections, with a pinhole (Brown-Conrady) or a fisheye
(equidistant) lens. The code lives in `crates/detectors/src/calibration_target`
(boards, detectors, glue) and `crates/calibration/src/camera/bundle.rs`
(the solver).

## Boards

- `ChessboardBoard { inner_rows, inner_cols, square_size_m }`: the inner
  corners. Corner ids run row-major; the object point of id `r * cols + c` is
  `(c, r) * square_size_m`, `z = 0`, with the origin at the first inner corner.
- `CharucoBoard { squares_x, squares_y, square_size_m, marker_size_m, dictionary }`:
  squares `(row, col)` with `(row + col)` even are black. The markers sit,
  centred, in the white squares, numbered row-major from 0 (marker `k` is
  dictionary id `k`). Chessboard corner ids run row-major over the
  `(squares_x - 1) x (squares_y - 1)` inner corners, on the same origin.
  `CharucoBoard::new` refuses a dictionary with fewer markers than white squares.

Both boards return their object points (`object_point`, `object_points`) in
metres, `z = 0`.

## Chessboard detector

`ChessboardDetector::detect_luma(LumaRef)` or `detect_frame(&FrameLease)` returns
`Option<ChessboardDetection>`: the full board's corners in id order, the square
size in pixels, and `orientation_resolved`.

1. Saddle response (`-det(Hessian)`, scale-normalised, sigmas 2 to 4.5) on the
   lightly blurred luma. Local maxima above 5% of the 99th-percentile response
   are candidates.
2. Sub-pixel refinement of each candidate with a gradient window (the
   `cornerSubPix` rule, 0.3 square sizes). Candidates whose window leaves the
   image, or that lack two edges, are dropped.
3. Grid direction per corner from the gradients in a disc (doubled-angle
   average over `4 theta`), so the lattice axes are that direction and its
   quarter turn.
4. Lattice links: the mutual nearest candidate in each axis direction, at
   0.45 to 2 square sizes, within a 35 degree cone.
5. Seed from one unit cell; breadth-first growth over the links assigns every
   candidate a `(row, col)`.
6. The lattice holds the board's outer square ring as well, because square
   corners on the board edge link in. The board-sized window whose nodes have
   the most lattice neighbours is taken. A window with a missing outward
   neighbour inside the image (a clipped board) is refused; up to four missing
   ring nodes are tolerated.
7. Orientation from square colours: the dark or light colour of the square
   up-left of each interior corner decides the rotation. A half turn of a board
   with even `inner_rows + inner_cols` keeps every colour, so the result is
   marked `orientation_resolved = false`. Its ids then follow a rigid placement
   of the board. Intrinsics and distortion do not change; the pose has an extra
   in-plane half turn.

Failure returns `None`: no full board, a clipped board, or colours that
disagree with every rotation.

## ChArUco detector

`CharucoDetector::detect(&FrameLease)` returns `Option<CharucoDetection>`:
the chessboard corners it found, with ids, sub-pixel positions and board
points, and the decoded markers.

1. The ArUco detector (`eidos_detectors::aruco`) decodes the board's
   dictionary. Only ids below the board's marker count are kept, one decode per
   id; each marker's corners are refined to sub-pixel.
2. The known correspondences start as the decoded marker corners. The square
   size in pixels is the median marker side times `square / marker`.
3. Chessboard corners are added in passes. Each unresolved corner is predicted
   by a local homography from its 16 nearest known correspondences, refined in
   a 0.3 square window, and kept when the refinement converges within
   `agreement` (0.25) square sizes of the prediction and the window has two
   edges. Kept corners join the correspondences, so the homography follows
   distortion from pass to pass.
4. Pixels inside the quads of the board's markers (decoded ones, and the
   predicted quads of the markers that did not decode) are excluded from the
   refinement windows. Without this the marker borders, 0.125 square sizes from
   each corner, pull the refined corner.
5. A leave-one-out check drops a corner that disagrees with the local
   homography of the others by more than 0.04 square sizes.

Partial boards and occluded markers give the corners that are visible.

## Calibration

- `calibrate_camera(&[CalibrationView], CameraCalibrationConfig)` in
  `eidos_calibration`: Zhang's closed form (zero skew, one normalised DLT
  homography per view), then Levenberg-Marquardt over the intrinsics, the lens
  coefficients (pinhole: `k1`, `k2`, `p1`, `p2`, `k3`; fisheye: `k1` to `k4`)
  and each view's pose. It returns the calibration, the poses, the RMS per
  view and overall (Euclidean pixel error), the iteration count and whether it
  converged.
- The glue (`calibration_target::view`): `chessboard_view`, `charuco_view`
  make one `CalibrationView` per image, and `chessboard_observation` gives the
  existing `CheckerboardObservation` for a full chessboard.

`solve_camera_calibration` is unchanged. It is a baseline (affine
initialisation, distortion left at zero, no bundle adjustment), kept for the
benches and its tests.

## Measured accuracy (synthetic renders, `cargo test -p eidos-detectors calibration_target`)

Renders are 640 x 480, 4x4 supersampled through the camera's own lens model,
blurred, with uniform noise of +-3 grey levels. Ground truth is the projection
of each board point.

| Check | Measured |
| --- | --- |
| Chessboard corners, pinhole, 10 poses (540 corners) | mean 0.042 px, worst 0.19 px |
| Chessboard corners, fisheye, 10 wide poses (540 corners) | mean 0.046 px, worst 0.19 px |
| ChArUco corners, pinhole, 9 poses (180 corners), ids checked | mean 0.031 px, worst 0.19 px |
| Calibration, pinhole, 10 chessboard views | RMS 0.048 px; fx 640.22 (true 640), fy 642.14 (642), cx 322.43 (322), cy 238.25 (238); k1 -0.221 (-0.22), k2 0.068 (0.06), p1 0.00098 (0.0009), p2 -0.00054 (-0.0006), k3 -0.028 (-0.01); mapping error 0.63 px over the views' coverage, 0.72 px over the frame |
| Calibration, fisheye, 10 wide chessboard views | RMS 0.052 px; fx 640.09 (640), fy 642.24 (642), cx 321.26 (322), cy 237.80 (238); k1 0.038 (0.04); k2 0.003 (-0.01), k3 0.069 (0.002), k4 -0.388 (-0.0005); mapping error 0.84 px over the coverage, 1.87 px over the frame |
| Calibration, pinhole, 10 ChArUco views with partial boards | RMS below 0.3 px, fx within 1 %, k1 within 0.03 (tested thresholds) |

The fisheye higher terms (`k2` to `k4`) are correlated over the angles the
boards cover, so they differ from truth while the mapping over the covered area
stays within 1 px. The occluded ChArUco test allows one corner above 0.3 px
(all corners stay under 1 px).

The tests are in `crates/detectors/src/calibration_target/tests.rs`, with the
renderer in `tests/render.rs`; the bundle solver's recovery tests are in
`crates/calibration/src/tests/camera_bundle.rs`.

## Limits

- Chessboard detection needs the whole board in view; a clipped board returns
  `None`, and a board whose outer ring does not respond may also return `None`.
- Chessboard orientation is unresolved for a half-turn-symmetric colouring (see
  step 7); ChArUco markers resolve it.
- Distortion is recovered where the views cover the image. Equidistant
  coefficients beyond the covered angle are not constrained, so single fisheye
  coefficients can be far from truth while the mapping over the views is close.
- A corner beside an occluder that is not a decoded marker can move by about a
  pixel. The leave-one-out check does not always catch it.
- The detectors need the board in a one-byte luma frame and run on the CPU;
  there is no portable SIMD path for these stages.
