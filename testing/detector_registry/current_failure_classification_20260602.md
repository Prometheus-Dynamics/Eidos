# Current Production Failure Classification - 2026-06-02

Purpose: classify the remaining still-suite failures from the accepted
production baseline by first observed failing stage. This file is diagnostic
evidence only; production remains unchanged.

## Production Baseline

- production binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- production sha256:
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- production command/profile:
  `--profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --require-production-comparable`
- production output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_pgo_mask_row_bands4_repeat_20260602_work`
- robot dataset:
  `/var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw`
- still dataset:
  `/var/lib/helios/eidos-opencv-neon/eidos/stills/manifest.csv`

Accepted production metrics:

| Scope | Quality | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| robot | 3017 detections | 1.355 ms | 1.056 ms | 2.142 ms | 8.523 ms | 16.478 ms |
| stills | 56 OK / 8 LOW / 4 HIGH | 5.615 ms | 5.034 ms | 12.654 ms | 15.178 ms | 15.178 ms |
| combined | 2110 frames | 1.493 ms | 1.067 ms | 2.805 ms | 9.889 ms | 16.478 ms |

## Duplicate-Aware Gate Baseline

The count-only still gate hid duplicate-ID failures. The gate now records
`unique_ids` and `duplicate_ids` for each still and marks duplicate still
outputs as quality failures. This does not change the production detector
artifact; it changes the measurement so count-OK / ID-wrong cases are not
accepted.

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- sha256:
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- command/profile:
  `--profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --require-production-comparable`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_pgo_id_quality_20260602_work`

Corrected quality/timing:

| Scope | Quality | Avg | P50 | P95 | P99 | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| robot | 3017 detections | 1.356 ms | 1.059 ms | 2.151 ms | 8.627 ms | 16.529 ms |
| stills | 50 OK / 8 LOW / 4 HIGH / 6 DUPLICATE | 5.750 ms | 5.192 ms | 12.387 ms | 18.452 ms | 18.452 ms |
| combined | 2110 frames | 1.497 ms | 1.071 ms | 2.599 ms | 9.831 ms | 18.452 ms |

## Provenance-Stamped Gate Baseline

The CM5 universal gate now writes report-level provenance and worst video
frames, so a result is invalid if the binary, SHA, profile, datasets, and
worst offenders are not visible in the same report.

- date:
  `2026-06-02T21:07:49Z`
- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- sha256:
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- command/profile:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4`
- robot dataset:
  `/var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw`
- robot dictionary:
  `apriltag36h11`
- still manifest:
  `/var/lib/helios/eidos-opencv-neon/eidos/stills/manifest.csv`
- still dictionary:
  `apriltag16h5`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cm5_gate_provenance_verify3_20260602_work`

Current full-gate standing:

| Scope | Quality | Avg | P50 | P95 | P99 | Max |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| combined | 2110 frames | 1.505 ms | 1.075 ms | 2.771 ms | 10.209 ms | 16.534 ms |
| robot | 3017 detections | 1.364 ms | 1.062 ms | 2.108 ms | 8.789 ms | 16.534 ms |
| stills | 50 OK / 8 LOW / 4 HIGH / 6 DUPLICATE | 5.724 ms | 5.078 ms | 13.264 ms | 15.012 ms | 15.012 ms |

Slowest video frames:

| Frame | Total | Detections |
| ---: | ---: | ---: |
| 1163 | 16.534 ms | 1 |
| 1162 | 15.280 ms | 1 |
| 1159 | 12.641 ms | 2 |
| 1160 | 12.381 ms | 1 |
| 1161 | 12.125 ms | 1 |
| 1774 | 11.370 ms | 1 |

Slowest stills:

| Label | Status | Got / Expected | Total |
| --- | --- | ---: | ---: |
| `j2` | OK | 30 / 30-30 | 15.012 ms |
| `j4` | DUPLICATE | 30 / 30-30 | 14.770 ms |
| `cap010` | LOW | 29 / 30-30 | 13.545 ms |
| `j3` | OK | 30 / 30-30 | 13.264 ms |
| `cap001` | DUPLICATE | 30 / 30-30 | 13.018 ms |
| `cap016` | OK | 14 / 12-14 | 12.098 ms |

Measurement standing:

- The current production artifact still fails the full objective: still quality
  has `18` failures, still P50/P95 are well outside the `1 ms / 1.5 ms`
  target, and robot P50/P95 also exceed the strict timing target.
- `cap010` is the cleanest active LOW target in this report because it is a real
  missing id (`22`) already shown to be recoverable by the diagnostic dark-weak
  path, while the `c3/c4/c6/c7` manifest LOW rows are not reliable tuning
  targets without corrected expectations.
- Any future result should use this provenance-stamped gate shape or an equally
  complete report. Targeted probes remain diagnostic only until this full gate
  is run.

## Gate Concurrency Lock

The CM5 universal gate now takes a remote exclusive lock before running any
detector process:

- lock path:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/.cm5_universal_gate.lock`
- script:
  `testing/cm5_universal_gate.sh`
- behavior:
  a second concurrent gate exits with status `75` and prints the current lock
  holder's date, PID, binary, SHA, profile, extra args, and output directory.

Reason:

- Two full gates accidentally ran in parallel during the stat-gated dark-weak
  repeat comparison. Those outputs showed inflated timings and are explicitly
  invalid:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/accepted_repeat_for_s64_compare_20260602_work`
  and
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/neon_statgate_s64_repeat_20260602_work`.
- The lock prevents this failure mode from silently producing another
  plausible-looking but invalid timing report.

Validation:

- `bash -n testing/cm5_universal_gate.sh`
- synthetic remote lock test:
  the gate exited with status `75`, printed the lock holder, produced no
  benchmark stdout, and the synthetic lock was removed afterward.

Duplicate still failures:

| Case | Expected | Got | Unique | Duplicate IDs | Total |
| --- | ---: | ---: | ---: | --- | ---: |
| `j1` | 32 | 32 | 30 | `1;3` | 9.019 ms |
| `j4` | 30 | 30 | 29 | `4` | 12.387 ms |
| `cap001` | 30 | 30 | 29 | `5` | 13.456 ms |
| `cap002` | 30 | 30 | 24 | `16;21;22;26;27;28` | 10.127 ms |
| `cap003` | 12-14 | 14 | 12 | `12;13` | 3.515 ms |
| `cap004` | 14-18 | 18 | 16 | `16;17` | 9.305 ms |

Measurement conclusion:

- The previous `56 OK / 8 LOW / 4 HIGH` still quality number is no longer
  sufficient as an acceptance metric.
- Current duplicate-aware still quality is
  `50 OK / 8 LOW / 4 HIGH / 6 DUPLICATE`, i.e. `18` still quality failures.
- Next duplicate work should classify the first stage where the duplicate
  candidate beats or survives alongside the correct detection, starting with
  `cap002` because it has the largest unique-count collapse.

## Duplicate Failure Classification: cap002

Target case:

- `cap002`: count `30`, unique IDs `24`, duplicate IDs
  `16;21;22;26;27;28`.

Diagnostic output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/cap002_duplicate_classify_20260602_work`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_luma_defer_union_20260602`
- diagnostic sha256:
  `a99df4d8196de653a0e86e810925afbe97987093676d702dea186ba2437bcb53`
- env:
  `EIDOS_WEAK_RESCUE_DEBUG=1 EIDOS_WEAK_RESCUE_SOURCE_CSV=<out>/cap002_source.csv EIDOS_POSTPROCESS_DEBUG=1`
- command/profile:
  same production args as above

Finding:

- The duplicates are born in the full weak-rescue trace from
  `tile_roi_sheet`, not in a separate production detector.
- `weak_rescue_rois=0:0:1280:720`, with `40` quads and `36` pre-postprocess
  detections.
- Postprocess/dedup does not remove the final duplicate IDs because this is not
  just a near-identical same-quad duplicate problem. Multiple candidate quads
  from the same physical region decode as different IDs, and the current
  spatial dedup can keep the first/incorrect decode while removing a later
  correct decode.
- A global same-ID dedup rule is not a valid general fix for arbitrary scenes
  because two physically distinct tags may share an ID. The failure to fix is
  candidate quality/selection for overlapping physical regions, not simply
  repeated ID text in the final list.

Representative duplicate-source rows from `cap002_source.csv`:

| ID | Candidate A | Candidate B |
| ---: | --- | --- |
| 16 | center `(43.5,69.0)`, side ratio `1.947`, angle err `8.302` | center `(489.0,311.8)`, side ratio `3.013`, angle err `20.007` |
| 21 | center `(74.5,117.8)`, side ratio `1.760`, angle err `11.310` | center `(502.5,372.5)`, side ratio `2.656`, angle err `17.282` |
| 22 | center `(139.8,62.0)`, side ratio `1.467`, angle err `3.670` | center `(674.5,373.0)`, side ratio `2.419`, angle err `32.295` |
| 28 | center `(229.5,54.5)`, side ratio `1.162`, angle err `6.066` | center `(894.3,444.3)`, side ratio `1.928`, angle err `41.730` |

Rejected targeted probes:

| Probe | Output | Result |
| --- | --- | --- |
| `--detection-dedup-quality` | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/dedup_quality_target_probe_20260602_work` | fixes `j4`, but leaves `j1`, `cap001`, `cap002`, `cap003`, `cap004` duplicates unchanged |
| `--detection-dedup-quality --detection-dedup-center-px 80 --detection-dedup-corner-px 160` | same output | destroys real detections; `cap002` drops to `2`, `cap001` to `22` |
| lower full-ROI split thresholds `900k/750k/500k` | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/split_full_roi_duplicate_probe_20260602_work` | duplicate IDs unchanged; only timing shifts |
| `--weak-rescue-disable-tile-proposal` | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/disable_tile_proposal_duplicate_probe_20260602_work` | rejects real detections; `cap002` drops to `13`, `cap010` drops to `28` |
| `--run-boundary-postdecode-rescue-min-rois-after-two-detections 9999` | same output | duplicate IDs unchanged |
| existing weak-rescue quiet contrast filters | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_rescue_quality_filter_probe_20260602_work` | duplicate IDs remain while `c3/c6/c7/c8` lose detections |
| existing weak-rescue geometric stability filters | same output | fixes `j4`, but collapses `j3`, `cap001`, `cap002`, and other controls |
| existing weak-rescue boundary alignment filters | same output | fixes `j4`, but duplicate IDs remain on `j1/cap001/cap002/cap003/cap004` and low controls regress |
| global `--detection-min-grid-score-x100` thresholds `6000..10000` | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/grid_score_duplicate_probe_20260602_work` | thresholds low enough to preserve controls leave `cap002` duplicates; thresholds high enough to remove more duplicates destroy real low-contrast detections |

Spatial-overlap grouping diagnostic:

- script:
  `testing/detector_registry/duplicate_candidate_group_probe.py`
- source output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/duplicate_group_source_20260602_work`
- local pulled source:
  `/tmp/duplicate_group_source_20260602_work`

Finding:

- The `cap002` duplicate IDs are not primarily overlapping duplicate quads of
  the same physical marker. The duplicate IDs are produced by distinct image
  regions that decode to the same ID.
- Therefore an overlap-group winner-take-best filter does not address the main
  `cap002` failure. The failure is false decode acceptance / decode confidence,
  not same-region arbitration.

Current duplicate-class conclusion:

- The old `duplicate/high count` bucket was too broad. The accepted production
  baseline has repeated IDs, but the spatial metric added on 2026-06-02 found
  `0` same-region duplicate rows and `6` repeated-distinct-ID rows.
- Existing dedup, ROI split, source-disabling, weak-rescue evidence filters,
  spatial grouping, blunt grid-score thresholds, boundary filters, and border
  filtering are not sufficient production fixes.
- Repeated distinct IDs must stay visible in reports, but they are not by
  themselves a detector defect for arbitrary-tag scenes. The detector-facing
  duplicate target is now specifically same-region duplicate quads, bad
  corners, partial/clipped tags, or source-local false decodes with evidence
  independent of filename, board layout, expected count, or a same-ID-only rule.

Spatial duplicate metric, 2026-06-02:

- manager output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/detector_manager_spatial_dup_20260602`
- artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- artifact sha256:
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- profile:
  `cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4`
- stills: `68`
- status using current manifest labels: `56 OK / 8 LOW / 4 HIGH`
- repeated-ID rows: `6`
- same-region duplicate rows: `0`
- repeated-distinct-ID rows: `6`
- still timing avg/p50/p95/max:
  `5.487 / 5.113 / 12.458 / 15.106 ms`

Repeated-ID rows under the spatial metric:

| Image | Repeated IDs | Same-region duplicate IDs | Repeated-distinct IDs |
| --- | --- | --- | --- |
| `j1` | `1;3` | none | `1;3` |
| `j4` | `4` | none | `4` |
| `cap001` | `5` | none | `5` |
| `cap002` | `16;21;22;26;27;28` | none | `16;21;22;26;27;28` |
| `cap003` | `12;13` | none | `12;13` |
| `cap004` | `16;17` | none | `16;17` |

CM5 gate spatial duplicate update, 2026-06-03:

- Gate script:
  `testing/cm5_universal_gate.sh`
- Accepted-binary verifier output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/accepted_spatial_duplicate_gate_fixed_20260603_work`
- Artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- Artifact sha256:
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- Command/profile:
  `testing/cm5_universal_gate.sh --bin /var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531 --out-dir /var/lib/helios/eidos-opencv-neon/eidos/metrics/accepted_spatial_duplicate_gate_fixed_20260603_work --rayon-threads 2 --profile cm5-universal-3000 --no-fail`
- Robot detections:
  `3017`
- Combined avg/p50/p95/p99/max:
  `1.538 / 1.103 / 2.905 / 10.459 / 18.247 ms`
- Robot avg/p50/p95/p99/max:
  `1.387 / 1.090 / 2.153 / 9.066 / 16.784 ms`
- Stills avg/p50/p95/p99/max:
  `6.056 / 5.495 / 13.253 / 18.247 / 18.247 ms`
- Still quality:
  `52 OK / 8 LOW / 4 HIGH / 0 DUPLICATE / 4 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`

The gate now records `duplicate_ids`, `same_region_duplicate_ids`, and
`repeated_distinct_ids` separately. Only same-region duplicate IDs can produce
`DUPLICATE`. Repeated-distinct IDs remain visible in the report, and exact-board
rows can still fail as `LOW_UNIQUE` when repeated IDs imply missing unique IDs.

Repeated-distinct rows in this verifier:

| Image | Repeated-distinct IDs | Status |
| --- | --- | --- |
| `j1` | `1;3` | `LOW_UNIQUE` |
| `j4` | `4` | `LOW_UNIQUE` |
| `cap001` | `5` | `LOW_UNIQUE` |
| `cap002` | `16;21;22;26;27;28` | `LOW_UNIQUE` |
| `cap003` | `12;13` | `OK` |
| `cap004` | `16;17` | `OK` |

Conclusion:

- The verifier now matches the duplicate-class evidence: a repeated ID from a
  distinct visible region is not automatically a detector duplicate defect.
- `j1`, `j4`, `cap001`, and `cap002` still fail because their current manifest
  expectations imply missing unique IDs, not because the repeated IDs are
  same-region duplicates.
- Explicit ninth-column ID annotations remain the right mechanism for a known
  board/map test that must reject repeated-distinct IDs or unexpected side tags.

Standing benchmark-label issue:

- The current CM5 still manifest still marks `c3`, `c4`, `c6`, and `c7` with
  expected range `30..30`.
- Current production detections are `c3=19`, `c4=19`, `c6=18`, and `c7=19`.
- User review says `c3` is not low, and `19` seems right for `c4/c6/c7`.
  Until the manifest is corrected or annotated, those rows should not drive
  detector tuning as recall failures.

Visual reclassification note, 2026-06-02:

- Review overlays:
  `testing/detector_registry/duplicate_offender_overlays_20260602/`
- Contact sheet:
  `testing/detector_registry/duplicate_offender_overlays_20260602/duplicate_offenders_contact_sheet.png`

The duplicate/high-count class is not one uniform detector failure:

| Image | Visual duplicate source | Current interpretation |
| --- | --- | --- |
| `j1` | two red detections are small real tags on the right side of the scene, while the main board is otherwise detected | scene contains extra/distractor real tags; not same-region duplicate |
| `j4` | one duplicate `4` is a normal board tag; the other is a real-looking central tag/quad on the board area | likely mixed: bad ID/corner decode or repeated physical tag, needs per-quad review |
| `cap001` | duplicate `5` appears once on the main board and once on an upper/left tag region | scene contains extra/distractor real tag or partial side tag |
| `cap002` | duplicate IDs are real-looking detections on a second tag sheet at the left edge plus main-board detections | scene contains extra/distractor real tags; broad duplicate-ID failure is not a clean detector bug |
| `cap003` | duplicate `12`/`13` are on visible side/background tags at right/bottom while the main board is also detected | scene contains extra/distractor real tags or partial edge tags |
| `cap004` | duplicate `16`/`17` are visible tags on a right-side/background sheet while the main board is also detected | scene contains extra/distractor real tags or partial edge tags |

Implication:

- Treating every repeated ID in these stills as a detector failure conflicts
  with the stated production goal of detecting arbitrary tags in real scenes.
- Same-ID duplicates are only unambiguously bad when they are the same physical
  marker/region, have bad corners, violate an annotated ignore region, or poison
  a downstream known-map use case.
- A production detector cannot generally know that a visible side sheet should
  be ignored without scene semantics, an ignore mask, or a benchmark annotation.
- Do not add filters whose only purpose is to hide extra visible tags in these
  board photos. Candidate work should instead target bad corners, partial/clipped
  tags, same-region duplicate quads, or annotated distractor regions.

## Classification Diagnostic

- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_luma_defer_union_20260602`
- diagnostic sha256:
  `a99df4d8196de653a0e86e810925afbe97987093676d702dea186ba2437bcb53`
- diagnostic output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/failure_classify_prod_diag_20260602_work`
- diagnostic command/profile:
  same production args as above, with `EIDOS_WEAK_RESCUE_DEBUG=1` and
  `EIDOS_WEAK_RESCUE_SOURCE_CSV=<case>_source.csv`

The diagnostic binary is not the production artifact. It is used here only
because it can emit weak-rescue source rows and stage debug while running the
same production detector args.

## Failure Classes

| Case | Manifest status | Final IDs / issue | First observed failing stage | Evidence |
| --- | --- | --- | --- | --- |
| `cap010` | LOW 29 vs 30 | missing id `22` | no quad/candidate from weak-rescue trace | weak-rescue ROI `384:0:896:720` covers the area; source rows contain ids `0..21,23..29`, never `22`; injected quad decodes id22 |
| `c3` | LOW 19 vs 30 | missing `0,19,20,22..29` | no quad/candidate from weak-rescue trace | full-frame rescue ROI; source rows match final IDs and contain none of the missing IDs |
| `c4` | LOW 19 vs 30 | missing mostly lower/right IDs; id `23` decoded then removed | mixed: no source rows for many IDs; edge/bad-corner filter removes id `23` | postprocess removes id23 at edge filter; id23 row has side ratio `1.585`, max angle error `14.832` |
| `c6` | LOW 18 vs 30 | missing `4,19..29` | no quad/candidate from weak-rescue trace for missing IDs | source rows match final IDs; no source rows for missing IDs |
| `c7` | LOW 19 vs 30 | missing `19..29` | no quad/candidate from weak-rescue trace | source rows match final IDs; no source rows for missing IDs |
| `c8` | LOW 18 vs 30 | missing `0,7,19,20,22..29` | no quad/candidate from weak-rescue trace | full-frame rescue ROI; source rows match final IDs only |
| `cap020` | LOW 12 vs 14 | id `11` decoded then removed | edge-clipped/bad-corner filter | id11 source row hamming `0`, corners include `x=1279`; postprocess drops it at `filter_edge_clipped_detections` |
| `cap022` | LOW 18 vs 19 | id `24` decoded then removed | edge-clipped/bad-corner filter | id24 source row hamming `0`, corners include `x=1279`; postprocess drops it at `filter_edge_clipped_detections` |
| `c1` | HIGH 20 vs 13-14 | extra manifest-visible IDs | manifest/visibility expectation or over-recovery, not duplicate-driven | final IDs are unique; all final IDs come from source rows |
| `c2` | HIGH 17 vs 9 | id `21` decoded then removed, still high | manifest/visibility expectation plus edge/bad-corner filtering | final IDs unique; id21 removed at edge filter with max angle error `22.676` |
| `cap014` | HIGH 16 vs 10-14 | extra IDs `12,13,14,17..29` | manifest/visibility expectation or over-recovery, not duplicate-driven | final IDs unique; all final IDs come from weak-rescue source rows |
| `cap015` | HIGH 16 vs 10-14 | extra IDs `12,13,14,17..29` | manifest/visibility expectation or over-recovery, not duplicate-driven | final IDs unique; all final IDs come from weak-rescue source rows |

## Current Conclusions

- `cap010` remains the cleanest active no-quad failure class: image evidence
  exists, decode/final filters can accept id22, but production weak-rescue trace
  never generates the quad.
- `cap020` and `cap022` are not safe wins. The missing IDs are decoded but
  rejected by the edge-clipped filter because corners hit the frame boundary.
  Relaxing this was already tested and rejected because it violates the
  accurate-corners requirement.
- The `c*` LOW cases mostly share the same no-source-row pattern, but several
  have visibility/manifest ambiguity. They should not drive tuning until corner
  review confirms the expected IDs are truly visible full markers.
- The HIGH cases are not duplicate problems in this diagnostic pass. They are
  unique decoded IDs and should be treated as manifest/visibility ambiguity or
  over-recovery, not as dedup failures.

## Strict ID-Set Gate Update - 2026-06-03

Gate script change:

- `testing/cm5_universal_gate.sh` now reports derived
  `derived_expected_ids`, `derived_missing_ids`, and
  `derived_unexpected_ids` for exact high-count rows
  (`expected_min == expected_max && expected_max >= 20`).
- These columns are diagnostic hints only. They do not create a gate-failing
  status because the manifest does not contain explicit expected ID sets.
- The gate also supports an optional ninth manifest column,
  `explicit_expected_ids`. When present, missing or unexpected explicit IDs can
  create the gate-failing `ID_MISMATCH` status.
- This is a measurement/reporting change only. It does not change detector
  behavior or the active production binary.

Accepted production rerun:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- SHA:
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- corrected output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/accepted_strict_id_report_corrected_20260603_work`
- superseded over-strict output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/accepted_strict_id_gate_20260603_work`
- command/profile:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531 --profile cm5-universal-3000`

Current-manifest compatibility output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/accepted_optional_id_gate_compat_20260603_work`
- result:
  `50 OK / 8 LOW / 4 HIGH / 6 DUPLICATE / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`

Focused explicit-ID proof:

- temporary annotated manifest base:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/explicit_id_probe_base_20260603`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/explicit_id_probe_base_20260603/metrics/cap008_explicit_id_gate_fixed_20260603_work`
- annotation:
  `cap008` explicit expected IDs `0..19`
- result:
  `cap008` fails as `ID_MISMATCH`, with explicit missing
  `0;5;10;15` and explicit unexpected `21;22;23;24`.

Corrected quality summary:

- robot detections: `3017`
- still quality:
  `50 OK / 8 LOW / 4 HIGH / 6 DUPLICATE / 0 LOW_UNIQUE / 0 OTHER`
- timing:
  combined `1.558 / 1.113 / 2.903 / 10.589 / 20.136 ms`;
  robot `1.407 / 1.094 / 2.163 / 9.337 / 17.142 ms`;
  stills `6.085 / 5.362 / 13.442 / 20.136 / 20.136 ms`.

Superseded strict-ID claim:

| Case | Count status | Derived missing | Derived unexpected | Correct interpretation |
| --- | --- | --- | --- | --- |
| `cap008` | `OK` | `0;5;10;15` | `21;22;23;24` | The detector returned a shifted visible `4x5` ID set. The manifest only says `20` expected tags, so failing this as `ID_MISMATCH` would be board-layout inference. |

Implication:

- Count/unique checks are still not enough to prove semantic correctness, but
  the current manifest is also not strong enough to enforce exact ID sets.
- Candidate reports should carry derived missing/unexpected hints for review,
  while actual gate-failing ID-set checks require explicit annotations.
- The verifier is now ready for explicit ID-set annotations without changing
  detector commands or adding a second detector path.
- The accepted production baseline remains unchanged and the corrected quality
  classification returns to `50 OK / 8 LOW / 4 HIGH / 6 DUP`.

## Next Work Candidate

Focus on the no-quad/candidate-generation class, with `cap010` as the primary
case and `c3/c6/c7/c8` as secondary checks. A viable idea must create a real
quad for dark/low-contrast evidence without:

- using board layout or neighbors,
- appending broad luma ROIs to the active path,
- accepting frame-edge bad corners,
- or increasing robot/still p95 tail.

## Existing Quad-Source Knob Sweep

Output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/noquad_existing_knob_sweep_20260602_work`

Diagnostic binary:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_luma_defer_union_20260602`
- sha256:
  `a99df4d8196de653a0e86e810925afbe97987093676d702dea186ba2437bcb53`

Base command/profile:

- same production args as the accepted baseline

Target cases:

- primary: `cap010`
- secondary no-quad checks: `c3`, `c6`, `c7`, `c8`

Modes tested:

- `--weak-rescue-quad-proposal-mode dp-fallback-run-boundary-extrema`
- `--weak-rescue-quad-proposal-mode dp-plus-run-boundary-extrema`
- `--weak-rescue-quad-proposal-mode dp-plus-run-boundary-hull-dp`
- `--weak-rescue-quad-proposal-mode min-area-rect`
- `--weak-rescue-quad-proposal-mode side-line-fit`
- `--weak-rescue-hole-quads`
- `--weak-rescue-hole-quads --weak-rescue-hole-project-multi`
- `--weak-rescue-hole-extrema-quads`
- `--weak-rescue-inverse-contour-quads`
- `--weak-rescue-component-boundary-quads --weak-rescue-component-boundary-merge-detections`
- `--weak-rescue-component-perimeter-quads`
- `--weak-rescue-component-pca-quads`
- `--weak-rescue-component-project-quads`

Result:

- No mode recovered `cap010` id `22`.
- `--weak-rescue-hole-quads --weak-rescue-hole-project-multi` produced
  `cap010` count `30`, but this was not a valid recovery: ids contained a
  duplicate `8` and still missed `22`.
- Best secondary movement was `c3` from `19` to `20` with
  `--weak-rescue-component-perimeter-quads`, still LOW and still missing id22.
- `min-area-rect` and `side-line-fit` regressed secondary cases badly.

Verdict:

- Reject. Existing weak-rescue quad-source knobs do not solve the classified
  no-quad failure. Count-only movement without the missing ID is invalid.

## Downsampled Dark-ROI Selector Probe

Purpose: test a pixel-only dark local-contrast ROI selector before wiring any
new source into the Rust detector. The selector uses no board layout,
neighbors, filenames, or expected IDs. It downsamples the grayscale image,
computes a blackhat-like local-dark response, thresholds connected components,
expands them to full-resolution ROIs, and sends those ROIs to the existing
diagnostic blackhat quad/decode path.

Local selector settings:

- scale: `4`
- blackhat kernel: `7x7` on the downsampled image
- threshold: `4`
- max ROIs: `12`
- pad: `16 px`

Detector diagnostic:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_luma_defer_union_20260602`
- sha256:
  `a99df4d8196de653a0e86e810925afbe97987093676d702dea186ba2437bcb53`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/dark_roi_selector_blackhat_probe_20260602_work`
- detector env:
  `EIDOS_DEBUG_BLACKHAT_QUADS=1 EIDOS_DEBUG_BLACKHAT_RADIUS=15 EIDOS_DEBUG_BLACKHAT_THRESHOLD=20 EIDOS_DEBUG_BLACKHAT_ROIS=<selector-rois>`

Targeted results:

| Case | Selector ROIs | Selector area | Total | Count | Effect |
| --- | ---: | ---: | ---: | ---: | --- |
| `cap010` | 12 | 139072 | 18.586 ms | 30 | recovered id22 |
| `c3` | 12 | 284528 | 29.056 ms | 19 | no recovery |
| `c6` | 12 | 272576 | 24.108 ms | 18 | no recovery |
| `c7` | 12 | 343600 | 28.120 ms | 19 | no recovery |
| `c8` | 12 | 307776 | 32.501 ms | 18 | no recovery |
| `j3` | 12 | 306288 | 32.952 ms | 30 | preserved count, large cost |
| `cap001` | 12 | 260192 | 31.111 ms | 31 | regressed HIGH via duplicate id25 |
| `n12` | 12 | 188304 | 12.200 ms | 9 | preserved count, large cost |

Important details:

- `cap010` recovered id22 through real blackhat ROI contour extraction and
  decode. The blackhat diagnostic decoded ids
  `28;12;18;27;17;19;9;4;2;22;14`.
- The ROI containing the missing id22 was not high ranked by response; the
  selector needed broad `max_rois=12` output to include it.
- The selector is too noisy on normal/hard stills and creates unacceptable
  latency. It also caused `cap001` to become HIGH with a duplicate id.

Verdict:

- Reject as a production candidate.
- Evidence value: confirms a pixel-only dark local-contrast selector can include
  the missing `cap010` region and blackhat can recover id22 from it.
- Blocking issue: the selector is not selective enough. Any viable successor
  must produce far fewer ROIs/area and must rank the missing dark tag without
  flooding the decoder.

## Solved-Region Suppressed Dark-ROI Selector Probe

Purpose: test whether the dark local-contrast selector can become selective
enough if it avoids reprocessing regions already covered by accepted detections.
This is still diagnostic only. It uses no board layout, filenames, expected IDs,
or neighbor prediction. The suppression input is the current detector output
polygons, used only to avoid doing auxiliary work in already solved regions.

Probe script:

- `testing/detector_registry/dark_roi_selector_probe.py`

Selector settings:

- scale: `4`
- blackhat kernel: `7x7` on the downsampled image
- threshold: `4`
- pad: `16 px`
- solved-region suppression: enabled with `12 px` dilation and `0.35`
  component-overlap threshold
- area-capped variants additionally reject expanded ROIs above `50,000 px`

Detector diagnostics:

- original diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_luma_defer_union_20260602`
- original diagnostic sha256:
  `a99df4d8196de653a0e86e810925afbe97987093676d702dea186ba2437bcb53`
- new-ID guard diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_blackhat_newids_20260602`
- new-ID guard diagnostic sha256:
  `1d5c08be303a4cf76c18ef00e818b8b7ca5eb5cab8405afd7e01add7b6200640`
- uncapped output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/dark_roi_selector_suppress_probe_20260602_work`
- area-capped output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/dark_roi_selector_suppress_area_probe_20260602_work`
- new-ID guard output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/dark_roi_selector_newids_probe_20260602_work`

Best targeted area-capped results with `mean1_max50k`:

| Case | ROIs | ROI area | Total | Count / IDs |
| --- | ---: | ---: | ---: | --- |
| `cap010` | 1 | 12096 | 12.260 ms | 30, recovered id22 |
| `c3` | 1 | 2240 | 14.547 ms | 19, no recovery |
| `c6` | 1 | 15312 | 11.567 ms | 18, no recovery |
| `c7` | 1 | 8064 | 15.687 ms | 19, no recovery |
| `c8` | 1 | 6960 | 13.333 ms | 18, no recovery |
| `j3` | 1 | 22192 | 17.424 ms | 30, preserved |
| `n12` | 1 | 7168 | 3.086 ms | 9, preserved |
| `cap001` | 1 | 3536 | 16.684 ms | 30, but ids are duplicate id5 / missing id28 |

With `EIDOS_DEBUG_BLACKHAT_NEW_IDS_ONLY=1`, `mean1_max50k` remained similar:

| Case | ROIs | ROI area | Total | Count / IDs |
| --- | ---: | ---: | ---: | --- |
| `cap010` | 1 | 12096 | 13.914 ms | 30, recovered id22 |
| `c3` | 1 | 2240 | 14.668 ms | 19, no recovery |
| `c6` | 1 | 15312 | 11.603 ms | 18, no recovery |
| `c7` | 1 | 8064 | 11.083 ms | 19, no recovery |
| `c8` | 1 | 6960 | 13.883 ms | 18, no recovery |
| `j3` | 1 | 22192 | 18.545 ms | 30, preserved |
| `n12` | 1 | 7168 | 3.082 ms | 9, preserved |
| `cap001` | 1 | 3536 | 16.765 ms | 30, duplicate id5 / missing id28 remains |

Important details:

- Solved-region suppression moved the `cap010` missing-id ROI from rank `11`
  in the broad selector to rank `1` in the `mean1_max50k` selector.
- The `cap010` recovery uses one small ROI: `700:372:112:108`.
- The detector timing above does not include the selector cost because ROIs
  were precomputed by the Python probe and injected through
  `EIDOS_DEBUG_BLACKHAT_ROIS`. These are optimistic targeted timings, not full
  production timing.
- `cap001` is already duplicate id5 / missing id28 in the accepted gate output,
  despite being count-OK. This is a separate ID-quality gap in the current
  still metric, not a regression caused by `mean1_max50k`.

Verdict:

- Do not promote. The idea is useful but incomplete.
- Evidence value: a pixel-only, solved-region-suppressed dark selector can
  recover `cap010` with a single small ROI instead of twelve broad ROIs.
- Blocking issues before this can become a production candidate:
  selector cost must be implemented/measured inside the Rust detector; full
  still/video gate must validate IDs, not only counts; and the existing
  `cap001` duplicate-id/missing-id quality problem needs classification.

## 2026-06-02 Additional Rejected Improvement Probes

Production baseline remains unchanged.

Diagnostic artifact:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_decode_stability_20260602`
- SHA `d43d379d44182c74e2cf3fe60a35ecc011b6473bd8671d6d53e133c6df117ce4`

Decode threshold-stability probe:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/decode_stability_target_probe_20260602_work`
- source metrics:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/decode_stability_source_probe_20260602_work`
- tested default stability, exact-threshold span, min-gap, span+gap, and
  minimum reported-exact-hit thresholds.
- result:
  the weak setting only changed `cap001` by making it LOW and left `cap002`
  duplicates; stricter settings destroyed real detections. The source CSV
  shows some wrong `cap002` duplicate candidates have `hamming=0`, high
  grid/quiet evidence, `geo=3`, and stable exact threshold hits.

Classification update:

- The duplicate/high-count class is not cleanly separable by current local
  decode-stability metrics.
- Long horizontal `geo=0` false quads can be filtered, but doing only that
  leaves missing real IDs unrecovered, so it is not a quality fix.
- Continue treating `cap002` as a candidate-generation/recovery problem, not
  a simple confidence-threshold problem.

Fixed-dark tile evidence probe:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/fixed_dark_tile_target_probe_20260602_work`
- tested `--fixed-dark-roi-tile-evidence` with ROI area caps `1%`, `2%`,
  `5%`, and `2%` plus `--fixed-dark-roi-bbox-quads`.
- result:
  no variant recovered `cap010` id `22`; duplicate offenders were unchanged;
  targeted still timing worsened by several milliseconds.

Classification update:

- Existing fixed-dark tile evidence is not the right cheap selector for the
  dark missing-quad class.
- The only still-standing quality-positive evidence is tightly scoped blackhat
  on a correctly selected small ROI. The remaining problem is deriving that
  ROI cheaply from general frame evidence and proving it on the full video plus
  still gate.

## 2026-06-02 Rust Solved-Dark ROI Selector Classification

Production baseline remains unchanged.

Diagnostic artifact:

- `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_solved_dark_roi_20260602`
- SHA `c1be38b7f70e3b885da082111ff167d06b00cb0322f442a9ef46bf763b0b24d6`

Outputs:

- targeted:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/solved_dark_roi_blackhat_target_probe_20260602_work`
- scale sweep:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/solved_dark_roi_scale_sweep_20260602_work`
- formatted-binary scale confirmation:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/solved_dark_roi_scale_sweep_fmt_20260602_work`
- sliding-extrema selector confirmation:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/solved_dark_roi_scale_sweep_sliding_20260602_work`

Result:

- Rust selector with defaults reproduces the Python `cap010` recovery:
  ROI `700:372:112:108`, blackhat ids `22`, final ids `0..29`.
- Cost is unacceptable: `cap010` total `28.306 ms`, selector alone
  `12.228 ms`; targeted p50 `24.864 ms`.
- `cap002` duplicate IDs remain unchanged with top1 and regress to `HIGH 31`
  with top2.
- Coarser `scale8/kernel5` still recovers `cap010` using ROI
  `704:376:104:104`. After replacing the selector's naive rectangular close
  with separable sliding extrema, `cap010` total was `14.860 ms` with selector
  `2.354 ms`; target-sweep average selector cost was `2.445 ms` and p50 total
  was `15.125 ms`. Total timing is still far outside budget.

Classification update:

- The dark missing-quad class has a reproducible, general pixel signal.
- The current implementation is not production-shaped.
- Keep `scale8/kernel5` solved-dark ROI selection as an optimization lead only:
  it may be useful if the selector and ROI-local morphology/quad pass can be
  made much cheaper and if duplicate/high-count regressions are controlled.
- The first optimization step helped but did not change the classification:
  this is still a diagnostic quality signal, not a production candidate.

Additional 2026-06-02 sweeps:

- blackhat radius/threshold output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/solved_dark_roi_blackhat_radius_sweep_20260602_work`
- ROI area-cap output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/solved_dark_roi_area_cap_sweep_20260602_work`

Findings:

- With selector `scale8/kernel5`, smaller blackhat radii `5/7/9` do not recover
  `cap010` id `22`.
- The smallest tested recovery setting is `radius11/threshold18`; `cap010`
  recovers id `22`, while duplicate offenders stay duplicate.
- Capping selected ROI area down to `11000` keeps the `cap010` recovery because
  the recovered ROI is `704:376:104:104` (`10816 px`), and reduces average
  auxiliary ROI area, but target p50 is still about `16 ms`.

Classification update:

- The dark missing-quad recovery requires a nontrivial ROI-local morphology
  radius in this blackhat formulation.

Cheap selector update, 2026-06-02:

- `testing/detector_registry/dark_tile_ring_selector_probe.py` tested a coarse
  tile/ring dark selector with solved-region suppression.
- Valid dimension-matched rows were `cap010`, `cap001`, `cap002`, and
  `cap016`. The local `c*` rows were discarded because local fixtures are
  `640x480` while the pulled CM5 production detection CSVs are `1280x720`.
- Best tested setting:
  tile `8`, inner `9`, ring `3`, threshold `2`, top `3` merged ROIs.
- `cap010` selected ROIs:
  `732:580:96:96;1092:620:96:96;708:380:96:96`.
- The target-overlapping ROI ranked `36` by raw score but survived overlap
  merging into the top `3`; top `1` was not sufficient.
- Injecting those ROIs into the diagnostic blackhat path with
  `radius11/threshold18` recovered `cap010` id `22` through real quad/decode:
  `29 -> 30` detections.
- On `cap001`, `cap002`, and `cap016`, counts were unchanged; the existing
  repeated-ID rows on `cap001` and `cap002` also remained unchanged.
- Timing on the diagnostic binary:
  - `cap010`: base `12.274 ms`, injected `13.547 ms`
  - `cap001`: base `16.057 ms`, injected `17.866 ms`
  - `cap002`: base `13.312 ms`, injected `15.904 ms`
  - `cap016`: base `11.490 ms`, injected `12.912 ms`

Dark-class conclusion after this update:

- The selector side can be made much smaller than the earlier solved-dark
  morphology selector, but not top-1 reliable.
- The remaining blocker is the ROI-local auxiliary path cost. Even with only
  three `96x96` ROIs, injected timing adds about `1.3..2.6 ms`, excluding
  selector cost.
- Do not promote. The next dark-class experiment should target a cheaper
  ROI-local contour/corner source or a strong image-derived early gate for when
  this auxiliary pass is worth running.

ROI-local timing update, 2026-06-02:

- Timing diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_blackhat_timing_20260602`
- SHA:
  `8d806b10bfbb92f1e8731491a00a598761ced5e00b15d170801a44404cb67dd2`
- No-full-clear diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_blackhat_roi_noclear_20260602`
- SHA:
  `d95dde9d70515febbcebefe1b4c611539309de91117f6d231294263df2ede2ab`
- Outputs:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/dark_tile_ring_roi_timing_20260602_work`
  and
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/dark_tile_ring_roi_noclear_20260602_work`

Breakdown on three `96x96` ROIs:

| Label | Materialize before | Materialize no-clear | Quad find no-clear | Decode no-clear | Effect |
| --- | ---: | ---: | ---: | ---: | --- |
| `cap010` | `1.436 ms` | `1.338 ms` | `0.120 ms` | `0.004 ms` | recovered id `22` |
| `cap001` | `1.654 ms` | `1.494 ms` | `0.110 ms` | `0.003 ms` | unchanged |
| `cap002` | `1.554 ms` | `1.339 ms` | `0.139 ms` | `0.000 ms` | unchanged |
| `cap016` | `1.660 ms` | `1.352 ms` | `0.134 ms` | `0.003 ms` | unchanged |

Updated dark-class conclusion:

- ROI quad extraction and decode are cheap once a blackhat mask exists.
- The blocker is ROI blackhat materialization itself. The obvious full-frame
  clear cleanup saves only `0.1..0.2 ms`; most cost remains in the four
  sliding-extrema passes over ROI crops.
- A viable production path should not be "current blackhat, just gated better."
  It needs fewer/smaller morphology passes or a different ROI-local corner
  source that still produces accurate quads.

Rejected local-mean replacement, 2026-06-02:

- Diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_local_dark_roi_20260602`
- SHA:
  `971ed496d826ad1b34d8e316aab3e10163c69ee1c6bc38fa2c275b0bc98b950b`
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/local_dark_roi_sweep_20260602_work`
- Tested ROI-local local-mean dark masks on the same three `96x96` `cap010`
  ROIs that recover id `22` under blackhat.
- `radius11/15/21/25/31` with `delta5`, plus `radius25/delta8`, all produced
  `0` auxiliary detections on `cap010`.
- Materialization was `4.2..5.2 ms`, slower than blackhat, because the current
  diagnostic builds a full-frame integral before writing selected ROIs.

Conclusion:

- Local-mean dark contrast is rejected in this form because it does not recover
  the missing quad.
- The active dark-class lead remains a blackhat-equivalent signal, but it needs
  cheaper ROI-local materialization or a different corner source.

Single-ROI update, 2026-06-02:

- Edge-weighted tile/ring ranking was tested with:
  `rank = ring_contrast * distance_from_image_edge`.
- On valid dimension-matched `cap*` diagnostic rows, this ranking selected the
  `cap010` target ROI as top `1`:
  `708:380:96:96`.
- Injecting that single ROI through ROI-local blackhat recovered id `22`.
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/dark_edge_rank_top1_blackhat_20260602_work`
- Binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_blackhat_roi_noclear_20260602`
- SHA:
  `d95dde9d70515febbcebefe1b4c611539309de91117f6d231294263df2ede2ab`

Top-1 blackhat timings:

| Label | Materialize | Quad Find | Decode | Aux Detections | Effect |
| --- | ---: | ---: | ---: | ---: | --- |
| `cap010` | `0.460 ms` | `0.045 ms` | `0.002 ms` | `1` | recovered id `22` |
| `cap001` | `0.512 ms` | `0.076 ms` | `0.000 ms` | `0` | unchanged |
| `cap002` | `0.438 ms` | `0.041 ms` | `0.000 ms` | `0` | unchanged |
| `cap016` | `0.493 ms` | `0.070 ms` | `0.000 ms` | `0` | unchanged |

Updated conclusion:

- One correctly ranked small ROI makes the auxiliary blackhat work much closer
  to the budget than the previous three-ROI path.
- This is still not production evidence. The edge-weighted selector cost is not
  measured inside Rust/CM5, and the subset is too small.
- Next dark-class step: implement or instrument the edge-weighted selector in
  Rust as diagnostic, measure selector cost, then run the full still suite.
- ROI area pruning is useful hygiene but not enough. This branch remains
  diagnostic-only until the auxiliary ROI-local work is made radically cheaper
  and the duplicate/high-count class is handled separately.

Rust selector follow-up, 2026-06-02:

- Diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_tile_ring_selector_prefixfix_20260602`
- SHA:
  `96a83d127d855d88dd727c7402c2f30417ee169cf729ca4c6b22d19b71f993b5`
- Full diagnostic output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tile_ring_selector_fullgate_diag_20260602_work`

Result:

| Scope | Frames | Detections / quality | Avg | P50 | P95 | P99 | Max |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| combined | `2110` | - | `6.298 ms` | `5.906 ms` | `7.248 ms` | `15.627 ms` | `26.073 ms` |
| robot | `2042` | `3016` detections | `6.189 ms` | `5.904 ms` | `6.914 ms` | `14.107 ms` | `22.811 ms` |
| stills | `68` | `51 OK / 7 LOW / 4 HIGH / 6 DUP / 0 LOW_UNIQUE / 0 OTHER` | `9.564 ms` | `8.214 ms` | `19.105 ms` | `26.073 ms` | `26.073 ms` |

Interpretation:

- The Rust selector recovers `cap010` id `22`, moving one dark failure from
  LOW to OK.
- The path costs too much when applied uniformly: combined P50 is `5.906 ms`.
- This confirms the root cause is missing ROI/corner evidence, not decode, but
  it also confirms that a separate full-frame selector pass is not a deployable
  solution under the current budget.

Sparse-sampling selector update:

- Diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_tile_ring_sample_20260602`
- SHA:
  `0ee33c3a8a215cc6d54a0e95b52d4dda40642cc4aa7c920f0a8f1d40ac4b2480`
- Full diagnostic output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tile_ring_sample8_fullgate_diag_20260602_work`
- Env:
  `EIDOS_DEBUG_TILE_RING_SAMPLE_X=8 EIDOS_DEBUG_TILE_RING_SAMPLE_Y=8`

Result:

| Scope | Frames | Detections / quality | Avg | P50 | P95 | P99 | Max |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| combined | `2110` | - | `5.187 ms` | `4.751 ms` | `6.788 ms` | `14.499 ms` | `21.627 ms` |
| robot | `2042` | `3016` detections | `5.069 ms` | `4.746 ms` | `6.133 ms` | `12.944 ms` | `21.382 ms` |
| stills | `68` | `51 OK / 7 LOW / 4 HIGH / 6 DUP / 0 LOW_UNIQUE / 0 OTHER` | `8.739 ms` | `7.223 ms` | `18.429 ms` | `21.627 ms` | `21.627 ms` |

Conclusion:

- Sparse sampling gets selector still P50 down to `0.505 ms` while preserving
  `cap010` id `22` recovery.
- This is still rejected for production: the global path remains far outside
  the timing target because the detector still pays for auxiliary ROI blackhat
  and quad extraction across the workload.

Ring-dark materializer probe:

- Diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_ring_dark_20260602`
- SHA:
  `0e05aac37fdd55db5c4d3c70c90be466141d849ffbe9485b27b49f793ae9f2a5`
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/ring_dark_target_sweep_20260602_work`
- Scope:
  `cap010`, `cap001`, `cap002`, `cap016`; radius `7/11/15/19`, threshold
  `10/14/18/22`.

Conclusion:

- The ring-dark mask reduced one-ROI materialization to roughly `0.10..0.13 ms`.
- It failed to recover `cap010` id `22` in every tested setting.
- This class still requires blackhat-equivalent connected border evidence, or a
  different source that preserves the same corner geometry.

Scaled ROI-blackhat follow-up:

- Diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_scaled_blackhat_20260602`
- SHA:
  `a5e98920fa4be31b58e7b406144f07f5082b208a97a0cfbfedc032d8677cfe08`
- Full diagnostic output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/scaled_blackhat_s4_fullgate_diag_20260602_work`
- Env:
  `EIDOS_DEBUG_BLACKHAT_ROI_SCALE=4 EIDOS_DEBUG_BLACKHAT_RADIUS=19 EIDOS_DEBUG_BLACKHAT_THRESHOLD=14`

Result:

| Scope | Frames | Detections / quality | Avg | P50 | P95 | P99 | Max |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| combined | `2110` | - | `4.757 ms` | `4.345 ms` | `5.815 ms` | `14.015 ms` | `21.279 ms` |
| robot | `2042` | `3016` detections | `4.637 ms` | `4.343 ms` | `5.415 ms` | `12.579 ms` | `21.279 ms` |
| stills | `68` | `51 OK / 7 LOW / 4 HIGH / 6 DUP / 0 LOW_UNIQUE / 0 OTHER` | `8.357 ms` | `6.865 ms` | `17.541 ms` | `20.579 ms` | `20.579 ms` |

Conclusion:

- Scale `4` blackhat keeps the `cap010` id `22` recovery and corners are close
  to scale `1` on the targeted spot-check.
- ROI materialization is no longer the main blocker: still materialize P50 is
  `0.087 ms`.
- This remains rejected for production because the overall auxiliary path still
  pushes combined P50 to `4.345 ms` and drops one robot detection.

New-IDs-only merge control:

- Full diagnostic output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/scaled_blackhat_s4_newids_fullgate_diag_20260602_work`
- Added env:
  `EIDOS_DEBUG_BLACKHAT_NEW_IDS_ONLY=1`
- Combined avg/p50/p95/p99/max:
  `4.783 / 4.341 / 6.405 / 14.500 / 21.400 ms`
- Robot detections:
  `3016`
- Stills:
  `51 OK / 7 LOW / 4 HIGH / 6 DUP`

Conclusion:

- New-IDs-only preserves `cap010` recovery but does not materially improve
  timing.
- The active blocker is the separate auxiliary selector/path being paid across
  the workload, not duplicate auxiliary detections entering final postprocess.

Existing ROI reuse follow-up:

- Component ROIs do not cover the `cap010` dark id `22` miss under the tested
  caps: selected ROI count was `0`, and `cap010` stayed `29`.
- Existing weak-rescue ROIs do contain the missed evidence: the large
  `384:0:896:720` weak ROI recovers id `22`, but direct scaled blackhat over
  that ROI costs roughly `4.8 ms` materialize plus `3 ms` quad extraction on
  `cap010`.
- Weak-tile selection constrained to weak-rescue ROIs finds the exact useful
  small ROI `708:380:96:96` and recovers `cap010` id `22`.
- Corrected no-fallback full gate:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weaktile_scaled_blackhat_nofallback_fullgate_20260602_work`
- Artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_weaktile_scaled_blackhat_nofallback_20260602`
- SHA:
  `c0b9bccb3fafd5ca560567f363f260fe2271a3db1f008397db0d6ca654328218`
- Combined avg/p50/p95/p99/max:
  `4.224 / 3.800 / 5.347 / 13.889 / 21.260 ms`
- Robot:
  `3016` detections, avg/p50/p95/p99/max
  `4.090 / 3.795 / 4.911 / 12.239 / 21.260 ms`
- Stills:
  `51 OK / 7 LOW / 4 HIGH / 6 DUP`, avg/p50/p95/p99/max
  `8.256 / 7.095 / 17.312 / 20.885 / 20.885 ms`
- Robot parse:
  `2011/2042` frames selected an auxiliary ROI, but `0` robot frames produced
  auxiliary detections. Average robot auxiliary cost was selector `0.868 ms`,
  materialize `0.081 ms`, quad `0.044 ms`, decode `0.003 ms`.

Conclusion:

- The weak-rescue state is the first existing detector data source proven to
  contain the `cap010` no-quad dark evidence without filename/layout knowledge.
- The current weak-tile selector is still too broad: it fires on almost every
  robot frame and returns no useful robot detections.
- The next work should focus on deriving a cheaper or stricter image-derived
  trigger from already-computed weak-rescue/tile data, not on adding another
  fallback or running the current selector broadly.

Weak-pixel pre-gate follow-up:

- Artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_weakpixel_gate_20260602`
- SHA:
  `da89e5abf9d56a035e60c36bfbfc51bb13b7290ecd9056ae1a9340be7230bfe4`
- New diagnostic env:
  `EIDOS_DEBUG_BLACKHAT_WEAK_TILE_MIN_SUMMARY_PIXELS`
- Sample sweep output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weakpixel_gate_sample_sweep_20260602_work`

Result:

- Sample `16` weak summary kept a cap010/video separation in this dataset:
  robot max weak pixels `1598`, `cap010` weak pixels `2358`.
- Full sample `16` gate with threshold `2000`, no weak CSV timing:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weakpixel_gate_s16_fullgate_nocsv_20260602_work`
- Combined avg/p50/p95/p99/max:
  `3.371 / 2.901 / 5.017 / 13.505 / 19.879 ms`
- Robot:
  `3016` detections, avg/p50/p95/p99/max
  `3.214 / 2.894 / 4.030 / 11.217 / 19.597 ms`
- Stills:
  `51 OK / 7 LOW / 4 HIGH / 6 DUP`, avg/p50/p95/p99/max
  `8.079 / 6.928 / 16.691 / 19.879 / 19.879 ms`

Conclusion:

- This is the best current shape for the `cap010` dark no-quad class: it
  preserves the real small-ROI recovery while avoiding broad video selector
  work.
- It is still diagnostic only. The weak-pixel counter is a separate pass and
  the full workload is still outside the budget.
- The next implementation direction should be fusing the coarse weak-pixel
  counter into existing mask/high-pass work, then measuring the same video,
  still, and worst-offender metrics again.

Copy-time fused weak-pixel gate:

- Artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_diag_fused_weak_gate_20260602`
- SHA:
  `ea5f0d25aab7114e05b9202e6b4463b378fb0b9aaf83241faf35e5309ec64671`
- Full output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/fused_weak_gate_fullgate_20260602_work`
- Env:
  `EIDOS_DEBUG_BLACKHAT_FUSED_WEAK_SAMPLE_GATE=1 EIDOS_DEBUG_BLACKHAT_FUSED_WEAK_SAMPLE_THRESHOLD=88 EIDOS_DEBUG_BLACKHAT_FUSED_WEAK_SAMPLE_X=16 EIDOS_DEBUG_BLACKHAT_FUSED_WEAK_SAMPLE_Y=16 EIDOS_DEBUG_BLACKHAT_WEAK_TILE_MIN_SUMMARY_PIXELS=2500`
- Combined avg/p50/p95/p99/max:
  `3.242 / 2.803 / 4.214 / 12.846 / 20.233 ms`
- Robot:
  `3016` detections, avg/p50/p95/p99/max
  `3.096 / 2.796 / 3.839 / 11.438 / 19.367 ms`
- Stills:
  `51 OK / 7 LOW / 4 HIGH / 6 DUP`, avg/p50/p95/p99/max
  `7.640 / 6.314 / 16.249 / 20.233 / 20.233 ms`
- Same-artifact robot baseline without fused env:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/fused_weak_gate_noenv_robot_20260602_work`
  `3.099 / 2.788 / 3.932 / 10.980 / 19.403 ms`

Conclusion:

- The copy-time fused weak-pixel counter removes the separate weak-summary pass
  and keeps robot selector work at zero for the tested thresholds.
- This is now the strongest implementation lead for `cap010`: it recovers the
  dark no-quad tag through real corners/decode with effectively no robot P50
  overhead on the diagnostic binary.
- It is still diagnostic, not production. It needs promotion into the single
  managed detector/profile path and a comparable PGO universal gate before it
  can be considered accepted.

Explicit profile follow-up:

- Artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_darkweak_explicit_rt_20260602`
- SHA:
  `9d2c17befa740659f229a92bcef6faddd272d5da58dc3750dac966594e404b04`
- Full output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/darkweak_explicit_rt_fullgate_20260602_work`
- Command/profile:
  `testing/cm5_universal_gate.sh --bin /var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_darkweak_explicit_rt_20260602 --out-dir /var/lib/helios/eidos-opencv-neon/eidos/metrics/darkweak_explicit_rt_fullgate_20260602_work --rayon-threads 2 --profile cm5-universal-3000 --no-fail`
- Env:
  none required for the dark branch.
- Combined avg/p50/p95/p99/max:
  `3.248 / 2.791 / 4.417 / 13.044 / 20.118 ms`
- Robot:
  `3016` detections, avg/p50/p95/p99/max
  `3.102 / 2.784 / 3.966 / 10.946 / 19.360 ms`
- Stills:
  `51 OK / 7 LOW / 4 HIGH / 6 DUP`, avg/p50/p95/p99/max
  `7.619 / 6.365 / 16.071 / 20.118 / 20.118 ms`
- Still failures:
  `j1, j4, c1, c2, c3, c4, c6, c7, c8, cap001, cap002, cap003, cap004, cap014, cap015, cap020, cap022`.

Conclusion:

- The promoted explicit profile recovers `cap010`; it is no longer a hidden
  env-only detector branch.
- The remaining failure classes are unchanged: duplicate-ID stills, over-count
  stills, and dim/blur low-count stills.
- This is still not an accepted production detector because the artifact is
  non-PGO and the full-workload timing is outside budget.

PGO follow-up:

- PGO-use artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_darkweak_pgo_use_20260602`
- SHA:
  `8acab86c6b2ad62e3b0fd8987765494280b34e6246287d4e9934683741c0fc0d`
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/darkweak_pgo_fullgate_20260602_work`
- Combined avg/p50/p95/p99/max:
  `4.338 / 3.877 / 5.375 / 14.789 / 22.383 ms`
- Robot:
  `3016` detections, avg/p50/p95/p99/max
  `4.185 / 3.874 / 4.909 / 13.123 / 20.638 ms`
- Stills:
  `51 OK / 7 LOW / 4 HIGH / 6 DUP`, avg/p50/p95/p99/max
  `8.938 / 7.747 / 18.026 / 22.383 / 22.383 ms`

A76 sanity follow-up:

- A76 PGO-use artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_darkweak_pgo_a76_20260602`
- SHA:
  `82dbad9fce0ab1344dea7f3b2cdc9a93d3a744923a787a14709155fa32097b3c`
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/darkweak_pgo_a76_fullgate_20260602_work`
- Combined avg/p50/p95/p99/max:
  `4.372 / 3.906 / 5.405 / 14.693 / 22.662 ms`
- Robot:
  `3016` detections, avg/p50/p95/p99/max
  `4.218 / 3.900 / 4.952 / 13.453 / 20.955 ms`
- Stills:
  `51 OK / 7 LOW / 4 HIGH / 6 DUP`, avg/p50/p95/p99/max
  `8.990 / 8.110 / 18.110 / 22.662 / 22.662 ms`

Conclusion:

- The dark-weak blackhat branch is rejected as a production/default profile
  change. It stays useful as evidence that `cap010` has recoverable image
  signal, but the implementation shape is too expensive.
- The active production profile should not enable `--dark-weak-blackhat`.
- Next work should attack the same dark/no-quad failure class with cheaper
  evidence already produced by the main detector, or move to a different
  failure class with a better cost path.

2026-06-03 dark-weak stat-gate control:

- Diagnostic artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_project_trace_empty_gate_diag_20260603`
- SHA:
  `30610cab30f423d52996a766fe080254f8ca9616c72176bd8739c959088139a8`
- Threshold-disabled full gate:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/darkweak_disabled_by_threshold_fullgate_20260603_work`
- Focused stat-gate output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/darkweak_statgate_focus_20260603_work`

Sampled luma stats with threshold `88`, sample `16x16`:

| Case | Weak pixels | Mean | Variance | Bright x1000 |
| --- | ---: | ---: | ---: | ---: |
| `cap010` | `2689` | `75` | `7258` | `183` |
| `c3` | `2235` | `82` | `5688` | `171` |
| `c6` | `2290` | `75` | `5348` | `139` |
| `c7` | `2294` | `75` | `5326` | `141` |
| `c8` | `2196` | `77` | `5161` | `132` |
| robot `1159` | `1537` | `111` | `2230` | `95` |
| robot `1161` | `1543` | `111` | `2137` | `90` |
| robot `1163` | `1572` | `110` | `2189` | `88` |
| robot `1305` | `1407` | `107` | `1630` | `85` |

Controls:

- `--dark-weak-blackhat --dark-weak-blackhat-min-sampled-pixels 999999`
  recovered nothing and preserved accepted quality counts:
  robot `3017`, still `50 OK / 8 LOW / 4 HIGH / 6 DUP`. This confirms the
  branch can be disabled by the sampled-pixel gate, but the non-PGO diagnostic
  artifact still does not beat the accepted production baseline.
- Focused stat-gate command:
  `--dark-weak-blackhat --dark-weak-blackhat-min-sampled-pixels 2500 --dark-weak-blackhat-stat-gate --dark-weak-blackhat-stat-gate-variance-min 6000 --dark-weak-blackhat-stat-gate-bright-x1000-min 100`.
- Focused result:
  `cap010` recovered `30/30` with ids `0..29`; `c3`, `c4`, `c6`, `c7`, and
  `c8` remained LOW with the same missing-ID class; `cap001` and `cap002`
  remained duplicate-ID failures.

Conclusion:

- The sampled weak/stat gate is useful only for the `cap010` dark no-quad
  class. It does not address the broader partial-detection `c*` no-source-row
  failures.
- Do not spend more work trying to tune `--dark-weak-blackhat` into the
  production path without changing its cost shape. The next useful work should
  target a cheaper source of real quads for the `c*` partial-detection class,
  or a stricter integration point that avoids the auxiliary path on ordinary
  robot frames while still preserving the `cap010` recovery.

2026-06-03 edge-ranked dark selector full-gate probe:

- Probe artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_dark_edge_rank_probe_20260603`
- SHA:
  `30610cab30f423d52996a766fe080254f8ca9616c72176bd8739c959088139a8`
- Local checks:
  `cargo check -p eidos-benches --bin video_aruco_component_prefilter --features rayon`
  and
  `CARGO_TARGET_DIR=target/dark-edge-rank-current-20260603 CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --features rayon,neon --target aarch64-unknown-linux-musl --bin video_aruco_component_prefilter`
- Full gate output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/dark_edge_rank_statgate_fullgate_20260603_work`
- Command/profile:
  `testing/cm5_universal_gate.sh --bin /var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_dark_edge_rank_probe_20260603 --out-dir /var/lib/helios/eidos-opencv-neon/eidos/metrics/dark_edge_rank_statgate_fullgate_20260603_work --rayon-threads 2 --profile cm5-universal-3000 --detector-arg --dark-weak-blackhat --detector-arg --dark-weak-blackhat-stat-gate --detector-arg --dark-weak-blackhat-min-sampled-pixels --detector-arg 2500 --detector-arg --dark-weak-blackhat-stat-gate-variance-min --detector-arg 6000 --detector-arg --dark-weak-blackhat-stat-gate-bright-x1000-min --detector-arg 100 --no-fail`

Full-gate result:

- Robot detections:
  `3017`
- Still quality:
  `53 OK / 7 LOW / 4 HIGH / 0 DUPLICATE / 4 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Combined avg/p50/p95/p99/max:
  `1.557 / 1.097 / 2.871 / 10.622 / 16.645 ms`
- Robot avg/p50/p95/p99/max:
  `1.411 / 1.084 / 2.248 / 8.857 / 16.521 ms`
- Stills avg/p50/p95/p99/max:
  `5.966 / 5.448 / 13.418 / 16.645 / 16.645 ms`

Focused `cap010` debug:

- Gate row:
  `cap010` is `OK`, `30/30`, unique IDs `0..29`, total `9.793 ms`.
- Selector log:
  `candidates=1146 selected=1 rois_score_contrast_inner=708:380:96:96:4975.248:17.039:35.370`
- Blackhat log:
  `selector_us=744 materialize_us=84 quad_us=40 predecode_us=0 decode_us=4 roi_count=1 roi_area=9216 rois=708:380:96:96 quads=1 detections=1 ids=22`

Conclusion:

- This is a real recovery of the `cap010` no-quad dark class through a
  general image-derived top-1 ROI, real contour/quad extraction, and decode.
- It is still rejected as production. The full universal gate remains outside
  timing budget, the still suite still has `15` quality failures, and the
  robot P50/P95 remain above budget.
- The cost is now pinned more narrowly: for `cap010`, ROI-local blackhat,
  quad extraction, and decode are sub-`0.2 ms`; the selector itself costs
  about `0.744 ms` on the focused still and runs on a large candidate set.
- The next dark-class optimization, if pursued, should reduce selector
  candidate enumeration/ranking cost or make the stat gate strong enough that
  the selector does not touch ordinary robot frames. Otherwise move to a
  different failure class with a cheaper path to production.

PGO follow-up for the edge-ranked dark selector:

- PGO-generate artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_dark_edge_rank_pgo_gen_20260603`
- PGO-generate SHA:
  `9d06559b5903cd65f7d1a8aff0eb8b9b6bc6a478a3de3aad561066784e05e05e`
- Profile training:
  direct CM5 script over the robot video plus all `68` stills, with
  `LLVM_PROFILE_FILE` set in each detector process.
- Profile files:
  `69` `.profraw` files.
- Merged profile:
  `/tmp/eidos_dark_edge_pgo_20260603/dark_edge_20260603.profdata`
- PGO-use artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_dark_edge_rank_pgo_use_20260603`
- PGO-use SHA:
  `045dd758639bac5d41d49299c28b800d5031a69b11a4c9377023ac223d9f7622`
- PGO-use full gate:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/dark_edge_rank_pgo_use_fullgate_20260603_work`
- Command/profile:
  `testing/cm5_universal_gate.sh --bin /var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_dark_edge_rank_pgo_use_20260603 --out-dir /var/lib/helios/eidos-opencv-neon/eidos/metrics/dark_edge_rank_pgo_use_fullgate_20260603_work --rayon-threads 2 --profile cm5-universal-3000 --detector-arg --dark-weak-blackhat --detector-arg --dark-weak-blackhat-stat-gate --detector-arg --dark-weak-blackhat-min-sampled-pixels --detector-arg 2500 --detector-arg --dark-weak-blackhat-stat-gate-variance-min --detector-arg 6000 --detector-arg --dark-weak-blackhat-stat-gate-bright-x1000-min --detector-arg 100 --no-fail`

PGO-use result:

- Robot detections:
  `3017`
- Still quality:
  `53 OK / 7 LOW / 4 HIGH / 0 DUPLICATE / 4 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Combined avg/p50/p95/p99/max:
  `1.548 / 1.107 / 2.861 / 10.657 / 17.230 ms`
- Robot avg/p50/p95/p99/max:
  `1.403 / 1.093 / 2.116 / 9.067 / 16.526 ms`
- Stills avg/p50/p95/p99/max:
  `5.928 / 5.232 / 12.589 / 17.230 / 17.230 ms`
- Timing-stripped robot detections versus accepted PGO baseline:
  byte-identical hash `d5f76e9d967330d44a5ec5dd3022f16d5377b9a4657a1720b03d771b06954d7a`.
- Timing-stripped still behavior versus accepted PGO baseline:
  the only changed row is `cap010`, from `29/LOW` with missing id `22` to
  `30/OK`; all other still quality rows are unchanged.

PGO conclusion:

- Reject as production/default profile. PGO preserves the clean `cap010`
  quality gain and byte-identical robot detections, but the full gate still
  fails timing and still quality.
- This closes the edge-ranked dark selector as an immediate production
  candidate. It remains useful failure-class evidence: the missing `cap010`
  tag has a general pixel signal and can be recovered with accurate decoded
  corners, but the universal profile still needs broader latency and quality
  fixes before any dark auxiliary path can be promoted.

2026-06-03 accepted-baseline realtime scheduling probe:

- Artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- SHA:
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- Full gate output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/accepted_pgo_chrt50_fullgate_20260603_work`
- Command/profile:
  `testing/cm5_universal_gate.sh --bin /var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531 --out-dir /var/lib/helios/eidos-opencv-neon/eidos/metrics/accepted_pgo_chrt50_fullgate_20260603_work --rayon-threads 2 --profile cm5-universal-3000 --chrt-priority 50 --no-fail`

Result:

- Gate status:
  `FAIL`
- Robot detections:
  `3017`
- Still quality:
  `52 OK / 8 LOW / 4 HIGH / 0 DUPLICATE / 4 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Combined avg/p50/p95/p99/max:
  `1.498 / 1.078 / 2.869 / 10.016 / 18.306 ms`
- Robot avg/p50/p95/p99/max:
  `1.353 / 1.068 / 2.080 / 8.463 / 16.659 ms`
- Stills avg/p50/p95/p99/max:
  `5.859 / 5.379 / 12.900 / 18.306 / 18.306 ms`
- Timing-stripped robot detections versus the accepted baseline:
  byte-identical hash `d5f76e9d967330d44a5ec5dd3022f16d5377b9a4657a1720b03d771b06954d7a`.
- Timing-stripped still behavior versus the accepted baseline:
  byte-identical hash `a206eca84516b2993c740e42d54a628c798757f34485701946d0ef4fd0a5e61e`.

Conclusion:

- Realtime scheduling is behavior-neutral and makes combined average pass, but
  it does not solve the goal. Combined and robot P50/P95 remain above budget,
  and still quality is unchanged.
- Keep `--chrt-priority` as a measurement/deployment hygiene tool, not as a
  detector improvement or acceptance argument. The remaining work is still in
  detector latency/quality, especially still-suite cost and validated ID/corner
  quality.

2026-06-03 current-source `mask_row_bands=4` PGO artifact probe:

- PGO-generate artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_mask4_pgo_gen_20260603`
- PGO-generate SHA:
  `0d83642b17d9ee64834a86b061e0955661b5ab41af16242ec116ae5d3dd82667`
- Training corpus:
  robot video plus all 68 manifest stills, profile `cm5-universal-3000`,
  no experimental detector args; produced `69` `.profraw` files.
- Merged profile:
  `/tmp/eidos_current_mask4_pgo_20260603/current_mask4_20260603.profdata`
- PGO-use artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_mask4_pgo_use_20260603`
- PGO-use SHA:
  `03bac539e8cb1e9c5810b52590e3b916df5a2b093a10c0bfe4c0861c02842ab9`
- Full gate output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/current_mask4_pgo_use_fullgate_20260603_work`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_mask4_pgo_use_20260603 --profile cm5-universal-3000`

Result:

- Gate status:
  `FAIL`
- Robot detections:
  `3017`
- Still quality:
  `52 OK / 8 LOW / 4 HIGH / 0 DUPLICATE / 4 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Combined avg/p50/p95/p99/max:
  `1.559 / 1.115 / 2.935 / 10.434 / 16.522 ms`
- Robot avg/p50/p95/p99/max:
  `1.419 / 1.104 / 2.293 / 8.929 / 16.522 ms`
- Stills avg/p50/p95/p99/max:
  `5.755 / 5.292 / 12.770 / 16.161 / 16.161 ms`
- Timing-stripped robot hash matches the accepted spatial-gate baseline:
  `cd9e79323c6950850344a33313bdba78251b4ee7e0838c2261f8d35e803e6d03`.
- Stills got/unique/duplicate/status summaries match the accepted baseline, but
  the timing-stripped still detections hash differs:
  `95bb061c9045aa5923e4d18ea4155726ea93cbb6ff8d7cae7ebbe90a95904f7b`
  versus accepted
  `16635efe054d6b6c7f16347f0f518b1667533bdb3aba14225e5085da0fc5be34`.

Conclusion:

- Reject. The current-source PGO artifact keeps robot count and still summary
  quality, but it regresses robot/combined median and p95 timing and is not
  still-behavior-identical to the accepted artifact.
- Do not promote the current diagnostic source artifact as the production
  binary until the default path is re-stabilized and re-proven.

2026-06-03 accepted PGO artifact with explicit `--mask-row-bands 4`:

- Artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- SHA:
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- Full gate output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/accepted_pgo_mask4_spatial_gate_20260603_work`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531 --profile cm5-universal-3000 --mask-row-bands 4`

Result:

- Gate status:
  `FAIL`
- Robot detections:
  `3017`
- Still quality:
  `52 OK / 8 LOW / 4 HIGH / 0 DUPLICATE / 4 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Combined avg/p50/p95/p99/max:
  `1.548 / 1.110 / 2.890 / 10.449 / 19.968 ms`
- Robot avg/p50/p95/p99/max:
  `1.399 / 1.100 / 2.219 / 8.674 / 16.605 ms`
- Stills avg/p50/p95/p99/max:
  `6.026 / 5.010 / 13.978 / 19.968 / 19.968 ms`
- Timing-stripped robot hash matches accepted:
  `cd9e79323c6950850344a33313bdba78251b4ee7e0838c2261f8d35e803e6d03`.
- Timing-stripped still hash matches accepted:
  `16635efe054d6b6c7f16347f0f518b1667533bdb3aba14225e5085da0fc5be34`.

Conclusion:

- Reject. The override is behavior-identical to the accepted artifact under the
  strict gate, but the June 3 timing run does not reproduce the earlier
  `mask_row_bands=4` timing win. It worsens robot/combined median and still
  tail versus the accepted baseline evidence.
- Keep the accepted binary/shape unchanged. `mask_row_bands=4` is no longer a
  promotion candidate without fresh repeated timing that beats the accepted
  baseline under the current spatial/ID gate.

Source/provenance hygiene after rejection:

- Reverted the current source `cm5-universal-3000` and realtime helper defaults
  back to `--mask-row-bands 2`.
- Removed `--mask-row-bands 4` from `detector_manager` candidate provenance and
  candidate invocation.
- Removed redundant split-default extra args from `detector_manager`; candidate
  provenance now names the accepted artifact/SHA and `profile=cm5-universal-3000`
  with no extra args, matching the accepted gate command shape.
- Verification:
  `cargo test -p eidos-benches --bin video_aruco_component_prefilter --features rayon cm5_universal_3000_profile_locks_rescue_and_speed_flags`,
  `cargo test -p eidos-benches --bin video_aruco_component_prefilter --features rayon realtime_standard_args_use_universal_3000_core_settings`,
  `cargo check -p eidos-benches --features rayon --bin detector_manager`,
  `cargo run -q -p eidos-benches --features rayon --bin detector_manager -- candidate-provenance`.

2026-06-03 derived-ID failure removal:

Problem:

- The still gate still failed exact-count rows as `LOW_UNIQUE` when
  `unique_ids < expected_min`, even without explicit expected IDs.
- That turned repeated IDs in distinct visible regions into detector failures
  based on an inferred board layout (`0..N-1`). This violates the arbitrary
  scene/no board-layout prediction rule. A repeated ID can be a real tag in the
  scene; it is only a detector duplicate when it is the same physical region,
  has bad corners, or contradicts explicit ID annotations.

Tooling change:

- `testing/cm5_universal_gate.sh` now keeps `derived_expected_ids`,
  `derived_missing_ids`, `derived_unexpected_ids`, and `repeated_distinct_ids`
  as diagnostics only.
- `DUPLICATE` still fails same-region duplicates.
- `ID_MISMATCH` still fails explicit expected IDs.
- `LOW`/`HIGH` still fail count bounds.
- `LOW_UNIQUE` is no longer produced from derived board-layout inference.

Explicit-ID regression probe:

- Temp manifest/base:
  `/tmp/eidos_explicit_id_gate_20260603`
- Output:
  `/tmp/eidos_explicit_id_gate_20260603/metrics/explicit_id_probe_20260603_work`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531 --profile cm5-universal-3000`
- Result:
  `55 OK / 8 LOW / 4 HIGH / 0 DUPLICATE / 0 LOW_UNIQUE / 1 ID_MISMATCH / 0 OTHER`
- `cap008` explicitly fails as `ID_MISMATCH` with missing
  `0;5;10;15` and unexpected `21;22;23;24`, proving explicit ID checking still
  works.
- Repeated-distinct rows (`j1`, `j4`, `cap001`, `cap002`, `cap003`, `cap004`)
  remain visible in the report but are `OK` unless another rule fails them.

Accepted artifact rerun with updated gate:

- Artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- SHA:
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/accepted_no_derived_id_fail_gate_20260603_work`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531 --profile cm5-universal-3000`

Result:

- Gate status:
  `FAIL`
- Robot detections:
  `3017`
- Still quality:
  `56 OK / 8 LOW / 4 HIGH / 0 DUPLICATE / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Combined avg/p50/p95/p99/max:
  `1.549 / 1.107 / 2.904 / 10.351 / 19.568 ms`
- Robot avg/p50/p95/p99/max:
  `1.402 / 1.097 / 2.162 / 8.850 / 17.875 ms`
- Stills avg/p50/p95/p99/max:
  `5.976 / 5.466 / 13.081 / 19.568 / 19.568 ms`
- Repeated-distinct rows are now reported as diagnostic `OK`:
  `j1`, `j4`, `cap001`, `cap002`, `cap003`, and `cap004`.

Conclusion:

- This is an evaluator correctness fix, not a detector promotion. It removes a
  board-layout assumption from the still gate and makes the remaining failures
  more honest.
- Remaining quality failures are now the real count-bound rows:
  `c1`, `c2`, `c3`, `c4`, `c6`, `c7`, `c8`, `cap010`, `cap014`, `cap015`,
  `cap020`, and `cap022`.
- Timing remains outside the goal: combined P50/P95 and robot/still P50/P95
  still fail.

2026-06-03 remaining count-failure overlay audit:

Purpose:

- Separate real detector misses from stale still-manifest count bounds before
  spending more optimization effort on the wrong failure class.
- Use the accepted production artifact output from
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/accepted_no_derived_id_fail_gate_20260603_work`.
- Rendered local overlays:
  `/tmp/eidos_fail_overlay/out`.

Important fixture mapping:

- The remote scored `c1..c8` rows are 1280x720 captures from the local
  `g5-cap00x` fixture family, not the older local 640x480 `c*.pgm` files.
- The local fixture manifest labels the matching `g5-cap00x` rows as
  unscored/expected-count-not-provided, but the CM5 still manifest scores them
  with copied count bounds.

Overlay classification:

| Label | Remote Bound | Accepted Got | Audit |
| --- | ---: | ---: | --- |
| `c1` | 13-14 | 20 | Stale copied bound; 1280x720 frame visibly contains more than 14 valid tags. |
| `c2` | 9-9 | 17 | Stale copied bound; 1280x720 frame visibly contains more than 9 valid tags. |
| `c3` | 30-30 | 19 | Stale/unfair exact bound; much of the expected bottom/right set is cropped, edge-adjacent, or too dark/blurred. |
| `c4` | 30-30 | 19 | Stale/unfair exact bound for the same 1280x720 `g5` crop family. |
| `c6` | 30-30 | 18 | Stale/unfair exact bound for the same 1280x720 `g5` crop family. |
| `c7` | 30-30 | 19 | Stale/unfair exact bound for the same 1280x720 `g5` crop family. |
| `c8` | 30-30 | 18 | Stale/unfair exact bound plus heavy motion blur. |
| `cap010` | 30-30 | 29 | Real detector miss: one heavily shadowed center marker remains undetected. |
| `cap014` | 10-14 | 16 | Bound too low; 16 accepted detections are coherent and visible. |
| `cap015` | 10-14 | 16 | Bound too low; same scene family as `cap014`. |
| `cap020` | 14-14 | 12 | Likely real/edge-case miss on right-side partially visible markers. |
| `cap022` | 19-19 | 18 | Likely real/edge-case miss on an edge/hand-adjacent marker. |

Conclusion:

- The `c*` rows should not be used as exact-count detector tuning targets until
  the CM5 still manifest is relabeled from the 1280x720 `g5-cap00x` images.
- `cap014` and `cap015` are manifest-bound failures, not detector regressions.
- The remaining detector-quality targets after relabeling are much narrower:
  `cap010`, `cap020`, and `cap022`.

Temporary relabel probe:

- Temp base:
  `/tmp/eidos_manifest_audit_probe_20260603`
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/manifest_audit_relabel_probe_20260603_work`
- Artifact/SHA:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  /
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531 --profile cm5-universal-3000`

Probe manifest adjustments:

- `c1`: `13-14` -> `20-20`
- `c2`: `9-9` -> `17-17`
- `c3/c4/c6/c7/c8`: `30-30` -> `18-20`
- `cap014/cap015`: `10-14` -> `16-16`

Probe result:

- Robot detections:
  `3017`
- Still quality:
  `65 OK / 3 LOW / 0 HIGH / 0 DUPLICATE / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Remaining LOW rows:
  `cap010` (`29/30`, missing derived id `22`), `cap020` (`12/14`), and
  `cap022` (`18/19`).
- Combined avg/p50/p95/p99/max:
  `1.563 / 1.117 / 2.966 / 10.556 / 18.083 ms`
- Robot avg/p50/p95/p99/max:
  `1.410 / 1.106 / 2.182 / 8.837 / 17.594 ms`
- Stills avg/p50/p95/p99/max:
  `6.151 / 5.197 / 12.943 / 18.083 / 18.083 ms`

Probe conclusion:

- The obvious manifest-bound corrections remove `9` of the `12` remaining
  still quality failures.
- The production detector still fails the end goal because three real still
  count failures remain and timing still misses the strict P50/P95 thresholds.

Temporary relabel plus dark-selector diagnostic:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/manifest_audit_dark_selector_pgo_probe_20260603_work`
- Artifact/SHA:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_dark_edge_rank_pgo_use_20260603`
  /
  `045dd758639bac5d41d49299c28b800d5031a69b11a4c9377023ac223d9f7622`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_dark_edge_rank_pgo_use_20260603 --profile cm5-universal-3000 --dark-weak-blackhat --dark-weak-blackhat-stat-gate --dark-weak-blackhat-min-sampled-pixels 2500 --dark-weak-blackhat-stat-gate-variance-min 6000 --dark-weak-blackhat-stat-gate-bright-x1000-min 100`
- Still manifest:
  `/tmp/eidos_manifest_audit_probe_20260603/stills/manifest.csv`

Result:

- Robot detections:
  `3017`
- Still quality:
  `66 OK / 2 LOW / 0 HIGH / 0 DUPLICATE / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- `cap010`:
  recovered to `30/30`, unique IDs `0..29`, total `10.720 ms`.
- Remaining LOW rows:
  `cap020` (`12/14`) and `cap022` (`18/19`).
- Combined avg/p50/p95/p99/max:
  `1.550 / 1.112 / 2.670 / 10.842 / 17.675 ms`
- Robot avg/p50/p95/p99/max:
  `1.406 / 1.102 / 2.194 / 8.799 / 17.675 ms`
- Stills avg/p50/p95/p99/max:
  `5.852 / 5.114 / 13.177 / 16.797 / 16.797 ms`

Verdict:

- Reject as production/default profile. The result is useful because it proves
  the only clean remaining no-quad miss (`cap010`) can be recovered under
  corrected manifest expectations using a general image-derived ROI and real
  quad/decode.
- It still fails timing, uses diagnostic extra args, and leaves the two
  frame-edge partial-corner rows (`cap020`, `cap022`) unresolved.
- The next useful work should not relax the edge filter broadly; previous
  edge-area diagnostics recovered `cap022` only by accepting a marker with a
  physical corner outside the frame, which does not meet the accurate-corners
  requirement.

2026-06-03 corrected-manifest latency classification:

- Purpose:
  classify the first timing failure stage after obvious still-manifest count
  fixes, using the accepted production artifact and command shape.
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/manifest_audit_accepted_deep_timing_20260603_work`
- Artifact/SHA:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  /
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531 --profile cm5-universal-3000`
- Still manifest:
  `/tmp/eidos_manifest_audit_probe_20260603/stills/manifest.csv`

Full-gate result:

- Robot detections:
  `3017`
- Still quality:
  `65 OK / 3 LOW / 0 HIGH / 0 DUPLICATE / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Combined avg/p50/p95/p99/max:
  `1.539 / 1.102 / 2.888 / 10.352 / 19.165 ms`
- Robot avg/p50/p95/p99/max:
  `1.386 / 1.093 / 2.098 / 8.642 / 17.618 ms`
- Stills avg/p50/p95/p99/max:
  `6.163 / 5.446 / 13.094 / 19.165 / 19.165 ms`

Slow-still deep timing:

| Label | Trigger | Total | Weak Rescue | Weak Mask | Weak Proposal | Weak Trace | Trace Area | Added |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `j3` | `bright_board_cluster` | `19.51 ms` | `18.13 ms` | `3.89 ms` | `0.500 ms` | `12.69 ms` | `1228800` | `30` |
| `j2` | `low_evidence_low_contrast_board` | `15.83 ms` | `14.87 ms` | `3.22 ms` | `0.832 ms` | `10.14 ms` | `906240` | `30` |
| `cap001` | `close_or_dim_cluster` | `12.99 ms` | `11.60 ms` | `1.75 ms` | `0.315 ms` | `8.27 ms` | `921600` | `31` |
| `j4` | `many_fragment` | `13.44 ms` | `11.34 ms` | `1.45 ms` | `1.32 ms` | `5.47 ms` | `414471` | `31` |
| `c9` | `sparse_tile_roi_sheet` | `10.87 ms` | `9.97 ms` | `1.76 ms` | `0.297 ms` | `6.74 ms` | `921600` | `19` |
| `c4` | `close_or_dim_cluster` | `10.89 ms` | `9.93 ms` | `1.68 ms` | `0.289 ms` | `6.83 ms` | `921600` | `20` |

First latency failure stage:

- Normal mask/CCL/ROI work is not the still latency blocker. On the slowest
  stills, `decode_post` is dominated by weak rescue, and weak rescue is
  dominated by tracing one huge ROI.
- The pathological work unit is a frame-scale or near-frame-scale weak-rescue
  trace (`414k..1.23M` pixels) used to recover real detections.

No-weak-rescue lower-bound diagnostic:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/manifest_audit_disable_weak_rescue_20260603_work`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531 --profile cm5-universal-3000 --disable-weak-rescue`
- Robot detections:
  `2999`
- Still quality:
  `1 OK / 67 LOW / 0 HIGH / 0 DUPLICATE / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Combined avg/p50/p95/p99/max:
  `1.050 / 0.999 / 1.521 / 2.100 / 4.367 ms`
- Robot avg/p50/p95/p99/max:
  `1.057 / 1.001 / 1.509 / 2.100 / 4.367 ms`
- Stills avg/p50/p95/p99/max:
  `0.836 / 0.738 / 1.716 / 2.128 / 2.128 ms`

Latency conclusion:

- Disabling weak rescue almost reaches the timing objective but destroys recall,
  so skipping rescue is not a production path.
- The production-aligned implementation target is narrower: replace or bound
  frame-scale weak-rescue trace with evidence-backed local real-quad generation
  that preserves the hard still recoveries (`j2`, `j3`, `cap001`, `j4`, `c9`,
  `c4`) without accepting box/min-rect corners.
- A valid candidate must prove the same binary/profile on the full gate and
  include corner-quality review for any replacement quads.

Robotguard3 bounded-trace diagnostic:

- Purpose:
  test whether the existing weak-rescue trace guards can remove duplicate or
  zero-benefit robot trace work while preserving the corrected-manifest still
  recoveries.
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/manifest_audit_robotguard3_pgo_use_20260603_work`
- Artifact/SHA:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_robotguard3_pgo_use_20260603`
  /
  `2533929a8b514476f55cd502b762d906b2088d3dce2b71f0d926f9b531652bf7`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_robotguard3_pgo_use_20260603 --profile cm5-universal-3000 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-fragmented-trace --weak-rescue-skip-low-evidence-trace-when-detected`
- Still manifest:
  `/tmp/eidos_manifest_audit_probe_20260603/stills/manifest.csv`

Full-gate result:

- Robot detections:
  `3017`
- Still quality:
  `65 OK / 3 LOW / 0 HIGH / 0 DUPLICATE / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Combined avg/p50/p95/p99/max:
  `1.462 / 1.120 / 2.639 / 8.417 / 17.443 ms`
- Robot avg/p50/p95/p99/max:
  `1.320 / 1.111 / 2.220 / 4.979 / 9.514 ms`
- Stills avg/p50/p95/p99/max:
  `5.744 / 4.935 / 13.183 / 17.443 / 17.443 ms`
- Still LOW rows:
  `cap010` (`29/30`), `cap020` (`12/14`), `cap022` (`18/19`).

Comparison to the accepted corrected-manifest deep-timing baseline:

- Robot max improves from `17.618 ms` to `9.514 ms`, and combined average
  improves from `1.539 ms` to `1.462 ms`.
- Robot median/tail regress from `1.093 / 2.098 ms` p50/p95 to
  `1.111 / 2.220 ms`.
- Still median improves from `5.446 ms` to `4.935 ms`, but still p95 is
  effectively unchanged or slightly worse (`13.094 ms` to `13.183 ms`), and
  the same three corrected-manifest quality failures remain.

Deep-timing notes:

- Robot weak trace work is successfully bounded. The robot deep run reports
  total avg/p50/p95/p99/max `1.32 / 1.10 / 2.20 / 4.89 / 8.84 ms`, weak
  rescue `216.83 us / 0 / 853.45 us / 3.84 ms / 6.97 ms`, weak trace
  `6.86 us / 0 / 0 / 0 / 3.83 ms`, and weak-rescue trace-area max `66235`.
- The still tail is still weak-trace dominated: `j2` spends `15.27 ms` in weak
  rescue and `10.76 ms` in weak trace, `j3` spends `12.56 ms` / `7.65 ms`,
  `cap001` spends `13.89 ms` / `10.62 ms`, `c3` spends `11.58 ms` /
  `8.25 ms`, and `c9` spends `11.77 ms` / `7.91 ms`.
- The robotguard3 artifact has a work-count instrumentation oddity on `j2`
  where `weak_rescue_trace_area` is reported as `0` despite `10.76 ms` of
  weak trace time. Treat the timing stage as authoritative for this probe.

Verdict:

- Reject as production/default. The trace guards are useful evidence for
  removing the robot outlier tail, but they do not solve the still tail,
  slightly regress robot p50/p95, require diagnostic extra args, and leave the
  corrected-manifest quality failures unchanged.
- The implementation target remains a still-oriented replacement for
  frame-scale weak-rescue trace: local, evidence-backed real-quad generation or
  equivalent bounded tracing that preserves hard still recoveries without
  accepting box/min-rect corners or relaxing the frame-edge corner filter.

Sparse decoded-local pretrace diagnostic:

- Purpose:
  rerun the sparse-component pretrace/decoded-local-trace branch against the
  corrected manifest and current gate semantics. The earlier full-gate run used
  the stale manifest, so it was not directly comparable to the accepted
  corrected-manifest baseline.
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/manifest_audit_sparse_decoded_local_trace_20260603_work`
- Artifact/SHA:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_decoded_local_trace_diag_20260603`
  /
  `22587f1bb8600524825df0891b84610613c66a967627fc9e50b05699dfb73e6b`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_decoded_local_trace_diag_20260603 --profile cm5-universal-3000 --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 18 --weak-rescue-sparse-run-component-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-min-width 4 --weak-rescue-sparse-run-component-robust-extrema-left-extrapolate --weak-rescue-sparse-run-component-robust-extrema-prefer-first --weak-rescue-pretrace-decoded-local-trace-rois --weak-rescue-pretrace-decoded-local-trace-pad 16 --weak-rescue-pretrace-decoded-local-trace-max-rois 6`
- Still manifest:
  `/tmp/eidos_manifest_audit_probe_20260603/stills/manifest.csv`

Full-gate result:

- Robot detections:
  `3017`
- Still quality:
  `62 OK / 4 LOW / 2 HIGH / 0 DUPLICATE / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Combined avg/p50/p95/p99/max:
  `1.697 / 1.105 / 3.957 / 13.488 / 23.028 ms`
- Robot avg/p50/p95/p99/max:
  `1.507 / 1.094 / 2.311 / 13.116 / 18.181 ms`
- Stills avg/p50/p95/p99/max:
  `7.400 / 5.343 / 15.806 / 23.028 / 23.028 ms`
- Still quality failures:
  `c1` (`18/20`, with derived missing `0;4;5;19` and unexpected `21;22`),
  `c2` (`18/17`), `cap004` (`19/14-18`), `cap010` (`29/30`),
  `cap020` (`12/14`), and `cap022` (`18/19`).

Deep-timing notes:

- Robot latency is worse than the accepted corrected-manifest baseline:
  robot avg/p50/p95 is `1.507 / 1.094 / 2.311 ms` versus accepted
  `1.386 / 1.093 / 2.098 ms`, with weak-rescue p99 still at `12.66 ms`.
- The slow stills remain dominated by weak rescue and local trace:
  `j5` total `22.38 ms`, weak rescue `20.44 ms`, weak trace `12.18 ms`;
  `j4` total `23.38 ms`, weak rescue `21.27 ms`, weak trace `12.66 ms`;
  `cap001` total `17.41 ms`, weak rescue `13.42 ms`, weak trace `8.95 ms`;
  `c7` total `12.83 ms`, weak rescue `11.82 ms`, weak trace `7.34 ms`;
  `j3` total `14.78 ms`, weak rescue `13.03 ms`, weak trace `7.53 ms`.
- The path reduces trace area compared with the accepted frame-scale traces,
  but it does not reduce elapsed trace cost enough. It also spends extra time
  in pretrace proposal/decode and introduces count changes on `c1`, `c2`, and
  `cap004`.

Verdict:

- Reject as production/default. Sparse pretrace plus decoded-local trace is a
  useful direction because it uses image-derived candidate quads and bounded
  local trace areas, but this implementation is slower than the accepted
  baseline on robot and stills and regresses still quality under corrected
  manifest expectations.
- The remaining useful shape is not "trace around sparse decoded candidates"
  as currently implemented. It would need a cheaper direct candidate quality
  path that either avoids local trace on the solved stills or proves local
  trace can be reduced to sub-millisecond work without changing IDs/counts.

Trace-budget parity and rejection evidence:

- Source alignment:
  the batch/video benchmark path already honored `--weak-rescue-trace-budget-*`
  flags in the full weak-rescue trace stage, but the realtime detector path did
  not. The realtime path now uses the same budgeted trace behavior when those
  flags are present: split trace ROIs into configured tiles, process serially,
  and stop when the per-frame budget is exhausted. With no budget flags,
  realtime behavior is unchanged.
- Local validation:
  `cargo check -p eidos-benches --features rayon --bin video_aruco_component_prefilter`
  passed, as did:
  `cargo test -p eidos-benches --bin video_aruco_component_prefilter --features rayon cm5_universal_3000_profile_locks_rescue_and_speed_flags`
  and
  `cargo test -p eidos-benches --bin video_aruco_component_prefilter --features rayon realtime_standard_args_use_universal_3000_core_settings`.
- Non-`rayon` note:
  `cargo check -p eidos-benches --bin video_aruco_component_prefilter` still
  fails because unrelated compact-run helpers are gated behind the `rayon`
  feature while call sites remain active. Production CM5 builds use
  `rayon,neon`; this is not evidence against the realtime budget parity edit.

Existing still-focused trace-budget probe:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/accepted_still_trace_budget_probe_20260603_work`
- Shape:
  focused accepted-artifact still sweep over budgets `1000`, `1500`, `2000`,
  and `3000 us`, not a full universal gate.
- Representative results:
  with `1000 us`, hard solved rows still cost `j3 19.477 ms`, `j2 15.951 ms`,
  `cap001 13.434 ms`, `j4 13.487 ms`, and `c9 10.986 ms`. Count/ID trouble
  remains on `c3` (`19`, LOW), `c1` (`20`, HIGH under the stale-bound sweep),
  `c4` (`19`, LOW), and `c8` (`18`, LOW).
- Increasing the trace budget does not produce a viable timing/quality point:
  at `3000 us`, `j3` is `18.769 ms`, `j2` is `17.078 ms`, `cap001` is
  `14.998 ms`, `j4` is `13.898 ms`, `c9` is `10.902 ms`, while `c3`, `c4`,
  and `c8` remain low under that sweep.

Verdict:

- Reject trace budgeting as a production fix. It is useful as a safety/diagnostic
  control and now has consistent realtime/batch semantics, but it does not
  make the weak-rescue trace path bounded enough on the hard stills and does
  not fix the remaining quality classes.
- The next production-aligned work should avoid entering expensive trace for
  solved stills, or replace it with direct real-quad generation that is
  demonstrably sub-millisecond and preserves IDs/corners/counts.

ROI-only high-added skip diagnostic:

- Purpose:
  test whether the existing ROI-only path can safely avoid full weak-rescue
  trace only when it contributes many real decoded detections. This is a safer
  variant of the rejected `--weak-rescue-roi-only-skip-full-min-detections 1`
  probe, which collapsed still recall by skipping full rescue after tiny
  ROI-only evidence.
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/manifest_audit_roi_only_min_added17_20260603_work`
- Artifact/SHA:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  /
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531 --profile cm5-universal-3000 --weak-rescue-roi-only-skip-full-min-added 17`
- Still manifest:
  `/tmp/eidos_manifest_audit_probe_20260603/stills/manifest.csv`

Full-gate result:

- Robot detections:
  `3017`
- Still quality:
  `65 OK / 3 LOW / 0 HIGH / 0 DUPLICATE / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Combined avg/p50/p95/p99/max:
  `1.549 / 1.098 / 2.858 / 10.608 / 18.511 ms`
- Robot avg/p50/p95/p99/max:
  `1.396 / 1.089 / 2.175 / 8.606 / 17.757 ms`
- Stills avg/p50/p95/p99/max:
  `6.161 / 5.460 / 13.195 / 18.511 / 18.511 ms`
- Still LOW rows:
  `cap010` (`29/30`), `cap020` (`12/14`), `cap022` (`18/19`).

Comparison to accepted corrected-manifest deep-timing baseline:

- Quality is unchanged.
- Combined average and still p95 are slightly worse (`1.539 -> 1.549 ms`,
  `13.094 -> 13.195 ms`), while robot p50/p95 remain outside budget.
- Slow stills remain the same class: `j3 18.511 ms`, `j2 16.359 ms`,
  `cap001 13.757 ms`, `j4 13.195 ms`, `c4 12.450 ms`, `c9 11.758 ms`.

Verdict:

- Reject as production/default. A high ROI-only added-count gate is safer than
  the old broad ROI-only skip, but it does not remove the still tail or improve
  quality under corrected-manifest expectations.
- ROI-only skip thresholds are not the current production path. The hard
  solved stills need either a direct non-trace real-quad path or a trigger that
  prevents full weak-rescue trace without depending on board-level count
  assumptions.

Dark-selector plus robotguard composition diagnostic:

- Purpose:
  test whether the edge-ranked dark selector, which recovers the `cap010`
  no-quad miss, composes cleanly with the robot weak-trace guard flags that
  reduce robot tail latency.
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/manifest_audit_dark_selector_robotguard_combo_20260603_work`
- Artifact/SHA:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_dark_edge_rank_pgo_use_20260603`
  /
  `045dd758639bac5d41d49299c28b800d5031a69b11a4c9377023ac223d9f7622`
- UTC:
  `2026-06-03T04:57:14Z`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_dark_edge_rank_pgo_use_20260603 --profile cm5-universal-3000 --dark-weak-blackhat --dark-weak-blackhat-stat-gate --dark-weak-blackhat-min-sampled-pixels 2500 --dark-weak-blackhat-stat-gate-variance-min 6000 --dark-weak-blackhat-stat-gate-bright-x1000-min 100 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-fragmented-trace --weak-rescue-skip-low-evidence-trace-when-detected`
- Still manifest:
  `/tmp/eidos_manifest_audit_probe_20260603/stills/manifest.csv`

Full-gate result:

- Robot detections:
  `3017`
- Still quality:
  `66 OK / 2 LOW / 0 HIGH / 0 DUPLICATE / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Combined avg/p50/p95/p99/max:
  `1.446 / 1.102 / 2.830 / 8.056 / 18.242 ms`
- Robot avg/p50/p95/p99/max:
  `1.301 / 1.094 / 2.092 / 5.040 / 12.274 ms`
- Stills avg/p50/p95/p99/max:
  `5.794 / 5.133 / 12.626 / 18.242 / 18.242 ms`
- Still LOW rows:
  `cap020` (`12/14`) and `cap022` (`18/19`). `cap010` is recovered at
  `30/30` with ids `0..29`.
- Slowest robot frames:
  `1155 12.274 ms`, `527 7.768 ms`, `423 7.721 ms`, `1156 7.261 ms`,
  `420 7.066 ms`, `424 6.533 ms`, `614 6.129 ms`, `230 5.764 ms`,
  `609 5.703 ms`, `730 5.559 ms`, `610 5.476 ms`, `2 5.462 ms`.
- Slowest stills:
  `cap001 18.242 ms`, `j2 16.689 ms`, `j3 13.676 ms`, `j4 12.626 ms`,
  `cap021 11.364 ms`, `c3 11.162 ms`, `c2 10.979 ms`, `c9 10.696 ms`,
  `c4 10.671 ms`, `c8 10.612 ms`, `cap004 10.607 ms`, `cap002 10.306 ms`.

Deep-timing notes:

- Robot timing improves relative to the accepted corrected-manifest baseline:
  robot avg/max move from `1.386 / 17.618 ms` to `1.301 / 12.274 ms`.
  Robot p50/p95 are still outside budget at `1.094 / 2.092 ms`.
- Stills remain dominated by weak rescue trace:
  `cap001` total `14.11 ms`, weak rescue `12.65 ms`, weak trace `9.08 ms`,
  `8` trace ROIs, trace area `34163`; `j2` total `16.71 ms`, weak rescue
  `15.78 ms`, weak trace `11.60 ms`; `j3` total `14.24 ms`, weak rescue
  `12.90 ms`, weak trace `8.10 ms`, `4` trace ROIs, trace area `21261`;
  `j4` total `13.10 ms`, weak rescue `11.09 ms`, weak trace `5.52 ms`,
  `19` trace ROIs, trace area `91049`.
- `j2` has the same work-count instrumentation oddity seen in the robotguard
  diagnostic: weak trace timing is non-zero, but the reported trace ROI/area
  counters are zero. The elapsed timing remains authoritative.

Verdict:

- Reject as production/default. This is the best diagnostic composition so far
  for still quality plus robot tail latency, but it depends on diagnostic flags,
  still fails timing, leaves the edge-clipped `cap020`/`cap022` class unresolved,
  and keeps robot p50/p95 above budget.
- The result is useful evidence that the dark selector and robot weak-trace
  guards compose without quality interference: `cap010` is recovered, robot
  max improves substantially, and still p95 improves modestly. The next
  production-aligned step is still to remove or replace the expensive weak
  trace work on solved stills with a direct image-derived candidate path that
  preserves IDs and corners.

Frame-like weak-rescue ROI trim diagnostics:

- Purpose:
  test whether the existing frame-like ROI trim code can reduce weak-rescue
  trace area before the full trace stage, without changing the detector's final
  requirement that accepted detections come from real quads/corners and decode.
- Artifact/SHA:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  /
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- Still manifest:
  `/tmp/eidos_manifest_audit_probe_20260603/stills/manifest.csv`

Density trim probe:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/manifest_audit_trim_frame_roi_probe_20260603_work`
- UTC:
  `2026-06-03T05:01:14Z`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531 --profile cm5-universal-3000 --weak-rescue-trim-frame-rois`
- Robot detections:
  `3017`
- Still quality:
  `65 OK / 3 LOW / 0 HIGH / 0 DUPLICATE / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Combined avg/p50/p95/p99/max:
  `1.555 / 1.113 / 3.090 / 10.371 / 18.753 ms`
- Robot avg/p50/p95/p99/max:
  `1.406 / 1.103 / 2.265 / 9.133 / 17.687 ms`
- Stills avg/p50/p95/p99/max:
  `6.021 / 5.558 / 13.142 / 18.753 / 18.753 ms`
- Still LOW rows:
  `cap010` (`29/30`), `cap020` (`12/14`), `cap022` (`18/19`).
- Slowest stills:
  `j3 18.753 ms`, `j2 15.997 ms`, `j4 13.409 ms`,
  `cap001 13.142 ms`, `c3 11.756 ms`, `c4 11.590 ms`,
  `c9 11.265 ms`, `j1 10.812 ms`.

Edge trim probe:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/manifest_audit_trim_edge_roi_probe_20260603_work`
- UTC:
  `2026-06-03T05:01:45Z`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531 --profile cm5-universal-3000 --weak-rescue-trim-frame-rois --weak-rescue-trim-edge-rois`
- Robot detections:
  `3017`
- Still quality:
  `65 OK / 3 LOW / 0 HIGH / 0 DUPLICATE / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Combined avg/p50/p95/p99/max:
  `1.566 / 1.120 / 2.833 / 10.505 / 20.978 ms`
- Robot avg/p50/p95/p99/max:
  `1.413 / 1.110 / 2.176 / 8.998 / 16.796 ms`
- Stills avg/p50/p95/p99/max:
  `6.172 / 5.432 / 13.041 / 20.978 / 20.978 ms`
- Still LOW rows:
  `cap010` (`29/30`), `cap020` (`12/14`), `cap022` (`18/19`).
- Slowest stills:
  `j3 20.978 ms`, `j2 16.735 ms`, `cap001 15.380 ms`,
  `j4 13.041 ms`, `cap021 11.844 ms`, `c4 11.543 ms`,
  `c9 11.058 ms`, `c3 11.008 ms`.

Deep-timing notes:

- Density trim leaves frame-scale trace intact on the dominant stills:
  `j3` weak rescue `17.58 ms`, trace `11.73 ms`, trace area `1228800`;
  `j2` weak rescue `16.01 ms`, trace `11.29 ms`, trace area `906240`;
  `cap001` weak rescue `13.34 ms`, trace `9.64 ms`, trace area `921600`.
- Edge trim also leaves the same frame-scale trace class:
  `j3` weak rescue `19.56 ms`, trace `13.95 ms`, trace area `1228800`;
  `j2` weak rescue `14.72 ms`, trace `9.98 ms`, trace area `906240`;
  `cap001` weak rescue `13.48 ms`, trace `9.67 ms`, trace area `921600`.
- `j4` is not the main frame-scale case in these probes: it traces many
  smaller ROIs (`42` ROIs, area `414471`) and still costs about `11 ms`
  of weak rescue.

Verdict:

- Reject both trim variants as production/default. They do not recover
  `cap010`, do not improve the edge-clipped `cap020`/`cap022` class, and do
  not reduce the still p95/max or the first failing stage. The dominant solved
  stills still enter full weak-rescue trace over one frame-scale ROI.
- This rules out current row/column-density or edge-count trimming as the
  bounded-latency answer. The still tail still requires avoiding full trace on
  solved frames or replacing it with direct image-derived candidate generation
  that can be proven cheap and corner-accurate.

Run-boundary tile skip-full diagnostics:

- Purpose:
  test whether existing weak-rescue run-boundary quads can decode enough real
  tags before full trace to skip the expensive trace stage. This keeps final
  detections on real boundary-derived quads/corners and does not use filename,
  board layout, or neighbor prediction.
- Artifact/SHA:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  /
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- Still manifest:
  `/tmp/eidos_manifest_audit_probe_20260603/stills/manifest.csv`

Fixed boundary tile probe:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/manifest_audit_boundary_tile_skip30_probe_20260603_work`
- UTC:
  `2026-06-03T05:04:45Z`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531 --profile cm5-universal-3000 --weak-rescue-component-boundary-quads --weak-rescue-component-boundary-tile-quads --weak-rescue-component-boundary-tile-width 160 --weak-rescue-component-boundary-tile-height 160 --weak-rescue-component-boundary-tile-overlap 32 --weak-rescue-component-boundary-skip-full-min-detections 30`
- Robot detections:
  `3017`
- Still quality:
  `65 OK / 3 LOW / 0 HIGH / 0 DUPLICATE / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Combined avg/p50/p95/p99/max:
  `1.665 / 1.103 / 3.436 / 13.478 / 28.682 ms`
- Robot avg/p50/p95/p99/max:
  `1.451 / 1.092 / 2.203 / 11.014 / 22.512 ms`
- Stills avg/p50/p95/p99/max:
  `8.089 / 6.423 / 19.558 / 28.682 / 28.682 ms`
- Still LOW rows:
  `cap010` (`29/30`), `cap020` (`12/14`), `cap022` (`18/19`).
- Slowest stills:
  `j3 28.682 ms`, `cap001 21.594 ms`, `j4 20.066 ms`,
  `cap002 19.558 ms`, `cap011 17.192 ms`, `cap021 16.538 ms`,
  `cap010 15.206 ms`, `c3 14.698 ms`.

Density-ranked boundary tile probe:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/manifest_audit_boundary_density_skip30_probe_20260603_work`
- UTC:
  `2026-06-03T05:05:14Z`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531 --profile cm5-universal-3000 --weak-rescue-component-boundary-quads --weak-rescue-component-boundary-density-tile-quads --weak-rescue-component-boundary-density-tile-width 160 --weak-rescue-component-boundary-density-tile-height 160 --weak-rescue-component-boundary-density-tile-overlap 32 --weak-rescue-component-boundary-density-tile-max-count 36 --weak-rescue-component-boundary-density-tile-min-x1000 1 --weak-rescue-component-boundary-density-tile-max-x1000 500 --weak-rescue-component-boundary-density-shape-score --weak-rescue-component-boundary-skip-full-min-detections 30`
- Robot detections:
  `3017`
- Still quality:
  `65 OK / 3 LOW / 0 HIGH / 0 DUPLICATE / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Combined avg/p50/p95/p99/max:
  `1.678 / 1.109 / 3.365 / 14.052 / 27.558 ms`
- Robot avg/p50/p95/p99/max:
  `1.462 / 1.095 / 2.170 / 10.820 / 23.173 ms`
- Stills avg/p50/p95/p99/max:
  `8.156 / 6.631 / 19.867 / 27.558 / 27.558 ms`
- Still LOW rows:
  `cap010` (`29/30`), `cap020` (`12/14`), `cap022` (`18/19`).
- Slowest stills:
  `j3 27.558 ms`, `cap001 22.122 ms`, `j4 20.081 ms`,
  `cap002 19.867 ms`, `c9 18.527 ms`, `cap021 16.511 ms`,
  `cap010 15.338 ms`, `cap011 14.818 ms`.

Deep spot timing:

- Spot output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/boundary_tile_skip30_deep_spot_20260603_work`
- Fixed tiles:
  `j3` weak rescue `26.68 ms`, proposal `9.36 ms`, trace `12.35 ms`,
  trace area `1228800`; `cap001` weak rescue `20.32 ms`, proposal
  `7.53 ms`, trace `9.85 ms`, trace area `921600`.
- Density-ranked tiles:
  `j3` weak rescue `27.46 ms`, proposal `9.40 ms`, trace `13.15 ms`,
  trace area `1228800`; `cap001` weak rescue `19.31 ms`, proposal
  `7.45 ms`, trace `8.78 ms`, trace area `921600`.

Verdict:

- Reject both boundary-tile skip-full variants as production/default. They do
  not decode enough real boundary-derived quads to skip full trace, so they add
  substantial proposal cost and still fall through to the same frame-scale
  weak-rescue trace.
- This rules out the current run-boundary tile quads as the direct replacement
  for full trace. The required candidate path must either generate decodable
  quads much more directly from image evidence, or provide a proven trigger to
  avoid full trace on already solved frames without relying on board-level
  counts.

Explicit full-ROI grid split diagnostic:

- Purpose:
  test whether the existing full weak-rescue ROI split path can bound the
  pathological trace work unit by splitting frame-like ROIs into `320x240`
  tiles before the standard real-quad trace/decode path.
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/manifest_audit_split_grid_320x240_probe_20260603_work`
- Artifact/SHA:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  /
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- UTC:
  `2026-06-03T05:07:08Z`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531 --profile cm5-universal-3000 --weak-rescue-split-full-roi-tile-width 320 --weak-rescue-split-full-roi-tile-height 240 --weak-rescue-split-full-roi-overlap 64`
- Still manifest:
  `/tmp/eidos_manifest_audit_probe_20260603/stills/manifest.csv`

Full-gate result:

- Robot detections:
  `3017`
- Still quality:
  `65 OK / 3 LOW / 0 HIGH / 0 DUPLICATE / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Combined avg/p50/p95/p99/max:
  `1.528 / 1.086 / 2.763 / 10.292 / 18.288 ms`
- Robot avg/p50/p95/p99/max:
  `1.377 / 1.076 / 2.136 / 8.591 / 17.988 ms`
- Stills avg/p50/p95/p99/max:
  `6.063 / 5.467 / 12.945 / 18.288 / 18.288 ms`
- Still LOW rows:
  `cap010` (`29/30`), `cap020` (`12/14`), `cap022` (`18/19`).
- Slowest stills:
  `j3 18.288 ms`, `j2 17.543 ms`, `cap001 13.098 ms`,
  `j4 12.945 ms`, `c3 12.210 ms`, `c9 12.109 ms`,
  `c4 11.446 ms`, `c1 10.982 ms`.

Deep-timing notes:

- The split-grid run is slightly faster than the accepted corrected-manifest
  baseline on combined avg/p50/p95, but not nearly enough to pass the timing
  budget.
- Dominant stills remain trace-bound:
  `j3` weak rescue `18.45 ms`, trace `13.01 ms`; `j2` weak rescue
  `14.70 ms`, trace `10.05 ms`; `cap001` weak rescue `12.17 ms`, trace
  `8.62 ms`; `j4` weak rescue `11.09 ms`, trace `5.38 ms`.
- The deep work counters still report one frame-scale trace ROI for `j3`,
  `j2`, `cap001`, `c3`, and `c9` (`1228800`, `906240`, or `921600` area).
  Treat this as an instrumentation caveat for split-grid runs: the elapsed
  timings are authoritative, but the current counters do not prove tile-level
  trace work was recorded after splitting.

Counter-fixed deep-timing diagnostic:

- Purpose:
  rerun the same `320x240` split-grid diagnostic after fixing the batch weak
  rescue deep counters to merge timing from budgeted serial trace calls and
  pass the deep timing sink into the parallel compact-run trace path.
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/manifest_audit_split_grid_counterfixed_20260603_work`
- Artifact/SHA:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_trace_counter_diag_20260603`
  /
  `e59c0f702273d2da4ffe33e5f56b3aee65f67f82ff38efa325c70ea64a39848b`
- UTC:
  `2026-06-03T05:18:49Z`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_trace_counter_diag_20260603 --profile cm5-universal-3000 --weak-rescue-split-full-roi-tile-width 320 --weak-rescue-split-full-roi-tile-height 240 --weak-rescue-split-full-roi-overlap 64`
- Still manifest:
  `/tmp/eidos_manifest_audit_probe_20260603/stills/manifest.csv`
- Note:
  this is a non-PGO diagnostic binary, so use the stage counters and failure
  class evidence first; do not treat its absolute timing as a production
  replacement for the accepted PGO artifact.

Full-gate result:

- Robot detections:
  `3017`
- Still quality:
  `64 OK / 4 LOW / 0 HIGH / 0 DUPLICATE / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Combined avg/p50/p95/p99/max:
  `1.577 / 1.106 / 3.085 / 10.353 / 24.161 ms`
- Robot avg/p50/p95/p99/max:
  `1.419 / 1.095 / 2.321 / 8.810 / 16.762 ms`
- Stills avg/p50/p95/p99/max:
  `6.329 / 5.544 / 13.890 / 24.161 / 24.161 ms`
- Still LOW rows:
  `j3` (`27/30`), `cap010` (`29/30`), `cap020` (`12/14`),
  `cap022` (`18/19`).
- Slowest stills:
  `j3 24.161 ms`, `j2 17.739 ms`, `cap001 14.340 ms`,
  `cap016 13.890 ms`, `j4 13.227 ms`, `c3 12.705 ms`,
  `c8 12.243 ms`, `c9 11.015 ms`, `c4 10.979 ms`,
  `cap021 10.799 ms`, `cap002 10.435 ms`, `cap010 10.357 ms`.

Counter-fixed deep timing:

- `j3` now records split trace work instead of the stale single full-frame
  counter: weak rescue `23.13 ms`, trace `17.28 ms`, `30` traced ROIs,
  total trace area `2304000`, max trace ROI area `76800`, trigger
  `bright_board_cluster`. This proves the old split-grid counter caveat was
  real for this path, but splitting increased total traced area through
  overlap and did not bound wall time.
- `j2` remains one frame-like trace ROI: weak rescue `14.95 ms`, trace
  `10.46 ms`, `1` traced ROI, trace area `906240`, trigger
  `low_evidence_low_contrast_board`.
- `cap001` remains one full-frame trace ROI: weak rescue `11.86 ms`, trace
  `8.42 ms`, `1` traced ROI, trace area `921600`, trigger
  `close_or_dim_cluster`.
- `c9` remains one full-frame trace ROI: weak rescue `11.40 ms`, trace
  `7.88 ms`, `1` traced ROI, trace area `921600`, trigger
  `sparse_tile_roi_sheet`.
- `c4` remains one full-frame trace ROI: weak rescue `10.09 ms`, trace
  `6.92 ms`, `1` traced ROI, trace area `921600`, trigger
  `close_or_dim_cluster`.
- `j4` is fragmented rather than frame-scale: weak rescue `11.33 ms`, trace
  `5.40 ms`, `42` traced ROIs, total trace area `414471`, max trace ROI area
  `21756`, trigger `many_fragment`.
- `cap010` remains LOW and still traces a large ROI: weak rescue `8.11 ms`,
  trace `3.90 ms`, `1` traced ROI, trace area `662400`, trigger
  `tile_roi_sheet`.

Revised finding:

- The previous split-grid instrumentation caveat is resolved. The corrected
  counters show that explicit grid splitting only affects some full-frame
  paths (`j3`) and can increase trace area through tile overlap; several other
  slow paths (`j2`, `cap001`, `c9`, `c4`) still execute one frame-scale trace
  ROI.
- Mechanical full-ROI splitting is therefore rejected more strongly than
  before: it can make the counters honest, but it does not provide a bounded
  production detector and regresses corrected-manifest quality in this
  diagnostic run.

PGO split-threshold revisit:

- Purpose:
  rerun the previously promising full-ROI split setting (`overlap=160`,
  `min_area=875000`) with the corrected manifest and accepted PGO artifact.
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/manifest_audit_pgo_split_o160_min875k_deep_20260603_work`
- Artifact/SHA:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  /
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- UTC:
  `2026-06-03T05:25:52Z`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531 --profile cm5-universal-3000 --weak-rescue-split-full-roi-overlap 160 --weak-rescue-split-full-roi-min-area 875000`
- Robot input/dictionary:
  `/tmp/eidos_manifest_audit_probe_20260603/input/recording_7d7ca24f_1280x800_gray.raw`
  / `apriltag36h11`
- Still manifest/dictionary:
  `/tmp/eidos_manifest_audit_probe_20260603/stills/manifest.csv` /
  `apriltag16h5`
- Threads:
  `2`

Full-gate result:

- Robot detections:
  `3017`
- Still quality:
  `65 OK / 3 LOW / 0 HIGH / 0 DUP / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Combined avg/p50/p95/p99/max:
  `1.540 / 1.092 / 2.986 / 10.817 / 20.007 ms`
- Robot avg/p50/p95/p99/max:
  `1.385 / 1.081 / 2.232 / 8.681 / 16.815 ms`
- Stills avg/p50/p95/p99/max:
  `6.182 / 5.511 / 13.084 / 20.007 / 20.007 ms`
- Still LOW rows:
  `cap010` (`29/30`, `9.518 ms`), `cap020` (`12/14`, `4.066 ms`),
  `cap022` (`18/19`, `10.707 ms`).
- Slowest stills:
  `j3 20.007 ms`, `j2 15.944 ms`, `cap001 13.383 ms`,
  `j4 13.084 ms`, `c3 12.617 ms`, `c6 12.131 ms`,
  `c8 11.506 ms`, `cap002 11.018 ms`, `c9 11.009 ms`,
  `cap004 10.890 ms`, `c4 10.817 ms`, `cap022 10.707 ms`.

Deep-timing notes:

- This run used the accepted PGO artifact that predates the deep-counter fix
  above, so split ROI counters retain the older instrumentation caveat. Treat
  the full-gate timing and still quality as authoritative; use deep rows only
  to classify the dominant stage.
- `j3`: total `19.85 ms`, weak rescue `18.26 ms`, weak-rescue mask
  `4.02 ms`, proposal `493 us`, trace `12.67 ms`, trigger
  `bright_board_cluster`, added `30`, trace area `1228800`, max trace area
  `1228800`.
- `j2`: total `21.29 ms`, weak rescue `20.35 ms`, mask `3.17 ms`,
  proposal `830 us`, trace `15.70 ms`, trigger
  `low_evidence_low_contrast_board`, added `30`, trace area `906240`.
- `cap001`: total `13.15 ms`, weak rescue `11.74 ms`, mask `1.75 ms`,
  proposal `297.6 us`, trace `8.47 ms`, trigger `close_or_dim_cluster`,
  added `31`, trace area `921600`.
- `j4`: total `13.76 ms`, weak rescue `11.73 ms`, mask `1.56 ms`,
  proposal `1.31 ms`, trace `5.39 ms`, trigger `many_fragment`, `42`
  trace ROIs, total trace area `414471`.
- `c9` and `c4` remain frame-scale trace-bound (`921600` trace area each),
  with trace stages around `6.5 ms`.

Revisit finding:

- The `o160/min875k` split setting preserves the accepted corrected-manifest
  quality (`3017` robot detections, `65 OK / 3 LOW` stills), but it does not
  bound the detector path. Combined p50/p95/max, robot p50/p95, and still
  p50/p95/max all remain outside target.
- The slowest accepted stills are still weak-rescue trace dominated. Lowering
  the split threshold and changing overlap is therefore rejected as a
  production/default route; it closes the old split-threshold branch under the
  corrected manifest.

Verdict:

- Reject as production/default. Explicit grid splitting preserves the same
  quality as the accepted corrected-manifest baseline and is marginally faster,
  but it still leaves still p50/p95/max far outside budget and does not recover
  `cap010` or the edge-clipped `cap020`/`cap022` class.
- The remaining latency problem is not solved by mechanically splitting the
  existing trace work. The detector still needs a cheaper image-derived
  candidate path, or a correctness-preserving way to avoid full weak-rescue
  trace on frames where it is only doing frame-scale recovery work.

Parallel local-mask trace diagnostic:

- Purpose:
  identify which production weak-rescue worker branch owns the remaining
  still tail after the corrected-manifest and split-threshold probes.
- Diagnostic artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_parallel_trace_diag_20260603`
- SHA:
  `dcb227d604d0017804f6bc1312520623ac443868f1e5ced199e565e6b67aa1e4`
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/parallel_trace_debug_20260603_work`
- Command shape:
  `EIDOS_WEAK_RESCUE_DEBUG=1 RAYON_NUM_THREADS=2 video_aruco_component_prefilter_parallel_trace_diag_20260603 --raw-gray <still> --width <w> --height <h> --dictionary apriltag16h5 --profile cm5-universal-3000 --total-only --total-stage-timing --total-deep-stage-timing --require-production-comparable`
- Note:
  these are focused single-still diagnostic runs on a non-PGO binary. Use the
  branch and stage evidence; do not treat the absolute timings as accepted
  production timing.

Observed worker branch:

- The accepted universal profile uses `--roi-quads-parallel`,
  `--roi-quads-local-mask`, `--roi-contour-algorithm suzuki-ccomp`, and
  `--weak-rescue-split-full-roi`.
- The large weak-rescue ROIs therefore enter the parallel `local_mask` branch:
  each worker materializes a local binary mask, then runs CCOMP contour/quad
  extraction over that ROI.
- Decode is cheap on these cases (`<0.13 ms` in the focused runs). The tail is
  the local-mask materialization plus large-ROI contour trace.

Focused evidence:

- `j3`:
  trigger `bright_board_cluster`; premerge weak components include a full-frame
  `0:0:1280:960:469653` component. Split-full-ROI produces
  `0:0:704:960` and `576:0:704:960`.
  - `path=local_mask roi=576:0:704:960 roi_area=675840 trace_size=704x960 materialize_us=1989 trace_us=6727 added=19`
  - `path=local_mask roi=0:0:704:960 roi_area=675840 trace_size=704x960 materialize_us=1809 trace_us=7339 added=20`
  - deep row: detector total `18.42 ms`, weak rescue `16.49 ms`,
    weak mask `5.34 ms`, proposal `482 us`, weak trace `9.17 ms`,
    decode `128 us`, trace ROIs `2`, total trace area `1351680`, max
    trace area `675840`.
- `j2`:
  trigger `low_evidence_low_contrast_board`; weak rescue ROI
  `0:0:944:960`.
  - `path=local_mask roi=0:0:944:960 roi_area=906240 trace_size=944x960 materialize_us=1642 trace_us=9369 added=35`
  - deep row: detector total `16.77 ms`, weak rescue `15.82 ms`,
    weak mask `2.98 ms`, proposal `906 us`, weak trace `11.07 ms`,
    decode `78 us`, trace area `906240`.
- `cap001`:
  trigger `close_or_dim_cluster`; weak rescue ROI `0:0:1280:720`.
  - `path=local_mask roi=0:0:1280:720 roi_area=921600 trace_size=1280x720 materialize_us=2308 trace_us=7659 added=35`
  - deep row: detector total `14.89 ms`, weak rescue `13.51 ms`,
    weak mask `1.62 ms`, proposal `342 us`, weak trace `10.00 ms`,
    decode `100 us`, trace area `921600`.
- `c9`:
  trigger `sparse_tile_roi_sheet`; weak rescue ROI `0:0:1280:720`.
  - `path=local_mask roi=0:0:1280:720 roi_area=921600 trace_size=1280x720 materialize_us=1793 trace_us=7334 added=29`
- `c4`:
  trigger `close_or_dim_cluster` plus `dim_low_offset`; weak rescue ROI
  `0:0:1280:720`.
  - `path=local_mask roi=0:0:1280:720 roi_area=921600 trace_size=1280x720 materialize_us=1572 trace_us=5293 added=23`

Diagnostic finding:

- The first current failure class remains latency/pathological work, not decode
  or ID/corner ambiguity.
- The first failing stage is that full weak rescue reaches CCOMP contour tracing
  before it has bounded real tag candidates. Large merged weak components carry
  real tag evidence, so the old area-cap/drop-giant-component branch is still
  rejected.
- The next implementation route must either decompose large weak components
  into bounded tag-scale contour candidates before `local_mask` trace, or
  replace the local-mask CCOMP pass with a cheaper correctness-preserving trace.
  More full-ROI splitting, simple component boxes, min-rects, and
  run-boundary-only final corners remain rejected by prior evidence.

Low-evidence no-merge probe:

- Purpose:
  test whether the `LowEvidenceLowContrastBoard` branch can avoid the large
  merged trace ROI without applying no-merge globally.
- Diagnostic edit:
  default `rescue.weak_rescue_disable_merge = true` only for
  `WeakRescueKind::LowEvidenceLowContrastBoard` when no explicit
  `--weak-rescue-low-evidence-merge-gap` is supplied.
- Binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_low_evidence_nomerge_20260603`
- SHA:
  `6843a6918c9aa732d67792d9eb4396aa64e134c176d10b9b11c1003e211972a0`
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/low_evidence_nomerge_fullgate_20260603_work`
- UTC:
  `2026-06-03T05:45:08Z`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_low_evidence_nomerge_20260603 --profile cm5-universal-3000`
- Robot input/dictionary:
  `/tmp/eidos_manifest_audit_probe_20260603/input/recording_7d7ca24f_1280x800_gray.raw`
  / `apriltag36h11`
- Still manifest/dictionary:
  `/tmp/eidos_manifest_audit_probe_20260603/stills/manifest.csv` /
  `apriltag16h5`
- Threads:
  `2`

Result:

- Robot detections:
  `3017`
- Still quality:
  `65 OK / 3 LOW / 0 HIGH / 0 DUP / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Combined avg/p50/p95/p99/max:
  `1.549 / 1.104 / 2.979 / 9.940 / 16.724 ms`
- Robot avg/p50/p95/p99/max:
  `1.406 / 1.092 / 2.288 / 8.426 / 16.724 ms`
- Stills avg/p50/p95/p99/max:
  `5.826 / 5.316 / 13.494 / 15.116 / 15.116 ms`
- LOW rows:
  `c8` (`17/18-20`, `5.143 ms`), `cap010` (`29/30`, `9.404 ms`),
  `cap022` (`18/19`, `4.364 ms`).
- Notable movement:
  `j2` improves to `30/30` at `8.583 ms`; `cap020` recovers to `14/14` at
  `3.365 ms`; `c8` regresses from OK to LOW.

Verdict:

- Reject as production/default. The branch-specific no-merge lever is a useful
  partial signal for the `j2`/low-evidence class, but it regresses `c8` and
  leaves the remaining still tail dominated by `j3`, `cap001`, `j4`, and
  `cap021`.
- The diagnostic edit was reverted. Future use of this idea needs a narrower
  image-derived predicate that separates `j2`/`cap020` from the `c8` class
  before disabling weak-rescue ROI merging.

Focused merge-predicate comparison:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/merge_predicate_focus_20260603_work`
- Artifact/SHA:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  /
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- Compared baseline profile with appended `--weak-rescue-disable-merge` on
  `j2`, `c8`, `cap020`, and `cap022`.

| Case | Baseline | No merge | Trigger notes |
| --- | --- | --- | --- |
| `j2` | `30/30`, `17.436 ms`, trace `906240` | `30/30`, `9.774 ms`, trace `385911`, max ROI `17584` | `low_evidence_dim=true`, `low_evidence_low_contrast=true`, no normal ROIs |
| `c8` | `18/18-20`, `10.398 ms`, trace `921600` | `17/18-20`, `6.023 ms`, trace `535870`, max ROI `45924` | same low-evidence trigger, but has 2 normal ROIs |
| `cap020` | `12/14`, `3.809 ms`, trace `204860` | `14/14`, `3.566 ms`, trace `145408`, max ROI `10767` | low-contrast trigger, no normal ROIs |
| `cap022` | `18/19`, `7.977 ms`, trace `558720` | `18/19`, `4.697 ms`, trace `252681`, max ROI `49640` | low-contrast trigger, 2 normal ROIs |

Focused finding:

- The current low-contrast trigger is too broad for a no-merge default. It
  groups a helpful class (`j2`, `cap020`) with a regression class (`c8`) and a
  still-missing class (`cap022`).
- A future conditional no-merge path should key off additional image-derived
  evidence, such as component tiling/geometry or pretrace corner confidence,
  not just `LowEvidenceLowContrastBoard`.

Zero-normal-ROI low-evidence no-merge:

- Purpose:
  apply the no-merge signal only to low-contrast rescues where the normal pass
  produced no ROIs. This is a general image-derived predicate and separates
  the earlier helpful class (`j2`, `cap020`) from the `c8` regression class.
- Source change:
  in `LowEvidenceLowContrastBoard`, keep an explicit
  `--weak-rescue-low-evidence-merge-gap` override; otherwise set
  `weak_rescue_disable_merge` only when `roi_count == 0`.
- Binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_low_evidence_zero_roi_nomerge_20260603`
- SHA:
  `b0084f281d9d4ce5cf34f3af2dc0283c77692f220f2630b643cafbd99e0a62a3`
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/low_evidence_zero_roi_nomerge_fullgate_20260603_work`
- UTC:
  `2026-06-03T05:49:56Z`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_low_evidence_zero_roi_nomerge_20260603 --profile cm5-universal-3000`
- Robot input/dictionary:
  `/tmp/eidos_manifest_audit_probe_20260603/input/recording_7d7ca24f_1280x800_gray.raw`
  / `apriltag36h11`
- Still manifest/dictionary:
  `/tmp/eidos_manifest_audit_probe_20260603/stills/manifest.csv` /
  `apriltag16h5`
- Threads:
  `2`

Full-gate result:

- Robot detections:
  `3017`
- Still quality:
  `66 OK / 2 LOW / 0 HIGH / 0 DUP / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Combined avg/p50/p95/p99/max:
  `1.582 / 1.122 / 3.163 / 10.322 / 17.188 ms`
- Robot avg/p50/p95/p99/max:
  `1.434 / 1.111 / 2.294 / 8.655 / 17.188 ms`
- Stills avg/p50/p95/p99/max:
  `6.017 / 5.394 / 12.494 / 15.029 / 15.029 ms`
- Key still rows:
  `j2 30/30 8.799 ms`, `c8 18/18-20 10.313 ms`,
  `cap020 14/14 3.337 ms`, `cap010 29/30 10.074 ms`,
  `cap022 18/19 8.122 ms`.
- Slowest stills:
  `cap001 15.029 ms`, `j3 14.236 ms`, `j4 14.077 ms`,
  `c4 12.494 ms`, `c3 11.785 ms`, `c2 11.687 ms`,
  `c1 11.586 ms`, `c9 11.096 ms`.

Finding:

- Keep as partial progress. The predicate recovers `cap020` without sacrificing
  robot detections or regressing `c8`, improving corrected-manifest still
  quality from `65 OK / 3 LOW` to `66 OK / 2 LOW`.
- This is not a production-complete detector. Timing remains far outside the
  full-workload target, and the remaining misses are `cap010` and `cap022`.
  The dominant latency class remains full weak-rescue local-mask trace on
  `cap001`, `j3`, `j4`, and the `c*` sheet rows.
- The next failure class to attack is still the pathological weak-rescue trace,
  but the quality-side first miss has narrowed: `cap020` is no longer a
  corrected-manifest miss; `cap010` and `cap022` remain.

Focused debug after zero-normal-ROI no-merge:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/zero_roi_nomerge_focused_debug_20260603_work`
- Binary/SHA:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_low_evidence_zero_roi_nomerge_20260603`
  /
  `b0084f281d9d4ce5cf34f3af2dc0283c77692f220f2630b643cafbd99e0a62a3`
- Command shape:
  `EIDOS_WEAK_RESCUE_DEBUG=1 RAYON_NUM_THREADS=2 video_aruco_component_prefilter_low_evidence_zero_roi_nomerge_20260603 --profile cm5-universal-3000 --total-only --total-stage-timing --total-deep-stage-timing --require-production-comparable`

Remaining quality misses:

- `cap010`: final `29/30`, missing id `22`.
  - Trigger: `tile_roi_sheet`.
  - Weak rescue ROI: `384:0:896:720`.
  - Weak rescue source rows contain ids `0..21,23..29`, never `22`.
  - Deep timing: total `9.202 ms`, weak rescue `8.16 ms`, weak mask
    `1.53 ms`, proposal `629 us`, trace `3.70 ms`, decode `108 us`,
    trace area `662400`.
  - Classification remains `no quad/candidate from weak-rescue trace`.
    Prior dark/blackhat diagnostics prove image evidence exists and id `22`
    can decode from a small ROI, but the promoted dark-weak blackhat branch is
    still rejected as a default because it is too slow and broad.
- `cap022`: final `18/19`, missing id `24`.
  - Trigger: `low_evidence_low_contrast_board`.
  - Weak rescue decodes id `24` from source row with hamming `0`, area
    `8194.5`, min side `86.371`, corners
    `1279:373|1186:380|1178:294|1272:285`.
  - `EIDOS_POSTPROCESS_DEBUG` / `EIDOS_EDGE_CLIPPED_FILTER_CSV` output:
    id `24` survives dedup/near-dedup and is removed by
    `filter_edge_clipped_detections`; reason `border_mean`, one boundary
    corner, border mean `88.000` vs cutoff `80`.
  - Classification remains `dedup/filter removal`, but this is not a safe
    production recovery. Prior overlay review rejected relaxing the edge
    filter because the physical marker corner is clipped by the frame edge,
    so accepting it violates the accurate-corners requirement.

Current slowest timing class:

- `cap001`: total `14.123 ms`, weak rescue trace `9.06 ms`, trace area
  `921600`.
- `j3`: total `14.503 ms`, weak rescue trace `7.76 ms`, split trace area
  `1351680`.
- `j4`: total `14.239 ms`, weak rescue trace `6.16 ms`, `42` trace ROIs,
  total trace area `414471`.
- `c4`, `c3`, `c2`, `c1`, and `c9` remain weak-rescue trace-bound with large
  merged trace areas (`838109..921600` on the focused runs).

Updated next step:

- Do not relax edge-clipped filtering to recover `cap022`; this would improve
  count while breaking the accurate-corners requirement.
- Do not promote the existing dark-weak blackhat path as default; it recovers
  `cap010` but is a hidden expensive auxiliary detector unless bounded and
  integrated into the single production path.
- The next code path should either:
  1. produce a bounded real quad candidate for `cap010` id `22` from the
     existing weak evidence without invoking broad blackhat work, or
  2. reduce/replace the large local-mask contour trace that dominates the
     accepted hard stills.

Zero-normal-ROI PGO verification:

- Purpose:
  make the zero-normal-ROI low-evidence no-merge change production-comparable
  against the accepted corrected-manifest PGO baseline.
- PGO-generate artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_zero_roi_pgo_gen_20260603`
- PGO-generate SHA:
  `a24901bd3cfd96d33f95dfb491c24aafb9dba1b1ff294dbb454a96acfb79690e`
- Training:
  direct CM5 script over the corrected-manifest robot video plus all `68`
  corrected stills, profile `cm5-universal-3000`, no extra detector args,
  `LLVM_PROFILE_FILE` set inside each detector process.
- Profile files:
  `69` `.profraw` files, `62840788` bytes.
- Merged profile:
  `/tmp/eidos_zero_roi_pgo_20260603/zero_roi_20260603.profdata`
- PGO-use artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_zero_roi_pgo_use_20260603`
- PGO-use SHA:
  `96f46714575c15ac2ed5633ba687d102eaf8b62ac27f4568c0eb98c80f1c1d70`
- Full gate output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/zero_roi_pgo_use_fullgate_20260603_work`
- UTC:
  `2026-06-03T06:01:00Z`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_zero_roi_pgo_use_20260603 --profile cm5-universal-3000`
- Robot input/dictionary:
  `/tmp/eidos_manifest_audit_probe_20260603/input/recording_7d7ca24f_1280x800_gray.raw`
  / `apriltag36h11`
- Still manifest/dictionary:
  `/tmp/eidos_manifest_audit_probe_20260603/stills/manifest.csv` /
  `apriltag16h5`
- Threads:
  `2`

PGO-use full-gate result:

- Robot detections:
  `3017`
- Still quality:
  `66 OK / 2 LOW / 0 HIGH / 0 DUP / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Combined avg/p50/p95/p99/max:
  `1.537 / 1.099 / 2.934 / 10.189 / 17.074 ms`
- Robot avg/p50/p95/p99/max:
  `1.391 / 1.089 / 2.172 / 8.735 / 17.074 ms`
- Stills avg/p50/p95/p99/max:
  `5.914 / 5.309 / 11.742 / 14.703 / 14.703 ms`
- Remaining LOW rows:
  `cap010` (`29/30`, missing id `22`, `9.062 ms`) and
  `cap022` (`18/19`, `7.271 ms`).
- Slowest stills:
  `j3 14.703 ms`, `cap001 14.692 ms`, `j4 13.451 ms`,
  `c4 11.742 ms`, `cap021 11.190 ms`, `c3 11.142 ms`,
  `c9 10.999 ms`, `c2 10.768 ms`.

Comparison to accepted corrected-manifest PGO baseline:

- Accepted baseline:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/manifest_audit_accepted_deep_timing_20260603_work`
  with artifact
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  (`ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`).
- Quality improves from `65 OK / 3 LOW` to `66 OK / 2 LOW`; `cap020` is
  recovered without regressing `c8`.
- Still timing improves versus the accepted corrected-manifest PGO baseline:
  avg `6.163 -> 5.914 ms`, p50 `5.446 -> 5.309 ms`,
  p95 `13.094 -> 11.742 ms`, max `19.165 -> 14.703 ms`.
- Robot timing remains in the same failing range; p50 is roughly flat/slightly
  better (`1.093 -> 1.089 ms`), while p95 is worse in this run
  (`2.098 -> 2.172 ms`). Combined p95 also remains outside budget.

PGO verdict:

- Keep as partial production-path progress. It is a single-profile, no-extra-arg
  change with full provenance, improves corrected still quality, and improves
  the still tail against the accepted corrected-manifest PGO baseline.
- Do not mark production complete. The full-workload p50/p95 targets are still
  missed, robot p95 is still high, and the remaining first failure classes are
  unchanged: `cap010` no-quad/candidate and weak-rescue local-mask trace
  latency.

Zero-normal-ROI PGO plus trace-guard diagnostic:

- Purpose:
  test whether the existing weak-rescue trace-skip guards still provide a
  useful bounded-latency tradeoff after the zero-normal-ROI no-merge recovery.
- Artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_zero_roi_pgo_use_20260603`
- Artifact SHA:
  `96f46714575c15ac2ed5633ba687d102eaf8b62ac27f4568c0eb98c80f1c1d70`
- Full gate output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/zero_roi_pgo_robotguard3_fullgate_20260603_work`
- UTC:
  `2026-06-03T06:05:17Z`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_zero_roi_pgo_use_20260603 --profile cm5-universal-3000 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-fragmented-trace --weak-rescue-skip-low-evidence-trace-when-detected`
- Robot/still inputs:
  corrected manifest base `/tmp/eidos_manifest_audit_probe_20260603`,
  robot dictionary `apriltag36h11`, still dictionary `apriltag16h5`.
- Threads:
  `2`

Guard run result:

- Robot detections:
  `3017`
- Still quality:
  `65 OK / 3 LOW / 0 HIGH / 0 DUP / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Combined avg/p50/p95/p99/max:
  `1.458 / 1.101 / 3.066 / 8.019 / 16.467 ms`
- Robot avg/p50/p95/p99/max:
  `1.311 / 1.088 / 2.222 / 5.200 / 7.610 ms`
- Stills avg/p50/p95/p99/max:
  `5.877 / 5.486 / 11.615 / 16.467 / 16.467 ms`
- LOW rows:
  `cap010` (`29/30`, missing id `22`, `9.507 ms`),
  `cap020` (`10/14`, `2.607 ms`), and `cap022` (`18/19`, `7.358 ms`).

Comparison to zero-normal-ROI PGO baseline:

- The guard flags improve robot tail timing: max `17.074 -> 7.610 ms`, p99
  `8.735 -> 5.200 ms`, and avg `1.391 -> 1.311 ms`.
- They regress still quality from `66 OK / 2 LOW` to `65 OK / 3 LOW` by
  reintroducing the `cap020` miss that zero-normal-ROI no-merge recovered.
- Combined p50/p95 still fail (`1.101 / 3.066 ms`), and robot p95 regresses
  slightly (`2.172 -> 2.222 ms`) despite the better max/p99.

Guard verdict:

- Reject as a production/default composition for the zero-normal-ROI branch.
  The flags are useful evidence that skipping some robot weak-rescue trace work
  can reduce max/p99 latency, but the composition loses corrected-manifest
  still recall and still misses the p50/p95 budgets.
- Keep the no-extra-arg zero-normal-ROI PGO artifact as the better current
  branch. The next timing move still needs to reduce the large local-mask trace
  cost without skipping the `cap020`-class low-evidence still recovery.

Zero-normal-ROI PGO plus dictionary-limited robot trace guards:

- Purpose:
  isolate the two trace-skip guards that are limited to the robot dictionary
  (`apriltag36h11`) and omit
  `--weak-rescue-skip-low-evidence-fragmented-trace`, which can affect
  AprilTag16h5 stills.
- Artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_zero_roi_pgo_use_20260603`
- Artifact SHA:
  `96f46714575c15ac2ed5633ba687d102eaf8b62ac27f4568c0eb98c80f1c1d70`
- Full gate output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/zero_roi_pgo_robot_only_guards_fullgate_20260603_work`
- UTC:
  `2026-06-03T06:06:41Z`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_zero_roi_pgo_use_20260603 --profile cm5-universal-3000 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-trace-when-detected`
- Robot/still inputs:
  corrected manifest base `/tmp/eidos_manifest_audit_probe_20260603`,
  robot dictionary `apriltag36h11`, still dictionary `apriltag16h5`.
- Threads:
  `2`

Robot-only guard result:

- Robot detections:
  `3017`
- Still quality:
  `66 OK / 2 LOW / 0 HIGH / 0 DUP / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Combined avg/p50/p95/p99/max:
  `1.457 / 1.099 / 3.101 / 8.468 / 16.225 ms`
- Robot avg/p50/p95/p99/max:
  `1.307 / 1.091 / 2.129 / 5.174 / 11.017 ms`
- Stills avg/p50/p95/p99/max:
  `5.952 / 5.323 / 12.128 / 16.225 / 16.225 ms`
- LOW rows:
  `cap010` (`29/30`, missing id `22`, `8.510 ms`) and
  `cap022` (`18/19`, `7.513 ms`).

Comparison to zero-normal-ROI PGO baseline:

- Quality is preserved at `66 OK / 2 LOW`; the `cap020` recovery remains OK.
- Robot timing improves: avg `1.391 -> 1.307 ms`, p95 `2.172 -> 2.129 ms`,
  p99 `8.735 -> 5.174 ms`, max `17.074 -> 11.017 ms`.
- Combined avg improves and passes (`1.537 -> 1.457 ms`), but combined p50/p95
  still fail (`1.099 / 3.101 ms`).
- Still p95/max regress (`11.742 -> 12.128 ms`,
  `14.703 -> 16.225 ms`), so this does not reduce the hard-still trace-bound
  class.

Robot-only guard verdict:

- Keep as a useful robot-latency diagnostic and possible profile-specific
  safety valve: it preserves corrected still quality while reducing robot
  p99/max.
- Do not mark complete or replace the no-extra-arg zero-normal-ROI PGO baseline
  as the primary accepted branch. It still misses p50/p95 and does not solve
  the first hard-still latency class.

Compact-run CCOMP fallback diagnostic:

- Purpose:
  explain why the existing compact-run-band CCOMP fast path falls back to
  local-mask tracing on large weak-rescue ROIs.
- Diagnostic artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_compact_fallback_diag_20260603`
- Diagnostic SHA:
  `745736f94c7f20240a8d9e4c47a8bf941ab416e7ab9fd6bbe7f39f48ce60fd39`
- Focused output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/compact_fallback_diag_20260603_work`
- Finding:
  large weak-rescue ROIs attempt `compact_run_bands`, but the contour path
  returns
  `invalid frame descriptor: compact-run suzuki-ccomp exceeded u8 label capacity`
  and the detector falls back to `local_mask`.
- Examples:
  `j3` split ROIs `0:0:704:960` and `576:0:704:960`, `cap001`
  `0:0:1280:720`, `c4` `0:0:1280:720`, and `c8` `0:0:1280:720`.

Compact-run i16 retry diagnostic:

- Purpose:
  test whether retrying the compact-run-band CCOMP path with i16 labels after
  u8 overflow avoids local-mask materialization and improves hard-still timing.
- Diagnostic artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_compact_i16_retry_20260603`
- Diagnostic SHA:
  `354eedc668f2995a263a64142ee05b25ba4d0ac447326a8e7748ce5941d6ff17`
- Focused output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/compact_i16_retry_focus_20260603_work`
- Result:
  the path switches from `local_mask` to `compact_run_bands` and preserves the
  focused detection counts, but large-ROI trace time is worse, because the path
  pays the failed u8 compact-run pass before the i16 retry.
- Focused examples:
  `j3` split ROIs trace at `7.600 ms` and `9.069 ms`;
  `cap001` full-frame ROI traces at `8.732 ms`; `c4` full-frame ROI traces at
  `8.419 ms`; `c8` full-frame ROI traces at `7.146 ms`; `cap022`
  `504:0:776:720` traces at `4.126 ms`.
- Comparison to local-mask diagnostic:
  local-mask trace was lower on the same class (`cap001` `7.571 ms`, `c4`
  `5.306 ms`, `c8` `6.086 ms`) even before counting the removed materialization
  separately.

Compact-run i16 verdict:

- Reject as a production timing fix. It confirms the fallback cause and proves
  an i16 compact-run retry can preserve candidate quality, but the retry is not
  cheaper than the current local-mask fallback on the hard stills.
- Do not keep the behavior change in source. A useful future contour fix would
  need to choose the label width before tracing, avoiding the failed u8 pass,
  or otherwise reduce the full-frame trace area before CCOMP.

Direct compact-run i16 label-selection diagnostic:

- Purpose:
  test the future-fix hypothesis from the rejected i16 retry: choose i16 before
  tracing large compact-run CCOMP ROIs, avoiding the failed u8 pass and avoiding
  local-mask materialization.
- Source behavior under test:
  compact-run CCOMP used direct i16 labels for ROIs with area `>= 500000`
  pixels; smaller ROIs kept the existing u8 compact-run path.
- Focused diagnostic artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_compact_i16_direct_20260603`
- Focused diagnostic SHA:
  `347a4a86459681e757f105b2f20dfc429ced01362aafa1c996c43db4ec39bc01`
- Focused output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/compact_i16_direct_focus_20260603_work`
- Focused result:
  counts were preserved on `j3`, `cap001`, `j4`, `c4`, `c8`, `cap010`,
  `cap020`, and `cap022`.
- Focused trace examples:
  `j3` split ROIs `7.934 ms` and `7.956 ms`; `cap001` full-frame ROI
  `6.931 ms`; `c4` full-frame ROI `7.096 ms`; `c8` full-frame ROI
  `5.821 ms`; `cap022` `504:0:776:720` ROI `3.493 ms`.
- Focused interpretation:
  direct i16 is better than local-mask total on several hard stills because it
  removes materialization and the failed u8 retry. It is still not universally
  faster (`c4` regresses versus the prior local-mask trace+materialize total).

Direct compact-run i16 non-PGO full gate:

- Artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_compact_i16_direct_20260603`
- SHA:
  `347a4a86459681e757f105b2f20dfc429ced01362aafa1c996c43db4ec39bc01`
- Full gate output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/compact_i16_direct_fullgate_20260603_work`
- UTC:
  `2026-06-03T06:20:06Z`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_compact_i16_direct_20260603 --profile cm5-universal-3000`
- Result:
  robot detections `3017`, still quality
  `66 OK / 2 LOW / 0 HIGH / 0 DUP / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`.
- Combined avg/p50/p95/p99/max:
  `1.549 / 1.102 / 3.054 / 10.050 / 15.241 ms`
- Robot avg/p50/p95/p99/max:
  `1.409 / 1.091 / 2.317 / 8.575 / 15.241 ms`
- Stills avg/p50/p95/p99/max:
  `5.724 / 5.360 / 11.577 / 13.703 / 13.703 ms`

Direct compact-run i16 PGO verification:

- PGO-generate artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_compact_i16_direct_pgo_gen_20260603`
- PGO-generate SHA:
  `ece65e30f4d7d99cc80e30c29a5e456a5ea19c43534a2bbedca2c432007a8e2f`
- Training:
  direct CM5 script over corrected-manifest robot video plus all `68`
  corrected stills, profile `cm5-universal-3000`, no extra detector args,
  `LLVM_PROFILE_FILE` set inside each detector process.
- Profile files:
  `69` `.profraw` files, local profile directory size `61M`.
- Merged profile:
  `/tmp/eidos_compact_i16_direct_pgo_20260603/compact_i16_direct_20260603.profdata`
- PGO-use artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_compact_i16_direct_pgo_use_20260603`
- PGO-use SHA:
  `4dbd783c83e846d9bb9b717653070c76df1a7046da2ca775da03ddfcf9685712`
- Full gate output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/compact_i16_direct_pgo_use_fullgate_20260603_work`
- UTC:
  `2026-06-03T06:25:17Z`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_compact_i16_direct_pgo_use_20260603 --profile cm5-universal-3000`
- Result:
  robot detections `3017`, still quality
  `66 OK / 2 LOW / 0 HIGH / 0 DUP / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`.
- Combined avg/p50/p95/p99/max:
  `1.549 / 1.122 / 3.039 / 9.608 / 14.876 ms`
- Robot avg/p50/p95/p99/max:
  `1.416 / 1.112 / 2.228 / 9.059 / 14.876 ms`
- Stills avg/p50/p95/p99/max:
  `5.520 / 5.147 / 11.384 / 13.719 / 13.719 ms`
- Remaining LOW rows:
  `cap010` (`29/30`, missing id `22`, `9.308 ms`) and
  `cap022` (`18/19`, `6.585 ms`).

Direct compact-run i16 plus dictionary-limited robot trace guards:

- Full gate output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/compact_i16_direct_pgo_robot_only_guards_fullgate_20260603_work`
- UTC:
  `2026-06-03T06:25:52Z`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_compact_i16_direct_pgo_use_20260603 --profile cm5-universal-3000 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-trace-when-detected`
- Result:
  robot detections `3017`, still quality
  `66 OK / 2 LOW / 0 HIGH / 0 DUP / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`.
- Combined avg/p50/p95/p99/max:
  `1.456 / 1.109 / 3.027 / 7.665 / 13.545 ms`
- Robot avg/p50/p95/p99/max:
  `1.319 / 1.101 / 2.159 / 5.232 / 11.241 ms`
- Stills avg/p50/p95/p99/max:
  `5.579 / 5.301 / 11.167 / 13.545 / 13.545 ms`

Direct compact-run i16 verdict:

- Reject as a replacement for the current zero-normal-ROI PGO branch. It
  improves the still tail and preserves the `cap020` recovery, but robot
  p50/p95 remain worse than the zero-normal-ROI PGO baseline and still miss the
  global p50/p95 budgets.
- The robot-only trace guards compose with direct i16 and restore combined avg,
  but they still fail p50/p95 and do not make this production-complete.
- Do not leave the direct-i16 threshold as a global contour behavior in source.
  The evidence supports a future scoped implementation, likely detector/profile
  controlled, so the hard-still benefit can be applied without silently
  regressing the robot path.

Dark-selector top-1 diagnostic:

- Purpose:
  test whether the edge-ranked dark selector can recover the `cap010` no-quad
  miss with lower selector overhead by avoiding the default single-ROI
  candidate sort/allocation path.
- Source change:
  `tile_ring_blackhat_rois` now keeps the best candidate during the scan when
  `max_rois == 1`, while preserving the same comparator and existing multi-ROI
  behavior.
- Artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_blackhat_top1_only_20260603`
- Artifact SHA:
  `e3c50e3a6d0ce5b42f4009fbd14d3f334ffbe2da8ac6cc5ef9e50211db12cf91`

Focused still result:

- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_blackhat_top1_only_20260603 --profile cm5-universal-3000 --dark-weak-blackhat --dark-weak-blackhat-stat-gate --dark-weak-blackhat-min-sampled-pixels 2500 --dark-weak-blackhat-stat-gate-variance-min 6000 --dark-weak-blackhat-stat-gate-bright-x1000-min 100`
- `cap010` selector:
  `candidates=1146`, selected `708:380:96:96`, `selector_us=570`.
- Recovery:
  real blackhat ROI + quad/decode produced `ids=22`, preserving the same
  image-derived recovery as the previous selector.
- Comparison:
  previous focused selector was about `698 us`; top-1 saved roughly `150 us`
  but did not change the selected ROI or enough total timing to make the path
  production-ready.

Top-1 plus dictionary-limited robot trace guards:

- Full gate output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/blackhat_top1_only_robot_only_guards_fullgate_20260603_work`
- UTC:
  `2026-06-03T06:42:15Z`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_blackhat_top1_only_20260603 --profile cm5-universal-3000 --dark-weak-blackhat --dark-weak-blackhat-stat-gate --dark-weak-blackhat-min-sampled-pixels 2500 --dark-weak-blackhat-stat-gate-variance-min 6000 --dark-weak-blackhat-stat-gate-bright-x1000-min 100 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-trace-when-detected`
- Robot detections:
  `3017`
- Still quality:
  `67 OK / 1 LOW / 0 HIGH / 0 DUP / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Remaining LOW row:
  `cap022` (`18/19`, edge-clipped partial-corner class).
- Combined avg/p50/p95/p99/max:
  `1.490 / 1.096 / 3.170 / 8.266 / 19.344 ms`
- Robot avg/p50/p95/p99/max:
  `1.334 / 1.084 / 2.365 / 5.325 / 10.848 ms`
- Stills avg/p50/p95/p99/max:
  `6.173 / 5.460 / 13.255 / 19.344 / 19.344 ms`

Top-1 verdict:

- Keep only as diagnostic evidence for the dark selector implementation. It is
  the best corrected-manifest still quality seen so far (`cap010` and `cap020`
  both recovered, with only the clipped `cap022` row left), but it relies on
  extra detector args and misses the p50/p95 timing budgets by a wide margin.
- Do not promote this as the production/default path. The remaining hard work is
  still bounded latency in the weak-rescue/local-trace class; the top-1 selector
  optimization is too small to change the full-workload verdict.

Budgeted trace ordering diagnostic:

- Purpose:
  test whether the existing `--weak-rescue-trace-budget-*` path can bound the
  weak-rescue trace stage if budget tiles are processed in image-evidence order
  rather than scan order.
- Temporary artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_budget_trace_ranked_20260603`
- Temporary artifact SHA:
  `ed0809fbdfe0b8d3707c4851e5273d5800b7b1ead122280836c8c1f497fdac3c`
- Focused command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_budget_trace_ranked_20260603 --profile cm5-universal-3000 --dark-weak-blackhat --dark-weak-blackhat-stat-gate --dark-weak-blackhat-min-sampled-pixels 2500 --dark-weak-blackhat-stat-gate-variance-min 6000 --dark-weak-blackhat-stat-gate-bright-x1000-min 100 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-trace-when-detected --weak-rescue-trace-budget-us 1600 --weak-rescue-trace-budget-tile-width 320 --weak-rescue-trace-budget-tile-height 240 --weak-rescue-trace-budget-tile-overlap 64`
- Focused result:
  `j3` dropped to `2` detections (`expected 30`), `j4` to `9`
  (`expected 30`), `cap001` to `10` (`expected 30`), `c3` to `5`
  (`expected 18-20`), and `cap010` to `24` (`expected 30`).
- Timing effect:
  trace time was reduced to roughly `2-3 ms` on the probed stills, but the
  recovered detections were not preserved.

Budgeted trace ordering verdict:

- Reject and do not leave in source. Ordering budget tiles by weak-mask
  foreground pixels is still too crude: it caps work by skipping real tags, so it
  violates the correct-detection requirement even though it reduces trace time.
- This reinforces the current failure classification: the next viable fix needs
  a smaller real quad-generation path, not time-bounded partial tracing of large
  board/cluster ROIs.

Projected tile-component trace diagnostic:

- Purpose:
  test whether tile-proposal weak-rescue components can seed smaller projected
  ROIs that are still processed by normal contour extraction + decode, then skip
  the expensive full weak-rescue trace only after reaching a conservative
  detection threshold.
- Temporary source change:
  allowed the existing `--weak-rescue-component-project-trace-rois` branch to run
  while `tile_roi_proposal` is active, using the tile-proposal components as the
  project source. This change was reverted after the focused probe.
- Temporary artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_project_trace_tile_diag_20260603`
- Temporary artifact SHA:
  `26078364b63c73318262b002b4a81e55c75e9fbd90f1d47c8312a59ef3485507`
- Focused command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_project_trace_tile_diag_20260603 --profile cm5-universal-3000 --dark-weak-blackhat --dark-weak-blackhat-stat-gate --dark-weak-blackhat-min-sampled-pixels 2500 --dark-weak-blackhat-stat-gate-variance-min 6000 --dark-weak-blackhat-stat-gate-bright-x1000-min 100 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-trace-when-detected --weak-rescue-component-project-trace-rois --weak-rescue-component-project-skip-full-min-detections <expected-min>`
- Focused result:
  `j3` stayed at `30` detections but total worsened to `18.14 ms`
  (`weak_rescue_trace=10.44 ms`, trace area `1,351,680`); `j4` stayed at
  `30` but total worsened to `19.90 ms` with `14.17 ms` proposal work; `cap001`
  stayed at `30` but total was `15.40 ms`; `c3/c4/c9/cap021` remained OK but
  were `14.21-17.33 ms`.
- Timing effect:
  projected tile ROIs did not meaningfully reduce traced area. On several
  frames they increased proposal time by `10-14 ms`, because many tile
  components expanded into projected trace ROIs.

Projected tile-component trace verdict:

- Reject and do not leave in source. This is production-compatible in the sense
  that accepted detections still came from real contour extraction + decode, but
  the ROI generator is too broad and makes the slow still class slower.
- This also rules out simply enabling existing projected component trace under
  tile proposals. A viable version would need a tighter evidence-ranked seed
  generator before trace, not a blanket projection of all tile components.

Kind-aware lower full-ROI split threshold:

- Purpose:
  lower the universal profile full-frame weak-rescue split threshold from
  `1,000,000` to `500,000` pixels so 1280x720 full-frame rescue ROIs are split
  into two overlapped halves, while avoiding the focused regression seen on
  `TileRoiSheet` rescues such as `cap021`.
- Source change:
  `CM5_UNIVERSAL_3000_PROFILE` now sets
  `--weak-rescue-split-full-roi-min-area 500000`, and the weak-rescue split call
  is skipped when `weak_rescue_plan.kind == TileRoiSheet`.
- Artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_split500_not_tile_20260603`
- Artifact SHA:
  `0731ff53c3c20408d10d8b37beceda4dca97ab4a16e00f5828b7fd1d140a1672`

Global split-500k diagnostic before the kind guard:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/split500_blackhat_robot_guards_fullgate_20260603_work`
- Command shape:
  `video_aruco_component_prefilter_blackhat_top1_only_20260603 --profile cm5-universal-3000 --dark-weak-blackhat --dark-weak-blackhat-stat-gate --dark-weak-blackhat-min-sampled-pixels 2500 --dark-weak-blackhat-stat-gate-variance-min 6000 --dark-weak-blackhat-stat-gate-bright-x1000-min 100 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-trace-when-detected --weak-rescue-split-full-roi-min-area 500000`
- Result:
  robot `3017`, stills `67 OK / 1 LOW`, combined
  `1.509 / 1.133 / 3.224 / 8.591 / 14.687 ms`, robot
  `1.362 / 1.120 / 2.451 / 5.266 / 10.393 ms`, stills
  `5.906 / 5.595 / 12.138 / 14.687 / 14.687 ms`.
- Verdict:
  useful still tail reduction, but robot p50/p95 and combined average regressed
  too much. This motivated the `TileRoiSheet` guard rather than global promotion.

Kind-aware split-500k full gate:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/split500_not_tile_blackhat_robot_guards_fullgate_20260603_work`
- UTC:
  `2026-06-03T07:02:10Z`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_split500_not_tile_20260603 --profile cm5-universal-3000 --dark-weak-blackhat --dark-weak-blackhat-stat-gate --dark-weak-blackhat-min-sampled-pixels 2500 --dark-weak-blackhat-stat-gate-variance-min 6000 --dark-weak-blackhat-stat-gate-bright-x1000-min 100 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-trace-when-detected`
- Robot detections:
  `3017`
- Still quality:
  `67 OK / 1 LOW / 0 HIGH / 0 DUP / 0 LOW_UNIQUE / 0 ID_MISMATCH / 0 OTHER`
- Remaining LOW row:
  `cap022` (`18/19`, edge-clipped partial-corner class).
- Combined avg/p50/p95/p99/max:
  `1.462 / 1.098 / 2.992 / 8.302 / 19.077 ms`
- Robot avg/p50/p95/p99/max:
  `1.317 / 1.087 / 2.251 / 5.127 / 11.380 ms`
- Stills avg/p50/p95/p99/max:
  `5.801 / 5.527 / 12.279 / 19.077 / 19.077 ms`

Kind-aware split-500k verdict:

- Keep as partial progress, not as complete production acceptance. Compared with
  the top-1 blackhat diagnostic full gate, it improves combined average
  (`1.462 ms` vs `1.490 ms`), combined P95 (`2.992 ms` vs `3.170 ms`), robot
  average/P95 (`1.317/2.251 ms` vs `1.334/2.365 ms`), and still average/P50/P95
  (`5.801/5.527/12.279 ms` vs `6.173/5.460/13.255 ms` with mixed P50).
- It still misses the hard p50/p95 latency requirements and leaves the clipped
  `cap022` LOW. The remaining latency is still in weak-rescue trace/proposal,
  especially large j-frame and full-frame rescue classes.

Kind-aware split-500k plus low-evidence fragmented trace skip:

- Purpose:
  retest the tempting robot-tail guard after the retained split-500k kind guard.
  The extra flag skips fragmented `LowEvidenceLowContrastBoard` full trace
  when the proposed ROIs are numerous and small.
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/split500_not_tile_lowfrag_skip_fullgate_20260603_work`
- UTC:
  `2026-06-03T07:43:29Z`
- Artifact/SHA:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_split500_not_tile_20260603`
  /
  `0731ff53c3c20408d10d8b37beceda4dca97ab4a16e00f5828b7fd1d140a1672`
- Command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_split500_not_tile_20260603 --profile cm5-universal-3000 --dark-weak-blackhat --dark-weak-blackhat-stat-gate --dark-weak-blackhat-min-sampled-pixels 2500 --dark-weak-blackhat-stat-gate-variance-min 6000 --dark-weak-blackhat-stat-gate-bright-x1000-min 100 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-trace-when-detected --weak-rescue-skip-low-evidence-fragmented-trace`
- Result:
  robot detections stayed `3017`, and timing improved in several headline
  fields: combined `1.434 / 1.083 / 2.947 / 8.058 / 15.291 ms`, robot
  `1.293 / 1.075 / 2.264 / 5.016 / 7.970 ms`, stills
  `5.668 / 5.460 / 10.905 / 15.291 / 15.291 ms`.
- Quality regression:
  still quality dropped to `66 OK / 2 LOW`. `cap020` regressed to `10/14`, and
  `cap022` stayed LOW at `18/19`.
- Verdict:
  reject as a production/default composition. The flag is useful evidence that
  some low-evidence robot trace is wasted, but it skips real AprilTag16h5 still
  recovery work and loses the corrected-manifest `cap020` case.

Lower split threshold/frame-fraction focused diagnostic:

- Purpose:
  test whether the retained kind-aware full-ROI split can be made useful for
  the robot low-evidence tail and large still weak-rescue ROIs without changing
  the final contour/corner/decode path.
- Artifact/SHA:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_split500_not_tile_20260603`
  /
  `0731ff53c3c20408d10d8b37beceda4dca97ab4a16e00f5828b7fd1d140a1672`
- Focused command shape:
  `video_aruco_component_prefilter_split500_not_tile_20260603 --profile cm5-universal-3000 --dark-weak-blackhat --dark-weak-blackhat-stat-gate --dark-weak-blackhat-min-sampled-pixels 2500 --dark-weak-blackhat-stat-gate-variance-min 6000 --dark-weak-blackhat-stat-gate-bright-x1000-min 100 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-trace-when-detected` plus overrides for
  `--weak-rescue-split-full-roi-min-area` (`300000`, `200000`) and then
  `--weak-rescue-split-full-roi-min-width-percent/height-percent` (`50`, `40`).
- Focused result:
  lowering only the area threshold did not change the traced ROI geometry in
  the sampled slow frames/stills. Lowering the width/height fraction split
  `cap022` from one `504:0:776:720` ROI into two `452x720` ROIs and reduced
  that focused trace from roughly `7.67 ms` to `2.86-3.59 ms`, but it did not
  split the dominant half-frame and sheet cases (`j3`, `cap001`, `c2`, `c3`,
  `c8`, `cap021`) and timing remained mixed. Some sampled robot frames improved
  while others regressed materially (`frame 527` worsened at the `50%` setting).
- Verdict:
  reject as a production/default direction without a better split criterion.
  This preserves real contour/decode, but the current full-ROI split guard does
  not touch the main large half-frame still class and is too noisy on robot
  frames. A useful split needs to be derived from actual weak evidence geometry,
  not just frame-relative ROI size.

Density-tile normal-contour pretrace diagnostic:

- Purpose:
  test the evidence-derived split direction suggested by contour-origin rows.
  The contour-origin diagnostic showed accepted weak-rescue quads occupy compact
  contour boxes inside the giant trace ROIs: for example `j3` used `39`
  contour candidates whose summed bounding-box area was about `194k` pixels
  inside `1.35M` pixels of half-frame trace ROIs; `cap021` used `30` compact
  contours totaling about `132k` pixels inside a full `1280x720` ROI; `cap022`
  used `20` compact contours totaling about `164k` pixels inside `558k` pixels
  of trace ROI.
- Temporary source change:
  added an opt-in `--weak-rescue-density-tile-trace-rois` diagnostic that
  collected existing density-ranked weak-mask tiles, ran the normal
  contour/corner/decode path on those tiles, and skipped full trace only when a
  configured postprocessed detection floor was met. The final detections still
  came from real contour extraction and decode, not boundary boxes.
- Temporary artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_density_tile_trace_diag_20260603`
- Temporary artifact SHA:
  `757787d7578c82f2d7bfc768fe477a17fb4dda157c33bf9e9ffe2db4d260f267`
- Focused command shape:
  `video_aruco_component_prefilter_density_tile_trace_diag_20260603 --profile cm5-universal-3000 --dark-weak-blackhat --dark-weak-blackhat-stat-gate --dark-weak-blackhat-min-sampled-pixels 2500 --dark-weak-blackhat-stat-gate-variance-min 6000 --dark-weak-blackhat-stat-gate-bright-x1000-min 100 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-trace-when-detected --weak-rescue-density-tile-trace-rois --weak-rescue-density-tile-trace-skip-full-min-detections <n> --weak-rescue-component-boundary-density-tile-* ...`
- Focused result:
  rejected. Tight density-tile trace was not tight enough and added large
  overhead. With `160x160/48`, density `80..900`, max `80`, floor `18`, `j3`
  skipped full trace but only produced `16` detections and took `28.11 ms`;
  `cap001` skipped full trace with only `23` detections and took `17.46 ms`.
  `c2`, `c3`, and `c8` did not skip and regressed to roughly `19-23 ms`
  because pretrace overhead was added before the normal full trace. Larger
  `192/224` tile settings recovered more IDs in some cases but still produced
  incomplete boards and `20-31 ms` totals.
- Verdict:
  reject and remove from retained source. The contour-origin evidence is useful:
  compact real contour boxes exist. But density-ranked rectangular tiles are too
  blunt as trace seeds; they either miss real tags or trace more total area than
  the current large-ROI path. The next viable version needs component/contour
  seed generation close to the actual compact boxes, not a generic density tile
  sweep.

Serial trace for small weak-rescue ROI counts diagnostic:

- Purpose:
  test whether the parallel compact-run trace path is hurting cases with only
  one or two large weak-rescue ROIs. The diagnostic forced weak-rescue full
  trace to use the serial trace path unless `trace_rois.len() > 2`.
- Temporary artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_serial_small_trace_20260603`
- Temporary artifact SHA:
  `65a050294d70992490889c20e597aeadfd41cee60af7a012bb61961c1b3725f2`
- Focused command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_serial_small_trace_20260603 --profile cm5-universal-3000 --dark-weak-blackhat --dark-weak-blackhat-stat-gate --dark-weak-blackhat-min-sampled-pixels 2500 --dark-weak-blackhat-stat-gate-variance-min 6000 --dark-weak-blackhat-stat-gate-bright-x1000-min 100 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-trace-when-detected`
- Focused result:
  counts stayed acceptable on the probed stills, but latency regressed:
  `j3` `17.65 ms` total / `10.54 ms` trace, `cap001` `16.98 ms` total /
  `12.12 ms` trace, `c3` `10.38 ms` total / `6.04 ms` trace, `c2`
  `10.28 ms` total / `6.26 ms` trace. Multi-ROI `j4` was similar
  (`13.54 ms` total / `5.65 ms` trace), because it still used the parallel path.
- Verdict:
  reject and do not leave in source. Parallel compact-run trace is not the
  source of the large full-frame regression; the serial path is materially
  slower on the worst one/two-ROI rescue cases.

Full-frame rescue grid-split diagnostics:

- Purpose:
  test whether the existing
  `--weak-rescue-split-full-roi-tile-width/height/overlap` grid split can bound
  full-frame weak-rescue trace by replacing two wide half-frame ROIs with smaller
  trace tiles. This still uses normal contour extraction + decode.
- Artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_split500_not_tile_20260603`
- Artifact SHA:
  `0731ff53c3c20408d10d8b37beceda4dca97ab4a16e00f5828b7fd1d140a1672`
- Focused command shape:
  `video_aruco_component_prefilter_split500_not_tile_20260603 --profile cm5-universal-3000 --dark-weak-blackhat --dark-weak-blackhat-stat-gate --dark-weak-blackhat-min-sampled-pixels 2500 --dark-weak-blackhat-stat-gate-variance-min 6000 --dark-weak-blackhat-stat-gate-bright-x1000-min 100 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-trace-when-detected --weak-rescue-split-full-roi-tile-width <w> --weak-rescue-split-full-roi-tile-height <h> --weak-rescue-split-full-roi-overlap <o>`
- `384x360 overlap 96` focused result:
  `j3` stayed at `30` detections but worsened to `22.75 ms` total /
  `15.44 ms` trace with `2,764,800` trace area; `cap001` dropped to `29`
  detections and worsened to `19.97 ms`; `c3` dropped to `17` detections and
  worsened to `14.90 ms`.
- `512x360 overlap 32` focused result:
  `j3` dropped to `27` detections with `17.06 ms` total / `10.37 ms` trace;
  `cap001` dropped to `26` detections with `16.24 ms` total / `11.01 ms`
  trace; `c3` dropped to `16` detections with `12.52 ms` total / `7.77 ms`
  trace.
- Verdict:
  reject. Grid-splitting full-frame rescue ROIs increases total traced area
  because overlap is paid repeatedly, and lower overlap loses tags on tile
  boundaries. This is not a viable bounded-latency fix for the full-frame rescue
  class.

Trace-stage classification after these diagnostics:

- For full-frame still rescues, detailed serial diagnostics show contour raster
  following dominates trace:
  `j3` two half-frame ROIs spent about `4.5-4.6 ms` each in raster follow
  (`37/33` contours, `11-12k` points), while filtering was only
  `155-236 us` per ROI. `cap001` showed the same pattern at smaller scale:
  `2.7-2.9 ms` raster follow per half-frame ROI, `195-229 us` filtering.
- The first failing class remains latency/pathological work in weak-rescue
  full-frame trace. The current evidence points to reducing raster-follow work
  itself or generating tighter real trace seeds, not changing parallelism or
  splitting the full-frame ROI into a regular grid.

Link-runs contour algorithm diagnostic:

- Purpose:
  test whether the existing `--roi-contour-algorithm link-runs-external` path
  can reduce raster-follow cost while still feeding normal contour-derived quads
  into the decoder.
- Artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_split500_not_tile_20260603`
- Artifact SHA:
  `0731ff53c3c20408d10d8b37beceda4dca97ab4a16e00f5828b7fd1d140a1672`
- Focused command shape:
  `video_aruco_component_prefilter_split500_not_tile_20260603 --profile cm5-universal-3000 --roi-contour-algorithm link-runs-external --dark-weak-blackhat --dark-weak-blackhat-stat-gate --dark-weak-blackhat-min-sampled-pixels 2500 --dark-weak-blackhat-stat-gate-variance-min 6000 --dark-weak-blackhat-stat-gate-bright-x1000-min 100 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-trace-when-detected`
- Focused result:
  not viable. `j3` dropped to `2` detections, `j4` to `5`, `cap001` to `0`,
  `cap021` to `12`, `c2/c3` to `2`, `cap002` to `0`, and `cap010` to `13`.
- Verdict:
  reject. The link-runs contour output is not equivalent enough for the current
  quad extractor/corner path. Although some cases got shorter trace work, this
  violates the correct-detection requirement.

Compact-run Suzuki u8 overflow preflight diagnostic:

- Purpose:
  test whether a cheap preflight can avoid wasting time in
  `apply_compact_run_bands_roi_quads_into_no_metrics` when large weak-rescue
  ROIs are guaranteed to exceed the current compact-run Suzuki u8 border-label
  budget and fall back to the local-mask contour path.
- Unconditional temporary artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_compact_preflight_20260603`
- Unconditional temporary artifact SHA:
  `507305856e3f7e98115bc6c6c5e3cb80fd95241fc2349195bfae21f021340a3d`
- Scoped temporary artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_compact_preflight_scoped_20260603`
- Scoped temporary artifact SHA:
  `fe60651d1ca85497113ee8b1de138d855e1078f1da2061f8896342e9b509971b`
- Full-gate command shape:
  `video_aruco_component_prefilter_compact_preflight_20260603 --profile cm5-universal-3000 --dark-weak-blackhat --dark-weak-blackhat-stat-gate --dark-weak-blackhat-min-sampled-pixels 2500 --dark-weak-blackhat-stat-gate-variance-min 6000 --dark-weak-blackhat-stat-gate-bright-x1000-min 100 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-trace-when-detected`
- Unconditional full-gate result:
  robot detections stayed `3017`; stills stayed `67 OK / 1 LOW`, but latency
  regressed versus `split500_not_tile`: combined `1.482 / 1.125 / 3.167 /
  7.762 / 14.521 ms`, robot `1.340 / 1.115 / 2.329 / 5.249 / 9.459 ms`,
  stills `5.749 / 5.540 / 10.896 / 14.521 / 14.521 ms`.
- Scoped focused result:
  keeping the preflight only for ROIs >= `450000` pixels was not consistently
  better than `split500_not_tile`: `j3` `8.09 ms` trace, `cap001` `6.69 ms`
  trace, `cap021` `5.62 ms` trace, `j4` `5.53 ms` trace, `c3` `4.46 ms`
  trace, `cap022` `4.91 ms` trace. Counts/IDs were preserved in the focused
  probes, but the slow-case timing was mixed and cap022 remained LOW.
- Verdict:
  reject and do not leave in source. Preflighting the u8 overflow can remove
  some wasted compact-run work on individual full-frame cases, but the extra
  pass/collection regresses robot latency when applied broadly and is too noisy
  when scoped by area. The real fix is still to avoid the giant trace ROI or
  make the contour path handle these large complex ROIs directly, not to add an
  overflow preflight fallback.

Large-ROI compact-run skip diagnostic:

- Purpose:
  test whether skipping `apply_compact_run_bands_roi_quads_into_no_metrics`
  outright for ROIs >= `450000` pixels is better than preflighting. This avoids
  the known u8 overflow attempt without a second compact-run pass and still
  falls through to the same local-mask contour path.
- Temporary artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_large_roi_skip_compact_20260603`
- Temporary artifact SHA:
  `456360707d83dd345417e05064be22fa887203bf3194925beed609ad6d40c037`
- Focused command shape:
  `video_aruco_component_prefilter_large_roi_skip_compact_20260603 --profile cm5-universal-3000 --dark-weak-blackhat --dark-weak-blackhat-stat-gate --dark-weak-blackhat-min-sampled-pixels 2500 --dark-weak-blackhat-stat-gate-variance-min 6000 --dark-weak-blackhat-stat-gate-bright-x1000-min 100 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-trace-when-detected`
- Focused result:
  counts/IDs were preserved in the sampled stills, but timing was mixed:
  `j3` `8.43 ms` weak-rescue trace, `cap001` `5.04 ms`, `cap021` `7.82 ms`,
  `j4` `5.67 ms`, `c3` `6.66 ms`, and `cap022` `3.54 ms`.
- Verdict:
  reject and do not leave in source. Skipping the doomed compact-run attempt can
  help some single-ROI cases, but it makes other full-frame rescues materially
  worse. The compact-run fallback attempt is not the dominant stable lever; the
  main cost remains local-mask raster follow over the large ROI.

Weak-rescue no-merge/frame-component drop diagnostic:

- Purpose:
  test whether the large frame-like weak-rescue component can be dropped and the
  remaining smaller component ROIs traced directly. This uses only existing
  flags and still ends in normal contour/corner extraction and decode.
- Artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_split500_not_tile_20260603`
- Artifact SHA:
  `0731ff53c3c20408d10d8b37beceda4dca97ab4a16e00f5828b7fd1d140a1672`
- Focused command shapes:
  `video_aruco_component_prefilter_split500_not_tile_20260603 --profile cm5-universal-3000 --weak-rescue-disable-merge ...`
  and variants adding `--weak-rescue-max-component-roi-area-percent 60` or `35`.
- Focused result:
  disabling merge alone preserved or increased detections in the sampled stills
  but did not bound trace area: `j3` `12.40 ms` trace / `1,328,963` trace area,
  `cap001` `10.61 ms` / `1,115,722`, and `cap021` `8.91 ms` /
  `2,477,824`. Adding a component-area cap removed the frame-like component and
  made trace cheap, but lost the real IDs: `j3` fell to `4` weak-rescue
  detections, `cap001` to `13`, while `cap021` still traced `2,477,824` area.
  `c3` and `cap022` looked fast with no-merge, but they are not enough to carry
  the class.
- Verdict:
  reject as production behavior. The frame-sized component is not just junk; it
  contains evidence needed for many tags that do not survive as usable small
  component seeds. Dropping it improves latency by turning the detector into a
  high-miss path on `j3`/`cap001`. The fix must preserve the frame evidence
  while reducing full-frame raster-follow cost or deriving better real trace
  seeds.

Suzuki-external contour trace diagnostic:

- Purpose:
  test whether switching the universal profile from `suzuki-ccomp` to
  `suzuki-external` reduces weak-rescue local-mask raster-follow work while
  preserving real contour-derived quads and normal decode.
- Artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_split500_not_tile_20260603`
- Artifact SHA:
  `0731ff53c3c20408d10d8b37beceda4dca97ab4a16e00f5828b7fd1d140a1672`
- Full-gate output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/suzuki_external_trace_diag_fullgate_20260603_work`
- Full-gate command shape:
  `video_aruco_component_prefilter_split500_not_tile_20260603 --profile cm5-universal-3000 --roi-contour-algorithm suzuki-external --dark-weak-blackhat --dark-weak-blackhat-stat-gate --dark-weak-blackhat-min-sampled-pixels 2500 --dark-weak-blackhat-stat-gate-variance-min 6000 --dark-weak-blackhat-stat-gate-bright-x1000-min 100 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-trace-when-detected`
- Focused result:
  IDs/counts were preserved in the sampled stills. `j3`, `cap001`, and `j4`
  weak-rescue trace improved, but `cap021` and `cap022` worsened.
- Full-gate result:
  robot detections stayed `3017`; still quality stayed `67 OK / 1 LOW`, but
  timing regressed versus `split500_not_tile`: combined `1.540 / 1.148 / 3.195 /
  8.817 / 17.204 ms`, robot `1.386 / 1.135 / 2.467 / 5.406 / 11.251 ms`,
  stills `6.162 / 5.519 / 13.207 / 17.204 / 17.204 ms`. `cap002` became the
  slowest still at `17.204 ms`.
- Verdict:
  reject. External-only Suzuki is a useful diagnostic for some full-frame
  weak-rescue cases, but it is not a universal improvement and worsens the
  full workload.

Weak-rescue fallback-extrema quad proposal diagnostic:

- Purpose:
  test whether changing only weak-rescue quad proposal from
  `dp-fallback-run-boundary-hull-dp` to `dp-fallback-run-boundary-extrema`
  preserves real contour-derived decode while reducing trace/corner work on
  large rescue ROIs.
- Artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_split500_not_tile_20260603`
- Artifact SHA:
  `0731ff53c3c20408d10d8b37beceda4dca97ab4a16e00f5828b7fd1d140a1672`
- Full-gate output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_rescue_fallback_extrema_fullgate_20260603_work`
- Full-gate command shape:
  `video_aruco_component_prefilter_split500_not_tile_20260603 --profile cm5-universal-3000 --weak-rescue-quad-proposal-mode dp-fallback-run-boundary-extrema --dark-weak-blackhat --dark-weak-blackhat-stat-gate --dark-weak-blackhat-min-sampled-pixels 2500 --dark-weak-blackhat-stat-gate-variance-min 6000 --dark-weak-blackhat-stat-gate-bright-x1000-min 100 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-trace-when-detected`
- Focused result:
  sampled IDs/counts were preserved on `j3`, `cap001`, `cap021`, `j4`, `c3`,
  and `cap022`, with a mixed timing profile.
- Full-gate result:
  robot detections stayed `3017`, but still quality regressed to `66 OK / 2 LOW`
  because `cap020` dropped to `13/14` and `cap022` remained `18/19`. Timing was
  not enough to offset the quality regression: combined `1.462 / 1.106 / 2.992 /
  7.985 / 13.818 ms`, robot `1.322 / 1.096 / 2.239 / 5.284 / 8.400 ms`,
  stills `5.666 / 5.130 / 10.865 / 13.818 / 13.818 ms`.
- Verdict:
  reject. It is not a production-safe replacement because it loses an additional
  still case, even though some timing figures are close to the current candidate.

Weak-rescue-only Suzuki-external contour diagnostic:

- Purpose:
  test the useful part of the rejected global `suzuki-external` run without
  changing normal ROI tracing. A new explicit diagnostic flag,
  `--weak-rescue-roi-contour-algorithm`, lets weak-rescue args use a different
  contour tracer while the primary detector path remains on the profile's
  `--roi-contour-algorithm`.
- Temporary artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_contour_override_20260603`
- Temporary artifact SHA:
  `9724f71b7d7d1e6be8acdf417e7567231929887998ab38bade0c36a1c4581d98`
- Full-gate output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_only_suzuki_external_fullgate_20260603_work`
- Repeat full-gate output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_only_suzuki_external_repeat_fullgate_20260603_work`
- Full-gate command shape:
  `video_aruco_component_prefilter_weak_contour_override_20260603 --profile cm5-universal-3000 --weak-rescue-roi-contour-algorithm suzuki-external --dark-weak-blackhat --dark-weak-blackhat-stat-gate --dark-weak-blackhat-min-sampled-pixels 2500 --dark-weak-blackhat-stat-gate-variance-min 6000 --dark-weak-blackhat-stat-gate-bright-x1000-min 100 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-trace-when-detected`
- Focused result:
  sampled IDs/counts were preserved on `j3`, `cap001`, `cap021`, `j4`, `c3`,
  `cap022`, `cap002`, and `cap020`. Weak-rescue trace was mixed but generally
  useful: `cap001` `4.88 ms`, `cap021` `5.49 ms`, `j4` `3.98 ms`, `c3`
  `4.13 ms`, `cap022` `4.06 ms`, `cap002` `5.53 ms`, and `cap020`
  `867 us`; `j3` remained high at `8.03 ms`.
- Full-gate result:
  robot detections stayed `3017`; still quality stayed `67 OK / 1 LOW`.
  Compared with `split500_not_tile`, combined avg/p50/p99/max improved but
  combined P95 regressed slightly: combined `1.452 / 1.084 / 3.045 / 8.228 /
  15.100 ms`. Robot avg/p50/max improved while robot P95/P99 regressed
  slightly: robot `1.309 / 1.074 / 2.314 / 5.220 / 9.398 ms`. Stills improved
  on avg/p50/P95/max: stills `5.762 / 5.424 / 10.759 / 15.100 / 15.100 ms`.
  `cap022` remains the only LOW still at `18/19`.
- Repeat full-gate result:
  the quality result repeated exactly: robot detections `3017`, still quality
  `67 OK / 1 LOW`, with `cap022` still the only LOW still at `18/19`.
  Timing stayed in the same shape: combined `1.460 / 1.096 / 3.073 / 7.828 /
  14.919 ms`, robot `1.323 / 1.086 / 2.364 / 5.199 / 10.059 ms`, and stills
  `5.575 / 5.400 / 10.535 / 14.919 / 14.919 ms`. This confirms the still-tail
  improvement versus `split500_not_tile`, but also repeats the robot/combined
  P95 regression.
- Gating probe:
  focused base-vs-weak-only probes on the largest repeat/full-gate deltas did
  not expose a trustworthy ROI-count or trace-area rule. Regressions included
  small low-evidence cases (`cap003`, `cap018`), sparse-tile cases (`cap005`,
  `cap014`), and a two full-height ROI case (`c4`), while wins used overlapping
  signals (`j4` many small ROIs, `cap015` sparse-tile, `c2`/`c8` large trace
  area). A resolution/source-style gate would keep the robot P95, but that would
  encode the benchmark shape rather than detector evidence.
- Verdict:
  partial diagnostic progress, not production default. It is the first contour
  variant in this class that improves the still-suite tail without changing
  normal ROI tracing or losing counts, but the repeated robot/combined P95
  regression means it should not replace `split500_not_tile` as the accepted
  profile without a better image-derived gating rule.

Weak-rescue large-trace Suzuki-external contour gate diagnostic:

- Purpose:
  test an image-derived gate for the useful part of the weak-only
  `suzuki-external` diagnostic. The gate applies the weak-rescue contour
  override only when the pending full weak-rescue trace ROIs sum to at least a
  configured area, so small robot weak-rescue traces should stay on the retained
  contour path while frame-scale still traces can use the faster external-only
  path.
- Source change:
  added opt-in `--weak-rescue-roi-contour-algorithm-min-trace-area <pixels>`.
  When this is nonzero, `--weak-rescue-roi-contour-algorithm <algorithm>` is
  deferred until final full weak-rescue trace and applied only if
  `sum(trace_roi_area) >= min_trace_area`. With the default `0`, the existing
  override behavior is unchanged.
- Artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_external_area_gate_diag_20260603`
- SHA:
  `90a5322eea1bd2f9066e266dda901af0eeec73ad5aa629cde20069dd80d7448a`
- Local verification:
  `cargo check -p eidos-benches --features rayon --bin video_aruco_component_prefilter`
  passed with existing warnings.

Focused hard-still probe:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_external_area_gate_focus_20260603_work`
- Command shape:
  retained `split500_not_tile` args on the diagnostic binary, compared with
  the same args plus
  `--weak-rescue-roi-contour-algorithm suzuki-external --weak-rescue-roi-contour-algorithm-min-trace-area 700000`.
- Focused result:
  counts stayed stable on the sampled hard stills. The `700k` gate improved
  the major frame-scale rows in the paired non-PGO run: `j3`
  `18.067 -> 13.157 ms`, `cap001` `10.632 -> 9.488 ms`, `c3`
  `10.740 -> 9.421 ms`, `c8` `10.583 -> 8.467 ms`, `c9`
  `8.733 -> 8.283 ms`, and `cap002` `12.109 -> 10.935 ms`. Regressions
  remained on some rows: `j4` `14.539 -> 14.667 ms`, `cap021`
  `11.847 -> 12.364 ms`, `cap008` `6.103 -> 6.442 ms`, `cap010`
  `11.193 -> 11.363 ms`, `cap012` `8.826 -> 9.129 ms`, `cap014`
  `8.953 -> 9.790 ms`, and `cap022` `7.333 -> 7.843 ms`.

Corrected-manifest full gates:

- Gated output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_external_area_gate700_fullgate_20260603_work`
- Gated command shape:
  diagnostic binary with retained args plus
  `--weak-rescue-roi-contour-algorithm suzuki-external --weak-rescue-roi-contour-algorithm-min-trace-area 700000`.
- Gated full-gate result:
  robot detections `3017`; still quality `67 OK / 1 LOW` (`cap022`);
  combined `1.457 / 1.097 / 2.833 / 8.073 / 13.383 ms`; robot
  `1.319 / 1.086 / 2.261 / 5.244 / 10.797 ms`; stills
  `5.626 / 5.308 / 10.888 / 13.383 / 13.383 ms`.
- Paired no-gate output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_external_area_gate_diag_base_fullgate_20260603_work`
- Paired no-gate result on the same diagnostic binary:
  robot detections `3017`; still quality `67 OK / 1 LOW`; combined
  `1.457 / 1.096 / 2.930 / 8.570 / 14.414 ms`; robot
  `1.309 / 1.089 / 2.241 / 5.146 / 11.387 ms`; stills
  `5.886 / 5.361 / 11.454 / 14.414 / 14.414 ms`.
- Comparison to paired no-gate:
  the area gate improves still avg/P50/P95/max and combined P95/P99/max while
  preserving quality. Robot max improves, but robot avg/P95/P99 regress
  slightly in this run (`1.309/2.241/5.146 -> 1.319/2.261/5.244 ms`).
- Comparison to retained `split500_not_tile`:
  still tail improves materially versus `5.801 / 5.527 / 12.279 / 19.077 /
  19.077 ms`, and combined P95 improves (`2.992 -> 2.833 ms`). Robot P95 is
  effectively flat/slightly worse (`2.251 -> 2.261 ms`), so this is not yet a
  clean replacement under the full-workload no-regression rule.
- Verdict:
  keep as diagnostic progress, not production default yet. The image-derived
  trace-area gate is the best still-tail reduction in this contour class so far
  while preserving `67 OK / 1 LOW`, but it still misses the timing budget by a
  wide margin and has a small robot-side timing regression in the paired full
  gate. Next step is either repeat/PGO this gate to separate noise from a real
  robot regression, or tighten the gate using large-trace geometry so it cannot
  affect robot-sized weak-rescue work.

PGO verification for the `700k` trace-area gate:

- Purpose:
  make the large-trace contour gate production-comparable instead of judging it
  only from a non-PGO diagnostic binary.
- PGO-generate artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_external_area_gate_pgo_gen_20260603`
- PGO-generate SHA:
  `500ede5d75c22613e38bad4f2c003625084b5a4f68e4b2490655566b06a076b6`
- Training:
  corrected-manifest robot video plus all `68` corrected stills, profile
  `cm5-universal-3000`, and the exact `700k` gated candidate args. Each
  detector process set `LLVM_PROFILE_FILE` on the CM5.
- Profile files:
  `69` `.profraw` files, `62,933,152` bytes.
- Merged profile:
  `/tmp/eidos_weak_external_area_gate_pgo_20260603/weak_external_area_gate_20260603.profdata`
- PGO-use artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_external_area_gate_pgo_use_20260603`
- PGO-use SHA:
  `f4c9eb9092b0cf8c89d99a040f278640ce6e90aa8265e71ff5641bf7a6924636`
- PGO-use command shape:
  `video_aruco_component_prefilter_weak_external_area_gate_pgo_use_20260603 --profile cm5-universal-3000 --dark-weak-blackhat --dark-weak-blackhat-stat-gate --dark-weak-blackhat-min-sampled-pixels 2500 --dark-weak-blackhat-stat-gate-variance-min 6000 --dark-weak-blackhat-stat-gate-bright-x1000-min 100 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-trace-when-detected --weak-rescue-roi-contour-algorithm suzuki-external --weak-rescue-roi-contour-algorithm-min-trace-area 700000`

PGO-use full gate:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_external_area_gate700_pgo_use_fullgate_20260603_work`
- UTC:
  `2026-06-03T08:50:01Z`
- Result:
  robot detections `3017`; still quality `67 OK / 1 LOW` (`cap022`);
  combined `1.437 / 1.101 / 2.833 / 7.742 / 15.454 ms`; robot
  `1.303 / 1.087 / 2.173 / 5.137 / 10.565 ms`; stills
  `5.456 / 5.167 / 10.330 / 15.454 / 15.454 ms`.
- Repeat output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_external_area_gate700_pgo_use_repeat_fullgate_20260603_work`
- Repeat UTC:
  `2026-06-03T08:50:36Z`
- Repeat result:
  robot detections `3017`; still quality `67 OK / 1 LOW`; combined
  `1.452 / 1.109 / 2.884 / 7.873 / 13.799 ms`; robot
  `1.317 / 1.100 / 2.207 / 5.294 / 11.219 ms`; stills
  `5.501 / 5.112 / 10.673 / 13.799 / 13.799 ms`.

Fresh retained-candidate comparison:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/split500_not_tile_retained_repeat_after_gate700_20260603_work`
- Artifact/SHA:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_split500_not_tile_20260603`
  /
  `0731ff53c3c20408d10d8b37beceda4dca97ab4a16e00f5828b7fd1d140a1672`
- UTC:
  `2026-06-03T08:51:07Z`
- Result:
  robot detections `3017`; still quality `67 OK / 1 LOW`; combined
  `1.471 / 1.107 / 2.967 / 8.364 / 14.767 ms`; robot
  `1.325 / 1.094 / 2.264 / 5.259 / 10.333 ms`; stills
  `5.843 / 5.258 / 11.956 / 14.767 / 14.767 ms`.

PGO verdict:

- Keep the PGO `700k` area-gated artifact as the new leading candidate for the
  large weak-rescue trace failure class. It preserves the current quality
  envelope (`3017` robot detections, `67 OK / 1 LOW` stills) and repeatedly
  improves still avg/P50/P95 and combined P95 versus both the old retained run
  and a fresh retained repeat. Robot P95 also improves in both PGO-gated runs.
- Do not mark production complete. The full workload still misses the p50 and
  p95 targets by a wide margin, and robot P99/max remain noisy rather than
  cleanly solved. The next timing class is now the residual weak-rescue trace
  tail on `j3`/`j4`/`cap001`/`cap021` plus robot low-evidence frames such as
  `1305`, `423`, `420`, and `527`.

Sparse raw-component trace diagnostic:

- Purpose:
  test the existing opt-in sparse raw-component trace path as a possible
  replacement for giant weak-rescue trace ROIs. The path still ends in normal
  contour extraction, quad corners, and decode, and only skips full weak rescue
  when `--weak-rescue-pretrace-candidate-skip-full-min-detections` is met.
- Artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_sparse_raw_trace_diag_20260603`
- Artifact SHA:
  `9724f71b7d7d1e6be8acdf417e7567231929887998ab38bade0c36a1c4581d98`
- Focused output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/sparse_raw_trace_focus_20260603_work`
- Baseline focused command shape:
  `video_aruco_component_prefilter_sparse_raw_trace_diag_20260603 --profile cm5-universal-3000 --dark-weak-blackhat --dark-weak-blackhat-stat-gate --dark-weak-blackhat-min-sampled-pixels 2500 --dark-weak-blackhat-stat-gate-variance-min 6000 --dark-weak-blackhat-stat-gate-bright-x1000-min 100 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-trace-when-detected`
- Raw-trace focused command shape:
  baseline shape plus `--weak-rescue-sparse-run-roi-proposal
  --weak-rescue-pretrace-candidate-skip-full-min-detections 18
  --weak-rescue-sparse-run-component-raw-trace-rois --sparse-run-connect-x 6
  --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1
  --tile-roi-min-rows 1 --tile-roi-sample-y 4
  --weak-rescue-component-project-x100 150`, then variants over
  `--weak-rescue-sparse-run-component-raw-trace-max-rois`,
  `--weak-rescue-sparse-run-component-raw-trace-sort`, and split limits.

Focused result on hard stills:

- Baseline sampled timings/counts:
  `j4 14.017 ms/30`, `j3 13.931 ms/30`, `cap001 10.358 ms/30`,
  `cap021 10.341 ms/29`, `c8 9.224 ms/18`, `j2 9.116 ms/30`,
  `c3 8.693 ms/19`, `cap022 7.467 ms/18`, `cap020 3.559 ms/14`.
- `raw12_desc`:
  `j4 25.619 ms/30`, `c3 19.993 ms/19`, `j2 18.593 ms/30`,
  `j3 17.588 ms/30`, `c8 15.700 ms/18`, `cap001 12.217 ms/30`,
  `cap020 10.547 ms/12`, `cap021 10.092 ms/29`, `cap022 9.900 ms/18`.
- `raw24_desc`:
  `j4 25.250 ms/30`, `j3 21.222 ms/30`, `c3 18.431 ms/19`,
  `j2 17.888 ms/30`, `c8 15.100 ms/18`, `cap001 12.195 ms/30`,
  `cap021 10.134 ms/29`, `cap020 9.979 ms/12`, `cap022 8.887 ms/18`.
- `raw24_asc`:
  `j4 24.016 ms/30`, `c8 20.375 ms/18`, `j3 17.031 ms/30`,
  `c3 16.830 ms/18`, `cap001 13.961 ms/30`, `cap021 10.740 ms/29`,
  `cap020 10.105 ms/12`, `j2 9.638 ms/24`, `cap022 8.686 ms/18`.
- `raw24_split`:
  `j4 34.108 ms/28`, `j3 26.252 ms/30`, `j2 23.484 ms/30`,
  `c3 18.711 ms/19`, `cap001 18.413 ms/28`, `c8 15.835 ms/18`,
  `cap020 14.764 ms/12`, `cap022 12.835 ms/18`, `cap021 10.063 ms/29`.

Verdict:

- Reject. Raw sparse-component trace adds proposal/trace work before full
  weak-rescue fallback, is slower than baseline on the sampled hard stills, and
  changes counts in multiple cases (`cap020`, `j2`, `c3`, `j4`, `cap001`). It
  is not worth a full gate.
- The useful lesson is negative: compact sparse components are not precise
  enough as currently projected to replace the large weak-rescue trace stage.
  The next latency work should either avoid weak rescue on already-solved frames
  using an image-derived quality gate, or make the main contour/ROI path fast
  enough that stills do not need pathological rescue trace.

Thread and generic-SIMD focused diagnostics:

- Purpose:
  answer whether the poor still tail is caused by underusing CM5 parallelism or
  by omitting the separate `simd` feature from the production-comparable
  `rayon,neon` build.
- Current profile/thread facts:
  `cm5-universal-3000` pins `--rayon-threads 2`, `--roi-quads-parallel`, and
  `--roi-quad-workers 2`. The CM5 gate also uses `RAYON_NUM_THREADS=2`.
  Explicit command-line `--rayon-threads` / `--roi-quad-workers` overrides are
  honored because profile defaults are appended only when the flag is absent.
- SIMD facts:
  current retained artifacts are built with `--features rayon,neon`, not the
  separate `simd` feature. The `neon` feature enables AArch64 fast paths in hot
  libraries such as `eidos-mask` threshold/components and other row kernels, and
  `--require-production-comparable` enforces `neon` for AArch64 builds. The
  separate `simd` feature builds cleanly, but was not part of the retained
  artifacts before this diagnostic.

Thread/worker focused result:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/thread_worker_focus_20260603_work`
- Artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_split500_not_tile_20260603`
- Artifact SHA:
  `0731ff53c3c20408d10d8b37beceda4dca97ab4a16e00f5828b7fd1d140a1672`
- Focused hard-still timings/counts:
  - `t1_w1`: `j3 21.735 ms/30`, `j4 18.917 ms/30`,
    `cap001 15.390 ms/30`, `c3 13.481 ms/19`, `j2 12.836 ms/30`,
    `c8 12.833 ms/18`, `cap021 12.215 ms/29`, `cap022 9.867 ms/18`,
    `cap020 5.665 ms/14`.
  - `t2_w2`: `j3 14.278 ms/30`, `j4 13.356 ms/30`,
    `cap001 10.564 ms/30`, `cap021 10.325 ms/29`, `c3 9.399 ms/19`,
    `j2 8.619 ms/30`, `cap022 8.369 ms/18`, `c8 8.286 ms/18`,
    `cap020 3.529 ms/14`.
  - `t4_w4`: `j3 15.537 ms/30`, `cap001 11.522 ms/30`,
    `c3 10.990 ms/19`, `j4 10.513 ms/30`, `cap021 9.971 ms/29`,
    `j2 8.774 ms/30`, `cap022 8.347 ms/18`, `c8 8.166 ms/18`,
    `cap020 3.195 ms/14`.
  - `t4_w2`: `j3 14.636 ms/30`, `j4 14.577 ms/30`,
    `cap021 12.603 ms/29`, `cap001 10.734 ms/30`, `c3 8.965 ms/19`,
    `j2 8.609 ms/30`, `c8 8.516 ms/18`, `cap022 7.230 ms/18`,
    `cap020 3.366 ms/14`.
- Thread verdict:
  keep `2` threads / `2` ROI workers for now. One thread is clearly too slow.
  Four threads are mixed: some rows improve, but the worst still `j3` and
  several mid-tail rows regress. This is not a full-gate candidate.

4-thread corrected-manifest full gate:

- Purpose:
  close the remaining uncertainty from the focused thread sweep by running the
  retained production candidate across the full corrected robot+still workload
  with explicit `--rayon-threads 4 --roi-quad-workers 4`.
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/split500_t4w4_fullgate_20260603_work`
- UTC:
  `2026-06-03T08:32:52Z`
- Artifact/SHA:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_split500_not_tile_20260603`
  /
  `0731ff53c3c20408d10d8b37beceda4dca97ab4a16e00f5828b7fd1d140a1672`
- Command shape:
  `video_aruco_component_prefilter_split500_not_tile_20260603 --profile cm5-universal-3000 --dark-weak-blackhat --dark-weak-blackhat-stat-gate --dark-weak-blackhat-min-sampled-pixels 2500 --dark-weak-blackhat-stat-gate-variance-min 6000 --dark-weak-blackhat-stat-gate-bright-x1000-min 100 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-trace-when-detected --rayon-threads 4 --roi-quad-workers 4`
- Result:
  robot detections stayed `3017`; still quality stayed `67 OK / 1 LOW`
  (`cap022`). Timing was combined `1.485 / 1.114 / 3.069 / 7.857 /
  14.561 ms`, robot `1.342 / 1.106 / 2.289 / 5.163 / 11.374 ms`, and
  stills `5.768 / 5.376 / 11.986 / 14.561 / 14.561 ms`.
- Comparison to retained 2-thread candidate:
  still P95/max improved (`12.279 -> 11.986 ms`, `19.077 -> 14.561 ms`), but
  combined avg/P50/P95 regressed (`1.462/1.098/2.992 ->
  1.485/1.114/3.069 ms`) and robot avg/P50/P95 regressed
  (`1.317/1.087/2.251 -> 1.342/1.106/2.289 ms`).
- Verdict:
  reject as the retained profile. Four threads are useful evidence that some
  still trace work can consume more parallelism, but the full workload gets
  worse in the robot and combined p50/p95 fields that must also pass. The
  thread answer remains: current retained builds intentionally use `2` Rayon
  threads / `2` ROI workers because the remaining tail is algorithmic weak
  rescue work, not just under-parallelized execution.

Generic `simd` feature focused result:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/neon_simd_focus_20260603_work`
- Baseline artifact/SHA:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_split500_not_tile_20260603`
  /
  `0731ff53c3c20408d10d8b37beceda4dca97ab4a16e00f5828b7fd1d140a1672`
- `rayon,neon,simd` diagnostic artifact/SHA:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_neon_simd_diag_20260603`
  /
  `335a2f07680c4537e4ebf87abcf2b3703e391998e5557888d1e58b1537c32d6c`
- Focused baseline `rayon,neon` timings/counts:
  `j2 8.630 ms/30`, `j3 14.263 ms/30`, `j4 14.236 ms/30`,
  `c3 8.662 ms/19`, `c8 8.563 ms/18`, `cap001 10.491 ms/30`,
  `cap020 3.369 ms/14`, `cap021 11.616 ms/29`, `cap022 7.454 ms/18`.
- Focused `rayon,neon,simd` timings/counts:
  `j2 9.351 ms/30`, `j3 14.137 ms/30`, `j4 14.660 ms/30`,
  `c3 9.051 ms/19`, `c8 9.714 ms/18`, `cap001 10.881 ms/30`,
  `cap020 3.756 ms/14`, `cap021 10.374 ms/29`, `cap022 9.033 ms/18`.
- SIMD verdict:
  reject as a replacement artifact. The separate `simd` feature is buildable,
  but focused timings are mixed and mostly worse. It does not address the
  still-tail failure class.

Updated latency conclusion:

- The awful still tail is real and not explained away by an accidental
  single-thread build or missing AArch64 NEON. The remaining work is algorithmic:
  weak-rescue trace is still doing large, irregular contour/ROI work on hard
  stills. More threads and the generic `simd` feature do not make that work
  bounded.

Main weak-mask and ROI-only skip diagnostics:

- Purpose:
  test whether the slow hard-still tail is caused by running the main mask too
  strict, then paying for a second weak-rescue pass. The existing weak-rescue
  masks were tried as the primary mask, with and without weak rescue, and the
  existing ROI-only skip hook was full-gated as a bounded-trace safety valve.
- Baseline artifact/SHA:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_split500_not_tile_20260603`
  /
  `0731ff53c3c20408d10d8b37beceda4dca97ab4a16e00f5828b7fd1d140a1672`
- Baseline command shape:
  `video_aruco_component_prefilter_split500_not_tile_20260603 --profile cm5-universal-3000 --dark-weak-blackhat --dark-weak-blackhat-stat-gate --dark-weak-blackhat-min-sampled-pixels 2500 --dark-weak-blackhat-stat-gate-variance-min 6000 --dark-weak-blackhat-stat-gate-bright-x1000-min 100 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-trace-when-detected`

Deep timing evidence from current best:

- Full-gate deep output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/split500_not_tile_blackhat_robot_guards_fullgate_20260603_work/deep_stills`
- The slow hard stills have essentially no normal ROI work and are almost
  entirely weak-rescue work:
  - `j3`: total `14.78 ms`, weak rescue `13.19 ms`, weak mask `3.51 ms`,
    weak trace `7.68 ms`, weak-rescue detections `31`, trace area `1,351,680`.
  - `j4`: total `14.15 ms`, weak rescue `12.18 ms`, weak ROI-only
    `2.30 ms`, weak trace `6.01 ms`, weak-rescue detections `31`,
    trace area `414,471`.
  - `cap001`: total `10.34 ms`, weak rescue `8.93 ms`, weak trace
    `5.50 ms`, weak-rescue detections `30`, trace area `1,013,760`.
  - `cap021`: total `10.34 ms`, weak rescue `9.19 ms`, weak ROI-only
    `1.25 ms`, weak trace `5.37 ms`, weak-rescue detections `29`,
    trace area `921,600`.
  - `c3`: total `8.61 ms`, weak rescue `7.62 ms`, weak trace `4.29 ms`,
    weak-rescue detections `19`, trace area `1,013,760`.
  - `j2`: total `8.62 ms`, weak rescue `7.60 ms`, weak trace `3.01 ms`,
    weak-rescue detections `47`, trace area `385,911`.
- This confirms the first latency failure class: hard stills are weak-rescue
  driven; the normal detector does not provide enough usable ROI/quad evidence
  before the fallback.

Main-mask focused result:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/main_mask_weak_disable_focus_20260603_work`
- With weak rescue disabled:
  - `--mask-radius 15 --mask-offset 1` is fast and correct on several rows
    (`c3 4.051 ms/19`, `c8 3.946 ms/18`, `cap020 4.043 ms/14`,
    `cap022 2.918 ms/18`), but fails `j3` (`2/30`) and `cap021` (`28/29`)
    and leaves `cap001` slow (`11.127 ms/30`).
  - `15/4` and `11/2` are faster on some rows, but lose real detections on
    `c3`, `c8`, `cap001`, and `cap020`.
  - Adding main `--tile-roi-proposal` recovers some large sheets but is slow
    again and still loses detections.
- Output with weak rescue still enabled:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/main_mask_with_weak_focus_20260603_work`
- With weak rescue enabled, the simple mask swap is worse: rows that the main
  mask partly solves still trigger expensive weak rescue. Examples:
  `mask15_1 c3 22.737 ms/19`, `mask15_1 c8 21.211 ms/18`,
  `mask15_1 cap020 17.687 ms/14`, while `j3` remains `2/30` because the
  altered main evidence no longer hits the current weak-rescue trigger.

ROI-only skip full-gate result:

- Full-gate output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/roi_only_min14_fullgate_20260603_work`
- Full-gate command shape:
  baseline shape plus `--weak-rescue-roi-only-skip-full-min-detections 14`.
- Result:
  robot detections stayed `3017`, but still quality regressed to
  `64 OK / 4 LOW`. New real LOW rows were `m6` (`20/30`), `m7` (`16/30`),
  and `m8` (`18/30`), in addition to the accepted-for-now edge `cap022`
  (`18/19`).
- Timing:
  combined `1.456 / 1.085 / 3.006 / 8.267 / 16.421 ms`, robot
  `1.314 / 1.076 / 2.274 / 5.235 / 11.435 ms`, stills
  `5.712 / 5.132 / 12.302 / 16.421 / 16.421 ms`.
- Verdict:
  reject. ROI-only skip is not a production-safe broad rule. It saves some
  focused cases such as `cap020`, but it drops real detections on smaller stills
  and does not improve still P95.

ROI-overlap prune diagnostic:

- Diagnostic source change:
  added opt-in `--weak-rescue-drop-existing-overlap-quads-before-decode`.
  Before the final full weak-rescue decode, it drops candidate quads whose
  geometry overlaps an already accepted detection. This is not a count-based
  full-rescue skip; full weak-rescue ROI/trace still runs.
- Binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_overlap_prune_diag_20260603`
- SHA:
  `9e7b07bb2b175e2f381719a9261bd326d12a06c2642b19cf2db05ef5f89c1bd8`
- Corrected-manifest full gate:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/overlap_prune_correct_manifest_fullgate_20260603_work`
- Command shape:
  baseline shape plus
  `--weak-rescue-drop-existing-overlap-quads-before-decode`.
- Focused `partial_sheet` evidence:
  - `m6` stayed full quality: ROI-only `20` detections, full quads pruned
    from `34` to `16`, full weak-rescue detections from `28` duplicate-heavy
    rows to `10` new rows, final unique IDs `30/30`.
  - `m7` stayed full quality: ROI-only `16`, full quads `34 -> 20`, final
    unique IDs `30/30`.
  - `m8` stayed full quality: ROI-only `18`, full quads `34 -> 18`, final
    unique IDs `30/30`.
  - `cap020` is unaffected because it has no normal component ROIs and no
    ROI-only detections to prune against.
- Corrected-manifest full-gate result:
  robot `3017`; stills `67 OK / 1 LOW` (`cap022`, accepted for now);
  combined `1.473 / 1.094 / 3.077 / 8.420 / 16.223 ms`; robot
  `1.329 / 1.083 / 2.334 / 5.338 / 10.209 ms`; stills
  `5.801 / 5.360 / 12.429 / 16.223 / 16.223 ms`.
- Verdict:
  reject as replacement for the retained candidate. It improves still max
  versus `19.077 ms -> 16.223 ms` and preserves corrected-manifest quality, but
  still P95 regresses (`12.279 ms -> 12.429 ms`) and combined P95 regresses
  (`2.992 ms -> 3.077 ms`). Keep only as an opt-in diagnostic signal that
  duplicate full-pass decode is a real cost on `partial_sheet`; the remaining
  dominant problem is still weak-rescue ROI/mask/trace work.

Trace provenance and premerge filtering diagnostics:

- Trace provenance output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/trace_provenance_hard_focus_20260603_work`
- Binary used:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_overlap_prune_diag_20260603`
  without the overlap-prune flag.
- Key first-stage timing evidence:
  - `j3`: premerge contains one full-frame weak component
    (`0:0:1280:960`) plus local components. Merge/split turns this into two
    frame-scale half ROIs (`0:0:704:960`, `576:0:704:960`) with trace area
    `1,351,680`.
  - `cap001`: same pattern, one full-frame weak component plus local
    components; final two half-frame ROIs trace `1,013,760` pixels.
  - `c3`: premerge components are mostly plausible local tag ROIs, but merge
    still collapses them into two half-frame ROIs, again tracing `1,013,760`
    pixels.
  - `cap021`: tile proposal generates many medium tiles, but merge collapses
    to one full-frame ROI (`0:0:1280:720`) and traces `921,600` pixels.
  - `j2`: premerge and final ROIs remain local; trace area is only `385,911`,
    but decode cost is high because it decodes many duplicate candidates.
- Existing split-overlap/grid sweep:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/split_overlap_focus_20260603_work`
- Split verdict:
  lowering `--weak-rescue-split-full-roi-overlap` or using grid split is not a
  production fix. Area sometimes drops, but trace time is not reliably lower;
  grid split makes `j3/cap001/c3` worse by increasing total trace area.
- Existing `--weak-rescue-disable-merge` focused output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/disable_merge_focus_20260603_work`
- Disable-merge verdict:
  reject as broad fix. It improves local-component cases such as `c3`, `m6`,
  `m7`, and `m8`, but it worsens frame-like weak-component cases:
  `j3`, `cap001`, and `cap021`; it also drops `c8` from `18` unique IDs to
  `17`.
- Temporary premerge-frame-filter diagnostic:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_premerge_frame_filter_diag_20260603`
- Temporary SHA:
  `df9ccfe9033a6b29b70e2b5cc251cda5233316717ecc194f291d7a7e10509a11`
- Focused output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/premerge_frame_filter_focus_20260603_work`
- Premerge-frame-filter verdict:
  reject and remove from source. Dropping frame-like premerge ROIs reduced work
  but destroyed real detections: `j3` fell to `9` unique IDs and `cap001` to
  `13`. The frame-like component is ugly but still carries necessary evidence;
  the fix must split/localize it, not drop it.

Updated implementation target:

- Replacing the main mask with the weak mask is not sufficient, and broad
  ROI-only skip is unsafe. The main path can recover some hard stills quickly
  when the mask is more permissive, but the trigger/ROI evidence is not stable
  enough to replace weak rescue.
- The next candidate needs a better evidence model before weak rescue: either
  produce usable normal ROIs/quads from weak-mask evidence without invoking the
  full fallback, or make the weak-rescue trigger sensitive to already-decoded
  real detections in a way that does not assume board counts and does not drop
  `m6`/`m7`/`m8`-class small stills.
- Duplicate full-pass decode is measurable on the `partial_sheet` class, but
  pruning it is not enough to improve suite P95. Continue attacking the
  weak-rescue evidence generation/trace area itself.
- Do not drop frame-like weak components outright. They contain real tag
  evidence on `j3`/`cap001`; the unresolved task is to convert frame-like weak
  components into smaller trustworthy trace ROIs without losing tags.

## PGO Area-Gated Residual Tail Classification - 2026-06-03

Current leading candidate:

- Binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_external_area_gate_pgo_use_20260603`
- SHA:
  `f4c9eb9092b0cf8c89d99a040f278640ce6e90aa8265e71ff5641bf7a6924636`
- Command shape:
  `--profile cm5-universal-3000 --dark-weak-blackhat --dark-weak-blackhat-stat-gate --dark-weak-blackhat-min-sampled-pixels 2500 --dark-weak-blackhat-stat-gate-variance-min 6000 --dark-weak-blackhat-stat-gate-bright-x1000-min 100 --weak-rescue-skip-sparse-tile-trace-when-detected --weak-rescue-skip-low-evidence-trace-when-detected --weak-rescue-roi-contour-algorithm suzuki-external --weak-rescue-roi-contour-algorithm-min-trace-area 700000`
- Corrected-manifest deep output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_external_area_gate700_pgo_use_deep_fullgate_20260603_work`
- Dataset base:
  `/tmp/eidos_manifest_audit_probe_20260603`

Deep full-gate result:

- Robot detections:
  `3017`
- Still quality:
  `67 OK / 1 LOW`; the one LOW is `cap022`, accepted for now.
- Combined avg/p50/p95/p99/max:
  `1.436 / 1.103 / 3.013 / 7.643 / 13.382 ms`
- Robot avg/p50/p95/p99/max:
  `1.305 / 1.094 / 2.173 / 5.059 / 10.474 ms`
- Stills avg/p50/p95/p99/max:
  `5.369 / 5.155 / 9.894 / 13.382 / 13.382 ms`

Residual robot tail:

- The slow robot frames are dominated by weak rescue, not the normal mask/CCL
  path. In `robot_deep.md`, aggregate `decode_post` contains the full weak
  rescue path and has P99 `3.98 ms`, max `9.62 ms`; `weak_rescue` itself has
  P99 `3.90 ms`, max `9.58 ms`.
- Worst frames:
  - frame `1305`: total `10.52 ms`, weak rescue `9.58 ms`,
    trigger `low_evidence_low_contrast_board`.
  - frame `423`: total `8.32 ms`, weak rescue `6.74 ms`,
    trigger `low_evidence_low_contrast_board`.
  - frame `609`: total `8.24 ms`, weak rescue `5.84 ms`,
    trigger `sparse_tile_roi_sheet`.
- First expensive stage:
  weak-rescue trace/mask/proposal for low-evidence or sparse-sheet triggers.
  Normal `mask_prep`, `ccl_roi_select`, and `roi_quads` are not the dominant
  tail in these frames.

Residual still tail:

- The slowest stills are also weak-rescue dominated:
  - `j4`: total `13.66 ms`, weak rescue `11.56 ms`, trace `5.48 ms`,
    trigger `many_fragment`, added detections `31`, trace area `414,471`.
  - `j3`: total `13.38 ms`, weak rescue `11.97 ms`, mask `4.05 ms`,
    trace `6.30 ms`, trigger `bright_board_cluster`, trace area `1,351,680`.
  - `cap002`: total `10.09 ms`, weak rescue `8.90 ms`, trace `5.39 ms`,
    trigger `tile_roi_sheet`, trace area `921,600`.
  - `cap012`: total `8.75 ms`, weak rescue `7.67 ms`, trace `3.97 ms`,
    trigger `tile_roi_sheet`, trace area `846,720`.
  - `cap001`: total `9.14 ms`, weak rescue `7.65 ms`, trace `4.33 ms`,
    trigger `close_or_dim_cluster`, trace area `1,013,760`.
  - `j1`: total `9.19 ms`, weak rescue `7.88 ms`, mask `2.40 ms`,
    trace `4.48 ms`, trigger `low_evidence_bright_board`, trace area
    `589,248`.
- First expensive stage:
  weak-rescue trace over large or frame-like ROIs, plus weak-rescue mask work
  on the brightest/lowest-evidence board cases. The normal detector stages are
  sub-millisecond to low-single-millisecond setup around a much larger rescue
  cost.

Rejected bounded-trace probe:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_external_area_gate700_pgo_trace_budget2500_320x240_20260603_work`
- Added args:
  `--weak-rescue-trace-budget-us 2500 --weak-rescue-trace-budget-tile-width 320 --weak-rescue-trace-budget-tile-height 240 --weak-rescue-trace-budget-tile-overlap 64`
- Result:
  robot detections stayed `3017`, but still quality collapsed to
  `43 OK / 25 LOW`.
- Timing:
  combined `1.448 / 1.132 / 2.999 / 6.932 / 10.472 ms`; robot
  `1.327 / 1.119 / 2.130 / 5.201 / 7.564 ms`; stills
  `5.093 / 5.205 / 10.196 / 10.472 / 10.472 ms`.
- Verdict:
  reject. The budget cuts some robot max tail, but it stops before enough
  real still tags are traced and decoded.

Rejected split-grid trace probe:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_external_area_gate700_pgo_split_grid640x360_20260603_work`
- Added args:
  `--weak-rescue-split-full-roi --weak-rescue-split-full-roi-min-area 500000 --weak-rescue-split-full-roi-tile-width 640 --weak-rescue-split-full-roi-tile-height 360 --weak-rescue-split-full-roi-overlap 64`
- Result:
  robot detections stayed `3017`, but still quality regressed to
  `66 OK / 2 LOW` (`cap001`, `cap022`).
- Timing:
  combined `1.452 / 1.114 / 2.815 / 7.598 / 17.480 ms`; robot
  `1.311 / 1.102 / 2.123 / 5.077 / 11.224 ms`; stills
  `5.691 / 5.324 / 11.764 / 17.480 / 17.480 ms`.
- Verdict:
  reject. Grid splitting changes candidate generation enough to lose `cap001`
  and makes still P95/max worse. The existing PGO `700k` area-gated candidate
  remains retained.

Current interpretation:

- The remaining latency problem is not solved by more Rayon threads, generic
  `simd`, early trace budgets, or broad full-ROI splitting. The retained
  artifact intentionally stays on `2` Rayon threads and the `rayon,neon`
  feature set because the measured alternatives were worse or quality-breaking.
- The next viable direction is an algorithmic weak-rescue change that converts
  frame-like or merged weak evidence into smaller trustworthy trace ROIs before
  contour extraction, while preserving the real detections currently recovered
  by large trace on `j3`, `j4`, `cap001`, `cap002`, `cap012`, and the robot
  low-evidence frames.

## 2026-06-03 single-path pivot

User direction:

- Treat `cap022` as acceptable for the current retained candidate.
- Stop treating rescue/fallback tuning as the production path. The tail problem
  is inherent if weak rescue remains the mechanism that recovers hard frames.
- Target a single fast "everything detector": one bounded primary path that
  produces enough useful ROIs/quads for robot video and stills without late
  rescue.

No-rescue baseline:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/pgo_leader_disable_weak_rescue_profile_only_20260603_work`
- Args:
  `--disable-weak-rescue`
- Result:
  robot `2999`, stills `1 OK / 67 LOW`.
- Timing:
  combined `1.060 / 1.017 / 1.517 / 1.944 / 4.690 ms`; robot
  `1.068 / 1.021 / 1.500 / 1.944 / 4.567 ms`; stills
  `0.840 / 0.715 / 1.593 / 4.690 / 4.690 ms`.
- Interpretation:
  the fast path has the right latency shape, but it does not produce enough
  ROIs/quads for the still corpus and misses one robot detection relative to the
  gate floor.

Rejected no-rescue luma-tile probe:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/pgo_leader_disable_weak_luma_tile_default_20260603_work`
- Args:
  `--disable-weak-rescue --luma-tile-rois`
- Result:
  robot `2846`, stills `13 OK / 55 LOW`.
- Timing:
  combined `12.000 / 12.076 / 14.829 / 20.505 ms`; robot
  `12.224 / 12.133 / 14.862 / 20.505 ms`; stills
  `5.283 / 5.620 / 11.616 / 13.684 ms`.
- Verdict:
  reject. Default luma tiles are too broad/noisy; they add much more work than
  weak-rescue-disabled baseline and still do not recover quality.

Rejected no-rescue fixed-dark tile probe:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/pgo_leader_disable_weak_fixed_dark_tile_area10_20260603_work`
- Args:
  `--disable-weak-rescue --fixed-dark-roi-tile-evidence
  --fixed-dark-roi-max-area-percent 10`
- Result:
  robot `3001`, stills `2 OK / 66 LOW`.
- Timing:
  combined `9.464 / 9.466 / 12.649 / 17.873 ms`; robot
  `9.627 / 9.517 / 12.655 / 17.873 ms`; stills
  `4.581 / 4.798 / 12.014 / 16.965 ms`.
- Verdict:
  reject. It recovers the robot count floor but does so with unacceptable
  steady-state cost and still misses nearly the entire still corpus.

Current single-path conclusion:

- The existing optional main-path ROI add-ons are not sufficient. `luma-tile`
  and `fixed-dark-tile` are slower than the retained rescue candidate while
  recovering far less quality.
- The next implementation should be source-level, not another flag search:
  build a bounded evidence-to-quad path that localizes weak/dim board evidence
  into compact candidate regions before contour/quads/decode, without invoking
  weak rescue or tracing frame-like ROIs.

## 2026-06-03 bounded sampled-edge diagnostics

First-failure focused stills:

- Compared no-rescue versus retained rescue on `cap001`, `j3`, `m1`, and
  `n21`.
- No-rescue normal path:
  - `cap001`: `8` ROIs, `8` quads, `2` detections (`17;21`).
  - `j3`: `4` ROIs, `5` quads, `2` detections (`26;27`).
  - `m1`: `9` ROIs, `9` quads, `8` detections.
  - `n21`: `5` ROIs, `5` quads, `5` detections.
- Retained rescue:
  - `cap001`: `30` detections from `close_or_dim_cluster`.
  - `j3`: `30` detections from `bright_board_cluster`.
  - `m1`: `29` detections from `tile_roi_sheet`.
  - `n21`: `20` detections from `close_or_dim_cluster`.
- First failing stage:
  main-path ROI/quad generation. The retained rescue final quads have ordinary
  tag-sized contours; decode and corner extraction work once the right compact
  ROIs are fed.

Sampled-edge cap source change:

- Diagnostic source change:
  `append_luma_sampled_edge_rois` now honors `horizontal_edge_max_rois`, matching
  the compact-run horizontal-edge path. This prevents the diagnostic from
  emitting hundreds of ROIs by construction.
- Local check:
  `cargo check -p eidos-benches --features rayon --bin video_aruco_component_prefilter`
  passed with existing warnings.
- AArch64 diagnostic build:
  `CARGO_TARGET_DIR=target/sampled-edge-cap-aarch64-20260603
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release
  -p eidos-benches --features rayon,neon --target aarch64-unknown-linux-musl
  --bin video_aruco_component_prefilter`
- Diagnostic artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_sampled_edge_cap_diag_20260603`
- SHA:
  `b39299a8a354eae793f233165018bc855de7aa92b552437c672cae2327728fcb`

Bounded sampled-edge focused results:

- Command shape:
  `--profile cm5-universal-3000 --sparse-mask-rois-only
  --luma-sampled-edge-rois --luma-tile-sample-step <2|4>
  --horizontal-edge-max-rois <16|32|64>`
- Best observed recovery was still poor:
  - `cap001`: up to `5` detections at cap `64`, step `4`, total `9.270 ms`.
  - `j3`: up to `3` detections at cap `64`, step `4`, total `14.526 ms`.
  - `m1`: `0` detections at step `4`, `1` at step `2`.
  - `n21`: up to `4` detections at cap `64`, step `4`, total `4.735 ms`.
- Verdict:
  reject as a detector direction. Capping makes the path bounded, but the edge
  pairs selected under the budget are usually not the missing tag contours.

Compact-run horizontal-edge focused results:

- Command shape:
  `--profile cm5-universal-3000 --disable-weak-rescue --horizontal-edge-rois
  --horizontal-edge-max-rois <16|32|64>`
- Results:
  - `cap001`: stayed at `2` detections while total rose from no-rescue
    `1.367 ms` to `1.851-3.355 ms`.
  - `j3`: stayed at `2` detections while total rose from no-rescue `1.359 ms`
    to `1.771-3.306 ms`.
  - `m1`: unchanged at `8` detections.
  - `n21`: unchanged at `5` detections.
- Verdict:
  reject. Reusing compact high-pass runs is cheap enough, but horizontal edge
  pairing from the primary mask does not generate the missing dim/weak tag
  candidates.

Updated implementation direction:

- Bright path is fast because its evidence is already sparse and tag-sized.
  The dim path is slow because weak evidence merges into board/background-scale
  regions before contour tracing.
- The next source-level prototype should not enumerate edge pairs or connected
  weak pixels. It should compute bounded tile/window scores during the same
  high-pass pass that already produces dark/bright evidence:
  - signed dark/bright contrast,
  - local variance or contrast,
  - inner-vs-ring blackhat-like score,
  - edge balance,
  - top-K suppression by image region.
- Only the selected compact windows should be materialized and sent through
  real contour quad extraction and decode. Rough tile/window boxes remain seeds,
  not final detections.

## 2026-06-03 rectangular and component blackhat diagnostics

Blackhat frame-search activation finding:

- `--disable-weak-rescue --dark-weak-blackhat` does not search the frame in the
  current path because the production blackhat call is constrained to
  `weak_rescue_rois`; with rescue disabled that slice is empty.
- A primary-path version must search normal ROIs or the frame-derived evidence
  directly. It cannot depend on weak-rescue ROI production.

Seeded `cap001` blackhat box test:

- Seeded `EIDOS_DEBUG_BLACKHAT_ROIS` with the real tag-sized contour boxes from
  retained rescue `cap001_retained_contour_origin.csv`.
- Result:
  - ROI scale `1`: `17` detections, `28.164 ms`.
  - ROI scale `2`: `27` detections, `13.249 ms`.
  - ROI scale `4`: `27` detections, `7.930 ms`.
- Interpretation:
  local blackhat materialization plus real contour/quads/decode can recover the
  `cap001` tags if given compact boxes. The failure is selector/box discovery,
  not local masking or decode.

Rectangular tile-ring selector diagnostic:

- Source change:
  debug tile-ring blackhat now supports
  `EIDOS_DEBUG_TILE_RING_INNER_X` and `EIDOS_DEBUG_TILE_RING_INNER_Y` so
  perspective-compressed tags can be probed with rectangular windows.
- Local check:
  `cargo check -p eidos-benches --features rayon --bin video_aruco_component_prefilter`
  passed with existing warnings.
- AArch64 diagnostic artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_rect_tile_ring_diag_20260603`
- SHA:
  `0832497c8371429d012de63e88c60e664c39897b4aaf8e397b5c2b2c21c86e27`
- Best focused rectangular results:
  - `8:15:5:2:12` (`tile:inner_x:inner_y:ring:pad`) gave `cap001=7`,
    `j3=16`, `cap010=16`.
  - `8:17:7:3:12` gave `cap010=23` but `cap001=5`, `j3=12`.
  - `12:11:5:2:12` gave `cap001=7`, `j3=12`, `cap010=24`.
- Increasing selected windows for `8:15:5:2:12`:
  - max `16`: `cap001=7`, `j3=16`, `cap010=16`.
  - max `32`: `cap001=8`, `j3=20`, `cap010=19`.
  - max `48`: `cap001=8`, `j3=20`, `cap010=20`.
- Breakdown at max `16`, `8:15:5:2:12`:
  - `cap001`: selector `2.555 ms`, materialize `1.293 ms`, quad
    `0.619 ms`, total `5.936 ms`, final `7` detections.
  - `j3`: selector `3.398 ms`, materialize `1.285 ms`, quad `0.420 ms`,
    total `6.519 ms`, final `16` detections.
  - `cap010`: selector `2.151 ms`, materialize `1.305 ms`, quad `0.480 ms`,
    total `5.512 ms`, final `16` detections.
- Verdict:
  rectangular windows prove aspect matters, but sliding top-K windows saturate
  too low and cost too much. Reject as the detector direction.

Downsampled blackhat component diagnostic:

- Command shape:
  `EIDOS_DEBUG_BLACKHAT_QUADS=1 EIDOS_DEBUG_BLACKHAT_SOLVED_DARK_ROIS=1
  EIDOS_DEBUG_SOLVED_DARK_SCALE=<2|4|6|8>
  EIDOS_DEBUG_SOLVED_DARK_MAX_ROIS=48
  EIDOS_DEBUG_SOLVED_DARK_MAX_ROI_AREA=60000
  EIDOS_DEBUG_BLACKHAT_ROI_SCALE=4
  --profile cm5-universal-3000 --disable-weak-rescue`
- Focused result:
  - scale `2`: broad recovery but `8.770-32.799 ms`.
  - scale `4`: `cap001=27`, `j3=26`, `cap010=29`, `m1=28`,
    `n21=20`, but `4.396-19.413 ms`.
  - scale `6`: `cap001=20`, `j3=26`, `cap010=30`, `m1=28`,
    `n21=20`, `3.631-13.124 ms`.
  - scale `8`: `cap001=14`, `j3=28`, `cap010=29`, `m1=28`,
    `n21=20`, `3.316-10.883 ms`.
- Breakdown:
  - scale `4` `cap001`: selector `6.363 ms`, materialize `4.458 ms`,
    quad `2.288 ms`, total `14.689 ms`, final `27` detections.
  - scale `4` `j3`: selector `8.402 ms`, materialize `5.691 ms`,
    quad `2.129 ms`, total `17.767 ms`, final `26` detections.
  - scale `8` `j3`: selector `3.189 ms`, materialize `4.513 ms`,
    quad `1.494 ms`, total `10.748 ms`, final `28` detections.
  - scale `8` `n21`: selector `0.826 ms`, materialize `1.468 ms`,
    quad `0.623 ms`, total `3.773 ms`, final `20` detections.
- ROI materialization scale sweep with component selector scale `4`:
  - ROI scale `4` preserves best quality but is slow.
  - ROI scale `6` slightly reduces time with mild quality loss.
  - ROI scale `8` and `12` lose too many detections.
- Verdict:
  this is the first broad signal family that recovers real hard stills without
  weak rescue, but the implementation is diagnostic and much too expensive.
  The next viable source change should compute these downsampled/blackhat
  components as the primary low-resolution evidence representation, then
  select fewer compact ROIs before real contour/quads/decode. It should avoid
  full sliding-window ranking and avoid full-resolution blackhat materialization
  over many large ROIs.

## 2026-06-03 low-res blackhat primary ROI source

Source change:

- Added an opt-in primary-path ROI source:
  `--low-res-blackhat-rois`.
- Added low-res blackhat controls:
  `--low-res-blackhat-scale`, `--low-res-blackhat-kernel`,
  `--low-res-blackhat-threshold`, `--low-res-blackhat-pad`,
  `--low-res-blackhat-max-rois`, `--low-res-blackhat-min-area`,
  `--low-res-blackhat-max-area`, `--low-res-blackhat-max-roi-area`,
  `--low-res-blackhat-suppress-overlap-x100`,
  `--low-res-blackhat-suppress-pad`, and `--low-res-blackhat-score`.
- Added score modes: `mean`, `sum`, `compact`, and `weak-dark`.
- Refactored the debug downsampled component selector into reusable
  `LowResBlackhatComponentRoiConfig` and
  `low_res_blackhat_component_rois`.
- Current wiring is diagnostic only: it appends ROI boxes in `run_total_only`
  before luma probes. It is not yet wired into realtime `detect_luma`.

Focused hard-case result with normal primary ROI quads, no weak rescue:

- Artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_low_res_blackhat_rois_diag_20260603`
- SHA:
  `447443cc256292feae21c423cc66e855151f06d62570bcdeb6102be54ade6046`
- `--low-res-blackhat-scale 4 --low-res-blackhat-max-rois 48`:
  `cap001=23` at `10.412 ms`, `j3=30` at `11.457 ms`,
  `cap010=13` at `7.590 ms`, `m1=8` at `3.872 ms`,
  `n21=17` at `3.358 ms`.
- `--low-res-blackhat-scale 6 --low-res-blackhat-max-rois 48`:
  `cap001=17` at `7.838 ms`, `j3=30` at `8.636 ms`,
  `cap010=14` at `4.919 ms`, `m1=8` at `2.910 ms`,
  `n21=17` at `2.599 ms`.
- `--low-res-blackhat-scale 8 --low-res-blackhat-max-rois 48`:
  `cap001=12` at `5.694 ms`, `j3=30` at `6.164 ms`,
  `cap010=14` at `4.128 ms`, `m1=8` at `2.631 ms`,
  `n21=17` at `2.245 ms`.

Budget sweep:

- Scale `6`, score modes `mean/sum/compact/weak-dark`, max ROIs
  `12/16/24/32`: low caps lose too much; score modes are mostly similar.
- Scale `4`:
  - max `16`: `cap001=12`, `j3=17`, `n21=13`.
  - max `24`: `cap001=18`, `j3=23`, `n21=16`.
  - max `32`: `cap001=23`, `j3=30`, `n21=17`.
  - max `40/48`: no useful extra recovery over max `32`.

Full-gate result for bounded scale-8 candidate:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/low_res_blackhat_rois_scale8_max32_fullgate_20260603_work`
- Command shape:
  `--profile cm5-universal-3000 --disable-weak-rescue
  --low-res-blackhat-rois --low-res-blackhat-scale 8
  --low-res-blackhat-max-rois 32`
- Robot detections: `3006`, passing the `>=3000` gate.
- Stills: `23 OK / 44 LOW / 1 HIGH`.
- Combined timing: avg `4.472 ms`, p50 `4.396 ms`, p95 `5.521 ms`,
  max `9.955 ms`.
- Robot timing: avg `4.506 ms`, p50 `4.401 ms`, p95 `5.503 ms`,
  max `9.955 ms`.
- Stills timing: avg `3.467 ms`, p50 `3.455 ms`, p95 `5.829 ms`,
  max `6.672 ms`.

Verdict:

- Reject this as the production detector direction.
- The signal family is real: downsampled dark/blackhat components recover
  `j3` fully and recover part of `cap001`/`n21` without weak rescue.
- The current implementation is the wrong cost shape. It makes every robot
  frame pay a 4-5 ms tax, still leaves most stills LOW, and cannot become a
  universal detector by tuning ROI count alone.
- The useful lesson is that a fast everything detector needs one fused
  low-resolution evidence pass that emits compact tag candidates directly.
  It should compute dark contrast, bright contrast, local variance, edge
  balance, and inner-vs-ring darkness together while the data is hot, then
  promote only a small bounded set of compact candidates into full-resolution
  contour/quads/decode.

## 2026-06-03 low-res blackhat scratch and sample-step check

Source change:

- Added reusable `LowResBlackhatScratch` for the low-res blackhat diagnostic
  path:
  `small`, `dilated`, `closed`, scratch image, active mask, solved mask,
  visited mask, component stack, extrema deque, and candidate vector.
- Changed `low_res_blackhat_component_rois` to reuse scratch instead of
  allocating every frame.
- Added `--low-res-blackhat-sample-step` to sample fewer pixels inside each
  downsample block.
- This is still diagnostic-only. It remains wired into `run_total_only`, not
  realtime `detect_luma`.

Verification:

- Local check:
  `cargo check -p eidos-benches --features rayon --bin video_aruco_component_prefilter`
  passed with the existing warning set.
- AArch64 GNU cross-link failed because the local host lacks an AArch64 glibc
  sysroot. A static musl diagnostic artifact was built instead with
  `CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld`.
- CM5 artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_low_res_scratch_sample_diag_20260603`
- SHA:
  `3d23c7f3167efaf5c2840959da93b67e12b194565eaaf1db2d0f7168787ba9fb`

Focused hard-case sweep:

- Command shape:
  `--profile cm5-universal-3000 --disable-weak-rescue
  --low-res-blackhat-rois --low-res-blackhat-scale 8
  --low-res-blackhat-max-rois 32
  --low-res-blackhat-sample-step <1|2|4>`
- Sample step `1`:
  - `cap001=12` at `5.857 ms`
  - `j3=30` at `6.244 ms`
  - `cap010=14` at `5.211 ms`
  - `m1=8` at `2.656 ms`
  - `n21=17` at `2.354 ms`
- Sample step `2`:
  - `cap001=11` at `4.896 ms`
  - `j3=30` at `5.586 ms`
  - `cap010=13` at `3.165 ms`
  - `m1=8` at `2.306 ms`
  - `n21=17` at `1.910 ms`
- Sample step `4`:
  - `cap001=11` at `5.431 ms`
  - `j3=29` at `4.335 ms`
  - `cap010=13` at `2.966 ms`
  - `m1=8` at `2.582 ms`
  - `n21=18` at `1.956 ms`

Full-gate result for sample step `2`:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/low_res_scratch_sample2_fullgate_20260603_work`
- Robot detections: `3007`, passing the `>=3000` gate.
- Stills: `23 OK / 44 LOW / 1 HIGH`.
- Combined timing: avg `3.575 ms`, p50 `3.473 ms`, p95 `4.631 ms`,
  p99 `5.452 ms`, max `8.030 ms`.
- Robot timing: avg `3.596 ms`, p50 `3.481 ms`, p95 `4.607 ms`,
  p99 `5.452 ms`, max `8.030 ms`.
- Stills timing: avg `2.948 ms`, p50 `2.683 ms`, p95 `5.078 ms`,
  max `5.996 ms`.
- Worst stills include `cap001=11` at `5.996 ms`, `j1=21` at
  `5.380 ms`, `j3=30` at `5.296 ms`.

Verdict:

- Reject this branch as a production direction.
- Scratch reuse and block sampling improve the low-res scale-8 p50 from the
  prior `4.396 ms` full-gate result to `3.473 ms`, but the quality class is
  unchanged and the every-frame tax is still multiple milliseconds.
- This shows the dominant cost is not just per-frame allocation. The
  downsample + morphology + component traversal + many ROI quads shape is
  fundamentally too heavy for the universal detector.
- Next source direction should drop downsampled blackhat morphology as the
  primary candidate source. Compute a small tile/cell descriptor in one pass
  instead:
  dark contrast, bright contrast, local range/variance, horizontal/vertical
  edge balance, and inner-vs-ring darkness. Connected components should happen
  over active tiles/cells, not low-res morphology pixels, and the result should
  emit a very small bounded candidate set before full-res contour/quads/decode.

## 2026-06-03 fused tile descriptor diagnostic

Source change:

- Added opt-in `--fused-tile-rois`.
- Added `--fused-tile-min-score`.
- Extended `LumaTileRoiScratch` with per-tile dark, bright, edge, and score
  buffers.
- Added `append_fused_tile_descriptor_rois`, a diagnostic primary ROI source
  that samples each tile once for mean/range and again for dark/bright/local
  edge counts, then activates tiles with a combined score plus local
  inner-vs-ring darkness check.
- The source appends ROI seeds before luma probes and weak rescue in
  `run_total_only`. It is not wired into realtime `detect_luma`.

Verification:

- Local check:
  `cargo check -p eidos-benches --features rayon --bin video_aruco_component_prefilter`
  passed with the existing warning set.
- Static AArch64 musl diagnostic artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_fused_tile_diag_20260603`
- SHA:
  `2413307e8a4f7cf38f983868c02d2742b047c479b355af24ce77f3c73fe2808e`

Focused sweep:

- Command shape:
  `--profile cm5-universal-3000 --disable-weak-rescue
  --fused-tile-rois --luma-tile-width <16|24|32>
  --luma-tile-height <16|24|32>
  --luma-tile-sample-step <4|6|8>
  --luma-tile-local-radius 2 --luma-tile-dilate 1
  --luma-tile-min-tiles 1 --luma-tile-pad 16
  --luma-tile-max-rois 32 --fused-tile-min-score <12|20|32>`
- Across the sweep:
  - `cap001` stayed at `2` detections.
  - `j3` stayed at `2` detections.
  - `cap010` stayed at `13` detections.
  - `m1` stayed at `8` detections.
  - `n21` stayed at `5` detections.
- Best timing examples:
  - `32x32`, sample `8`, score `20`: `cap001=2` at `1.813 ms`,
    `j3=2` at `1.832 ms`, `cap010=13` at `1.282 ms`,
    `m1=8` at `0.727 ms`, `n21=5` at `0.642 ms`.
  - `24x24`, sample `8`, score `12`: `cap001=2` at `1.722 ms`,
    `j3=2` at `1.865 ms`, `cap010=13` at `1.363 ms`,
    `m1=8` at `2.941 ms`, `n21=5` at `0.694 ms`.

ROI probe:

- Representative setting:
  `32x32`, sample `8`, score `20`.
- `cap001` no-rescue ROIs:
  `241:268:137:58;448:248:132:56;452:337:150:69;509:4:44:46;608:29:38:33;612:651:59:33;751:632:56:35;905:613:43:30`
- `cap001` fused-tile ROIs were identical. No useful candidate boxes were
  appended.
- `j3` no-rescue ROIs:
  `398:697:147:62;600:240:47:29;610:698:142:64;800:631:53:32`
- `j3` fused-tile ROIs were identical for the representative setting.
- Loose setting:
  `16x16`, sample `4`, score `1`,
  `--low-res-blackhat-max-roi-area 200000`.
  - `cap001` still appended no useful ROIs and stayed `2`.
  - `j3` added one ROI, `224:912:80:48`, but still stayed `2`.

Verdict:

- Reject this activation rule as a detector direction.
- The timing shape is much closer to the budget than low-res blackhat
  morphology, but the descriptor does not create useful missing-tag candidate
  boxes for the hard dim classes.
- Do not spend a full-gate run on this exact branch; focused cases already show
  no quality recovery.
- The next useful diagnostic should not just score whole tiles. It needs a
  local box proposal inside the tile grid, for example by collecting per-cell
  extrema/edge orientation and producing tag-scale rectangular windows from
  paired dark/bright edge structure, then sending only those compact boxes into
  normal contour/quads/decode.

## 2026-06-03 tile-window primary ROI diagnostic

Source change:

- Added opt-in `--tile-window-rois`.
- This reuses the existing `tile_ring_blackhat_rois` selector as a primary ROI
  source in `run_total_only`, before low-res blackhat and luma probes.
- It uses the existing `--dark-weak-blackhat-*` tile/window parameters but does
  not require weak rescue and does not enable the dark-weak blackhat materializer.
- This remains diagnostic-only and is not wired into realtime `detect_luma`.

Verification:

- Local check:
  `cargo check -p eidos-benches --features rayon --bin video_aruco_component_prefilter`
  passed with the existing warning set.
- Static AArch64 musl diagnostic artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_tile_window_diag_20260603`
- SHA:
  `e2e741c69637358cf94ce6b634498dc8db362fce0d5746ae7ecbe1f46b9e05ba`

Focused sweep:

- Command shape:
  `--profile cm5-universal-3000 --disable-weak-rescue --tile-window-rois
  --dark-weak-blackhat-tile <16|24|32>
  --dark-weak-blackhat-inner <3|5|7|9>
  --dark-weak-blackhat-ring <1|2>
  --dark-weak-blackhat-pad 16
  --dark-weak-blackhat-max-rois <16|32>
  --dark-weak-blackhat-ring-threshold-x100 <75|100>
  --dark-weak-blackhat-merge-overlap-x100 35`
- Full-sample sweep highlights:
  - `16:5:2:max16:thr100`: `cap001=2` at `4.240 ms`,
    `j3=13` at `4.686 ms`, `n21=6` at `1.550 ms`.
  - `16:7:2:max16:thr100`: `cap001=3` at `5.062 ms`,
    `j3=15` at `4.600 ms`, `n21=6` at `2.144 ms`.
  - `16:9:2:max16:thr100`: `cap001=6` at `4.922 ms`,
    `j3=9` at `4.914 ms`, `n21=6` at `2.135 ms`.
  - `16:7:2:max32:thr75`: `cap001=8` at `5.615 ms`,
    `j3=18` at `5.715 ms`, `n21=6` at `2.123 ms`.
  - `24:5:2:max32:thr75`: `cap001=6` at `6.403 ms`,
    `j3=15` at `5.986 ms`, `n21=6` at `2.845 ms`.
- `cap010` stayed around `13-14`, `m1` stayed `8`; this diagnostic does not
  help those classes.

Budget sweep:

- Command shape used tile sample `2` or `4` plus max windows `8` or `12`.
- Best-ish budget points:
  - `16:7:2:max8:thr75:sample4`: `cap001=3` at `2.646 ms`,
    `j3=7` at `2.552 ms`, `cap010=13` at `2.185 ms`,
    `n21=6` at `1.491 ms`.
  - `16:7:2:max12:thr75:sample2`: `cap001=4` at `3.257 ms`,
    `j3=12` at `3.167 ms`, `cap010=13` at `2.604 ms`,
    `n21=6` at `1.545 ms`.
  - `24:5:2:max8:thr75:sample2`: `cap001=3` at `2.825 ms`,
    `j3=4` at `2.582 ms`, `cap010=14` at `2.256 ms`,
    `n21=6` at `1.745 ms`.

Verdict:

- Reject this exact selector as a production direction.
- It proves compact tag-scale windows over a tile grid can recover some hard
  `j3`/`cap001` detections without weak rescue, but mean inner-vs-ring darkness
  is not selective enough.
- The useful recovery point (`j3=18`, `cap001=8`) costs `5-6 ms` and is still
  far below the retained weak-rescue quality.
- The budgeted point is closer to the desired timing shape but recovers too
  little (`j3<=12`, `cap001<=4`).
- Next source direction should keep bounded compact windows, but rank them with
  structure instead of tile mean contrast: paired dark/bright edges, row/column
  run balance, corner-like extrema, and aspect-aware suppression. The window
  selector must reject background darkness before full-res contour/quads/decode.

## 2026-06-03 tile-window edge-score diagnostic

Source change:

- Added opt-in `--tile-window-edge-score`.
- Extended `TileRingBlackhatRoiConfig` with `edge_score`.
- When enabled, the tile-window selector still requires inner-vs-ring darkness
  but ranks candidates with additional balanced side contrast:
  left/right/top/bottom outer-minus-inner edge scores plus opposing-edge
  balance. Existing dark-weak blackhat calls keep the old mean-only score.

Verification:

- Local check:
  `cargo check -p eidos-benches --features rayon --bin video_aruco_component_prefilter`
  passed with the existing warning set.
- Static AArch64 musl diagnostic artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_tile_window_edge_diag_20260603`
- SHA:
  `a66b2ef2e9827a8613da6ee5e8a52454d5b2f2c2d80aae03161c65573a77da8c`

Focused result:

- Command shape:
  `--profile cm5-universal-3000 --disable-weak-rescue --tile-window-rois
  --tile-window-edge-score --dark-weak-blackhat-tile <...>
  --dark-weak-blackhat-inner <...> --dark-weak-blackhat-ring <...>
  --dark-weak-blackhat-pad 16 --dark-weak-blackhat-max-rois <...>
  --dark-weak-blackhat-ring-threshold-x100 <...>
  --dark-weak-blackhat-tile-sample-x <...>
  --dark-weak-blackhat-tile-sample-y <...>`
- High-recall comparison points:
  - `16:7:2:max16:thr100:sample1`: `cap001=7` at `4.668 ms`,
    `j3=17` at `5.234 ms`.
  - `16:7:2:max32:thr75:sample1`: `cap001=10` at `5.818 ms`,
    `j3=20` at `5.740 ms`.
  - `24:5:2:max32:thr75:sample1`: `cap001=7` at `6.000 ms`,
    `j3=17` at `6.580 ms`.
- Budget comparison points:
  - `16:7:2:max8:thr75:sample4`: `cap001=4` at `2.811 ms`,
    `j3=11` at `2.500 ms`.
  - `16:7:2:max12:thr75:sample2`: `cap001=6` at `3.322 ms`,
    `j3=14` at `2.980 ms`.
  - `24:5:2:max8:thr75:sample2`: `cap001=3` at `2.802 ms`,
    `j3=4` at `2.780 ms`.
- `cap010` remains `13-14`, `m1` remains `8`, and `n21` remains `6`.

ROI probe:

- Representative budget setting:
  `16:7:2:max12:thr75:sample2`.
- `cap001` total `3.350 ms`, `6` detections.
  The ROI list contains the normal no-rescue ROIs plus many broad `144x144`
  windows, for example:
  `80:400:144:144`, `128:160:144:144`, `176:384:144:144`,
  `208:96:144:144`, `320:368:144:144`, `336:224:144:144`,
  `544:192:144:144`, `656:432:144:144`, `752:336:144:144`,
  `832:256:144:144`, `960:368:144:144`, `976:192:144:144`.
- `j3` total `3.133 ms`, `14` detections.
  Added windows are also broad `144x144` boxes, e.g.
  `256:544:144:144`, `416:544:144:144`, `448:416:144:144`,
  `528:208:144:144`, `576:416:144:144`, `592:544:144:144`,
  `640:208:144:144`, `736:208:144:144`, `752:544:144:144`,
  `848:208:144:144`, `944:208:144:144`, `960:368:144:144`.

Verdict:

- Reject as a production direction, but keep the result as a better diagnostic
  signal than mean-only tile windows.
- Edge-balanced scoring improves recovery over mean-only selection:
  `j3` improves from `18` to `20` at the high-cost max32 point, and the
  budgeted max12 point improves to `j3=14`, `cap001=6`.
- The remaining failure class is no longer "no candidate signal"; it is
  "candidate boxes are too coarse." The selector emits many `144x144` windows,
  so full-res contour/quads/decode still pays too much and misses many tags.
- Next iteration should keep the structural window score but fit/shrink each
  selected window before full-res quad extraction: find row/column edge extrema
  or dark/bright run bounds inside the selected window and emit tag-sized boxes,
  not fixed 144x144 tiles.

## 2026-06-03 tile-window shrink/tight-pad diagnostics

Source change:

- Added opt-in `--tile-window-shrink-fit` to the tile-window diagnostic path.
- First implementation tried a raw-luma row/column projection fit inside each
  selected tile window. It computed projection means, searched for paired
  falling/rising dark-square edges, and emitted the fitted padded ROI.
- After timing showed the raw projection pass was too expensive, the flag was
  changed to a zero-extra-pass tight-pad variant: selected structural tile
  windows use the same tile rectangle but reduce the window pad from the normal
  `16 px` to at most `4 px`.
- Existing dark-weak blackhat rescue calls keep `shrink_fit: false`; this remains
  diagnostic-only.

Verification:

- Local check:
  `cargo check -p eidos-benches --features rayon --bin video_aruco_component_prefilter`
  passed with the existing warning set.

Raw-projection artifact:

- Binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_tile_window_shrink_fit_diag_20260603`
- SHA:
  `628adf5e87fa49d2e906ab4501e31f0cde183e24ba7c5060334b94f5ebf02647`
- Focused output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tile_window_shrink_fit_focused_20260603_work`
- Command shape:
  `--profile cm5-universal-3000 --disable-weak-rescue --tile-window-rois
  --tile-window-edge-score --tile-window-shrink-fit
  --dark-weak-blackhat-tile 16 --dark-weak-blackhat-inner 7
  --dark-weak-blackhat-ring 2 --dark-weak-blackhat-pad 16
  --dark-weak-blackhat-max-rois 12
  --dark-weak-blackhat-ring-threshold-x100 75
  --dark-weak-blackhat-tile-sample-x 2
  --dark-weak-blackhat-tile-sample-y 2`
- Focused comparison vs the same binary/args without `--tile-window-shrink-fit`:
  - no shrink: `cap001=6 @ 3.401 ms`, `j3=14 @ 3.726 ms`,
    `cap010=13 @ 2.315 ms`, `m1=8 @ 1.666 ms`, `n21=6 @ 2.024 ms`.
  - raw projection shrink: `cap001=4 @ 6.589 ms`, `j3=13 @ 5.479 ms`,
    `cap010=14 @ 3.737 ms`, `m1=8 @ 3.060 ms`, `n21=12 @ 2.897 ms`.
- Stage timing showed the regression came from selector-side work:
  - `cap001` no-shrink `ccl_roi_select=1.08 ms`, `roi_quads=1.71 ms`,
    `detector_total=3.37 ms`.
  - `cap001` raw projection shrink `ccl_roi_select=4.14 ms`,
    `roi_quads=1.48 ms`, `detector_total=6.26 ms`.
  - `n21` raw projection recovered more IDs and reduced `roi_quads`
    (`1.29 ms -> 600 us`) but still raised total (`1.98 ms -> 2.96 ms`)
    because `ccl_roi_select` rose to `1.97 ms`.

Tight-pad artifact:

- Binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_tile_window_tight_pad_diag_20260603`
- SHA:
  `1f8e42e9017716b597febdee6533331b201da33de524504f0a6b5a0eb66c8653`
- Focused output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tile_window_tight_pad_focused_20260603_work`
- Same command shape as above; `--tile-window-shrink-fit` now means tight pad.
- Focused comparison:
  - no shrink: `cap001=6 @ 3.498 ms`, `j3=14 @ 3.189 ms`,
    `cap010=13 @ 2.318 ms`, `m1=8 @ 1.684 ms`, `n21=6 @ 1.984 ms`.
  - tight pad: `cap001=2 @ 3.483 ms`, `j3=10 @ 3.192 ms`,
    `cap010=13 @ 2.761 ms`, `m1=8 @ 1.518 ms`, `n21=5 @ 2.082 ms`.

Verdict:

- Reject both shrink variants as production directions.
- Raw projection fitting proves that smaller boxes can reduce `roi_quads` on
  some cases, but the fitting operation itself is far too expensive in the
  selector stage and the fit damages `cap001`/`j3` recall.
- Tight-pad fitting proves that the issue is not merely the `16 px` border
  around the tile windows; cutting that pad loses real tags and does not reduce
  total time.
- Updated failure class: structural tile-window evidence is too weak/coarse to
  become the candidate representation. The detector needs cheaper, tag-shaped
  evidence before full-res contouring, not broad windows followed by expensive
  fit/contour attempts.
- Next direction: build a fused bright/dark edge candidate primitive from data
  already touched by the main pass: paired horizontal/vertical dark-to-bright and
  bright-to-dark runs, tile-level edge counts, and component bounds. The goal is
  to produce tag-shaped seed boxes or quads directly enough that full-res contour
  work stays bounded, while still ending in normal corner extraction/decode.

## 2026-06-03 horizontal and dual-edge run diagnostics

Source change:

- Added opt-in `--dual-edge-rois`.
- For `--binary-path runs`, `--dual-edge-rois` forces the existing one-pass
  adaptive dark+bright run emitter, without requiring bright-component CCL.
- Added `append_dual_edge_pair_rois`, which builds horizontal edge-pair ROI
  proposals from both dark and bright `BinaryRun` streams using the same
  `--horizontal-edge-*` run length, slop, pad, and max-ROI parameters.
- Existing `--horizontal-edge-rois` was measured first as the dark-only
  compact-run baseline.

Verification:

- Local check:
  `cargo check -p eidos-benches --features rayon --bin video_aruco_component_prefilter`
  passed with the existing warning set.
- Static AArch64 musl diagnostic artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_dual_edge_diag_20260603`
- SHA:
  `f753c0a39e229012f23e88bb3985f8e86921dd70b4b06e19835aadc5ca47cb11`

Dark-only horizontal edge result:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/horizontal_edge_focused_20260603_work`
- Command shape:
  `--profile cm5-universal-3000 --disable-weak-rescue --horizontal-edge-rois
  --horizontal-edge-min-run <...> --horizontal-edge-max-run <...>
  --horizontal-edge-pad <...> --horizontal-edge-x-slop <...>
  --horizontal-edge-max-rois <...>`
- Focused sweep:
  - `24:220:12:16:128`: `cap001=2 @ 4.510 ms`,
    `j3=2 @ 7.275 ms`, `cap010=13 @ 2.137 ms`,
    `m1=8 @ 0.605 ms`, `n21=5 @ 0.866 ms`.
  - `16:180:8:20:128`: `cap001=4 @ 3.751 ms`,
    `j3=2 @ 6.138 ms`, `cap010=13 @ 1.933 ms`,
    `m1=8 @ 0.595 ms`, `n21=5 @ 0.937 ms`.
  - `12:160:6:24:192`: `cap001=4 @ 4.323 ms`,
    `j3=2 @ 6.999 ms`, `cap010=13 @ 2.853 ms`,
    `m1=8 @ 0.646 ms`, `n21=5 @ 0.865 ms`.
  - `8:140:4:28:256`: `cap001=4 @ 5.143 ms`,
    `j3=3 @ 5.986 ms`, `cap010=13 @ 3.116 ms`,
    `m1=8 @ 0.746 ms`, `n21=5 @ 1.006 ms`.

Dual-edge result:

- First run with the retained profile radius failed immediately:
  `adaptive mean dual run output currently requires radius 3`.
- Radius-3 focused output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/dual_edge_radius3_focused_20260603_work`
- Command shape:
  `--profile cm5-universal-3000 --disable-weak-rescue --binary-path runs
  --mask-radius 3 --dual-edge-rois --horizontal-edge-* <sweep>`
- Focused sweep returned zero detections for every case/setting:
  - `24:220:12:16:128`: `cap001=0 @ 1.394 ms`,
    `j3=0 @ 1.822 ms`, `cap010=0 @ 0.935 ms`,
    `m1=0 @ 1.285 ms`, `n21=0 @ 1.094 ms`.
  - `16:180:8:20:128`: `cap001=0 @ 1.346 ms`,
    `j3=0 @ 1.814 ms`, `cap010=0 @ 1.192 ms`,
    `m1=0 @ 0.476 ms`, `n21=0 @ 0.609 ms`.
  - `12:160:6:24:192`: `cap001=0 @ 1.304 ms`,
    `j3=0 @ 1.836 ms`, `cap010=0 @ 0.861 ms`,
    `m1=0 @ 0.457 ms`, `n21=0 @ 0.747 ms`.
  - `8:140:4:28:256`: `cap001=0 @ 1.298 ms`,
    `j3=0 @ 1.899 ms`, `cap010=0 @ 0.860 ms`,
    `m1=0 @ 0.459 ms`, `n21=0 @ 0.765 ms`.

Radius-3 baseline comparison:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/runs_radius3_baseline_focused_20260603_work`
- `runs_r3` without dual-edge:
  `cap001=0 @ 1.070 ms`, `j3=0 @ 1.289 ms`,
  `cap010=7 @ 1.340 ms`, `m1=3 @ 0.617 ms`, `n21=0 @ 0.494 ms`.
- `runs_r3_dual` with `--dual-edge-rois`:
  `cap001=0 @ 1.332 ms`, `j3=0 @ 1.770 ms`,
  `cap010=0 @ 0.820 ms`, `m1=0 @ 0.490 ms`, `n21=0 @ 0.658 ms`.

Verdict:

- Reject dark-only horizontal edge ROIs: they are slow on `j3` and recover almost
  nothing in the hard dim classes.
- Reject this row-run dual-edge implementation as a production direction:
  the available one-pass dual dark+bright run emitter is currently constrained
  to `mask_radius=3`, and that radius destroys detector quality on the focused
  stills before the edge proposal has a useful chance.
- The fused-polarity idea remains plausible, but it needs to be implemented on
  the production compact-run/high-pass path or by extending the dual-polarity
  emitter beyond radius 3. Re-routing the detector through `--binary-path runs
  --mask-radius 3` is not a viable shortcut.

## 2026-06-03 compact dual-edge diagnostic

Source change:

- Extended opt-in `--dual-edge-rois` for the production `CompactRuns` path.
- When `--dual-edge-rois` is enabled and the binary path is compact runs, the
  detector now runs a diagnostic second compact high-pass pass with
  `ThresholdPolarity::Binary` to collect bright compact runs.
- Added `append_compact_dual_edge_pair_rois`, which pairs horizontal edge runs
  from the normal dark compact bands and the diagnostic bright compact bands.
- This is intentionally diagnostic: it proves/rejects fused-polarity compact
  edge-pair signal before spending time on a one-pass SIMD implementation.

Verification:

- Local check:
  `cargo check -p eidos-benches --features rayon --bin video_aruco_component_prefilter`
  passed with the existing warning set.
- Static AArch64 musl diagnostic artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_compact_dual_edge_diag_20260603`
- SHA:
  `7258f2bc46fe235d172776dd5d0b1ee12270ab468c811fc02a414e70d56c5c08`

Focused sweep:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/compact_dual_edge_focused_20260603_work`
- Command shape:
  `--profile cm5-universal-3000 --disable-weak-rescue --dual-edge-rois
  --horizontal-edge-min-run <...> --horizontal-edge-max-run <...>
  --horizontal-edge-pad <...> --horizontal-edge-x-slop <...>
  --horizontal-edge-max-rois <...>`
- Results:
  - `24:220:12:16:128`: `cap001=5 @ 9.263 ms`,
    `j3=2 @ 3.716 ms`, `cap010=13 @ 2.536 ms`,
    `m1=8 @ 2.615 ms`, `n21=5 @ 1.178 ms`.
  - `16:180:8:20:128`: `cap001=6 @ 5.694 ms`,
    `j3=2 @ 3.920 ms`, `cap010=13 @ 9.923 ms`,
    `m1=8 @ 2.588 ms`, `n21=5 @ 1.530 ms`.
  - `12:160:6:24:192`: `cap001=6 @ 4.725 ms`,
    `j3=2 @ 4.181 ms`, `cap010=13 @ 3.089 ms`,
    `m1=8 @ 2.514 ms`, `n21=5 @ 1.438 ms`.
  - `8:140:4:28:256`: `cap001=7 @ 4.569 ms`,
    `j3=2 @ 4.405 ms`, `cap010=13 @ 2.940 ms`,
    `m1=8 @ 2.758 ms`, `n21=5 @ 1.559 ms`.

Same-binary baseline comparison:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/compact_dual_edge_baseline_focused_20260603_work`
- Baseline command:
  `--profile cm5-universal-3000 --disable-weak-rescue`
- Dual command:
  same baseline plus
  `--dual-edge-rois --horizontal-edge-min-run 8
  --horizontal-edge-max-run 140 --horizontal-edge-pad 4
  --horizontal-edge-x-slop 28 --horizontal-edge-max-rois 256`
- Baseline:
  `cap001=2 @ 1.576 ms`, `j3=2 @ 1.421 ms`,
  `cap010=13 @ 1.040 ms`, `m1=8 @ 0.565 ms`, `n21=5 @ 0.648 ms`.
- Dual compact edge:
  `cap001=7 @ 4.821 ms`, `j3=2 @ 4.376 ms`,
  `cap010=13 @ 3.077 ms`, `m1=8 @ 3.345 ms`, `n21=5 @ 1.498 ms`.

Verdict:

- Reject compact dual horizontal edge-pair ROIs as a production direction.
- It proves fused polarity has some signal for `cap001` (`2 -> 7`), but it does
  not touch the important `j3` dim failure class and the diagnostic second pass
  plus ROI work is far too expensive.
- Because `j3` remains `2`, optimizing this exact edge-pair proposal into a
  one-pass NEON/compact implementation would not solve the current target
  failure. The candidate shape is wrong, not merely the implementation cost.
- Next useful direction: use fused dark+bright compact evidence to generate
  connected tag-sized components or corner/quad primitives, not horizontal edge
  pairs. The evidence must preserve 2D structure before contouring; pairing
  row-runs alone loses too much geometry in dim board cases.

## 2026-06-03 fused compact component diagnostic

Source change:

- Added opt-in `--fused-compact-component-rois`.
- When enabled on the production `CompactRuns` path, the detector runs the same
  diagnostic second bright compact high-pass pass used by `--dual-edge-rois`.
- It then unions the normal dark compact bands with the bright compact bands
  using `rebuild_union_compact_run_bands(..., merge_gap=0)`.
- The union bands are fed through a separate run-length CCL scratch, so the
  primary detector component state is not disturbed.
- Fused union component ROIs are appended into the normal contour/quad/decode
  path. These are still diagnostic seeds, not final detections.

Verification:

- Local check:
  `cargo check -p eidos-benches --features rayon --bin video_aruco_component_prefilter`
  passed with the existing warning set.
- Static AArch64 musl diagnostic artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_fused_compact_component_diag_20260603`
- SHA:
  `d2a71343f2b104794a1cb18c9a44b8d967cf275ced4c337f73ee1641fd97cc07`

Focused default-filter result:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/fused_compact_component_focused_20260603_work`
- Command shape:
  `--profile cm5-universal-3000 --disable-weak-rescue
  --fused-compact-component-rois --horizontal-edge-max-rois <32|128|512>`
- Same-binary baseline:
  `cap001=2 @ 1.385 ms`, `j3=2 @ 1.307 ms`,
  `cap010=13 @ 1.021 ms`, `m1=8 @ 0.568 ms`, `n21=5 @ 0.518 ms`.
- Fused default filter:
  - max32: `cap001=2 @ 2.407 ms`, `j3=2 @ 2.335 ms`,
    `cap010=13 @ 1.563 ms`, `m1=8 @ 1.063 ms`, `n21=5 @ 0.900 ms`.
  - max128: `cap001=2 @ 2.030 ms`, `j3=2 @ 2.323 ms`,
    `cap010=13 @ 2.025 ms`, `m1=8 @ 0.949 ms`, `n21=5 @ 0.902 ms`.
  - max512: `cap001=2 @ 2.001 ms`, `j3=2 @ 2.430 ms`,
    `cap010=13 @ 1.579 ms`, `m1=8 @ 0.943 ms`, `n21=5 @ 0.913 ms`.

Focused relaxed-filter result:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/fused_compact_component_relaxed_focused_20260603_work`
- Command shape:
  baseline plus `--fused-compact-component-rois` with relaxed main component
  gates:
  - `--horizontal-edge-max-rois 128 --min-extent-percent 5 --min-area 120`
  - `--horizontal-edge-max-rois 256 --min-extent-percent 1 --min-area 80`
  - `--horizontal-edge-max-rois 512 --min-extent-percent 0 --min-area 40`
- Results:
  - extent5/minarea120/max128:
    `cap001=10 @ 3.618 ms`, `j3=2 @ 3.365 ms`,
    `cap010=13 @ 2.102 ms`, `m1=8 @ 1.139 ms`, `n21=7 @ 1.041 ms`.
  - extent1/minarea80/max256:
    `cap001=10 @ 6.093 ms`, `j3=2 @ 3.936 ms`,
    `cap010=13 @ 2.584 ms`, `m1=8 @ 2.003 ms`, `n21=7 @ 1.054 ms`.
  - extent0/minarea40/max512:
    `cap001=10 @ 6.965 ms`, `j3=2 @ 3.484 ms`,
    `cap010=13 @ 2.664 ms`, `m1=8 @ 2.016 ms`, `n21=7 @ 1.165 ms`.

Verdict:

- Reject as production direction in this form.
- Default fused connected components add cost and recover nothing.
- Relaxing component gates proves the union signal can recover real `cap001`
  detections (`2 -> 10`) and a little `n21` (`5 -> 7`), but `j3` remains stuck
  at `2` across every setting.
- Because the most important dim failure class does not move, optimizing this
  exact union-component ROI path is not enough.
- Updated failure class: `j3` is not missing because dark/bright compact
  evidence lacks simple connected components; the expected tag evidence is still
  either fragmented, merged into non-tag geometry, or disappearing before a
  tag-shaped component exists. The next diagnostic needs to inspect fused
  component/ROI geometry on `j3`, not just counts.

## 2026-06-03 j3 fused geometry and mask sensitivity

Geometry dump:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/fused_compact_component_geometry_20260603_work`
- Binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_fused_compact_component_diag_20260603`
- SHA:
  `d2a71343f2b104794a1cb18c9a44b8d967cf275ced4c337f73ee1641fd97cc07`
- `j3` baseline:
  `2 detections @ 1.467 ms`, `4` ROIs, IDs `26;27`.
  Final ROIs:
  `398:697:147:62`, `610:698:142:64`, plus two small non-board ROIs.
- `j3` fused relaxed:
  `2 detections @ 3.544 ms`, `32` ROIs, IDs still `26;27`.
  Stage timing:
  `ccl_roi_select=612.78 us`, `roi_quads=1.07 ms`, `decode_post=207.85 us`.
  The added ROIs are mostly off-board scene fragments or small lower-board
  pieces. Visual overlay confirms the visible upper/middle board tags are not
  being converted into tag-shaped ROIs.
- `cap001` fused relaxed:
  `10 detections @ 3.667 ms`, `45` ROIs.
  The added ROIs form a dense set over the board and align with decoded tag
  boxes. This explains why the same fused-component diagnostic helps `cap001`
  but not `j3`.

Mask radius/offset sweep:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/mask_radius_offset_j3_probe_20260603_work`
- Command shape:
  `--profile cm5-universal-3000 --disable-weak-rescue
  --mask-radius <3|5|7|9|11> --mask-offset <2|4|6|8|9|11|13>`
- Result:
  `j3` stayed pinned at `2` detections for every radius/offset combination
  that produced any detections at all. Radius `3` mostly collapsed to zero.
- In contrast, `cap001` moved strongly with radius/offset:
  examples include `radius=5 offset=2 -> 13 detections @ 2.534 ms`,
  `radius=7 offset=4 -> 13 detections @ 2.477 ms`, and
  `radius=11 offset=4 -> 14 detections @ 3.200 ms`.
- Conclusion:
  `j3` is not a simple high-pass radius/offset tuning failure.

Gradient-edge probe:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/gradient_edge_j3_probe_20260603_work`
- Command shape:
  `--profile cm5-universal-3000 --disable-weak-rescue
  --mask-mode gradient-edge --fixed-threshold <8|12|16|20|24|32>
  --binary-path compact-runs`
- Result:
  all focused cases decoded `0` detections under gradient-edge.
  `j3` cost stayed high, roughly `7.295-8.944 ms`.
- Conclusion:
  raw pixel gradient edges produce candidate ROIs but not usable quads/decodes
  and are far too slow in the current path.

Verdict:

- `j3` first failing stage is now classified more narrowly:
  visible upper/middle board tags are not becoming tag-shaped mask components or
  usable fused-component ROIs. The signal is not recovered by high-pass
  radius/offset tuning, dark+bright union components, horizontal edge pairs, or
  raw gradient-edge masks.
- The likely missing primitive is a tag-grid/corner evidence operator that works
  directly on the low-contrast internal black/white cell structure, not on
  connected foreground components. It must produce tag-shaped quad seeds while
  keeping the normal corner/decode verifier as the final authority.
- Next implementation target should be a bounded sampled tag-lattice/corner
  proposal over hard dim frames: use small fixed-size windows over likely tag
  scale, score the 16h5 internal grid contrast/orientation cheaply, then send
  only high-scoring boxes to the existing quad/corner/decode path. It must be
  measured as a diagnostic first because broad sliding search can easily blow
  the tail.

## 2026-06-03 sampled tag ROI diagnostic

Purpose:

- Test whether direct 6x6 tag-cell evidence can recover visible dim tags
  without board-layout prediction, filename checks, neighbor assumptions, or
  the frame-scale weak-rescue trace.
- The diagnostic proposes ROIs only. Final detections still come from the
  normal contour/quad/decode verifier with hamming-zero decodes and real corner
  output.

Artifacts:

- Point-sampled first version:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_sampled_tag_rois_diag_20260603`
- SHA:
  `6ad5bbc41fd6ad0c8bb09345ba52ee4c4673038cfc8830d9f7e99f9f17a420d0`
- Integral-image version:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_sampled_tag_integral_diag_20260603`
- SHA:
  `25d501c5e2ac44ed9111e34e3bda9cec1b59a32cecca131b6610df2fbba197a1`

Focused outputs:

- Point-sampled:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/sampled_tag_rois_focused_20260603_work`
- Integral full scale range:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/sampled_tag_integral_focused_20260603_work`
- Integral narrow scale sweep:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/sampled_tag_integral_narrow_focused_20260603_work`

Commands:

- Baseline isolated the diagnostic by disabling weak rescue:
  `--profile cm5-universal-3000 --disable-weak-rescue`
- Sampled ROI diagnostic:
  `--profile cm5-universal-3000 --disable-weak-rescue --sampled-tag-rois
  --sampled-tag-min-score 150 --sampled-tag-max-rois 64`
- Local-mask variant additionally used:
  `--roi-quads-local-mask`

Results:

- Point-sampled exhaustive scan proved the signal exists but is far too slow:
  `j3 4 detections @ 156.513 ms`, `cap001 4 @ 115.628 ms`,
  `n21 7 @ 33.357 ms`.
- Integral-image means reduced cost but remained far outside budget and did not
  keep the `j3` recovery:
  `j3 2 @ 50.997 ms`, `cap001 4 @ 37.193 ms`,
  `cap010 14 @ 35.178 ms`, `m1 8 @ 9.100 ms`, `n21 7 @ 9.305 ms`.
- Narrowing the scale band still rejected the path:
  `44..68 px` produced `j3 2 @ 29.033 ms`, `cap001 2 @ 22.783 ms`,
  `cap010 14 @ 20.580 ms`, `m1 8 @ 6.337 ms`, `n21 7 @ 6.725 ms`.

Verdict:

- Reject exhaustive sampled tag ROI scanning as a production direction.
- Keep the signal: direct border/outside-ring/internal-grid evidence can create
  real decodable boxes on some hard dim cases (`cap001`, `n21`, and the
  point-sampled `j3` run), and those detections have real decoded corners.
- The cost failure is the window enumeration, not the statistic itself. The
  next viable version must derive a bounded candidate-center set from already
  cheap data, such as compact-run fragments, tile summaries, or coarse dark
  border evidence, then apply the grid/ring score only to those candidates.
- A broad sliding lattice, even with integral-image means, will keep the still
  tail high forever.

## 2026-06-03 sampled tag run-seed diagnostic

Purpose:

- Replace the rejected full-frame sampled scan with a bounded candidate source:
  compact dark high-pass runs from the existing `compact-runs` mask path.
- For each selected run, estimate a small set of possible tag-centered square
  windows, score those windows with the same integral-image 6x6
  border/ring/grid statistic, then pass only accepted ROIs through the normal
  contour/quad/decode verifier.
- This remains diagnostic-only: no IDs or corners are synthesized.

Artifacts:

- Full fanout run-seed diagnostic:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_sampled_tag_run_seed_diag_20260603`
- SHA:
  `da900db56e34e68509fa04a523617dd6c909a861d6d7e26a9f8cd55851fae46e`
- Reduced fanout run-seed diagnostic:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_sampled_tag_run_seed_lite_diag_20260603`
- SHA:
  `3a936c5dfda1bc7b700a3e6064cca0cb9a513adb4e59fa108c02f72c12264623`

Focused outputs:

- Full fanout:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/sampled_tag_run_seed_focused_20260603_work`
- Reduced fanout:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/sampled_tag_run_seed_lite_focused_20260603_work`

Commands:

- Baseline:
  `--profile cm5-universal-3000 --disable-weak-rescue`
- Run-seed:
  `--profile cm5-universal-3000 --disable-weak-rescue
  --sampled-tag-run-seed-rois --sampled-tag-min-score 150
  --sampled-tag-max-rois 64`
- Swept:
  `--sampled-tag-min-score 180`,
  `--sampled-tag-max-run-seeds 512`, and
  `--sampled-tag-max-run-seeds 128`.

Results:

- Full fanout proved compact-run seeds can find real missed dim tags, but only
  at unacceptable cost:
  `j3 8 detections @ 35.026 ms`, `cap001 3 @ 33.788 ms`,
  `n21 7 @ 5.081 ms`.
- Capping to `512` seeds reduced cost but also reduced recovery:
  `j3 4 @ 14.196 ms`, `cap001 3 @ 12.334 ms`,
  `n21 7 @ 5.221 ms`.
- Capping to `128` seeds was still too slow for the target and lost `j3`
  recovery:
  `j3 2 @ 8.498 ms`, `cap001 2 @ 7.172 ms`,
  `n21 6 @ 3.466 ms`.
- Reduced fanout lowered cost but removed the useful recovery:
  default run-seed-lite produced `j3 2 @ 18.424 ms`,
  `cap001 3 @ 15.184 ms`, `n21 5 @ 2.656 ms`.
  The `512` seed variant produced `j3 2 @ 9.925 ms`,
  `cap001 3 @ 8.449 ms`, `n21 5 @ 2.604 ms`.

Verdict:

- Reject compact-run-seeded sampled tag ROIs in this form.
- The signal is real: high-pass run fragments can seed ROIs that decode extra
  real hamming-zero tags on hard dim stills.
- The cheapness problem remains unsolved: useful recovery depends on too many
  run-derived hypotheses, and aggressive fanout/seed caps drop the recovered
  tags before cost enters the timing budget.
- Next viable direction is not more run-seed spray. It needs a stronger
  first-stage candidate-center reducer, probably a tile-level border/corner
  statistic or a fused dark+bright coarse descriptor that ranks centers before
  the 6x6 verifier.

## 2026-06-03 sampled tag tile-seed diagnostic

Purpose:

- Test the next proposed reducer after run-seed rejection: rank coarse
  tile-level dark/contrast centers first, then apply the integral-image 6x6
  tag border/ring/grid score only around the top tile seeds.
- The diagnostic still only proposes ROIs. Final detections are produced by the
  normal contour/quad/decode verifier.

Artifact:

- Binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_sampled_tag_tile_seed_diag_20260603`
- SHA:
  `09cc46f1475a7423eeb719a0075c2fb97743ff9013576def0c0eb4780e88cf15`
- Focused output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/sampled_tag_tile_seed_focused_20260603_work`

Commands:

- Baseline:
  `--profile cm5-universal-3000 --disable-weak-rescue`
- Tile-seed:
  `--profile cm5-universal-3000 --disable-weak-rescue
  --sampled-tag-tile-seed-rois --sampled-tag-min-score 150
  --sampled-tag-max-rois 64 --sampled-tag-max-tile-seeds <192|96|48>`
- Additional probes:
  `--sampled-tag-min-score 180` and `--luma-tile-width 8
  --luma-tile-height 8`.

Results:

- Baseline stills:
  `j3 2 @ 1.416 ms`, `cap001 2 @ 1.479 ms`,
  `cap010 13 @ 1.673 ms`, `m1 8 @ 0.606 ms`, `n21 5 @ 0.538 ms`.
- `192` tile seeds:
  `j3 2 @ 19.466 ms`, `cap001 3 @ 12.987 ms`,
  `cap010 13 @ 13.135 ms`, `m1 8 @ 6.343 ms`, `n21 5 @ 5.599 ms`.
- `96` tile seeds:
  `j3 2 @ 13.044 ms`, `cap001 3 @ 11.562 ms`,
  `cap010 13 @ 9.582 ms`, `m1 8 @ 4.338 ms`, `n21 6 @ 4.457 ms`.
- `48` tile seeds:
  `j3 2 @ 11.549 ms`, `cap001 2 @ 9.258 ms`,
  `cap010 13 @ 8.891 ms`, `m1 8 @ 3.478 ms`, `n21 5 @ 3.395 ms`.
- Higher score and `8x8` tiles did not recover `j3` and remained slow.

Verdict:

- Reject tile-seeded sampled tag ROIs in this form.
- The coarse tile reducer is not strong enough: it either keeps too many
  hypotheses and blows timing, or drops the candidates needed for recovery.
- This closes the broad family of ROI-only sampled-grid rescue attempts:
  full-frame scan, compact-run seeds, and coarse tile seeds all fail the
  bounded-latency requirement.
- The next direction should shift from ROI generation to cheaper quad/corner
  evidence inside already existing small ROIs, or to improving the main mask so
  dim tags become normal components. Adding more auxiliary ROIs is not fixing
  the tail.

ROI cap follow-up:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/sampled_tag_roi_cap_sweep_focused_20260603_work`
- Purpose:
  determine whether sampled-grid cost is dominated by verifier fanout or by
  candidate seed/scoring work.
- Tile seed `96`, ROI cap `4/8/16/32`:
  `j3` stayed at `2` detections and still cost `12.009/12.436/13.235/13.814 ms`.
  `n21` reached `6` detections at caps `8+`, but still cost about `4.1 ms`.
- Run seed `512`, ROI cap `4/8/16/32`:
  `j3` recovered to `4` detections at caps `8+`, but still cost
  `15.363/15.628/14.127 ms`.
  `n21` recovered to `7` detections at caps `8+`, still about `5.1 ms`.
- Conclusion:
  sampled-grid diagnostic cost is dominated by seed enumeration/scoring, not by
  how many ROIs are finally passed to contour/decode. Lowering ROI caps does
  not make the path viable.

## 2026-06-03 Rayon thread-count diagnostic

Purpose:

- Answer whether the retained universal candidate is slow because it is capped
  at two Rayon threads.
- Use the accepted corrected-manifest candidate and command shape, changing
  only `RAYON_NUM_THREADS` and explicit `--rayon-threads`.

Retained 2-thread reference:

- Binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_external_area_gate_pgo_use_20260603`
- SHA:
  `f4c9eb9092b0cf8c89d99a040f278640ce6e90aa8265e71ff5641bf7a6924636`
- Command shape:
  `--profile cm5-universal-3000 --dark-weak-blackhat
  --dark-weak-blackhat-stat-gate --dark-weak-blackhat-min-sampled-pixels 2500
  --dark-weak-blackhat-stat-gate-variance-min 6000
  --dark-weak-blackhat-stat-gate-bright-x1000-min 100
  --weak-rescue-skip-sparse-tile-trace-when-detected
  --weak-rescue-skip-low-evidence-trace-when-detected
  --weak-rescue-roi-contour-algorithm suzuki-external
  --weak-rescue-roi-contour-algorithm-min-trace-area 700000`
- Full gate:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_external_area_gate700_pgo_use_deep_fullgate_20260603_work`
- Result:
  robot `3017`; stills `67 OK / 1 LOW`; combined
  `1.436 / 1.103 / 3.013 / 7.643 / 13.382 ms`; robot
  `1.305 / 1.094 / 2.173 / 5.059 / 10.474 ms`; stills
  `5.369 / 5.155 / 9.894 / 13.382 / 13.382 ms`.

4-thread diagnostic:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_external_area_gate700_pgo_use_rayon4_fullgate_20260603_work`
- Command delta:
  `RAYON_NUM_THREADS=4 --rayon-threads 4`
- Result:
  robot `3017`; stills `67 OK / 1 LOW`; combined
  `1.528 / 1.189 / 2.861 / 7.960 / 17.045 ms`; robot
  `1.391 / 1.178 / 2.330 / 5.306 / 13.328 ms`; stills
  `5.623 / 5.217 / 10.285 / 17.045 / 17.045 ms`.

1-thread diagnostic:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_external_area_gate700_pgo_use_rayon1_fullgate_20260603_work`
- Command delta:
  `RAYON_NUM_THREADS=1 --rayon-threads 1`
- Result:
  robot `3017`; stills `67 OK / 1 LOW`; combined
  `2.120 / 1.727 / 3.413 / 10.527 / 20.333 ms`; robot
  `1.950 / 1.716 / 2.804 / 7.322 / 14.019 ms`; stills
  `7.229 / 6.318 / 12.881 / 20.333 / 20.333 ms`.

Verdict:

- Keep the 2-thread cap for this detector branch.
- Four threads do not fix the tail and regress robot median/tails plus still
  max. One thread is much worse.
- The timing failure is algorithmic weak-rescue work, not simply
  under-parallelization.

## 2026-06-03 main component formation probes

Purpose:

- Test whether the dim still failures can be moved into the normal
  compact-run component path, avoiding auxiliary ROI/grid rescue.
- Focused probes used weak rescue disabled so any recovery had to come from the
  main mask/CCL/ROI path.

Focused output:

- `/var/lib/helios/eidos-opencv-neon/eidos/metrics/main_component_knobs_focused_20260603_work`
- Binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_sampled_tag_tile_seed_diag_20260603`
- SHA:
  `09cc46f1475a7423eeb719a0075c2fb97743ff9013576def0c0eb4780e88cf15`
- Command baseline:
  `--profile cm5-universal-3000 --disable-weak-rescue`

Focused results:

- Baseline:
  `j3 2 @ 1.328 ms`, `cap001 2 @ 1.321 ms`,
  `cap010 13 @ 1.015 ms`, `m1 8 @ 0.563 ms`, `n21 5 @ 0.598 ms`.
- `--ccl-run-dilate-x 1`:
  `j3 2 @ 1.424 ms`, `cap001 7 @ 1.843 ms`,
  `cap010 13 @ 1.206 ms`, `m1 9 @ 0.775 ms`, `n21 7 @ 0.630 ms`.
- `--ccl-run-dilate-x 2`:
  regressed `j3` to `1`, while still helping some other cases.
- `--ccl-row-merge-gap 2`:
  `j3 2 @ 1.353 ms`, `cap001 3 @ 2.133 ms`,
  `cap010 13 @ 1.113 ms`, `m1 8 @ 0.668 ms`, `n21 6 @ 0.569 ms`.
- `--aux-merge-runs`, `--ccl-row-merge-gap 1`, `--ccl-min-run-width 2`, and
  isolated-run pruning did not provide a useful focused improvement.

Full-gate `ccl-run-dilate-x 1`:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_external_area_gate700_ccl_dilate1_fullgate_20260603_work`
- Binary/SHA:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_external_area_gate_pgo_use_20260603`
  /
  `f4c9eb9092b0cf8c89d99a040f278640ce6e90aa8265e71ff5641bf7a6924636`
- Command delta:
  retained weak external area-gated command plus `--ccl-run-dilate-x 1`.
- Result:
  robot `3015`; still quality `43 OK / 24 LOW / 1 HIGH`; combined
  `4.078 / 1.568 / 21.798 / 24.356 / 27.836 ms`; robot
  `4.065 / 1.555 / 21.879 / 24.406 / 27.836 ms`; stills
  `4.461 / 2.588 / 14.842 / 17.874 / 17.874 ms`.

Verdict:

- Reject `--ccl-run-dilate-x 1` for the full detector. It is a useful focused
  signal that small horizontal bridging can recover some dim components, but it
  interacts badly with full weak-rescue gating and causes widespread still
  count failures plus severe robot tails.
- `--ccl-row-merge-gap 2` remains a narrower main-component candidate worth a
  full-gate check because it improved `cap001/n21` slightly without damaging
  `j3` in focused mode.

Full-gate `ccl-row-merge-gap 2`:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_external_area_gate700_ccl_gap2_fullgate_20260603_work`
- Binary/SHA:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_external_area_gate_pgo_use_20260603`
  /
  `f4c9eb9092b0cf8c89d99a040f278640ce6e90aa8265e71ff5641bf7a6924636`
- Command delta:
  retained weak external area-gated command plus `--ccl-row-merge-gap 2`.
- Result:
  robot `3028`; still quality `55 OK / 12 LOW / 1 HIGH`; combined
  `1.586 / 1.248 / 3.273 / 7.894 / 17.000 ms`; robot
  `1.477 / 1.235 / 2.478 / 5.759 / 12.088 ms`; stills
  `4.846 / 3.610 / 10.239 / 17.000 / 17.000 ms`.
- Failure rows include `j3` collapsing to `2` detections under the full profile.

Main-component merge verdict:

- Reject simple main compact-run merge/dilate knobs as production changes.
- Focused `--disable-weak-rescue` probes show that small horizontal bridging can
  recover some dim tags cheaply, but full-profile rescue/quality interactions
  are bad. Both `--ccl-run-dilate-x 1` and `--ccl-row-merge-gap 2` create broad
  still failures and worsen timing tails.
- The useful signal is narrower: dim tags can be made into normal components by
  slight horizontal connection, but this needs to be local/conditional and
  quality-gated. Global run merging changes too much of the frame.

## 2026-06-03 ROI-local mask bridge diagnostic

Purpose:

- Test whether the useful part of `--ccl-run-dilate-x 1` is simply short
  horizontal zero gaps inside otherwise valid ROI-local masks, without changing
  global component formation.
- Added off-by-default diagnostic flag `--roi-local-mask-bridge-x`, applied only
  after compact run bands are materialized into the ROI-local mask and before the
  existing contour/quad/decode path. Final detections still come from normal
  quad extraction and decode.

Artifact:

- Binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_roi_local_bridge_diag_20260603`
- SHA:
  `4e5039fd727facb38af831fc702609e7dd330058a32c2ae34ff937f7b852262d`
- Local check:
  `cargo check -p eidos-benches --features rayon --bin video_aruco_component_prefilter`
  passed with existing warning noise.
- Focused output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/roi_local_bridge_focused_20260603_work`
- Command base:
  `--profile cm5-universal-3000 --disable-weak-rescue`
- Swept:
  no bridge, `--roi-local-mask-bridge-x 1`, `2`, and `3` on `j3`, `cap001`,
  `cap010`, `m1`, and `n21`.

Focused results:

- No bridge:
  `j3 2 @ 1.334 ms`, `cap001 2 @ 1.408 ms`,
  `cap010 13 @ 1.087 ms`, `m1 8 @ 0.612 ms`, `n21 5 @ 0.508 ms`.
- Bridge 1:
  `j3 2 @ 1.311 ms`, `cap001 2 @ 1.467 ms`,
  `cap010 13 @ 1.092 ms`, `m1 8 @ 0.594 ms`, `n21 5 @ 0.606 ms`.
- Bridge 2:
  `j3 2 @ 1.313 ms`, `cap001 2 @ 1.534 ms`,
  `cap010 13 @ 1.019 ms`, `m1 8 @ 0.714 ms`, `n21 5 @ 0.515 ms`.
- Bridge 3:
  `j3 2 @ 1.321 ms`, `cap001 2 @ 2.058 ms`,
  `cap010 13 @ 1.054 ms`, `m1 8 @ 0.579 ms`, `n21 5 @ 0.535 ms`.

Verdict:

- Reject ROI-local horizontal mask bridging in this form. It does not recover any
  additional hard-still detections even in focused weak-rescue-disabled mode.
- This narrows the failure: global `ccl-run-dilate-x 1` helped by changing ROI
  proposal/component formation, not merely by connecting short gaps before
  local contour tracing. The next useful target is earlier ROI evidence/proposal
  for dim tags, preferably bounded and component-driven rather than another
  fallback detector.

## 2026-06-03 dark-only dilated component ROI diagnostic

Purpose:

- Test the exact dark compact-run dilation signal that helped focused
  `--ccl-run-dilate-x 1`, but as appended auxiliary ROI proposals instead of
  replacing the main component set globally.
- Added off-by-default diagnostic flags:
  `--dilated-compact-component-rois` and
  `--dilated-compact-component-rois-x`.
- The diagnostic runs a second CCL over horizontally dilated dark compact runs,
  appends component ROIs capped by `--horizontal-edge-max-rois`, and still sends
  candidates through the normal ROI contour/quad/decode path.

Artifact:

- Binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_dilated_component_rois_diag_20260603`
- SHA:
  `2810a5b5f20ffdb7a41884b584296e6334313968802882a4986adf93b2533e6b`
- Local check:
  `cargo check -p eidos-benches --features rayon --bin video_aruco_component_prefilter`
  passed with existing warning noise.
- Focused output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/dilated_component_rois_focused_20260603_work`
- Command base:
  `--profile cm5-universal-3000 --disable-weak-rescue`

Focused results:

- Baseline:
  `j3 2 @ 1.377 ms`, `cap001 2 @ 1.976 ms`,
  `cap010 13 @ 1.033 ms`, `m1 8 @ 0.726 ms`, `n21 5 @ 0.498 ms`.
- `--dilated-compact-component-rois --dilated-compact-component-rois-x 1
  --horizontal-edge-max-rois 32`:
  `j3 2 @ 1.816 ms`, `cap001 8 @ 2.922 ms`,
  `cap010 13 @ 1.332 ms`, `m1 9 @ 0.844 ms`, `n21 7 @ 0.711 ms`.
- Same with max `128`:
  `j3 2 @ 1.772 ms`, `cap001 8 @ 2.615 ms`,
  `cap010 13 @ 1.405 ms`, `m1 9 @ 0.851 ms`, `n21 7 @ 0.727 ms`.
- Dilation `x=2`:
  `j3` remains `2`; `cap001` remains `8`; `n21` remains `7`; `m1` remains
  `9`; `cap010` rises to `14`, adding ID `28`.

Verdict:

- Keep as evidence, not production. Dark-only dilated auxiliary components
  recover real decodable tags on `cap001`, `m1`, and `n21` through the normal
  quad/decode path, but do not move the hard `j3` class at all.
- `x=1` is the only sane width in this family. `x=2` starts producing extra
  detections on `cap010` without improving the main failures.
- Do not full-gate this exact diagnostic yet: focused timing is already
  `~1.8-2.9 ms` on 720p/960p stills because it performs a second full-frame
  component pass, and the hardest dim class is still missing.
- Useful conclusion: the component-connection signal is real for part of the dim
  set, but `j3` is not solved by dark-run component dilation. The next target
  should classify `j3` earlier: whether expected tag evidence is absent from the
  compact mask, filtered out by component geometry, merged into background-scale
  regions, or present only as non-component grid/corner evidence.

## 2026-06-03 j3 component-stage classification refresh

Purpose:

- Re-run the current diagnostic artifact on `j3` and classify the first failing
  stage with current code, after ROI-local bridging and dark-only dilated
  component ROI probes.

Artifact:

- Binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_dilated_component_rois_diag_20260603`
- SHA:
  `2810a5b5f20ffdb7a41884b584296e6334313968802882a4986adf93b2533e6b`
- Dataset:
  `/tmp/eidos_manifest_audit_probe_20260603/stills/j3_1280x960.raw`
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/j3_component_stage_probe_20260603_work`

Current component/ROI geometry:

- Baseline command:
  `--profile cm5-universal-3000 --disable-weak-rescue`
- Baseline result:
  `2 detections @ 1.302 ms`, IDs `26;27`, `4` kept components, `4` final
  ROIs, `5` quads.
- Kept/pass components:
  - `398:697:147:62`, area `2591`, extent `28`, aspect `237`
  - `610:698:142:64`, area `2035`, extent `22`, aspect `221`
  - `800:631:53:32`, area `535`, extent `31`, aspect `165`
  - `600:240:47:29`, area `400`, extent `29`, aspect `162`
- Final baseline ROIs are the same four boxes:
  `398:697:147:62;600:240:47:29;610:698:142:64;800:631:53:32`.
- Full CSV counters:
  `2002` raw components, `4` prefiltered/kept, `1998` rejected by width,
  no height/area/extent/aspect rejects, `16315` compact runs.

Dark-only dilated auxiliary component ROIs:

- Command delta:
  `--dilated-compact-component-rois --dilated-compact-component-rois-x 1
  --horizontal-edge-max-rois 128`
- Result:
  `2 detections @ 1.788 ms`, IDs `26;27`, still `4` primary kept components.
- Final ROIs:
  `397:697:149:62;600:240:47:29;609:698:144:64;800:631:53:32;848:711:81:37;1016:707:99:43`.
- Dilation adds only lower/right board fragments. It still does not produce
  upper/middle board tag-shaped ROIs.

Width/filter causality probe:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/j3_min_width_fragment_probe_20260603_work`
- Command shape:
  `--profile cm5-universal-3000 --disable-weak-rescue --min-width <5|8|10|15|20|25> --max-rois 128`
- Result:
  every width stayed at `2` detections, `4` ROIs, `5` quads, `2002` raw
  components, `4` kept, `1998` rejected by width.
- Interpretation:
  the rejected fragments are not near the normal `25 px` width threshold. They
  remain unusable even when the nominal minimum width is lowered to `5`.

Disable-prefilter probe:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/j3_disable_prefilter_probe_20260603_work`
- Command shape:
  `--profile cm5-universal-3000 --disable-weak-rescue --disable-component-prefilter --max-rois <32|128|512>`
- Result:
  - max `32`: `8` detections @ `4.996 ms`, IDs `10;11;20;21;25;26;27;29`,
    `29` ROIs, `10` quads.
  - max `128`: `8` detections @ `5.817 ms`, same IDs, `108` ROIs, `10` quads.
  - max `512`: `8` detections @ `6.661 ms`, same IDs, `425` ROIs, `10` quads.
- Representative max `32` ROIs include large horizontal junk strips
  `126:762:1088:26`, `147:773:1133:75`, `520:184:515:41`, plus many tiny
  `1x1`/`2x2` fragments. Some real tags decode only when these bad ROIs are
  admitted, but the representation is slow and not production-safe.

Large-ROI split follow-up:

- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/j3_disable_prefilter_split_probe_20260603_work`
- Base:
  `--disable-component-prefilter --max-rois 32`
- Result:
  large ROI splitting did not reduce cost or improve count:
  `no_split 8 @ 5.418 ms`; `split20k/tile128/pad8 8 @ 5.536 ms`;
  `split20k/tile160/pad12 8 @ 5.462 ms`; smaller split settings dropped to
  `6` detections.

First-failing-stage conclusion:

- `j3` is not a no-evidence case: disabling the component prefilter can recover
  additional correct decodes through the normal quad/decode verifier.
- It is not a simple component threshold/gate mistake: lowering `--min-width`
  does not convert rejected fragments into usable components.
- It is not fixed by local ROI bridging, dark-run dilation after ROI selection,
  dark-run auxiliary dilation, dark+bright union components, radius/offset
  tuning, or large-ROI splitting.
- Current classification:
  **bad mask / ROI fragmented into width-rejected slivers, with occasional
  decodable evidence only when junk strips are admitted**. The expected tags do
  not become tag-sized components or clean ROIs.
- Next aligned work:
  build a bounded grouping primitive over fragmented/sliver evidence that
  proposes tag-sized candidate regions before contour tracing. It should use
  compact-run/luma evidence to group local tag-scale structure directly, not
  full-frame weak rescue, broad sampled-grid search, or unbounded disabled
  prefilter ROIs.

## 2026-06-03 tile-window compact-run fit diagnostic

Purpose:

- Test whether the structural tile-window selector can keep its `j3` recovery
  while replacing broad `144x144` windows with tighter ROIs fit from dark compact
  runs inside each selected window.
- Added off-by-default diagnostic flags:
  `--tile-window-compact-fit` and `--tile-window-compact-fit-pad`.

Artifact:

- Binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_tile_window_compact_fit_diag_20260603`
- SHA:
  `50042863aac5d154a779314692d4b336423f6a2d51534d152ec3c6153f9ca564`
- Local check:
  `cargo check -p eidos-benches --features rayon --bin video_aruco_component_prefilter`
  passed with existing warning noise.
- Focused output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tile_window_compact_fit_focused_20260603_work`
- Command base:
  `--profile cm5-universal-3000 --disable-weak-rescue --tile-window-rois
  --tile-window-edge-score --dark-weak-blackhat-tile 16
  --dark-weak-blackhat-inner 7 --dark-weak-blackhat-ring 2
  --dark-weak-blackhat-pad 16 --dark-weak-blackhat-max-rois 12
  --dark-weak-blackhat-ring-threshold-x100 75
  --dark-weak-blackhat-tile-sample-x 2
  --dark-weak-blackhat-tile-sample-y 2`

Focused results:

- No fit:
  `j3 14 @ 3.161 ms`, `cap001 6 @ 5.355 ms`,
  `cap010 13 @ 2.492 ms`, `m1 8 @ 1.744 ms`, `n21 6 @ 2.564 ms`.
- Compact fit pad `4`:
  `j3 15 @ 11.929 ms`, `cap001 6 @ 11.649 ms`.
- Compact fit pad `8`:
  `j3 15 @ 12.030 ms`, `cap001 6 @ 11.519 ms`.
- Compact fit pad `12`:
  `j3 16 @ 12.721 ms`, `cap001 7 @ 11.851 ms`.
- Compact fit pad `16`:
  `j3 19 @ 12.153 ms`, `cap001 8 @ 11.998 ms`.

Verdict:

- Reject compact-run fit in this implementation. It recovers a few more `j3`
  tags, but explodes the selector/ROI cost to still-tail territory.
- The result reinforces the current bottleneck: still recovery paths are spending
  too much per selected region. Further work should profile the retained best
  detector's still hot stages directly and optimize the dominant stage, likely
  by replacing scalar/window scans with packed/SIMD-friendly passes rather than
  adding more candidate fanout.

## 2026-06-03 weak-rescue still-tail substage profiling

Purpose:

- Focus the unacceptable still max/P95 by instrumenting weak rescue trace
  substages instead of adding more rescue candidates.
- Added deep-only aggregation of `CandidateQuadFinderReport` contour substage
  timing into total-only reports:
  `weak_rescue_contour`, `weak_rescue_contour_label_setup`,
  `weak_rescue_contour_raster_follow`, `weak_rescue_contour_filter`, plus
  contour/point/accepted/rejected counts.

Artifact:

- Diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_trace_substage_diag2_20260603`
- SHA:
  `68415364cec833042a279388fb837073f52dd070ec64c3710000f0282ca499be`
- Focused output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_trace_substage_diag2_focused_20260603_work`

Findings:

- Still tails are dominated by weak rescue, not the normal detector path.
- Worst retained-style stills spend roughly:
  - `j3`: total `13.01 ms`, weak rescue `11.53 ms`, mask `3.59 ms`,
    trace `6.17 ms`, trace area `1,351,680` over two half-frame ROIs.
  - `j4`: total `14.71 ms`, weak rescue `12.70 ms`, mask `1.37 ms`,
    proposal `1.29 ms`, trace `6.72 ms`, 42 trace ROIs.
  - `cap001`: total `10.74 ms`, weak rescue `9.38 ms`, mask `1.68 ms`,
    trace `5.83 ms`, trace area `1,013,760` over two half-frame ROIs.
  - `cap002`: full-mask contour report shows contour `4.95 ms`,
    label setup `844 us`, raster follow `4.05 ms`.
  - `cap021`: full-mask contour report shows contour `5.42 ms`,
    label setup `2.12 ms`, raster follow `2.58 ms`.
- Debug path attribution:
  - `j3`, `cap001`, and `j1` use `parallel_roi_trace path=local_mask`
    on huge half-frame masks. Materialization is small (`~0.5-1.3 ms`);
    local-mask contour trace is the hot part (`~4-8 ms`).
  - `cap002`, `cap012`, and `cap021` use report-capable full-mask contour
    traces; raster follow and label setup dominate.

Rejected attempts from this profiling round:

- Force CCOMP instead of external: recall holds but timing is generally not
  better (`j3` and `cap001` worse).
- Budget tiling large trace ROIs: increases repeated contour setup and can lose
  detections.
- `--weak-rescue-max-component-roi-area-percent`: cuts trace area but destroys
  recall on `j3` and `cap001`; the huge weak components carry recoverable tags.
- Compact-run-only quad modes (`run-boundary-*`, `roi-box`): fast but lose most
  hard-still recall.
- More Rayon threads/workers: `j3` is best at the existing 2 threads / 2 ROI
  workers. Four threads does not reduce the tail.

## 2026-06-03 smart weak-rescue contour algorithm diagnostic

Purpose:

- Try a cheap trigger-aware contour algorithm selector:
  `component-external` for `many_fragment`, `sparse_tile_roi_sheet`, and
  `close_or_dim_cluster`; leave the other weak-rescue triggers on the retained
  Suzuki-external path.
- Added off-by-default flag:
  `--weak-rescue-smart-contour-algorithm`.

Artifact:

- Binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_smart_weak_contour_20260603`
- SHA:
  `3cd9199e4a5c18c137d938d31933ca74b6ba85e431672eb097867e673cab3158`
- Full-gate output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/smart_weak_contour_fullgate_20260603_work`
- Command delta over retained best:
  add `--weak-rescue-smart-contour-algorithm`.

Full-gate result:

- Robot detections: `3017`.
- Still quality: `67 OK / 1 LOW` (`cap022`, accepted as good for now).
- Combined timing:
  `1.459 / 1.105 / 3.028 / 7.686 / 13.816 ms` avg/p50/p95/p99/max.
- Robot timing:
  `1.322 / 1.092 / 2.222 / 5.260 / 10.833 ms`.
- Stills timing:
  `5.594 / 5.525 / 10.531 / 13.816 / 13.816 ms`.
- Slowest stills:
  `j3 13.816`, `j4 11.748`, `j1 11.050`, `cap001 10.531`,
  `cap002 10.367`, `cap021 10.339` ms.

Verdict:

- Smart contour improves the instrumented diagnostic run versus the previous
  all-Suzuki diagnostic (`stills P95 13.984 -> 10.531`, max
  `18.419 -> 13.816`) and cuts `j4` materially, but it is not clearly better
  than the older retained best because `j3` remains the max and the still P95 is
  still too high.
- Current bottleneck is now explicit:
  `j3` bright-board-cluster weak rescue has `3.5 ms` weak-mask generation plus
  `6-8 ms` local-mask contour trace over two half-frame ROIs. This is
  algorithmic contour complexity, not thread starvation and not a simple inverse
  of the bright path.
- Next aligned work should replace or specialize the huge local-mask contour
  trace for bright-board-cluster recovery. The likely direction is a bounded
  grid/line model or packed run-based quad extraction from the weak compact runs
  that preserves `j3` recall without tracing 1.35M pixels.

## 2026-06-03 focused still-tail probes after smart contour

Purpose:

- Focus only on the unacceptable still max/tail after accepting `cap022` as
  good enough for now.
- Determine whether existing bounded weak-rescue candidates can replace the
  giant local-mask trace on `j3`, `cap001`, `cap002`, `cap021`, and `j4`.

Artifacts:

- Smart contour binary used for most probes:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_smart_weak_contour_20260603`
- SHA:
  `3cd9199e4a5c18c137d938d31933ca74b6ba85e431672eb097867e673cab3158`
- Pretrace component candidate probe:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/j3_grid_source_probe_20260603_work`
- Contour algorithm probe:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_contour_alg_probe2_20260603_work`
- Trace tiling probe:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_trace_budget_probe_20260603_work`
- ROI trim probe:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_trim_probe_20260603_work`
- Rejected blackhat-pretrace diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_dark_blackhat_pretrace_diag_20260603`
- Rejected blackhat-pretrace SHA:
  `fcca6e7311f32df87a0216be5a7e2e720cb1a38f60acd043d9ede2a574631d58`
- Rejected blackhat-pretrace output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_dark_blackhat_pretrace_probe_20260603_work`

Findings:

- Normal path alone on `j3` is `1.310 ms` but finds only IDs `26;27`. Hard
  still recall is genuinely coming from weak rescue, not from the bright path.
- Existing decoded component pretrace candidates do not replace `j3` full
  trace:
  - grid: decodes no useful pretrace candidates; full trace still runs.
  - project: decodes one candidate; full trace still runs.
  - perimeter: decodes about ten candidates; full trace still runs.
  - pca: decodes no useful pretrace candidates; full trace still runs.
- Focused contour mode swap does not solve `j3`:
  - `j3` total/trace with `suzuki-external`: `13.510 ms / 6.54 ms`.
  - `j3` with `component-external`: `13.215 ms / 6.41 ms`.
  - `j3` with `link-runs-external`: `13.726 ms / 6.95 ms`.
  - `j3` with `raster-boundary`: `15.043 ms / 7.58 ms`.
  - `j3` with `suzuki-ccomp`: `18.311 ms / 11.55 ms`.
- Trace tiling is a reject. Example `384x384 overlap 64`:
  - `j3`: `20.042 ms`, 29 detections, trace `13.15 ms`, area
    `1,692,429`.
  - Overlap increases repeated area and can lose detections.
- Existing weak ROI trimming does not reduce `j3` trace area. It stays at
  `1,351,680` pixels across tested density/edge settings.
- A dark-weak blackhat pretrace prototype was built and rejected:
  - It added `4-13 ms` proposal overhead depending on max ROIs.
  - It never skipped the full weak trace on the focused worst stills.
  - `j3` remained at trace area `1,351,680` and total rose to `21-32 ms`.
  - The failed source edits were removed; this remains only a diagnostic
    artifact.

Verdict:

- The still tail is not fixed by more component proposals, ROI tiling, ROI
  trimming, blackhat ROI pretrace, or a simple contour algorithm swap.
- The remaining aligned direction is a real compact-run/external-boundary
  quad extraction path or NEON/vectorized dense contour scan that avoids the
  local-mask Suzuki external full-area walk for huge weak-rescue ROIs.

## 2026-06-03 compact link-runs external diagnostic

Purpose:

- Test whether the existing link-runs external contour backend can avoid dense
  local-mask materialization/scanning by feeding weak compact runs directly.
- This was a diagnostic path only, selected with
  `--weak-rescue-roi-contour-algorithm link-runs-external`.

Artifacts:

- Naive compact-run diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_compact_link_runs_diag_20260603`
- SHA:
  `f6719ca2b00b32a375d96ccc32d79cc4a73f0cd50f3ed9e003fe898de64f56b7`
- Row-index diagnostic binary with a bug in row-offset construction:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_compact_link_runs_rowidx_diag_20260603`
- SHA:
  `85b4f8d5abfab18fe27c9277a9fcf2e9e4d46be4e641ed76632e9102356c46fb`
- Corrected compact link-runs diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_compact_link_runs_fixed_diag_20260603`
- SHA:
  `7b1ddee939e8b4eebd2ef20df43b5bf9f7215e3b0be11f60769b76c10468f4bf`
- Corrected output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_compact_link_runs_fixed_probe_20260603_work`

Corrected focused result:

- `j3`: `15.881 ms` total, `9.26 ms` weak trace, 30 detections.
- `cap001`: `11.111 ms` total, `6.19 ms` weak trace, duplicate ID `5`,
  missing ID `28`.
- `cap002`: `10.352 ms` total, `5.43 ms` weak trace, duplicate-heavy ID set.
- `cap021`: `11.439 ms` total, `6.51 ms` weak trace, 29 detections.
- `j4`: `13.348 ms` total, `5.45 ms` weak trace, 30 detections.

Verdict:

- Reject. The compact link-runs external contour diagnostic is slower than the
  retained Suzuki-external/local-mask path on `j3` and still has duplicate or
  missing IDs on important focused stills.
- The source changes for this diagnostic were removed after measurement.
- A viable run-native contour replacement must preserve ordered/accurate
  boundary geometry for the quad extractor. Simply grouping compact runs and
  synthesizing scanline boundary point clouds is not enough.

## 2026-06-03 loose external-background diagnostic

Purpose:

- Test whether Suzuki-external weak-rescue trace time is dominated by proving
  frame-connected background.
- Diagnostic change only: skip the background flood-fill and treat any
  left-adjacent zero as external-start evidence.

Artifact:

- Binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_loose_external_bg_diag_20260603`
- SHA:
  `1a1e5d7234ea223eba95633a41c626726d7207ae6d594a806309e80cb6c3aaea`
- Output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/focused_loose_external_bg_probe_20260603_work`

Focused result:

- `j3`: `14.715 ms` total, `7.55 ms` weak trace, 30 detections.
- `cap001`: `9.620 ms` total, `4.78 ms` weak trace, duplicate ID `5`,
  missing ID `28`.
- `cap002`: `10.426 ms` total, `5.59 ms` weak trace, duplicate-heavy ID set.
- `cap021`: `11.755 ms` total, `6.22 ms` weak trace, 29 detections.
- `j4`: `12.211 ms` total, `4.00 ms` weak trace, 30 detections.

Verdict:

- Reject. The shortcut does not improve `j3`, and the duplicate/missing-ID
  behavior shows that background connectivity is not disposable without
  damaging contour quality.
- The source changes for this diagnostic were removed after measurement.

## Radical Preprocessing / Low-Res Blackhat Probes - 2026-06-03

Focused labels: `j3`, `cap001`, `cap002`, `cap021`, `j4`, `j1`.
Baseline command used retained weak external area-gated args on the latest diagnostic binary for apples-to-apples focused timing.

Rejected direct preprocessing:

| Variant | Finding |
| --- | --- |
| `--luma-preprocess equalize` | Fast by destroying detections: `j3 2`, `cap001 1`, `cap002 3`, `j4 0`; reject. |
| `--luma-preprocess minmax-stretch` | Breaks `j3`/`j1` to 2 detections and worsens several tails; reject. |
| luma-tile high-pass ROIs | Often skips full weak rescue but under-detects (`j3 16`, `cap001 16`, `cap021 21`) and creates 43-46 ms tails on `j4`/`j1`; reject. |
| fused-tile ROIs | Preserves counts on most focused labels but worsens timings (`j3 17.396`, `j4 18.007`) and does not solve `cap021`; reject. |
| unconditional low-res blackhat | Proves the concept on `j3` but suppresses rescue elsewhere (`j4 18`, `j1 26`, `cap001 23`); reject as unconditional path. |

Useful result:

- Diagnostic binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_low_blackhat_sparse_bright_diag_20260603`
- SHA: `434a186289dba0256ba7d89a2f14d11143437d870eb19f6b8a14ec65d01a1b2d`
- Output: `/var/lib/helios/eidos-opencv-neon/eidos/metrics/low_blackhat_sparse_bright_probe_20260603_work`
- Env: `EIDOS_LOW_RES_BLACKHAT_BRIGHT_CLUSTER_ONLY=1`
- Extra args: `--low-res-blackhat-rois --low-res-blackhat-scale 8 --low-res-blackhat-kernel 5 --low-res-blackhat-threshold 3 --low-res-blackhat-pad 16 --low-res-blackhat-max-rois 48 --low-res-blackhat-max-roi-area 100000 --low-res-blackhat-score weak-dark`

Focused result:

| Label | Total | Got | Weak rescue | Trace area | Notes |
| --- | ---: | ---: | ---: | ---: | --- |
| `j3` | 8.572 ms | 30 | 0 ns | 0 | Low-res blackhat solved all IDs and skipped full weak trace. |
| `cap001` | 10.043 ms | 30 | 8.53 ms | 1,013,760 | Gate did not fire; retained existing path. |
| `cap002` | 11.160 ms | 30 | 9.77 ms | 921,600 | Gate did not fire; duplicate issue remains. |
| `cap021` | 12.207 ms | 29 | 10.92 ms | 921,600 | Gate did not fire; existing low remains. |
| `j4` | 13.820 ms | 30 | 11.72 ms | 414,471 | Gate did not fire; duplicate remains. |
| `j1` | 10.111 ms | 32 | 8.67 ms | 589,248 | Gate did not fire; duplicates remain. |

Interpretation:

- Full-frame equalization/stretch is not the answer; it changes the detector's evidence distribution too aggressively and loses IDs.
- A cheap downsampled morphological blackhat is promising only as a guarded early candidate generator. It converted `j3` from a 1.35M-pixel weak trace to zero weak trace.
- The correct next production shape is not an unconditional fallback; it is a fast proposal pass that can prove enough coverage/quality before suppressing full weak rescue. Current gate uses the early weak-rescue planner (`SparseTileRoiSheet`/`BrightBoardCluster`) as the discriminator.

Full-gate rejection:

- Unrestricted focused win was not production-safe. Applying the same low-res
  blackhat args to robot frames raised robot timing to `6.694 / 1.311 / 21.858
  / 26.049 / 30.813 ms` and robot detections to `3079`, so the path must not
  run on the AprilTag36h11 robot profile.
- A dictionary-gated still-only repeat restored robot timing but still failed
  badly:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/low_blackhat_still_only_fullgate_20260603_work`.
  Combined timing was `1.588 / 1.103 / 3.368 / 9.751 / 28.898 ms`; robot was
  `1.326 / 1.095 / 2.244 / 5.161 / 10.120 ms`; stills were
  `9.473 / 6.367 / 27.079 / 28.898 / 28.898 ms` with `59 OK / 8 LOW / 1 HIGH`.
- The still-only blackhat fired on the `c*` stills and created 25-29 ms tails.
  Therefore this low-res blackhat configuration is rejected despite the `j3`
  focused win.
