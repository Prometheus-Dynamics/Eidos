# Calibration boards: detection and camera calibration

How Eidos finds chessboard and ChArUco boards in an image and calibrates a
camera from the detections, with a pinhole (Brown-Conrady) or a fisheye
(equidistant) lens. The code lives in `crates/detectors/src/calibration_target`
(boards, detectors, glue) and `crates/calibration/src/camera/bundle.rs`
(the solver).

A board is described by its numbers. Any board of the forms below works with
the detector, so the caller describes the board it has and gets its corners,
ids and object points back. Auto-detecting an unknown board is not supported.

## Units

Lengths are plain numbers. Metres are the convention, but nothing depends on
the unit:

- Intrinsics and lens coefficients do not depend on the square size. Scaling
  every object point scales only the poses.
- Extrinsics (`ViewPose::translation`) come out in the same unit as the square
  size and the marker size.
- `ChessboardBoard::square_size` and `CharucoBoard::square_size` (and
  `marker_size`) take any positive number in one unit.

The synthetic tests check this: the same projections with the board in metres
and in millimetres give the same intrinsics, and translations 1000 times larger
(`intrinsics_do_not_depend_on_the_length_unit`).

A wrong square size is not visible in an image, because the squares scale
together. It leaves the intrinsics right and makes the extrinsic scale wrong.

## Chessboard

`ChessboardBoard::new(inner_rows, inner_cols, square_size) -> Result<_, BoardError>`

- Any `inner_rows x inner_cols` with both at least 2, in either order. Odd,
  even, square and non-square grids all work (for example `4 x 11`, `11 x 4`,
  `2 x 2`).
- Any positive square size.
- Cells are square. A rectangular cell is not supported: the detector's
  lattice assumes one cell size in both directions.

```rust
let board = ChessboardBoard::new(4, 11, 0.025)?; // 4 rows x 11 columns of inner corners, 25 mm squares
```

Numbering: the inner corners run row-major, the first row first. Corner id
`r * inner_cols + c` has the object point `(c s, r s, 0)`. The origin is the
first inner corner (top-left, the corner shared by the top-left squares).
`x` runs along the columns and `y` down the rows.

## ChArUco

`CharucoBoard::new(squares_x, squares_y, square_size, marker_size, dictionary)
-> Result<_, BoardError>`, then optionally `.with_layout(..)`,
`.with_first_marker_id(..)` or `.with_marker_ids(..)`, each of which validates
the whole board again.

- `squares_x` and `squares_y`: any, at least 2 each, rectangular, odd or even.
- `square_size` and `marker_size`: positive, with `marker_size < square_size`.
- `dictionary`: any `ArucoDictionaryKind` Eidos has: the `aruco_4x4_*`,
  `aruco_5x5_*`, `aruco_6x6_*`, `aruco_7x7_*` sets (50, 100, 250, 1000), the
  original ArUco set, `aruco_mip_36h12`, and the AprilTag families `16h5`,
  `25h9`, `36h10` and `36h11`.
- Layout (`CharucoLayout`): `Standard` (the default) or `Legacy`.
- Marker ids: `0, 1, 2, ...` by default; `with_first_marker_id(first)` gives
  `first, first + 1, ...`; `with_marker_ids(ids)` gives an explicit list, one
  id per marker square in marker-square order.

```rust
// 6 x 5 squares, 4x4_50, standard layout, ids 0..14
let a = CharucoBoard::new(6, 5, 0.04, 0.03, ArucoDictionaryKind::Aruco4x4_50)?;
// 5 x 6 squares (even rows), legacy layout (OpenCV setLegacyPattern(true))
let b = CharucoBoard::new(5, 6, 0.04, 0.03, ArucoDictionaryKind::Aruco4x4_50)?
    .with_layout(CharucoLayout::Legacy);
// 7 x 6 squares with AprilTag 36h11, ids from 0
let c = CharucoBoard::new(7, 6, 0.04, 0.03, ArucoDictionaryKind::AprilTag36h11)?;
// 5 x 4 squares, ids 20..30
let d = CharucoBoard::new(5, 4, 0.04, 0.03, ArucoDictionaryKind::Aruco4x4_50)?
    .with_first_marker_id(20)?;
// 4 x 3 squares, explicit ids in marker-square order
let e = CharucoBoard::new(4, 3, 0.04, 0.03, ArucoDictionaryKind::Aruco4x4_50)?
    .with_marker_ids(vec![7, 41, 3, 18, 33, 0])?;
```

### Layouts

Square `(row, col)` has `row` counted from the top and `col` from the left.
The square's `x` runs over `[(col - 1) s, col s]` and `y` over
`[(row - 1) s, row s]`, with the origin at the first inner corner.

- `Standard`: square `(0, 0)` is black, black squares have `row + col` even,
  and the markers sit, centred, in the white squares.
- `Legacy` (OpenCV `setLegacyPattern(true)`): the colours swap when
  `squares_y` is even, so a board with an even number of rows starts with a
  marker square. With an odd `squares_y` it is the same as `Standard`.

Both rules were checked against OpenCV 4.13 on the first marker squares of
boards from 2 x 2 to 6 x 6 (the test `charuco_layouts_match_opencv_marker_squares`
pins the first six of four boards). For example, the first markers
of a 5 x 6 board are `(0,0), (0,2), (0,4), (1,1), ...` in legacy and
`(0,1), (0,3), (1,0), ...` in standard.

### Numbering

- Marker squares are numbered row-major, top row first. Marker square `k`
  carries dictionary id `marker_id(k)`. The four marker corners, in marker
  order, are top-left, top-right, bottom-right, bottom-left, centred in the
  square.
- Chessboard corner ids run row-major over the `(squares_x - 1) x (squares_y -
  1)` inner corners, on the same origin as the chessboard. Corner id `r *
  (squares_x - 1) + c` has the object point `(c s, r s, 0)`.

### Validation

`BoardError` names the problem, and `Display` gives the message:

| Refused | Error |
| --- | --- |
| fewer than 2 squares on a side | `TooFewSquares` |
| a square or marker size that is not positive and finite | `NonPositiveSize` |
| marker size not smaller than the square size | `MarkerNotSmallerThanSquare` |
| fewer dictionary markers than marker squares | `DictionaryTooSmall` (needed, available) |
| an id list of the wrong length | `MarkerIdCount` |
| the same id listed twice | `DuplicateMarkerId` |
| an id the dictionary does not have | `MarkerIdNotInDictionary` |

A chessboard refuses fewer than 2 inner corners on a side (`TooFewInnerCorners`)
and a square size that is not positive and finite.

## Chessboard detector

`ChessboardDetector::detect_luma(LumaRef)` or `detect_frame(&FrameLease)` returns
`Option<ChessboardDetection>`: the full board's corners in id order, the square
size in pixels, and `orientation_resolved`.

1. Saddle response (`-det(Hessian)`, scale-normalised, sigmas 2 to 4.5) on the
   lightly blurred luma. Local maxima above 5% of the 99th-percentile response
   are candidates.
2. Sub-pixel refinement of each candidate with a gradient window (the
   `cornerSubPix` rule, 0.3 square sizes). Candidates whose window leaves the
   image, or that lack two edges, are dropped. The square size is the median
   nearest-neighbour distance of the strongest candidates (about the board's
   nodes); over all candidates, noise saddles halve it on a small board and the
   windows collapse.
3. Grid direction per corner from the gradients in a disc (doubled-angle
   average over `4 theta`), so the lattice axes are that direction and its
   quarter turn.
4. Lattice links: the mutual nearest candidate in each axis direction, at
   0.45 to 2 square sizes, within a 35 degree cone.
5. Seed from one unit cell; breadth-first growth over the links assigns every
   candidate a `(row, col)`.
6. The lattice holds the board's outer square ring as well, because square
   corners on the board edge link in. The board-sized window whose nodes have
   the most lattice neighbours is taken, in either orientation (`rows x cols`
   or `cols x rows`). A window with a missing outward neighbour inside the image
   (a clipped board) is refused; up to four missing ring nodes are tolerated. A
   window that the lattice runs past, with interior corners beyond its border,
   is a part of a larger board and is refused too.
7. Orientation from square colours: the dark or light colour of the square
   up-left of each interior corner decides the rotation. A half turn of a board
   with even `inner_rows + inner_cols` keeps every colour, so the result is
   marked `orientation_resolved = false`. Its ids then follow a rigid placement
   of the board. Intrinsics and distortion do not change; the pose has an extra
   in-plane half turn.

Failure returns `None`: no full board, a clipped board, a board of another
size, or colours that disagree with every rotation.

## ChArUco detector

`CharucoDetector::detect(&FrameLease)` returns `Option<CharucoDetection>`:
the chessboard corners it found, with ids, sub-pixel positions and board
points, and the decoded markers in layout order.

1. The ArUco detector decodes the board's dictionary. Only decodes whose id is
   one of the board's marker ids are kept, one per id; each marker's corners are
   refined to sub-pixel.
2. The decoded markers must agree with one geometry. Each marker's corners are
   predicted from the other markers by a local homography. A marker that misses
   by more than 0.3 square sizes refuses the whole detection (correct decodes
   measured 0.16 at most, wrong descriptions 0.5 and more). A wrong
   description (squares, first id, layout, dictionary) or a false decode shows
   up here, so the result is `None` rather than a wrong labelling.
3. The known correspondences start as the decoded marker corners. The square
   size in pixels is the median marker side times `square / marker`.
4. Chessboard corners are added in passes. Each unresolved corner is predicted
   by a local homography from its 16 nearest known correspondences, refined in
   a 0.3 square window, and kept when the refinement converges within
   `agreement` (0.25) square sizes of the prediction and the window has two
   edges. Kept corners join the correspondences, so the homography follows
   distortion from pass to pass.
5. Pixels inside the quads of the board's markers (decoded ones, and the
   predicted quads of the markers that did not decode) are excluded from the
   refinement windows. Without this the marker borders, 0.125 square sizes from
   each corner, pull the refined corner.
6. A leave-one-out check drops a corner that disagrees with the local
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
- The glue (`calibration_target::view`): `chessboard_view` and `charuco_view`
  make one `CalibrationView` per image, and `chessboard_observation` gives the
  existing `CheckerboardObservation` for a full chessboard.
- Stereo pairs: pair each image's view (`StereoObservationPair`, the same
  board points in both images) and run `stereo_calibrate` with both cameras'
  calibrations, then `stereo_rectify` and `stereo_rectify_maps`. The
  conventions (OpenCV's `R`, `T`, `E`, `F`, `P1`, `P2`, `Q`) and the measured
  accuracy are in [`docs/stereo.md`](stereo.md).

## Measured accuracy (synthetic renders, `cargo test -p eidos-detectors calibration_target`)

Renders are 640 x 480, 4x4 supersampled through the camera's own lens model,
blurred, with uniform noise of +-3 grey levels. Ground truth is the projection
of each board point. The spread poses keep each whole board in the frame, with
its larger side at 80 % of the frame.

| Check | Measured |
| --- | --- |
| Chessboard 3 x 4, 10 spread poses (120 corners), pinhole | mean 0.029 px, worst 0.165 px |
| Chessboard 3 x 4, 10 spread poses, fisheye | mean 0.029 px, worst 0.122 px |
| Chessboard 6 x 9, 10 spread poses (540 corners), pinhole | mean 0.027 px, worst 0.150 px |
| Chessboard 6 x 9, 10 spread poses, fisheye | mean 0.027 px, worst 0.141 px |
| Chessboard 4 x 11, 10 spread poses (440 corners), pinhole | mean 0.028 px, worst 0.154 px |
| Chessboard 4 x 11, 10 spread poses, fisheye | mean 0.028 px, worst 0.146 px |
| ChArUco 3 x 4, 4x4_50, 10 poses, pinhole / fisheye | mean 0.027 / 0.031 px, worst 0.076 / 0.120 px |
| ChArUco 12 x 9, 5x5_100, 10 poses, pinhole / fisheye | mean 0.030 / 0.029 px, worst 0.174 / 0.129 px |
| ChArUco 6 x 5, 6x6_250, 10 poses, pinhole / fisheye | mean 0.029 / 0.029 px, worst 0.109 / 0.119 px |
| ChArUco 5 x 6, 4x4_50, legacy, 10 poses, pinhole / fisheye | mean 0.027 / 0.027 px, worst 0.121 / 0.164 px |
| ChArUco 7 x 6, AprilTag 36h11, 10 poses, pinhole / fisheye | mean 0.029 / 0.029 px, worst 0.121 / 0.130 px |
| ChArUco 5 x 4, 4x4_50, first id 20, 10 poses, pinhole / fisheye | mean 0.030 / 0.029 px, worst 0.175 / 0.109 px |
| ChArUco 4 x 3, 4x4_50, explicit ids, 10 poses, pinhole / fisheye | mean 0.028 / 0.030 px, worst 0.138 / 0.125 px |
| Calibration, pinhole, 10 ChArUco 12 x 9 views | RMS 0.034 px; fx 639.82 (640), fy 641.81 (642), cx 322.14 (322), cy 238.15 (238); k1 -0.219 (-0.22); mapping 0.36 px over the coverage |
| Calibration, fisheye, 10 ChArUco 12 x 9 views | RMS 0.034 px; fx 639.92 (640), fy 641.92 (642), cx 321.94 (322), cy 238.09 (238); k1 0.043 (0.04); mapping 0.36 px |
| Calibration, pinhole, 10 ChArUco 5 x 6 legacy views | RMS 0.028 px; fx 639.77 (640), fy 641.78 (642), cx 322.32 (322), cy 238.14 (238); k1 -0.215 (-0.22); mapping 0.42 px |
| Calibration, fisheye, 10 ChArUco 5 x 6 legacy views | RMS 0.030 px; fx 639.29 (640), fy 641.29 (642), cx 322.19 (322), cy 237.63 (238); k1 0.043 (0.04); mapping 0.67 px |
| Calibration, pinhole, 10 chessboard 4 x 11 views | RMS 0.032 px; fx 639.90 (640), fy 641.88 (642), cx 321.70 (322), cy 237.93 (238); k1 -0.220 (-0.22); mapping 0.36 px |
| Calibration, fisheye, 10 chessboard 4 x 11 views | RMS 0.031 px; fx 639.82 (640), fy 641.80 (642), cx 322.15 (322), cy 237.94 (238); k1 0.040 (0.04); mapping 0.40 px |
| Wrong descriptions (6 x 9 as 5 x 8 and 6 x 8; ChArUco wrong dictionary, first id, squares, layout) | no detection in any pose |
| Wrong ChArUco descriptions, decoded-marker residual | correct decodes 0.16 squares at most; wrong squares or layout 0.46 to 0.6 squares, and more for the others |

The 6 x 9 chessboard calibration tests keep their original poses (`chess_poses`,
`wide_poses`) and thresholds: fx and fy within 1 %, cx and cy within 3 px, k1
within 0.03, mapping under 1 px. The other rows use the spread poses, which
keep each whole board in the frame.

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
- Chessboard cells are square; rectangular cells are not supported.
- ChArUco detection refuses the whole frame when one decoded marker disagrees
  with the others. A rare false decode with an id on the board therefore costs
  the view, not the calibration.
- A wrong square size is not detectable from an image: the intrinsics stay
  right, the extrinsic scale does not. A wrong marker size with correct squares
  is not covered by a test; it moves the predicted corners.
- Distortion is recovered where the views cover the image. Equidistant
  coefficients beyond the covered angle are not constrained, so single fisheye
  coefficients can be far from truth while the mapping over the views is close.
- A corner beside an occluder that is not a decoded marker can move by about a
  pixel. The leave-one-out check does not always catch it.
- The detectors need the board in a one-byte luma frame and run on the CPU;
  there is no portable SIMD path for these stages.
