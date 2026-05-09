# eidos-detectors Task List

Detector crate. This crate owns full detection pipelines that compose primitive crates: preprocessing, candidate generation, sampling, classification/decode, scoring, dedupe, and structured detection output. Primitive CV algorithms stay in their owner crates.

## Identity

- [x] Own detector-level orchestration and configs.
- [x] Re-export transitional ArUco detector surface.
- [x] Move full ArUco frame detector from `eidos-aruco` here.
- [ ] Add generic pipeline traits that compose frame, mask, contour, sampling, calibration, and temporal primitives.
- [ ] Keep reusable primitives in their primitive crates.

## CV Method Ownership

- [ ] ArUco detector pipeline
  - [x] Luma access/preprocess stage
  - [x] Threshold/mask stage through `eidos-mask`
  - [x] Contour/quad candidate stage through `eidos-contour`
  - [x] Perspective/grid sampling through `eidos-sampling`
  - [x] Marker decode through `eidos-aruco`
  - [ ] Pose through `eidos-calibration`
  - [ ] Dedupe/quality ordering
  - [ ] Per-stage timing/diagnostics
  - [ ] Benchmark/regression coverage
- [ ] Generic fiducial detector pipeline
  - [ ] Candidate source trait
  - [ ] Patch sampler trait
  - [ ] Decoder/classifier trait
  - [ ] Quality score model
  - [ ] Structured output independent of marker family
  - [ ] Benchmark/regression coverage
- [ ] Blob/region detector
  - [ ] Threshold/mask input
  - [ ] Components through `eidos-mask`
  - [ ] Contours through `eidos-contour`
  - [ ] Area/circularity/inertia/convexity filters
  - [ ] Keypoint output
  - [ ] Benchmark/regression coverage
- [ ] Shape detector
  - [ ] Lines/rectangles/quads/circles from contour primitives
  - [ ] Hough line pipeline
  - [ ] Hough circle pipeline
  - [ ] Candidate scoring
  - [ ] Non-maximum suppression/dedupe
  - [ ] Benchmark/regression coverage
- [ ] Feature/keypoint detector pipeline
  - [ ] Harris corner detector composition
  - [ ] Shi-Tomasi corner detector composition
  - [ ] FAST keypoint decision
  - [ ] ORB-style orientation/descriptor decision
  - [ ] Keypoint scoring and non-maximum suppression
  - [ ] Benchmark/regression coverage
- [ ] Template/pattern detector pipeline
  - [ ] Template matching via filter/sampling primitives
  - [ ] Normalized cross-correlation decision
  - [ ] Multi-scale search policy
  - [ ] Match score and suppression model
  - [ ] Benchmark/regression coverage
- [ ] Additional fiducial detector pipelines
  - [ ] AprilTag-style detector handoff decision
  - [ ] Charuco/board detector composition
  - [ ] Circle-grid detector composition
  - [ ] Checkerboard detector composition
  - [ ] Benchmark/regression coverage
- [ ] Motion/object detector composition
  - [ ] Motion mask source through `eidos-motion`
  - [ ] Component/contour extraction
  - [ ] Region scoring and filtering
  - [ ] Temporal handoff to `eidos-temporal`
  - [ ] Benchmark/regression coverage
- [ ] Pipeline diagnostics
  - [ ] Stage timings
  - [ ] Intermediate counts
  - [ ] Reject reason counters
  - [ ] Optional debug frame outputs via `eidos-draw`/`eidos-io`
  - [ ] Stable report schema

## Boundaries

- [ ] Do not own threshold algorithms.
- [ ] Do not own contour algorithms.
- [ ] Do not own marker dictionary decode.
- [ ] Do not own pose math.
- [ ] Do own the recipe, dataflow, scoring, and diagnostics for full detectors.
