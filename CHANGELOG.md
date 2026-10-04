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

## [1.0.0] - 2026-04-19

- Established the Eidos workspace baseline.
- Added standardized docs, testing, CI, linting, and helper scripts.
- Added `scripts/repo-clean.sh` as the pre-commit cleanup and verification entrypoint.
