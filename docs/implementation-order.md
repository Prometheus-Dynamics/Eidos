# Eidos Implementation Order

This roadmap orders the crate work from reusable primitives upward. The goal is to prevent detector and ArUco work from recreating private sampling, pixel, mask, contour, or geometry helpers.

## Phase 1: Foundation

- [x] `eidos-frame`: add mutable packed-color row views.
- [x] `eidos-frame`: add packed-color ROI row views.
- [x] `eidos-frame`: add chroma sample helpers for NV12/YUYV.
- [x] `eidos-frame`: decide high-bit-depth readable classes.
- [x] `eidos-frame`: decide Bayer metadata/read policy.
- [x] `eidos-sampling`: add tests for existing border and luma sample behavior.
- [x] `eidos-sampling`: add packed color sampling returning `Rgb8`/`Rgba8`.
- [x] `eidos-sampling`: add `PixelValue` sampling for supported packed formats.
- [x] `eidos-sampling`: add subpixel luma sampling.
- [x] `eidos-sampling`: add nearest luma sampling primitive.
- [x] `eidos-sampling`: add bilinear luma interpolation primitive.
- [x] `eidos-sampling`: add basic axis-aligned patch extraction.
- [x] `eidos-sampling`: add basic quad/perspective patch extraction.
- [x] `eidos-test-fixtures`: add packed ROI fixtures.
- [x] `eidos-test-fixtures`: add subpixel-friendly gradient fixtures.
- [x] `eidos-test-fixtures`: add quad/perspective sampling fixtures.
- [x] `eidos-test-fixtures`: add deterministic noisy and low-contrast fixtures.

## Phase 2: Core Image Methods

- [x] `eidos-mask`: add adaptive Gaussian threshold.
- [x] `eidos-mask`: add hysteresis threshold.
- [x] `eidos-mask`: add hole fill.
- [x] `eidos-mask`: add border clear.
- [x] `eidos-mask`: add seeded flood fill.
- [x] `eidos-mask`: add distance transform first cut.
- [x] `eidos-filter`: add Gaussian blur.
- [x] `eidos-filter`: add median blur.
- [x] `eidos-filter`: add Scharr edge kernel.
- [x] `eidos-filter`: add Prewitt edge kernel.
- [x] `eidos-filter`: add gradient magnitude/orientation output.
- [x] `eidos-filter`: add unsharp mask.
- [x] `eidos-filter`: complete CLAHE implementation.
- [x] `eidos-color`: add RGB/BGR channel swap.
- [x] `eidos-color`: add RGB/BGR/RGBA/BGRA to HSV frame conversion.
- [x] `eidos-color`: add HSV to RGB/BGR/RGBA/BGRA frame conversion.
- [x] `eidos-color`: add RGB/BGR to YUV or YCbCr conversion.
- [x] `eidos-color`: add YUV or YCbCr to RGB/BGR conversion.
- [x] `eidos-color`: add per-channel histogram.
- [x] `eidos-color`: add mean/stddev/min/max statistics.

## Phase 3: Geometry And Shape

- [x] `eidos-geometry`: add `Quad`.
- [x] `eidos-geometry`: add `RotatedRect`.
- [x] `eidos-geometry`: add `LineSegment`.
- [x] `eidos-geometry`: add affine transform type.
- [x] `eidos-geometry`: add perspective transform type.
- [x] `eidos-geometry`: add warp affine orchestration.
- [x] `eidos-geometry`: add warp perspective orchestration.
- [x] `eidos-geometry`: add remap map representation.
- [x] `eidos-contour`: add convex hull.
- [x] `eidos-contour`: add convexity test.
- [x] `eidos-contour`: add convexity defects.
- [x] `eidos-contour`: add min-area rectangle.
- [x] `eidos-contour`: add enclosing circle.
- [x] `eidos-contour`: add quad candidate extraction.
- [x] `eidos-contour`: add spatial moments.
- [x] `eidos-contour`: add Hu moments.

## Phase 4: Detector Composition

- [x] `eidos-detectors`: move full ArUco detector orchestration from `eidos-aruco`.
- [x] `eidos-detectors`: compose ArUco preprocess through `eidos-frame`/`eidos-mask`.
- [x] `eidos-detectors`: compose ArUco candidate generation through `eidos-contour`.
- [x] `eidos-detectors`: compose ArUco grid/patch sampling through `eidos-sampling`.
- [x] `eidos-detectors`: compose ArUco marker decode through `eidos-aruco`.
- [x] `eidos-detectors`: defer per-stage diagnostics for ArUco detection.
- [x] `eidos-detectors`: defer per-stage timing hooks for ArUco detection.
- [x] `eidos-detectors`: defer generic candidate source trait.
- [x] `eidos-detectors`: defer generic patch sampler trait.
- [x] `eidos-detectors`: defer generic decoder/classifier trait.
- [x] `eidos-detectors`: defer blob detector composition.
- [x] `eidos-detectors`: defer shape detector composition.
- [x] `eidos-aruco`: remove or deprecate full frame detector orchestration.
- [x] `eidos-aruco`: keep marker dictionaries, bit grids, and decode/correction.
- [x] `eidos-aruco`: replace private bit-grid frame sampling with `eidos-sampling`.

## Phase 5: Calibration, Motion, And Temporal

- [x] `eidos-calibration`: add robust homography/RANSAC.
- [x] `eidos-calibration`: add PnP iterative refinement.
- [x] `eidos-calibration`: add PnP RANSAC.
- [x] `eidos-calibration`: add checkerboard observation model.
- [x] `eidos-calibration`: add circle/asymmetric circle-grid observation model.
- [x] `eidos-calibration`: add stereo calibration plan.
- [x] `eidos-calibration`: add triangulation.
- [x] `eidos-motion`: add running-average background model.
- [x] `eidos-motion`: add running-variance background model.
- [x] `eidos-motion`: add motion energy summary.
- [x] `eidos-motion`: add scene/shot change score.
- [x] `eidos-motion`: add sparse Lucas-Kanade plan.
- [x] `eidos-temporal`: add generic observation smoothing.
- [x] `eidos-temporal`: add track stabilization.
- [x] `eidos-temporal`: add temporal consensus/voting.
- [x] `eidos-temporal`: add prediction primitive decision.

## Phase 6: Tooling And Visualization

- [x] `eidos-draw`: add polygon/polyline drawing.
- [x] `eidos-draw`: add quad/rotated-rectangle drawing.
- [x] `eidos-draw`: add arrow/vector drawing.
- [x] `eidos-draw`: add labels/HUD text strategy.
- [x] `eidos-draw`: add component/label overlay.
- [x] `eidos-draw`: add pose axes overlay.
- [x] `eidos-draw`: add flow vector overlay.
- [x] `eidos-draw`: add heatmap and label-map visualization.
- [x] `eidos-io`: add JSON metadata report output.
- [x] `eidos-io`: add debug bundle writer.
- [x] `eidos-io`: add raw fixture load.
- [x] `eidos-io`: add metadata sidecar load.
- [x] `eidos-io`: add deterministic fixture bundle load/save.
- [x] `eidos-benches`: add sampling benchmark scenario coverage.
- [x] `eidos-benches`: add sampling benchmark runner measurements.
- [x] `eidos-benches`: add geometry warp/remap benchmarks.
- [x] `eidos-benches`: add mask method benchmarks as each method lands.
- [x] `eidos-benches`: add filter method benchmarks as each method lands.
- [x] `eidos-benches`: add contour method benchmarks as each method lands.
- [x] `eidos-benches`: defer detector per-stage benchmarks.

## First Implementation Chunk

- [x] Add `eidos-sampling` tests for border coordinate, mirror coordinate, and scalar luma sampling.
- [x] Add packed color and `PixelValue` sampling to `eidos-sampling`.
- [x] Add bilinear luma sampling to `eidos-sampling`.
- [x] Add basic quad patch extraction to `eidos-sampling`.
- [x] Move ArUco bit-grid frame sampling onto `eidos-sampling`.
- [x] Add benchmark scenario coverage for the sampling primitives used by ArUco.
- [x] Add benchmark runner measurements for the sampling primitives used by ArUco.
