# Fast Candidate Root Cause Notes

Date: 2026-06-02

Detector under test:

```text
DETECTOR_ID=deployable-fast-candidate-v1
artifact=/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_lattice_homography_guarded_20260531
artifact_sha=5a92bf5ad3b116f5836c5cd9c8df5f3294952b77f7b3bc2e31bec7fdb5610c1a
mode=SINGLE_ARTIFACT_UNIFORM_ARGS
```

Required metric sets:

```text
video source=/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_universal_gate_20260531_111551/summary.md
video frames=2042 detections=3000 avg=0.956ms p50=0.918ms p95=1.402ms max=3.117ms

stills source=/var/lib/helios/eidos-opencv-neon/eidos/metrics/detector_manager_1780396952/manifest_summary.csv
stills count=68 ok=44 low=20 high=4 detections=926 avg=1.349ms p50=1.105ms p95=2.458ms max=3.788ms
```

Worst offender classes are listed in
`testing/detector_registry/fast_candidate_failure_classification.md`.

## Component-Prefilter Zero

Cases: `n18`, `n22`, `n23`, `n24`, `n25`

Probe:

```text
/var/lib/helios/eidos-opencv-neon/eidos/metrics/root_cause_zero_components_20260523_024805/zero_component_probe.csv
```

Root cause:

- The normal high-pass component prefilter emits no kept components for these
  dim/blurred frames.
- Lowering only `--mask-offset` to `5` or `3` does not recover any detection.
- `--tile-roi-rescue` does not recover any detection.
- Fixed-dark evidence recovers `n18` only: 2 detections in about 1.0-1.5ms.
- Min/max stretch recovers `n18`, `n22`, `n23`, and `n24`, but costs about
  2.9-4.3ms on these 640x480 stills and still misses `n25`.

This is an upstream contrast/evidence problem, not a normal decode-sampler
problem. The fast path needs a bounded way to create real tag-shaped components
under dim/blurred contrast. A full-frame min/max stretch explains the misses but
is too expensive to accept as-is.

## Decode Zero After Evidence

Cases: `n17`, `n20`, `c8`, `cap017`

Probe:

```text
/var/lib/helios/eidos-opencv-neon/eidos/metrics/root_cause_decode_zero_20260523_024856/decode_zero_probe.csv
```

Root cause:

- Baseline has components/quads, but no decoded IDs.
- Switching only decode sampling to `mean3x3-minmax` or `mean3x3-sweep5`
  recovers none of the four cases.
- `--predecode-refine-edges` recovers none of the four cases.
- Contrast/evidence changes recover some cases:
  - fixed-dark recovers `n20` and `cap017`.
  - min/max stretch recovers `n17` and partially recovers `c8`.

This points at incomplete/bad candidate evidence or quad geometry before decode,
not a simple bit-sampling choice.

## Board Completion Low

Cases: `j2`, `j3`, `c3`, `c4`, `c6`, `c7`, `cap001`, `cap002`

Root cause:

- These are not component-zero failures. They have ROI, quad, and component
  evidence.
- `j2`, `j3`, `cap001`, and `cap002` decode sparse islands of the board; the
  lattice/direct completion is not filling the missing board.
- `c3` and `c4` decode only a center-left subset while comparison data also
  tops out around 19, so this needs visual/corner review before tuning.
- `c6` and `c7` decode IDs `0..18`; user review says 19 appears correct, so
  these rows are likely bad still expectations for tuning purposes.

Do not fix these by falling back to min-area-rect at the cost of corner quality.
The failure is board completion and corner/quad quality, not lack of CCL.

## High Count Or Duplicate

Cases: `c1`, `c2`, `cap008`, `cap018`

Root cause:

- `cap008` contains a duplicate ID `13`, so it is a real dedup/corner overlap
  failure.
- `cap018` is one high without a duplicate ID in the detection list; it needs
  visual review to decide false positive vs expected-count issue.
- `c1` and `c2` are high versus manifest expectations, but the reference
  comparison also returns high counts. These are likely expected-range or crop
  labeling problems until visual review proves otherwise.

## Partial Decode Low

Cases: `cap013`, `cap020`, `cap022`

Root cause:

- These are near-miss board/visibility cases, not zero-evidence cases.
- ROI/quad/component counts are present and moderate.
- Missing IDs are sparse rather than full-board-zero, so treat these as
  candidate/corner/decode quality misses after the upstream evidence stage.

## Timing Tail

Cases: `cap004`, `cap005`

Probe:

```text
/var/lib/helios/eidos-opencv-neon/eidos/metrics/root_cause_timing_tail_20260523_024916
```

Root cause:

- `cap004` reproduced as a workload tail at 3.297ms. Stage timing shows
  `roi_quads` dominates at about 2.22ms, with 33 ROIs, 44 ROI quads, and
  465031 traced ROI pixels.
- `cap005` did not reproduce the old 5.011ms tail on this single rerun; it ran
  at 1.589ms. Keep it as residual tail risk until repeated timing reproduces it.

Timing fixes should target bounded ROI trace/quad work, not decode.
