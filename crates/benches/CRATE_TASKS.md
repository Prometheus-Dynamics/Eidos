# eidos-benches Task List

Benchmark crate. This crate owns reproducible performance scenarios, operation timing helpers, allocation/scratch reports, and regression baselines for every crate roadmap claim.

## Identity

- [x] Own benchmark inputs and report format.
- [x] Track construction cost separately from reused operation cost.
- [x] Keep scenarios representative of general CV use, not only fiducial workflows.

## Benchmark Coverage

- [x] Frame access
  - [x] Luma row access
  - [x] Packed color luma access
  - [x] Padded stride
  - [x] Packed pixel helper microbenchmarks
  - [x] ROI view benchmarks
- [x] Mask algorithms
  - [x] Fixed/Otsu/adaptive threshold
  - [x] Morphology
  - [x] Connected components
  - [x] Flood fill
  - [x] Distance transform
  - [x] Skeletonization
- [x] Filter algorithms
  - [x] Blur
  - [x] Convolution
  - [x] Edges
  - [x] Gaussian/median/bilateral
  - [x] CLAHE/equalize/gamma
  - [x] Pyramid/sharpen/rank filters
- [x] Contour algorithms
  - [x] Extraction
  - [x] Measurement
  - [x] Simplification
  - [x] Hull/min-rect/quad candidates
  - [x] Shape matching
- [x] Geometry/sampling
  - [x] Resize/rotate/crop
  - [x] Sampling scenario coverage for ArUco-used luma/quad primitives
  - [x] Sampling smoke runner measurements for bilinear luma and ArUco quad patch
  - [x] Full interpolation kernel scenario matrix
  - [x] Remap/warp
  - [x] Patch/grid sampling
- [x] Color/draw
  - [x] Color masks/adjust/luma
  - [x] Primitive batches
  - [x] Mask/contour/detection overlays
  - [x] Color conversions/statistics
  - [x] Text/heatmap overlays
- [x] Detector pipelines
  - [x] Current ArUco full detector
  - [x] Per-stage timings

Deferred detector benchmark targets:

- `eidos-detectors` generic pipeline benchmarks.
- Blob/shape/motion detector benchmarks.
- Feature/keypoint detector benchmarks.
- Template/pattern detector benchmarks.
- Calibration target detector benchmarks.

## Report Requirements

- [x] CPU model and compiler profile
- [x] Frame format, dimensions, stride, residency
- [x] Operation config and reuse policy
- [x] Scratch high-water bytes where available
- [x] Regression thresholds per scenario

Regression threshold policy is captured in report comparison plumbing; concrete
numeric thresholds should be set when real baseline runs are checked in.
