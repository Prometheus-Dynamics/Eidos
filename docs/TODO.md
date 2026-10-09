# TODO

## Current Direction

Primary goal: establish a universal golden detector that works on the recorded
video and every webcam still with one shared detector setting set, while driving
the CM5 native `1280x800` detector toward a p50 below 0.9 ms/frame. The detector
must remain stateless, full-resolution, and non-fused.

Soft reset rule as of 2026-05-26: `3000` accepted detections is the recorded-video
baseline. Historical higher counts are considered suspect because the older
detector had known false-positive behavior and those higher-count runs were not
visually reviewed by the user.

Recorded-video baseline rule: `3000` accepted detections is the comparison
baseline. Higher full-video counts are investigation data only, not a promoted
target, unless the user explicitly reviews the output and accepts the extra
detections as real.

The current universal soft-reset profile is encoded in
`crates/benches/src/bin/video_aruco_component_prefilter.rs` as
`--profile cm5-universal-3000`. It uses the same detector settings for recorded
video and webcam stills; only the ArUco family changes. The video-only
`--profile cm5-golden-3000` profile remains as a reference/compatibility
baseline. Old `2995` profile aliases are intentionally not valid baseline names
anymore.

Golden evidence after the metric wipe should be regenerated under
`metrics/current/` before treating a profile as final:

- full-video timing report
- full-video detections CSV
- full-video detection overlay
- webcam 16h5 still-image detection reports

Soft-reset video detector contract on `recording_7d7ca24f`, full 2042-frame
video:

| Width | Height | Accepted Detections | Detection Frames | Max Detections/Frame | P50 Goal |
| ---: | ---: | ---: | --- | --- | ---: |
| 1280 | 800 | 3000 baseline | full-video reviewed | no false-positive inflation | < 0.9 ms |

Any detector change that affects candidate selection, quads, decode, corner
ordering, or ROI handling must run against the full video and compare against
the current soft-reset report under `metrics/current/`. A speed win that loses
accepted detections is not a replacement unless the miss/false-positive behavior
is explicitly reviewed and accepted.

Constraints:

- Do not add detector-private CV operations; reusable primitives belong in the
  appropriate CV crate.
- Do not discard detections, cap ROIs, downscale, or skip valid data as a speed
  trick.
- Keep Rayon usage minimal. The current profile uses two worker threads; do not
  increase beyond two threads unless explicitly requested for a one-off test.
- Do not turn the whole detector into one fused operation. Optimized paths must
  be exposed through reusable representations and negotiated op edges.
- Exact modes must prove equivalence against the current baseline by mask bytes,
  component stats, candidate quads, detections, or clearly named comparison
  reports.
- Run x86 first for correctness, then CM5 after local correctness and timing
  look sane.
- Every completed task should produce a report under `metrics/current/`.

Current deep-stage shape for the soft-reset profile on CM5:

| Stage | P50 | Notes |
| --- | ---: | --- |
| mask_prep | ~490 us | current universal profile after the 1280-wide radius-5 offset-9 NEON compact-run dispatch |
| ccl_roi_select | ~268 us | compact-run CCL plus ROI construction/merge/rescue selection in total-only deep timing |
| roi_quads | ~145 us | two-worker local-mask ROI quad tracing/proposal in total-only deep timing |
| decode_post | ~30 us | decode, corner order, final filtering in total-only deep timing |
| detector_total | ~950-970 us | universal 3000 soft-reset profile, total-only p50, full video |

Current universal profile evidence:

| Fixture | Family | Accepted Result | Notes |
| --- | --- | ---: | --- |
| recorded test video, 2042 frames | 36h11 | 3000 baseline | Higher raw counts are unpromoted until visually reviewed for false positives |
| bright webcam still | 16h5 | 32 detections | ids 0-29 plus two expected duplicate tags |
| dim webcam still | 16h5 | 30 detections | ids 0-29 |
| added webcam stills | 16h5 | 30 detections each | ids 0-29 |

Most recent clean soft-reset CM5 gate:

| Case | Video | Stills | P50 | P95 | P99 | Max | Notes |
| --- | ---: | --- | ---: | ---: | ---: | ---: | --- |
| `metrics/current/universal_goal/normal_current_clean_125425` | 3000 | bright 32, others 30 | 938.57 us | 1.78 ms | 115.62 ms | 125.50 ms | current non-PGO reference |
| `metrics/current/universal_goal/soft_reset_offset10_generic_gate_132819` | 3000 | bright 32, others 30 | 941.54 us | 1.65 ms | 115.96 ms | 125.09 ms | latest full soft-reset gate using generic aarch64 codegen |
| `metrics/current/universal_goal/pgo_softreset2_gate_130639` | 3000 | bright 32, others 30 | 929.46 us | 1.75 ms | 68.28 ms | 82.04 ms | retrained PGO helps tail/average, but is not enough for 0.9 ms p50 |

The next speed work should focus on code and data-path reductions, not value
tuning. The remaining gap to the 0.9 ms p50 target is roughly 50 us on the CM5;
the biggest remaining p50 costs are ROI quad tracing/proposal and compact-run
CCL. Keep diagnostics out of timing-sensitive runs unless explicitly enabled.

Latest accepted speed/quality tweak:

- Replaced unconditional run-boundary predecode ROI skipping with post-decode
  run-boundary rescue only when the normal ROI decode returns fewer than two
  detections, or returns exactly two detections with at least twelve normal ROIs.
- Result on CM5 full recorded test video: `3000` accepted detections, typically
  `~950-970 us` p50 across repeated full-video runs. Latest clean normal
  release artifact after redeploy:
  `metrics/current/soft_reset/final_clean_robot.md`, `955.46 us` p50,
  `3000` detections.
  Previous `3001+` raw video counts remain unpromoted because older higher-count
  detector runs may have included false positives.
- Still fixtures remain valid: bright image `32` detections, dim/added images
  `30` detections each with ids `0-29`.
- Accepted low-risk code cuts in this pass:
  - CCL prepared filters now reject by width before computing/checking height
    and area. This preserves output and removes work from the dominant tiny
    component reject path.
  - CCL prepared filters precompute the minimum-width delta and use an exact
    required-`max_x` check before full width/height/area math.
  - CCL prepared filters now also compare bbox deltas directly for min-width
    and min-height before materializing full width/height values. This preserves
    output and moved the CM5 video total-only p50 from `958.52 us` to
    `948.09 us` on the first full-video validation run, with all still fixtures
    still passing.
  - The NEON radius-5 1280-wide compact-run dispatch now includes
    `mask_offset=9`, matching the universal profile instead of falling through
    to the generic offset arm.
  - Hot 64-bit NEON compact-run emitters are forced inline. This is
    behavior-preserving and reduced the latest CM5 video total-only p50 to
    `949.82 us` with `3000` detections.
  - ROI quad two-worker scheduling now uses a midpoint split instead of scanning
    ROI area to choose the split point. This preserves the full universal gates
    and produced video p50 samples of `943.22/961.56/949.78 us` before the
    later ROI dedupe work.
  - ROI dedupe now uses `sort_unstable_by_key` and stops containment scanning
    once the sorted candidate starts beyond the current ROI's right edge. This
    preserves the full universal gates and produced video p50 samples of
    `944.20/946.57/948.15 us`.
  - Latest accepted full-gate artifact:
    `metrics/current/universal_goal/accepted_roi_scheduling_dedupe/robot.md`,
    `3000` detections, `948.44 us` p50, `1.72 ms` p95. Bright still remains
    `32` detections and all other stills remain `30` detections with ids
    `0-29`.
- Rejected variants: no run-boundary rescue (`2972` detections, too low),
  zero-detection-only post rescue (`2983`, too low), fewer-than-two post rescue
  (`2998`, too low), fewer-than-three post rescue (`3001` raw detections but
  not promoted without visual review), CCL parallel bands with two workers
  (`3000` detections but slower p50), ROI serial/thresholded scheduling
  (`3000` detections but slower p50), no tile rescue (`2999` detections), and
  tile rescue using the base mask runs instead of the radius-11 rescue mask
  (`2998` detections). The gap-aware 64-pixel main emitter experiment was also
  rejected: video detections rose to `3028`, but still fixtures regressed badly,
  matching the false-positive concern.
- Rejected latest p50 experiments:
  - NEON bit-weight immediate construction: preserved `3000` detections but
    regressed video p50 to `958.13 us`; keep the `vld1q_u16` constant-load
    form.
  - Total-only CCL no-diagnostics entry point: preserved `3000` detections but
    regressed p50 to `958.72 us`; the extra code shape/branching cost beat the
    saved diagnostic increments.
  - `dp-selective-run-boundary-extrema`: regressed to `2999` detections and
    `949.85 us` p50, so it is not a replacement.
  - Mask split sweep `352/360/368/376/384/392`: no clean win over the default
    `376`; repeated `368`/`376` A/B favored keeping `376`.
  - PGO trained on the recorded test video plus all five still fixtures preserved all
    quality gates, but did not improve p50 (`945.43 us`). It did improve
    average/tail (`3.77 ms` avg, `76.96 ms` max), so PGO may remain useful for
    tail reduction but is not the sub-0.9ms solution.
  - Skipping ROI containment dedupe when `merge_gap=0` preserved all quality
    gates, but regressed video p50 to `954.61 us`; keep the normal dedupe path.
  - Removing component-bbox predecode improved video p50 by roughly `15-20 us`
    in isolation, but dropped the recorded test video below the soft-reset baseline and
    made the bright still collapse to two detections. The bright still depends
    on the current predecode/skip behavior to suppress two large close-tag ROIs
    so tile rescue can run. Widened tile-rescue bands and post-decode bbox
    rescue recovered the still fixtures, but did not produce a clean video
    speed/quality win, so those experiments remain rejected.
  - Component-bbox predecode gating by kept-component count was rejected. Gates
    `2/4/6/8/10` preserved the still fixtures but produced only
    `2978/2978/2983/2992/2995` video detections. Adding a selective post-decode
    component-bbox rescue recovered `3000` only at `rescue_max=2`, but p50 was
    `957.18 us`, not a win over the clean soft-reset baseline.
  - ROI quad backend swaps were rejected on the full universal gates:
    direct `run-boundary-extrema` was fast (`835.83 us` p50) and passed stills,
    but only detected `1713` video tags; direct run-boundary hull detected
    `1742`; `link-runs-external` and `component-external` both failed stills
    badly. `--run-boundary-predecode-skip-rois` preserved still fixtures and
    produced `3001` raw video detections, but p50 regressed to about
    `993-996 us`.
  - Additional two-thread mask band splits were rejected. `3`, `4`, and `5`
    bands all preserved the full quality gates, but p50 was
    `966.22 us`, `967.83 us`, and `956.72 us`, respectively.
  - CCL input-reduction flags were rejected. `--ccl-min-run-width 2/3` lost
    detections/stills, isolated-run pruning preserved quality but regressed to
    `1.29-1.43 ms` p50, row-merge produced suspicious `3006` video detections
    while failing stills, and tile preclip preserved quality but regressed to
    `1.49 ms` p50.
  - Decoder early fixed-threshold-128 exact-hit check preserved all gates but
    regressed/failed to improve p50 (`958.91 us`), so it was reverted.
  - Prepared-component filter max/min flag splitting preserved all gates but
    regressed video p50 to `962.96 us`, so it was reverted.
  - Replacing finalized component `saturating_add(1)` counters with normal
    increments preserved all gates but repeated at `962-967 us` p50, so it was
    reverted.
  - Directly inlining the two-worker ROI midpoint split preserved all gates but
    regressed p50 to `960.56 us`; the helper-shaped midpoint split is kept.
  - Fusing tile-rescue ROI area sum and max-area scans preserved all gates but
    regressed p50 to `951.00 us`, so it was reverted.
  - Manual insertion sort for small ROI dedupe slices preserved all gates but
    regressed p50 to `948.30 us`; keep `sort_unstable_by_key`.
  - NEON gap1 run-emitter post-close all-foreground shortcut preserved all
    gates but regressed p50 to `951.85 us`, so it was reverted.
  - ROI dedupe zero-gap fast containment preserved all gates but regressed p50
    to `951.43 us`, so it was reverted. Keep the accepted
    `sort_unstable_by_key` plus early x-range break form.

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

      Regenerate the current profile overlay video under `metrics/current/`
      after each accepted profile change.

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
    --profile cm5-universal-3000 \
    --total-only \
    --out /var/lib/helios/eidos-opencv-neon/eidos/metrics/<report>.md \
    --detections-csv /var/lib/helios/eidos-opencv-neon/eidos/metrics/<report>.csv'
```
