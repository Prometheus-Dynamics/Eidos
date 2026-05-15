# eidos-sampling Task List

Sampling crate. This crate owns reusable sample access, border policy, interpolation kernels, grid sampling, and patch/perspective extraction. It is a primitive layer consumed by filters, geometry, contour-derived detectors, and marker decoders.

## Identity

- [x] Own border policy semantics shared across crates.
- [x] Own scalar luma sampling over `LumaRows`.
- [x] Own interpolation kernels independent from resize/filter orchestration.
- [x] Own grid, cell, patch, and perspective sampling primitives.
- [x] Keep detector decisions, marker semantics, and filter kernels out of this crate.

## CV Method Ownership

- [x] Border policy
  - [x] Clamp
  - [x] Mirror
  - [x] Constant fill
  - [x] Wrap/repeat
  - [x] Reflect101 decision
  - [x] Transparent/skip policy for overlays
  - [x] Unit/regression coverage
- [x] Scalar sampling
  - [x] Luma nearest sample
  - [x] Formats: any `eidos-frame` luma source
  - [x] Packed color sample returning `Rgb8`/`Rgba8`
  - [x] `PixelValue` sample for supported packed formats
  - [x] Subpixel luma sample
  - [x] Subpixel packed-color sample
  - [x] ROI-relative sampling
  - [x] Regression coverage
- [ ] Interpolation kernels
  - [x] Nearest luma
  - [x] Bilinear luma
  - [x] Bilinear packed color
  - [x] Area/cell average
  - [ ] Bicubic
  - [ ] Lanczos decision
  - [x] Fixed-point coefficient path
  - [x] Precomputed coefficient tables
  - [x] Regression coverage
- [ ] Grid/cell sampling
  - [x] Regular grid sampler
  - [x] Cell center sample
  - [x] Cell mean/majority/min/max
  - [x] Adaptive per-cell threshold policy
  - [ ] Threshold-to-bit handoff contract
  - [ ] Per-cell quality/confidence
  - [ ] Detector-friendly bit-grid extraction
  - [x] Regression coverage
- [ ] Patch extraction
  - [x] Axis-aligned luma patch
  - [ ] Rotated rectangle patch
  - [x] Quad/perspective luma patch through bilinear quad mapping
  - [x] Fixed-size luma patch output
  - [x] Subpixel patch extraction
  - [x] Luma patch output
  - [x] Packed-color patch output
  - [x] Scratch/output ownership policy
  - [x] Regression coverage
- [ ] Remap sampling primitives
  - [ ] Map x/y arrays
  - [ ] Fixed-point remap maps
  - [x] Dense point map
  - [x] Border policy integration
  - [ ] Delegation boundary with `eidos-geometry`
  - [x] Regression coverage

## Format Targets

- [x] Luma-readable formats through `eidos-frame`
- [ ] Packed RGB/BGR/RGBA/BGRA direct sample/write
- [ ] NV12/YUYV chroma-aware color sampling
- [ ] High-bit-depth luma
