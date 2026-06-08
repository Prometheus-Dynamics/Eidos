# Weak Rescue Tail Bounding Probe - 2026-06-04

Goal: reduce still p50/p95/max without sacrificing the quality gains from the
diff-ID dedup probe.

## Baseline Diagnostic Under Test

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diff_id_dedup_neon_20260604_codex_v79`
- sha256: `060c41ef8227b0001f7e5ae03dfc44fc68e2348399e35f1838c4450a14d6636c`
- profile: `cm5-universal-3000`
- base extra arg: `--detection-dedup-different-id-center-px 20`
- still manifest: `/var/lib/helios/eidos-opencv-neon/eidos/stills/manifest_audited_bounds_explicit_ids_v2_20260604_codex.csv`

## Deep Timing

Deep gate:

- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v79_diff20_deep_gate_20260604_codex`
- robot detections: `3018`
- still quality: `67 OK / 1 LOW`
- stills: `5.589 avg / 5.447 p50 / 10.457 p95 / 13.965 max ms`

Slow-still stage timing summary:

| Label | Total | Weak rescue | Mask | Proposal | Trace | Decode | Trace area | Max trace ROI | Final detections |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| cap001 | `10.71ms` | `9.19ms` | `1.61ms` | `0.295ms` | `5.88ms` | `0.111ms` | `1013760` | `506880` | 30 |
| cap002 | `10.33ms` | `9.09ms` | `1.56ms` | `0.687ms` | `5.60ms` | `0.098ms` | `921600` | `921600` | 29 |
| cap004 | `8.15ms` | `6.74ms` | `1.52ms` | `0.211ms` | `3.50ms` | `0.092ms` | `744969` | `611280` | 17 |
| cap010 | `10.14ms` | `8.39ms` | `1.67ms` | `0.480ms` | `4.07ms` | `0.106ms` | `662400` | `662400` | 30 |
| cap011 | `10.30ms` | `8.46ms` | `1.64ms` | `0.499ms` | `3.99ms` | `0.110ms` | `800640` | `800640` | 30 |
| cap021 | `15.52ms` | `14.26ms` | `2.92ms` | `0.598ms` | `5.58ms` | `0.117ms` | `921600` | `921600` | 29 |
| j3 | `14.25ms` | `12.70ms` | `3.66ms` | `0.461ms` | `7.33ms` | `0.091ms` | `1351680` | `675840` | 30 |
| j4 | `11.77ms` | `9.71ms` | `1.34ms` | `1.26ms` | `3.92ms` | `0.164ms` | `414471` | `21756` | 30 |

The dominant failure class is latency/pathological work in weak rescue. Decode
is not the bottleneck; the expensive work is contour tracing over very large
weak rescue ROIs.

## Rejected Tail-Bounding Trials

### Top-K Grid-Refine Diagnostic

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_topk_grid_refine_diag_neon_20260604_codex_v85`
- sha256: `84fb10290aaf9d56b88fd3af329acddabbc7cca08c39652567a8c251db3dc8b7`

Diagnostic-only code path:

- `EIDOS_TILE_STRETCH_TOPK_GRID_REFINE_CSV`
- takes emitted cheap top-K local-contrast candidates
- accepts only candidates with a near direct-grid decode, default hamming <= 2
- builds the expected marker grid for that near ID/rotation
- runs bounded `refine_quad_by_grid_score`
- records before/after grid score, exact decode, topology, boundary alignment,
  geometry, and candidate/refined corners

Focused `cap002` probe:

- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v85_topk_grid_refine_cap002_focus_20260604_codex`
- command delta:
  - `--detection-dedup-different-id-center-px 20`
  - `--weak-rescue-roi-only-parallel`
  - `--weak-rescue-trim-frame-rois`
  - top-K env: raw prep, grid 8, stride 64, tile 128, per tile 4,
    NMS 0.65, refine limit 120

Result:

- final detector output still `29` detections, missing ID0
- total time with diagnostics: `66.133ms`
- top-K timing alone: `prep 0.389ms / plane 32.378ms / scan 1.761ms /
  select 0.356ms / emit 0.677ms`
- near-decode rows: `89`
- near-ID0 rows: `6`
- exact decodes after grid refinement: IDs `5`, `15`, and `27` only
- no exact ID0 recovery

Rejected as an endpoint. This confirms that top-K/histogram-style candidate
evidence exists, including hamming-near ID0 boxes, but the current axis-aligned
candidate plus local grid-score refinement does not produce a valid missing
marker. The strongest near-ID0 candidates are broad boxes over already-detected
board regions, not full-marker ID0 corners. This branch still needs a real
marker-border/corner fitter before it can replace expensive dim weak-rescue
trace work.

### Deferred Low-Res Blackhat Diagnostic

Motivation:

- Older low-res blackhat gates recovered `cap002` ID0, but those outputs were
  not production-clean: they had repeated distinct IDs and missed other IDs.
- v79/v79+ROI-parallel-trim is cleaner overall, but misses only cap002 ID0.
- The diagnostic question was whether low-res blackhat can contribute only the
  missing/new ID after the normal v79-style full path, without replacing or
  suppressing the stronger full weak-rescue detections.

Code path:

- diagnostic flag: `--low-res-blackhat-defer-after-rescue`
- low-res blackhat ROIs are collected but not inserted into `component_rois`
- after the normal full weak-rescue path, the deferred ROIs are traced/decoded
- `retain_auxiliary_new_ids_only` keeps only IDs absent from the normal output
- normal postprocess/dedup then runs again

Focused cap002 result, unbounded deferred ROIs:

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_lowres_defer_diag_neon_20260604_codex_v86`
- sha256: `651c48dfe01e3e85690d3dd098790c1694cd5bf1ae5cc3181f96924fe5638437`
- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v86_lowres_defer_cap002_focus_20260604_codex`
- final cap002: `30/30`, IDs `0..29`
- new deferred ID: `0`
- ID0 corners: `301:167|380:169|381:192|297:188`
- deferred work: `29` ROIs, `581756` ROI area, `32` quads
- total: `19.827ms`

Rejected as unbounded endpoint. It proves low-res blackhat has a valid corner
source for the missing top-row marker, but tracing all generated ROIs after the
full detector is far too expensive.

Bounded cap002 sweep:

| Max low-res ROIs | Detections | New ID0 | Total |
| ---: | ---: | --- | ---: |
| 1 | 30 | yes | `11.557ms` |
| 2 | 30 | yes | `11.615ms` |
| 3 | 30 | yes | `11.743ms` |
| 4 | 30 | yes | `14.584ms` |
| 6 | 30 | yes | `12.583ms` |
| 8 | 30 | yes | `14.391ms` |
| 12 | 30 | yes | `13.518ms` |
| 16 | 30 | yes | `16.419ms` |

The first low-res ROI alone is sufficient for cap002:
`252:82:196:256`.

Full audited gate, top-1 deferred low-res:

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_lowres_defer_flag_neon_20260604_codex_v87`
- sha256: `9538b56d87bc9b4af975c1d567045e132fcfac1588a6bc63290ef70080a1a784`
- profile: `cm5-universal-3000`
- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v87_lowres_defer_top1_gate_20260604_codex`
- still manifest:
  `/var/lib/helios/eidos-opencv-neon/eidos/stills/manifest_audited_bounds_explicit_ids_v2_20260604_codex.csv`
- robot detections: `3018`
- still quality: `68 OK / 0 LOW`
- cap002: `30/30`, IDs `0..29`
- combined: `1.493 avg / 1.088 p50 / 3.032 p95 / 9.561 p99 / 14.665 max ms`
- robot: `1.336 avg / 1.076 p50 / 2.024 p95 / 8.045 p99 / 13.206 max ms`
- stills: `6.224 avg / 5.499 p50 / 12.697 p95 / 14.665 max ms`
- slowest stills: `j4 14.665ms`, `j3 14.542ms`,
  `cap001 14.015ms`, `j2 12.697ms`, `cap012 11.674ms`,
  `cap002 11.645ms`, `cap021 11.551ms`

Decision: quality-positive diagnostic, rejected as production. This is the
first audited branch in this pass to make the still suite fully OK, but timing
regresses materially versus v79 ROI-parallel-trim. The useful carry-forward
idea is not "always run low-res blackhat"; it is "use a cheaper gated/top-1
low-res evidence path only when the normal path is missing a plausible
low-contrast/perspective marker, then merge new IDs only." The next production
work should make the low-res proposal cheaper or conditional, and avoid the
robot/still timing regression.

### ROI-only Skip

Command delta:

- `--weak-rescue-roi-only-skip-full-min-detections 12`
- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v79_diff20_roi_only_skip12_gate_20260604_codex`

Result:

- robot detections: `3018`
- still quality: `60 OK / 8 LOW`
- stills: `4.992 avg / 3.797 p50 / 9.874 p95 / 13.663 max ms`

Rejected. It reduces p50 but loses required still detections on `m6`, `m7`,
`m8`, `cap010`, `cap011`, `cap012`, and `cap021`. The bounded ROI-only pass is
not a safe replacement for full trace.

### Budgeted Trace Tiles

Command delta:

- `--weak-rescue-trace-budget-us 4500`
- `--weak-rescue-trace-budget-tile-width 320`
- `--weak-rescue-trace-budget-tile-height 240`
- `--weak-rescue-trace-budget-tile-overlap 64`
- `--weak-rescue-trace-budget-rank-geometry`
- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v79_diff20_tracebudget4500_gate_20260604_codex`

Result:

- robot detections: `3018`
- still quality: `48 OK / 20 LOW`
- stills: `8.690 avg / 6.706 p50 / 17.629 p95 / 24.670 max ms`

Rejected. Global geometry-ranked tiled budget is worse for both quality and
timing. Ranking/tiling overhead is too high, and the budget cuts off required
regions.

### Split Large Trace ROIs

Command delta:

- `--weak-rescue-split-large-trace-rois`
- `--weak-rescue-split-large-trace-roi-min-area 400000`
- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v79_diff20_split_large_trace_gate_20260604_codex`

Result:

- robot detections: `3018`
- still quality: `65 OK / 3 LOW`
- stills: `6.035 avg / 5.448 p50 / 13.086 p95 / 21.857 max ms`

Rejected. It preserves most quality but regresses `c1` and `c8`, leaves
`cap002` low, and worsens the still tail.

### Trim Frame-like ROIs

Command delta:

- `--weak-rescue-trim-frame-rois`
- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v79_diff20_trim_frame_gate_20260604_codex`

Result:

- robot detections: `3018`
- still quality: `67 OK / 1 LOW`
- stills: `5.684 avg / 5.478 p50 / 10.373 p95 / 14.237 max ms`

Rejected as a production improvement. It preserves quality but does not move
the tail materially.

### Density Tile Trace ROIs

Focused probe only:

- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v79_density_tile_focus_20260604_codex`
- tested `160x120`, `192x144`, and `224x168` density tiles with max counts
  `24`, `20`, and `16`

Representative result:

- `cap002`: baseline `29` detections; density tiles collapsed to `5`
- `cap021`: baseline `29`; density tiles produced `13-15`
- `j3`: preserved `30`, but did not improve timing enough

Rejected. Compact-run density windows do not cover the board tags correctly in
the hard tile-sheet stills.

### Luma Tile Patch Local Trace

Focused probe only:

- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v79_luma_patch_focus_20260604_codex`
- tested skip-full thresholds `29`, `24`, and `20`

Result:

- `cap002`: preserved `29`, but increased to roughly `50-55ms`
- `cap021`: preserved `29`, but increased to roughly `25-27ms`
- `j3/j4`: preserved `30`, but increased to roughly `56-68ms`

Rejected. The local trace proposal/trace path is far too expensive as currently
wired.

### ROI-only Parallel

Focused probe:

- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v79_roi_only_parallel_focus_20260604_codex`

The only viable ROI-only acceleration mode was plain
`--weak-rescue-roi-only-parallel`. Shared threshold, integral, and write-once
modes were worse on the focused stills.

Full gate with ROI-only parallel:

- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v79_diff20_roi_only_parallel_gate_20260604_codex`
- command delta: `--weak-rescue-roi-only-parallel`
- robot detections: `3018`
- still quality: `67 OK / 1 LOW`
- stills: `5.447 avg / 5.248 p50 / 10.229 p95 / 14.351 max ms`

Compared with v79 diff20 deep gate, this preserves quality and improves still
avg/p50/p95, but max is not better.

Full gate with ROI-only parallel plus frame trimming:

- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v79_diff20_roi_parallel_trim_gate_20260604_codex`
- command delta: `--weak-rescue-roi-only-parallel --weak-rescue-trim-frame-rois`
- robot detections: `3018`
- still quality: `67 OK / 1 LOW`
- stills: `5.378 avg / 5.133 p50 / 10.361 p95 / 13.206 max ms`
- robot: `1.305 avg / 1.033 p50 / 1.945 p95 / 8.473 p99 / 13.542 max ms`
- combined: `1.437 avg / 1.042 p50 / 2.909 p95 / 9.346 p99 / 13.542 max ms`

This is the best diagnostic from this pass. It is not production-ready because
stills remain far outside the target, but it is a valid carry-forward timing
candidate: quality is preserved and the still avg/p50/max are better than the
plain diff20 diagnostic.

### Skip ROI-only Prepass

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_skip_roi_only_prepass_neon_20260604_codex_v80`
- sha256: `89ca185c317edf21758beba78d92513e71637585c0ed2251ef05f5b38d769511`

Command delta:

- `--detection-dedup-different-id-center-px 20`
- `--weak-rescue-roi-only-parallel`
- `--weak-rescue-trim-frame-rois`
- `--weak-rescue-skip-roi-only-prepass`
- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v80_skip_roi_only_prepass_gate_20260604_codex`

Focused hard-still probe:

| Label | Base | Skip ROI-only prepass |
| --- | ---: | ---: |
| cap002 | `29 / 10.396ms` | `29 / 11.019ms` |
| cap021 | `29 / 10.959ms` | `29 / 8.966ms` |
| j3 | `30 / 12.852ms` | `30 / 12.287ms` |
| j4 | `30 / 10.588ms` | `30 / 11.515ms` |

Full gate result:

- robot detections: `3000`
- still quality: `59 OK / 9 LOW`
- stills: `4.284 avg / 3.357 p50 / 9.422 p95 / 14.777 max ms`
- combined: `1.188 avg / 1.007 p50 / 1.714 p95 / 14.777 max ms`

Rejected. The focused hard stills made the change look quality-neutral, but the
full gate shows the ROI-only prepass carries required detections for fast
`c/cap` stills. Removing it causes multiple cheap stills to collapse to one or
two detections and only reduces timing by throwing away quality.

### Decoded Crop Rescue On Current Diff-ID Baseline

Focused probe:

- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v80_decoded_crop_diff20_focus_20260604_codex`
- base args: `--detection-dedup-different-id-center-px 20 --weak-rescue-roi-only-parallel --weak-rescue-trim-frame-rois`

| Variant | cap002 | cap021 | j3 | j4 |
| --- | ---: | ---: | ---: | ---: |
| base | `29 / 10.455ms` | `29 / 11.201ms` | `30 / 12.933ms` | `30 / 10.627ms` |
| decoded crop | `29 / 15.441ms` | `29 / 14.898ms` | `30 / 17.714ms` | `30 / 23.589ms` |
| decoded crop, 4 rois, pad 32 | `29 / 12.088ms` | `29 / 11.235ms` | `30 / 14.043ms` | `30 / 16.561ms` |

Rejected. After diff-ID dedup recovers `cap002` IDs `3,4,6,7,10`, decoded crop
rescue no longer adds the remaining ID `0`. It only adds latency.

### Pretrace Direct-Grid Decode On Current Diff-ID Baseline

Focused probe:

- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v80_pretrace_direct_grid_diff20_focus_20260604_codex`
- base args: `--detection-dedup-different-id-center-px 20 --weak-rescue-roi-only-parallel --weak-rescue-trim-frame-rois`

| Variant | cap002 | cap021 | j3 | j4 |
| --- | ---: | ---: | ---: | ---: |
| base | `29 / 11.034ms` | `29 / 9.844ms` | `30 / 13.599ms` | `30 / 11.147ms` |
| direct-grid pretrace | `29 / 10.748ms` | `29 / 9.932ms` | `30 / 12.814ms` | `30 / 10.566ms` |
| direct-grid pretrace only | `29 / 10.919ms` | `29 / 10.291ms` | `30 / 12.810ms` | `30 / 11.895ms` |

Rejected as a quality candidate. It does not recover `cap002` ID `0`.

### Directional Quad Raw/Analysis Decode Diagnostic

Diagnostic-only source change:

- Extended `EIDOS_TILE_STRETCH_DIRECTIONAL_QUAD_CSV` with raw/analysis decode
  columns and raw/analysis best-hamming columns.
- Later extended the same CSV with corrected near-ID columns and a gated
  side-offset exact-refine probe behind
  `EIDOS_TILE_STRETCH_DIRECTIONAL_QUAD_NEAR_REFINE`.
- This does not alter the detector unless the diagnostic env var is set.

Binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_directional_rawdecode_diag_neon_20260604_codex_v82`
- sha256: `1eee75334523638d9f48220c34fe9d73af1ea2cb4035b6d2f92660d23b1294d1`
- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_directional_nearid_diag_neon_20260604_codex_v83`
- sha256: `ec33d096b5e6b00d36027e41bc4eaccc71e72d575da163901b4dfd46edc159b5`
- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_directional_nearrefine_diag_neon_20260604_codex_v84`
- sha256: `1c27ad700fc78b1184bf8beae5ec187825ba020d3183d6553676a6c795935aa5`

Focused output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v82_directional_quad_rawdecode_focus_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v83_directional_quad_nearid_focus_20260604_codex`
- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v84_directional_quad_nearrefine_focus_20260604_codex`

Base detector args:

- `--detection-dedup-different-id-center-px 20`
- `--weak-rescue-roi-only-parallel`
- `--weak-rescue-trim-frame-rois`

Diagnostic env:

- `EIDOS_TILE_STRETCH_TOPK_FEATURE_MODE=sampled_topology`
- `EIDOS_TILE_STRETCH_TOPK_PREP=raw`
- `EIDOS_TILE_STRETCH_TOPK_SAMPLE_GRID=8`
- `EIDOS_TILE_STRETCH_TOPK_STRIDE=64`
- `EIDOS_TILE_STRETCH_TOPK_TILE=128`
- `EIDOS_TILE_STRETCH_TOPK_PER_TILE=4`
- `EIDOS_TILE_STRETCH_TOPK_LIMIT=500`
- `EIDOS_TILE_STRETCH_TOPK_NMS_IOU=0.65`
- `EIDOS_TILE_STRETCH_DIRECTIONAL_QUAD_SEED_LIMIT=96`
- `EIDOS_TILE_STRETCH_DIRECTIONAL_QUAD_EMIT_LIMIT=160`
- `EIDOS_TILE_STRETCH_DIRECTIONAL_QUAD_PAIRS_PER_SEED=24`
- `EIDOS_TILE_STRETCH_DIRECTIONAL_QUAD_PAD=16`

Focused result:

| Label | Final detections | TopK cost | Directional rows | Raw exact IDs | Analysis exact IDs | Min raw/analysis hamming | Directional cost |
| --- | ---: | ---: | ---: | --- | --- | ---: | ---: |
| cap002 | 29 | `7.633ms` | 160 | `2` | `2` | `0 / 0` | `12.956 + 19.419 + 4.180 + 5.510ms` |
| cap021 | 29 | `6.525ms` | 160 | - | - | `1 / 1` | `12.350 + 15.161 + 3.903 + 3.845ms` |
| j3 | 30 | `9.214ms` | 160 | - | - | `1 / 1` | `17.224 + 16.583 + 4.093 + 4.046ms` |
| j4 | 30 | `9.285ms` | 160 | - | - | `1 / 1` | `19.015 + 18.451 + 3.883 + 3.833ms` |

Near-ID result:

- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v83_directional_quad_nearid_focus_20260604_codex`
- `cap002`: `111` raw near-decodes at hamming `<=2`, including `12` near-ID0
  candidates.
- `cap021`: `80` raw near-decodes, including `7` near-ID0 candidates.
- `j3`: `103` raw near-decodes, including `5` near-ID0 candidates.
- `j4`: `111` raw near-decodes, including `4` near-ID0 candidates.

This proves hamming-near codewords are plentiful and not discriminative enough
by themselves.

Near-refine result:

- output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/v84_directional_quad_nearrefine_focus_20260604_codex`
- `cap002` only, because the diagnostic is intentionally very expensive:
  `4,701.247ms`
- final detector output remained `29`, missing ID `0`
- side-offset exact-refine produced one exact ID `0`
- row: rank `49`, original near ID `15` at hamming `2`, refined ID `0`,
  offsets `-12:-12:-12:4`
- overlay checked locally at
  `/tmp/eidos_cap002_v84_nearrefine_overlay.png`

Rejected as an endpoint. The exact ID0 side-offset result is a small patch
inside/near a marker, not a full-marker corner fit. It would produce bad pose
corners and therefore fails the correctness requirement. The useful signal is
diagnostic: raw sampled topology can find near-payload evidence, but hamming
correction and side-offset boxes create false exact codewords. The next path
must fit real marker borders/corners, not accept corrected payloads or
axis-aligned boxes.

## Next Implementation Target

The next useful branch should not be another global skip or global trace budget.
The data points to a narrower replacement for full weak-rescue trace in
`TileRoiSheet` / large board-trigger cases:

- keep the diff-ID dedup radius `20` as a quality candidate;
- carry `--weak-rescue-roi-only-parallel --weak-rescue-trim-frame-rois` as the
  current best timing-side diagnostic, not a solution;
- keep final detections as real contour/quad/decode outputs;
- avoid full-frame or near-full-frame trace areas;
- rank or generate bounded ROIs before contour following using cheap compact-run
  evidence, but validate against full still + robot gate immediately.
- for the local histogram/topology branch, stop spending work on more
  axis-aligned or independent x/y edge boxes; the next version needs a
  decode-aligned local corner/ring fitter that can turn near-payload evidence
  into accurate corners before exact decode.

The target is not SIMD mask prep. Mask prep is already below 1ms on these slow
stills. The bottleneck is pathological trace area inside weak rescue.
