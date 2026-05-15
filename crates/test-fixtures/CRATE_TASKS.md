# eidos-test-fixtures Task List

Fixture crate. This crate owns deterministic synthetic `FrameLease` builders, patterns, assertions, and benchmark inputs used to prove crate format/method claims.

## Identity

- [x] Own synthetic frame builders for first-class formats.
- [x] Own deterministic pattern generation.
- [x] Make stride, mutability, residency, and padding explicit.
- [ ] Add fixtures for every operation roadmap format claim.

## Fixture Surface

- [x] Frame builders
  - [x] R8/GREY
  - [x] RGB3/RG24
  - [x] BGR3/BG24
  - [x] RGBA/BGRA
  - [x] YUYV
  - [x] NV12
  - [x] Tight/padded stride
  - [x] Writable/read-only
  - [x] Unsupported compressed descriptors
  - [x] Non-host-readable residency negative fixtures
  - [x] High-bit-depth fixtures
  - [x] Bayer fixtures
- [x] Pattern generators
  - [x] Solid
  - [x] Horizontal gradient
  - [x] Subpixel-friendly linear gradient
  - [x] Checkerboard
  - [x] Low-contrast checkerboard
  - [x] Rectangle
  - [x] Mask with hole
  - [x] Known marker
  - [x] Deterministic noise fields
  - [x] Lines/circles/polygons
  - [x] Blur patterns
  - [x] Calibration checkerboard/circle grids
  - [x] Motion sequence fixtures
  - [x] Optical-flow fixtures
  - [x] Feature/keypoint corner fixtures
  - [x] Template matching fixtures
  - [x] Hough line/circle fixtures
- [x] Assertions/helpers
  - [x] Padding preservation checks
  - [x] No-conversion wrapper checks
  - [x] Packed ROI fixture wrapper
  - [x] Quad/perspective sampling fixture wrapper
  - [x] Per-format operation smoke helper
  - [x] Approx image comparison
  - [x] Mask/component assertion helpers
  - [x] Benchmark fixture labels

## Coverage Rule

- [ ] A crate should not mark a new format/method complete until this crate can build a deterministic input for it. Progress: high-bit-depth luma/depth/48-bit color and all four Bayer mosaic fixtures now have deterministic builder coverage; geometric, calibration, motion, flow, keypoint, template, Hough, approximate comparison, component assertion, and benchmark-label helpers are covered by fixture tests.
