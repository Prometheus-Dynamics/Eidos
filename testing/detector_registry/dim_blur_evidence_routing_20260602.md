# Dim/Blur Evidence Routing Diagnostics - 2026-06-02

Purpose: test whether previously identified weak-evidence boxes can recover the
dim/blur low-detection class when routed through the existing detector ROI,
quad, and decode path. These are diagnostics, not deployable detector
candidates, because they were rejected by targeted evidence before running the
full video + still gate.

52. Projected component trace only when no detections exist.

- date: `2026-06-03`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_project_trace_empty_gate_diag_20260603`
- diagnostic sha256:
  `30610cab30f423d52996a766fe080254f8ca9616c72176bd8739c959088139a8`
- focused output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/project_trace_empty_gate_focus_20260603_work`
- robot deep comparison:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/project_trace_area_gate_robot_deep_20260603_work`
- full gate:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/project_trace_empty_gate_fullgate_20260603_work`

Implementation:

- Added default-off diagnostic flag
  `--weak-rescue-component-project-trace-only-if-no-detections`.
- This guard prevents projected trace from running after the normal detector has
  already found at least one tag. The evidence from section 51 showed that on
  robot frames `1159`, `1161`, `1163`, `1574`, and `1768`, projected trace did
  duplicate work, failed the 30-detection skip threshold, and then the existing
  full weak-rescue path still ran.

Command shape:

`/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_project_trace_empty_gate_diag_20260603 --profile cm5-universal-3000 --weak-rescue-component-project-trace-rois --weak-rescue-component-project-x100 120 --weak-rescue-component-project-skip-full-min-detections 30 --weak-rescue-component-project-trace-min-area 450000 --weak-rescue-component-project-trace-max-area 800000 --weak-rescue-component-project-trace-max-rois 40 --weak-rescue-component-project-trace-only-if-no-detections`

Focused evidence:

| Case | Result |
| --- | --- |
| `j2` | `7.567 ms`, `30/30`, detection CSV byte-identical to accepted |
| robot `1163` | duplicated projected trace removed; one-frame deep total `18.298 ms` vs previous projected-trace diagnostic `28.944 ms` |
| robot `1161` | one-frame deep total `13.668 ms` vs previous `20.387 ms` |
| robot `1159` | one-frame deep total `14.361 ms` vs previous `20.734 ms` |
| robot `1574` | one-frame deep total `7.435 ms` vs previous `12.013 ms` |
| robot `1768` | one-frame deep total `7.430 ms` vs previous `13.710 ms` |

Full-gate result:

| Scope | Quality | Avg | P50 | P95 | P99 | Max |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| combined | `2110 frames` | `1.569 ms` | `1.109 ms` | `2.807 ms` | `10.503 ms` | `17.686 ms` |
| robot | `3017 detections` | `1.425 ms` | `1.093 ms` | `2.237 ms` | `8.863 ms` | `17.686 ms` |
| stills | `50 OK / 8 LOW / 4 HIGH / 6 DUP` | `5.910 ms` | `5.229 ms` | `12.737 ms` | `15.090 ms` | `15.090 ms` |

Verdict:

- Reject as production. The no-detections guard fixes the duplicated-work
  failure from section 51 and preserves the real `j2` win, but the full gate
  still regresses robot P50/P95 and combined P50/P95 against the accepted PGO
  baseline.
- This is useful evidence for the failure taxonomy: projected component trace
  is appropriate for zero-detection full-board recovery, not partial-detection
  frames. It does not solve the remaining partial-detection `c*` failures or
  duplicate/high-count stills.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

51. Guarded projected component trace ROIs.

- date: `2026-06-03`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_project_trace_area_gate_diag_20260603`
- diagnostic sha256:
  `3ebb91adba7b1533f36de0de8fa202fa0bb6f0928590d4405e757c571ea838ee`
- focused still output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/project_trace_area_gate_focus_20260603_work`
- full gate:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/project_trace_area_gate_fullgate_20260603_work`

Implementation:

- Added default-off projected-trace ROI guards:
  `--weak-rescue-component-project-trace-min-area`,
  `--weak-rescue-component-project-trace-max-area`, and
  `--weak-rescue-component-project-trace-max-rois`.
- The guard runs after projected component ROI dedupe and before the expensive
  contour trace path. If the candidate ROI set falls outside the configured
  budget, the detector falls back to the existing weak-rescue path.

Command shape:

`/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_project_trace_area_gate_diag_20260603 --profile cm5-universal-3000 --weak-rescue-component-project-trace-rois --weak-rescue-component-project-x100 120 --weak-rescue-component-project-skip-full-min-detections 30 --weak-rescue-component-project-trace-min-area 450000 --weak-rescue-component-project-trace-max-area 800000 --weak-rescue-component-project-trace-max-rois 40`

Focused still evidence:

| Still | Status | Total | Detection payload |
| --- | --- | ---: | --- |
| `j2` | `OK` | `7.538 ms` | byte-identical to accepted, `30/30` |
| `j3` | `OK` | `14.148 ms` | not byte-identical, count/corners still need review before acceptance |
| `j4` | `OK` | `14.800 ms` | not byte-identical, count/corners still need review before acceptance |
| `cap001` | `DUPLICATE` | `13.382 ms` | byte-identical to accepted |
| `cap002` | `DUPLICATE` | `11.974 ms` | byte-identical to accepted |
| `c3` / `c4` / `c8` | accepted failure statuses preserved | `10.339-12.281 ms` | byte-identical to accepted |

Full-gate result:

| Scope | Quality | Avg | P50 | P95 | P99 | Max |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| combined | `2110 frames` | `1.590 ms` | `1.105 ms` | `2.914 ms` | `10.543 ms` | `26.328 ms` |
| robot | `3017 detections` | `1.440 ms` | `1.094 ms` | `2.387 ms` | `8.680 ms` | `26.328 ms` |
| stills | `51 OK / 8 LOW / 4 HIGH / 5 DUP` | `6.085 ms` | `5.337 ms` | `12.537 ms` | `16.347 ms` | `16.347 ms` |

Verdict:

- Reject as production. The projected trace area guard is a real `j2` still
  win, but the full gate regresses robot P50/P95 and combined P50/P95 versus
  the accepted PGO baseline.
- The still quality distribution also changes from the accepted
  `50 OK / 8 LOW / 4 HIGH / 6 DUP` to
  `51 OK / 8 LOW / 4 HIGH / 5 DUP`; that may be an improvement, but it is not
  sufficient while robot latency regresses and `j3`/`j4` are not
  byte-identical to accepted.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

50. Still-suite weak-rescue full-frame trace classification.

- date: `2026-06-03`
- accepted production binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- accepted production sha256:
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- accepted deep gate:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/accepted_still_deep_stage_20260603_work`
- trace-budget probe:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/accepted_still_trace_budget_probe_20260603_work`
- split/trim probe:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/accepted_still_split_trim_probe_20260603_work`
- component-candidate probe:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/accepted_still_component_candidate_probe_20260603_work`
- contour-algorithm probe:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/accepted_still_contour_algo_probe_20260603_work`
- bbox corner comparison:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/j2_bbox_corner_compare_20260603_work`
- bbox refinement sweep:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/j2_bbox_refine_sweep_20260603_work`

Accepted deep-gate timing:

| Scope | Quality | Avg | P50 | P95 | P99 | Max |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| combined | `2110 frames` | `1.553 ms` | `1.101 ms` | `3.060 ms` | `10.613 ms` | `20.230 ms` |
| robot | `3017 detections` | `1.398 ms` | `1.092 ms` | `2.192 ms` | `8.879 ms` | `17.022 ms` |
| stills | `50 OK / 8 LOW / 4 HIGH / 6 DUP` | `6.200 ms` | `5.487 ms` | `13.706 ms` | `20.230 ms` | `20.230 ms` |

First failing latency stage:

- The slow stills are dominated by weak-rescue full-frame or frame-like trace,
  not by normal mask/CCL/ROI.
- Examples from the deep reports:

| Still | Trigger | Total | Weak Rescue | Trace | Trace ROI Area | Added |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `j3` | `bright_board_cluster` | `18.15 ms` | `16.81 ms` | `11.39 ms` | `1228800` | `30` |
| `j2` | `low_evidence_low_contrast_board` | `16.65 ms` | `15.67 ms` | `10.91 ms` | `906240` | `30` |
| `cap002` | `tile_roi_sheet` | `10.94 ms` | `9.75 ms` | `6.04 ms` | `921600` | `26` |
| `cap001` | `close_or_dim_cluster` | `13.15 ms` | `11.73 ms` | `8.50 ms` | `921600` | `31` |
| `c8` | `low_evidence_low_contrast_board` | `10.99 ms` | `10.23 ms` | `7.64 ms` | `921600` | `18` |

Rejected diagnostics:

- `--weak-rescue-trace-budget-us` with `320x240` tiles and budgets from
  `1000` to `3000 us` preserved the slow-still counts but did not materially
  reduce the measured totals. The path still behaved like frame-scale trace.
- Full-ROI grid split and dense/edge trimming preserved counts but did not
  reduce the slow-still cost enough to change the failure class.
- Alternative contour algorithms were not safe:
  `suzuki-external` preserved IDs but was mixed on timing, while
  `link-runs-external`, `component-external`, and `raster-boundary` missed most
  slow-still IDs.
- Component candidate shortcuts are count-useful but not production-safe:
  `--weak-rescue-component-bbox-quads --weak-rescue-component-bbox-skip-full-min-detections 10`
  reduced `j2` to about `5.2-5.5 ms` with 30 IDs, but final corners differed
  from the accepted contour-derived result by up to `14 px`.
- Adding edge refinement to the bbox shortcut improved `j2` corner error but
  still left about `8 px` max delta (`edges8`, `edges12`, `local8`, `local12`).
  That is still too weak for pose/control confidence, so the bbox path remains
  diagnostic-only.

Verdict:

- The next production-aligned work should target ROI proposal for weak still
  recovery: produce smaller evidence-backed ROIs that still end in real
  contour/quad extraction and decode.
- Count-only shortcuts and box-derived corners are explicitly rejected even
  when IDs match, because they violate the accurate-corners requirement.
- The accepted production baseline remains unchanged.

49. Robot-scoped sparse/low-evidence duplicate-trace skips with PGO.

- date: `2026-06-03`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_low_evidence_detected_robot_skip_diag_20260603`
- diagnostic sha256:
  `21475edced372b22584a30b8664c432fa6324f943979af57e0caae10ef1fe118`
- diagnostic full gate:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_low_evidence_detected_robot_skip_fullgate_20260603_work`
- PGO-generate binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_robotguard3_pgo_gen_20260603`
- PGO-generate sha256:
  `05c6c3b4293849138b462f18f2901f7ccd730b702e783fd38cb75cae05eb5ca8`
- PGO-use binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_robotguard3_pgo_use_20260603`
- PGO-use sha256:
  `2533929a8b514476f55cd502b762d906b2088d3dce2b71f0d926f9b531652bf7`
- merged profile:
  `/tmp/eidos_robotguard3_pgo/robotguard3_20260603.profdata`
- training output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/robotguard3_pgo_train_fullgate_20260603_work`
- PGO-use full gate:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/robotguard3_pgo_use_fullgate_20260603_work`

Implementation:

- Added default-off diagnostic flag
  `--weak-rescue-skip-low-evidence-trace-when-detected`.
- The guard skips full weak-rescue trace only when:
  `dictionary == apriltag36h11`, trigger is `low_evidence_low_contrast_board`,
  and normal detections are already nonzero.
- Full-gate command shape used all three robot-safe trace guards:
  `--weak-rescue-skip-sparse-tile-trace-when-detected`,
  `--weak-rescue-skip-low-evidence-fragmented-trace`, and
  `--weak-rescue-skip-low-evidence-trace-when-detected`.

Focused evidence:

| Case | Detection CSV | Trace | Total | Note |
| --- | --- | ---: | ---: | --- |
| robot `1164` | unchanged: `12` | `0 ns` | `4.85 ms` | duplicate low-evidence trace skipped |
| robot `1768` | preserved: `5` | `0 ns` | `4.32 ms` | recovery control survived through earlier rescue quads |
| robot `1774` | preserved: `5` | `0 ns` | `6.10 ms` | sparse-tile recovery control preserved |
| robot `1305` | unchanged: `0` | `0 ns` | `5.44 ms` | fragmented low-evidence zero-benefit trace skipped |
| robot `738` | unchanged: `5;8` | `0 ns` | `5.74 ms` | multi-detection control preserved |
| `j2` / `c8` / `j3` / `cap001` / `cap010` | unchanged counts | still traced as needed | - | `apriltag16h5` still controls preserved |

Non-PGO full gate:

- quality:
  robot `3017`, still `50 OK / 8 LOW / 4 HIGH / 6 DUP`
- timing:
  combined `1.475 / 1.103 / 2.929 / 8.446 / 17.459 ms`;
  robot `1.330 / 1.092 / 2.336 / 5.166 / 9.667 ms`;
  stills `5.834 / 5.087 / 12.991 / 17.459 / 17.459 ms`.

PGO-use full gate:

| Scope | Quality | Avg | P50 | P95 | P99 | Max |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| combined | `2110 frames` | `1.459 ms` | `1.116 ms` | `2.712 ms` | `7.889 ms` | `16.129 ms` |
| robot | `3017 detections` | `1.317 ms` | `1.106 ms` | `2.206 ms` | `4.968 ms` | `7.831 ms` |
| stills | `50 OK / 8 LOW / 4 HIGH / 6 DUP` | `5.746 ms` | `5.083 ms` | `12.748 ms` | `16.129 ms` | `16.129 ms` |

Verdict:

- Reject as the production replacement for now. It preserves all quality counts
  and improves combined avg/P95/P99/max, robot avg/P99/max, and still
  avg/P50/P95/max, but it regresses robot P50/P95 against the accepted PGO
  baseline (`1.106 / 2.206 ms` vs accepted `1.050 / 2.092 ms`).
- Useful evidence: the previous `1164` low-evidence tail was also a
  duplicate-only trace. With the sparse-tile and low-evidence detected-trace
  guards together, robot max dropped to `7.831 ms`, but the median path still
  moved away from the accepted baseline.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

48. Robot-scoped sparse-tile duplicate-trace skip with PGO.

- date: `2026-06-03`
- PGO-generate binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_robotguard_pgo_gen_20260603`
- PGO-generate sha256:
  `596dce25652418893fd1fcd996627befe04ea4cebc8b616991fe5eef9f2abec0`
- PGO-use binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_robotguard_pgo_use_20260603`
- PGO-use sha256:
  `e0abee64d3a19da54a4fdb23fa0db4f83bea07648b6345b417582d1d3b8d3327`
- merged profile:
  `/tmp/eidos_robotguard_pgo/robotguard_20260603.profdata`
- training output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/robotguard_pgo_train_fullgate_20260603_work`
- PGO-use full gate:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/robotguard_pgo_use_fullgate_20260603_work`

Implementation:

- Added default-off diagnostic flag
  `--weak-rescue-skip-sparse-tile-trace-when-detected`.
- The guard skips full weak-rescue trace only when:
  `dictionary == apriltag36h11`, trigger is `sparse_tile_roi_sheet`, and normal
  detections are already nonzero.
- The dictionary gate is required. The unrestricted version preserved robot
  counts but damaged `apriltag16h5` still quality, dropping the still summary to
  `45 OK / 17 LOW / 0 HIGH / 6 DUP`.

Focused evidence:

| Case | Accepted weak trace | Guarded trace | Detection CSV | Note |
| --- | ---: | ---: | --- | --- |
| robot `1159` | `7.09 ms` | `0 ns` | unchanged: `2;12` | duplicate-only weak ID `12` skipped |
| robot `1160` | `7.41 ms` | `0 ns` | unchanged: `12` | duplicate-only weak ID `12` skipped |
| robot `1161` | `8.35 ms` | `0 ns` | unchanged: `12` | duplicate-only weak ID `12` skipped |
| robot `1162` | `9.94 ms` | `0 ns` | unchanged: `12` | duplicate-only weak ID `12` skipped |
| robot `1163` | `12.04 ms` | `0 ns` | unchanged: `12` | previous worst robot tail skipped |
| robot `1176` | `6.60 ms` | `0 ns` | unchanged: `2;12` | duplicate-only weak ID `12` skipped |
| robot `1774` | `6.19 ms` | `0 ns` | preserved: `5` | recovered through pre/full-adjacent quads; control passes |

Non-PGO robot-scoped full gate:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_detected_robot_skip_diag_20260603`
- sha256:
  `8cffe6fa7016114d39c6c7d33d6128efeeb561a3c34cc79de95dab967d3bcc32`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_sparse_detected_robot_skip_both_fullgate_20260603_work`
- quality:
  robot `3017`, still `50 OK / 8 LOW / 4 HIGH / 6 DUP`
- timing:
  combined `1.495 / 1.112 / 3.140 / 8.763 / 16.107 ms`;
  robot `1.346 / 1.099 / 2.303 / 5.384 / 10.742 ms`;
  stills `5.960 / 5.269 / 13.419 / 16.107 / 16.107 ms`.

PGO-use full gate:

| Scope | Quality | Avg | P50 | P95 | P99 | Max |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| combined | `2110 frames` | `1.476 ms` | `1.130 ms` | `2.889 ms` | `8.772 ms` | `16.304 ms` |
| robot | `3017 detections` | `1.338 ms` | `1.123 ms` | `2.252 ms` | `5.239 ms` | `10.664 ms` |
| stills | `50 OK / 8 LOW / 4 HIGH / 6 DUP` | `5.630 ms` | `4.998 ms` | `12.701 ms` | `16.304 ms` | `16.304 ms` |

Verdict:

- Reject as the production replacement for now. It preserves all quality counts
  and materially improves robot max/P99 plus still avg/P50/P95/max, but it
  regresses robot P50/P95 against the accepted PGO baseline
  (`1.123 / 2.252 ms` vs accepted `1.050 / 2.092 ms`).
- Useful evidence: the `116x` robot tail is mostly duplicate-only sparse-tile
  weak rescue. A robot-only skip is correct for those frames and drops the worst
  robot max from about `17 ms` to about `10.7 ms`; the remaining robot tail is
  now low-evidence frame `1164` and unrelated `17xx/4xx` frames.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

47. Low-evidence fragmented trace skip diagnostic.

- date: `2026-06-03`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_fragmented_trace_skip_diag_20260603`
- diagnostic sha256:
  `0954bddb7b5487277cdc3f13a78059065ddb6d777a30cdf65fa93ee715af138f`
- focused output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_fragmented_trace_skip_focus_20260603_work`
- full gate with flag:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_fragmented_trace_skip_fullgate_20260603_work`
- same binary, flag off:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_fragmented_trace_skip_binary_default_fullgate_20260603_work`

Implementation:

- Added default-off diagnostic flag
  `--weak-rescue-skip-low-evidence-fragmented-trace`.
- The guard applies only to `low_evidence_low_contrast_board` weak rescue after
  final rescue ROI proposal, and skips full trace when ROI geometry is
  fragmented-small:
  `rois >= 8`, `area_sum <= 250000`, `max_roi_area <= 150000`.

Focused evidence:

| Case | Trigger | Detections | Trace | Total | Verdict |
| --- | --- | ---: | ---: | ---: | --- |
| robot frame `1305` | low-evidence low-contrast | `0` | `0 ns` | `5.71 ms` | zero-benefit trace skipped |
| robot frame `1163` | sparse tile sheet | `1` | `15.20 ms` | `22.43 ms` | unchanged class, not skipped |
| robot frame `1774` | sparse tile sheet | `1` | `7.52 ms` | `16.96 ms` | unchanged class, not skipped |
| `j2` | low-evidence low-contrast | `30` | `13.65 ms` | `19.47 ms` | recall preserved |
| `c8` | low-evidence low-contrast | `18` | `7.66 ms` | `11.42 ms` | recall preserved |
| `j3` | bright cluster | `30` | `13.50 ms` | `20.05 ms` | recall preserved |
| `cap001` | close/dim cluster | `30` | `10.59 ms` | `15.85 ms` | recall preserved |
| `cap010` | tile sheet | `29` | `4.94 ms` | `11.14 ms` | recall preserved |

Full-gate comparison against the same non-PGO diagnostic binary:

| Variant | Robot detections | Still quality | Combined avg/p50/p95/max | Robot avg/p50/p95/max | Stills avg/p50/p95/max |
| --- | ---: | --- | --- | --- | --- |
| flag off | `3017` | `50 OK / 8 LOW / 4 HIGH / 6 DUP` | `1.553 / 1.093 / 2.921 / 17.093 ms` | `1.405 / 1.080 / 2.328 / 17.093 ms` | `5.995 / 5.403 / 14.225 / 16.858 ms` |
| flag on | `3017` | `50 OK / 8 LOW / 4 HIGH / 6 DUP` | `1.584 / 1.129 / 3.009 / 16.925 ms` | `1.440 / 1.116 / 2.433 / 16.925 ms` | `5.894 / 5.379 / 14.635 / 15.775 ms` |

Verdict:

- Reject as production. The guard is a correct narrow classifier for one
  zero-benefit robot tail frame and it preserves selected hard still recall, but
  the full gate does not beat the accepted PGO artifact and worsens combined
  average/P50/P95 on this non-PGO diagnostic build.
- Useful evidence: low-evidence low-contrast rescue has two separable shapes:
  fragmented-small video clutter that can be skipped without detections, and
  full-frame/large still-board rescue that must not be skipped. This is a
  viable sub-guard only after the main `116x` sparse/full-frame tail is solved.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

## Artifact

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_boundary_roi_guard_20260602`
- sha256: `593319c977bfdd470ac7b1c8f22dd6a9a25be315fa3ec7435cf03bcafcbbfa9d`
- profile: `cm5-universal-3000`
- dictionary: `apriltag16h5`
- still dataset: `/var/lib/helios/eidos-opencv-neon/eidos/stills/manifest.csv`
- robot dataset: not run for these diagnostics because targeted stills already rejected the branches.

Targeted cases:

- dim/blur low-count: `n17`, `n18`, `n20`, `n22`, `n23`, `n24`, `n25`, `cap017`
- controls / regression checks: `c8`, `cap003`, `cap006`, `c9`, `cap008`, `j1`

## Weak-Tile Summary ROIs

Output: `/tmp/eidos_weak_tile_roi_probe_20260523_053103`

Command shape:

```text
--weak-tile-summary-csv PATH
--weak-tile-summary-rois
--weak-tile-summary-sample-x 4|8
--weak-tile-summary-sample-y 4|8
--weak-tile-summary-min-count 2|1
--weak-tile-summary-roi-max-area-percent 20
--weak-tile-summary-roi-max-count 8
```

Key results:

| Case | Baseline det/time | sample4 det/time | sample8 det/time | Verdict |
| --- | ---: | ---: | ---: | --- |
| `n17` | 2 / 3.76 ms | 2 / 5.64 ms | 2 / 5.70 ms | no recovery, slower |
| `n18` | 2 / 3.64 ms | 2 / 4.96 ms | 2 / 4.75 ms | no recovery, slower |
| `n20` | 1 / 4.79 ms | 1 / 4.91 ms | 1 / 4.75 ms | no recovery |
| `n22` | 9 / 4.72 ms | 9 / 3.55 ms | 9 / 3.52 ms | no new recovery |
| `n23` | 4 / 4.58 ms | 4 / 3.65 ms | 4 / 3.60 ms | no new recovery |
| `n24` | 2 / 5.51 ms | 2 / 4.96 ms | 2 / 4.66 ms | no new recovery |
| `n25` | 1 / 5.24 ms | 1 / 4.59 ms | 1 / 4.37 ms | no recovery |
| `cap017` | 2 / 11.35 ms | 2 / 12.98 ms | 2 / 12.85 ms | no recovery, slower |
| `c9` | 19 / 17.24 ms | 15 / 16.70 ms | 15 / 14.69 ms | regression |
| `cap008` | 20 / 12.08 ms | 20 / 14.11 ms | 20 / 18.09 ms | count ok, slower |
| `j1` | 32 / 17.20 ms | 32 / 19.79 ms | 32 / 19.45 ms | count ok, slower |

Interpretation:

- Sparse weak-tile summary itself can be cheap on stills: roughly `112-587 us`
  for the sampled variants in this probe.
- Feeding those boxes as normal ROIs did not recover any targeted dim/blur miss.
- It polluted normal ROI work badly enough to drop `c9` from 19 detections to 15.
- Reject as a detector path. The weak-tile signal may remain useful only as a
  diagnostic feature, not as direct ROI injection.

## Fixed-Dark Evidence ROIs

Output: `/tmp/eidos_fixed_dark_tile_probe_20260523_053133`

Command shapes:

```text
--fixed-dark-roi-tile-evidence
--fixed-dark-roi-threshold 88
--fixed-dark-roi-tile-sample-x 4|8
--fixed-dark-roi-tile-sample-y 4|8
--fixed-dark-roi-max-area-percent 20
```

```text
--fixed-dark-roi-evidence
--fixed-dark-roi-threshold 88
--fixed-dark-roi-max-area-percent 20
```

Key results:

| Case | Baseline det/time | tile sample4 det/time | tile sample8 det/time | full fixed-dark det/time | Verdict |
| --- | ---: | ---: | ---: | ---: | --- |
| `n17` | 2 / 2.91 ms | 2 / 6.36 ms | 2 / 5.03 ms | 2 / 7.41 ms | no recovery, slower |
| `n18` | 2 / 2.87 ms | 2 / 4.87 ms | 2 / 4.19 ms | 2 / 7.01 ms | no recovery, slower |
| `n20` | 1 / 4.12 ms | 1 / 6.70 ms | 1 / 6.40 ms | 1 / 4.88 ms | no recovery |
| `n22` | 9 / 3.28 ms | 9 / 7.08 ms | 9 / 6.88 ms | 9 / 3.66 ms | no new recovery |
| `n23` | 4 / 3.45 ms | 4 / 7.00 ms | 4 / 10.93 ms | 4 / 3.68 ms | no new recovery |
| `n24` | 2 / 4.51 ms | 2 / 7.82 ms | 2 / 7.73 ms | 2 / 4.64 ms | no recovery |
| `n25` | 1 / 4.12 ms | 1 / 7.84 ms | 1 / 7.82 ms | 1 / 4.42 ms | no recovery |
| `cap017` | 2 / 8.96 ms | 2 / 23.20 ms | 2 / 23.01 ms | 2 / 12.77 ms | no recovery, much slower |
| `c8` | 18 / 12.64 ms | 9 / 40.54 ms | 9 / 39.87 ms | 10 / 16.05 ms | severe regression |
| `c9` | 19 / 13.75 ms | 15 / 32.70 ms | 15 / 34.11 ms | 19 / 16.65 ms | tile regression |
| `cap008` | 20 / 8.72 ms | 20 / 37.15 ms | 20 / 41.63 ms | 18 / 5.58 ms | full-path count regression |
| `j1` | 32 / 19.74 ms | 32 / 32.63 ms | 32 / 32.15 ms | 15 / 6.19 ms | full-path count regression |

Interpretation:

- Fixed-dark evidence does not recover the dim/blur low-count cases when routed
  through the current normal ROI/quad/decode path.
- Tile evidence creates unacceptable tails and drops detections on `c8` and
  `c9`.
- Full fixed-dark evidence can reduce time on some cases only by losing real
  detections (`cap008`, `j1`), so it is explicitly rejected.

## Failure-Class Standing

For this dim/blur class, the first failing stage is not solved by simply adding
weak evidence boxes to the normal ROI stream. The boxes either:

- cover too much weak image area and poison/expand the ROI workload;
- fail to produce accurate quads through the existing quad extractor;
- or collide with normal detections and reduce final count.

Next aligned work:

- inspect per-case weak-tile boxes against detection overlays to decide whether
  the boxes are spatially correct but too broad, or spatially wrong;
- if boxes are correct-but-broad, test shape-aware subdivision/refinement inside
  the weak box before normal ROI merge;
- if boxes are wrong, stop using dark/weak occupancy alone and add a cheap
  shape feature before proposing work.

## Visual Box Review

Overlay inputs:

- remote input directory: `/tmp/eidos_weak_overlay_inputs_20260523_053339`
- local rendered PNGs: `/tmp/eidos_weak_overlay_pngs_20260602`
- contact sheet: `/tmp/eidos_weak_overlay_pngs_20260602/contact_sheet.png`
- renderer: `testing/render_weak_box_overlays.py`

Visual interpretation:

- `n18`: weak boxes tightly cover the two tags that are already decoded. They do
  not expose additional missed tag regions.
- `n20`: the central decoded tag is covered; other weak boxes land on unrelated
  scene clutter near frame edges.
- `cap017`: weak boxes are broad and glare-contaminated. They do not isolate the
  left glare-damaged tag into a clean decode region.
- `c9` and `cap008`: weak boxes cover many normal tags plus large unrelated dark
  regions. This matches the detection-count regressions when these boxes are
  injected into the ROI list.

Conclusion: weak/dark occupancy alone is spatially underselective. The next
proposal source needs shape-aware evidence before it is allowed to create ROIs.

## ROI Minmax Probe

Output: `/tmp/eidos_roi_minmax_weak_probe_20260523_053444`

Command shapes:

```text
--roi-mask-mode roi-minmax-dark
```

```text
--weak-tile-summary-rois
--weak-tile-summary-sample-x 8
--weak-tile-summary-sample-y 8
--weak-tile-summary-min-count 1
--weak-tile-summary-roi-max-area-percent 20
--weak-tile-summary-roi-max-count 8
--roi-mask-mode roi-minmax-dark
```

Key results:

| Case | ROI minmax det/time | Weak-tile ROI minmax det/time | Verdict |
| --- | ---: | ---: | --- |
| `n17` | 2 / 3.10 ms | 2 / 5.08 ms | no recovery |
| `n18` | 2 / 3.07 ms | 2 / 4.77 ms | no recovery |
| `n20` | 1 / 3.87 ms | 1 / 3.92 ms | no recovery |
| `n24` | 2 / 3.61 ms | 2 / 4.01 ms | no recovery |
| `n25` | 1 / 3.34 ms | 1 / 3.57 ms | no recovery |
| `cap017` | 1 / 7.54 ms | 1 / 10.83 ms | count regression |
| `c8` | 7 / 8.95 ms | 7 / 11.22 ms | count regression |
| `c9` | 8 / 9.24 ms | 8 / 16.46 ms | count regression |
| `cap008` | 20 / 8.45 ms | 7 / 13.17 ms | weak-box regression |
| `j1` | 9 / 13.89 ms | 14 / 18.59 ms | severe count regression |

Verdict: reject. Local ROI minmax does not recover this failure class and
damages normal/control cases badly.

## Weak-Tile Missing-Only Filter

Patch:

- Added diagnostic flag: `--weak-tile-summary-rois-missing-only`
- Behavior: when `--weak-tile-summary-rois` is active, skip weak-tile boxes that
  already contain the center of a decoded detection.
- Intent: test whether the weak-box regressions came mainly from reprocessing
  already-decoded tags.

Artifact:

- binary: `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_tile_missing_only_20260602`
- sha256: `dd92fd5140dfdbb954c753f2f3b24b20fb46e9d5ebada58c042d6a5f9b13a765`
- output: `/tmp/eidos_weak_tile_missing_only_probe_20260523_053805`
- build command: `CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --bin video_aruco_component_prefilter --features rayon --target aarch64-unknown-linux-musl`

Command shapes:

```text
--weak-tile-summary-rois
--weak-tile-summary-sample-x 8
--weak-tile-summary-sample-y 8
--weak-tile-summary-min-count 1
--weak-tile-summary-roi-max-area-percent 20
--weak-tile-summary-roi-max-count 8
```

```text
--weak-tile-summary-rois
--weak-tile-summary-rois-missing-only
--weak-tile-summary-sample-x 8
--weak-tile-summary-sample-y 8
--weak-tile-summary-min-count 1
--weak-tile-summary-roi-max-area-percent 20
--weak-tile-summary-roi-max-count 8
```

Key results:

| Case | Baseline det/time | Weak ROIs det/time | Missing-only det/time | Verdict |
| --- | ---: | ---: | ---: | --- |
| `n17` | 2 / 2.96 ms | 2 / 5.44 ms | 2 / 5.32 ms | no recovery |
| `n18` | 2 / 2.86 ms | 2 / 4.71 ms | 2 / 4.71 ms | no recovery |
| `n20` | 1 / 3.99 ms | 1 / 4.78 ms | 1 / 4.78 ms | no recovery |
| `n24` | 2 / 4.43 ms | 2 / 4.69 ms | 2 / 4.68 ms | no recovery |
| `n25` | 1 / 4.08 ms | 1 / 4.40 ms | 1 / 4.32 ms | no recovery |
| `cap017` | 2 / 8.76 ms | 2 / 12.92 ms | 2 / 12.79 ms | no recovery, slower |
| `c8` | 18 / 13.87 ms | 18 / 16.27 ms | 18 / 16.97 ms | slower |
| `c9` | 19 / 13.64 ms | 15 / 14.72 ms | 15 / 14.55 ms | count regression remains |
| `cap008` | 20 / 8.94 ms | 20 / 14.21 ms | 20 / 14.26 ms | slower |
| `j1` | 32 / 15.86 ms | 32 / 21.84 ms | 32 / 21.16 ms | slower |

Verdict: reject. The damaging weak boxes are not only boxes that contain
already-decoded detection centers. Weak occupancy is broad enough that even
missing-only filtering cannot make direct ROI injection safe or useful.

## Weak-Box Shape Score Probe

Diagnostic script:

- `testing/weak_box_shape_probe.py`
- local output: `/tmp/eidos_shape_probe_20260602.csv`
- inputs: `/tmp/eidos_weak_overlay_inputs_20260523_053339`

Score features:

- ROI aspect and area
- 8x8 cell luma range
- border mean versus center mean
- dark/bright cell balance
- row/column binary transition count

Top-score examples:

| Case | Box | Score | Interpretation |
| --- | --- | ---: | --- |
| `baseline_n18` | `80:144:208:208` | 12 | real decoded tag |
| `baseline_n20` | `0:352:112:128` | 12 | scene clutter near frame edge |
| `baseline_cap017` | `688:96:128:272` | 10 | broad glare/partial region |
| `baseline_c9` | `1168:0:112:256` | 10 | edge/clutter region |
| `baseline_cap008` | `208:512:144:112` | 11 | real decoded tag |
| `wt_s8_cap008` | `1104:656:96:64` | 12 | non-target clutter/partial region |

Verdict: reject this simple score. It correctly scores some real tag boxes, but
it also gives high scores to clutter and broad partial boxes. Shape-aware gating
cannot be only coarse aspect/range/border/transitions; it needs stronger
geometry, such as explicit edge/line arrangement or a bounded quad candidate
that is validated by decode quality.

## Accepted-Artifact Target Matrix, 2026-06-02

Purpose: re-check the user-called dim/blur stills against the accepted
production artifact before spending full-gate time on new branches.

- production binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- sha256:
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/dimblur_target_matrix_20260602_work`
- command/profile:
  `--profile cm5-universal-3000 --require-production-comparable`
- targeted stills:
  `n18`, `n20`, `n24`, `n25`, `cap010`, `cap017`, `cap008`, `j1`

Key result:

| Variant | Target detections | LOW | HIGH | Target avg | Verdict |
| --- | ---: | ---: | ---: | ---: | --- |
| baseline | 89 | 1 | 0 | 5.168 ms | baseline; only `cap010` is LOW in this target set |
| `--roi-mask-mode retry-frame-weak-if-no-quad` | 89 | 1 | 0 | 5.831 ms | no recovery, slower |
| `--roi-mask-mode roi-minmax-dark` | 49 | 3 | 0 | 5.040 ms | destroys controls (`j1`, `cap010`, `cap017`) |
| `--roi-mask-mode roi-otsu-dark` | 29 | 4 | 0 | 4.315 ms | destroys controls (`j1`, `cap008`, `cap010`, `cap017`) |
| `--weak-rescue-hole-cluster-quads` | 89 | 1 | 0 | 5.592 ms | no recovery, slower |
| `--weak-rescue-component-boundary-quads --weak-rescue-component-boundary-extrema --weak-rescue-component-boundary-merge-detections` | 89 | 1 | 0 | 5.297 ms | no recovery |

Standing:

- On the accepted production artifact, `n18`, `n20`, `n24`, and `n25` are
  count-OK in this targeted matrix.
- The clean target miss in this set is `cap010`, which remains `29/30` and
  misses id `22`.
- ROI minmax/Otsu are explicitly rejected again: they improve no relevant miss
  and sacrifice real detections/corner paths.
- Boundary merge, hole cluster, and retry-weak do not recover the miss, so none
  should advance to a full video + still gate.

## Dark-Weak Parameter Cost Sweep, 2026-06-02

Purpose: after the accepted-artifact matrix reduced this target set to the
`cap010` dark no-quad miss, test whether the explicit dark-weak branch can be
made cheaper while preserving the `cap010` id `22` recovery.

- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_darkweak_explicit_rt_20260602`
- sha256:
  `9d2c17befa740659f229a92bcef6faddd272d5da58dc3750dac966594e404b04`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/darkweak_param_target_sweep_20260602_work`
- command/profile:
  `--profile cm5-universal-3000 --require-production-comparable`
- targeted stills:
  `n18`, `n20`, `n24`, `n25`, `cap010`, `cap017`, `cap008`, `j1`

| Variant | Target detections | LOW | HIGH | Target avg | `cap010` |
| --- | ---: | ---: | ---: | ---: | ---: |
| default dark-weak | 90 | 0 | 0 | 6.880 ms | 30 |
| radius 15 | 90 | 0 | 0 | 6.916 ms | 30 |
| radius 11 | 90 | 0 | 0 | 6.887 ms | 30 |
| ROI scale 8 | 90 | 0 | 0 | 7.187 ms | 30 |
| ROI scale 8 + radius 15 | 90 | 0 | 0 | 6.872 ms | 30 |
| blackhat threshold 18 | 90 | 0 | 0 | 7.137 ms | 30 |
| tile sample 16x16 | 90 | 0 | 0 | 7.024 ms | 30 |
| ring threshold x100 300 | 90 | 0 | 0 | 7.068 ms | 30 |
| pad/suppress 8 | 90 | 0 | 0 | 7.146 ms | 30 |

Verdict:

- Every tested dark-weak parameter variant preserves the `cap010` recovery, but
  none materially reduces target cost versus the default branch.
- The branch remains quality-positive only for `cap010`, and remains rejected as
  production because prior full gates put combined P50 around `2.8-3.9 ms`
  depending on build/PGO and still P50 around `6.3-8.1 ms`.
- Do not spend full-gate time on these parameter variants unless the selector or
  auxiliary decode cost is changed structurally.

## Dark-Weak Weak-Pixel Threshold Sweep, 2026-06-02

Purpose: test whether raising the fused weak-pixel gate threshold can avoid
auxiliary work on non-target stills while preserving the only clean recovery,
`cap010` id `22`.

Targeted diagnostic:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_darkweak_explicit_rt_20260602`
- sha256:
  `9d2c17befa740659f229a92bcef6faddd272d5da58dc3750dac966594e404b04`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/darkweak_threshold_target_sweep_20260602_work`
- targeted stills:
  `cap010`, slow stills, hard controls, dim stills, and edge LOW cases.

| Variant | Target detections | LOW | HIGH | `cap010` | Target avg |
| --- | ---: | ---: | ---: | ---: | ---: |
| default `2500` | 274 | 5 | 0 | 30 | 11.698 ms |
| `2600` | 274 | 5 | 0 | 30 | 11.336 ms |
| `2750` | 273 | 6 | 0 | 29 | 11.618 ms |
| `2900` | 273 | 6 | 0 | 29 | 11.649 ms |
| `3000` | 273 | 6 | 0 | 29 | 11.264 ms |

Full provenance-stamped gate for the only surviving threshold, `2600`:

- date:
  `2026-06-02T21:11:12Z`
- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_darkweak_explicit_rt_20260602`
- sha256:
  `9d2c17befa740659f229a92bcef6faddd272d5da58dc3750dac966594e404b04`
- command/profile:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_darkweak_explicit_rt_20260602 --profile cm5-universal-3000 --dark-weak-blackhat-min-sampled-pixels 2600`
- robot dataset:
  `/var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw`
- still manifest:
  `/var/lib/helios/eidos-opencv-neon/eidos/stills/manifest.csv`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/darkweak_min2600_fullgate_20260602_work`

| Scope | Quality | Avg | P50 | P95 | P99 | Max |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| combined | 2110 frames | 3.262 ms | 2.793 ms | 4.925 ms | 12.931 ms | 19.955 ms |
| robot | 3016 detections | 3.116 ms | 2.785 ms | 4.050 ms | 11.366 ms | 19.315 ms |
| stills | 51 OK / 7 LOW / 4 HIGH / 6 DUPLICATE | 7.653 ms | 6.366 ms | 16.207 ms | 19.955 ms | 19.955 ms |

Worst offenders:

- slowest video frames:
  `1163` 19.315 ms, `1162` 18.744 ms, `1159` 15.499 ms,
  `1160` 15.112 ms, `1161` 14.978 ms.
- slowest stills:
  `j3` 19.955 ms, `j2` 19.467 ms, `j4` 17.111 ms,
  `cap001` 16.207 ms, `cap021` 14.801 ms.

Verdict:

- Reject `2600` as production. It preserves `cap010`, but does not materially
  improve the full workload versus the default dark-weak branch.
- Thresholds `2750+` are invalid because they lose the `cap010` id `22`
  recovery.
- The gate threshold is now exhausted as a tuning lever. The remaining
  dark-class path would need a structural selector/materializer change, not
  another weak-pixel threshold.

## Weak-Sample Copy/Count Split, 2026-06-02

Purpose: test whether the always-paid dark-weak weak-pixel counter can be made
cheaper by separating the normal gray-frame copy from sparse raw-row sampling.
This preserves the sampled coordinates and threshold semantics; final detections
still come from the same dark-weak selector, scaled blackhat ROI mask, real quad
extraction, decode, and postprocess path.

Source change:

- `copy_gray_to_frame_count_weak_samples` now calls the normal frame copy once,
  then counts sparse rows directly from the raw gray buffer.
- This is expected to be behavior-equivalent for the detector output.

Diagnostic artifact:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weakcopy_count_split_20260602`
- sha256:
  `8a6048699481d21dbe4f5124771bb5c0f9ae7c0076c2212cfe9808355175d468`
- build command:
  `CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --features rayon --target aarch64-unknown-linux-musl --bin video_aruco_component_prefilter`
- targeted output without explicit dark flag:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weakcopy_count_split_target_20260602_work`
- targeted output with explicit dark flag:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weakcopy_count_split_dark_target_20260602_work`

Important setup correction:

- Current source keeps production `cm5-universal-3000` dark-weak disabled.
- Therefore the first targeted run without `--dark-weak-blackhat` correctly left
  `cap010` at `29/30`; it is not valid recovery evidence.

Explicit dark-weak targeted result:

- base command/profile:
  `--profile cm5-universal-3000 --require-production-comparable --dark-weak-blackhat --dark-weak-blackhat-new-ids-only`
- targeted stills:
  `cap010`, slow stills, hard controls, dim stills, and edge LOW cases.

| Variant | Target detections | LOW | HIGH | `cap010` | Target avg |
| --- | ---: | ---: | ---: | ---: | ---: |
| dark default | 274 | 5 | 0 | 30 | 11.300 ms |
| dark min2600 | 274 | 5 | 0 | 30 | 11.348 ms |

Verdict:

- The copy/count split preserves the `cap010` recovery when dark-weak is
  explicitly enabled.
- It does not produce a convincing targeted timing improvement, so it does not
  advance to a full gate.
- Keep only as a small behavior-equivalent cleanup unless later full-source
  profiling shows this function on the hot path.

## Current-Source Build Feature Check, 2026-06-02

Purpose: resolve why current-source diagnostic artifacts were measuring around
`3 ms` robot P50 while the accepted production artifact is around `1 ms`.

Accepted production artifact:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- sha256:
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`

Current-source non-NEON diagnostic:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weakcopy_count_split_20260602`
- sha256:
  `8a6048699481d21dbe4f5124771bb5c0f9ae7c0076c2212cfe9808355175d468`
- build command used only `--features rayon`.
- quick robot result: `3016` detections, avg/P50/P95/max
  `3.306 / 3.010 / 4.081 / 20.389 ms`.

Current-source NEON diagnostic:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_source_neon_20260602`
- sha256:
  `0d110eff5f580e4623c66986725f07fa129e303e2089177d8a35057bc6bb5498`
- build command:
  `CARGO_TARGET_DIR=target/current-neon-release CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --features rayon,neon --target aarch64-unknown-linux-musl --bin video_aruco_component_prefilter`
- quick robot result: `3017` detections, avg/P50/P95/max
  `1.362 / 1.044 / 2.200 / 17.022 ms`.

Verdict:

- Any CM5 detector candidate that is intended to be production-comparable must
  be built with `--features rayon,neon`.
- Prior non-NEON timings are valid only for same-binary diagnostics; they must
  not be used to reject or accept production detector logic.

## Dark-Weak Stat Gate, 2026-06-02

Purpose: test whether the cap010 dark/blur miss can be recovered without
running ROI-local blackhat on broad dark frames such as `j2`.

Implementation:

- Added explicit diagnostic flag `--dark-weak-blackhat-stat-gate`.
- The existing sparse dark-weak sampling pass now also derives mean, variance,
  and bright-pixel ratio.
- With the gate enabled, dark-weak blackhat is allowed only when the sampled
  frame statistics pass configurable generic thresholds. Defaults are:
  variance `>=6000`, bright_x1000 `>=100`, mean `0..255`.
- This is not keyed on filename, resolution, or board layout.

Diagnostic artifact:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_neon_statgate_20260602`
- sha256:
  `6a485a8bd55e3606af1a68062964c5ba7ea3c02bfd7e4f62bbf86b95f71c0dce`
- build command:
  `CARGO_TARGET_DIR=target/current-neon-statgate CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --features rayon,neon --target aarch64-unknown-linux-musl --bin video_aruco_component_prefilter`
- targeted output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/neon_statgate_target_20260602_work`
- full gate output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/neon_statgate_fullgate_20260602_work`

Exact full-gate command:

```text
testing/cm5_universal_gate.sh --bin /var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_neon_statgate_20260602 --out-dir /var/lib/helios/eidos-opencv-neon/eidos/metrics/neon_statgate_fullgate_20260602_work --rayon-threads 2 --profile cm5-universal-3000 --detector-arg --dark-weak-blackhat --detector-arg --dark-weak-blackhat-new-ids-only --detector-arg --dark-weak-blackhat-stat-gate --no-fail
```

Full-gate result:

| Scope | Quality | Avg | P50 | P95 | P99 | Max |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| combined | 2110 frames | 1.523 ms | 1.072 ms | 2.999 ms | 10.266 ms | 17.799 ms |
| robot | 3017 detections | 1.383 ms | 1.060 ms | 2.262 ms | 8.466 ms | 17.799 ms |
| stills | 51 OK / 7 LOW / 4 HIGH / 6 DUPLICATE | 5.735 ms | 5.216 ms | 13.346 ms | 15.157 ms | 15.157 ms |

Worst offenders:

- slowest video frames:
  `1163` 17.799 ms, `1162` 14.109 ms, `1160` 14.032 ms,
  `1161` 12.411 ms, `1173` 11.789 ms.
- slowest stills:
  `j2` 15.157 ms, `j3` 14.852 ms, `c4` 13.471 ms,
  `cap001` 13.346 ms, `j4` 12.954 ms.

Verdict:

- The stat gate recovers `cap010` from `29` to `30` and improves the full still
  max versus ungated NEON dark-weak (`15.157 ms` vs `16.232 ms`).
- It is still not accepted production: compared with the accepted artifact it
  improves one still-quality failure, but worsens combined P95 (`2.999 ms` vs
  `2.771 ms`) and robot P95 (`2.262 ms` vs `2.108 ms`).
- Keep as a diagnostic branch unless the next pass can remove the always-paid
  dark sample/stat cost or prove the quality win is worth the tail regression
  under the full success criteria.

### Dark-Weak Stat-Gate Sample Cost Sweep, 2026-06-02

Purpose: reduce the always-paid sparse sample/stat cost from the stat-gated
dark-weak path while preserving `cap010` recovery.

Artifact:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_neon_statgate_20260602`
- sha256:
  `6a485a8bd55e3606af1a68062964c5ba7ea3c02bfd7e4f62bbf86b95f71c0dce`
- targeted outputs:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/neon_statgate_sample_sweep_20260602_work`
  and
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/neon_statgate_coarse_sample_target_20260602_work`

Targeted sweep summary:

| Variant | `cap010` | Target Avg | Target P50 | Target P95 | Target Max | Verdict |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| sample16/min2500 | 30 | 8.624 ms | 9.349 ms | 15.499 ms | 15.499 ms | baseline stat gate |
| sample24/min1110 | 30 | 8.743 ms | 8.642 ms | 15.817 ms | 15.817 ms | survives |
| sample32/min625 | 30 | 8.782 ms | 8.340 ms | 17.072 ms | 17.072 ms | worse target tail |
| sample40/min400 | 30 | 8.731 ms | 10.308 ms | 15.249 ms | 15.249 ms | survives |
| sample64/min156 | 30 | 8.662 ms | 8.237 ms | 15.126 ms | 15.126 ms | best first sweep |
| sample80/min100 | 30 | 8.564 ms | 8.839 ms | 16.529 ms | 16.529 ms | survives |
| sample96/min70 | 29 | 8.705 ms | 8.303 ms | 15.838 ms | 15.838 ms | reject: loses `cap010` |
| sample128/min39 | 30 | 8.619 ms | 8.309 ms | 15.195 ms | 15.195 ms | full-gated |
| sample160/min25 | 30 | 8.638 ms | 9.446 ms | 16.924 ms | 16.924 ms | worse target tail |

Full gate, sample64/min156:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/neon_statgate_s64_fullgate_20260602_work`
- command:
  `--profile cm5-universal-3000 --dark-weak-blackhat --dark-weak-blackhat-new-ids-only --dark-weak-blackhat-stat-gate --dark-weak-blackhat-sample-x 64 --dark-weak-blackhat-sample-y 64 --dark-weak-blackhat-min-sampled-pixels 156`

| Scope | Quality | Avg | P50 | P95 | P99 | Max |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| combined | 2110 frames | 1.508 ms | 1.070 ms | 2.771 ms | 10.110 ms | 16.487 ms |
| robot | 3017 detections | 1.364 ms | 1.061 ms | 2.152 ms | 8.659 ms | 16.487 ms |
| stills | 51 OK / 7 LOW / 4 HIGH / 6 DUPLICATE | 5.810 ms | 5.270 ms | 12.994 ms | 15.582 ms | 15.582 ms |

Slowest sample64/min156 offenders:

- video:
  `1163` 16.487 ms, `1161` 15.885 ms, `1162` 14.128 ms,
  `1160` 12.308 ms, `1159` 11.476 ms.
- stills:
  `j2` 15.582 ms, `cap001` 13.789 ms, `j3` 13.340 ms,
  `j4` 12.994 ms, `c3` 11.868 ms.

Sequential repeat, accepted artifact:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/accepted_repeat_seq_for_s64_compare_20260602_work`
- robot `3017`; still quality `50 OK / 8 LOW / 4 HIGH / 6 DUPLICATE`.
- combined avg/P50/P95/P99/max:
  `1.483 / 1.058 / 2.782 / 10.016 / 16.918 ms`.
- robot avg/P50/P95/P99/max:
  `1.340 / 1.051 / 2.022 / 8.699 / 16.511 ms`.
- still avg/P50/P95/P99/max:
  `5.767 / 5.112 / 13.672 / 16.918 / 16.918 ms`.

Sequential repeat, sample64/min156:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/neon_statgate_s64_repeat_seq_20260602_work`
- robot `3017`; still quality `51 OK / 7 LOW / 4 HIGH / 6 DUPLICATE`.
- combined avg/P50/P95/P99/max:
  `1.516 / 1.072 / 2.829 / 10.320 / 16.532 ms`.
- robot avg/P50/P95/P99/max:
  `1.373 / 1.061 / 2.226 / 8.649 / 16.532 ms`.
- still avg/P50/P95/P99/max:
  `5.819 / 5.231 / 13.169 / 15.100 / 15.100 ms`.

Invalid evidence note:

- Outputs
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/accepted_repeat_for_s64_compare_20260602_work`
  and
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/neon_statgate_s64_repeat_20260602_work`
  were accidentally run concurrently on the CM5. Their timing is invalid and
  must not be used for acceptance/rejection.

Full gate, sample128/min39:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/neon_statgate_s128_fullgate_20260602_work`
- robot `3017`; still quality `51 OK / 7 LOW / 4 HIGH / 6 DUPLICATE`.
- combined avg/P50/P95/P99/max:
  `1.511 / 1.065 / 2.967 / 10.267 / 17.647 ms`.
- robot avg/P50/P95/P99/max:
  `1.365 / 1.057 / 2.197 / 8.401 / 17.647 ms`.
- still avg/P50/P95/P99/max:
  `5.900 / 5.285 / 13.432 / 17.494 / 17.494 ms`.

Verdict:

- sample64/min156 is the best dark-weak stat-gate candidate so far. It
  consistently recovers `cap010` and improves still quality by one failure.
- It is still not accepted production. The valid sequential repeat worsens
  combined avg/P50/P95 and robot avg/P50/P95 versus the accepted artifact, even
  though it improves still P95/P99/max and removes the `cap010` LOW.
- sample128/min39 does not beat sample64/min156 on the full gate and worsens
  max latency.
- The surviving technical problem is now narrow: recover `cap010` without any
  always-paid robot-frame sampling, or make the dark/stat sample effectively
  free by folding it into an existing pass.

### NEON PGO Verification for Stat-Gated Dark-Weak, 2026-06-02

Purpose: test the best stat-gated dark-weak candidate under production-comparable
CM5 codegen. Previous PGO dark-weak results were not production-comparable
because they were built without the `neon` feature.

Training:

- PGO-generate binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_statgate_neon_pgo_gen_20260602`
- sha256:
  `5ff33b9e9fe1990f2ed6b24fde24f43a8c4a03364761cdd23b9cb3ffd7bbeec6`
- build command:
  `RUSTFLAGS='-Cprofile-generate=/tmp/eidos_statgate_pgo/raw' CARGO_TARGET_DIR=target/pgo-statgate-gen CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --features rayon,neon --target aarch64-unknown-linux-musl --bin video_aruco_component_prefilter`
- training command shape:
  direct CM5 script, with `LLVM_PROFILE_FILE` set in each detector process.
- training workload:
  robot video plus all `68` still manifest entries, using the exact
  sample64/min156 candidate args.
- profile files:
  `69` `.profraw` files.
- merged profile:
  `/tmp/eidos_statgate_pgo/statgate_neon_s64_20260602.profdata`.

PGO-use artifact:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_statgate_neon_pgo_use_20260602`
- sha256:
  `9df9cfdf0227e2830cfa7c919e83bb1525030cc0eca57999619ecc924c69c29a`
- build command:
  `RUSTFLAGS='-Cprofile-use=/tmp/eidos_statgate_pgo/statgate_neon_s64_20260602.profdata' CARGO_TARGET_DIR=target/pgo-statgate-use CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --features rayon,neon --target aarch64-unknown-linux-musl --bin video_aruco_component_prefilter`
- full gate output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/statgate_neon_pgo_s64_fullgate_20260602_work`
- full gate command:
  `testing/cm5_universal_gate.sh --bin /var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_statgate_neon_pgo_use_20260602 --out-dir /var/lib/helios/eidos-opencv-neon/eidos/metrics/statgate_neon_pgo_s64_fullgate_20260602_work --rayon-threads 2 --profile cm5-universal-3000 --detector-arg --dark-weak-blackhat --detector-arg --dark-weak-blackhat-new-ids-only --detector-arg --dark-weak-blackhat-stat-gate --detector-arg --dark-weak-blackhat-sample-x --detector-arg 64 --detector-arg --dark-weak-blackhat-sample-y --detector-arg 64 --detector-arg --dark-weak-blackhat-min-sampled-pixels --detector-arg 156 --no-fail`

Full gate result:

| Scope | Quality | Avg | P50 | P95 | P99 | Max |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| combined | 2110 frames | 1.513 ms | 1.091 ms | 3.023 ms | 9.810 ms | 16.261 ms |
| robot | 3017 detections | 1.379 ms | 1.083 ms | 2.168 ms | 8.187 ms | 16.261 ms |
| stills | 51 OK / 7 LOW / 4 HIGH / 6 DUPLICATE | 5.528 ms | 5.001 ms | 12.442 ms | 15.094 ms | 15.094 ms |

Worst offenders:

- slowest video:
  `1163` 16.261 ms, `1162` 13.734 ms, `1161` 12.583 ms,
  `1160` 12.291 ms, `1156` 11.541 ms.
- slowest stills:
  `j2` 15.094 ms, `j3` 13.085 ms, `cap001` 12.885 ms,
  `j4` 12.442 ms, `c3` 11.603 ms.

Verdict:

- Reject as production for now. NEON PGO improves still timing and keeps
  `cap010` recovered, but it still worsens robot and combined timing versus the
  accepted artifact's valid sequential repeat:
  - accepted robot P50/P95: `1.051 / 2.022 ms`
  - stat-gate PGO robot P50/P95: `1.083 / 2.168 ms`
  - accepted combined P50/P95: `1.058 / 2.782 ms`
  - stat-gate PGO combined P50/P95: `1.091 / 3.023 ms`
- The quality gain is real but not free. Under the current success criteria,
  the branch remains diagnostic until the dark evidence can be sourced from an
  already-paid pass or otherwise made neutral on robot/combined timing.

### Production-Comparable Build Guard Verification, 2026-06-02

Purpose: prevent a non-NEON aarch64 artifact from being benchmarked or reported
as production-comparable when `--require-production-comparable` is set.

Local validation before CM5 upload:

- `cargo fmt --check -p eidos-benches`: pass.
- `cargo test -p eidos-benches --bin video_aruco_component_prefilter --features rayon realtime_standard_args_use_universal_3000_core_settings`: pass.

Artifacts:

| Build | Binary | SHA256 | Build command |
| --- | --- | --- | --- |
| non-NEON guard check | `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_guard_nonneon_20260602` | `59632695d283421d7c2df40c53d501a8fbaee9abe1aa5330241e0af9204a710c` | `CARGO_TARGET_DIR=target/current-guard-nonneon CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --features rayon --target aarch64-unknown-linux-musl --bin video_aruco_component_prefilter` |
| NEON guard check | `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_guard_neon_20260602` | `00be9215e5b1222cfecfd463c9433ec9bbe775789efbb35d1dcbc020bca21533` | `CARGO_TARGET_DIR=target/current-guard-neon CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --features rayon,neon --target aarch64-unknown-linux-musl --bin video_aruco_component_prefilter` |

Shared CM5 smoke command shape:

`RAYON_NUM_THREADS=2 $BIN --raw-gray /var/lib/helios/eidos-opencv-neon/eidos/stills/cap010_1280x720.raw --width 1280 --height 720 --dictionary apriltag16h5 --profile cm5-universal-3000 --total-only --require-production-comparable --csv /tmp/guard_*.csv --detections-csv /tmp/guard_*_det.csv`

Observed behavior:

- non-NEON artifact exits `1`, produces no CSV, and prints:
  `--require-production-comparable was set, but this aarch64 build is missing the neon feature`.
- NEON artifact exits `0` through the same path. The one-frame smoke check
  on `cap010` reports `29` detections in `8.76 ms`.

Verdict:

- The guard is active and blocks the known misleading class of CM5 timing runs:
  aarch64 builds without the `neon` feature cannot pass a
  `--require-production-comparable` run.
- Any future candidate result must report this flag, binary path, SHA256, and
  feature-compatible build command before it can be compared to the accepted
  production artifact.

### Dark-Weak Tile Sampling Follow-Up, 2026-06-02

Purpose: reduce the cost of the `cap010` dark/no-quad recovery path by making
the tile-ring selector coarser, while preserving the single-detector benchmark
path and full workload reporting.

Targeted selector sweep:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_guard_neon_20260602`
- sha256:
  `00be9215e5b1222cfecfd463c9433ec9bbe775789efbb35d1dcbc020bca21533`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tile_sample_target_sweep_20260602_work`
- tested labels:
  `cap010`, `cap001`, `cap002`, `j4`, `c3`, `c4`
- tested tile samples:
  `8`, `12`, `16`, `24`, `32`

Targeted result:

- Every tested tile sample recovered `cap010` id `22`.
- Duplicate-sensitive controls stayed duplicate (`cap001`, `cap002`, `j4`);
  tile sampling did not fix that class and did not make it newly worse.
- `c3/c4` remained at `19` detections. Those rows are tracked as timing and
  no-quad controls, not as tuning truth.

Current-source NEON full gates:

| Variant | Binary SHA | Extra args | Still quality | Combined avg/P50/P95/max | Robot avg/P50/P95/max | Stills avg/P50/P95/max | Output |
| --- | --- | --- | --- | --- | --- | --- | --- |
| no dark compare | `00be9215e5b1222cfecfd463c9433ec9bbe775789efbb35d1dcbc020bca21533` | none | `50 OK / 8 LOW / 4 HIGH / 6 DUP` | `1.509 / 1.070 / 2.735 / 17.488 ms` | `1.367 / 1.061 / 2.200 / 17.488 ms` | `5.778 / 5.141 / 13.314 / 15.958 ms` | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/current_guard_neon_nodark_compare_20260602_work` |
| tile32/default weak sample | `00be9215e5b1222cfecfd463c9433ec9bbe775789efbb35d1dcbc020bca21533` | `--dark-weak-blackhat --dark-weak-blackhat-new-ids-only --dark-weak-blackhat-tile-sample-x 32 --dark-weak-blackhat-tile-sample-y 32` | `51 OK / 7 LOW / 4 HIGH / 6 DUP` | `1.513 / 1.068 / 2.733 / 17.354 ms` | `1.370 / 1.060 / 2.177 / 17.354 ms` | `5.784 / 5.082 / 12.991 / 16.306 ms` | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/darkweak_tile_sample32_fullgate_20260602_work` |
| tile32/sample160 | `00be9215e5b1222cfecfd463c9433ec9bbe775789efbb35d1dcbc020bca21533` | `--dark-weak-blackhat --dark-weak-blackhat-new-ids-only --dark-weak-blackhat-sample-x 160 --dark-weak-blackhat-sample-y 160 --dark-weak-blackhat-min-sampled-pixels 25 --dark-weak-blackhat-tile-sample-x 32 --dark-weak-blackhat-tile-sample-y 32` | `51 OK / 7 LOW / 4 HIGH / 6 DUP` | `1.501 / 1.053 / 2.638 / 17.878 ms` | `1.355 / 1.043 / 2.166 / 16.632 ms` | `5.868 / 5.161 / 13.574 / 17.878 ms` | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/darkweak_sample160_tile32_fullgate_20260602_work` |
| tile32/sample64 | `00be9215e5b1222cfecfd463c9433ec9bbe775789efbb35d1dcbc020bca21533` | `--dark-weak-blackhat --dark-weak-blackhat-new-ids-only --dark-weak-blackhat-sample-x 64 --dark-weak-blackhat-sample-y 64 --dark-weak-blackhat-min-sampled-pixels 156 --dark-weak-blackhat-tile-sample-x 32 --dark-weak-blackhat-tile-sample-y 32` | `51 OK / 7 LOW / 4 HIGH / 6 DUP` | `1.501 / 1.059 / 2.659 / 17.239 ms` | `1.359 / 1.050 / 2.189 / 17.239 ms` | `5.762 / 5.155 / 12.825 / 16.661 ms` | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/darkweak_sample64_tile32_fullgate_20260602_work` |

Existing NEON PGO probe:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_statgate_neon_pgo_use_20260602`
- sha256:
  `9df9cfdf0227e2830cfa7c919e83bb1525030cc0eca57999619ecc924c69c29a`
- note:
  this PGO artifact was trained for the previous stat-gate sample64 candidate,
  not freshly trained for tile32. Treat these as probe numbers until a fresh
  exact PGO train exists.

| Variant | Extra args | Still quality | Combined avg/P50/P95/max | Robot avg/P50/P95/max | Stills avg/P50/P95/max | Output |
| --- | --- | --- | --- | --- | --- | --- |
| tile32/sample64 PGO probe | `--dark-weak-blackhat --dark-weak-blackhat-new-ids-only --dark-weak-blackhat-sample-x 64 --dark-weak-blackhat-sample-y 64 --dark-weak-blackhat-min-sampled-pixels 156 --dark-weak-blackhat-tile-sample-x 32 --dark-weak-blackhat-tile-sample-y 32` | `51 OK / 7 LOW / 4 HIGH / 6 DUP` | `1.500 / 1.080 / 2.519 / 16.523 ms` | `1.366 / 1.072 / 2.099 / 16.510 ms` | `5.540 / 4.826 / 12.977 / 16.523 ms` | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/pgo_probe_sample64_tile32_fullgate_20260602_work` |
| tile32/default weak sample PGO probe | `--dark-weak-blackhat --dark-weak-blackhat-new-ids-only --dark-weak-blackhat-tile-sample-x 32 --dark-weak-blackhat-tile-sample-y 32` | `51 OK / 7 LOW / 4 HIGH / 6 DUP` | `1.498 / 1.088 / 2.603 / 17.179 ms` | `1.361 / 1.080 / 2.080 / 16.350 ms` | `5.611 / 5.013 / 12.430 / 17.179 ms` | `/var/lib/helios/eidos-opencv-neon/eidos/metrics/pgo_probe_defaultweak_tile32_fullgate_20260602_work` |

Fresh accepted comparator:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- sha256:
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/accepted_fresh_compare_for_tile32_20260602_work`
- still quality:
  `50 OK / 8 LOW / 4 HIGH / 6 DUP`
- combined avg/P50/P95/max:
  `1.492 / 1.058 / 2.886 / 18.772 ms`
- robot avg/P50/P95/max:
  `1.345 / 1.050 / 2.092 / 16.999 ms`
- stills avg/P50/P95/max:
  `5.927 / 5.410 / 12.947 / 18.772 ms`

Verdict:

- Tile32 is a surviving improvement lead. It preserves the real `cap010` id
  `22` recovery and reduces selector detail without quality loss in the
  targeted controls.
- The best PGO probe for stills is `tile32/default weak sample`: it improves
  still quality by one and improves still P50/P95 versus the fresh accepted
  comparator (`5.013 / 12.430 ms` vs `5.410 / 12.947 ms`).
- It is not a clean production replacement yet. Versus the fresh accepted
  comparator, robot avg/P50 are worse (`1.361 / 1.080 ms` vs
  `1.345 / 1.050 ms`), although robot P95 improves slightly
  (`2.080 ms` vs `2.092 ms`) and combined P95 improves
  (`2.603 ms` vs `2.886 ms`).
- Next step, if this lead is pursued, is an exact NEON PGO train for the
  tile32/default-weak candidate followed by the standard universal gate. Do not
  promote it as accepted production until that exact artifact beats the fresh
  accepted comparator on quality and does not regress robot avg/P50.

### Tail-Latency Root Cause, 2026-06-02

Purpose: respond to the stricter requirement that max latency must be below
`5 ms`, not merely that P50/P95 improve. The accepted artifact has `16-18 ms`
outliers, so the first task is identifying the stage that creates the tail.

Accepted production-comparable artifact under test:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- sha256:
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`

Slow-frame stage diagnostic:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_stage_diag_accepted_20260602_work`
- command shape:
  single-frame slices with `--skip-frames`, `--max-frames 1`,
  `--total-stage-timing`, and `--total-deep-stage-timing`.

Representative video frames:

| Frame | Total | Detections | Dominant stage | Detail |
| ---: | ---: | ---: | --- | --- |
| `1163` | `17.94 ms` | `1` | weak rescue | `16.67 ms` weak rescue; `12.26 ms` weak-rescue trace over `966400 px` |
| `1305` | `11.34 ms` | `0` | weak rescue | `10.24 ms` weak rescue; `5.93 ms` weak-rescue trace; adds `0` detections |
| `1774` | `12.84 ms` | `1` | weak rescue | `6.54 ms` weak-rescue trace; ROI-only already finds `1` detection |

Disabling weak rescue:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/accepted_disable_weak_fullgate_20260602_work`
- extra args:
  `--disable-weak-rescue`
- result:
  - combined avg/P50/P95/max:
    `0.998 / 0.962 / 1.356 / 4.673 ms`
  - robot avg/P50/P95/max:
    `1.006 / 0.964 / 1.356 / 4.673 ms`
  - stills avg/P50/P95/max:
    `0.757 / 0.750 / 1.321 / 1.921 ms`
  - robot detections:
    `2999`
  - still quality:
    `1 OK / 67 LOW / 0 HIGH / 0 DUP`

Interpretation:

- Weak rescue is the tail source.
- Weak rescue is also currently carrying most still recall. Turning it off gets
  under the `5 ms` max target but destroys the detector objective.
- Therefore the problem is not PGO or small parameter tuning. The current
  full-trace weak-rescue shape is incompatible with the new tail requirement.

ROI-only skip diagnostic:

- code artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_tail_roionly2_neon_20260602`
- sha256:
  `6d795f1e94745b80d513726c4280e1fccb94bb8849957a73015283544f15c8af`
- build command:
  `CARGO_TARGET_DIR=target/tail-roionly-neon2 CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --features rayon,neon --target aarch64-unknown-linux-musl --bin video_aruco_component_prefilter`
- new diagnostic args:
  - `--weak-rescue-roi-only-skip-full-min-added N`
  - `--weak-rescue-roi-only-skip-full-min-detections N`
- local validation:
  - `cargo fmt --check -p eidos-benches`: pass.
  - `cargo test -p eidos-benches --bin video_aruco_component_prefilter --features rayon realtime_standard_args_use_universal_3000_core_settings`: pass.

Targeted result with `--weak-rescue-roi-only-skip-full-min-detections 1`:

| Frame | Baseline total/detections | Skip total/detections |
| ---: | ---: | ---: |
| `1159` | `13.466 ms / 2` | `1.943 ms / 2` |
| `1160` | `13.244 ms / 1` | `2.174 ms / 1` |
| `1161` | `14.887 ms / 1` | `2.229 ms / 1` |
| `1162` | `15.583 ms / 1` | `2.019 ms / 1` |
| `1163` | `20.206 ms / 1` | `1.936 ms / 1` |
| `1305` | `10.596 ms / 0` | `10.561 ms / 0` |
| `1774` | `15.837 ms / 1` | `2.011 ms / 1` |

Full gate with ROI-only skip:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_roionly2_fullgate_20260602_work`
- extra args:
  `--weak-rescue-roi-only-skip-full-min-detections 1`
- result:
  - combined avg/P50/P95/max:
    `1.266 / 1.072 / 2.128 / 16.249 ms`
  - robot avg/P50/P95/max:
    `1.222 / 1.061 / 2.049 / 9.977 ms`
  - stills avg/P50/P95/max:
    `2.563 / 1.701 / 8.830 / 16.249 ms`
  - robot detections:
    `3017`
  - still quality:
    `23 OK / 43 LOW / 0 HIGH / 2 DUP`

Verdict:

- Reject as production. The ROI-only skip proves many video outliers are
  avoidable without losing robot detections, but still recall collapses because
  many stills require full weak-rescue trace to recover tags.
- Remaining video outliers like frame `1305` are zero-benefit weak-rescue
  traces. A bounded detector should not spend `~10 ms` and return no
  detections.

Worst-still stage diagnostic:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_stage_diag_stills_accepted_20260602_work`

Representative stills:

| Label | Total | Dominant stage | Detail |
| --- | ---: | --- | --- |
| `j2` | `15.10 ms` | weak rescue | `14.24 ms` weak rescue; `9.99 ms` trace over `906240 px`; adds `30` detections |
| `j3` | `14.78 ms` | weak rescue | `13.37 ms` weak rescue; `8.32 ms` trace over `1351680 px`; adds `31` detections before postprocess |
| `cap001` | `13.43 ms` | weak rescue | `12.03 ms` weak rescue; `8.67 ms` trace over `921600 px`; final duplicate id `5` remains |
| `c8` | `9.86 ms` | weak rescue | `9.09 ms` weak rescue; `6.55 ms` trace over `921600 px`; final count `18` |

Existing bounded/tuning probes:

- force tile proposal on slow video frames:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_force_tile_target_20260602_work`
  - did not solve tail; `1163` stayed `13.433 ms`, `1305` stayed
    `13.011 ms`.
- large-ROI split sweep:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_large_split_sweep_20260602_work`
  - did not solve tail; representative slow cases stayed `8-16 ms`, and
    no-merge variants damaged still recall.
- quad proposal mode sweep:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_quad_mode_sweep_20260602_work`
  - `run-extrema` reduced some video/still timings but destroyed still recall
    (`j2` went to `0` detections, `j3` to `2`, `cap001` to `3`).
  - DP-derived modes preserve still recall but keep high tail.
  - min-area-rect modes were intentionally not tested as candidates because
    corner accuracy is mandatory.

Current conclusion:

- The first failing stage for the max-latency objective is weak-rescue full
  contour tracing over large or pathological ROIs.
- Existing knobs do not produce a detector that is both under `5 ms` max and
  still-recovers the hard still suite.
- The next viable implementation work is a replacement for full weak-rescue
  trace: bounded, tile/component-derived real quad generation that keeps corner
  accuracy, plus a no-result budget rule so zero-benefit weak rescue cannot
  exceed the tail budget.

Additional sub-5ms tail probes, 2026-06-02:

1. Budgeted weak-rescue trace diagnostic.

- code artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_tail_budget_neon_20260602`
- sha256:
  `6ef46cf0640c7482f4ef18440bf7e7dfa8c69125ad3a9e03943075c3fe3bef06`
- new diagnostic args:
  - `--weak-rescue-trace-budget-us N`
  - `--weak-rescue-trace-budget-tile-width N`
  - `--weak-rescue-trace-budget-tile-height N`
  - `--weak-rescue-trace-budget-tile-overlap N`
- target output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_budget_target_20260602_work`
  and `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_budget_small_target_20260602_work`

Representative results:

| Variant | `1163` | `1305` | `j2` | `j3` | `c8` | `cap001` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `2500us 256x192 o32` | `9.210 ms / 1` | `8.154 ms / 0` | `7.760 ms / 2` | `8.620 ms / 2` | `6.133 ms / 1` | `7.245 ms / 14` |
| `500us 96x96 o16` | `7.085 ms / 1` | `5.804 ms / 0` | `5.294 ms / 0` | not run | `3.761 ms / 0` | `5.204 ms / 3` |
| `1500us 96x96 o16` | `7.880 ms / 1` | `6.927 ms / 0` | `6.419 ms / 1` | not run | `4.722 ms / 0` | `6.153 ms / 3` |

Verdict:

- Reject. The budget check happens between tile traces, but a single tile still
  carries enough setup/trace cost to miss the `5 ms` max target on video tail
  frames. Lower budgets only reduce detections; they do not preserve still
  recall.

2. Existing split/worker shape sweep on the accepted PGO binary.

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- target output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_existing_shape_target_20260602_work`

Representative results with `RAYON_NUM_THREADS=4`, `--rayon-threads 4`, and
`--roi-quad-workers 4`:

| Variant | `1163` | `1305` | `j2` | `j3` | `c8` | `cap001` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| baseline r4 | `19.938 ms / 1` | `11.972 ms / 0` | `16.818 ms / 30` | `17.878 ms / 30` | `9.949 ms / 18` | `14.964 ms / 30` |
| grid `320x240` r4 | `18.298 ms / 1` | `13.147 ms / 0` | `16.227 ms / 30` | `19.113 ms / 30` | `9.865 ms / 18` | `13.194 ms / 30` |
| grid `256x192` r4 | `18.135 ms / 1` | `12.482 ms / 0` | `16.418 ms / 30` | `18.556 ms / 30` | `10.147 ms / 18` | `13.035 ms / 30` |

Verdict:

- Reject. More workers and full-ROI grid splitting preserve recall but remain in
  the same high-tail class, and four workers worsened several targeted cases.

3. Cheap source diagnostic using existing component/hole generators.

- target output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_alt_sources_target_20260602_work`

Best useful speed shape:

| Variant | `1163` | `1305` | `j2` | `j3` | `c8` | `cap001` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `project_perim_grid` | `5.775 ms / 1` | `12.356 ms / 0` | `5.442 ms / 26` | `6.559 ms / 3` | `4.388 ms / 15` | `4.385 ms / 3` |

Verdict:

- Reject as a detector, but keep the evidence. Cheap component-derived quads
  can replace some trace work, but miss whole failure classes (`j3`, `cap001`)
  and still do not solve zero-detection video frame `1305`.

4. Combined pre-trace cheap candidate pool diagnostic.

- code artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_tail_combined_neon_20260602`
- sha256:
  `c281435cf06aece7ff78a1a009040208a788436353982241bc2ee014849a0477`
- new diagnostic arg:
  `--weak-rescue-pretrace-candidate-skip-full-min-detections N`
- target output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_combined_target_20260602_work`

Representative results:

| Threshold | `1163` | `1305` | `j2` | `j3` | `c8` | `cap001` |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `1` | `12.064 ms / 1` | `20.730 ms / 0` | `15.092 ms / 30` | `9.150 ms / 3` | `8.001 ms / 15` | `8.793 ms / 11` |
| `20` | `28.564 ms / 1` | `22.581 ms / 0` | `15.153 ms / 30` | `18.009 ms / 31` | `18.627 ms / 17` | `20.557 ms / 32` |
| `30` | `27.459 ms / 1` | `19.407 ms / 0` | `15.122 ms / 30` | `18.537 ms / 31` | `18.570 ms / 17` | `19.669 ms / 32` |

Verdict:

- Reject. Combining cheap sources after weak-rescue CCL does not make them cheap
  enough; with low threshold it still misses many still detections, and with
  high threshold it falls back into high-tail work. This confirms that the
  replacement cannot just be a wider union of the current candidate generators.

Updated conclusion:

- The current full weak-rescue trace is fundamentally incompatible with a
  strict `<5 ms` max target when still recall must be preserved.
- The cheap candidate family is promising only as a component of a new
  replacement, not as the replacement itself. The missing classes need a better
  source of corners from the weak mask, likely at the run/tile level before
  contour tracing rather than after CCL plus per-ROI trace.

5. Existing weak-rescue boundary candidate diagnostic.

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- target output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_boundary_existing_target_20260602_work`

Representative results:

| Variant | `1163` | `1305` | `j2` | `j3` | `c8` | `cap001` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| boundary hull-DP skip `1` | `10.771 ms / 1` | `13.233 ms / 0` | `8.624 ms / 30` | `15.772 ms / 2` | `5.875 ms / 7` | `11.723 ms / 3` |
| boundary extrema skip `1` | `6.349 ms / 1` | `11.677 ms / 0` | `5.861 ms / 30` | `7.347 ms / 2` | `3.796 ms / 7` | `4.670 ms / 4` |
| boundary line-fit skip `1` | `16.282 ms / 1` | `15.999 ms / 0` | `24.283 ms / 30` | `21.160 ms / 2` | `16.504 ms / 18` | `16.704 ms / 3` |
| boundary extrema merge | `18.935 ms / 1` | `12.276 ms / 0` | `17.162 ms / 30` | `18.916 ms / 30` | `11.188 ms / 18` | `13.834 ms / 31` |

Verdict:

- Reject. Boundary extrema is the best speed shape and uses real run-boundary
  evidence, but it still misses whole hard still classes. Merge variants restore
  recall only by keeping the expensive full trace behavior.

6. Tiled weak-rescue boundary diagnostic.

- code artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_tail_boundary_tile_neon_20260602`
- sha256:
  `a5097d9599b4fa19ba2cc0ddf9b681a2d80a6af439736a00896fdc9cbc9ce3ae`
- build command:
  `CARGO_TARGET_DIR=target/tail-boundary-tile-neon CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --features rayon,neon --target aarch64-unknown-linux-musl --bin video_aruco_component_prefilter`
- new diagnostic args:
  - `--weak-rescue-component-boundary-tile-quads`
  - `--weak-rescue-component-boundary-tile-width N`
  - `--weak-rescue-component-boundary-tile-height N`
  - `--weak-rescue-component-boundary-tile-overlap N`
- validation:
  - `cargo fmt --check -p eidos-benches`: pass.
  - `cargo test -p eidos-benches --bin video_aruco_component_prefilter --features rayon realtime_standard_args_use_universal_3000_core_settings`: pass.
- target output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_boundary_tile_target_20260602_work`

Representative results with skip-full threshold `1`:

| Variant | `1163` | `1305` | `j2` | `j3` | `c8` | `cap001` | `cap010` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| extrema `96x96 o16` | `6.146 ms / 1` | `13.262 ms / 0` | `5.096 ms / 25` | `7.804 ms / 2` | `3.586 ms / 1` | `6.000 ms / 3` | `7.404 ms / 13` |
| extrema `128x128 o24` | `6.036 ms / 1` | `11.853 ms / 0` | `5.063 ms / 30` | `7.052 ms / 2` | `3.690 ms / 3` | `6.189 ms / 4` | `6.368 ms / 14` |
| extrema `160x160 o32` | `5.994 ms / 1` | `11.593 ms / 0` | `5.058 ms / 30` | `6.636 ms / 2` | `3.558 ms / 6` | `5.529 ms / 5` | `6.328 ms / 13` |
| extrema `192x160 o32` | `6.218 ms / 1` | `11.275 ms / 0` | `4.864 ms / 30` | `6.510 ms / 2` | `3.478 ms / 7` | `5.277 ms / 4` | `5.965 ms / 13` |
| hull-DP `128x128 o24` | `12.170 ms / 1` | `12.830 ms / 0` | `7.693 ms / 30` | `17.220 ms / 2` | `6.693 ms / 3` | `13.846 ms / 5` | `13.791 ms / 14` |

Verdict:

- Reject as a detector. Tiled boundary extrema proves that splitting the weak
  ROI can recover the dense `j2` board case cheaply (`30/30` at `4.864-5.063
  ms` in this non-PGO diagnostic build), but it still misses `j3`, `c8`,
  `cap001`, and `cap010`, and it does not solve zero-detection video frame
  `1305`.
- Keep the evidence: the missing classes are not solved by “one real boundary
  quad per tile.” A viable replacement needs either better tile alignment from
  the weak evidence itself or a different corner source that can separate tag
  boundaries inside sparse/blurred components without running the full contour
  trace over the whole ROI.

7. Source provenance and ROI-shape diagnostics for no-trace replacement.

Source comparison:

- tiled boundary source output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_boundary_source_compare_20260602_work`
- full-trace current-source output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_fullsource_current_20260602_work`

Full-trace source rows with current-source diagnostic binary:

| Label | Total | Detections | Source rows |
| --- | ---: | ---: | --- |
| `j2` | `18.388 ms` | `30` | `weak_rescue_trace:30` |
| `j3` | `19.365 ms` | `30` | `roi_only_trace:2; weak_rescue_trace:31` |
| `c8` | `13.221 ms` | `18` | `weak_rescue_trace:18` |
| `cap001` | `16.146 ms` | `30` | `roi_only_trace:3; weak_rescue_trace:30` |
| `cap010` | `14.272 ms` | `29` | `roi_only_trace:13; weak_rescue_trace:29` |

Interpretation:

- The hard detections are genuinely being created by full weak-rescue trace,
  not recovered later by postprocess. Any sub-`5 ms` path must replace that
  source of real quads, not just change filtering.
- Tiled boundary source rows show the failure clearly:
  - `j2`: `component_boundary_tile:30`
  - `j3`: `component_boundary_tile:2; roi_only_trace:2`
  - `c8`: `component_boundary_tile:7`
  - `cap001`: `component_boundary_tile:1; roi_only_trace:3`
  - `cap010`: `roi_only_trace:13` and no tiled-boundary contribution.

ROI-shape sweep:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_merge_shape_target_20260602_work`

Representative results:

| Variant | `1163` | `1305` | `j2` | `j3` | `c8` | `cap001` | `cap010` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| disable weak-rescue merge | `11.669 ms / 1` | `8.354 ms / 0` | `8.386 ms / 30` | `17.889 ms / 30` | `5.286 ms / 17` | `14.517 ms / 31` | `18.238 ms / 30` |
| trim dense | `19.491 ms / 1` | `10.966 ms / 0` | `16.733 ms / 30` | `13.272 ms / 30` | `11.985 ms / 18` | `14.488 ms / 30` | `9.493 ms / 29` |
| trim edge tight | `18.259 ms / 1` | `11.491 ms / 0` | `16.055 ms / 30` | `13.916 ms / 30` | `10.083 ms / 18` | `15.189 ms / 30` | `8.980 ms / 29` |

Interpretation:

- Reducing weak-rescue ROI shape helps some cases (`c8` gets near `5 ms`) but
  does not solve the strict max target. The expensive work is not only caused by
  ROI merging; some useful full-trace cases remain intrinsically expensive under
  the current contour-trace implementation.

8. Multi-phase tiled-boundary diagnostic.

- code artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_tail_boundary_phase_neon_20260602`
- sha256:
  `dffad2163cfe4d3ccb348d08c73c5290e1912997268c69ac157adcddafcad50b`
- build command:
  `CARGO_TARGET_DIR=target/tail-boundary-phase-neon CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --features rayon,neon --target aarch64-unknown-linux-musl --bin video_aruco_component_prefilter`
- new diagnostic arg:
  `--weak-rescue-component-boundary-tile-multi-phase`
- validation:
  - `cargo fmt --check -p eidos-benches`: pass.
  - `cargo test -p eidos-benches --bin video_aruco_component_prefilter --features rayon realtime_standard_args_use_universal_3000_core_settings`: pass.
- target output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_boundary_phase_target_20260602_work`

Representative results:

| Variant | `1163` | `1305` | `j2` | `j3` | `c8` | `cap001` | `cap010` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| extrema `128x128` multi-phase | `8.378 ms / 1` | `11.416 ms / 0` | `6.233 ms / 30` | `11.902 ms / 2` | `5.143 ms / 3` | `9.211 ms / 5` | `10.126 ms / 15` |
| extrema `160x160` multi-phase | `7.253 ms / 1` | `11.251 ms / 0` | `5.458 ms / 30` | `11.644 ms / 3` | `4.084 ms / 6` | `8.324 ms / 6` | `9.277 ms / 15` |
| extrema `192x160` multi-phase | `6.801 ms / 1` | `11.974 ms / 0` | `5.337 ms / 30` | `10.765 ms / 3` | `4.079 ms / 7` | `7.940 ms / 5` | `8.086 ms / 14` |
| extrema `224x192` multi-phase | `6.897 ms / 1` | `11.717 ms / 0` | `7.530 ms / 30` | `9.438 ms / 3` | `3.754 ms / 7` | `8.198 ms / 5` | `7.801 ms / 13` |

Verdict:

- Reject. Multi-phase tiling proves simple grid alignment is not the primary
  missing factor. It adds a few IDs in sparse cases but increases cost and still
  misses most of `j3`, `cap001`, and `cap010`.
- Updated direction: the replacement needs a local corner/quad source that is
  more like the full contour trace but bounded earlier than full ROI tracing.
  The evidence points toward run-level/local-component contour extraction or
  another compact-run native quad finder, not more tile boxes or phase grids.

9. Compact-run CCOMP foreground-crop diagnostic.

- code artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_compact_run_crop_neon_20260602`
- sha256:
  `efbe77de30256b4dfe52f24d03826fac3be01a44d9dd2d3fc704e647d98044aa`
- code change:
  collected compact-run bands, computed foreground bounds clipped to each
  requested ROI, and traced the cropped ROI with the same coordinate offset.
  This was behavior-preserving in intent and did not add filename, manifest, or
  expected-count logic.
- validation:
  - `cargo fmt --check -p eidos-contour -p eidos-benches`: pass after format.
  - `cargo test -p eidos-contour --lib`: pass.
  - `cargo test -p eidos-benches --bin video_aruco_component_prefilter --features rayon realtime_standard_args_use_universal_3000_core_settings`: pass.
- target output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_compact_run_crop_target_20260602_work`
- full gate:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/compact_run_crop_fullgate_20260602_work`

Targeted results:

| Case | Time / detections |
| --- | ---: |
| `1163` | `19.150 ms / 1` |
| `1305` | `11.470 ms / 0` |
| `1774` | `12.338 ms / 1` |
| `j2` | `21.244 ms / 30` |
| `j3` | `15.119 ms / 30` |
| `c8` | `10.223 ms / 18` |
| `cap001` | `14.939 ms / 30` |
| `cap010` | `8.896 ms / 29` |

Full gate:

- robot: `3017` detections, `1.411 / 1.104 / 2.245 / 17.990 ms`
- stills: quality `50 OK / 8 LOW / 4 HIGH / 6 DUP`,
  `6.014 / 5.356 / 13.888 / 15.539 ms`
- combined: `1.559 / 1.116 / 2.779 / 17.990 ms`
- worst video: `1163 17.990 ms`, `1162 13.951 ms`, `1161 13.466 ms`
- worst stills: `j2 15.539 ms`, `c9 14.386 ms`, `j3 14.167 ms`,
  `c4 13.888 ms`, `cap001 13.795 ms`

Verdict:

- Reject. Counts were preserved on the targeted hard cases, but the max tail
  stayed in the same `~18 ms` class and still P50 stayed over `5 ms`.
- The evidence says foreground bounds are often too close to the requested
  weak ROI, so the added bound pass costs more than it saves.

10. Compact-run CCOMP row-interval scan diagnostic.

- code artifact:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_rowruns_neon_20260602`
- sha256:
  `b28213d5be0422bfd4391b9ced77970e5f5326ff3a8664597bc6bb317ce646b6`
- code change:
  while materializing compact-run rows into the Suzuki-Abe u8 label plane,
  record clipped foreground intervals per row and iterate those intervals
  during mixed-row CCOMP scanning instead of searching across zero spans. The
  normal mask CCOMP path keeps the original scanner.
- validation:
  - `cargo fmt -p eidos-contour -p eidos-benches`: pass.
  - `cargo test -p eidos-contour --lib`: pass after making interval scanning
    conditional on compact-run input.
  - `cargo test -p eidos-benches --bin video_aruco_component_prefilter --features rayon realtime_standard_args_use_universal_3000_core_settings`: pass.
- target output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_rowruns_target_20260602_work`
- full gate:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/rowruns_fullgate_20260602_work`

Targeted results:

| Case | Time / detections |
| --- | ---: |
| `1163` | `19.106 ms / 1` |
| `1305` | `11.887 ms / 0` |
| `1774` | `12.236 ms / 1` |
| `j2` | `17.572 ms / 30` |
| `j3` | `20.803 ms / 30` |
| `c8` | `10.724 ms / 18` |
| `cap001` | `13.944 ms / 30` |
| `cap010` | `10.779 ms / 29` |

Full gate:

- robot: `3017` detections, `1.432 / 1.098 / 2.405 / 17.150 ms`
- stills: quality `50 OK / 8 LOW / 4 HIGH / 6 DUP`,
  `5.963 / 5.201 / 13.129 / 17.257 ms`
- combined: `1.578 / 1.109 / 3.434 / 17.257 ms`
- worst video: `1163 17.150 ms`, `1162 15.356 ms`, `1160 13.618 ms`
- worst stills: `j3 17.257 ms`, `j2 16.247 ms`, `cap001 14.312 ms`,
  `j4 13.129 ms`, `c3 12.548 ms`

Verdict:

- Reject. It preserves the detection-count shape but does not reach the
  `<5 ms` max objective; `j3` and the video tail remain high.
- This shows zero-span scanning inside mixed rows is not the dominant cost.
  The remaining tail is more likely in border following and/or DP/filter work
  on the contours that full weak trace actually needs.

11. Accepted-artifact DP epsilon sweep.

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- sha256:
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- profile/args:
  `--profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --require-production-comparable --total-only`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_dp_sweep_accepted_20260602_work`

Targeted results:

| Variant | `1163` | `1305` | `1774` | `j2` | `j3` | `c8` | `cap001` | `cap010` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `--quad-dp-fraction-x1000 30` | `20.375 / 1` | `9.511 / 0` | `12.694 / 1` | `16.381 / 30` | `13.576 / 30` | `11.689 / 18` | `13.314 / 30` | `8.485 / 29` |
| `--quad-dp-fraction-x1000 80` | `22.232 / 1` | `9.116 / 0` | `13.414 / 1` | `16.175 / 30` | `13.269 / 28` | `11.669 / 15` | `13.191 / 21` | `9.226 / 29` |
| `--quad-dp-fraction-x1000 100` | `22.741 / 1` | `10.945 / 0` | `15.030 / 1` | `15.085 / 30` | `13.275 / 12` | `10.739 / 13` | `19.355 / 0` | `8.484 / 29` |
| `--quad-dp-fraction-x1000 150` | `19.673 / 1` | `11.024 / 0` | `2.337 / 0` | `15.996 / 30` | `20.112 / 2` | `16.567 / 0` | `19.554 / 0` | `8.533 / 28` |

Verdict:

- Reject. Lower epsilon does not reduce the tail, and higher epsilon deletes
  real hard detections (`j3`, `c8`, `cap001`, `cap010`) before it reaches the
  timing target.
- This makes broad DP simplification a bad production lever. The next
  diagnostic should inspect contour-origin point/count distribution to decide
  whether a source-local contour candidate rule can remove work before DP
  without deleting real hard detections.

12. Tail max reduction sweep on accepted artifact.

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- sha256:
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- base profile/args:
  `--profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --require-production-comparable --total-only`
- outputs:
  - contour-origin summary:
    `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_trace_contour_origin_diag_20260602_work`
  - deep single-case timing:
    `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_deep_single_20260602_work`
  - active tile split sweep:
    `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_large_roi_split_sweep_20260602_work`
  - component candidate sweep:
    `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_component_candidate_sweep_20260602_work`
  - projected trace sweep:
    `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_project_trace_sweep_20260602_work`
  - contour backend sweep:
    `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_contour_backend_sweep_20260602_work`
  - split threshold sweep:
    `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_split_threshold_sweep_20260602_work`

Deep timing on accepted path:

| Case | Weak rescue | Mask | Proposal | Trace | Added | Trace ROIs | Trace area |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `j2` | `17.20 ms` | `2.74 ms` | `0.855 ms` | `12.95 ms` | `30` | `1` | `906240` |
| `j3` | `12.99 ms` | `3.30 ms` | `0.468 ms` | `8.09 ms` | `31` | `2` | `1351680` |
| `c8` | `9.69 ms` | `1.71 ms` | `0.323 ms` | `6.84 ms` | `18` | `1` | `921600` |
| `cap001` | `12.27 ms` | `1.89 ms` | `0.301 ms` | `8.88 ms` | `31` | `1` | `921600` |
| `cap010` | `7.53 ms` | `1.60 ms` | `0.482 ms` | `3.47 ms` | `16` | `1` | `662400` |
| `1163` | `18.21 ms` | `2.37 ms` | `0.807 ms` | `13.72 ms` | `1` | `1` | `966400` |
| `1305` | `10.22 ms` | `2.65 ms` | `1.10 ms` | `5.93 ms` | `0` | `11` | `170161` |
| `1774` | `12.30 ms` | `3.11 ms` | `0.836 ms` | `7.29 ms` | `2` | `8` | `506522` |

Interpretation:

- The tail is dominated by full weak-rescue trace over large dim ROIs. The
  mask and proposal stages alone are already 2-4 ms on several failures, so a
  sub-5 ms max cannot come from small DP/filter tweaks.
- The accepted hard detections are real trace recoveries, not postprocess
  artifacts. A production fix has to replace or materially change the full
  weak-rescue candidate source.

Targeted experiment results:

| Experiment | Best useful result | Reject reason |
| --- | --- | --- |
| Active tile split | `split192p32`: `c8 8.811/18`, `cap010 8.809/29`, `1305 7.999/0` | Still leaves 8-17 ms tails; some cases slower. |
| Direct component project | `j2 5.218/26`, `1163 5.553/1` | Misses `j3`, `cap001`, `cap010`; still slow on `1305`. |
| Direct component perimeter | `j2 6.225/30`, `c8 3.822/15`, `cap010 5.819/28` | Partial signal only; misses `j3`, `cap001`, and some `c8/cap010`. |
| Direct component grid/lattice | Some partial recoveries (`j2`, `cap010`) | Too many missed hard still detections and not sub-5. |
| Component projected trace | `projtrace20` recovers `j3 30`, but `22.379 ms` | More expensive than accepted full trace on multiple cases. |
| Contour backend swap | `suzuki-external` keeps counts on target hard stills | Does not cap tail; other backends lose detections and are slower. |
| Lower split threshold | `min800_o128`: `cap001 10.610/30`, `1163 13.621/1` | Helps some cases but still leaves 10-15 ms tails. |

Verdict:

- Reject all tested tail levers. None are viable for the `<5 ms` max objective.
- Existing knobs cannot get there while preserving hard detections. The next
  production-track work should be a new primary weak-evidence candidate source
  that avoids full-frame contour trace, using the component/perimeter signal as
  partial evidence but not relying on board geometry or filename/frame
  conditions.

13. Real-corner seed and giant-component decomposition probes.

Buildability check:

- command:
  `CARGO_TARGET_DIR=target/current-check cargo check -p eidos-benches --bin video_aruco_component_prefilter --features rayon,neon`
- result: pass, with warnings in experimental branches.

Current-source artifact:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_tail_neon_20260602`
- sha256:
  `dffad2163cfe4d3ccb348d08c73c5290e1912997268c69ac157adcddafcad50b`
- build command:
  `CARGO_TARGET_DIR=target/current-tail-neon CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --features rayon,neon --target aarch64-unknown-linux-musl --bin video_aruco_component_prefilter`

Accepted-artifact component seed with predecode edge refinement:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- sha256:
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_component_refine_seed_sweep_20260602_work`

| Variant | `j2` | `j3` | `c8` | `cap001` | `cap010` | `1163` | `1305` | `1774` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `perim_refine` | `6.744/30` | `6.252/2` | `4.136/15` | `6.253/10` | `7.295/29` | `6.079/1` | `12.005/0` | `6.770/1` |
| `project_refine` | `5.189/26` | `5.960/3` | `13.482/18` | `5.263/3` | `7.559/16` | `5.623/1` | `11.727/0` | `5.932/1` |
| `lattice_refine` | `7.185/32` | `7.015/3` | `4.074/13` | `5.795/4` | `8.017/29` | `6.806/1` | `12.917/0` | `6.767/1` |

Verdict:

- Reject. Edge refinement does not turn component/perimeter seeds into a
  replacement for full trace. The best count shape still loses most of `j3`,
  `cap001`, and part of `c8`.

Current-source boundary seed sweep:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/current_tail_boundary_refine_sweep_20260602_work`

| Variant | `j2` | `j3` | `c8` | `cap001` | `cap010` | `1163` | `1305` | `1774` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `boundary_ext` | `5.085/30` | `6.269/2` | `3.384/7` | `5.461/4` | `6.111/14` | `5.824/1` | `12.841/0` | `5.955/1` |
| `boundary_line` | `25.389/30` | `22.056/2` | `19.310/18` | `17.392/3` | `17.224/15` | `15.654/1` | `16.203/0` | `11.972/1` |
| `boundary_hull` | `8.911/30` | `13.943/2` | `6.461/7` | `11.432/3` | `11.949/14` | `10.521/1` | `13.716/0` | `8.948/1` |
| `boundary_tile` | `8.333/30` | `28.547/4` | `5.821/7` | `19.864/3` | `15.900/14` | `13.551/1` | `13.779/0` | `8.837/1` |

Verdict:

- Reject. Boundary extrema is the only speed-shaped branch, but it misses too
  many real hard detections. Line-fit/hull/tile are slower than the objective.

Current-source luma ROI sweep:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/current_tail_luma_roi_sweep_20260602_work`

| Variant | `j2` | `j3` | `c8` | `cap001` | `cap010` | `1163` | `1305` | `1774` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `luma_hp_s4` | `47.911/29` | `10.012/21` | `30.929/9` | `12.269/21` | `26.396/30` | `51.054/1` | `50.962/0` | `55.475/1` |
| `luma_hp_s8` | `51.066/29` | `9.504/21` | `31.099/9` | `15.281/21` | `26.048/30` | `56.287/1` | `57.673/0` | `58.333/1` |
| `luma_contrast` | `47.612/29` | `9.999/21` | `36.141/10` | `12.433/21` | `26.290/30` | `48.848/1` | `55.131/0` | `53.119/1` |
| `luma_replace` | `46.705/29` | `9.981/20` | `27.687/9` | `12.036/20` | `25.614/30` | `46.719/1` | `51.984/0` | `52.491/1` |

Verdict:

- Reject. Luma tile ROIs are far too expensive in this form and still miss
  counts. They expand ROI work rather than bounding the tail.

Four-worker full-trace scheduling sweep:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_workers4_split_sweep_20260602_work`

| Variant | `j2` | `j3` | `c8` | `cap001` | `cap010` | `1163` | `1305` | `1774` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `w4_base` | `15.101/30` | `17.483/30` | `9.960/18` | `13.641/30` | `8.743/29` | `19.210/1` | `12.099/0` | `9.766/1` |
| `w4_min600` | `16.593/30` | `19.112/30` | `10.503/18` | `11.387/30` | `8.274/29` | `14.751/1` | `12.812/0` | `9.433/1` |
| `w4_grid384` | `16.227/30` | `13.786/30` | `11.781/16` | `17.029/29` | `7.694/29` | `19.029/1` | `11.319/0` | `10.810/1` |
| `w4_grid320` | `16.366/30` | `21.771/29` | `16.366/14` | `16.519/30` | `9.518/29` | `23.118/1` | `11.350/0` | `12.617/1` |

Verdict:

- Reject. The full-trace tail is not solved by four workers or grid split
  scheduling. Some cases get worse and several lose counts.

Weak component area-cap sweep:

- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_component_area_cap_sweep_20260602_work`

| Variant | `j2` | `j3` | `c8` | `cap001` | `cap010` | `1163` | `1305` | `1774` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `cap90` | `15.616/30` | `7.473/9` | `11.150/18` | `7.160/13` | `8.639/29` | `19.952/1` | `11.563/0` | `11.962/1` |
| `cap75` | `17.468/30` | `6.977/9` | `12.011/18` | `7.002/13` | `9.364/29` | `18.273/1` | `13.758/0` | `12.300/1` |
| `cap50` | `16.521/30` | `11.044/9` | `10.686/18` | `7.700/13` | `8.783/29` | `20.004/1` | `11.289/0` | `13.260/1` |
| `cap35` | `16.130/30` | `7.164/9` | `10.426/18` | `7.349/13` | `8.675/29` | `19.617/1` | `11.940/0` | `12.012/1` |
| `cap20` | `19.953/30` | `7.028/9` | `12.247/18` | `7.231/13` | `10.432/29` | `9.974/1` | `12.392/0` | `12.388/1` |

Miss debug for `boundary_ext`:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/current_tail_boundary_miss_debug_20260602_work`
- `j3`: weak rescue produced a giant `0:0:1280:960` component plus smaller tag
  components. Boundary extrema decoded only ids `26,27`; dropping the giant
  component later loses the full-board recoveries.
- `cap001`: weak rescue produced a giant `0:0:1280:720` component plus smaller
  tag components. Boundary extrema decoded only ids `16,17,21,23`; area caps
  recover only `13` detections.
- `c8`: many plausible per-tag components exist, but boundary extrema decoded
  only `7` ids, so this class is not just the giant-component problem.

Updated conclusion:

- The frame-like weak component cannot simply be dropped; it contains real tag
  evidence for `j3` and `cap001`.
- The next implementation target should decompose large weak components into
  internal tag-scale boundary candidates before trace/decode. The replacement
  cannot be a min-rect or box fallback: it needs real local boundary/corner
  extraction inside the giant component, with bounded per-component work.

14. Sub-5 ms tail probes on accepted artifact.

- date: `2026-06-02`
- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- sha256:
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- required command base:
  `--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --require-production-comparable --total-only`
- outputs:
  - split/trim probe:
    `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_sub5_probe_accepted_20260602_work`
  - hole pretrace probe:
    `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_hole_pretrace_probe_20260602_work`
  - hole parameter sweep:
    `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_hole_param_sweep_20260602_work`
  - combined pretrace probe:
    `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_combined_pretrace_probe_20260602_work`

Important measurement note:

- The total-only CSV flag is `--csv`, not `--timings-csv`.
- The dictionary must be explicitly `--dictionary apriltag16h5` for these stills.
  Omitting it reports zero useful detections because this executable defaults to
  another dictionary.

Split/trim controls preserve counts but do not solve tail:

| Variant | `j2` | `j3` | `c8` | `cap001` | `cap010` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `base` | `15.267/30` | `14.408/30` | `9.814/18` | `14.360/30` | `8.378/29` |
| `grid320` | `16.235/30` | `24.830/31` | `9.933/18` | `14.939/30` | `8.326/29` |
| `grid384` | `15.708/30` | `21.073/30` | `11.162/18` | `13.279/30` | `9.093/29` |
| `grid512` | `16.385/30` | `18.889/31` | `13.253/18` | `13.007/30` | `8.981/29` |
| `grid384o64` | `15.046/30` | `23.937/30` | `10.172/18` | `13.210/30` | `8.995/29` |
| `trim_dense` | `15.083/30` | `15.823/30` | `9.885/18` | `15.651/30` | `8.648/29` |
| `trim_edge` | `17.222/30` | `13.224/30` | `10.365/18` | `13.202/30` | `9.137/29` |

Hole candidate observations:

| Variant | `j2` | `j3` | `c8` | `cap001` | `cap010` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `hole_direct_1` | `6.075/5` | `6.760/2` | `3.771/0` | `14.164/30` | `9.684/29` |
| `hole_cluster_1` | `7.238/22` | `16.294/30` | `10.865/18` | `16.261/30` | `5.188/15` |
| best hole threshold seen | `7.091/18` to `7.298/24` | still full-trace for full count | still full-trace | still full-trace | `5.160/15` to `5.392/15` |

Combined pretrace observations:

| Variant | `j2` | `j3` | `c8` | `cap001` | `cap010` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `boundary_ext_skip1` | `5.325/30` | `6.073/2` | `3.374/7` | `4.818/4` | `5.763/13` |
| `boundary_ext_skip10` | `5.107/30` | `14.595/30` | `10.411/18` | `18.283/30` | `5.050/13` |
| `hole_boundary_skip1` | `5.282/30` | `6.539/2` | `3.358/7` | `4.703/4` | `5.143/13` |
| `pretrace_all_skip1` | `19.556/31` | `15.229/30` | `12.202/18` | `14.440/30` | `11.512/29` |

Verdict:

- Reject all tested knobs as production settings. None reaches `<5 ms max` while
  preserving the hard-still detections.
- The only sub-5-ish primitive with real decode is boundary extrema over weak
  components. It is useful but incomplete: it can get `j2` to 30 detections near
  `5.1-5.3 ms`, but it misses most of `j3`, `c8`, `cap001`, and `cap010`.
- The viable next implementation target remains a bounded decomposer for large
  weak components. It should create real local boundary/corner candidates inside
  giant weak components before any full trace is allowed.

15. Density-gated large-component tile decomposer diagnostic.

- date: `2026-06-02`
- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_density_tile_diag_20260602`
- sha256:
  `d93a92cc297ed0346c4978e90c621ed92cc387a3f093a6e0f719c9248d5262c6`
- build command:
  `CARGO_TARGET_DIR=target/density-tile-neon CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --features rayon,neon --target aarch64-unknown-linux-musl --bin video_aruco_component_prefilter`
- required command base:
  `--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --require-production-comparable --total-only --weak-rescue-component-boundary-quads --weak-rescue-component-boundary-extrema --weak-rescue-component-boundary-density-tile-quads`
- outputs:
  - low-threshold skip sweep:
    `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_density_tile_probe_20260602_work`
  - high-count skip sweep:
    `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_density_tile_highcount_probe_20260602_work`

Implementation shape:

- diagnostic-only flags were added to the detector binary;
- compact weak runs are scanned inside weak-rescue ROIs;
- fixed-size tiles are scored by weak-run pixel density;
- selected tiles feed existing run-boundary extrema quad extraction and normal
  decode;
- no tile box is reported as a final detection.

Low-threshold skip sweep:

| Variant | `j2` | `j3` | `c8` | `cap001` | `cap010` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `t160d5_500_n16` | `18.892/30` | `6.688/2` | `14.301/18` | `5.951/3` | `7.671/13` |
| `t160d20_500_n16` | `19.744/30` | `6.256/2` | `13.546/18` | `5.632/3` | `7.561/13` |
| `t192d5_500_n16` | `21.656/30` | `6.160/2` | `14.162/18` | `5.565/3` | `8.050/13` |
| `t224d5_500_n12` | `18.972/30` | `8.842/2` | `13.655/18` | `9.507/3` | `7.573/13` |
| `t256d5_500_n12` | `20.377/30` | `5.934/2` | `13.624/18` | `5.703/3` | `7.674/13` |
| `t192d20_250_n12` | `20.255/30` | `17.011/30` | `12.749/18` | `5.376/3` | `7.906/13` |

High-count sweep with `--weak-rescue-component-boundary-skip-full-min-detections 30`:

| Variant | `j2` | `j3` | `c8` | `cap001` | `cap010` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `t128n64` | `8.243/30` | `18.658/30` | `14.016/18` | `19.087/30` | `15.807/29` |
| `t160n64` | `8.396/30` | `19.754/30` | `14.085/18` | `19.057/30` | `17.630/29` |
| `t192n64` | `8.392/30` | `21.086/30` | `14.379/18` | `18.211/30` | `15.953/29` |
| `t128n128` | `8.426/30` | `18.766/30` | `13.975/18` | `19.339/30` | `20.128/29` |

Verdict:

- Reject. Density-gated tile decomposition does not meet the `<5 ms max` target.
- Low skip thresholds are invalid because they let partial detections skip full
  trace (`j3`, `cap001`, `cap010`).
- High skip thresholds prove the branch can recover `j2` without full trace, but
  the best measured `j2` time is still about `8.2 ms`, and the other hard cases
  fall back to full trace with added overhead.
- The next candidate source must not rank tiles by raw weak-run density alone.
  It needs a cheaper, more selective local shape score before decode, or a way
  to derive per-tag candidate centers from the existing run/hole evidence so it
  does not decode dozens of poor local windows.

16. Shape-scored density-tile diagnostic.

- date: `2026-06-02`
- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_density_shape_diag_20260602`
- sha256:
  `90189d8d2739a794769918f9ebb688f2f1b5e9e86c92f77013f66a40f2ea6d20`
- build command:
  `CARGO_TARGET_DIR=target/density-shape-neon CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --features rayon,neon --target aarch64-unknown-linux-musl --bin video_aruco_component_prefilter`
- output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_density_shape_probe_20260602_work`
- command base:
  `--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --require-production-comparable --total-only --weak-rescue-component-boundary-quads --weak-rescue-component-boundary-extrema --weak-rescue-component-boundary-density-tile-quads --weak-rescue-component-boundary-density-shape-score`

Implementation shape:

- diagnostic-only flags were added to score density tiles by local boundary
  geometry before decode;
- the shape gate computes a boundary-extrema quad per candidate tile and filters
  by bbox fill, side ratio, diagonal ratio, and angle error;
- selected candidates still feed normal boundary quad extraction and decode;
- no filename, board, or resolution-specific condition is used.

Run result:

- The first tested case was:
  `strict128n24 j2`, using `128x128` tiles, `32` overlap, `24` max tiles,
  min fill `650/1000`, side/diag ratio max `150/100`, angle error max `25 deg`.
- That single `j2` process was still running long after the previous complete
  density-only sweep had finished.
- The process was terminated manually; no timing CSV row was produced.

Verdict:

- Reject. Rescanning weak-run boundary geometry per tile is pathological for the
  tail target before it even reaches decode.
- This disproves the naive "shape score every candidate tile" implementation.
- The next path must compute local shape evidence in one streaming pass, or
  reuse already available run/hole components. Per-tile boundary rescans are not
  a viable production direction.

17. Weak-rescue sparse-run ROI proposal diagnostic.

- date: `2026-06-02`
- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_diag3_20260602`
- sha256:
  `9b6f4c9cd921c47faa3a96382337d7dc08ee93dc8fce8b543af09b80257ff92b`
- build command:
  `CARGO_TARGET_DIR=target/weak-sparse3-neon CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --features rayon,neon --target aarch64-unknown-linux-musl --bin video_aruco_component_prefilter`
- output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_diag3_probe_20260602_work`
- command base:
  `--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --require-production-comparable --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-component-boundary-quads --weak-rescue-component-boundary-extrema`

Implementation shape:

- diagnostic-only flag `--weak-rescue-sparse-run-roi-proposal` was added;
- weak-rescue compact high-pass runs are fed through the sparse-run ROI proposal
  path instead of the full weak-rescue CCL proposal;
- the sparse proposal uses a separate low-fill component gate because the
  normal weak-rescue component extent/fill gate erased the useful `j2` sparse
  components;
- selected sparse components still feed existing real quad extraction and
  decode; component boxes are not final detections.

Earlier invalid/provisional probes:

- `video_aruco_component_prefilter_weak_sparse_diag_20260602`, sha256
  `50ff69911584ac29ec465b7b9484a265b28e04ff46f609e93b90b1905bead8ab`,
  changed the global sparse ROI path and therefore was not an isolated
  weak-rescue diagnostic.
- `video_aruco_component_prefilter_weak_sparse_diag2_20260602`, sha256
  `c926ca6a553b79727b4fb8e72a352684e8e2cf5a8193ff5e38563eb0c39ff597`,
  isolated the weak-rescue sparse flag but still used the normal
  weak-rescue component gate; `j2` sparse components were present but filtered
  before ROI generation.

Hard-tail still sweep:

| Variant | `j2` | `j3` | `c8` | `cap001` | `cap010` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `weak_sparse_cx2` | `18.839/30` | `16.252/30` | `11.794/18` | `15.819/30` | `5.350/13` |
| `weak_sparse_min4` | `19.856/30` | `16.601/30` | `12.662/18` | `16.522/30` | `5.591/13` |
| `weak_sparse_skip1` | `18.589/30` | `6.963/2` | `11.760/18` | `5.868/3` | `5.361/13` |
| `weak_sparse_skip10` | `18.800/30` | `15.575/30` | `13.032/18` | `14.837/30` | `5.711/13` |
| `weak_sparse_skip30` | `17.928/30` | `16.370/30` | `12.897/18` | `15.108/30` | `9.989/29` |

Verdict:

- Reject. The low-fill sparse gate recovers `j2`, but the cost is the same
  unacceptable full-trace tail: `j2` remains about `18-20 ms` and `c8` worsens
  to about `12-13 ms`.
- Low skip thresholds are invalid for the same reason as earlier probes:
  partial detections let the branch skip full work and lose real detections
  (`j3`, `cap001`, `cap010`).
- The useful finding is stage-local: weak sparse run components exist for the
  hard dim/blur case, but directly converting them to rescue ROIs creates too
  much downstream quad/decode work.
- The next candidate should not broaden weak-rescue ROI coverage. It must either
  reduce the cost of tracing each weak sparse component or derive fewer
  component-local quad candidates before invoking the expensive rescue trace.

17a. Weak sparse deep-stage diagnostic.

- date: `2026-06-02`
- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_diag3_20260602`
- sha256:
  `9b6f4c9cd921c47faa3a96382337d7dc08ee93dc8fce8b543af09b80257ff92b`
- output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_diag3_deep_20260602_work`
- command base:
  `--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --total-deep-stage-timing --weak-rescue-sparse-run-roi-proposal --weak-rescue-component-boundary-quads --weak-rescue-component-boundary-extrema --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --weak-rescue-component-boundary-skip-full-min-detections 10`
- note:
  `--require-production-comparable` was intentionally omitted because
  `--total-deep-stage-timing` is a diagnostic mode.

Deep-stage results:

| Case | Total | Detections | Weak rescue | Mask | Proposal | Trace/boundary | Final rescue ROIs | Quads |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `j2` | `19.750 ms` | `30` | `18.81 ms` | `2.50 ms` | `2.64 ms` | `12.80 ms` | `1` | `35` |
| `c8` | `11.730 ms` | `18` | `10.89 ms` | `1.57 ms` | `1.50 ms` | `7.04 ms` | `1` | `22` |
| `j3` | `15.927 ms` | `30` | `14.26 ms` | `2.88 ms` | `1.68 ms` | `8.21 ms` | `2` | `38` |

Evidence:

- `j2` and `c8` each produced about `31` weak sparse premerge component ROIs,
  but `merge_component_rois` collapsed them to one final rescue ROI.
- `j3` produced fewer premerge sparse ROIs, including a full-frame component,
  and collapsed to two final rescue ROIs.
- The reported `trace` time includes the component-boundary/extrema path. For
  `j2`, `weak_rescue_trace_rois=0` while trace/boundary time is still
  `12.80 ms`, so trace ROI area alone is not a valid explanation of the tail.

Verdict:

- Reject as a production direction. Sparse components are real evidence, but
  converting them into ordinary weak-rescue ROIs lets ROI merging recreate the
  large expensive work item the sparse proposal was meant to avoid.
- The next diagnostic should preserve sparse component locality through quad
  generation, or generate component-local quads directly from the sparse
  components before the merged-ROI boundary/trace path.

18. Weak sparse component-candidate diagnostic.

- date: `2026-06-02`
- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_component_diag_20260602`
- sha256:
  `782b018e573cb581e4cf57e728bc1ff0aa44926f4c5ac8fb7c4e274910647192`
- build command:
  `CARGO_TARGET_DIR=target/weak-sparse-component-neon CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --features rayon,neon --target aarch64-unknown-linux-musl --bin video_aruco_component_prefilter`
- local check:
  `CARGO_TARGET_DIR=target/current-check cargo check -p eidos-benches --bin video_aruco_component_prefilter --features rayon,neon`
- output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_component_diag_20260602_work`
- command base:
  `--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-candidate-quads --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --weak-rescue-pretrace-candidate-skip-full-min-detections 10`
- note:
  `--require-production-comparable` was intentionally omitted because this is a
  diagnostic-only sparse component candidate path.

Implementation shape:

- diagnostic-only flag `--weak-rescue-sparse-run-component-candidate-quads` was
  added;
- when enabled with `--weak-rescue-sparse-run-roi-proposal`, sparse-run
  components are fed to existing component candidate quad generators before the
  fallback trace path;
- sparse components use the low-fill sparse component gate from section 17, not
  the normal weak-rescue ROI gate that erased `j2` components;
- generated candidates still go through normal quad decode; component boxes are
  not counted as detections.

Hard-tail still sweep:

| Variant | Extra flags | `j2` | `j3` | `c8` | `cap001` | `cap010` |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `sparse_project` | `--weak-rescue-component-project-quads --weak-rescue-component-project-x100 150` | `18.396/30` | `16.419/30` | `12.844/18` | `14.557/30` | `9.322/29` |
| `sparse_project_multi` | `--weak-rescue-component-project-quads --weak-rescue-component-project-multi` | `19.571/30` | `16.059/30` | `12.023/18` | `16.693/30` | `8.973/29` |
| `sparse_perimeter` | `--weak-rescue-component-perimeter-quads` | `21.319/30` | `16.433/30` | `10.922/18` | `15.732/31` | `9.055/29` |
| `sparse_perimeter_multi` | `--weak-rescue-component-perimeter-quads --weak-rescue-component-perimeter-multi` | `21.173/31` | `16.883/30` | `13.610/18` | `16.952/31` | `8.903/29` |
| `sparse_project_perimeter_multi` | project multi + perimeter multi | `22.546/31` | `21.329/30` | `16.394/18` | `17.101/31` | `9.233/29` |

Source attribution probe:

- output:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_component_diag_20260602_work/source_probe`
- case:
  `j2`, `sparse_project`
- result:
  `weak_rescue_trace 30`; no decoded detection was attributed to
  `pretrace_sparse_component_candidate`.

Verdict:

- Reject. Sparse components are present, but direct project/perimeter component
  candidates do not decode real tags before fallback trace.
- The high counts in the table are still trace recoveries, not successful sparse
  component candidates. Several variants also introduce duplicate/high counts.
- This narrows the failure class: sparse-run components are usable evidence for
  localization, but bbox/project/perimeter quads are not accurate enough corner
  seeds. The next candidate needs a component-local boundary/corner extractor
  over sparse run evidence, not a box-derived quad.

19. Streaming sparse-component extrema diagnostic.

- date: `2026-06-02`
- binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_extrema_diag_20260602`
- sha256:
  `6a7f129cef5d113673acc1361f5d2f33043a23e32b200e95feece9a4865369b5`
- build command:
  `CARGO_TARGET_DIR=target/weak-sparse-extrema-neon CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --features rayon,neon --target aarch64-unknown-linux-musl --bin video_aruco_component_prefilter`
- local check:
  `CARGO_TARGET_DIR=target/current-check cargo check -p eidos-benches --bin video_aruco_component_prefilter --features rayon,neon`
- output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_extrema_diag_20260602_work`
- command base:
  `--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-extrema-quads --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --weak-rescue-pretrace-candidate-skip-full-min-detections 30`
- note:
  `--require-production-comparable` was intentionally omitted because this is a
  diagnostic-only sparse component extrema path.

Implementation shape:

- diagnostic-only flag `--weak-rescue-sparse-run-component-extrema-quads` was
  added;
- sparse-run component construction now tracks four run-endpoint extrema per
  component (`min x+y`, `max x+y`, `min x-y`, `max x-y`) while runs are streamed
  and unioned;
- those extrema become real decode quads before fallback trace;
- no ROI rescan is required for the extrema quads, and boxes are not counted as
  detections.

Hard-tail still sweep:

| Variant | `j2` | `j3` | `c8` | `cap001` | `cap010` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `sparse_extrema_skip10` | `6.203/30` | `18.719/30` | `4.018/16` | `15.529/30` | `10.092/29` |
| `sparse_extrema_skip30` | `5.997/30` | `16.790/30` | `12.421/17` | `15.270/30` | `9.509/29` |
| `sparse_extrema_skip31` | `22.783/30` | `16.997/30` | `12.411/17` | `15.775/30` | `8.980/29` |

Source attribution:

- `j2`, `skip10`: `pretrace_sparse_component_extrema 30`;
- `c8`, `skip10`: `pretrace_sparse_component_extrema 17`.

Sparse row-sampling sweep (`skip30`):

| Variant | `j2` | `j3` | `c8` | `cap001` | `cap010` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `sample2` | `4.974/30` | `17.703/31` | `11.408/19` | `15.865/30` | `8.707/29` |
| `sample3` | `4.812/30` | `15.143/30` | `12.123/18` | `14.752/30` | `9.347/29` |
| `sample4` | `4.482/30` | `18.249/30` | `11.204/18` | `15.526/31` | `8.811/29` |

Deep timing, `j2 sample4 skip30`:

- total: `4.51 ms`
- weak rescue: `3.63 ms`
- weak rescue mask: `2.61 ms`
- weak rescue proposal: `776.83 us`
- weak rescue trace: `0 ns`
- weak rescue decode: `75.37 us`
- weak rescue post: `45.44 us`
- weak rescue quads/detections: `48 / 30`

Verdict:

- Reject as a production detector. It solves one important hard class (`j2`) at
  sub-5 ms with real decoded quads and no fallback trace, but it still misses or
  duplicates other hard stills and leaves `j3`, `c8`, `cap001`, and `cap010`
  above budget.
- Keep as strong evidence. Streaming sparse extrema is the first diagnostic in
  this series that replaces full trace for `j2` instead of merely finding the
  same large ROI.
- The next production-track candidate should use sparse extrema as a pretrace
  rescue source without replacing the accepted weak-rescue ROI proposal for
  cases where extrema is incomplete, and should add duplicate control plus a
  second local corner source for `c8/cap010` rather than broadening ROIs.

20. Sparse-extrema pretrace-only and frame-clamp diagnostic.

- date: `2026-06-02`
- pre-clamp binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_pretrace_only_diag_20260602`
- pre-clamp sha256:
  `f4c392a62547e31da3b496c1c55e967c1ebcff7ff2043a07a07e87beb2c7d91c`
- clamped binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_pretrace_clamp_diag_20260602`
- clamped sha256:
  `22b99ae3b7c8d04d50e89188bc1de3e748fa1c3b2619062eb3730ea3e31bd02b`
- build command:
  `CARGO_TARGET_DIR=target/weak-sparse-pretrace-only-neon CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --features rayon,neon --target aarch64-unknown-linux-musl --bin video_aruco_component_prefilter`
- local check:
  `CARGO_TARGET_DIR=target/current-check cargo check -p eidos-benches --bin video_aruco_component_prefilter --features rayon,neon`
- output directories:
  - pre-clamp source-enabled:
    `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_pretrace_only_diag_20260602_work`
  - pre-clamp no-source timing:
    `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_pretrace_only_diag_20260602_work_nosource`
  - clamped timing/source:
    `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_pretrace_clamp_diag_20260602_work`
- command base:
  `--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-extrema-quads --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4`
- note:
  `--require-production-comparable` was intentionally omitted because this is a
  diagnostic-only sparse-extrema path.

Implementation shape:

- diagnostic-only flag `--weak-rescue-sparse-run-component-pretrace-only` was
  added;
- when enabled, sparse component candidate/extrema quads are allowed in the
  pretrace skip stage but suppressed in the final full weak-rescue decode stage;
- sparse extrema quads are clamped to valid frame coordinates before decode.
  This fixed an edge-clipped `c8` detection where the raw extrema quad had a
  corner at `x=1280` on a `1280`-wide frame.

Pre-clamp no-source timing (`sample4`, pretrace-only):

| Variant | `j2` | `j3` | `c8` | `cap001` | `cap010` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `skip17` | `4.544/30` | `21.073/30` | `3.097/17` | `16.924/30` | `9.003/29` |
| `skip18` | `5.275/30` | `18.630/30` | `11.842/18` | `17.455/30` | `9.080/29` |
| `skip30` | `4.676/30` | `20.509/30` | `12.099/18` | `18.040/30` | `8.896/29` |

Clamped no-source timing (`sample4`, pretrace-only):

| Variant | `j2` | `j3` | `c8` | `cap001` | `cap010` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `skip17` | `4.662/30` | `20.312/30` | `3.278/18` | `17.978/30` | `9.216/29` |
| `skip18` | `4.714/30` | `19.197/30` | `3.107/18` | `17.028/30` | `10.816/29` |
| `skip30` | `4.609/30` | `18.383/30` | `14.474/18` | `16.921/30` | `9.253/29` |

Source attribution, clamped `sample4 skip18`:

- `j2`: `pretrace_sparse_component_extrema 30`, IDs `0-29`.
- `c8`: `pretrace_sparse_component_extrema 18`, IDs
  `1;2;3;4;5;6;8;9;10;11;12;13;14;15;16;17;18;21`.

Important correctness note:

- The clamped `c8` pretrace IDs match the accepted trace path, but the decoded
  rotations/corners differ from accepted trace output. This is still diagnostic;
  it requires overlay or corner-error review before it can be considered a
  production replacement for that class.
- `cap001` remains `30` detections with the same duplicate ID `5` and missing
  ID `28` seen in the accepted artifact, so pretrace-only did not create that
  duplicate. It also did not fix it.

Verdict:

- Reject as production. The path now recovers two hard still classes with real
  decoded quads and sub-5 ms timing (`j2`, `c8`), but still leaves
  `j3/cap001/cap010` in the full-trace tail and has unverified corner accuracy
  for clamped `c8`.
- Keep as production-track evidence. The failure class has narrowed from
  "large merged weak ROI causes trace tail" to "sparse extrema pretrace covers
  some dim/blur tags, while other hard classes need a second local corner source
  or a cheaper trace substitute."

20a. Sparse-extrema corner and refinement diagnostic.

- date: `2026-06-02`
- baseline accepted binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
- baseline accepted sha256:
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_pretrace_clamp_diag_20260602`
- diagnostic sha256:
  `22b99ae3b7c8d04d50e89188bc1de3e748fa1c3b2619062eb3730ea3e31bd02b`
- output directories:
  - postdecode refine:
    `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_pretrace_clamp_refine_diag_20260602_work`
  - predecode refine:
    `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_pretrace_clamp_predecode_refine_diag_20260602_work`

Corner comparison against accepted trace detections:

| Case | IDs | Avg RMS | Max RMS | Max single-corner delta | Rotation mismatches |
| --- | ---: | ---: | ---: | ---: | ---: |
| `j2` | `30` | `1.97 px` | `2.96 px` | `5.00 px` | `17` |
| `c8` | `18` | `2.94 px` | `7.73 px` | `14.32 px` | `4` |

`c8` postdecode refinement sweep, compared to accepted trace corners:

| Variant | Time/count | Avg RMS | Max RMS | Max single-corner delta | Worst ID |
| --- | ---: | ---: | ---: | ---: | ---: |
| `base` | `4.032/18` | `2.94 px` | `7.73 px` | `14.32 px` | `6` |
| `refine_edges` | `3.779/18` | `3.20 px` | `7.73 px` | `14.32 px` | `6` |
| `refine_edges_closest` | `4.576/18` | `3.31 px` | `7.73 px` | `14.32 px` | `6` |
| `refine_edges_outer` | `4.237/18` | `4.46 px` | `7.73 px` | `14.32 px` | `6` |
| `refine_side` | `3.679/18` | `5.36 px` | `10.95 px` | `14.32 px` | `17` |
| `refine_side_closest` | `3.516/18` | `3.16 px` | `7.73 px` | `14.32 px` | `6` |
| `refine_edges_local` | `7.240/18` | `3.63 px` | `7.73 px` | `14.32 px` | `6` |

`c8` predecode refinement sweep:

| Variant | Time/count | Avg RMS | Max RMS | Max single-corner delta | Worst ID |
| --- | ---: | ---: | ---: | ---: | ---: |
| `pre_edges` | `3.110/18` | `2.94 px` | `7.73 px` | `14.32 px` | `6` |
| `pre_edges_closest` | `3.237/18` | `2.94 px` | `7.73 px` | `14.32 px` | `6` |
| `pre_edges_outer` | `3.206/18` | `2.94 px` | `7.73 px` | `14.32 px` | `6` |
| `pre_side` | `3.299/18` | `2.94 px` | `7.73 px` | `14.32 px` | `6` |
| `pre_side_closest` | `3.052/18` | `2.94 px` | `7.73 px` | `14.32 px` | `6` |

Verdict:

- Reject existing edge-refinement knobs for this failure. They preserve decode
  count but do not fix the worst sparse-extrema corner error; several make the
  average corner delta worse.
- The remaining corner failure is in the sparse-extrema seed geometry itself:
  `c8` ID `6` has one sparse extrema corner about `14 px` from the accepted
  trace corner.

21. Sparse-extrema center-inset diagnostic.

- date: `2026-06-02`
- local check: `cargo check -p eidos-benches --features rayon,neon --bin video_aruco_component_prefilter`
- build:
  `CARGO_TARGET_DIR=target/weak-sparse-inset-neon CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --features rayon,neon --target aarch64-unknown-linux-musl --bin video_aruco_component_prefilter`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_inset_diag_20260602`
- diagnostic sha256:
  `48cd88df4c7736f18bfe51679c8693cd3d67b8b7fe39f4365f3379a5c70d990e`
- output directories:
  - inset sweep:
    `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_inset_diag_20260602_work`
  - inset-25 hard stills:
    `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_inset25_hard_stills_20260602_work`

Added diagnostic flag:

- `--weak-rescue-sparse-run-component-extrema-inset-x1000 <n>`

This moves each sparse-extrema quad corner toward the quad center before frame
clamp. The sweep used the sparse pretrace-only route:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-extrema-quads --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 18`

Inset sweep on `j2` and `c8` stills:

| Inset x1000 | `j2` time/count | `c8` time/count |
| ---: | ---: | ---: |
| `0` | `8.527/30` | `3.122/18` |
| `25` | `4.852/30` | `3.637/18` |
| `50` | `4.654/30` | `13.751/18` |
| `75` | `4.593/30` | `13.694/18` |
| `100` | `4.739/30` | `13.188/18` |
| `125` | `4.657/30` | `17.855/18` |
| `150` | `4.661/31` | `14.304/18` |

Corner comparison against accepted trace detections:

| Case | Inset x1000 | IDs | Avg RMS | Max RMS | Max single-corner delta | Worst ID |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `j2` | `0` | `30` | `1.97 px` | `2.96 px` | `5.00 px` | `15` |
| `j2` | `25` | `30` | `2.43 px` | `3.35 px` | `5.39 px` | `15` |
| `j2` | `50` | `30` | `3.77 px` | `4.87 px` | `7.07 px` | `0` |
| `j2` | `75` | `30` | `5.30 px` | `6.54 px` | `8.06 px` | `3` |
| `j2` | `100` | `30` | `6.80 px` | `8.34 px` | `10.00 px` | `9` |
| `j2` | `125` | `30` | `8.43 px` | `9.91 px` | `11.40 px` | `2` |
| `j2` | `150` | `30` | `37.69 px` | `840.13 px` | `877.34 px` | `25` |
| `c8` | `0` | `18` | `2.94 px` | `7.73 px` | `14.32 px` | `6` |
| `c8` | `25` | `18` | `3.87 px` | `7.16 px` | `12.65 px` | `6` |
| `c8` | `50` | `18` | `0.00 px` | `0.00 px` | `0.00 px` | `1` |
| `c8` | `75` | `18` | `0.00 px` | `0.00 px` | `0.00 px` | `1` |
| `c8` | `100` | `18` | `0.00 px` | `0.00 px` | `0.00 px` | `1` |
| `c8` | `125` | `18` | `0.00 px` | `0.00 px` | `0.00 px` | `1` |
| `c8` | `150` | `18` | `0.00 px` | `0.00 px` | `0.00 px` | `1` |

The `c8` exact-corner matches at inset `50+` are not useful latency wins: those
runs take `13-18 ms`, matching the existing full-trace tail class. The only
fast `c8` inset (`25`) still has a `12.65 px` worst single-corner delta and
worse average RMS than no inset.

Inset `25` hard-still check:

| Case | Time/count | IDs |
| --- | ---: | --- |
| `j2` | `4.572/30` | `0-29` |
| `j3` | `18.153/30` | `0-29` |
| `c8` | `3.095/18` | `1;2;3;4;5;6;8;9;10;11;12;13;14;15;16;17;18;21` |
| `cap001` | `16.806/30` | duplicate `5`, missing `28` |
| `cap010` | `10.849/29` | missing `22` |

Verdict:

- Reject as production. Center inset does not fix the sparse-extrema geometry:
  the fast setting worsens average corner error, and the settings that match
  accepted `c8` corners fall back into the slow tail.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

46. Sparse alternate-connect rerun diagnostic.

- date: `2026-06-03`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_alt_connect_diag_20260603`
- diagnostic sha256:
  `a48242bffb3e0e5260fb3ba15aac25a6c8fb219b184df2f606457b63cf14d498`
- focused output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/j4_j5_sparse_alt_connect_probe_20260603_work`

Implementation change:

- Added default-off diagnostic args:
  - `--weak-rescue-sparse-run-component-alt-connect-x`
  - `--weak-rescue-sparse-run-component-alt-connect-trigger-width`
  - `--weak-rescue-sparse-run-component-alt-connect-trigger-height`
- Sparse proposal now runs normally first. If any padded sparse final component
  exceeds the trigger width or height, the diagnostic reruns sparse proposal
  with the alternate `connect-x` and replaces the sparse evidence.
- This tests the section 44 idea directly: keep normal `connect-x 6` unless the
  frame has already produced board-sized merged sparse components.
- Local verification:
  `cargo check -p eidos-benches --bin video_aruco_component_prefilter --features rayon`
  passed; warnings were existing diagnostic/dead-code warnings.

Focused command base:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 18 --weak-rescue-sparse-run-component-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-min-width 4 --weak-rescue-sparse-run-component-robust-extrema-left-extrapolate --weak-rescue-sparse-run-component-robust-extrema-prefer-first --total-deep-stage-timing`

Focused sweep with `alt-connect-x 2`:

| Trigger | `j4` total/count/sparse | `j5` total/count/sparse | Trace | Full-frame sparse component |
| --- | ---: | ---: | ---: | ---: |
| off | `27.57 ms / 30 / 3` | `29.13 ms / 30 / 4` | `12.26 / 12.94 ms` | yes |
| `1000x900` | `17.22 ms / 30 / 30` | `15.54 ms / 30 / 30` | `0 ns` | no |
| `900x700` | `16.91 ms / 30 / 30` | `16.03 ms / 30 / 30` | `0 ns` | no |
| `600x500` | `18.13 ms / 30 / 30` | `15.76 ms / 30 / 30` | `0 ns` | no |
| `400x350` | `16.79 ms / 30 / 30` | `16.03 ms / 30 / 30` | `0 ns` | no |

Robot sanity check:

- command: focused base plus
  `--weak-rescue-sparse-run-component-alt-connect-x 2 --weak-rescue-sparse-run-component-alt-connect-trigger-width 1000 --weak-rescue-sparse-run-component-alt-connect-trigger-height 900 --frame-limit 300`
- dataset:
  `/var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw`
- result: `61` detections in first `300` frames, `2.08 ms` detector total.

Verdict:

- Reject as production and do not full-gate. Conditional alternate-connect is
  the first focused diagnostic that fixes the `j4/j5` sparse merge class without
  globally lowering `connect-x`, but the same sparse pretrace detector shape
  fails robot recall immediately.
- Useful signal: merged sparse components are detectable and can be rerouted,
  but sparse extrema pretrace is still not a trustworthy universal endpoint.
  Any production candidate must keep the robot-video path comparable to the
  accepted detector while using this merge signal only to avoid still-image
  trace tails.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

45. Sparse-run union-size guard diagnostic.

- date: `2026-06-03`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_union_guard_diag_20260603`
- diagnostic sha256:
  `cfb840f3dfc9be2d3d66a737056aba672d09b72f4b63e23c9ef1e627c87fc994`
- focused output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/j4_j5_sparse_union_guard_probe_20260603_work`

Implementation change:

- Added default-off diagnostic args:
  - `--weak-rescue-sparse-run-component-union-max-width`
  - `--weak-rescue-sparse-run-component-union-max-height`
- When either cap is nonzero, sparse-run row linking refuses a union if the
  merged raw component plus current run would exceed the cap. This targets
  section 44's first failure stage without globally lowering `connect-x`.
- Local verification:
  `cargo check -p eidos-benches --bin video_aruco_component_prefilter --features rayon`
  passed; warnings were existing diagnostic/dead-code warnings.

Focused command base:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 18 --weak-rescue-sparse-run-component-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-min-width 4 --weak-rescue-sparse-run-component-robust-extrema-left-extrapolate --weak-rescue-sparse-run-component-robust-extrema-prefer-first --total-deep-stage-timing`

Focused sweep:

| Union cap | `j4` total/count/sparse | `j5` total/count/sparse | Full-frame sparse component |
| --- | ---: | ---: | ---: |
| off | `28.02 ms / 30 / 3` | `31.73 ms / 30 / 4` | yes |
| `140x140` | `64.63 ms / 29 / 5` | `68.07 ms / 30 / 6` | no |
| `180x180` | `54.00 ms / 30 / 4` | `56.64 ms / 30 / 5` | no |
| `220x220` | `47.88 ms / 29 / 3` | `52.76 ms / 30 / 6` | no |
| `260x260` | `43.56 ms / 28 / 4` | `42.92 ms / 28 / 5` | no |
| `320x320` | `36.15 ms / 24 / 3` | `41.09 ms / 26 / 4` | no |
| `420x420` | `30.05 ms / 19 / 4` | `28.43 ms / 25 / 4` | no |

Verdict:

- Reject as production and do not full-gate. The union-size guard removes the
  full-frame sparse component, but it does not restore sparse pretrace recall:
  sparse decode stays at only `3-6` IDs. The detector then traces many smaller
  ROIs and becomes slower than the original merged fallback.
- This rules out a simple raw component size cap as the local anti-merge rule.
  The next useful branch needs to preserve per-tag sparse runs before they are
  over-connected, or split merged components by internal evidence rather than
  merely blocking large unions.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

44. Sparse-run connect-x merge diagnostic for j4/j5.

- date: `2026-06-03`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_decoded_local_trace_quality_diag_20260603`
- diagnostic sha256:
  `7e2352a7b91f10676ee9a6c9774dee278100b34d625cb935253edbfbb849abaf`
- focused stage-probe output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/j4_j5_sparse_recall_stage_probe_20260603_work`
- parameter sweep output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/j4_j5_sparse_param_stage_probe_20260603_work`
- full-gate output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_sparse_connect2_full_gate_diag_20260603_work`

Purpose:

- Locate the first stage where section 43's `j4/j5` sparse pretrace recall
  disappears, then test whether a bounded sparse-run parameter change can split
  the merged evidence without using full trace fallback.

Stage evidence at existing `connect-x 6`, `sample-y 4`:

- `j4` sparse pretrace decoded only IDs `3`, `9`, and `10`; full trace then
  recovered `30/30` from two split full-frame ROIs.
- `j5` sparse pretrace decoded IDs `5`, `6`, and duplicate `28`; full trace
  then recovered `30/30` from two split full-frame ROIs.
- Sparse final components were already merged before decode:
  - `j4`: `11` final sparse components, including one full-frame component
    (`0,0 1280x960`) that covered all `30` full-trace tag centers.
  - `j5`: `19` final sparse components, including one full-frame component
    (`0,0 1280x960`) that covered all `30` full-trace tag centers.

Failure-stage classification:

- First failure stage: ROI/component formation, specifically sparse-run
  horizontal connection merging board evidence into large junk components.
- Downstream symptoms:
  - sparse extrema quads only decode a few tags;
  - candidate skip fails;
  - weak rescue falls through to expensive trace over two huge split ROIs.

Focused parameter sweep command base:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-pretrace-only --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --weak-rescue-pretrace-candidate-skip-full-min-detections 18 --weak-rescue-sparse-run-component-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-min-width 4 --weak-rescue-sparse-run-component-robust-extrema-left-extrapolate --weak-rescue-sparse-run-component-robust-extrema-prefer-first --total-deep-stage-timing`

Focused sweep:

| Variant | `j4` total/count/sparse | `j5` total/count/sparse | Full-frame sparse component |
| --- | ---: | ---: | ---: |
| `connect-x 0`, `sample-y 4` | `18.59 ms / 30 / 30` | `15.83 ms / 30 / 30` | no |
| `connect-x 2`, `sample-y 4` | `14.98 ms / 30 / 30` | `14.11 ms / 30 / 30` | no |
| `connect-x 4`, `sample-y 4` | `14.45 ms / 26 / 25` | `13.69 ms / 26 / 26` | no |
| `connect-x 6`, `sample-y 4` | `30.29 ms / 30 / 3` | `27.67 ms / 30 / 4` | yes |
| `connect-x 0`, `sample-y 2` | `20.07 ms / 31 / 31` | `17.91 ms / 30 / 30` | no |
| `connect-x 2`, `sample-y 2` | `18.60 ms / 30 / 30` | `16.49 ms / 30 / 30` | no |
| `connect-x 0`, `sample-y 1` | `24.97 ms / 30 / 30` | `23.76 ms / 30 / 30` | no |

Focused corner comparison for best split setting (`connect-x 2`, `sample-y 4`)
against full-trace corners:

| Case | IDs compared | Avg RMS | Worst RMS | Worst max corner delta |
| --- | ---: | ---: | ---: | ---: |
| `j4` | `30` | `2.210 px` | `3.536 px` | `5.657 px` |
| `j5` | `30` | `1.821 px` | `2.500 px` | `4.000 px` |

Full-gate diagnostic for `connect-x 2`, `sample-y 4`:

- robot detections: `61` (requirement `>=3000`)
- still quality: `51 OK / 8 LOW / 5 HIGH / 4 DUP`
- combined timing: `2.211 / 1.296 / 11.742 / 15.194 / 19.860 ms`
  (`avg / p50 / p95 / p99 / max`)
- robot timing: `2.073 / 1.275 / 11.718 / 15.160 / 19.860 ms`
- still timing: `6.376 / 4.889 / 12.505 / 18.177 / 18.177 ms`
- slowest video frames all had `0` detections:
  frame `704 19.860 ms`, `1305 19.811 ms`, `1159 18.883 ms`,
  `1160 18.116 ms`.
- slowest stills:
  `cap001 18.177 ms DUP`, `j3 16.635 ms OK`,
  `cap005 13.941 ms OK`, `c2 12.505 ms HIGH`,
  `c9 11.742 ms OK`, `c7 11.604 ms LOW`, `c6 11.538 ms LOW`.

Verdict:

- Reject as production. Lowering sparse `connect-x` is a real focused fix for
  the `j4/j5` merge failure, but it fails the universal workload: robot recall
  collapses to `61` detections and timing remains far outside budget.
- Useful next signal: the sparse-run component builder needs a local
  anti-merge rule or split rule that prevents full-frame/board-merged
  components without globally lowering `connect-x` for robot video. Any such
  rule must still end in decoded quads with verified corner quality and must be
  full-gated; the focused still result alone is not acceptable evidence.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

43. Sparse raw-trace tail probe on decoded-local-trace tail cases.

- date: `2026-06-03`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_decoded_local_trace_quality_diag_20260603`
- diagnostic sha256:
  `7e2352a7b91f10676ee9a6c9774dee278100b34d625cb935253edbfbb849abaf`
- stage-timing output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_quality_stage_timing_20260603_work`
- raw-trace probe output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_sparse_raw_trace_tail_probe_20260603_work`

Purpose:

- Identify the first pathological stage behind section 42's `j4`, `j5`, `c6`,
  and `c7` tails, then test whether bounded sparse raw-trace ROIs can replace
  or reduce the slow fallback work.

Stage-timing evidence:

| Case | Total | Count | Weak rescue | Mask | Proposal | Trace | Decode | Trace ROIs | Trace area |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `c8` | `4265 us` | `18` | `3.46 ms` | `1.56 ms` | `775 us` | `635 us` | `858 us` | `4` | `103291` |
| `j2` | `5754 us` | `30` | `4.80 ms` | `2.70 ms` | `1.80 ms` | `0 us` | `112 us` | `0` | `0` |
| `j4` | `21204 us` | `30` | `19.36 ms` | `1.08 ms` | `2.23 ms` | `11.91 ms` | n/a | `19` | `91049` |
| `j5` | `21289 us` | `30` | `19.35 ms` | `1.10 ms` | `2.30 ms` | `12.13 ms` | n/a | `22` | `81611` |
| `c6` | `12739 us` | `19` | `11.65 ms` | `1.58 ms` | `838 us` | `7.53 ms` | n/a | `1` | `22454` |
| `c7` | `12334 us` | `19` | `11.31 ms` | `1.57 ms` | `692 us` | `7.45 ms` | n/a | `7` | `45356` |

Interpretation:

- `j2` proves the quality predicate can skip local trace when sparse pretrace
  recall is already clean, but the sparse mask/proposal path still costs several
  milliseconds.
- `j4` and `j5` are not primarily corner-quality predicate failures. Sparse
  pretrace finds only a few tags, then full weak-rescue trace dominates the
  tail to recover `30/30`.
- `c6` and `c7` still pay trace fallback cost while remaining at `19/30`, so
  the fallback is not buying useful recall on those cases.

Raw-trace command base:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 18 --weak-rescue-sparse-run-component-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-min-width 4 --weak-rescue-sparse-run-component-robust-extrema-left-extrapolate --weak-rescue-sparse-run-component-robust-extrema-prefer-first --weak-rescue-pretrace-decoded-local-trace-rois --weak-rescue-pretrace-decoded-local-trace-quality-gate --weak-rescue-pretrace-decoded-local-trace-pad 16 --weak-rescue-pretrace-decoded-local-trace-max-rois 6 --weak-rescue-pretrace-decoded-local-trace-max-grid-x1000 15000 --weak-rescue-pretrace-decoded-local-trace-min-boundary-rms-x1000 1500 --weak-rescue-pretrace-decoded-local-trace-min-side-ratio-x1000 1500 --weak-rescue-pretrace-decoded-local-trace-max-side-ratio-x1000 2050 --weak-rescue-pretrace-decoded-local-trace-min-angle-error-x1000 15000`

Raw-trace variants:

- `asc12`: add
  `--weak-rescue-sparse-run-component-raw-trace-rois --weak-rescue-sparse-run-component-raw-trace-early-stop --weak-rescue-sparse-run-component-raw-trace-max-rois 12 --weak-rescue-sparse-run-component-raw-trace-sort bbox-area-asc`
- `asc20`: same as `asc12`, with max ROIs `20`.
- `desc20`: max ROIs `20`, sort `bbox-area-desc`.
- `scan20`: max ROIs `20`, sort `scan`.

Focused timing/count sweep:

| Variant | `j4` | `j5` | `c6` | `c7` |
| --- | ---: | ---: | ---: | ---: |
| `asc12` | `25.293 ms / 30` | `25.524 ms / 30` | `16.601 ms / 19` | `18.192 ms / 19` |
| `asc20` | `27.103 ms / 30` | `29.474 ms / 30` | `14.250 ms / 18` | `23.037 ms / 19` |
| `desc20` | `26.166 ms / 30` | `26.701 ms / 30` | `23.183 ms / 19` | `25.566 ms / 19` |
| `scan20` | `26.426 ms / 30` | `26.561 ms / 30` | `14.154 ms / 18` | `22.646 ms / 19` |

Verdict:

- Reject as production and do not full-gate. Sparse raw-trace component ROIs do
  not bound the tail; they are slower than the section 42 quality predicate on
  the same hard cases and sometimes regress recall (`c6` drops to `18/30` in
  `asc20` and `scan20`).
- The first failure class is now clearer: `j4/j5` need sparse pretrace recall
  work before trace fallback, while `c6/c7` need a reason to avoid fallback
  when trace adds cost without recovering more tags. Raw-tracing sparse
  components is not that bounded replacement.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

42. Sparse decoded-local-trace quality-predicate diagnostic.

- date: `2026-06-03`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_decoded_local_trace_quality_diag_20260603`
- diagnostic sha256:
  `7e2352a7b91f10676ee9a6c9774dee278100b34d625cb935253edbfbb849abaf`
- output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_decoded_local_trace_quality_diag_20260603_work`

Implementation change:

- Extended section 41's decoded-local-trace diagnostic with a quality gate:
  - cheap geometry prefilter first:
    `1.5 <= side_ratio <= 2.05` and max angle error `>= 15 deg`
  - then image evidence:
    grid score `<= 15.0` and boundary RMS `>= 1.5 px`
- The purpose was to avoid computing expensive grid/boundary evidence for clean
  decoded sparse tags like `j2`, while still tracing c8's weak sparse corners.

Command base:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 18 --weak-rescue-sparse-run-component-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-min-width 4 --weak-rescue-sparse-run-component-robust-extrema-left-extrapolate --weak-rescue-sparse-run-component-robust-extrema-prefer-first --weak-rescue-pretrace-decoded-local-trace-rois --weak-rescue-pretrace-decoded-local-trace-quality-gate --weak-rescue-pretrace-decoded-local-trace-pad 16 --weak-rescue-pretrace-decoded-local-trace-max-rois 6 --weak-rescue-pretrace-decoded-local-trace-max-grid-x1000 15000 --weak-rescue-pretrace-decoded-local-trace-min-boundary-rms-x1000 1500 --weak-rescue-pretrace-decoded-local-trace-min-side-ratio-x1000 1500 --weak-rescue-pretrace-decoded-local-trace-max-side-ratio-x1000 2050 --weak-rescue-pretrace-decoded-local-trace-min-angle-error-x1000 15000`

Focused timing/count sweep:

| Case | Count | Time |
| --- | ---: | ---: |
| `c8` with source CSV | `18` | `7.123 ms` |
| `c8` no source CSV | `18` | `9.498 ms` |
| `j2` | `30` | `5.333 ms` |
| `j4` | `30` | `24.443 ms` |
| `j5` | `30` | `25.272 ms` |
| `c6` | `19` | `11.385 ms` |
| `c7` | `19` | `13.069 ms` |

`c8` source attribution:

- `pretrace_decoded_local_trace`: `4`
- `pretrace_sparse_component_robust_extrema`: `13`
- `pretrace_sparse_component_extrema`: `1`
- `unmatched`: `4`

`c8` ID `5` and ID `6` still use trace-quality local corners:

- ID `5`: `375:102|343:175|204:167|246:100`
- ID `6`: `446:101|575:104|559:185|414:175`

Verdict:

- Reject as production and do not full-gate. The cheap geometry prefilter
  improves `j2` versus the score-first predicate, and the diagnostic still fixes
  the c8 ID `5`/`6` corner class, but focused timings on `j4`, `j5`, `c6`, and
  `c7` remain far outside the budget. The predicate does not solve the broader
  tail class.
- Useful evidence: c8 corner repair can be narrowed to four traced decoded
  tags, but the surrounding sparse-pretrace plus local trace path still has too
  much overhead and does not recover the c6/c7 recall failures.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

41. Sparse decoded-local-trace corner refinement diagnostic.

- date: `2026-06-03`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_decoded_local_trace_diag_20260603`
- diagnostic sha256:
  `22587f1bb8600524825df0891b84610613c66a967627fc9e50b05699dfb73e6b`
- focused output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_decoded_local_trace_diag_20260603_work`
- full-gate output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_sparse_decoded_local_trace_full_gate_20260603_work`

Implementation change:

- Added diagnostic flags:
  - `--weak-rescue-pretrace-decoded-local-trace-rois`
  - `--weak-rescue-pretrace-decoded-local-trace-pad`
  - `--weak-rescue-pretrace-decoded-local-trace-max-rois`
- After sparse pretrace decode, the diagnostic builds tight padded trace ROIs
  around decoded sparse detections, runs the existing ROI contour/quad tracer
  only on those local ROIs, decodes those trace quads, and orders local-trace
  detections before sparse detections so normal prefer-first dedup can preserve
  traced corners.

Command base for focused max-`6` run:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 18 --weak-rescue-sparse-run-component-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-min-width 4 --weak-rescue-sparse-run-component-robust-extrema-left-extrapolate --weak-rescue-sparse-run-component-robust-extrema-prefer-first --weak-rescue-pretrace-decoded-local-trace-rois --weak-rescue-pretrace-decoded-local-trace-pad 16 --weak-rescue-pretrace-decoded-local-trace-max-rois 6`

Focused evidence:

| Case | Variant | Count | Time |
| --- | --- | ---: | ---: |
| `c8` | decoded local trace max `6`, no source CSV | `18` | `4.22 ms` |
| `j2` | decoded local trace max `6`, no source CSV | `30` | `5.89 ms` |

`c8` source attribution with source CSV enabled:

- `pretrace_decoded_local_trace`: `6`
- `pretrace_sparse_component_robust_extrema`: `11`
- `pretrace_sparse_component_extrema`: `1`
- `unmatched`: `6` after local-trace detections are ordered before sparse
  detections.

`c8` ID `5` and ID `6` local-trace corners:

- ID `5`: `375:102|343:175|204:167|246:100`
- ID `6`: `446:101|575:104|559:185|414:175`

The final focused `c8` detections keep accepted trace-quality corners for those
IDs:

- ID `5`: `343:175|204:167|246:100|375:102`
- ID `6`: `559:185|414:175|446:101|575:104`

Full gate:

- command shape:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_decoded_local_trace_diag_20260603 --profile cm5-universal-3000` plus the focused max-`6` extra args above.
- robot detections: `3017`
- still quality: `51 OK / 8 LOW / 5 HIGH / 4 DUP`
- combined timing: `1.730 / 1.134 / 4.161 / 14.068 / 23.491 ms`
  (`avg / p50 / p95 / p99 / max`)
- robot timing: `1.547 / 1.123 / 2.422 / 13.578 / 18.256 ms`
- still timing: `7.214 / 5.121 / 14.508 / 23.491 / 23.491 ms`
- slowest stills:
  `j5 23.491 ms`, `j4 23.223 ms`, `cap016 14.818 ms`,
  `j3 14.508 ms`, `cap001 14.236 ms`, `c6 14.068 ms`,
  `c7 12.585 ms`.

Verdict:

- Reject as production. This is the strongest corner-quality signal so far: it
  keeps broad sparse recall and can replace selected bad sparse corners with
  trace-quality local contours. However, even capped at six decoded ROIs, the
  full workload cost exceeds the accepted baseline and the universal timing
  budget. It also does not improve the still quality class overall.
- Useful next signal: local contour tracing should be applied by a selective
  quality predicate, not a fixed first-`N` cap. A viable predicate must be
  derived from decoded sparse evidence and must avoid `j4/j5/c6/c7` tails.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

40. Sparse unsupported-raw-min local arbitration diagnostic.

- date: `2026-06-03`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_local_arbitrate_diag_20260603`
- diagnostic sha256:
  `0941853ac7d83b0ba0e284d6fbe2303adfce71e3bbb44e3a8152d449ce1d944f`
- output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_local_arbitrate_diag_20260603_work`

Implementation change:

- Added raw sparse-extrema support widths:
  `min_sum_width`, `max_sum_width`, `min_diff_width`, `max_diff_width`.
- Added diagnostic flag:
  `--weak-rescue-sparse-run-component-robust-extrema-unsupported-raw-min-only`.
- With that flag, robust extrema quads are emitted only when the raw min-sum
  corner came from a run narrower than
  `--weak-rescue-sparse-run-component-robust-extrema-min-width`. With left
  extrapolation enabled, the robust candidate must also successfully extrapolate.

Evidence:

- `c8` ID `6` root `133` has raw min-sum `432:104` from a width-`3` run.
  The same component has a supported top run `441..472` at `y=104`, width `31`.
- `c8` ID `5` root `167` has raw min-sum `240:104` from a width-`24` run, so
  it does not trigger the unsupported-min gate.
- Component CSV row after the width instrumentation:
  - root `133`: `min_sum_x=432`, `min_sum_y=104`, `min_sum_width=3`
  - root `167`: `min_sum_x=240`, `min_sum_y=104`, `min_sum_width=24`

Command base:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 18 --weak-rescue-sparse-run-component-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-min-width 4 --weak-rescue-sparse-run-component-robust-extrema-left-extrapolate --weak-rescue-sparse-run-component-robust-extrema-unsupported-raw-min-only`

Timing/count sweep:

| Case | Variant | Sparse source rows | Final count | Time |
| --- | --- | ---: | ---: | ---: |
| `c8` | local gate + robust prefer-first | `5` | `18` | `12.82 ms` |
| `j2` | local gate + robust prefer-first | `2` | `30` | `20.29 ms` |
| `c8` | local gate, no prefer-first | `5` | `18` | `15.03 ms` |
| `j2` | local gate, no prefer-first | `2` | `30` | `18.64 ms` |

Corner result:

- The final `c8` output exactly matches accepted full-trace corners for IDs
  `5` and `6`:
  - ID `5`: `343:175|204:167|246:100|375:102`
  - ID `6`: `559:185|414:175|446:101|575:104`
- Source attribution proves this is not sparse success. With prefer-first,
  source rows were:
  - `pretrace_sparse_component_extrema`: `3`
  - `pretrace_sparse_component_robust_extrema`: `2`
  - `weak_rescue_trace`: `18`

Verdict:

- Reject as production. The local unsupported-min gate is precise enough to
  identify the `c8` ID `6` bad sparse corner, but once robust candidates are
  suppressed for supported components the sparse pretrace path no longer reaches
  the skip-full threshold. The accepted corners come from full trace fallback,
  which restores quality at unacceptable tail cost.
- This rules out "only fix unsupported raw min-sum corners" as a complete
  replacement for broad robust-first arbitration. A viable next direction must
  keep broad sparse recall while preserving trace-quality corner selection, or
  make trace-quality ROI refinement cheap enough to stay bounded.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

39. Existing local refinement sweep on sparse robust-first candidates.

- date: `2026-06-03`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_arbitrate_diag_20260602`
- diagnostic sha256:
  `54582c75f4e88a870bf5b496ef979a4fd213a495a5d53ab3a40e974acd39e653`
- output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_sparse_refine_arbitrate_sweep_20260603_work`

Purpose:

- Test whether existing cheap local refinement can move sparse robust-first
  final corners toward accepted trace-quality corners without running sparse
  raw-trace contour extraction.

Command base:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 18 --weak-rescue-sparse-run-component-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-min-width 4 --weak-rescue-sparse-run-component-robust-extrema-left-extrapolate --weak-rescue-sparse-run-component-robust-extrema-prefer-first`

Timing/count sweep:

| Variant | c8 time/count | j2 time/count |
| --- | ---: | ---: |
| base | `6.263 ms / 18` | `9.641 ms / 30` |
| `--detection-refine-edges` | `6.745 ms / 18` | `11.118 ms / 30` |
| `--detection-refine-edges --detection-refine-side-offset` | `6.657 ms / 18` | `10.623 ms / 30` |
| `--detection-refine-edges --detection-refine-side-offset --detection-refine-closest-strong` | `7.810 ms / 18` | `9.829 ms / 30` |
| `--predecode-refine-edges` | `6.243 ms / 18` | `8.528 ms / 30` |
| `--predecode-refine-edges --detection-refine-side-offset` | `6.119 ms / 18` | `9.347 ms / 30` |
| `--predecode-refine-edges --detection-refine-side-offset --detection-refine-closest-strong` | `6.216 ms / 18` | `8.505 ms / 30` |
| `--detection-refine-grid` | `9.025 ms / 18` | `12.855 ms / 30` |
| `--detection-refine-grid --detection-refine-edges --detection-refine-closest-strong` | `9.229 ms / 18` | `17.136 ms / 30` |

Corner comparison versus accepted trace:

| Case | Variant | Avg RMS | Worst ID | Worst RMS | ID6 RMS/max | ID5 RMS/max |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `c8` | base | `3.553 px` | `5` | `5.895 px` | `3.536 / 5.000` | `5.895 / 8.602` |
| `c8` | post edges | `3.630 px` | `5` | `5.895 px` | `3.536 / 5.000` | `5.895 / 8.602` |
| `c8` | post side-offset | `5.420 px` | `17` | `10.840 px` | `3.536 / 5.000` | `5.895 / 8.602` |
| `c8` | post side-offset closest | `3.610 px` | `5` | `5.895 px` | `3.536 / 5.000` | `5.895 / 8.602` |
| `c8` | predecode edges | `3.553 px` | `5` | `5.895 px` | `3.536 / 5.000` | `5.895 / 8.602` |
| `c8` | predecode side-offset | `3.553 px` | `5` | `5.895 px` | `3.536 / 5.000` | `5.895 / 8.602` |
| `c8` | grid | `3.772 px` | `5` | `5.895 px` | `3.536 / 5.000` | `5.895 / 8.602` |
| `j2` | base | `2.252 px` | `25` | `3.742 px` | `1.323 / 2.000` | `3.162 / 4.243` |
| `j2` | post edges | `1.796 px` | `25` | `8.818 px` | `1.118 / 1.414` | `3.162 / 4.243` |
| `j2` | post side-offset | `2.008 px` | `15` | `3.428 px` | `1.323 / 2.000` | `2.828 / 4.000` |
| `j2` | grid edges | `2.140 px` | `29` | `6.764 px` | `2.236 / 4.123` | `3.162 / 4.243` |

Verdict:

- Reject existing local refinement for this failure class. The cheap predecode
  variants do not move c8 sparse robust-first corners toward accepted trace at
  all, while postdecode and grid variants either add cost or create worse
  outliers.
- This confirms the next implementation, if any, must be a new local
  corner-quality rule targeted at the sparse-run failure geometry. Existing
  generic grid, border, side-offset, and edge refiners do not solve the c8 ID6 /
  ID5 corner tradeoff.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

38. Sparse raw-trace trace-quality endpoint control.

- date: `2026-06-03`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_arbitrate_diag_20260602`
- diagnostic sha256:
  `54582c75f4e88a870bf5b496ef979a4fd213a495a5d53ab3a40e974acd39e653`
- output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_sparse_trace_quality_control_20260603_work`

Purpose:

- Test whether corrected sparse evidence can be used as a trace-quality endpoint
  instead of accepting sparse extrema corners as final detections.
- This uses the existing sparse raw-trace ROI path, so every final detection
  comes from contour/quad extraction and decode rather than rough sparse
  extrema corners.

Command base:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-raw-trace-rois --weak-rescue-sparse-run-component-raw-trace-early-stop --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 18 --rescue-min-area 200 --rescue-min-side 35 --weak-rescue-max-component-roi-area-percent 20 --weak-rescue-component-project-x100 160`

Timing/count sweep:

| Case | Variant | Final count | Time |
| --- | --- | ---: | ---: |
| `c8` | raw trace base | `18` | `28.953 ms` |
| `c8` | component-area-asc, max `12` ROIs | `18` | `15.824 ms` |
| `c8` | y-desc, max `30` ROIs | `18` | `29.763 ms` |
| `j2` | raw trace base | `18` | `15.702 ms` |
| `j2` | component-area-asc, max `12` ROIs | `30` | `23.740 ms` |
| `j2` | y-desc, max `30` ROIs | `30` | `30.413 ms` |

Corner/source details:

- `c8` raw-trace base reaches accepted trace-quality corners for the key IDs:
  - ID `4`: `1038:28|1163:34|1189:96|1055:91`
  - ID `5`: `375:102|343:175|204:167|246:100`
  - ID `6`: `446:101|575:104|559:185|414:175`
- `c8` component-area-asc max `12` falls through to full weak-rescue trace for
  ID `4`, `5`, and `6`, also yielding accepted trace-quality final corners.
- `j2` raw-trace base is not viable: it returns only `18/30`.
- `j2` component-area-asc max `12` preserves `30/30` but costs `23.740 ms`.

Verdict:

- Reject as production. Sparse raw-trace is the correct endpoint for corner
  quality, but it is far too expensive on the focused controls and can lose
  recall depending on ROI ordering.
- This closes the broad "use sparse evidence as trace-quality endpoint" branch
  for now. The remaining production-relevant path must avoid both failures:
  sparse extrema as final corners is too inaccurate, while sparse raw-trace is
  too slow. A viable solution needs either a cheap local corner refinement that
  reaches trace-like accuracy, or a much tighter trace trigger that traces only
  demonstrably bad sparse candidates.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

37. Sparse robust-first arbitration full-gate diagnostic.

- date: `2026-06-03T01:54:28Z`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_arbitrate_diag_20260602`
- diagnostic sha256:
  `54582c75f4e88a870bf5b496ef979a4fd213a495a5d53ab3a40e974acd39e653`
- output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_sparse_arbitrate_full_gate_20260602_work`
- robot dataset:
  `/var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw`
- still dataset:
  `/var/lib/helios/eidos-opencv-neon/eidos/stills/manifest.csv`

Command:

`testing/cm5_universal_gate.sh --bin /var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_arbitrate_diag_20260602 --out-dir /var/lib/helios/eidos-opencv-neon/eidos/metrics/weak_sparse_arbitrate_full_gate_20260602_work --rayon-threads 2 --profile cm5-universal-3000 --detector-arg --weak-rescue-split-full-roi --detector-arg --weak-rescue-split-full-roi-overlap --detector-arg 128 --detector-arg --weak-rescue-split-full-roi-min-area --detector-arg 1000000 --detector-arg --mask-row-bands --detector-arg 4 --detector-arg --weak-rescue-sparse-run-roi-proposal --detector-arg --weak-rescue-sparse-run-component-pretrace-only --detector-arg --sparse-run-connect-x --detector-arg 6 --detector-arg --sparse-run-min-width --detector-arg 2 --detector-arg --tile-roi-pad --detector-arg 64 --detector-arg --tile-roi-min-pixels --detector-arg 1 --detector-arg --tile-roi-min-rows --detector-arg 1 --detector-arg --tile-roi-sample-y --detector-arg 4 --detector-arg --weak-rescue-pretrace-candidate-skip-full-min-detections --detector-arg 18 --detector-arg --weak-rescue-sparse-run-component-extrema-quads --detector-arg --weak-rescue-sparse-run-component-robust-extrema-quads --detector-arg --weak-rescue-sparse-run-component-robust-extrema-min-width --detector-arg 4 --detector-arg --weak-rescue-sparse-run-component-robust-extrema-left-extrapolate --detector-arg --weak-rescue-sparse-run-component-robust-extrema-prefer-first --no-fail`

Full gate result:

- combined frames: `2110`
- robot frames: `2042`
- robot detections: `3017`
- still frames: `68`
- still quality OK/LOW/HIGH/DUPLICATE/LOW_UNIQUE/OTHER:
  `51/8/5/4/0/0`
- combined avg/P50/P95/P99/max:
  `1.699 / 1.122 / 3.589 / 13.705 / 21.245 ms`
- robot avg/P50/P95/P99/max:
  `1.539 / 1.112 / 2.441 / 13.300 / 19.184 ms`
- stills avg/P50/P95/P99/max:
  `6.516 / 4.628 / 14.302 / 21.245 / 21.245 ms`

Slowest stills:

| Label | Status | Time |
| --- | --- | ---: |
| `j5` | OK | `21.245 ms` |
| `j4` | OK | `21.011 ms` |
| `cap001` | DUPLICATE | `15.297 ms` |
| `j3` | OK | `14.302 ms` |
| `c6` | LOW | `12.679 ms` |
| `c7` | LOW | `12.000 ms` |

Key quality changes versus accepted fresh comparator:

- accepted fresh quality:
  `50 OK / 8 LOW / 4 HIGH / 6 DUP`
- diagnostic quality:
  `51 OK / 8 LOW / 5 HIGH / 4 DUP`
- `j4` improves from `DUPLICATE` to `OK`, but `cap004` moves from
  `DUPLICATE` to `HIGH`.
- `cap010` remains `LOW` at `29`.
- `c8` remains `LOW` at `18`, but its ID `6` corner changes from accepted-trace
  `559:185|414:175|446:101|575:104` to sparse pretrace
  `562:181|416:177|446:101|576:108`.

`c8` corner deltas versus accepted trace:

| ID | Avg RMS | Max corner | Note |
| ---: | ---: | ---: | --- |
| `5` | `5.895 px` | `8.602 px` | robust sparse corner worse than accepted trace |
| `11` | `4.500 px` | `5.657 px` | sparse pretrace corner |
| `13` | `4.416 px` | `5.000 px` | sparse pretrace corner |
| `18` | `4.243 px` | `8.062 px` | sparse pretrace corner |
| `6` | `3.536 px` | `5.000 px` | corrected compared with raw, still not trace quality |

Verdict:

- Reject as production. The full gate proves the robust-first arbitration is not
  a single trustworthy detector path: robot P50/P95 regress, combined P50/P95
  regress, and c8 corners remain sparse-pretrace quality rather than accepted
  trace quality.
- The branch does prove the first failing stage for the known `c8` ID `6`
  problem: the corrected candidate can be generated and decoded, but broad
  robust-first predecode arbitration is too blunt. It fixes one bad raw corner
  by allowing other sparse corners to replace trace-quality corners.
- The next production-relevant failure class is not “generate corrected c8 ID6”;
  that is solved diagnostically. The next class is local candidate arbitration:
  choose robust extrapolation only when it materially improves a bad raw sparse
  corner, without replacing full-trace-quality or otherwise acceptable corners.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

36. Sparse robust-first pre-decode arbitration diagnostic.

- date: `2026-06-02`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_arbitrate_diag_20260602`
- diagnostic sha256:
  `54582c75f4e88a870bf5b496ef979a4fd213a495a5d53ab3a40e974acd39e653`
- output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_arbitrate_diag_20260602_work`

Implementation change:

- The existing diagnostic flag
  `--weak-rescue-sparse-run-component-robust-extrema-prefer-first` now also
  makes pre-decode quad dedup prefer the first duplicate candidate.
- This fixes the section 34 mistake: robust candidates were appended first, but
  the pre-decode deduper still replaced them with later larger-area raw quads.

Command base:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 18 --weak-rescue-sparse-run-component-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-min-width 4 --weak-rescue-sparse-run-component-robust-extrema-left-extrapolate`

Timing/count sweep:

| Case | Variant | Final count | Time |
| --- | --- | ---: | ---: |
| `c8` | raw+robust base order | `18` | `6.14 ms` |
| `c8` | raw+robust robust-first dedup | `18` | `10.18 ms` |
| `j2` | raw+robust base order | `30` | `8.50 ms` |
| `j2` | raw+robust robust-first dedup | `30` | `9.95 ms` |

Corner/source details:

- `c8` base order still keeps ID `6` from raw extrema:
  `432:104|576:104|562:181|416:177`.
- `c8` robust-first dedup keeps ID `6` from robust extrema:
  `446:101|576:108|562:181|416:177`.
- Final `c8` robust-first ID `6` corners become:
  `562:181|416:177|446:101|576:108`.
- `c8` robust-first keeps true ID `4` from raw extrema:
  `1038:28|1165:36|1190:97|1054:89`.
- `c8` robust-first also keeps ID `5` from robust extrema:
  `251:93|373:100|344:173|208:173`.
- `j2` remains `30/30` in both focused variants.

Verdict:

- Reject as production for now. This is the first raw+robust diagnostic that
  preserves true ID `4` and also keeps the corrected ID `6` corner, but the
  focused c8 still time rises to `10.18 ms` and the path has not been measured
  on the full video plus still workload.
- The useful finding is that the corrected ID `6` candidate was not lost in
  decode; it was being replaced by pre-decode quad dedup. Any production version
  must make this arbitration local and quality-based, not a broad robust-first
  override that may alter unrelated tags.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

35. Sparse robust-extrema one-pass line-fit diagnostic.

- date: `2026-06-02`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_stream_fit_diag_20260602`
- diagnostic sha256:
  `230864f6bf5f038d99975ea6d67a214735bc0b729569ad77e59e0824fcf7dcc7`
- output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_stream_fit_diag_20260602_work`

Implementation change:

- Replaced the per-component clone-and-scan extrapolation helper with a
  one-pass post-component summary over recorded sparse runs.
- The summary stores per-component lower-left line-fit sums and residual inputs:
  `n`, `sum_x`, `sum_y`, `sum_xx`, `sum_yy`, and `sum_xy`.
- Recorded sparse runs are now required only for left extrapolation or explicit
  `EIDOS_WEAK_SPARSE_RUN_CSV`, not for plain robust extrema.
- The same residual gate remains active: reject extrapolated corners when RMS
  residual is greater than `3.0 px`.

Command base:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 18 --weak-rescue-sparse-run-component-robust-extrema-min-width 4 --weak-rescue-sparse-run-component-robust-extrema-left-extrapolate`

Timing/count sweep:

| Case | Variant | Final count | Time |
| --- | --- | ---: | ---: |
| `c8` | robust extrapolate only | `18` | `18.56 ms` |
| `c8` | raw+robust extrapolate | `18` | `6.16 ms` |
| `c8` | raw+robust extrapolate, robust first | `18` | `6.10 ms` |
| `j2` | robust extrapolate only | `30` | `9.36 ms` |
| `j2` | raw+robust extrapolate | `30` | `8.52 ms` |
| `j2` | raw+robust extrapolate, robust first | `30` | `9.00 ms` |

Corner/source details:

- `c8` robust extrapolate only still produces the useful ID `6` pretrace
  candidate:
  `446:101|576:108|562:181|416:177`.
- `c8` robust extrapolate only still falls back to full trace because ID `4`
  is absent from pretrace; final ID `6` is accepted-like:
  `446:101|575:104|559:185|414:175`.
- `c8` raw+robust still keeps ID `6` from raw extrema:
  `432:104|576:104|562:181|416:177`.
- `c8` raw+robust robust-first still keeps ID `6` from raw extrema, while ID
  `5` moves to robust:
  `251:93|373:100|344:173|208:173`.
- `c8` raw extrema remains the source for true ID `4`:
  `1038:28|1165:36|1190:97|1054:89`.
- `j2` remains `30/30` in all three focused variants.

Verdict:

- Reject as production. The one-pass line-fit summary addresses the known
  latency pathology on `j2` compared with the earlier `15.10 ms` gated
  extrapolate run, but it does not solve the c8 arbitration problem or avoid the
  c8 full-trace fallback in robust-only mode.
- Keep the implementation as diagnostic evidence only. The next production-
  relevant step is candidate arbitration or a replacement rule that selects the
  corrected ID `6` corner without losing raw ID `4`, followed by full video and
  still-suite measurement.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

34. Sparse raw-plus-robust extrema prefer-first diagnostic.

- date: `2026-06-02`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_robust_extrema_prefer_diag_20260602`
- diagnostic sha256:
  `deee03e351025e3b1185fa824d58675283c9208c57e2f01374e55ea51af865c2`
- output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_hybrid_prefer_diag_20260602_work`

Implementation change:

- Added diagnostic flag
  `--weak-rescue-sparse-run-component-robust-extrema-prefer-first`.
- When raw sparse-extrema and robust sparse-extrema candidates are both enabled,
  this appends robust candidates before raw candidates in the realtime path and
  the source-labelled batch paths.

Command base:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 18 --weak-rescue-sparse-run-component-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-min-width 4 --weak-rescue-sparse-run-component-robust-extrema-left-extrapolate`

Timing/count sweep:

| Case | Variant | Final count | Time |
| --- | --- | ---: | ---: |
| `c8` | raw+robust base order | `18` | `4.96 ms` |
| `c8` | raw+robust prefer robust first | `18` | `4.97 ms` |
| `j2` | raw+robust base order | `30` | `11.89 ms` |
| `j2` | raw+robust prefer robust first | `30` | `11.39 ms` |

Corner/source details:

- `c8` raw+robust base keeps ID `6` from raw extrema:
  `432:104|576:104|562:181|416:177`.
- `c8` raw+robust prefer-first still keeps ID `6` from raw extrema:
  `432:104|576:104|562:181|416:177`.
- `c8` raw+robust prefer-first does move ID `5` to the robust extrapolated
  source:
  `251:93|373:100|344:173|208:173`.
- Control run with robust extrapolate only still produces the useful ID `6`
  candidate:
  `446:101|576:108|562:181|416:177`, and full trace returns accepted-like
  final corners:
  `446:101|575:104|559:185|414:175`.
- Raw extrema is still needed for ID `4`:
  `1038:28|1165:36|1190:97|1054:89`.

Verdict:

- Reject as production. Prefer-first append order does not make the robust ID
  `6` candidate win when raw extrema is also enabled, even though the candidate
  decodes correctly in the robust-only control run.
- This subpath is exhausted as an ordering-only fix. Continuing this direction
  needs a real candidate arbitration rule, or a cheaper streaming fit/residual
  accumulation that can replace the raw ID `6` corner without losing raw ID `4`.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

22. Weak sparse raw-component coverage and projected-square diagnostic.

- date: `2026-06-02`
- local check:
  `cargo check -p eidos-benches --features rayon,neon --bin video_aruco_component_prefilter`
- component-dump diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_components_diag_20260602`
- component-dump diagnostic sha256:
  `38d4d878e9f8d162361658e13512840b1137613552901a3b8a91162d6cb80ab1`
- raw-project diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_raw_project_diag_20260602`
- raw-project diagnostic sha256:
  `7da6f3da450dedb0a29e3045c779b0b20f208923725d6624099e9a74f68aadd2`
- output directories:
  - component dump:
    `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_components_diag_20260602_work`
  - raw-project sweep:
    `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_raw_project_diag_20260602_work`

Added diagnostic-only outputs/flags:

- `EIDOS_WEAK_SPARSE_COMPONENT_CSV`: dumps weak sparse raw roots and final
  padded sparse components.
- `--weak-rescue-sparse-run-component-raw-project-quads`: generates centered
  square quads from raw sparse roots and sends them through the normal decoder.
  This is a candidate-source diagnostic, not a final box detector.

Component dump command base:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-extrema-quads --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 18`

Component dump summary:

| Case | Time/count | Raw roots | Final components | Large raw bbox >=200k | Large final bbox >=200k |
| --- | ---: | ---: | ---: | ---: | ---: |
| `j3` | `18.721/30` | `135` | `8` | `1` | `1` |
| `cap001` | `16.623/30` | `226` | `17` | `1` | `1` |
| `cap010` | `9.506/29` | `0` | `0` | `0` | `0` |

Representative giant sparse roots:

- `j3`: raw root `0:0:1280:957`, area `138181`; final sparse component
  `0:0:1280:960`, area `552724`.
- `cap001`: raw root `0:0:1280:717`, area `68162`; final sparse component
  `0:0:1280:720`, area `272648`.
- `cap010`: no weak sparse roots were produced in this configuration, so its
  remaining `29/30` behavior is not covered by the sparse-root path.

Accepted-corner center coverage check:

- `j3`: all `30/30` accepted tag centers fall inside a non-giant local sparse
  raw root.
- `cap001`: all `30/30` accepted tag centers fall inside a non-giant local
  sparse raw root, including both accepted duplicate-ID `5` detections.

This is important: for `j3` and `cap001`, the weak sparse pass has local
evidence before full trace. The failure is not "no local component"; it is that
the current local sparse corner sources do not turn those roots into enough
accurate decodable quads.

Pretrace-only forced skip threshold `1`:

| Case | Time/count | IDs |
| --- | ---: | --- |
| `j3` | `5.559/2` | `26;27` |
| `cap001` | `4.710/4` | `17;21;23;29` |
| `cap010` | `11.179/29` | `0;1;2;3;4;5;6;7;8;9;10;11;12;13;14;15;16;17;18;19;20;21;23;24;25;26;27;28;29` |

Raw-project sweep command base:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-raw-project-quads --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 1 --rescue-min-area 200 --rescue-min-side 35`

Raw-project single-scale sweep:

| Project x100 | `j3` time/count/IDs | `cap001` time/count/IDs |
| ---: | --- | --- |
| `80` | `5.500/2` IDs `26;27` | `5.278/4` IDs `13;17;21;23` |
| `100` | `5.533/2` IDs `26;27` | `4.874/4` IDs `13;17;21;23` |
| `120` | `5.673/2` IDs `26;27` | `4.940/4` IDs `13;17;21;23` |
| `140` | `5.289/2` IDs `26;27` | `5.744/5` IDs `13;17;21;23;27` |
| `160` | `5.562/2` IDs `26;27` | `5.116/4` IDs `13;17;21;23` |
| `180` | `6.052/2` IDs `26;27` | `4.763/4` IDs `13;17;21;23` |
| `220` | `5.656/2` IDs `26;27` | `4.778/4` IDs `13;17;21;23` |
| `260` | `5.507/2` IDs `26;27` | `5.581/5` IDs `5;13;17;21;23` |
| `320` | `5.311/2` IDs `26;27` | `5.210/4` IDs `13;17;21;23` |

Verdict:

- Reject raw-root centered square projection as production. It confirms local
  sparse evidence exists, but it does not convert that evidence into enough
  correct detections: `j3` remains stuck at `2/30`, and `cap001` reaches only
  `4-5/30`.
- The next production-track candidate source should operate on those local raw
  roots, but it needs real local corner extraction/alignment rather than a
  centered square or sparse-extrema box. This narrows the failure class to
  "local sparse component exists, but local corner geometry is wrong."
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

23. Weak sparse raw-root local-trace diagnostic.

- date: `2026-06-02`
- local check:
  `cargo check -p eidos-benches --features rayon,neon --bin video_aruco_component_prefilter`
- build:
  `CARGO_TARGET_DIR=target/weak-sparse-raw-trace-neon CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --features rayon,neon --target aarch64-unknown-linux-musl --bin video_aruco_component_prefilter`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_raw_trace_diag_20260602`
- diagnostic sha256:
  `91eab9df14fd8934e7c7f8d5b18a87bf811a8e2ba025a349c5c1fa8773826aed`
- output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_raw_trace_diag_20260602_work`

Added diagnostic-only flag:

- `--weak-rescue-sparse-run-component-raw-trace-rois`

This collects square ROIs from weak sparse raw roots, traces those local ROIs
with the existing contour quad extractor, then decodes normally. It is not a
box fallback: final detections come from real traced quads.

Scale sweep command base:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-raw-trace-rois --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 1 --rescue-min-area 200 --rescue-min-side 35 --weak-rescue-max-component-roi-area-percent 20`

Raw-root local-trace scale sweep:

| Project x100 | `j3` time/count/IDs | `cap001` time/count/IDs |
| ---: | --- | --- |
| `100` | `11.038/21` IDs `4;5;7;8;9;10;12;13;14;15;17;18;19;20;22;23;24;25;26;27;28` | `8.089/10` IDs `5;13;17;21;22;23;24;26;27;29` |
| `120` | `14.687/28` IDs `0;2;3;4;5;6;7;8;9;10;11;12;13;14;15;16;17;18;19;20;21;22;23;24;25;26;27;28` | `8.869/10` IDs `5;13;17;21;22;23;24;26;27;29` |
| `140` | `15.541/30` IDs `0-29` | `9.903/10` IDs `5;13;17;21;22;23;24;26;27;29` |
| `160` | `13.925/30` IDs `0-29` | `10.742/13` IDs `5;13;15;16;17;20;21;22;23;24;26;27;29` |
| `180` | `16.666/30` IDs `0-29` | `12.374/14` IDs `5;13;15;16;17;18;20;21;22;23;24;26;27;29` |
| `220` | `22.290/30` IDs `0-29` | `19.018/20` IDs `4;5;10;11;13;15;16;17;18;19;20;21;22;23;24;25;26;27;28;29` |
| `260` | `24.958/30` IDs `0-29` | `20.374/20` IDs `4;5;10;11;12;13;15;16;17;18;19;20;21;22;23;24;25;26;27;29` |

Source attribution from the scale sweep:

- `j3` full-count rows at scales `140+` are produced by
  `pretrace_sparse_raw_trace` after only `2` `roi_only_trace` detections.
- `cap001` remains partial even as the trace scale grows; at scale `260` it
  reaches only `20` detections and is already `20.374 ms`.

Corner accuracy check against accepted trace detections:

| Case/result | Common IDs | Avg RMS | Max RMS | Max single-corner delta |
| --- | ---: | ---: | ---: | ---: |
| `j3 scale160` | `30` | `0.00 px` | `0.00 px` | `0.00 px` |
| `j3 scale160_hard` | `30` | `0.00 px` | `0.00 px` | `0.00 px` |
| `c8 scale160_hard` | `18` | `0.00 px` | `0.00 px` | `0.00 px` |

Scale `160` hard-still check with skip threshold `18`:

| Case | Time/count | Source summary |
| --- | ---: | --- |
| `j2` | `23.076/30` | `pretrace_sparse_raw_trace:30` |
| `j3` | `20.122/30` | `roi_only_trace:2; pretrace_sparse_raw_trace:30` |
| `c8` | `22.929/18` | `pretrace_sparse_raw_trace:18` |
| `cap001` | `15.061/14` | `roi_only_trace:4; pretrace_sparse_raw_trace:12; weak_rescue_trace:14` |
| `cap010` | `13.700/29` | `roi_only_trace:13; weak_rescue_trace:29` |

Existing `--max-area` gate sweep at scale `160`:

| Max area | `j3` time/count | `cap001` time/count |
| ---: | ---: | ---: |
| `800` | `4.983/0` | `2.238/0` |
| `1200` | `6.011/0` | `1.638/0` |
| `1800` | `7.120/0` | `2.036/2` |
| `2600` | `5.973/2` | `8.134/4` |
| `4000` | `6.086/2` | `8.264/9` |
| `7000` | `6.958/3` | `9.931/13` |

Verdict:

- Reject as production. Raw-root local trace is the first diagnostic here that
  proves local sparse roots can recover correct `j3` corners without tracing the
  giant weak ROI, but the broad trace is too expensive (`13-25 ms`) and the
  existing area gate collapses recall.
- Keep as production-track evidence. The failure class is now narrower:
  correct corners are available from local root ROIs, but root selection is
  pathological. A viable next step needs a cheap local root ranker/selector or
  early-stop strategy, not another box geometry fallback.
- `cap010` remains outside this sparse-root fix path: the diagnostic still
  falls back to `roi_only_trace`/`weak_rescue_trace` and misses ID `22`.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

24. Weak sparse raw-root local-trace early-stop/sort diagnostic.

- date: `2026-06-02`
- local check:
  `cargo check -p eidos-benches --features rayon,neon --bin video_aruco_component_prefilter`
- build:
  `CARGO_TARGET_DIR=target/weak-sparse-raw-trace-early-neon CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld cargo build --release -p eidos-benches --features rayon,neon --target aarch64-unknown-linux-musl --bin video_aruco_component_prefilter`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_raw_trace_early_diag_20260602`
- diagnostic sha256:
  `84aa56a4a12257c8aed270506b0aeda381f27e6565bc72a73772441325aedcf9`
- output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_raw_trace_early_diag_20260602_work`

Added diagnostic-only controls:

- `--weak-rescue-sparse-run-component-raw-trace-early-stop`
- `--weak-rescue-sparse-run-component-raw-trace-max-rois <n>`
- `--weak-rescue-sparse-run-component-raw-trace-sort <mode>`

Sort modes tested:

- `scan`
- `bbox-area-desc`
- `bbox-area-asc`
- `component-area-desc`
- `component-area-asc`
- `y-desc`
- `y-asc`

Sweep command base:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-raw-trace-rois --weak-rescue-sparse-run-component-raw-trace-early-stop --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 18 --rescue-min-area 200 --rescue-min-side 35 --weak-rescue-max-component-roi-area-percent 20 --weak-rescue-component-project-x100 160`

Best rows from `j3`/`c8` sort and max-ROI sweep:

| Case | Variant | Time | Count | IDs |
| --- | --- | ---: | ---: | --- |
| `j3` | `y-desc_n30` | `11.445 ms` | `27` | `0;1;2;3;4;5;6;7;8;9;10;11;12;13;14;15;16;17;18;20;21;22;23;25;26;27;28` |
| `j3` | `scan_n40` | `11.480 ms` | `27` | same as above |
| `j3` | `bbox-area-desc_n40` | `11.505 ms` | `27` | same as above |
| `j3` | `bbox-area-asc_n18` | `11.520 ms` | `27` | same as above |
| `j3` | `bbox-area-desc_n24` | `11.527 ms` | `27` | same as above |
| `c8` | `component-area-asc_n12` | `15.578 ms` | `18` | `1;2;3;4;5;6;8;9;10;11;12;13;14;15;16;17;18;21` |
| `c8` | `y-desc_n12` | `16.846 ms` | `18` | same as above |
| `c8` | `bbox-area-asc_n18` | `17.850 ms` | `18` | same as above |

Corner accuracy check against accepted trace detections:

| Case/result | Common IDs | Avg RMS | Max RMS | Max single-corner delta |
| --- | ---: | ---: | ---: | ---: |
| `j3 y-desc_n30` | `27` | `0.00 px` | `0.00 px` | `0.00 px` |
| `c8 component-area-asc_n12` | `18` | `0.00 px` | `0.00 px` | `0.00 px` |

Source attribution for the best rows:

| Case/result | Source summary |
| --- | --- |
| `j3 y-desc_n30` | `roi_only_trace:2; pretrace_sparse_raw_trace:27` |
| `c8 component-area-asc_n12` | `pretrace_sparse_raw_trace:2; weak_rescue_trace:18` |

Verdict:

- Reject as production. Early-stop and static root sorting do not solve the
  latency/coverage tradeoff: `j3` reaches only `27/30` at `11.445 ms`, and
  `c8` requires `15.578 ms` for `18/18`.
- The geometry remains validated. All common detections match the accepted
  trace corners exactly (`0.00 px` RMS/max), so the failure is root
  prioritization and trace cost, not incorrect corner extraction.
- Keep as diagnostic evidence only. A production candidate still needs a cheap
  selector that gets to the right local roots before tracing many ROIs, or a
  materially cheaper local-trace path.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

25. Weak sparse raw-root local-trace duplicate-decode and split diagnostic.

- date: `2026-06-02`
- local check:
  `cargo check -p eidos-benches --features rayon,neon --bin video_aruco_component_prefilter`
- duplicate-decode diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_raw_trace_early_fast_diag_20260602`
- duplicate-decode diagnostic sha256:
  `4c5cc28223ea8c86b0668889b9d4772967beeb672245498b878b31d30f202b46`
- split diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_raw_trace_split_diag_20260602`
- split diagnostic sha256:
  `771cce73f296a124c8e35e9cdce29379da5c761babfa17e9d03a67b34b8f19bc`
- output directories:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_raw_trace_early_fast_compare_20260602_work`
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_raw_trace_early_fast_stage_20260602_work`
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_raw_trace_split_diag_20260602_work`

Added diagnostic-only controls:

- `--weak-rescue-sparse-run-component-raw-trace-split-max-area <pixels>`
- `--weak-rescue-sparse-run-component-raw-trace-split-overlap <pixels>`

Command base:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --total-deep-stage-timing --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-raw-trace-rois --weak-rescue-sparse-run-component-raw-trace-early-stop --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 18 --rescue-min-area 200 --rescue-min-side 35 --weak-rescue-max-component-roi-area-percent 20 --weak-rescue-component-project-x100 160`

Duplicate final-decode removal, no source CSV:

| Binary | Case/variant | Time | Count |
| --- | --- | ---: | ---: |
| old early-stop `84aa56...` | `j3 y-desc_n30` | `10.97 ms` | `27` |
| new early-fast `4c5cc...` | `j3 y-desc_n30` | `10.93 ms` | `27` |
| old early-stop `84aa56...` | `c8 component-area-asc_n12` | `11.96 ms` | `18` |
| new early-fast `4c5cc...` | `c8 component-area-asc_n12` | `12.14 ms` | `18` |

Stage timing on the new early-fast binary:

| Case/variant | Total | Weak rescue | Mask | Proposal | Trace | Decode | Trace ROIs | Trace area |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `j3 y-desc_n30` | `10.70 ms` | `9.33 ms` | `2.98 ms` | `477.57 us` | `5.04 ms` | `189.11 us` | `1` | `232324` |
| `c8 component-area-asc_n12` | `11.99 ms` | `11.21 ms` | `1.57 ms` | `340.61 us` | `6.87 ms` | `98.83 us` | `1` | `23769` |

Raw-trace split sweep, no source CSV:

| Case | Variant | Time | Count | Trace | Trace ROIs | Trace area | IDs |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| `j3` | `split24000_ov32` | `14.46 ms` | `19` | `9.13 ms` | `1` | `102872` | `0;1;2;5;6;7;10;11;12;15;16;17;18;20;21;22;25;26;27` |
| `j3` | `split48000_ov32` | `17.12 ms` | `18` | `11.41 ms` | `1` | `87309` | `0;1;2;5;6;7;10;11;12;15;16;17;20;21;22;25;26;27` |
| `j3` | `split96000_ov32` | `10.65 ms` | `22` | `5.50 ms` | `1` | `116281` | `0;1;2;3;5;6;7;8;10;11;12;13;15;16;17;18;20;21;22;25;26;27` |
| `c8` | `split12000_ov24` | `16.34 ms` | `18` | `7.81 ms` | `1` | `22500` | `1;2;3;4;5;6;8;9;10;11;12;13;14;15;16;17;18;21` |
| `c8` | `split24000_ov24` | `19.39 ms` | `18` | `9.59 ms` | `1` | `19040` | same as above |
| `c8` | `split48000_ov24` | `18.83 ms` | `18` | `6.84 ms` | `1` | `23769` | same as above |

Corner accuracy check against accepted trace detections:

| Case/result | Common IDs | Avg RMS | Max RMS | Max single-corner delta |
| --- | ---: | ---: | ---: | ---: |
| `j3 split96000_ov32` | `22` | `0.33 px` | `6.52 px` | `13.04 px` |
| `c8 split48000_ov24` | `18` | `0.00 px` | `0.00 px` | `0.00 px` |

Verdict:

- Reject as production. Removing the duplicate final decode does not materially
  change runtime, proving decode/post is not the bottleneck.
- The first failing class for this path is now `latency/pathological work` in
  local trace. Stage timing shows trace dominates while decode is already under
  `0.2 ms`.
- Reject split raw-trace ROIs. Splitting does not reduce latency, reduces `j3`
  recall below 90%, and can damage accepted-corner agreement (`13.04 px` max
  single-corner delta on the best `j3` split row).
- The next viable production-track work should avoid tracing large projected
  raw-root boxes at all. The needed fix is a better pre-trace selector or a
  cheaper corner extractor for the local root evidence, not more ROI splitting.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

26. Weak sparse raw-root trace-ROI attribution diagnostic.

- date: `2026-06-02`
- local check:
  `cargo check -p eidos-benches --features rayon,neon --bin video_aruco_component_prefilter`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_raw_trace_roi_diag_20260602`
- diagnostic sha256:
  `41ad558575336362e1da248059c56fecbaf8a09b85bd670afd5fb9b3e7175cd5`
- output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_raw_trace_roi_diag_20260602_work`

Added diagnostic-only env output:

- `EIDOS_WEAK_RAW_TRACE_ROI_CSV`

This emits the proposed raw-root trace ROIs before contour tracing:

`frame,index,x,y,width,height,area`

Command base:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --total-deep-stage-timing --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-raw-trace-rois --weak-rescue-sparse-run-component-raw-trace-early-stop --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 18 --rescue-min-area 200 --rescue-min-side 35 --weak-rescue-max-component-roi-area-percent 20 --weak-rescue-component-project-x100 160`

Results:

| Case/variant | Total | Detections | Trace | Trace ROIs | Trace area | Max trace ROI area |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `j3 y-desc_n30` | `10.99 ms` | `27` | `4.82 ms` | `1` | `232324` | `232324` |
| `c8 component-area-asc_n12` | `12.62 ms` | `18` | `6.86 ms` | `1` | `23769` | `23769` |

Proposed raw-trace ROIs:

| Case | Proposed ROIs |
| --- | --- |
| `j3 y-desc_n30` | `0,50,136,136,18496`; `0,105,135,135,18225`; `0,235,103,103,10609`; `90,333,527,527,277729`; `157,226,56,56,3136`; `528,377,482,482,232324`; `676,342,520,520,270400` |
| `c8 component-area-asc_n12` | `0,315,111,111,12321`; `0,563,111,111,12321`; `99,612,88,88,7744`; `224,0,237,237,56169`; `416,0,229,246,56334`; `756,456,136,140,19040`; `1078,518,104,86,8944`; `1091,444,64,64,4096`; `1141,549,139,171,23769` |

Interpretation:

- `j3` still depends on a huge merged-root projected ROI (`232324` pixels) to
  reach `27/30`. Smaller proposed roots are not enough to satisfy the
  candidate threshold.
- `c8` shows the deeper problem: a relatively small `23769` pixel local trace
  still costs `6.86 ms`.
- The first failing class remains `latency/pathological work`, but it is now
  pinned specifically to the contour trace path. Root selection alone cannot
  satisfy the budget unless it avoids trace entirely or replaces it with a much
  cheaper local corner extractor.

Verdict:

- Keep as diagnostic evidence only. This does not change detections.
- The next production-track experiment should not be another root sort, area
  gate, or ROI split. It needs a non-contour local corner extractor from sparse
  evidence, or a materially faster trace implementation for small local ROIs.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

27. Sparse-extrema grid-refinement and local score diagnostic.

- date: `2026-06-02`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_raw_trace_roi_diag_20260602`
- diagnostic sha256:
  `41ad558575336362e1da248059c56fecbaf8a09b85bd670afd5fb9b3e7175cd5`
- output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_extrema_grid_refine_diag_20260602_work`

Command base:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-extrema-quads --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 18`

Timing/count sweep:

| Case | Variant | Time | Count |
| --- | --- | ---: | ---: |
| `c8` | `base` | `3.07 ms` | `18` |
| `c8` | `--detection-refine-grid` | `5.52 ms` | `18` |
| `c8` | `--detection-refine-grid --detection-refine-border` | `5.45 ms` | `18` |
| `c8` | `--detection-refine-grid --detection-refine-edges --detection-refine-closest-strong` | `6.87 ms` | `18` |
| `j2` | `base` | `4.67 ms` | `30` |
| `j2` | `--detection-refine-grid` | `7.86 ms` | `30` |
| `j2` | `--detection-refine-grid --detection-refine-border` | `8.47 ms` | `30` |
| `j2` | `--detection-refine-grid --detection-refine-edges --detection-refine-closest-strong` | `10.27 ms` | `30` |

Corner comparison against accepted trace detections:

| Case | Variant | Common IDs | Avg RMS | Max RMS | Max single-corner delta | Worst ID |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `c8` | `base` | `18` | `2.94 px` | `7.73 px` | `14.32 px` | `6` |
| `c8` | `grid` | `18` | `4.07 px` | `8.77 px` | `14.32 px` | `17` |
| `c8` | `grid_border` | `18` | `4.07 px` | `8.77 px` | `14.32 px` | `17` |
| `c8` | `grid_edges` | `18` | `3.89 px` | `7.73 px` | `14.32 px` | `6` |
| `j2` | `base` | `30` | `1.97 px` | `2.96 px` | `5.00 px` | `15` |
| `j2` | `grid` | `30` | `1.97 px` | `2.96 px` | `5.00 px` | `15` |
| `j2` | `grid_border` | `30` | `1.97 px` | `2.96 px` | `5.00 px` | `15` |
| `j2` | `grid_edges` | `30` | `2.20 px` | `7.60 px` | `13.00 px` | `23` |

Worst sparse-extrema `c8` geometry:

- `c8` ID `6` sparse-extrema quad:
  `(562,181) (416,177) (432,104) (576,104)`
- accepted trace quad:
  `(559,185) (414,175) (446,101) (575,104)`
- per-corner deltas:
  `5.00 px`, `2.83 px`, `14.32 px`, `1.00 px`

Local score probe for the bad corner:

- The accepted corner is at offset `(+14,-3)` from the sparse-extrema corner.
- Simple quiet-zone contrast prefers nearby offsets around `(+3,-1)`, still
  about `11 px` from the accepted corner.
- Simple dark-border scoring prefers offsets around `(+16,+6)`, still `8-10 px`
  from accepted and in the wrong vertical direction.
- The current grid-refine hill climb does not move the worst corner and can
  make other `c8` tags worse.

Verdict:

- Reject existing grid/border/edge refinement for sparse-extrema production.
  It is slower and does not fix the defining `c8` ID `6` corner error.
- The next useful sparse-extrema corner work needs a geometry-aware correction
  from the sparse component itself, or a small local boundary model that can see
  the actual corner edge. Simple decoded-grid, quiet-zone, and border darkness
  scores are not a reliable guide for this failure.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

28. Sparse-extrema sampled-run attribution diagnostic.

- date: `2026-06-02`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_run_dump_diag_20260602`
- diagnostic sha256:
  `0cec482bc3c2c016708592efa99bb515a7efa56763d942462dcca371bcd50728`
- output directories:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_run_dump_diag_20260602_work`
  and
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_min_width_sweep_20260602_work`

Code path added an env-gated diagnostic CSV only:

- `EIDOS_WEAK_SPARSE_RUN_CSV`
- header: `frame,index,root,x0,x1,y,width`
- rows are captured only when the env var is set, and each sampled run is
  resolved to its final sparse raw-root label before writing.

Command base:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-extrema-quads --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 18`

Primary `c8` run-dump result:

- time/count: `6.89 ms`, `18` detections
- output rows:
  - `c8_components.csv`: `618` lines
  - `c8_runs.csv`: `3973` lines
  - `c8_source.csv`: `19` lines
  - `c8_det.csv`: `2` lines
- target raw root for the known bad `c8` ID `6` corner:
  - root `133`
  - bbox `416,104,160,77`
  - area `1764`
  - rows `26`
  - extrema:
    `432:104`, `562:181`, `416:177`, `576:104`
- sampled runs for root `133` show the bad top-left sparse extrema is caused
  by a narrow top-row outlier:
  - `432..435` at `y=104`, width `3`
  - the main top-left top-row run is `441..472` at `y=104`, width `31`

Sparse run minimum-width sweep on `c8`:

| `--sparse-run-min-width` | Pretrace count | Final count | Time | ID `6` final corner |
| ---: | ---: | ---: | ---: | --- |
| `2` | `18` | `18` | `6.89 ms` | sparse, wrong: `432:104` corner |
| `4` | `16` | `18` | `15.13 ms` | trace fallback, accepted: `446:101` corner |
| `8` | `17` | `18` | `15.80 ms` | trace fallback, accepted: `446:101` corner |
| `12` | `16` | `18` | `15.13 ms` | trace fallback, accepted: `446:101` corner |
| `16` | `13` | `18` | `14.45 ms` | trace fallback, accepted: `446:101` corner |

Local robust-extrema analysis from the run dump:

- keeping connectivity at min width `2` but ignoring narrow runs for corner
  extrema would move `c8` ID `6` from `432:104` to `441:104` with width
  cutoffs `4`, `8`, or `12`.
- That is a clear improvement, but it still misses the accepted trace corner
  `446:101`; the remaining error needs a small local edge/boundary model.
- Raising `--sparse-run-min-width` globally is rejected because it loses
  pretrace detections and forces full trace, pushing this still into the
  `14.45-15.80 ms` range.

Verdict:

- Keep this as diagnostic evidence only. It explains the sparse-extrema corner
  failure mode without changing the accepted detector.
- Do not use global sparse-run width filtering as the production fix.
- The next production-track sparse corner candidate should keep width-2
  connectivity/recall, ignore narrow outlier runs for an initial robust corner,
  and add a tiny local boundary fit for the final few pixels.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

29. Sparse-extrema robust-run corner prototype diagnostic.

- date: `2026-06-02`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_robust_extrema_diag_20260602`
- diagnostic sha256:
  `783fc9be662e679f909202538967ec09f12f8e7dcf87880c7215d4a7753c602a`
- output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_robust_extrema_diag_20260602_work`

Code path added diagnostic-only flags:

- `--weak-rescue-sparse-run-component-robust-extrema-quads`
- `--weak-rescue-sparse-run-component-robust-extrema-min-width`

The prototype keeps `--sparse-run-min-width 2` for connectivity and recomputes
the final diagonal extrema from sampled runs whose width is at least the robust
minimum. This tests whether outlier-run rejection alone can produce acceptable
corners without forcing full trace.

Command base:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 18`

Timing/count sweep:

| Case | Variant | Pretrace count | Final count | Time |
| --- | --- | ---: | ---: | ---: |
| `c8` | base sparse-extrema | `18` | `18` | `5.61 ms` |
| `c8` | robust min width `4` | `16` | `18` | `15.89 ms` |
| `c8` | robust min width `8` | `17` | `18` | `16.88 ms` |
| `c8` | robust min width `12` | `16` | `18` | `18.87 ms` |
| `j2` | base sparse-extrema | `30` | `30` | `8.29 ms` |
| `j2` | robust min width `4` | `30` | `30` | `16.98 ms` |
| `j2` | robust min width `8` | `30` | `30` | `11.63 ms` |
| `j2` | robust min width `12` | `30` | `30` | `10.46 ms` |

Source-row details for `c8` ID `6`:

- base sparse-extrema:
  `432:104|576:104|562:181|416:177`
- robust min width `4` and `8`:
  `441:104|576:108|562:181|416:177`
- robust min width `12`:
  `441:104|576:112|562:181|416:177`
- accepted full-trace fallback:
  `446:101|575:104|559:185|414:175`

Verdict:

- Reject as production. Outlier-run rejection alone moves the bad corner in the
  right direction but still does not produce accepted geometry.
- On `c8`, robust extrema drops below the pretrace skip threshold and forces
  full trace, causing `15.89-18.87 ms` still tails.
- On `j2`, the naive per-component run scan preserves recall but adds
  `2-9 ms`, so even its implementation shape is too expensive.
- The useful next step remains a tiny local boundary fit after a robust initial
  sparse corner, not a global run-width filter and not robust extrema alone.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

30. Sparse-extrema robust summary cost diagnostic.

- date: `2026-06-02`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_robust_extrema_fast_diag_20260602`
- diagnostic sha256:
  `08b685af60b83297d6fe603bbf992c42a570d13fd17b2b050d47f147bd2f873b`
- output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_robust_extrema_fast_diag_20260602_work`

Implementation change:

- Robust extrema are now accumulated while sparse components are built, using
  the diagnostic robust min-width threshold.
- This removes the previous diagnostic's O(component_count * run_count) scan
  over recorded runs.
- The diagnostic flags remain separate from the accepted detector:
  `--weak-rescue-sparse-run-component-robust-extrema-quads` and
  `--weak-rescue-sparse-run-component-robust-extrema-min-width`.

Command base:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 18`

Timing/count sweep:

| Case | Variant | Pretrace count | Final count | Time |
| --- | --- | ---: | ---: | ---: |
| `c8` | base sparse-extrema | `18` | `18` | `5.78 ms` |
| `c8` | robust min width `4` | `16` | `18` | `15.09 ms` |
| `c8` | robust min width `8` | `17` | `18` | `16.76 ms` |
| `c8` | robust min width `12` | `16` | `18` | `16.68 ms` |
| `j2` | base sparse-extrema | `30` | `30` | `8.34 ms` |
| `j2` | robust min width `4` | `30` | `30` | `8.57 ms` |
| `j2` | robust min width `8` | `30` | `30` | `9.42 ms` |
| `j2` | robust min width `12` | `30` | `30` | `8.54 ms` |

Verdict:

- The cost issue in section 29 was implementation-shaped, not inherent to
  robust sparse summaries. Streaming robust extrema adds little cost on `j2`.
- Reject as production anyway. On `c8`, robust extrema still fails the pretrace
  threshold and falls back to full trace, causing `15.09-16.76 ms` still tails.
- This narrows the next step: keep streaming robust extrema as a cheap initial
  corner, then test a tiny pixel-local boundary fit for the remaining `441:104`
  to `446:101` correction on `c8` ID `6`.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

31. Sparse robust-extrema relaxed local side-fit diagnostic.

- date: `2026-06-02`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_robust_extrema_local_fit_diag_20260602`
- diagnostic sha256:
  `31180776f259b184f52f76b161035ee9394a4aa19c90f188b6b122a667a70e43`
- output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_robust_local_fit_diag_20260602_work`

Code path added one diagnostic-only flag:

- `--weak-rescue-sparse-run-component-robust-extrema-local-fit`

This applies a relaxed side-offset fit to robust sparse-extrema quads before
decode. It is intentionally separate from the accepted detector and source rows
are labeled `pretrace_sparse_component_robust_extrema_local_fit` when active.

Command base:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 18 --weak-rescue-sparse-run-component-robust-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-min-width 4`

Timing/count sweep:

| Case | Variant | Pretrace count | Final count | Time |
| --- | --- | ---: | ---: | ---: |
| `c8` | robust no local fit | `16` | `18` | `15.87 ms` |
| `c8` | local fit search `12` | `17` | `18` | `21.37 ms` |
| `c8` | local fit search `8` | `17` | `18` | `16.00 ms` |
| `c8` | local fit search `16` | `17` | `18` | `16.43 ms` |
| `j2` | robust no local fit | `30` | `30` | `8.61 ms` |
| `j2` | local fit search `12` | `30` | `30` | `9.36 ms` |
| `j2` | local fit search `8` | `30` | `30` | `8.63 ms` |
| `j2` | local fit search `16` | `30` | `30` | `9.76 ms` |

`c8` ID `6` details:

- robust no local fit:
  `441:104|576:108|562:181|416:177`
- local fit:
  `440:104|576:108|562:182|415:178`
- accepted full trace:
  `446:101|575:104|559:185|414:175`

The local side-fit moves the bad corner in the wrong direction and introduces a
false pretrace ID `0` on `c8`; pretrace still remains below the required `18`
detections and falls back to full trace.

Verdict:

- Reject as production. Relaxed side-offset scoring does not solve the corner
  geometry and can introduce a false detection.
- The next diagnostic should be corner-specific, not whole-side offset based:
  use the robust sparse corner as a seed, inspect the two adjacent local edge
  neighborhoods, and fit only the small corner junction needed to move
  `441:104` toward `446:101`.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

32. Sparse robust-extrema left-edge extrapolation diagnostic.

- date: `2026-06-02`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_robust_extrema_extrapolate_diag_20260602`
- diagnostic sha256:
  `10afc89fbbb26259cf632a524bfb66071591fba4373ac0b79eff7dcb1a4b7f87`
- output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_robust_extrapolate_diag_20260602_work`

Code path added one diagnostic-only flag:

- `--weak-rescue-sparse-run-component-robust-extrema-left-extrapolate`

The diagnostic fits the lower left sparse-run edge and extrapolates the robust
min-sum corner upward by the sparse row sampling gap. This directly tests the
geometry observed in section 28: the `c8` ID `6` run rows predict a corner near
`446:101`.

Command base:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 18 --weak-rescue-sparse-run-component-robust-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-min-width 4`

Timing/count sweep:

| Case | Variant | Pretrace count | Final count | Time |
| --- | --- | ---: | ---: | ---: |
| `c8` | robust no extrapolate | `16` | `18` | `16.74 ms` |
| `c8` | left extrapolate | `18` | `18` | `7.51 ms` |
| `c8` | left extrapolate + local fit | `18` | `18` | `8.30 ms` |
| `j2` | robust no extrapolate | `30` | `30` | `8.62 ms` |
| `j2` | left extrapolate | `30` | `30` | `15.31 ms` |
| `j2` | left extrapolate + local fit | `30` | `30` | `16.39 ms` |

`c8` ID `6` corner detail:

- robust no extrapolate:
  `441:104|576:108|562:181|416:177`
- left extrapolate:
  `446:101|576:108|562:181|416:177`
- accepted full trace:
  `446:101|575:104|559:185|414:175`

Failure detail:

- The extrapolation recovers the target ID `6` first corner, but the same rule
  introduces a false pretrace ID `0`:
  `298:5|416:12|395:69|270:65`.
- The `c8` pretrace IDs become
  `1;2;3;0;6;5;8;9;11;10;12;13;14;17;16;15;18;21`, which replaces true
  ID `4` with false ID `0`.
- `j2` recall remains `30/30`, but this diagnostic implementation scans
  recorded runs per component and costs `15.31 ms`.

Verdict:

- Reject as production. This is the first sparse-only diagnostic that fixes the
  known `c8` ID `6` corner, but it is not correct detection because it creates a
  false ID and loses a true ID.
- The useful signal is real: lower-edge sparse-run extrapolation can recover
  the missing sampled-row corner. The next test must add a general validity gate
  before accepting the extrapolated quad, not board-specific ID filtering.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.

33. Sparse robust-extrema extrapolation residual-gate diagnostic.

- date: `2026-06-02`
- diagnostic binary:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_weak_sparse_robust_extrema_extrapolate_gate_diag_20260602`
- diagnostic sha256:
  `4122acd94aee1284ec4b8a879bde3f98a122dc976dbd687c079ded918d7d1c2d`
- output directory:
  `/var/lib/helios/eidos-opencv-neon/eidos/metrics/tail_weak_sparse_robust_extrapolate_gate_diag_20260602_work`

Implementation change:

- The left-edge extrapolation from section 32 now rejects components whose
  lower-left sparse-run line fit has RMS residual greater than `3.0 px`.
- This is a general geometry gate: the false ID `0` component had residual
  `4.3 px`, while useful `c8` ID `6` had residual `0.97 px`.

Command base:

`--dictionary apriltag16h5 --profile cm5-universal-3000 --weak-rescue-split-full-roi --weak-rescue-split-full-roi-overlap 128 --weak-rescue-split-full-roi-min-area 1000000 --mask-row-bands 4 --total-only --weak-rescue-sparse-run-roi-proposal --weak-rescue-sparse-run-component-pretrace-only --sparse-run-connect-x 6 --sparse-run-min-width 2 --tile-roi-pad 64 --tile-roi-min-pixels 1 --tile-roi-min-rows 1 --tile-roi-sample-y 4 --weak-rescue-pretrace-candidate-skip-full-min-detections 18 --weak-rescue-sparse-run-component-robust-extrema-quads --weak-rescue-sparse-run-component-robust-extrema-min-width 4`

Timing/count sweep:

| Case | Variant | Pretrace count | Final count | Time |
| --- | --- | ---: | ---: | ---: |
| `c8` | robust no extrapolate | `16` | `18` | `15.63 ms` |
| `c8` | gated left extrapolate | `17` | `18` | `18.56 ms` |
| `c8` | gated extrapolate + local fit | `18` | `18` | `7.79 ms` |
| `j2` | robust no extrapolate | `30` | `30` | `8.92 ms` |
| `j2` | gated left extrapolate | `30` | `30` | `15.10 ms` |
| `j2` | gated extrapolate + local fit | `30` | `30` | `16.58 ms` |

Verdict:

- The residual gate fixes the false ID `0` problem for extrapolate-only `c8`,
  but the path still reaches only `17` pretrace detections and falls back to
  full trace.
- Combining extrapolation with the relaxed local side-fit again creates false
  ID `0`, so that combination remains rejected.
- The diagnostic implementation is still too expensive on `j2` because it scans
  recorded runs per component. If this direction continues, the fit residual
  must be accumulated during sparse component construction, like robust extrema.
- Reject as production. This improves the correctness of the sparse-only
  extrapolation evidence but does not yet satisfy correct IDs plus bounded
  latency.
- The accepted production baseline remains unchanged:
  `/var/lib/helios/eidos-opencv-neon/eidos/bin/video_aruco_component_prefilter_current_musl_pgo_use_20260531`
  with SHA
  `ad63c97bf6b6e72c177fcd2998376f17be8dc430c7fd0771545d883ff2cc46c6`.
