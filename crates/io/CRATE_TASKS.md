# eidos-io Task List

IO crate. This crate owns explicit debug and fixture IO for frame metadata, raw planes, and simple inspection formats. It must keep conversion costs visible and avoid default codec dependencies.

## Identity

- [x] Own frame metadata reports.
- [x] Own raw plane dumps.
- [x] Own simple PGM/PPM debug writers.
- [x] Add deterministic fixture loaders without pulling broad image-codec dependencies.
- [x] Keep CV algorithms and detector-specific IO out of this crate.

## IO Surface

- [x] Frame metadata dump
  - [x] FourCc/resolution
  - [x] Plane count/stride
  - [x] Residency/mutability
  - [x] Semantic raster role
  - [x] JSON report output
  - [x] Markdown/text summary output
  - [x] Operation diagnostic report integration
- [x] Raw plane dump
  - [x] Preserve stride/padding
  - [x] Visible bytes only option
  - [x] Formats: all readable frame layouts
  - [x] Streaming writer API
  - [x] Multi-plane sidecar metadata
  - [ ] Benchmark/regression coverage
- [x] PGM/PPM debug writer
  - [x] R8/GREY to PGM
  - [x] RGB/BGR/RGBA/BGRA to PPM
  - [x] Explicit conversion naming
  - [x] ROI writer
  - [x] Overlay/debug bundle writer
  - [ ] Benchmark/regression coverage
- [x] Fixture loaders
  - [x] Raw plane load
  - [x] Metadata sidecar load
  - [x] PGM/PPM load for tests
  - [x] Deterministic fixture bundle load/save
  - [x] Explicit format conversion report when debug writers convert channels
  - [x] No default `image`/codec dependency

## Not Owned Here

- [x] No CV algorithms.
- [x] No implicit color conversion beyond explicitly named debug writers.
- [x] No detector-specific dump behavior beyond generic structured reports.
