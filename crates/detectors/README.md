# eidos-detectors

`eidos-detectors` is an orchestration crate. A detector should stitch together
CV primitives from the owning crates, hold detector-specific state, route
scratch buffers, and report stage diagnostics. It must not become a home for
new image processing, contour, geometry, sampling, thresholding, decoding, or
filtering algorithms.

## Ownership Boundary

Detector code may own:

- Pipeline configuration for detector stages.
- Reusable detector scratch that is specific to composing stages.
- Stage timing, counts, diagnostics, and detector output assembly.
- Detector-specific policy choices, such as which primitive operation to call
  and in what order.

Detector code must not own:

- Threshold algorithms, mask polarity transforms, morphology, or binary mask
  operations. These belong in `eidos-mask` or `eidos-frame`.
- Contour tracing, contour filtering, polygon approximation, convexity tests,
  quad extraction, or shape metrics. These belong in `eidos-contour` or
  `eidos-geometry`.
- Patch/cell sampling, marker-border sampling, dictionary decode, or marker
  family rules. These belong in `eidos-aruco` or `eidos-sampling`.
- Resize, pyramid construction, remap, warp, or camera geometry primitives.
  These belong in `eidos-geometry`.
- Detector-local copies of generic algorithms. If a detector needs an operation,
  promote the operation to the owning primitive crate first, then call it from
  the detector.

The practical rule: if an operation can be benchmarked, tested, named, or reused
outside one detector, it is not detector code.

## ArUco stages

`ArucoDetector` runs three stages that are also public on their own, so a
caller can schedule them separately (for example threshold and quads on a
half-size plane, decode on the full frame):

1. `ArucoMaskPrep` — adaptive-mean threshold, inverted by default.
2. `CandidateQuadFinder` — outer contours of the foreground, reduced to
   convex quads.
3. `QuadDetectionDecoder` — bit-grid sampling and dictionary decode.

Between stages 1 and 2 the foreground can travel as a byte mask or as
per-row runs:

- `ArucoMaskPrep::apply` writes a `MaskFrame`; `CandidateQuadFinder::apply`
  reads it.
- `ArucoMaskPrep::apply_runs_into` writes a `CompactRunImage` (per-row
  `RowRun { start_x, end_x }` with row offsets) without writing a mask;
  `CandidateQuadFinder::apply_runs_into` reads it. The runs are exactly the
  runs of the mask `apply` would write, and the quads are exactly the quads
  `apply` finds on that mask, in the same order. The run path joins runs
  into 8-connected components, drops components whose bounding box is below
  the finder's `min_width`/`min_height` before tracing, and traces only the
  survivors.

Every `apply_into`-style call (`ArucoMaskPrep::apply`/`apply_runs_into`,
`CandidateQuadFinder::apply`/`apply_runs_into`, `ArucoDetector::apply_into`)
reuses scratch held by the stage and makes no heap allocation once warmed up
on a frame size; `tests/aruco_stage_allocations.rs` checks this with a
counting allocator. `ArucoDetector::apply_into` keeps its stage report in the
detector (`last_report`); the `*_with_report` calls return a copy.
