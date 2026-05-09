# Pre-Acceleration Baseline Tasks

This roadmap captures the work Eidos should complete before shifting focus to acceleration-specific implementation. It intentionally excludes example work and acceleration tasks. The goal is to make each crate own a clear set of general CV primitives, with explicit format support, tests, facade coverage, and baseline measurements.

## Completion Gate

- [x] Every baseline method listed here has a clear owning crate.
- [x] Every method exposes the supported input and output formats in docs or typed API contracts.
- [x] Every supported format has deterministic test coverage.
- [x] Unsupported formats fail with specific, crate-owned errors instead of generic panics.
- [x] Scratch, frame, sampling, and mask helpers are shared where crates currently duplicate pixel access, ROI traversal, temporary buffers, or mask handling.
- [x] The `eidos` facade exposes stable primitive APIs without hiding cross-crate ownership.
- [x] Baseline benchmark reports exist for the implemented primitive methods and supported formats.
- [x] Per-crate `CRATE_TASKS.md` files are reconciled against this roadmap.

## Phase 1 - Foundation And Format Contracts

### `eidos-core`

- [x] Define the canonical high-bit-depth pixel value representation used across crates.
- [x] Define the canonical normalized floating-point value representation for color and sampling paths.
- [x] Add structured operation context metadata for error labels and diagnostics.
- [x] Add allocation-specific error details for methods that request temporary storage.
- [x] Audit value types for serialization compatibility where public configs or reports need it.
- [x] Document the crate boundary: shared types and contracts only, no image algorithm ownership.

### `eidos-frame`

- [x] Add explicit color-space and chroma-siting policy helpers.
- [x] Add ROI and plane-alignment validation for subsampled formats.
- [x] Add ROI luma-row access for subsampled formats.
- [x] Add alpha policy helpers for packed formats.
- [x] Add multi-plane ROI view support where it keeps algorithms from hand-rolling plane access.
- [x] Add output-frame allocation and reuse policy helpers.
- [x] Route frame-format failures through operation-context error labels.

### `eidos-scratch`

- [x] Add named typed scratch helpers for reusable temporary buffers.
- [x] Add scratch request helpers for integral rows, pyramids, queues, label buffers, and graph work buffers.
- [x] Add reservation failure reporting with requested element counts and element type.
- [x] Add reset and report lifecycle helpers for operation-level diagnostics.
- [x] Add capacity policy tests that prove scratch reuse does not leak stale contents.
- [x] Document which crates should use scratch instead of private temporary allocations.

### `eidos-test-fixtures`

- [x] Add high-bit-depth image fixtures.
- [x] Add Bayer and subsampled-format fixtures.
- [x] Add line, circle, polygon, and quad fixtures for geometry, draw, and contour tests.
- [x] Add blur, edge, noise, and contrast fixtures for filter and color tests.
- [x] Add calibration board, motion, flow, keypoint, template, and Hough-friendly fixtures.
- [x] Add per-format smoke-test helpers for method support matrices.
- [x] Add approximate image comparison helpers for lossy or interpolation-heavy methods.
- [x] Add mask, component, contour, and geometry assertion helpers.
- [x] Add benchmark fixture labels so reports can be compared without guessing input type.

## Phase 2 - Primitive Method Coverage

### `eidos-mask`

- [x] Add triangle thresholding.
- [x] Add Sauvola and Niblack local thresholding.
- [x] Add ROI-aware thresholding variants.
- [x] Add grayscale arithmetic helpers used by mask construction.
- [x] Add mask copy, fill, and sparse-apply helpers.
- [x] Add cross, ellipse, and arbitrary morphology kernel support.
- [x] Add hit-or-miss morphology.
- [x] Add reconstruction morphology.
- [x] Audit connected components for 4-connectivity and 8-connectivity policy.
- [x] Decide and implement label-image output format.
- [x] Add run-length connected-component path if it fits the crate boundary.
- [x] Expand component stats with moments and shape features.
- [x] Add keep/remove-by-label and top-N component filters.
- [x] Add small-hole and small-noise removal helpers.
- [x] Add tolerance-based luma flood fill.
- [x] Add flood-fill output modes for fill, copy, and mask-only use cases.
- [x] Add L2 and chessboard distance transform variants.
- [x] Decide whether Voronoi labels belong in the distance-transform API.
- [x] Add thinning and skeletonization completion tests.
- [x] Add watershed-prep primitives without owning full segmentation pipelines.
- [x] Define Bayer and high-bit-depth luma policy for mask-producing methods.
- [x] Define label storage type limits and overflow behavior.

### `eidos-filter`

- [x] Add bilateral filtering.
- [x] Decide whether guided filtering belongs in this crate.
- [x] Add arbitrary `f32` kernel filtering with anchor and border policy.
- [x] Add kernel plan/config types for reusable convolution setup.
- [x] Add Roberts edge kernels.
- [x] Add Difference of Gaussians and Laplacian of Gaussian.
- [x] Add non-maximum suppression primitives.
- [x] Define the Canny-stage boundary between filter and higher-level composition.
- [x] Add contrast stretch and min/max normalization.
- [x] Add LUT application.
- [x] Add masked histogram and equalization handoff rules with `eidos-color`.
- [x] Add high-boost sharpening.
- [x] Add speckle and noise-oriented denoise primitives.
- [x] Decide the non-local means boundary.
- [x] Add image-pyramid construction primitives.
- [x] Add rank, local-min, local-max, and local-stat filters.
- [x] Decide Gabor and frequency-domain ownership.
- [x] Define high-bit-depth and packed-color filtering policy per method.

### `eidos-sampling`

- [x] Add wrap, repeat, reflect101, transparent, and skip border policies.
- [x] Add subpixel sampling for supported packed-color formats.
- [x] Add ROI-relative sampling APIs.
- [x] Add bilinear packed-color sampling.
- [x] Add area and cell-average sampling.
- [x] Decide bicubic and Lanczos API shape.
- [x] Add fixed-point coefficient and precomputed table support where needed by geometry.
- [x] Add regular grid and cell-center samplers.
- [x] Add cell mean, majority, min, max, and adaptive threshold samplers.
- [x] Add patch extraction for `R8`, `RGB`, `BGR`, `RGBA`, and `BGRA`.
- [x] Add subpixel patch extraction.
- [x] Add perspective patch extraction format coverage.
- [x] Define owned-output versus borrowed-output patch APIs.
- [x] Add dense remap map readers.
- [x] Add subsampled-plane and high-bit-depth sampling support.

### `eidos-geometry`

- [x] Add packed-color resize and ROI resize paths.
- [x] Add ROI-origin handling for resize, affine warp, perspective warp, and remap.
- [x] Wire cubic and Lanczos resize through `eidos-sampling` once sampling owns the interpolation primitives.
- [x] Define in-place policy for same-size and square transforms.
- [x] Define write policy for NV12, YUYV, and other multi-plane formats.
- [x] Add high-bit-depth support policy for geometry operations.
- [x] Complete affine warp format coverage.
- [x] Complete perspective warp format coverage.
- [x] Complete remap and undistort orchestration.
- [x] Add fixed-point map support where calibration or remap APIs need it.
- [x] Integrate camera-model map generation without moving calibration solving into geometry.

### `eidos-color`

- [x] Add Bayer demosaic and Bayer-to-luma policy.
- [x] Add high-bit-depth conversion policy.
- [x] Add ROI-aware conversion variants.
- [x] Add `RGB`/`BGR` to `Lab` conversion decision and implementation if accepted.
- [x] Add `Lab` to `RGB`/`BGR` conversion decision and implementation if accepted.
- [x] Add grayscale conversion variants and document coefficient policy.
- [x] Add alpha premultiply and unpremultiply helpers.
- [x] Add in-place conversion where source and destination layouts allow it.
- [x] Add masked and ROI-aware color thresholding.
- [x] Add HSV, HSL, luma, and alpha threshold policies.
- [x] Add joint histograms.
- [x] Add ROI, mask, weighted statistics, and percentile statistics.
- [x] Add white balance, gain/offset, and gamma adjustment boundaries.

### `eidos-contour`

- [x] Audit contour extraction against Suzuki-Abe style hierarchy expectations.
- [x] Define 4-connectivity and 8-connectivity behavior.
- [x] Add hole and hierarchy API coverage.
- [x] Add point-buffer reuse so contour extraction does not create private allocation patterns.
- [x] Add circularity, solidity, extent, eccentricity, orientation, axis, and aspect measurements.
- [x] Add contour ranking and top-N selection helpers.
- [x] Add custom metric hooks for selection.
- [x] Add contour simplification modes.
- [x] Decide whether minimum enclosing triangle belongs here.
- [x] Add rotated-rectangle intersection helpers.
- [x] Expand quad extraction policies, scoring, and rejection reasons.
- [x] Add subpixel refinement hooks without owning detector pipelines.
- [x] Add shape-matching primitives.

### `eidos-draw`

- [x] Add anti-aliased line and circle policy decision.
- [x] Add alpha blending policy for packed formats.
- [x] Add additive blend policy for overlays.
- [x] Add keypoint and track overlay primitives.
- [x] Add frustum and camera-pose overlay primitives.
- [x] Define grayscale draw behavior for `R8` and related formats.
- [x] Add tests for clipped primitives and border-touching shapes.

### `eidos-motion`

- [x] Add absolute-difference primitives.
- [x] Add threshold-difference primitives with hysteresis.
- [x] Add ROI-aware frame difference.
- [x] Add heatmap, trail, and fade primitives.
- [x] Align draw-blend behavior with `eidos-draw`.
- [x] Decide median and mixture-style background model boundaries.
- [x] Add background confidence, shadow policy, reset controls, and update controls.
- [x] Add sparse Lucas-Kanade ownership and API plan.
- [x] Add dense block-matching ownership and API plan.
- [x] Add pyramidal flow composition once the primitive boundaries are clear.
- [x] Add magnitude and orientation output helpers for flow fields.
- [x] Add motion-region handoff with connected components.
- [x] Add temporal merge and lifecycle primitives for motion regions.
- [x] Add scene-change primitive coverage beyond a single score.

### `eidos-calibration`

- [x] Audit Brown-Conrady model coverage.
- [x] Add rational and tangential distortion coverage where missing.
- [x] Add stereo camera model support.
- [x] Add serialization and report schema for calibration outputs.
- [x] Add regression fixtures for projection, unprojection, and distortion.
- [x] Add batch projection and undistortion APIs.
- [x] Add Jacobian outputs where solvers need them.
- [x] Complete normalized DLT and homography decomposition coverage.
- [x] Add degeneracy checks for homography and pose inputs.
- [x] Add EPnP and IPPE decision and implementation plan.
- [x] Add pose covariance and quality metrics.
- [x] Add quaternion, SO3, and SE3 helpers if they prevent duplicate pose math.
- [x] Add robust loss choices and solver diagnostics.
- [x] Add camera calibration solve path.
- [x] Define ChArUco handoff boundaries with ArUco and detector crates.
- [x] Add undistort and rectify map generation.
- [x] Add stereo solve, fundamental matrix, essential matrix, epipolar geometry, and disparity task boundaries.
- [x] Add multi-camera, hand-eye, extrinsics, and target-board task ownership decisions.

### `eidos-temporal`

- [x] Add a generic observation input trait.
- [x] Add keypoint and corner smoothing support.
- [x] Add rotation-aware smoothing.
- [x] Add confidence-weighted smoothing.
- [x] Add reset and outlier policies.
- [x] Add velocity and prediction helpers.
- [x] Add generic pose-observation support.
- [x] Make public temporal configs serialization-ready.

## Phase 3 - Detector And ArUco Boundaries

### `eidos-aruco`

- [x] Keep dictionary definitions, marker IDs, bit grids, decode, and correction logic in this crate.
- [x] Add dictionary validation and collision reporting.
- [x] Add compact lookup tables for dictionaries.
- [x] Add allocation-free decode paths where API shape allows it.
- [x] Add marker border and payload metadata helpers.
- [x] Add explicit correction-limit behavior.
- [x] Remove or reject any full-frame detector orchestration that leaks back into this crate.
- [x] Define handoff contracts for candidate quads, sampled grids, decoded markers, and rejected candidates.

### `eidos-detectors`

- [x] Keep detector composition separate from primitive crates.
- [x] Define generic candidate-source traits.
- [x] Define generic patch-sampler traits.
- [x] Define generic decoder and classifier traits.
- [x] Add per-stage diagnostics for detector pipelines.
- [x] Add per-stage timing hooks for detector pipelines.
- [x] Add blob detector composition using mask and contour primitives.
- [x] Add shape detector composition using contour and geometry primitives.
- [x] Add keypoint and template detector composition decisions.
- [x] Add calibration-target detector boundaries without moving calibration solving here.
- [x] Keep ArUco detector orchestration as composition over mask, contour, sampling, geometry, and ArUco primitives.

## Phase 4 - IO, Facade, And Metadata

### `eidos-io`

- [x] Add markdown and text report output.
- [x] Integrate operation diagnostic reports without depending on higher-level crates.
- [x] Add streaming writer policy.
- [x] Add multi-plane sidecar read/write support.
- [x] Add ROI writer support.
- [x] Add fixture loader boundaries that do not force a default image codec onto core crates.
- [x] Document which IO formats are stable and which are test-only.

### `eidos-macros`

- [x] Add operation inventory metadata support.
- [x] Add method format-support metadata support.
- [x] Add config builder/default generation where it removes repeated boilerplate.
- [x] Add documentation generation support for method support matrices.
- [x] Add a check that generated docs match operation metadata.
- [x] Keep macro output transparent enough that crate-local APIs remain readable.

### `eidos`

- [x] Expose stable primitive APIs from the facade crate.
- [x] Group exports by owning crate and method family.
- [x] Avoid moving implementation logic into the facade.
- [x] Avoid hiding important crate boundaries behind broad prelude exports.
- [x] Document baseline method ownership and format support.
- [x] Add facade-level tests that prove public re-exports compile for the baseline API.

## Phase 5 - Baseline Measurements

### `eidos-benches`

- [x] Add benchmark scenarios for every implemented mask primitive.
- [x] Add benchmark scenarios for every implemented filter primitive.
- [x] Add benchmark scenarios for every implemented sampling primitive.
- [x] Add benchmark scenarios for every implemented geometry primitive.
- [x] Add benchmark scenarios for every implemented color primitive.
- [x] Add benchmark scenarios for contour extraction, contour measurement, and contour selection.
- [x] Add benchmark scenarios for calibration projection, undistortion, and pose primitives.
- [x] Add benchmark scenarios for motion and temporal primitives.
- [x] Split construction/setup time from single-operation method time.
- [x] Record input format, dimensions, ROI size, scratch high-water mark, and output format.
- [x] Produce comparable baseline reports for the supported format matrix.
- [x] Keep measurement reports descriptive; do not make speedup claims in this phase.

## Phase 6 - Board Reconciliation

- [x] Update each crate `CRATE_TASKS.md` so tasks map to one of the phases above.
- [x] Mark old HeliOS-shaped tasks as migrated, generalized, or intentionally dropped.
- [x] Add missing format-support subtasks under each method family.
- [x] Add missing error-contract subtasks for unsupported formats and invalid configs.
- [x] Add missing fixture and test subtasks for each supported format.
- [x] Move detector composition tasks out of primitive crates unless the primitive crate truly owns the method.
- [x] Keep future speed work out of these boards until the baseline gate is closed.
