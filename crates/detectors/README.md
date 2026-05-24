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
