# TODO

## Current Direction

Primary goal: keep the current 2995-detection full-video golden baseline while
driving the CM5 native `1280x800` detector toward a p50 below 1 ms/frame. The
detector must remain stateless, full-resolution, and non-fused.

The current golden profile is encoded in
`crates/benches/src/bin/video_aruco_component_prefilter.rs` as
`--profile cm5-golden-2995`. Use the profile instead of copying the long flag
set by hand.

Golden evidence:

- `metrics/current/golden_2995/README.md`
- `metrics/current/golden_2995/contract.toml`
- `metrics/current/visual_2995/eidos_2995_report.md`
- `metrics/current/visual_2995/eidos_2995_detections.csv`
- `metrics/current/visual_2995/eidos_2995_detections_overlay.mp4`

Golden detector contract on `recording_7d7ca24f`, full 2042-frame video:

| Width | Height | Detections | Detection Frames | Max Detections/Frame | Avg | P50 | P95 | P99 | Max |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1280 | 800 | 2995 | 1760 | 3 | 1.21 ms | 1.12 ms | 1.75 ms | 3.25 ms | 7.94 ms |

Any detector change that affects candidate selection, quads, decode, corner
ordering, or ROI handling must run against the full video and compare against
`metrics/current/visual_2995/eidos_2995_detections.csv`. A speed win that loses
golden detections is not a replacement unless the miss/false-positive behavior
is explicitly reviewed and accepted.

Constraints:

- Do not add detector-private CV operations; reusable primitives belong in the
  appropriate CV crate.
- Do not discard detections, cap ROIs, downscale, or skip valid data as a speed
  trick.
- Keep Rayon usage minimal. The current golden uses two worker threads; do not
  increase beyond two threads unless explicitly requested for a one-off test.
- Do not turn the whole detector into one fused operation. Optimized paths must
  be exposed through reusable representations and negotiated op edges.
- Exact modes must prove equivalence against the current baseline by mask bytes,
  component stats, candidate quads, detections, or clearly named comparison
  reports.
- Run x86 first for correctness, then CM5 after local correctness and timing
  look sane.
- Every completed task should produce a report under `metrics/current/`.

Current deep-stage shape for the 2995 golden profile on CM5:

| Stage | P50 | Notes |
| --- | ---: | --- |
| mask_prep | ~615 us | biggest cost; radius-5 box-high-pass NEON path, two row bands |
| ccl_roi_select | ~280 us | compact-run CCL and ROI selection |
| roi_quads | ~190 us | parallel two-worker ROI quad tracing/proposal |
| decode_post | ~40 us | decode, corner order, final filtering |
| detector_total | ~1.12 ms | total-only p50, full video, 2995 detections |

The next speed work should focus on code and data-path reductions, not value
tuning: reduce mask cycles, reduce CCL bookkeeping, make ROI quad tracing
cheaper, and keep diagnostics out of timing-sensitive runs unless explicitly
enabled.

## Multimodal Binary Representations

- [ ] Define first-class binary representations shared by CV crates:
      `MaskFrame`, `RunImage`, and `MaskAndRuns`.

      `RunImage` should store frame dimensions, row offsets, and foreground
      runs with an explicit inclusive/exclusive convention. It must be usable by
      CCL, morphology, contour, visualization, and candidate-generation code.

- [ ] Decide ownership and scratch behavior for `RunImage`.

      It should support retained scratch reuse, borrowed views where possible,
      and deterministic capacity reporting so benchmarks can show memory cost.

- [ ] Add exact `RunImage -> MaskFrame` materialization.

      This is required for debug/video output and byte-equivalence checks, but
      production paths should not pay for it unless a consumer requests a mask.

- [ ] Add `MaskFrame -> RunImage` conversion as a compatibility bridge.

      This lets existing mask-producing ops feed run-list consumers during the
      transition and gives a reference for validating native threshold-to-runs.

## Operation Negotiation

- [ ] Add representation negotiation traits or equivalent APIs for graph edges.

      Producers declare supported outputs. Consumers declare preferred inputs.
      The executor chooses the cheapest compatible representation, with
      `MaskFrame` as the conservative fallback.

- [ ] Add a compact edge-reporting mechanism.

      Reports should show which representation each edge negotiated, which
      buffers were materialized, whether the mode was exact or approximate, and
      why any fallback happened.

- [ ] Add tests for negotiation behavior.

      Cover `Threshold -> Display` choosing `MaskFrame`, `Threshold -> CCL`
      choosing `RunImage`, and `Threshold -> Debug+CCL` choosing `MaskAndRuns`.

## Threshold Outputs

- [ ] Make box-local high-pass threshold multimodal.

      It should produce `MaskFrame`, `RunImage`, or `MaskAndRuns` from the same
      operation. The `RunImage` mode should avoid writing a full binary mask.

- [ ] Make adaptive mean threshold multimodal after the box-high-pass path is
      proven.

      Keep exact output semantics. If an optimized run mode is approximate, name
      it separately and do not compare it as an exact replacement.

- [ ] Benchmark threshold by requested output.

      Measure `MaskFrame`, `RunImage`, and `MaskAndRuns` separately on x86 and
      CM5. Report average/P95/max, scratch capacity, and output equivalence.

- [ ] Investigate threshold algorithms for fast run emission.

      Rolling box contrast, high-pass box filter, separable mean-minus-source,
      and integral/rolling hybrids should be judged by how fast they produce
      `RunImage`, not only by mask-write speed.

## CCL Inputs

- [ ] Add CCL input modes for both `MaskFrame` and `RunImage`.

      The run-list mode should skip pixel scanning and connect adjacent-row runs
      directly. It must preserve component stats and filtering semantics.

- [ ] Build a production-comparable benchmark for
      `Threshold(Runs) -> CCL(Runs)` versus current
      `Threshold(Mask) -> CCL(Mask)`.

      Report average/P95/max, frames over 3 ms, component/ROI/candidate/
      detection deltas, scratch capacity, and eliminated materialized buffers.

- [ ] Preserve the existing mask-fed CCL path as a correctness/control fallback.

      Do not delete it until run-fed CCL has broad fixture coverage and can
      materialize/debug masks when needed.

## Candidate And Contour Inputs

- [ ] Add run-list-native quad candidate experiments behind generic input modes.

      Candidate extraction should be able to consume `RunImage + Components` or
      fall back to `MaskFrame + ROIs`. First prototypes may use run endpoints,
      component bbox, boundary spans, convex hull, line fitting, or corner
      scoring. Do not cap candidates or drop valid components as a speed trick.

- [ ] Add a contour-from-runs backend as a reusable contour primitive.

      Input is a `RunImage` or component run spans; output is standard contour
      data. This is the generic replacement path for ROI Suzuki when a full mask
      exists only because the current contour API demands one.

- [ ] Keep ROI Suzuki as the correctness fallback.

      The goal is to make it unnecessary for easy candidates, not to remove the
      proven path before run-list candidates are validated.

## Validation And Reporting

- [ ] Add a multimodal path comparison report.

      It should run the current baseline and each negotiated representation path
      over the same fixture and report timings, output deltas, and materialized
      buffers.

- [ ] Add byte-for-byte mask equivalence checks for exact run paths.

      `Threshold(Mask)` should match `Threshold(Runs) -> materialize mask` in
      exact modes.

- [ ] Add component/detection equivalence checks for run-fed CCL.

      Compare component stats, accepted components, candidate quads, detections,
      and frame-level detection differences.

- [ ] Keep the full-video stage visualizer available for debugging.

      The current golden overlay video lives under
      `metrics/current/visual_2995/eidos_2995_detections_overlay.mp4`.

## CM5 Device Instructions

Device:

```text
host: 172.31.250.1
login: root:root
repo/runtime root: /var/lib/helios/eidos-opencv-neon/eidos
input raw gray: /var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw
metrics dir: /var/lib/helios/eidos-opencv-neon/eidos/metrics
```

Build:

```sh
cross build -p eidos-benches --bin video_aruco_component_prefilter \
  --release --target aarch64-unknown-linux-gnu --features rayon,simd,neon
```

Deploy:

```sh
sshpass -p root ssh -o StrictHostKeyChecking=no root@172.31.250.1 \
  'cat > /var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter && chmod +x /var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter' \
  < target/aarch64-unknown-linux-gnu/release/video_aruco_component_prefilter
```

Run:

Reported ArUco tuning runs should use the full 2042-frame video. Do not use
the old 200-frame slice for detector changes, ROI tuning, timing comparisons,
or visual validation; it misses too many close-tag and flicker cases.

```sh
sshpass -p root ssh -o StrictHostKeyChecking=no root@172.31.250.1 \
  'env RAYON_NUM_THREADS=2 \
   /var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter \
    --raw-gray /var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw \
    --width 1280 --height 800 \
    --profile cm5-golden-2995 \
    --total-only \
    --out /var/lib/helios/eidos-opencv-neon/eidos/metrics/<report>.md \
    --detections-csv /var/lib/helios/eidos-opencv-neon/eidos/metrics/<report>.csv'
```
