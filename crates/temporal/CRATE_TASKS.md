# eidos-temporal Task List

Temporal crate. This crate owns deterministic stateful smoothing, stabilization, temporal consensus, and short-horizon structured observation state. Raster motion stays in `eidos-motion`; full detector recipes stay in `eidos-detectors`.

## Identity

- [x] Own stateful smoothing structs.
- [x] Own stabilization of structured detections and poses.
- [x] Generalize beyond ArUco-specific detection structs.
- [ ] Add temporal consensus and short-horizon track state.
- [ ] Keep pixel/frame differencing out of this crate.

## CV Method Ownership

- [x] Detection smoothing
  - [x] Current input: ArUco detections
  - [x] State keyed by marker id
  - [x] Missing detection aging
  - [x] Deterministic output order
  - [x] Generic structured observation smoothing
    - [x] Generic observation id
    - [x] Arbitrary point/keypoint/quad point list
    - [x] Missing observation aging
    - [x] Deterministic output order
    - [x] Frame index capture
    - [x] Reset on point-count change or large point jump
  - [ ] Generic detection/keypoint input trait
  - [x] Confidence smoothing
  - [ ] Per-corner smoothing policy
  - [ ] Benchmark/regression coverage
- [x] Pose smoothing
  - [x] Translation alpha smoothing
  - [x] Rotation vector first cut
  - [ ] Quaternion/rotation-aware smoothing
  - [ ] Confidence weighting
  - [ ] Reset/outlier policy
  - [ ] Velocity estimate
  - [ ] Benchmark/regression coverage
- [x] Track stabilization
  - [x] Generic track id
  - [x] Lifecycle states: tentative/confirmed/lost
  - [x] Timestamp/frame-index policy
  - [x] Quality decay
  - [x] Association gate hooks
  - [ ] Benchmark/regression coverage
- [x] Temporal consensus
  - [x] N-frame voting
  - [x] Median/trimmed mean observation fusion
  - [x] Outlier rejection
  - [x] Stable detection promotion
  - [x] Reject reason aggregation
  - [ ] Benchmark/regression coverage
- [x] Prediction primitives
  - [x] Constant-position predictor
  - [x] Constant-velocity predictor
  - [x] Kalman filter decision
    - [x] Explicitly deferred from current primitive set
  - [x] Smoothing vs prediction API boundary
  - [ ] Benchmark/regression coverage

## Data Targets

- [x] ArUco detection compatibility during transition
- [x] Generic point/quad/keypoint observations
- [ ] Generic pose observations
- [ ] Serde-ready configs/state where app boundaries need them
