# Changelog

All notable changes to this workspace should be documented in this file.

The format is based on Keep a Changelog and Eidos follows Semantic Versioning.

## [Unreleased]

- `daedalus-rs` 3.0.0 (Daedalus `dev`, tag `v3.0.0`, locked at e7e88fc),
  with the same spec as Styx's; Styx `dev` is locked at 3ab3707, its own
  Daedalus 3.0.0 bump, so both share one `daedalus-rs`. `eidos-daedalus` needed no source changes: the 3.0 API was already
  in the `dev` commit it tracked. `eidos-daedalus-plugin` is rebuilt for
  plugin ABI 8; `install_into` now returns the `InstallPath`, and the
  library needs `InstallPath::RustAbi` (the stable path carries no Rust
  types, so neither `FrameLease` nor the hand-off types), which means
  building it in the host's own `cargo build`. The dylib load test checks
  that path; `docs/daedalus.md` and the README say so, and their snippets
  ask for `daedalus-rs` 3.
- The op crates build without `std`, as `no_std` + `alloc`: eidos-core,
  -frame, -scratch, -sampling, -filter, -color, -geometry, -mask, -contour,
  -draw, -motion, -calibration and the `eidos` facade (see
  `docs/portability.md`). An application provides a global allocator and a
  panic handler, nothing else; a platform clock for stage timings and
  `critical-section` (targets without compare-and-swap) are optional. With
  `std` (default) builds and outputs are unchanged. Without it SIMD is
  chosen at compile time, environment knobs take their defaults, and the
  ops built on transcendental math (gamma, log, bilateral, recursive
  Gaussian, gradient orientation, Lab) can differ by one level. Proven on
  `thumbv7em-none-eabihf`, `aarch64-unknown-none` (linked images) and
  `riscv32imc-unknown-none-elf` (with `critical-section`) by
  `scripts/check-nostd.sh` and the `eidos-nostd-smoke` crate.
- New features: `std` on every crate above (in `default`); `aruco` on
  `eidos-draw` (marker and tag-pose drawing; in `default`, implies `std`);
  `aruco`, `detectors`, `temporal` and `io` on the facade (all in
  `default`, each implies `std`). `--no-default-features` now also drops
  `std` (and, on the facade, those four namespaces): a build that turned
  the defaults off to choose SIMD features adds `std` (and the namespaces
  it uses) back, e.g. `--no-default-features --features
  std,aruco,detectors,temporal,io,simd`. `rayon` implies `std`.
- `eidos_frame::frame_in_region` / `mask_in_region` (with
  `region_frame_bytes`) build an op's output over caller memory (a
  writable Styx `MemoryRegion`), which the op writes in place, with or
  without `std`; `validate_writable` accepts such frames. `eidos_core`
  re-exports `MemoryRegion` and `RegionHooks`.
- `eidos_core::math::Float` is Styx's float shim (`styx_core::math`), and
  eidos-core no longer depends on `libm` itself. `eidos_core::sync` adds
  `Weak`, every atomic width, `AtomicPtr`, `fence` and `compiler_fence`.
  Styx `styx-core-rs` 0bee9e4: region frames over writable memory are
  mutable, shared views are read-only. Styx 425eb87: `may_alias` compares
  region frames' memory, so ops take region frames next to owned ones (the
  smoke set reads its region source directly); the tests' host-memory
  backings report theirs (`ExternalBacking::host_spans`).
- `eidos-test-fixtures` builds without `std` (feature `std`, in `default`),
  so the op crates' host tests run their `no_std` paths;
  `install_test_clock` makes stage timings tick there.
- The draw overlays' Rayon test frames are large enough to clear the
  bandwidth-bound row gate, so on x86 it compares Rayon rows with serial
  rows again (it expected Rayon where the gate kept three-byte frames
  serial); CI runs the row-parallel tests with `rayon`.

- Added the optional `daedalus` feature of the `eidos` facade
  (`eidos-daedalus`, plus the `eidos-daedalus-plugin` cdylib): the ArUco and
  AprilTag stages, the detector node groups and 43 filter, colour, geometry,
  mask and motion ops as Daedalus nodes, with typed config ports, stable
  hand-off type keys and graph templates (see `docs/daedalus.md`).
- `daedalus-rs` now follows Styx's spec (`branch = "dev"`). The ArUco node
  configs derive Daedalus's `NodeConfig` and their enums `DaedalusTypeExpr`;
  `aruco.pose` takes `refined_corners` as an optional input and falls back to
  the decoded corners, so a pose template no longer adds refinement; the
  plugin declares its `styx.frames` dependency and the cdylib links Styx's
  frame plugin.
- Added the operation catalog (`eidos_core::catalog`): every op crate lists
  its operations (`<crate>::catalog::operations()`) with typed ports,
  parameters derived from its config structs (`#[derive(OpParams)]`,
  `#[derive(ParamEnum)]` in `eidos-macros`, replacing the unused
  `eidos_operation_metadata!`), format paths and a uniform constructor.
  `eidos-daedalus` generates its op nodes from it: 142 generated nodes now
  (every Eidos operation except the hand-written ArUco stages and detector
  and three planner-only ids), replacing the 43 `op_nodes!` rows; their ids
  are unchanged. Config enums of the generated nodes are inline enum ports
  (the `eidos:border`, `eidos:edge_operator`, ... type keys are gone), and
  `filter.bilateral`'s `disc` port is now `spatial_support`
  (`square`/`disc`). `CvOperationId` gains `ArucoMarkerValidator` and
  `ArucoCornerRefiner`.
- Difference of Gaussians, Laplacian of Gaussian, the fast guided filter,
  the tile contrast ops, the row-ring and window-statistics thresholds
  (Sauvola, Niblack) and `eidos-scratch`'s joined region names no longer
  allocate per call once warm; outputs are unchanged.

## [1.0.0] - 2026-04-19

- Established the Eidos workspace baseline.
- Added standardized docs, testing, CI, linting, and helper scripts.
- Added `scripts/repo-clean.sh` as the pre-commit cleanup and verification entrypoint.
