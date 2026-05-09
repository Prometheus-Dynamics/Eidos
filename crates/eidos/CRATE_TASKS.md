# eidos Task List

Facade crate. This crate owns the ergonomic public namespace for Eidos. It should make crate ownership obvious and should not own kernels, storage policy, detector orchestration, or adapter behavior.

## Identity

- [x] Re-export stable crate namespaces.
- [x] Re-export common frame/raster wrapper types.
- [x] Keep operation/config types in owning namespaces.
- [x] Include `sampling` and `detectors` as first-class namespaces.
- [x] Include `io` as a first-class namespace.
- [ ] Update examples to show primitive crates first and detector crates as composed workflows.

## Namespace Surface

- [x] `core`
  - [x] Frame contracts, wrappers, errors, shared pixel values
- [x] `frame`
  - [x] Frame validation, access, row views, packed pixel helpers
- [x] `sampling`
  - [x] Border policy and reusable sample/interpolation namespace
- [x] `mask`
  - [x] Threshold, morphology, components, mask logic namespace
- [x] `filter`
  - [x] Blur, convolution, edges, enhancement namespace
- [x] `geometry`
  - [x] Geometry and frame transform namespace
- [x] `color`
  - [x] Color conversion, masking, adjustment, statistics namespace
- [x] `contour`
  - [x] Contours, shape measurements, quad candidate namespace
- [x] `draw`
  - [x] Raster overlays and debug visualization namespace
- [x] `aruco`
  - [x] ArUco marker primitive namespace
  - [x] Remove full detector from primary docs after migration
- [x] `detectors`
  - [x] Composed detector pipeline namespace
- [x] `calibration`
  - [x] Camera/pose/projection math namespace
- [x] `motion`
  - [x] Raster motion primitive namespace
- [x] `temporal`
  - [x] Structured smoothing/stabilization namespace
- [x] `io`
  - [x] Debug reports, raw planes, deterministic fixture IO, and PGM/PPM inspection namespace

## Facade Metadata

- [x] Typed baseline namespace ownership table.
- [x] Public lookup helper for namespace ownership.
- [x] Facade-level compile tests for re-exported baseline APIs.

## Not Owned Here

- [x] No CV operation implementation.
- [x] No detector pipeline implementation.
- [x] No graph/runtime integration.
- [x] No hidden dependencies that bypass owning crates.
