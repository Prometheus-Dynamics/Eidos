# eidos-aruco Task List

ArUco primitive crate. This crate owns marker-family data, marker bit-grid representation, dictionary lookup, rotation/correction decode, and ArUco-specific structured outputs. Full frame detection orchestration belongs in `eidos-detectors`; generic quad extraction belongs in `eidos-contour`; generic grid/patch sampling belongs in `eidos-sampling`.

## Identity

- [x] Own ArUco dictionaries, bit grids, marker ids, rotations, and decode quality.
- [x] Own marker-level encode/decode without requiring frame access.
- [x] Keep frame detector orchestration out of this crate after the transition.
- [ ] Consume generic contour quads and sampling patches instead of owning those algorithms.
- [ ] Keep pose wrappers only where they add marker-specific semantics over `eidos-calibration`.

## CV Method Ownership

- [x] Dictionary metadata and lookup
  - [x] 4x4_50, 5x5_100, 6x6_250
  - [x] Additional 4x4/5x5/6x6/7x7/AprilTag-family data already imported
  - [ ] Dictionary validation audit for every shipped family
  - [ ] Collision/min-distance report per family
  - [ ] Compact dictionary lookup table
  - [ ] Allocation-free decode path
  - [ ] Benchmark/regression coverage
- [x] Marker bit-grid representation
  - [x] Packed marker bytes
  - [x] Rotation-aware bit access
  - [x] Marker rendering from dictionary/id/rotation
  - [x] Quad point sampling through `eidos-sampling`
  - [x] Luma frame sampling through `eidos-sampling`
  - [ ] Border-bit validation helpers
  - [ ] Payload/metadata split helpers
  - [ ] Static-size small grid storage for common families
  - [ ] Move remaining threshold-to-bit policy into a generic sampling/grid helper
  - [ ] Benchmark/regression coverage
- [x] Hamming decode and correction
  - [x] Rotation-aware decode
  - [x] Reject reason and hamming distance
  - [ ] Configurable correction limits per dictionary
  - [ ] Popcount table strategy
  - [ ] CPU intrinsic popcount dispatch
  - [ ] Benchmark/regression coverage
- [x] Detection collection utilities
  - [x] Scale/offset detections
  - [x] Merge by id
  - [x] Spatial dedupe
  - [x] Area/id filters
  - [x] Stable ordering/select-one
  - [ ] Generic detection collection handoff to `eidos-detectors`
  - [ ] Confidence/quality ordering policy
  - [ ] Benchmark/regression coverage
- [x] ArUco pose wrapper
  - [x] Marker corners + camera intrinsics to pose via `eidos-calibration`
  - [ ] Multi-marker board pose handoff contract
  - [ ] Pose uncertainty/quality fields
  - [ ] Decide whether generic fiducial pose belongs in calibration or detectors

## Transitional Removals

- [x] Move current `ArucoDetector` frame pipeline to `eidos-detectors`.
- [x] Replace ArUco-owned quad finding with `eidos-contour` quad candidates.
- [x] Replace ArUco-owned quad point/luma frame sampling with `eidos-sampling`.
- [ ] Replace remaining ArUco bit-grid threshold policy with a generic sampling/grid helper.
- [x] Keep only compatibility re-exports needed for a short migration window.
