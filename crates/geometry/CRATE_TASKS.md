# eidos-geometry Task List

Geometry crate. This crate owns scalar geometry types, ROI/crop materialization, resize, rotate/flip, remap orchestration, pixel sample/write, and frame-space transforms. Reusable interpolation/grid/patch sampling belongs in `eidos-sampling`; contour-derived shape candidates belong in `eidos-contour`.

## Identity

- [x] Own points, rectangles, sizes, ROI descriptors, and frame geometry conventions.
- [x] Own materialized frame geometry operations.
- [ ] Own affine/perspective transform math and warp orchestration.
- [ ] Consume `eidos-sampling` for interpolation and patch sampling.
- [ ] Keep color/filter/mask semantics out of geometry.

## CV Method Ownership

- [x] Scalar geometry
  - [x] `PointI`/`PointF`
  - [x] `RectI`/`RectF`
  - [x] `Size`
  - [x] Containment/intersection/clipping
  - [x] `RotatedRect`
    - [x] Center/size/angle representation
    - [x] Corner and bounds helpers
  - [x] `Quad`
    - [x] Float and integer-point construction
    - [x] Area, center, bounds, edge, and containment helpers
  - [x] `LineSegment`
    - [x] Vector, length, and midpoint helpers
  - [x] Affine transform type
    - [x] Identity, translation, scale, rotation constructors
    - [x] Point application, composition, inversion
  - [x] Perspective transform type
    - [x] 3x3 matrix representation
    - [x] Point application, composition, inversion
  - [x] Geometry utility tests for numeric edge cases
- [x] ROI and crop
  - [x] Metadata ROI through `eidos-frame`
  - [x] Materialized crop
  - [x] Formats: R8/GREY
  - [x] Formats: RGB/BGR/RGBA/BGRA
  - [ ] Formats: NV12/YUYV
  - [ ] Packed-color ROI view path
  - [ ] ROI origin propagation policy
  - [ ] Benchmark/regression coverage
- [x] Resize
  - [x] Nearest
  - [x] Linear
  - [x] Area/downscale for integer ratios
  - [x] Formats: R8/GREY
  - [x] Formats: RGB/BGR/RGBA/BGRA
  - [ ] Formats: NV12/YUYV
  - [ ] Cubic/Lanczos decision via `eidos-sampling`
  - [ ] Precomputed coefficient plan
  - [ ] Benchmark/regression coverage
- [x] Rotate/flip
  - [x] Rotate90
  - [x] Rotate180/Rotate270
  - [x] Flip horizontal/vertical/both
  - [x] Formats: R8/GREY
  - [x] Formats: RGB/BGR/RGBA/BGRA
  - [ ] Formats: NV12/YUYV
  - [ ] In-place policy for square/same-size transforms
  - [ ] Tiled cache-friendly path
  - [ ] Benchmark/regression coverage
- [x] Pixel sample/write
  - [x] Formats: R8/GREY
  - [x] Formats: RGB/BGR/RGBA/BGRA
  - [x] Shared pixel value type from `eidos-core`
  - [x] Packed byte access through `eidos-frame`
  - [ ] Formats: NV12/YUYV write policy
  - [ ] High-bit-depth pixel value policy
  - [ ] ROI-relative pixel operations
  - [ ] Benchmark/regression coverage
- [ ] Affine/perspective warp
  - [x] Forward/inverse mapping
    - [x] Destination-to-source warp contracts
  - [x] Homography transform math
    - [x] Perspective point application and inversion
  - [x] Warp affine
    - [x] Destination-required API
  - [x] Warp perspective
    - [x] Destination-required API
  - [x] Border policy through `eidos-sampling`
    - [x] Clamp/mirror/constant coordinate handling
  - [x] Interpolation through `eidos-sampling`
    - [x] Shared border policy; local nearest/linear byte interpolation
  - [x] Formats: R8/GREY
  - [x] Formats: RGB/BGR/RGBA/BGRA
  - [ ] Precomputed remap/transform plan
  - [ ] Benchmark/regression coverage
- [ ] Remap/undistort frame orchestration
  - [x] Map x/y arrays
    - [x] `RemapGrid` point map representation
  - [ ] Fixed-point map representation
  - [ ] Camera model integration from `eidos-calibration`
  - [ ] Map cache policy
  - [x] Destination-required API
  - [ ] Benchmark/regression coverage

## Format Targets

- [x] R8/GREY
- [x] RGB/BGR/RGBA/BGRA
- [ ] NV12/YUYV with plane-aware geometry rules
- [ ] High-bit-depth luma/color geometry policy
