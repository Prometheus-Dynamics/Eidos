# Changelog

All notable changes to this workspace should be documented in this file.

The format is based on Keep a Changelog and Eidos follows Semantic Versioning.

## [Unreleased]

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
