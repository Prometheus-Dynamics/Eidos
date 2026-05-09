# eidos-sampling Task List

Sampling crate. This crate owns reusable sample access, border policy, interpolation kernels, grid sampling, and patch/perspective extraction. It is a primitive layer consumed by filters, geometry, contour-derived detectors, and marker decoders.

## Identity

- [x] Own border policy semantics shared across crates.
- [x] Own scalar luma sampling over `LumaRows`.
- [ ] Own interpolation kernels independent from resize/filter orchestration.
- [ ] Own grid, cell, patch, and perspective sampling primitives.
- [ ] Keep detector decisions, marker semantics, and filter kernels out of this crate.

## CV Method Ownership

- [x] Border policy
  - [x] Clamp
  - [x] Mirror
  - [x] Constant fill
  - [ ] Wrap/repeat
  - [ ] Reflect101 decision
  - [ ] Transparent/skip policy for overlays
  - [ ] Unit/benchmark coverage
- [x] Scalar sampling
  - [x] Luma nearest sample
  - [x] Formats: any `eidos-frame` luma source
  - [x] Packed color sample returning `Rgb8`/`Rgba8`
  - [x] `PixelValue` sample for supported packed formats
  - [x] Subpixel luma sample
  - [ ] Subpixel packed-color sample
  - [ ] ROI-relative sampling
  - [ ] Benchmark/regression coverage
- [ ] Interpolation kernels
  - [x] Nearest luma
  - [x] Bilinear luma
  - [ ] Bilinear packed color
  - [ ] Area/cell average
  - [ ] Bicubic
  - [ ] Lanczos decision
  - [ ] Fixed-point coefficient path
  - [ ] Precomputed coefficient tables
  - [ ] Benchmark/regression coverage
- [ ] Grid/cell sampling
  - [ ] Regular grid sampler
  - [ ] Cell center sample
  - [ ] Cell mean/majority/min/max
  - [ ] Adaptive per-cell threshold policy
  - [ ] Threshold-to-bit handoff contract
  - [ ] Per-cell quality/confidence
  - [ ] Detector-friendly bit-grid extraction
  - [ ] Benchmark/regression coverage
- [ ] Patch extraction
  - [x] Axis-aligned luma patch
  - [ ] Rotated rectangle patch
  - [x] Quad/perspective luma patch through bilinear quad mapping
  - [x] Fixed-size luma patch output
  - [ ] Subpixel patch extraction
  - [x] Luma patch output
  - [ ] Packed-color patch output
  - [ ] Scratch/output ownership policy
  - [ ] Benchmark/regression coverage
- [ ] Remap sampling primitives
  - [ ] Map x/y arrays
  - [ ] Fixed-point remap maps
  - [ ] Border policy integration
  - [ ] Delegation boundary with `eidos-geometry`
  - [ ] Benchmark/regression coverage

## Format Targets

- [x] Luma-readable formats through `eidos-frame`
- [ ] Packed RGB/BGR/RGBA/BGRA direct sample/write
- [ ] NV12/YUYV chroma-aware color sampling
- [ ] High-bit-depth luma
