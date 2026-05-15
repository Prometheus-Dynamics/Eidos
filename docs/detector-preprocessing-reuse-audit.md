# Detector Preprocessing Reuse Audit

This audit records whether detector-facing preprocessing owns local CV kernels or routes through the lower-level crates that already carry algorithm naming, scalar/x86 parity coverage, metrics, and scratch policy.

## Current Detector Boundary

`eidos-detectors` is a composition crate. It should own pipeline staging, diagnostics, candidate handoff, and detector-specific filtering, not duplicate thresholding, contour tracing, sampling, geometry, or decoding kernels.

## ArUco Detector Pipeline

| Stage | Current Implementation | Owning Primitive Crate | Reuse Status |
| --- | --- | --- | --- |
| Mask preprocessing | `ArucoMaskPrep` wraps `AdaptiveMeanThreshold` with `AdaptiveThresholdConfig` and calls `ThresholdArgs` | `eidos-mask` | Reused |
| Candidate contour source | `CandidateQuadFinder` owns a `ContourFinder` configured with explicit `ContourTraceAlgorithm` | `eidos-contour` | Reused |
| Contour measurement | `CandidateQuadFinder` calls `ContourMeasurer` and `quad_candidate` | `eidos-contour` | Reused |
| Candidate fallback bounds | Detector-local rectangle-to-quad conversion from contour measurement bounds | `eidos-detectors` | Acceptable detector scoring/handoff logic |
| Marker bit sampling and decode | `ArucoDetector` calls `QuadDetectionDecoder::apply(DecodeQuadsArgs { frame, quads })` | `eidos-aruco` | Reused |
| Dictionary lookup and correction | `QuadDecoder`, generated OpenCV dictionaries, packed-byte decode helpers | `eidos-aruco` | Reused |
| Pose estimation | `TagPoseEstimator` and projection helpers call calibration primitives | `eidos-aruco` + `eidos-calibration` | Reused |

## Guardrails

- Detector preprocessing must keep using `AdaptiveMeanThreshold` instead of owning a local adaptive threshold loop.
- Candidate extraction must keep using `ContourFinder` with an explicit `ContourTraceAlgorithm`; any alternate candidate source must name its algorithm at the config boundary.
- Decode must stay in `eidos-aruco`; `eidos-detectors` should not duplicate marker bit-grid or dictionary matching logic.
- Detector-local code may filter, rank, dedupe, and convert primitive outputs into detector domain structs.

## Remaining Work

- Add detector stage metrics that include the underlying threshold, contour, candidate filter, warp/bit sampling, and decode breakdown.
- Add reusable detector plan objects so mask scratch, contour storage, and decode buffers can be retained across video frames.
- Add ROI support after candidate prediction/tracking so preprocessing can operate on bounded windows.
