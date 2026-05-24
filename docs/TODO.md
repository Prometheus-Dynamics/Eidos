# TODO

## Current Direction

Primary goal: drive the reusable ArUco/AprilTag primitive path toward a CM5
average near 1 ms/frame. The hard 3 ms/frame ceiling is only an intermediate
tail-control gate.

The old mask -> CCL -> ROI Suzuki rescan path is now the correctness/control
baseline, not the main optimization plan. Full-frame mask materialization,
full-frame mask rescanning, and per-ROI mask/contour rescans are too expensive
for the 1 ms target.

New work should build a generic multimodal primitive system: operations remain
separate graph nodes, but producers and consumers can negotiate cheaper reusable
intermediate representations such as run lists. This should provide fusion-like
speedups without creating monolithic fused detector operations.

Constraints:

- Do not add detector-private CV operations; reusable primitives belong in the
  appropriate CV crate.
- Do not discard detections, cap ROIs, downscale, or skip valid data as a speed
  trick.
- Do not directly use rayon for this pass. It is fine to make data structures
  easier to split later.
- Do not turn the whole detector into one fused operation. Optimized paths must
  be exposed through reusable representations and negotiated op edges.
- Exact modes must prove equivalence against the current baseline by mask bytes,
  component stats, candidate quads, detections, or clearly named comparison
  reports.
- Run x86 first, then CM5 after local correctness and timing look sane.
- Every completed task should produce a report under `metrics/current/`.

Current reference baseline on `recording_7d7ca24f`, 200 predecoded `1280x800`
gray frames, CM5 NEON:

| Path | Avg | P95 | Max | Notes |
| --- | ---: | ---: | ---: | --- |
| current guarded baseline | 2.69 ms | 3.16 ms | 3.68 ms | full mask + mask-fed CCL + ROI Suzuki |
| stricter ROI filter candidate | 2.29 ms | 2.57 ms | 2.57 ms | `min_extent=30`, `max_aspect_x100=220`, same architecture |

The stricter ROI filter is useful, but it does not change the structural floor:
mask and CCL still cost about 2 ms combined on CM5. The next meaningful step is
removing mask materialization and mask rescans from production paths.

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

      The current generated videos for `min_extent=30`, `max_aspect_x100=220`
      live under `metrics/current/cm5/component_prefilter_stage_videos_full_extent30_asp220/`.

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
  --release --target aarch64-unknown-linux-gnu --features neon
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
  '/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter \
    --raw-gray /var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw \
    --width 1280 --height 800 \
    --roi-ccl run-length \
    --min-width 20 --min-height 20 --min-area 300 \
    --min-extent-percent 15 --max-extent-percent 90 --max-aspect-x100 300 \
    --roi-pad 2 --roi-pad-max 2 \
    --out /var/lib/helios/eidos-opencv-neon/eidos/metrics/<report>.md \
    --csv /var/lib/helios/eidos-opencv-neon/eidos/metrics/<report>.csv'
```
